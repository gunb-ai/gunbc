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
