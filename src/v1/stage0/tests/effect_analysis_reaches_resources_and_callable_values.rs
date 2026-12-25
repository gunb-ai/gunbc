// Controls over the production route: real .dag modules (four sources each: a resource
// declaration, a leaf, a helper and a top) go through compile_to_resolved, and the rows are read
// back from the registry the pass publishes. Run with
// cargo test -p v1-compiler --test effect_analysis_reaches_resources_and_callable_values.
// Required CI compiles this target with all-target clippy and does not execute Rust integration tests.

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_compiler_infer_items::ItemInfo;

fn source(path: &str, content: &str) -> Rc<SourceFile> {
    Rc::new(SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    })
}

fn row_in(
    graph_registry: &im::HashMap<String, Rc<ItemInfo>>,
    module: &str,
    decl: &str,
) -> Rc<ItemInfo> {
    let mut rows = graph_registry
        .values()
        .filter(|info| info.module_name == module && info.name == decl)
        .peekable();
    match rows.next() {
        Some(info) => info.clone(),
        None => panic!("no published row for '{module}.{decl}'"),
    }
}

#[test]
fn a_resource_reached_through_a_helper_reaches_the_top_in_the_published_registry() {
    let sources: Rc<im::Vector<Rc<SourceFile>>> = Rc::new(im::vector![
        source(
            "std/resources.dag",
            "module std.resources\nresource Clock {\n  kind: Observation\n  mode: Read\n  acquire {}\n  release {}\n}\n",
        ),
        source(
            "setsw/reachleaf.dag",
            "module setsw.reachleaf\nfn reach_leaf(tag: String) -> String\n  uses clk: std.resources.Clock\n{ tag }\n",
        ),
        source(
            "setsw/reachmid.dag",
            "module setsw.reachmid\nimport setsw.reachleaf { reach_leaf }\nfn reach_mid(tag: String) -> String { reach_leaf(tag: tag) }\n",
        ),
        source(
            "setsw/reachtop.dag",
            "module setsw.reachtop\nimport setsw.reachmid { reach_mid }\nfn reach_top(tag: String) -> String { reach_mid(tag: tag) }\n",
        ),
    ]);
    let resolved = compile_to_resolved(sources);
    let graph = resolved
        .graph
        .clone()
        .expect("the three-module closure resolves");
    let reached_keys_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .reached_effects
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    };
    assert_eq!(
        reached_keys_of("setsw.reachleaf", "reach_leaf"),
        vec!["d:std.resources.Clock".to_string()],
        "the leaf that declares the use carries its own reach, keyed by the resource declaration"
    );
    assert_eq!(
        reached_keys_of("setsw.reachmid", "reach_mid"),
        vec!["d:std.resources.Clock".to_string()],
        "the helper carries what its callee reaches"
    );
    assert_eq!(
        reached_keys_of("setsw.reachtop", "reach_top"),
        vec!["d:std.resources.Clock".to_string()],
        "the top carries the reach through the helper, under the key the declaring item minted"
    );
    let top = row_in(&graph.item_registry, "setsw.reachtop", "reach_top");
    assert!(
        top.resource_requirements.is_empty(),
        "the reach does not enter the declared field: {:?}",
        top.resource_requirements
            .iter()
            .map(|rr| rr.binding_name.clone())
            .collect::<Vec<String>>()
    );
}

#[test]
fn a_parameter_default_effect_reaches_the_purity_row_not_service_names() {
    let sources: Rc<im::Vector<Rc<SourceFile>>> = Rc::new(im::vector![
        source(
            "std/resources.dag",
            "module std.resources\nresource Clock {\n  kind: Observation\n  mode: Read\n  acquire {}\n  release {}\n}\n",
        ),
        source(
            "setsw/defleaf.dag",
            "module setsw.defleaf\nfn reach_leaf(tag: String) -> String\n  uses clk: std.resources.Clock\n{ tag }\n",
        ),
        source(
            "setsw/defhelper.dag",
            "module setsw.defhelper\nimport setsw.defleaf { reach_leaf }\nservice setsw.Probe {\n  operation Ping {\n    input { tag: String }\n    output { line: String from \"stdout\" }\n    readonly\n    transport shell { argv: [\"echo\", \"{tag}\"] }\n    exit {\n      0 => Unit\n    }\n  }\n}\nfn helper(\n  tag: String = setsw.Probe.Ping(tag: \"d\").line,\n  seed: String = reach_leaf(\"s\")\n) -> String { tag }\n",
        ),
        source(
            "setsw/deftop.dag",
            "module setsw.deftop\nimport setsw.defhelper { helper }\nfn top() -> String { helper(tag: \"t\", seed: \"u\") }\n",
        ),
    ]);
    let resolved = compile_to_resolved(sources);
    let graph = resolved
        .graph
        .clone()
        .expect("the four-source closure resolves");
    let reached_keys_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .reached_effects
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    };
    let services_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .service_names
            .iter()
            .cloned()
            .collect()
    };
    assert_eq!(
        services_of("setsw.defhelper", "helper"),
        Vec::<String>::new(),
        "service_names keeps main's meaning: a service reached only through a parameter default \
         never enters it, so no emission decision -- async prefix, service parameters, the \
         effectful self-recursion and generic walls -- can be reached by a default"
    );
    assert_eq!(
        reached_keys_of("setsw.defhelper", "helper"),
        vec![
            "s:m:setsw.defhelper:setsw.Probe".to_string(),
            "d:std.resources.Clock".to_string()
        ],
        "the purity reach carries BOTH effects the helper reaches only through parameter defaults"
    );
    assert_eq!(
        services_of("setsw.deftop", "top"),
        Vec::<String>::new(),
        "the caller's service_names stay body-only too: it passes both arguments and emits \
         nothing that needs the service"
    );
    assert_eq!(
        reached_keys_of("setsw.deftop", "top"),
        vec![
            "s:m:setsw.defhelper:setsw.Probe".to_string(),
            "d:std.resources.Clock".to_string()
        ],
        "the caller inherits the whole reach from the helper's defaults even though it passes both arguments"
    );
    let top = row_in(&graph.item_registry, "setsw.deftop", "top");
    assert!(
        top.resource_requirements.is_empty(),
        "a default's reach does not enter the declared field: {:?}",
        top.resource_requirements
            .iter()
            .map(|rr| rr.binding_name.clone())
            .collect::<Vec<String>>()
    );
}

#[test]
fn a_function_passed_as_a_value_marks_the_row_undetermined_whereas_a_pure_lambda_stays_complete() {
    // The interpreter's purity admission (DemandShareReach::node in
    // v1_compiler_v1_interpreter.rs) refuses a function value binding used as a value: it
    // cannot judge what that value will be called with. The analysis walk now records the same
    // fact on the row, so a reader never takes an empty reach as proof. A lambda whose body has
    // no call is not a call at all, so `map` over a pure lambda stays complete with no effects,
    // and an ordinary effect-free chain of ordinary functions stays complete with no effects.
    let sources: Rc<im::Vector<Rc<SourceFile>>> = Rc::new(im::vector![
        source(
            "setsw/valleaf.dag",
            "module setsw.valleaf\nfn pure(tag: String) -> String { tag }\n",
        ),
        source(
            "setsw/valapply.dag",
            "module setsw.valapply\nfn apply(f: fn(String) -> String, tag: String) -> String { f(tag: tag) }\n",
        ),
        source(
            "setsw/valtop.dag",
            "module setsw.valtop\nimport setsw.valleaf { pure }\nimport setsw.valapply { apply }\nservice setsw.Probe {\n  operation Ping {\n    input { tag: String }\n    output { line: String from \"stdout\" }\n    readonly\n    transport shell { argv: [\"echo\", \"{tag}\"] }\n    exit {\n      0 => Unit\n    }\n  }\n}\nfn pass(tag: String) -> String { apply(f: pure, tag: tag) }\nfn mapped(xs: List<String>) -> List<String> { xs |> map(x => x) }\nfn chain(n: Int) -> Int { twice(n) + 1 }\nfn twice(n: Int) -> Int { n * 2 }\nfn calls_service(tag: String) -> String { setsw.Probe.Ping(tag: tag).line }\nfn mapping_effectful(xs: List<String>) -> List<String> { xs |> map(x => setsw.Probe.Ping(tag: x).line) }\nfn calls_mapping_effectful(xs: List<String>) -> List<String> { mapping_effectful(xs: xs) }\n",
        ),
    ]);
    let resolved = compile_to_resolved(sources);
    let graph = resolved
        .graph
        .clone()
        .expect("the three-module closure resolves");
    let reached_keys_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .reached_effects
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    };
    let causes_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .reached_effects
            .iter()
            .filter_map(|entry| match &**entry {
                v1_compiler::v1_compiler_infer_items::ReachedEffect::UndeterminedEffect {
                    cause,
                    ..
                } => Some(cause.clone()),
                _ => None,
            })
            .collect()
    };
    assert_eq!(
        causes_of("setsw.valapply", "apply"),
        vec!["function_value_call".to_string()],
        "a call through a callable parameter is recorded as undetermined on the declaring row"
    );
    assert_eq!(
        reached_keys_of("setsw.valtop", "pass"),
        vec![
            "u:setsw.valapply.apply:function_value_call".to_string(),
            "u:setsw.valtop.pass:function_referenced_as_value:pure".to_string()
        ],
        "a function named as an ARGUMENT is not a call, so its effects were invisible to the walk; \
         the row now says undetermined for that reference and inherits the callee's own undetermined reach"
    );
    assert!(
        reached_keys_of("setsw.valtop", "mapped").is_empty(),
        "map over a pure lambda is not a call whose effects are unknown: {:?}",
        reached_keys_of("setsw.valtop", "mapped")
    );
    assert!(
        reached_keys_of("setsw.valtop", "chain").is_empty()
            && reached_keys_of("setsw.valtop", "twice").is_empty()
            && reached_keys_of("setsw.valleaf", "pure").is_empty(),
        "an effect-free chain of ordinary functions stays complete with no effects: {:?} {:?} {:?}",
        reached_keys_of("setsw.valtop", "chain"),
        reached_keys_of("setsw.valtop", "twice"),
        reached_keys_of("setsw.valleaf", "pure")
    );
    assert_eq!(
        reached_keys_of("setsw.valtop", "mapping_effectful"),
        vec!["s:m:setsw.valtop:setsw.Probe".to_string()],
        "a lambda's body is walked: the effect it reaches marks the function that owns the lambda"
    );
    assert_eq!(
        reached_keys_of("setsw.valtop", "calls_mapping_effectful"),
        vec!["s:m:setsw.valtop:setsw.Probe".to_string()],
        "and the caller of that function inherits it"
    );
    let service_call = row_in(&graph.item_registry, "setsw.valtop", "calls_service");
    assert_eq!(
        service_call
            .service_names
            .iter()
            .cloned()
            .collect::<Vec<String>>(),
        vec!["setsw.Probe".to_string()],
        "the receiver authority still feeds the emission field"
    );
    assert_eq!(
        reached_keys_of("setsw.valtop", "calls_service"),
        vec!["s:m:setsw.valtop:setsw.Probe".to_string()],
        "the semantics authority feeds the purity reach; the two agree on a plain service method call"
    );
}

#[test]
fn a_service_named_as_a_value_marks_the_row_and_its_caller_undetermined() {
    // DemandShareReach::node in v1_interpreter.rs refuses `a service referenced as a value`
    // (VarBindingKind::ServiceValueBinding, produced by the qualified service spine projection in
    // v1.compiler.infer): it cannot say what the receiver will be asked to do. The walk now
    // records that fact on the row instead of dropping the reference. service_names stays empty,
    // so no emission decision follows from a service merely named.
    let sources: Rc<im::Vector<Rc<SourceFile>>> = Rc::new(im::vector![
        source(
            "setsw/svcdecl.dag",
            "module setsw.svcdecl\nservice setsw.Probe {\n  operation Ping {\n    input { tag: String }\n    output { line: String from \"stdout\" }\n    readonly\n    transport shell { argv: [\"echo\", \"{tag}\"] }\n    exit {\n      0 => Unit\n    }\n  }\n}\n",
        ),
        source(
            "setsw/svctop.dag",
            "module setsw.svctop\nimport setsw.svcdecl { setsw.Probe }\nfn takes(svc: setsw.Probe, tag: String) -> String { tag }\nfn ref_it(tag: String) -> String { takes(svc: setsw.Probe, tag: tag) }\nfn top(tag: String) -> String { ref_it(tag: tag) }\n",
        ),
    ]);
    let resolved = compile_to_resolved(sources);
    let graph = resolved
        .graph
        .clone()
        .expect("the two-module closure resolves");
    let reached_keys_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .reached_effects
            .iter()
            .map(|entry| entry.key().clone())
            .collect()
    };
    let services_of = |module: &str, decl: &str| -> Vec<String> {
        row_in(&graph.item_registry, module, decl)
            .service_names
            .iter()
            .cloned()
            .collect()
    };
    assert_eq!(
        reached_keys_of("setsw.svctop", "ref_it"),
        vec!["u:setsw.svctop.ref_it:service_referenced_as_value:setsw.Probe".to_string()],
        "the enclosing function records the service it names as an argument"
    );
    assert_eq!(
        reached_keys_of("setsw.svctop", "top"),
        vec!["u:setsw.svctop.ref_it:service_referenced_as_value:setsw.Probe".to_string()],
        "the caller inherits it, so the undetermined reach never reads as pure above the reference"
    );
    assert_eq!(
        reached_keys_of("setsw.svctop", "takes"),
        Vec::<String>::new(),
        "a service-TYPED parameter is a binding, not a reference to a service value: nothing to record"
    );
    assert_eq!(
        services_of("setsw.svctop", "ref_it"),
        Vec::<String>::new(),
        "a service named as a value never enters the emission field"
    );
}

type CarriedEdges = im::HashMap<
    String,
    Rc<
        im::HashMap<
            String,
            Rc<im::Vector<Rc<v1_compiler::v1_compiler_infer_service::MarkedCalleeEdge>>>,
        >,
    >,
>;

fn carried_edge_entry(carried: &CarriedEdges, module: &str, decl: &str) -> Vec<String> {
    let inner = carried
        .get(module)
        .unwrap_or_else(|| panic!("no carried entry for module '{module}'"));
    let key = format!("{module}.{decl}");
    inner
        .get(&key)
        .unwrap_or_else(|| panic!("no carried entry for '{key}'"))
        .iter()
        .map(|marked| {
            use v1_compiler::v1_compiler_infer_service::CalleeEdge;
            match &*marked.edge {
                CalleeEdge::ResolvedCallee { identity, .. } => {
                    format!("{}.{}", identity.owner_module_path, identity.decl_name)
                }
                CalleeEdge::PrimitiveCallee => "primitive".to_string(),
                CalleeEdge::FunctionValueCallee { .. } => "function_value".to_string(),
                CalleeEdge::LocalBindingCallee { name, .. } => format!("binding:{name}"),
                CalleeEdge::UnresolvedCallee { spelling, .. } => format!("unresolved:{spelling}"),
                CalleeEdge::ValueReferenceCallee { name, .. } => format!("value:{name}"),
                CalleeEdge::ServiceReferenceCallee { name, .. } => format!("service:{name}"),
                CalleeEdge::PlainMethodCallee { name, .. } => format!("method:{name}"),
            }
        })
        .collect()
}

fn carried_body_bearing_items(
    carried: &CarriedEdges,
    modules: &im::Vector<Rc<v1_compiler::v1_compiler_infer_items::TypedModule>>,
    source_indices: &Rc<im::HashMap<String, Rc<v1_compiler::v1_std_core::NewlineIndex>>>,
) -> Vec<String> {
    let mut missing = Vec::new();
    for typed in modules {
        let module_name = v1_compiler::v1_std_core::authored_name_at(
            source_indices.clone(),
            typed.module.clone(),
        );
        for item in typed.items.iter() {
            if item.body.is_none() {
                continue;
            }
            let decl_name =
                v1_compiler::v1_std_core::authored_name_at(source_indices.clone(), item.clone());
            let key = v1_compiler::v1_std_core::callable_identity(Rc::new(
                v1_compiler::v1_std_core::DeclaredCallableIdentity {
                    owner_module_path: module_name.clone(),
                    decl_name: decl_name.clone(),
                },
            ));
            let carried_here = carried
                .get(&module_name)
                .map(|inner| inner.contains_key(&key))
                .unwrap_or(false);
            if !carried_here {
                missing.push(key);
            }
        }
    }
    missing
}

#[test]
fn the_carried_callee_edges_arrive_for_every_bodied_declaration_on_both_routes() {
    let sources: Rc<im::Vector<Rc<SourceFile>>> = Rc::new(im::vector![
        source(
            "pc/carrier1.dag",
            "module pc.carrier1\nfn constant() -> String { \"c\" }\nfn inner(x: String) -> String { x }\nfn wrap(x: String) -> String { inner(x: x) }\n",
        ),
        source(
            "pc/carrier2.dag",
            "module pc.carrier2\nfn other() -> String { \"o\" }\n",
        ),
    ]);
    let frontend = v1_compiler::v1_compiler_compile::front_end_sources(sources.clone());
    let graph = frontend
        .graph
        .clone()
        .expect("the two-module closure parses");
    let pass = v1_compiler::v1_compiler_infer::typecheck_scoped(
        graph.clone(),
        frontend.source_indices.clone(),
        frontend.intern_table.clone(),
        Rc::new(v1_compiler::v1_compiler_infer::DeclarationScope::EveryDeclaration),
        false,
        Rc::new(im::Vector::new()),
        Rc::new(im::Vector::new()),
    );
    assert!(
        carried_body_bearing_items(
            &pass.callee_edges_by_module,
            &pass.graph.modules,
            &frontend.source_indices
        )
        .is_empty(),
        "the compile route carries an entry for every body-bearing declaration"
    );
    assert!(
        carried_edge_entry(&pass.callee_edges_by_module, "pc.carrier1", "constant").is_empty(),
        "a body with no callee still carries its entry, empty"
    );
    assert_eq!(
        carried_edge_entry(&pass.callee_edges_by_module, "pc.carrier1", "wrap"),
        vec!["pc.carrier1.inner".to_string()],
        "the carried entry is the edge the pass walks"
    );

    let intern =
        v1_compiler::v1_compiler_infer::seed_kernel_intern_table(frontend.intern_table.clone());
    let symbol_index = v1_compiler::v1_compiler_infer::build_symbol_index_census(
        graph.modules.clone(),
        frontend.source_indices.clone(),
    );
    let global_variant_base = v1_compiler::v1_compiler_infer::build_global_bare_variant_locals(
        symbol_index.global_bare.clone(),
        frontend.source_indices.clone(),
    );
    let slots: Vec<v1_compiler::cli_run::TypedSlot> = graph
        .modules
        .iter()
        .cloned()
        .map(|resolved| {
            (
                Rc::new(im::Vector::new()),
                v1_compiler::v1_compiler_infer::typecheck_module(
                    resolved,
                    Rc::new(im::HashMap::<
                        String,
                        Rc<v1_compiler::v1_compiler_infer_items::TypedModule>,
                    >::new()),
                    Rc::new(im::HashMap::<
                        String,
                        Rc<v1_compiler::v1_compiler_infer::VariantExportSurface>,
                    >::new()),
                    frontend.source_indices.clone(),
                    intern.clone(),
                    symbol_index.clone(),
                    global_variant_base.clone(),
                    Rc::new(im::HashMap::<String, bool>::new()),
                ),
            )
        })
        .collect();
    let (assembled, _demands, carried) = v1_compiler::cli_run::finish_resolved_graph_assembly(
        slots.into_iter(),
        graph.modules.iter().cloned(),
        frontend.source_indices.clone(),
    )
    .expect("the two-module assembly assembles");
    assert!(
        carried_body_bearing_items(&carried, &assembled.modules, &frontend.source_indices)
            .is_empty(),
        "the assembly route carries an entry for every body-bearing declaration"
    );
    assert!(
        carried_edge_entry(&carried, "pc.carrier1", "constant").is_empty(),
        "the assembly route carries the zero-edge body's entry, empty"
    );
    assert_eq!(
        carried_edge_entry(&carried, "pc.carrier1", "wrap"),
        vec!["pc.carrier1.inner".to_string()],
        "the assembly route's carried entry is the same edge the pass walks"
    );
}

#[test]
fn two_declarations_with_one_name_are_refused_on_the_compile_route_and_the_entry_route() {
    let duplicate_module = |module: &str, first: &str, second: &str| {
        format!(
            "module {module}\nfn apply(x: String) -> String {{ {first} }}\nfn apply(x: String) -> String {{ {second} }}\n"
        )
    };
    let duplicate_text = |first: &str, second: &str| {
        let resolved = compile_to_resolved(Rc::new(im::vector![source(
            "pc/dup.dag",
            &duplicate_module("pc.dup", first, second),
        )]));
        resolved
            .diagnostics
            .iter()
            .map(|node| v1_compiler::v1_std_core::diagnostic_to_message(node.diagnostic.clone()))
            .filter(|message| message.contains("duplicate declaration"))
            .collect::<Vec<String>>()
    };
    for (first, second) in [("\"c\"", "x"), ("x", "\"c\"")] {
        let messages = duplicate_text(first, second);
        assert!(
            !messages.is_empty(),
            "the compile route refuses the second 'apply' in both orders: {messages:?}"
        );
    }

    let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("target")
        .join(format!("gunbc-dup-decl-{}", std::process::id()));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("pc")).unwrap();
    std::fs::write(dir.join("pc/a.dag"), duplicate_module("pc.a", "\"c\"", "x")).unwrap();
    std::fs::write(dir.join("pc/b.dag"), duplicate_module("pc.b", "x", "\"c\"")).unwrap();
    let root = dir.to_string_lossy().into_owned();
    let roots = [root.clone()];
    for name in ["pc/a.dag", "pc/b.dag"] {
        let entry = format!("{root}/{name}");
        let refusal = v1_compiler::cli_run::resolve_entry_graph(&roots, &entry)
            .err()
            .unwrap_or_else(|| {
                panic!("the entry route accepted the duplicate declaration in {name}")
            });
        assert!(
            refusal.contains("duplicate declaration 'apply'"),
            "the entry route refuses the second 'apply' in {name}: {refusal}"
        );
    }
    let _ = std::fs::remove_dir_all(&dir);
}

#[test]
fn a_replaced_name_declared_twice_is_refused_at_both_authored_places_on_both_routes() {
    // `v2.lens.module_graph.running_program_source_closure` is one of the two names the
    // realization rows REPLACE in its declaring module (`compiler_realization_rows`,
    // `src/v1/04_infer.dag`): `compiler_realized_synthesized_items` drops every authored item
    // under a replaced name and puts one synthesized (or withheld-carrier) item in its place.
    // So the typed module the assembly assembles carries ONE item where the source carries two.
    // The compile route censuses the authored nodes and refuses; an assembly that censused the
    // typed modules never sees the duplicate at all. Both now census the authored input, and the
    // refusal names both authored places -- one diagnostic per authored declaration, each with
    // its own span.
    let fixtures = [(
        "v2/lens/module_graph.dag",
        "running_program_source_closure",
        [2usize, 3],
        "module v2.lens.module_graph\nfn running_program_source_closure() -> List<String> { [\"a\"] }\nfn running_program_source_closure() -> List<String> { [\"b\"] }\n",
    )];
    for (path, name, lines, module_text) in fixtures {
        let resolved = compile_to_resolved(Rc::new(im::vector![source(path, module_text)]));
        let places: Vec<String> = resolved
            .diagnostics
            .iter()
            .filter_map(|node| match node.diagnostic.as_ref() {
                v1_compiler::v1_std_core::CompilerDiagnostic::DuplicateDeclaration {
                    name: dup,
                    span,
                    ..
                } if dup == name => Some(format!("{}:{}", span.file, span.start)),
                _ => None,
            })
            .collect();
        assert_eq!(
            places.len(),
            2,
            "the compile route refuses both authored declarations of '{name}': {places:?}"
        );
        assert_ne!(
            places[0], places[1],
            "the two refusals carry two different authored places"
        );

        let dir = std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("target")
            .join(format!("gunbc-dup-replaced-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        let file = dir.join(path);
        std::fs::create_dir_all(file.parent().unwrap()).unwrap();
        std::fs::write(&file, module_text).unwrap();
        let root = dir.to_string_lossy().into_owned();
        let entry = file.to_string_lossy().into_owned();
        let refusal = v1_compiler::cli_run::resolve_entry_graph(&[root], &entry)
            .err()
            .unwrap_or_else(|| {
                panic!("the entry route accepted two declarations of the replaced name '{name}'")
            });
        assert!(
            refusal.contains(&format!("duplicate declaration '{name}'")),
            "the entry route refuses the duplicate of the replaced name '{name}': {refusal}"
        );
        let file_name = path.rsplit('/').next().unwrap();
        let named = lines
            .iter()
            .filter(|line| refusal.contains(&format!("{file_name}:{line}:")))
            .count();
        assert_eq!(
            named, 2,
            "the entry-route refusal names both authored places of '{name}': {refusal}"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }
}
