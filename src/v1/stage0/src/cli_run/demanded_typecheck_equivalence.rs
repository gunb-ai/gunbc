use crate::v1_compiler_infer::{self as infer, DeclarationDemand};
use crate::v1_std_core::{
    authored_name_at, build_newline_index, empty_intern_table, module_items, qualified_last_segment,
};
use std::collections::HashSet;
use std::rc::Rc;

fn closure_of(entry: &str) -> Vec<Rc<crate::v1_compiler_compile::SourceFile>> {
    closure_of_scoped(entry, &["dag".to_string()])
}

pub(super) fn closure_of_scoped(
    entry: &str,
    source_roots: &[String],
) -> Vec<Rc<crate::v1_compiler_compile::SourceFile>> {
    let root = corpus_root();
    let seed = Rc::new(crate::v1_compiler_compile::SourceFile {
        path: entry.to_string(),
        content: std::fs::read_to_string(root.join(entry)).unwrap(),
    });
    let mut v =
        super::entry_resolve::resolve_seeded_compile_closure(vec![seed], source_roots).unwrap();
    v.sort_by(|a, b| a.path.cmp(&b.path));
    v
}

#[test]
fn demanded_set_types_every_demanded_declaration_as_a_full_typecheck_does() {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(body)
        .unwrap()
        .join()
        .unwrap();
}

fn body() {
    let sources = closure_of("dag/std/pareto.dag");
    let mut intern = empty_intern_table();
    let mut parsed = Vec::new();
    let mut si = crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_std_core::NewlineIndex>>();
    for s in &sources {
        let idx = build_newline_index(s.path.clone(), s.content.clone());
        si = crate::v1_rt::rc_map_insert(si, s.path.clone(), idx.clone());
        let toks = crate::v1_compiler_tokenize::tokenize_module(
            s.content.clone(),
            s.path.clone(),
            crate::extdeps_languages_dag_syntax::dag_parse_environment(),
        );
        let p = crate::v1_compiler_parse::parse_with_table(
            toks,
            crate::v1_rt::rc_map_insert(
                crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_std_core::NewlineIndex>>(),
                idx.file.clone(),
                idx.clone(),
            ),
            intern.clone(),
        );
        intern = p.intern_table.clone();
        parsed.push(
            p.result
                .module
                .clone()
                .unwrap_or_else(|| panic!("parse {}", s.path)),
        );
    }
    let graph = crate::v1_compiler_resolve::resolve_modules(Rc::new(parsed.into()), si.clone());
    let entry_module = graph.modules.last().unwrap().clone();
    let seeds: Vec<String> = module_items(entry_module.module.clone())
        .iter()
        .filter(|i| i.body.is_some() && !i.params.is_empty())
        .map(|i| authored_name_at(si.clone(), i.clone()))
        .take(1)
        .collect();
    assert!(!seeds.is_empty(), "entry module has no function to demand");
    let names =
        infer::demanded_declaration_names(graph.modules.clone(), Rc::new(seeds.into()), si.clone());
    let demand = Rc::new(DeclarationDemand::OnlyDeclarations {
        names: names.clone(),
        realization: infer::inactive_realization(),
    });

    let mut full = (
        crate::v1_rt::rc_empty_map(),
        crate::v1_rt::rc_empty_map::<String, Rc<infer::VariantExportSurface>>(),
        crate::v1_rt::rc_empty_map::<String, bool>(),
    );
    let mut part = full.clone();
    let (mut skipped, mut compared) = (0usize, 0usize);
    for m in graph.modules.iter() {
        let f = infer::typecheck_module(
            m.clone(),
            full.0.clone(),
            full.1.clone(),
            si.clone(),
            intern.clone(),
            crate::v1_compiler_infer_env::empty_symbol_index(),
            crate::v1_rt::rc_empty_map(),
            full.2.clone(),
        );
        let p = infer::typecheck_module_demanded(
            m.clone(),
            part.0.clone(),
            part.1.clone(),
            si.clone(),
            intern.clone(),
            crate::v1_compiler_infer_env::empty_symbol_index(),
            crate::v1_rt::rc_empty_map(),
            part.2.clone(),
            demand.clone(),
            None,
            true,
            Rc::new(im::Vector::new()),
            Rc::new(im::Vector::new()),
        );
        assert_eq!(f.typed.items.len(), p.typed.items.len());
        for (fi, pi) in f.typed.items.iter().zip(p.typed.items.iter()) {
            if infer::declaration_demanded(demand.clone(), fi.clone(), si.clone()) {
                assert_eq!(
                    fi,
                    pi,
                    "demanded declaration {} typed differently",
                    authored_name_at(si.clone(), fi.clone())
                );
                compared += 1;
            } else {
                assert!(pi.body.is_none());
                skipped += 1;
            }
        }
        let fe: HashSet<String> = f.diagnostics.iter().map(|d| format!("{:?}", d)).collect();
        for d in p.diagnostics.iter() {
            assert!(
                fe.contains(&format!("{:?}", d)),
                "demanded typecheck raised a diagnostic the full typecheck did not: {:?}",
                d
            );
        }
        for (st, r) in [(&mut full, &f), (&mut part, &p)] {
            let t = r.typed.clone();
            let path = authored_name_at(si.clone(), t.module.clone());
            let vs = infer::build_variant_export_surface(t.clone(), st.1.clone(), si.clone());
            st.1 = crate::v1_rt::rc_map_insert(st.1.clone(), path.clone(), vs);
            st.2 = infer::equality_table_with_module(st.2.clone(), t.clone(), si.clone());
            st.0 = crate::v1_rt::rc_map_insert(st.0.clone(), path, t);
        }
    }
    assert!(
        skipped > 0,
        "vacuous: nothing was skipped ({compared} compared)"
    );
    assert!(compared > 0);
    eprintln!("demanded typecheck: {compared} items identical, {skipped} bodies skipped");
}


fn grain_fixture_graph() -> (
    Vec<Rc<crate::v1_compiler_compile::SourceFile>>,
    Rc<crate::v1_std_core::InternTable>,
    Rc<im::HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
    Rc<im::Vector<Rc<crate::v1_compiler_resolve::ResolvedModule>>>,
) {
    let (sources, intern, si, modules, _graph) =
        graph_from("dag/test/fixture/demanded_scope/declaration_grain.dag");
    (sources, intern, si, modules)
}

pub(super) fn graph_from(
    entry: &str,
) -> (
    Vec<Rc<crate::v1_compiler_compile::SourceFile>>,
    Rc<crate::v1_std_core::InternTable>,
    Rc<im::HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
    Rc<im::Vector<Rc<crate::v1_compiler_resolve::ResolvedModule>>>,
    Rc<crate::v1_compiler_resolve::ModuleGraph>,
) {
    graph_from_scoped(entry, &["dag".to_string()])
}

pub(super) fn graph_from_scoped(
    entry: &str,
    source_roots: &[String],
) -> (
    Vec<Rc<crate::v1_compiler_compile::SourceFile>>,
    Rc<crate::v1_std_core::InternTable>,
    Rc<im::HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
    Rc<im::Vector<Rc<crate::v1_compiler_resolve::ResolvedModule>>>,
    Rc<crate::v1_compiler_resolve::ModuleGraph>,
) {
    let sources = closure_of_scoped(entry, source_roots);
    let mut intern = empty_intern_table();
    let mut parsed = Vec::new();
    let mut si = crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_std_core::NewlineIndex>>();
    for s in &sources {
        let idx = build_newline_index(s.path.clone(), s.content.clone());
        si = crate::v1_rt::rc_map_insert(si, s.path.clone(), idx.clone());
        let toks = crate::v1_compiler_tokenize::tokenize_module(
            s.content.clone(),
            s.path.clone(),
            crate::extdeps_languages_dag_syntax::dag_parse_environment(),
        );
        let p = crate::v1_compiler_parse::parse_with_table(
            toks,
            crate::v1_rt::rc_map_insert(
                crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_std_core::NewlineIndex>>(),
                idx.file.clone(),
                idx.clone(),
            ),
            intern.clone(),
        );
        intern = p.intern_table.clone();
        parsed.push(
            p.result
                .module
                .clone()
                .unwrap_or_else(|| panic!("parse {}", s.path)),
        );
    }
    let graph = crate::v1_compiler_resolve::resolve_modules(Rc::new(parsed.into()), si.clone());
    (sources, intern, si, graph.modules.clone(), graph)
}

fn route_messages(
    graph: &Rc<crate::v1_compiler_resolve::ModuleGraph>,
    intern: &Rc<crate::v1_std_core::InternTable>,
    si: &Rc<im::HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
    requested: &[&str],
) -> Vec<String> {
    let scope = if requested.is_empty() {
        Rc::new(infer::DeclarationScope::EveryDeclaration)
    } else {
        Rc::new(infer::DeclarationScope::ReachableFrom {
            requested: Rc::new(requested.iter().map(|s| s.to_string()).collect()),
        })
    };
    let pass = infer::typecheck_scoped(
        graph.clone(),
        si.clone(),
        intern.clone(),
        scope,
        true,
        Rc::new(im::Vector::new()),
        Rc::new(im::Vector::new()),
    );
    pass.graph
        .diagnostics
        .iter()
        .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
        .collect()
}

pub(super) fn grain_demand(
    modules: &Rc<im::Vector<Rc<crate::v1_compiler_resolve::ResolvedModule>>>,
    seeds: &[&str],
    si: &Rc<im::HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
) -> Rc<DeclarationDemand> {
    let seeds: Rc<im::Vector<String>> = Rc::new(
        seeds
            .iter()
            .map(|s| s.to_string())
            .collect::<im::Vector<String>>(),
    );
    let census = infer::build_symbol_index_census(modules.clone(), si.clone());
    let realization = infer::realization_of(modules.clone(), seeds.clone(), census, si.clone());
    Rc::new(DeclarationDemand::OnlyDeclarations {
        names: realization.realized.clone(),
        realization: realization.clone(),
    })
}

fn grain_typecheck(
    modules: &Rc<im::Vector<Rc<crate::v1_compiler_resolve::ResolvedModule>>>,
    intern: &Rc<crate::v1_std_core::InternTable>,
    si: &Rc<im::HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
    demand: Rc<DeclarationDemand>,
) -> Vec<String> {
    let mut parents = crate::v1_rt::rc_empty_map::<String, Rc<infer::TypedModule>>();
    let mut surfaces = crate::v1_rt::rc_empty_map::<String, Rc<infer::VariantExportSurface>>();
    let mut equality = crate::v1_rt::rc_empty_map::<String, bool>();
    let mut messages = Vec::new();
    for m in modules.iter() {
        let r = infer::typecheck_module_demanded(
            m.clone(),
            parents.clone(),
            surfaces.clone(),
            si.clone(),
            intern.clone(),
            crate::v1_compiler_infer_env::empty_symbol_index(),
            crate::v1_rt::rc_empty_map(),
            equality.clone(),
            demand.clone(),
            None,
            true,
            Rc::new(im::Vector::new()),
            Rc::new(im::Vector::new()),
        );
        for d in r.diagnostics.iter() {
            messages.push(crate::v1_std_core::diagnostic_to_message(
                d.diagnostic.clone(),
            ));
        }
        let t = r.typed.clone();
        let path = authored_name_at(si.clone(), t.module.clone());
        let vs = infer::build_variant_export_surface(t.clone(), surfaces.clone(), si.clone());
        surfaces = crate::v1_rt::rc_map_insert(surfaces.clone(), path.clone(), vs);
        equality = infer::equality_table_with_module(equality.clone(), t.clone(), si.clone());
        parents = crate::v1_rt::rc_map_insert(parents.clone(), path, t);
    }
    messages
}

fn fixture_module_messages(messages: &[String], needle: &str) -> Vec<String> {
    messages
        .iter()
        .filter(|m| m.contains(needle))
        .cloned()
        .collect()
}

#[test]
fn declaration_grain_realizes_only_what_a_demanded_declaration_names() {
    let (_sources, _intern, si, modules) = grain_fixture_graph();
    let demand = grain_demand(&modules, &["reached_entry"], &si);
    let realization = match &*demand {
        DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
        DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
    };
    assert!(
        realization.realized.contains_key("reached_entry"),
        "the seed is realized"
    );
    assert!(
        realization.realized.contains_key("GrainPoint"),
        "a type the entry names is realized"
    );
    assert!(
        !realization.realized.contains_key("UnreachedBrokenShape"),
        "a type nothing names must not be realized: {:?}",
        realization.realized.keys().collect::<Vec<_>>()
    );
    assert!(
        !realization.realized.contains_key("broken_entry"),
        "an unreached entry is not realized"
    );
    assert!(
        realization.declared.contains_key("UnreachedBrokenShape"),
        "the unrealized type is still DECLARED -- that is what makes crossing out a refusal, not an absence"
    );
}

#[test]
fn declaration_grain_leaves_an_unreached_broken_declaration_unseen() {
    let (_sources, intern, si, modules) = grain_fixture_graph();
    let full = grain_typecheck(
        &modules,
        &intern,
        &si,
        Rc::new(DeclarationDemand::AllDeclarations),
    );
    let broken_full = fixture_module_messages(&full, "TypeNobodyDeclares");
    assert!(
        !broken_full.is_empty(),
        "the whole-closure typecheck must refuse the broken type at all: {full:?}"
    );
    let grain = grain_typecheck(
        &modules,
        &intern,
        &si,
        grain_demand(&modules, &["reached_entry"], &si),
    );
    assert!(
        fixture_module_messages(&grain, "TypeNobodyDeclares").is_empty(),
        "a declaration no demanded declaration names must not be realized, yet was: {grain:?}"
    );
    assert!(
        fixture_module_messages(&grain, "DeclarationRealizationGap").is_empty(),
        "realizing less must not manufacture a gap in a module that reads nothing it did not realize: {grain:?}"
    );
}

#[test]
fn declaration_grain_still_refuses_a_reachable_error() {
    let (_sources, intern, si, modules) = grain_fixture_graph();
    let grain = grain_typecheck(
        &modules,
        &intern,
        &si,
        grain_demand(&modules, &["broken_entry"], &si),
    );
    assert!(
        !fixture_module_messages(&grain, "TypeNobodyDeclares").is_empty(),
        "demanding the entry that names the broken type must refuse it: {grain:?}"
    );
}

#[test]
fn a_read_outside_the_realized_set_refuses_typed() {
    let (_sources, _intern, si, modules) = grain_fixture_graph();
    let seeds: Rc<im::Vector<String>> = Rc::new(im::vector!["reached_entry".to_string()]);
    let census = infer::build_symbol_index_census(modules.clone(), si.clone());
    let realization = infer::realization_of(modules.clone(), seeds, census, si.clone());
    let edges: Rc<im::Vector<Rc<infer::RealizationEdge>>> = Rc::new(im::vector![
        Rc::new(infer::RealizationEdge {
            reader: "inhabitance_row".to_string(),
            name: "GrainPoint".to_string(),
            span: Rc::new(crate::v1_std_core::SourceSpan {
                file: "test.dag".to_string(),
                start: 0,
                end: 1
            }),
        }),
        Rc::new(infer::RealizationEdge {
            reader: "global_bare_lookup".to_string(),
            name: "UnreachedBrokenShape".to_string(),
            span: Rc::new(crate::v1_std_core::SourceSpan {
                file: "test.dag".to_string(),
                start: 0,
                end: 1
            }),
        }),
        Rc::new(infer::RealizationEdge {
            reader: "global_bare_lookup".to_string(),
            name: "NameNoModuleDeclares".to_string(),
            span: Rc::new(crate::v1_std_core::SourceSpan {
                file: "test.dag".to_string(),
                start: 0,
                end: 1
            }),
        }),
    ]);
    let diags = infer::realization_audit(
        realization,
        edges,
        "test.fixture.demanded_scope.declaration_grain".to_string(),
    );
    let messages: Vec<String> = diags
        .iter()
        .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
        .collect();
    assert_eq!(
        messages.len(),
        1,
        "exactly the declared-but-unrealized read refuses; realized reads and never-declared names stay silent: {messages:?}"
    );
    assert!(
        messages[0].contains("UnreachedBrokenShape") && messages[0].contains("global_bare_lookup"),
        "the refusal names the declaration and the reading check that asked: {}",
        messages[0]
    );
}

#[test]
fn realization_edges_producer_drives_active_audit_for_a_deep_only_read() {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(realization_edges_producer_body)
        .unwrap()
        .join()
        .unwrap();
}

fn realization_edges_producer_body() {
    let (_sources, _intern, si, modules, _graph) =
        graph_from("dag/test/fixture/demanded_scope/realization_edges_producer.dag");
    let items: Vec<_> = modules
        .iter()
        .flat_map(|m| {
            module_items(m.module.clone())
                .iter()
                .cloned()
                .collect::<Vec<_>>()
        })
        .collect();
    let named = |seg: &str| {
        items
            .iter()
            .find(|it| qualified_last_segment(authored_name_at(si.clone(), (*it).clone())) == seg)
            .cloned()
            .unwrap_or_else(|| panic!("the fixture must declare {seg}"))
    };
    let carrier = named("GhostCarrier");

    let seeds: Rc<im::Vector<String>> = Rc::new(im::vector!["producer_entry".to_string()]);
    let edges = infer::realization_edges(carrier.clone(), si.clone());

    let families: [&str; 7] = [
        "spelled",
        "inhabitance_row",
        "algebra_row",
        "dispatch",
        "provider_demand",
        "effect_analysis",
        "global_bare_lookup",
    ];
    let expected: HashSet<String> = families.iter().map(|s| s.to_string()).collect();
    let ghost_readers: HashSet<String> = edges
        .iter()
        .filter(|e| qualified_last_segment(e.name.clone()) == "GhostDeepName")
        .map(|e| e.reader.clone())
        .collect();
    assert_eq!(
        ghost_readers, expected,
        "the deep-only name must be read by exactly the seven families and by no row-edge reader"
    );

    let realized_readers: HashSet<String> = edges
        .iter()
        .filter(|e| qualified_last_segment(e.name.clone()) == "RealizedRow")
        .map(|e| e.reader.clone())
        .collect();
    assert_eq!(
        realized_readers, expected,
        "the realized row read by the same deep walk must carry the same seven-family reader set"
    );
    let carrier_span = carrier.span.clone();
    assert!(
        edges
            .iter()
            .filter(|e| {
                let nm = qualified_last_segment(e.name.clone());
                nm == "GhostDeepName" || nm == "RealizedRow"
            })
            .all(|e| e.span == carrier_span),
        "each produced edge must carry the controlled declaration's own span"
    );

    let census = infer::build_symbol_index_census(modules.clone(), si.clone());
    let realization = infer::realization_of(modules.clone(), seeds, census, si.clone());

    assert!(
        infer::realization_enforcing(realization.clone()),
        "the control needs an active audit, not inactive_realization()"
    );
    assert!(
        realization.realized.contains_key("RealizedRow"),
        "the seed realizes the row GhostCarrier also reads: {:?}",
        realization.realized.keys().collect::<Vec<_>>()
    );
    assert!(
        realization.declared.contains_key("GhostDeepName")
            && !realization.realized.contains_key("GhostDeepName"),
        "GhostDeepName must be declared but unrealized for it to be the refusal"
    );

    let module_name = "test.fixture.demanded_scope.realization_edges_producer".to_string();
    let messages: Vec<String> =
        infer::realization_audit(realization.clone(), edges.clone(), module_name.clone())
            .iter()
            .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
            .collect();
    assert!(
        messages
            .iter()
            .any(|m| m.contains("GhostDeepName") && m.contains("spelled")),
        "the declared-but-unrealized deep read must refuse, naming a reader family: {messages:?}"
    );
    assert!(
        !messages.iter().any(|m| m.contains("RealizedRow")),
        "a read that IS realized must stay silent (the positive case): {messages:?}"
    );

    let empty_edges: Rc<im::Vector<Rc<infer::RealizationEdge>>> = Rc::new(im::vector![]);
    let empty_messages: Vec<String> =
        infer::realization_audit(realization.clone(), empty_edges, module_name.clone())
            .iter()
            .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
            .collect();
    assert!(
        empty_messages.is_empty(),
        "with the produced edges dropped the audit must be silent; a refusal means it is not the \
         producer's edges doing the work: {empty_messages:?}"
    );

    let without_dispatch: Rc<im::Vector<Rc<infer::RealizationEdge>>> = Rc::new(
        edges
            .iter()
            .filter(|e| {
                !(qualified_last_segment(e.name.clone()) == "GhostDeepName"
                    && e.reader == "dispatch")
            })
            .cloned()
            .collect::<im::Vector<_>>(),
    );
    let readers_wo_dispatch: HashSet<String> = without_dispatch
        .iter()
        .filter(|e| qualified_last_segment(e.name.clone()) == "GhostDeepName")
        .map(|e| e.reader.clone())
        .collect();
    let mut expected_wo = expected.clone();
    expected_wo.remove("dispatch");
    assert_eq!(
        readers_wo_dispatch, expected_wo,
        "dropping one family must leave six -- a producer that emits fewer trips assert (1): {readers_wo_dispatch:?}"
    );
}

#[test]
fn a_row_reached_only_through_an_alias_body_counts_reachable() {
    let (_sources, intern, si, modules) = grain_fixture_graph();
    let through_alias = grain_demand(&modules, &["grain_alias_entry"], &si);
    let realization = match &*through_alias {
        DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
        DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
    };
    assert!(
        realization.realized.contains_key("GrainAliasRow"),
        "the alias the entry spells is realized"
    );
    assert!(
        realization.realized.contains_key("GrainHiddenRow"),
        "the alias body is a row the type reader reads, so it must be realized: {:?}",
        realization.realized.keys().collect::<Vec<_>>()
    );
    let elsewhere = grain_demand(&modules, &["reached_entry"], &si);
    let plain = match &*elsewhere {
        DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
        DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
    };
    assert!(
        !plain.realized.contains_key("GrainHiddenRow"),
        "nothing reaches that row without the alias"
    );
    assert!(
        !plain.realized.contains_key("GrainAliasRow"),
        "and nothing reaches the alias either"
    );
    let messages = grain_typecheck(&modules, &intern, &si, through_alias);
    assert!(
        fixture_module_messages(&messages, "DeclarationRealizationGap").is_empty(),
        "reading the alias must not manufacture a gap for the row it expands to: {messages:?}"
    );
}

#[test]
fn a_row_named_only_through_a_demanded_signature_is_realized() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let (_sources, _intern, si, modules, _graph) =
                graph_from("dag/gunbc/auth/secret_ref_credential.dag");
            let demand = grain_demand(&modules, &["fetch_secret_ref_credential"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            assert!(
                realization.realized.contains_key("SecretCredentialFetch"),
                "the return row of a demanded signature is realized"
            );
            assert!(
                realization
                    .realized
                    .contains_key("SmResolvedVersionIdentityRefusal"),
                "the row an arm of that return row names, two modules away, is realized"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}


#[test]
fn service_op_surface_spelled_only_in_a_lambda_subject_is_realized() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let (_sources, intern, si, modules, graph) =
                graph_from("dag/test/claim/rest_exchange_replay.dag");
            let demand = grain_demand(&modules, &["rest_status_and_body_are_persistable"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            let service_realized = realization.realized.contains_key("test.RestReplay");
            let census = infer::build_symbol_index_census(modules.clone(), si.clone());
            let census_has_service = census.services.contains_key("test.RestReplay");
            let svc_probe = modules
                .iter()
                .flat_map(|m| module_items(m.module.clone()).iter().cloned().collect::<Vec<_>>())
                .find(|it| qualified_last_segment(it.name.clone()) == "RestReplay")
                .map(|it| {
                    (
                        it.name.clone(),
                        authored_name_at(si.clone(), it.clone()),
                        infer::declaration_demanded(demand.clone(), it.clone(), si.clone()),
                        realization.realized.contains_key("RestReplay"),
                    )
                });
            let svc_found = svc_probe.is_some();
            let (svc_name, svc_authored, svc_demanded, realized_bare) =
                svc_probe.unwrap_or((String::new(), String::new(), false, false));
            let demanded = route_messages(&graph, &intern, &si, &["rest_status_and_body_are_persistable"]);
            let closure = route_messages(&graph, &intern, &si, &[]);
            let surface: Vec<String> = demanded
                .iter()
                .filter(|m| {
                    m.contains("RestReplay")
                        && (m.contains("method surface") || m.contains("no declared frontier row"))
                })
                .cloned()
                .collect();
            let closure_surface: Vec<String> = closure
                .iter()
                .filter(|m| {
                    m.contains("RestReplay")
                        && (m.contains("method surface") || m.contains("no declared frontier row"))
                })
                .cloned()
                .collect();
            eprintln!(
                "SERVICE_OP_GRAIN entry=rest_status_and_body_are_persistable service_realized={} census_has_service={} svc_found={} svc_name={} svc_authored={} svc_demanded={} realized_bare={} demanded_refusals={} closure_refusals={} surface={:?}",
                service_realized,
                census_has_service,
                svc_found,
                svc_name,
                svc_authored,
                svc_demanded,
                realized_bare,
                surface.len(),
                closure_surface.len(),
                surface
            );
            assert!(
                census_has_service,
                "the census over graph.modules must contain the service; otherwise this witness is measuring directory exclusion, not the demand wave"
            );
            assert!(
                svc_found,
                "the service item must be present in its declaring module's item list"
            );
            assert!(
                svc_demanded,
                "the service item's authored key must pass declaration_demanded, else merge_scope_from_imports silently skips it and the op falls to the Primitive method-pipe"
            );
            assert!(
                realization.realized.contains_key(&svc_authored),
                "the service item's authored key must be in realized, the gate declaration_demanded applies to it: svc_authored={svc_authored:?}"
            );
            assert!(
                service_realized,
                "the service whose operation the demanded entry spells inside its lambda subject must be realized"
            );
            assert!(
                surface.iter().all(|m| closure_surface.contains(m)),
                "the demanded grain must refuse no method surface the full closure does not: demanded={surface:?} closure={closure_surface:?}"
            );
            assert!(
                closure_surface.is_empty(),
                "the full-closure grain must refuse no service method surface: closure={closure_surface:?}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn service_op_surface_spelled_in_an_entry_body_is_realized() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let (_sources, intern, si, modules, graph) =
                graph_from("dag/test/fixture/demanded_scope/service_op_grain.dag");
            let demand = grain_demand(&modules, &["service_op_spelled_in_entry_body"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            let service_realized = realization.realized.contains_key("test.RestReplay");
            let demanded = route_messages(&graph, &intern, &si, &["service_op_spelled_in_entry_body"]);
            let closure = route_messages(&graph, &intern, &si, &[]);
            let surface: Vec<String> = demanded
                .iter()
                .filter(|m| {
                    m.contains("RestReplay")
                        && (m.contains("method surface") || m.contains("no declared frontier row"))
                })
                .cloned()
                .collect();
            let closure_surface: Vec<String> = closure
                .iter()
                .filter(|m| {
                    m.contains("RestReplay")
                        && (m.contains("method surface") || m.contains("no declared frontier row"))
                })
                .cloned()
                .collect();
            eprintln!(
                "SERVICE_OP_GRAIN_BODY entry=service_op_spelled_in_entry_body service_realized={} demanded_refusals={} closure_refusals={} surface={:?}",
                service_realized,
                surface.len(),
                closure_surface.len(),
                surface
            );
            assert!(
                service_realized,
                "the service whose operation the demanded entry spells directly in its body must be realized"
            );
            assert!(
                surface.iter().all(|m| closure_surface.contains(m)),
                "the demanded grain must refuse no method surface the full closure does not: demanded={surface:?} closure={closure_surface:?}"
            );
            assert!(
                closure_surface.is_empty(),
                "the full-closure grain must refuse no service method surface: closure={closure_surface:?}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn service_op_surface_spelled_in_an_aligned_namespace_entry_body_is_realized() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let (_sources, intern, si, modules, graph) =
                graph_from("dag/test/fixture/demanded_scope/service_op_grain.dag");
            let demand =
                grain_demand(&modules, &["service_op_spelled_in_aligned_namespace_body"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            let service_realized = realization
                .realized
                .contains_key("service_op_grain_aligned_probe.SvcAligned");
            let demanded = route_messages(
                &graph,
                &intern,
                &si,
                &["service_op_spelled_in_aligned_namespace_body"],
            );
            let closure = route_messages(&graph, &intern, &si, &[]);
            let surface: Vec<String> = demanded
                .iter()
                .filter(|m| {
                    m.contains("SvcAligned")
                        && (m.contains("method surface") || m.contains("no declared frontier row"))
                })
                .cloned()
                .collect();
            let closure_surface: Vec<String> = closure
                .iter()
                .filter(|m| {
                    m.contains("SvcAligned")
                        && (m.contains("method surface") || m.contains("no declared frontier row"))
                })
                .cloned()
                .collect();
            eprintln!(
                "SERVICE_OP_GRAIN_ALIGNED entry=service_op_spelled_in_aligned_namespace_body service_realized={} demanded_refusals={} closure_refusals={} surface={:?}",
                service_realized,
                surface.len(),
                closure_surface.len(),
                surface
            );
            assert!(
                service_realized,
                "the namespace-aligned service whose operation the demanded entry spells directly in its body must be realized"
            );
            assert!(
                surface.iter().all(|m| closure_surface.contains(m)),
                "the demanded grain must refuse no method surface the full closure does not: demanded={surface:?} closure={closure_surface:?}"
            );
            assert!(
                closure_surface.is_empty(),
                "the full-closure grain must refuse no service method surface: closure={closure_surface:?}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}


#[test]
fn service_op_surface_in_the_pull_request_decode_witness_entry_is_realized() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let (_sources, intern, si, modules, graph) =
                graph_from("dag/test/claim/github_pull_request_decode_witness.dag");
            let demand = grain_demand(&modules, &["decoded_pull_request"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            let service_realized = realization.realized.contains_key("test.RestReplay")
                || realization.realized.contains_key("RestReplay");
            let demanded = route_messages(&graph, &intern, &si, &["decoded_pull_request"]);
            let closure = route_messages(&graph, &intern, &si, &[]);
            let surface: Vec<String> = demanded
                .iter()
                .filter(|m| {
                    m.contains("RestReplay")
                        && (m.contains("method surface") || m.contains("no declared frontier row"))
                })
                .cloned()
                .collect();
            let closure_surface: Vec<String> = closure
                .iter()
                .filter(|m| {
                    m.contains("RestReplay")
                        && (m.contains("method surface") || m.contains("no declared frontier row"))
                })
                .cloned()
                .collect();
            let with_bare = route_messages(&graph, &intern, &si, &["decoded_pull_request", "RestReplay"]);
            let with_dotted =
                route_messages(&graph, &intern, &si, &["decoded_pull_request", "test.RestReplay"]);
            let count_surface = |ms: &Vec<String>| {
                ms.iter()
                    .filter(|m| {
                        m.contains("RestReplay")
                            && (m.contains("method surface") || m.contains("no declared frontier row"))
                    })
                    .count()
            };
            let realized_bare = realization.realized.contains_key("RestReplay");
            let realized_dotted = realization.realized.contains_key("test.RestReplay");
            let census = infer::build_symbol_index_census(graph.modules.clone(), si.clone());
            let census_keys: Vec<String> = census
                .services
                .keys()
                .filter(|k| k.contains("RestReplay"))
                .cloned()
                .collect();
            let census_ops: Vec<String> = census
                .services
                .get("test.RestReplay")
                .map(|e| {
                    e.item
                        .children
                        .iter()
                        .map(|c| authored_name_at(si.clone(), c.clone()))
                        .collect()
                })
                .unwrap_or_default();
            eprintln!(
                "SERVICE_OP_GRAIN_WITNESS entry=decoded_pull_request service_realized={} realized_bare={} realized_dotted={} demanded_refusals={} closure_refusals={} seed_bare_refusals={} seed_dotted_refusals={} census_keys={:?} census_ops={:?} surface={:?}",
                service_realized,
                realized_bare,
                realized_dotted,
                surface.len(),
                closure_surface.len(),
                count_surface(&with_bare),
                count_surface(&with_dotted),
                census_keys,
                census_ops,
                surface
            );
            assert!(
                service_realized,
                "the service whose operation decoded_pull_request spells inside its witness-frame subject must be realized"
            );
            assert!(
                surface.iter().all(|m| closure_surface.contains(m)),
                "the demanded grain must refuse no method surface the full closure does not: demanded={surface:?} closure={closure_surface:?}"
            );
            assert!(
                closure_surface.is_empty(),
                "the full-closure grain must refuse no service method surface: closure={closure_surface:?}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn main_wet_one_evaluates_service_surface_on_the_run_grain() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let root = std::env::current_dir()
                .unwrap()
                .ancestors()
                .find(|d| d.join("dag").exists() && d.join("Cargo.toml").exists())
                .unwrap()
                .to_path_buf();
            std::env::set_current_dir(&root).unwrap();
            let source_roots = vec!["dag".to_string(), "src/v1".to_string(), "src/v2".to_string()];
            let requested = vec!["main_wet_one".to_string()];
            let (graph, source_indices) =
                match crate::cli_run::resolve_entry_graph_demand_acquired_scoped(
                    &source_roots,
                    "dag/gunbc/instruments/generated_artifact_gate.dag",
                    &requested,
                ) {
                    Ok(pair) => pair,
                    Err(cause) => {
                        panic!("main_wet_one resolve failed: {cause}");
                    }
                };
            let mode = crate::cli_run::execution_mode_for(None, false, false);
            let ctx =
                crate::cli_run::make_eval_context(graph.as_ref(), source_indices.clone(), mode);
            let run_args: Vec<(String, String)> = vec![(
                "path".to_string(),
                "provisioning/srv1/gunbc-ghrunner.sudoers".to_string(),
            )];
            let bound = match crate::cli_run::bind_run_args_for_entry(
                &ctx,
                "main_wet_one",
                &run_args,
            ) {
                Ok(b) => b,
                Err(message) => {
                    panic!("main_wet_one argv admission refused: {message}");
                }
            };
            let result = crate::v1_interpreter::run_in_context_with_args(
                &ctx,
                "main_wet_one",
                &bound,
                true,
            );
            eprintln!(
                "MAIN_WET ok={} err={:?}",
                result.is_ok(),
                result.as_ref().err().map(|e| format!("{e:?}"))
            );
            assert!(
                result.is_ok(),
                "main_wet_one must evaluate on the demanded run grain (production instrument, blocks #16251)"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}
#[test]
fn demanded_grain_realizes_service_op_surface_reached_via_lambda_subject() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let (_sources, intern, si, _modules, graph) =
                graph_from("dag/test/claim/rest_exchange_replay.dag");
            let entry = "rest_replay_missing_fixture_refuses_without_network_fallback";
            let realization = grain_demand(&graph.modules, &[entry], &si);
            assert!(
                matches!(
                    realization.as_ref(),
                    crate::v1_compiler_infer::DeclarationDemand::OnlyDeclarations { realization, .. }
                        if realization.realized.get("test.RestReplay").copied().unwrap_or(false)
                ),
                "reachable service must be realized under the demanded grain"
            );
            let closure_messages = grain_typecheck(
                &graph.modules,
                &intern,
                &si,
                Rc::new(crate::v1_compiler_infer::DeclarationDemand::AllDeclarations),
            );
            let demanded_messages = grain_typecheck(&graph.modules, &intern, &si, realization);
            let closure_refuses = sdo_observe_refusal_present(&closure_messages);
            let demanded_refuses = sdo_observe_refusal_present(&demanded_messages);
            assert_eq!(
                demanded_refuses, closure_refuses,
                "demanded grain must agree with closure grain on the RestReplay.Observe method surface"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

fn sdo_observe_refusal_present(messages: &[String]) -> bool {
    messages
        .iter()
        .any(|m| m.contains("RestReplay") && m.contains("Observe"))
}


fn scan_by_name_literals(text: &str) -> std::collections::BTreeSet<String> {
    let mut out = std::collections::BTreeSet::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != b'"' {
                j += 1;
            }
            let lit = &text[i + 1..j];
            if lit.starts_with("http_ingress_")
                && lit.bytes().all(|b| b.is_ascii_lowercase() || b == b'_')
            {
                out.insert(lit.to_string());
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn declared_key_row_names() -> std::collections::BTreeSet<String> {
    let text = std::fs::read_to_string(corpus_root().join("dag/gunbc/http_ingress.dag"))
        .expect("the declaring .dag file must exist");
    let start = text
        .find("data http_ingress_host_read_folds: List<String> = [")
        .expect("the declared key row must exist in the .dag");
    let end = text[start..]
        .find(']')
        .map(|e| start + e)
        .expect("the declared key row must close");
    scan_by_name_literals(&text[start..end])
}

#[test]
fn serve_entry_realizes_the_host_declared_key_row() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let row = declared_key_row_names();
            assert!(!row.is_empty(), "the declared key row must list the host's by-name folds");
            let (_sources, _intern, si, modules, _graph) =
                graph_from("dag/gunbc/roadmap/roadmap_ingress.dag");
            let demand = grain_demand(&modules, &["roadmap_ingress"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            let mut missing: Vec<String> = row
                .iter()
                .filter(|n| !realization.realized.contains_key(n.as_str()))
                .cloned()
                .collect();
            if !realization.realized.contains_key("http_ingress_host_read_folds") {
                missing.push("http_ingress_host_read_folds".to_string());
            }
            eprintln!(
                "LOADED_INDEX_KEYED_CALL entry=roadmap_ingress missing={:?} total={}",
                missing,
                row.len()
            );
            assert!(
                missing.is_empty(),
                "the host's declared key row (gunbc.http_ingress http_ingress_host_read_folds), the row itself, and every fold the row lists must be realized for the serve entry: missing {missing:?}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

fn corpus_root() -> std::path::PathBuf {
    let mut dir = std::env::current_dir().expect("a test process has a working directory");
    loop {
        if dir.join("dag/gunbc/http_ingress.dag").exists()
            && dir.join("src/v1/04_infer.dag").exists()
        {
            return dir;
        }
        match dir.parent() {
            Some(parent) => dir = parent.to_path_buf(),
            None => panic!(
                "no ancestor of {} holds the corpus (dag/gunbc/http_ingress.dag, src/v1/04_infer.dag)",
                std::env::current_dir().map(|d| d.display().to_string()).unwrap_or_default()
            ),
        }
    }
}

fn served_handler_row_declarations() -> Vec<(String, String, String, Vec<String>)> {
    let root = corpus_root();
    let mut found: Vec<(String, String, String, Vec<String>)> = Vec::new();
    let mut stack = vec![root.join("dag")];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("dag") {
                continue;
            }
            let file = path
                .strip_prefix(&root)
                .unwrap_or(&path)
                .display()
                .to_string();
            let text = std::fs::read_to_string(&path).expect("a corpus .dag file must be readable");
            let mut lines = text.lines();
            while let Some(line) = lines.next() {
                let Some(rest) = line.strip_prefix("data ") else {
                    continue;
                };
                let Some(open) = rest.find(": List<String> = [") else {
                    continue;
                };
                let row = rest[..open].to_string();
                if !row.ends_with("_served_handlers")
                    || row.chars().any(|c| !c.is_alphanumeric() && c != '_')
                {
                    continue;
                }
                let mut body = String::from(&rest[open + 16..]);
                if !body.contains(']') {
                    for next in lines.by_ref() {
                        body.push('\n');
                        body.push_str(next);
                        if next.contains(']') {
                            break;
                        }
                    }
                }
                let body = match body.find(']') {
                    Some(end) => &body[..end],
                    None => continue,
                };
                let keys = scan_quoted_literals(body);
                let module = file
                    .trim_start_matches("dag/")
                    .trim_end_matches(".dag")
                    .replace('/', ".");
                found.push((file.clone(), module, row, keys));
            }
        }
    }
    found.sort();
    found
}

fn handler_module_literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = text[cursor..].find("handler_module: \"") {
        let start = cursor + rel + "handler_module: \"".len();
        cursor = start;
        let end = text[start..]
            .find('"')
            .expect("an opened handler_module literal must close");
        let module = text[start..start + end].to_string();
        if !out.contains(&module) {
            out.push(module);
        }
    }
    out
}

fn module_source_path(root: &std::path::Path, module: &str) -> Option<std::path::PathBuf> {
    let mut stack = vec![root.join("dag")];
    while let Some(dir) = stack.pop() {
        let entries = match std::fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => continue,
        };
        for entry in entries.flatten() {
            let path = entry.path();
            if path.is_dir() {
                stack.push(path);
                continue;
            }
            if path.extension().and_then(|e| e.to_str()) != Some("dag") {
                continue;
            }
            let text = std::fs::read_to_string(&path).expect("a corpus .dag file must be readable");
            if text.lines().any(|line| {
                line.strip_prefix("module ")
                    .map(|rest| rest.trim() == module)
                    .unwrap_or(false)
            }) {
                return Some(path);
            }
        }
    }
    None
}

fn declared_string_data(text: &str, name: &str) -> Option<String> {
    let needle = format!("data {name}: String = \"");
    let rel = text.find(&needle)?;
    let start = rel + needle.len();
    let end = start + text[start..].find('"')?;
    Some(text[start..end].to_string())
}

fn scan_quoted_literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes = text.as_bytes();
    let mut i = 0;
    while i < bytes.len() {
        if bytes[i] == b'"' {
            let mut j = i + 1;
            while j < bytes.len() && bytes[j] != b'"' {
                j += 1;
            }
            out.push(text[i + 1..j].to_string());
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

fn defined_function_names(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let mut cursor = 0;
    while let Some(rel) = text[cursor..].find("\nfn ") {
        let start = cursor + rel + 4;
        cursor = start;
        let end = text[start..]
            .find(|c: char| !c.is_alphanumeric() && c != '_')
            .map(|e| start + e)
            .unwrap_or(text.len());
        out.push(text[start..end].to_string());
    }
    out
}

#[test]
fn serve_entries_realize_the_handlers_their_rows_declare() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let rows = served_handler_row_declarations();
            assert!(
                rows.len() >= 4,
                "the scan must find the serve entries' declared handler rows (roadmap, fabric storage, \
                 approval broker, the serve seam): four entries name their handler from argv today; \
                 finding {} means the scan itself broke (fail_closed: a green that measures nothing is \
                 worse than a red)",
                rows.len()
            );
            let root = corpus_root();
            let registry = std::fs::read_to_string(root.join("src/v1/04_infer.dag"))
                .expect("the runtime-key registry seed must exist");
            for (file, module, row, keys) in &rows {
                assert!(
                    registry.contains(&format!("reader_module: \"{module}\""))
                        && registry.contains(&format!("row_name: \"{row}\"")),
                    "the served-handler row {module} {row} is not seeded by the runtime-key registry \
                     (src/v1/04_infer.dag runtime_key_readers): a row no instance seeds realizes \
                     nothing, and the entry that declares it refuses its own launch"
                );
                assert!(!keys.is_empty(), "{module} {row} lists no handler to serve");
                let text = std::fs::read_to_string(root.join(&file))
                    .expect("the declaring entry file must exist");
                let entry_fns = defined_function_names(&text);
                let seeds: Vec<&str> = entry_fns.iter().map(|s| s.as_str()).collect();
                let (sources, _intern, si, modules, _graph) = graph_from(&file);
                let _ = sources;
                let demand = grain_demand(&modules, &seeds, &si);
                let realization = match &*demand {
                    DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                    DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
                };
                let mut missing: Vec<String> = Vec::new();
                if !realization.realized.contains_key(row.as_str()) {
                    missing.push(row.clone());
                }
                for key in keys {
                    if !realization.realized.contains_key(key.as_str()) {
                        missing.push(key.clone());
                    }
                }
                eprintln!(
                    "LOADED_INDEX_RUNTIME_NAMED_HANDLER entry={file} row={row} missing={:?} total={}",
                    missing,
                    keys.len()
                );
                assert!(
                    missing.is_empty(),
                    "a demanded run of {module} must realize its served-handler row {row} and every \
                     handler it lists, or the ingress host refuses the unit at startup \
                     (qualified_function_exists, http_ingress_host.rs realize_in): missing {missing:?}"
                );
            }

            let roster = std::fs::read_to_string(
                root.join("dag/gunbc/roadmap/roadmap_dashboard_instance.dag"),
            )
            .expect("the roadmap instance roster must exist");
            let mut served: Vec<String> = Vec::new();
            let mut cursor = 0;
            while let Some(rel) = roster[cursor..].find("serve_function: \"") {
                let start = cursor + rel + "serve_function: \"".len();
                cursor = start;
                let end = roster[start..]
                    .find('"')
                    .map(|e| start + e)
                    .expect("an opened serve_function literal must close");
                served.push(roster[start..end].to_string());
            }
            assert!(!served.is_empty(), "the roster must declare serve_function values");
            let (sources, _intern, si, modules, _graph) =
                graph_from("dag/gunbc/roadmap/roadmap_ingress.dag");
            let _ = sources;
            let demand = grain_demand(&modules, &["roadmap_ingress"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            let unserverable: Vec<String> = served
                .iter()
                .filter(|h| !realization.realized.contains_key(h.as_str()))
                .cloned()
                .collect();
            eprintln!(
                "SERVE_ENTRY_SERVES_ROSTER roster={:?} unserverable={:?}",
                served, unserverable
            );
            assert!(
                unserverable.is_empty(),
                "every roadmap instance's serve_function -- what the deployment launches this entry \
                 with -- must be realized by a demanded run of roadmap_ingress; refused handlers: \
                 {unserverable:?}"
            );

            let spec = std::fs::read_to_string(root.join("dag/gunbc/live_deploy/spec.dag"))
                .expect("the live-deploy spec must exist");
            let door_suffixes: Vec<String> = Vec::new()
                .into_iter()
                .chain(declared_string_data(
                    &spec,
                    "deployment_tailnet_door_function_suffix",
                ))
                .chain(declared_string_data(
                    &spec,
                    "deployment_agent_door_function_suffix",
                ))
                .collect();
            assert_eq!(
                door_suffixes.len(),
                2,
                "both door suffixes must be READ from gunbc.live_deploy.spec (a missing one would let \
                 this check stop knowing what a door handler name is)"
            );
            for (file, module, row, keys) in &rows {
                let text = std::fs::read_to_string(root.join(file))
                    .expect("the declaring entry file must exist");
                let handler_modules = handler_module_literals(&text);
                assert!(
                    !handler_modules.is_empty(),
                    "{module} {row}: an entry that declares a served-handler row must say which module \
                     its handlers live in (the handler_module it passes http_ingress_binding), or the \
                     row's names have no module to be checked against"
                );
                let mut undeclared: Vec<String> = Vec::new();
                for key in keys {
                    let declared = handler_modules.iter().any(|m| {
                        module_source_path(&root, m)
                            .and_then(|p| std::fs::read_to_string(p).ok())
                            .map(|t| {
                                t.lines().any(|line| {
                                    line.strip_prefix("fn ")
                                        .map(|rest| {
                                            rest.split('(').next().unwrap_or("") == key.as_str()
                                        })
                                        .unwrap_or(false)
                                })
                            })
                            .unwrap_or(false)
                    });
                    if !declared {
                        undeclared.push(key.clone());
                    }
                }
                let outside_authority: Vec<String> = if text
                    .contains("public_builtin_dashboard_instances")
                {
                    keys.iter()
                        .filter(|k| {
                            !served.iter().any(|b| b == *k)
                                && !door_suffixes.iter().any(|s| {
                                    k.len() > s.len()
                                        && k.ends_with(s.as_str())
                                        && served
                                            .iter()
                                            .any(|b| &k[..k.len() - s.len()] == b)
                                })
                        })
                        .cloned()
                        .collect()
                } else {
                    Vec::new()
                };
                eprintln!(
                    "SERVE_ENTRY_ROW_ELEMENTS file={file} row={row} handler_modules={:?} \
                     undeclared={:?} outside_authority={:?} total={}",
                    handler_modules,
                    undeclared,
                    outside_authority,
                    keys.len()
                );
                assert!(
                    undeclared.is_empty() && outside_authority.is_empty(),
                    "every element of {module} {row} must be a function its own handler_module declares, \
                     and where an instance roster decides the handlers, either a roster serve_function or \
                     a roster serve_function with a door suffix gunbc.live_deploy.spec declares \
                     (gunbc.design_argument::single_authority: a written row may restate an authority, \
                     it may not add to one); undeclared={undeclared:?} outside_authority={outside_authority:?}"
                );
            }
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn the_host_by_name_call_sites_equal_the_declared_key_row() {
    let host = std::fs::read_to_string(
        corpus_root().join("src/v1/stage0/src/cli_run/http_ingress_host.rs"),
    )
    .expect("the ingress host source must exist");
    let host_lits = scan_by_name_literals(&host);
    let row = declared_key_row_names();
    let host_only: Vec<&String> = host_lits.difference(&row).collect();
    let row_only: Vec<&String> = row.difference(&host_lits).collect();
    eprintln!(
        "HOST_CALL_SITES_EQUALITY host_only={:?} row_only={:?} host={} row={}",
        host_only,
        row_only,
        host_lits.len(),
        row.len()
    );
    assert!(
        host_only.is_empty() && row_only.is_empty(),
        "the host's by-name fold literals and the declared key row must be EQUAL as sets: host-only (crash-loop class, row must gain them) = {host_only:?}, row-only (dead weight, row must lose them) = {row_only:?}"
    );
}

#[test]
fn the_startup_key_set_check_precedes_the_first_fallible_consult() {
    let host = std::fs::read_to_string(
        corpus_root().join("src/v1/stage0/src/cli_run/http_ingress_host.rs"),
    )
    .expect("the ingress host source must exist");
    let reader_consult = host
        .find("fold(ctx, \"http_ingress_host_read_folds_reader\"")
        .expect("the fail-fast must read the key set through the declared reader fold");
    let sweep = host
        .find("v1_interpreter::function_exists(ctx, name)")
        .expect("the fail-fast must sweep declared names with function_exists");
    let first_fallible_consult = host
        .find("let handler = fold_text(")
        .expect("the handler-identity consult must exist");
    assert!(
        reader_consult < sweep && sweep < first_fallible_consult,
        "the reader consult (offset {reader_consult}) and the name sweep (offset {sweep}) must PRECEDE the first fallible consult (offset {first_fallible_consult}) -- otherwise the crash-loop case refuses with the single opaque loaded-index miss, not the loud refusal naming every missing key"
    );
}


#[test]
fn grain_seeds_wire_contract_read_rows_so_the_decode_index_resolves_actor_spelling() {
    std::thread::Builder::new()
        .stack_size(256 << 20)
        .spawn(wire_contract_read_seed_body)
        .unwrap()
        .join()
        .unwrap();
}

fn wire_contract_read_seed_body() {
    let (_sources, intern, si, modules, _graph) =
        graph_from("dag/extdeps/github/workflow_runs.dag");
    let seed_fn = "github_workflow_run_id_is_positive";
    let census = infer::build_symbol_index_census(modules.clone(), si.clone());
    let realization = infer::realization_of(
        modules.clone(),
        Rc::new(im::vector![seed_fn.to_string()]),
        census,
        si.clone(),
    );
    assert!(
        realization.realized.contains_key("user_type_wire_contract"),
        "the CoproductWireContract row for UserType must be seeded by the read-row seed"
    );
    assert!(
        realization
            .realized
            .contains_key("workflow_run_status_wire_contract"),
        "the ListWorkflowRuns decode rows must be seeded by the read-row seed too"
    );
    assert!(
        realization.realized.contains_key("wire_contract"),
        "the module `wire_contract` default is read by the host (resolve_module_encoding)"
    );
    assert!(
        !realization
            .realized
            .contains_key("extdeps_external_authority_anchor"),
        "read-row seeding must not re-widen realization to all data declarations"
    );
    let demand = Rc::new(DeclarationDemand::OnlyDeclarations {
        names: realization.realized.clone(),
        realization: realization.clone(),
    });
    let mut typed_map = crate::v1_rt::rc_empty_map::<String, Rc<infer::TypedModule>>();
    let mut surfaces = crate::v1_rt::rc_empty_map::<String, Rc<infer::VariantExportSurface>>();
    let mut eq = crate::v1_rt::rc_empty_map::<String, bool>();
    for m in modules.iter() {
        let r = infer::typecheck_module_demanded(
            m.clone(),
            typed_map.clone(),
            surfaces.clone(),
            si.clone(),
            intern.clone(),
            crate::v1_compiler_infer_env::empty_symbol_index(),
            crate::v1_rt::rc_empty_map(),
            eq.clone(),
            demand.clone(),
            None,
            true,
            Rc::new(im::Vector::new()),
            Rc::new(im::Vector::new()),
        );
        let path = authored_name_at(si.clone(), r.typed.module.clone());
        let vs = infer::build_variant_export_surface(r.typed.clone(), surfaces.clone(), si.clone());
        surfaces = crate::v1_rt::rc_map_insert(surfaces, path.clone(), vs);
        eq = infer::equality_table_with_module(eq.clone(), r.typed.clone(), si.clone());
        typed_map = crate::v1_rt::rc_map_insert(typed_map, path, r.typed.clone());
    }
    let typed: Vec<Rc<infer::TypedModule>> = typed_map.values().cloned().collect();
    let graph = crate::v1_compiler_infer_items::ResolvedGraph {
        modules: Rc::new(typed.into()),
        item_registry: Rc::new(im::HashMap::new()),
        item_leaf_owner_modules: Rc::new(im::HashMap::new()),
        diagnostics: Rc::new(im::vector![]),
    };
    let ctx = crate::v1_interpreter::InterpContext::new(
        &graph,
        si.clone(),
        crate::v1_interpreter::ExecutionMode::Hermetic,
    );
    let index = crate::v1_interpreter::build_coproduct_wire_contract_index(&ctx);
    assert!(
        index
            .encodings
            .contains_key(&("extdeps.github.github".to_string(), "UserType".to_string())),
        "the decode reads the UserType spelling; an index that cannot see the row is a silent miss"
    );
    assert!(
        index.encodings.contains_key(&(
            "extdeps.github.workflow_runs".to_string(),
            "WorkflowRunStatus".to_string()
        )) || index.encodings.contains_key(&(
            "extdeps.github.github".to_string(),
            "WorkflowRunStatus".to_string()
        )),
        "the list decode reads the WorkflowRunStatus spelling; its row must be indexed too"
    );
}

#[test]
fn grain_seeds_the_wire_contract_alias_chain_in_the_host_module_scope() {
    let (_sources, _intern, si_real, modules_real, _graph_real) =
        graph_from("dag/test/fixture/demanded_scope/wire_contract_alias_chain.dag");
    let (_h_sources, _h_intern, si_hom, modules_hom, _graph_hom) =
        graph_from("dag/test/fixture/demanded_scope/wire_contract_alias_chain_homonym.dag");
    let mut merged: Vec<Rc<crate::v1_compiler_resolve::ResolvedModule>> =
        modules_hom.iter().cloned().collect();
    merged.extend(modules_real.iter().cloned());
    let si = Rc::new((*si_hom).clone().union((*si_real).clone()));
    let census = infer::build_symbol_index_census(Rc::new(merged.clone().into()), si.clone());
    let realization = infer::realization_of(
        Rc::new(merged.into()),
        Rc::new(im::vector!["demanded_entry".to_string()]),
        census,
        si.clone(),
    );
    for link in [
        "wire_contract",
        "alias_left",
        "alias_right",
        "alias_imported",
        "grain_row_wire_contract",
    ] {
        assert!(
            realization.realized.contains_key(link),
            "{link} must be seeded by the read-row seed (alias chain -- through the module's own items and its specific import -- and row), got {:?}",
            realization.realized.keys().collect::<Vec<_>>()
        );
    }
    assert!(
        !realization
            .realized
            .contains_key("unreached_sidecar_note"),
        "an undemanded, unread data declaration with a name nothing shares must stay UNREALIZED: the seed is a seed, not the old blanket rule"
    );
}

#[test]
fn scoped_equality_realizes_coproducts_named_only_by_their_variants() {
    let workspace = super::process_workspace_root();
    let roots = ["dag", "src/v2"].map(|root| workspace.join(root).to_string_lossy().into_owned());
    let entry =
        workspace.join("dag/test/fixture/demanded_scope/variant_spelled_coproduct_consumer.dag");

    for (requested, expects_fell_by) in [
        (vec![], true),
        (vec!["reaches_fell_by".to_string()], true),
        (vec!["reaches_nothing".to_string()], false),
    ] {
        let (graph, indices) = super::demand_acquire::resolve_entry_graph_demand_acquired_scoped(
            &roots,
            entry.to_str().unwrap(),
            &requested,
        )
        .unwrap_or_else(|cause| {
            panic!("equality on the fixture must resolve for {requested:?}: {cause}")
        });
        let consumer = graph
            .modules
            .iter()
            .find(|m| {
                m.type_env.module_path
                    == "test.fixture.demanded_scope.variant_spelled_coproduct_consumer"
            })
            .expect("consumer module");
        let inferred_fell_by = consumer
            .items
            .iter()
            .find(|item| authored_name_at(indices.clone(), (*item).clone()) == "fell_by")
            .is_some_and(|item| item.body.is_some());
        assert_eq!(
            inferred_fell_by, expects_fell_by,
            "fell_by body under {requested:?}"
        );
    }
}


fn witness_frame_host_reads_row() -> std::collections::BTreeSet<String> {
    let text = std::fs::read_to_string(corpus_root().join("src/v2/std/witness_evaluation.dag"))
        .expect("the frame module must exist");
    let start = text
        .find("data witness_frame_host_reads: List<String> = [")
        .expect("the frame module must declare its host reads");
    let end = start + text[start..].find(']').expect("the row must close");
    text[start..end]
        .split('"')
        .skip(1)
        .step_by(2)
        .map(str::to_string)
        .collect()
}

#[test]
fn witness_frame_host_reads_match_the_declared_row() {
    let row = witness_frame_host_reads_row();
    let host: std::collections::BTreeSet<String> =
        crate::v1_interpreter::witness_frame_host_read::ALL
            .iter()
            .map(|s| s.to_string())
            .collect();
    assert_eq!(
        host.len(),
        crate::v1_interpreter::witness_frame_host_read::ALL.len()
    );
    assert_eq!(
        row, host,
        "the declared row and the host's full-path reads must be one set"
    );
}

#[test]
fn a_frame_claim_realizes_the_witness_frame_host_reads() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let row = witness_frame_host_reads_row();
            assert_eq!(row.len(), 8, "the row lists the frame's host reads: {row:?}");
            let (_sources, _intern, si, modules, _graph) = graph_from_scoped(
                "dag/test/claim/rest_exchange_replay.dag",
                &["dag".to_string(), "src/v2".to_string()],
            );
            let demand = grain_demand(&modules, &["rest_success_reaches_the_answered_arm"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            let mut missing: Vec<String> = row
                .iter()
                .filter(|path| {
                    let declaration = path.rsplit('.').next().unwrap_or(path);
                    !realization.realized.contains_key(declaration)
                })
                .cloned()
                .collect();
            if !realization.realized.contains_key("witness_frame_host_reads") {
                missing.push("witness_frame_host_reads".to_string());
            }
            assert!(
                missing.is_empty(),
                "a frame claim's demanded run must realize the frame's host-read row and every declaration it lists: missing {missing:?}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn a_host_read_path_that_names_no_declaration_refuses() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let (_sources, _intern, si, modules, _graph) = graph_from_scoped(
                "dag/test/claim/rest_exchange_replay.dag",
                &["dag".to_string(), "src/v2".to_string()],
            );
            let seeds: Rc<im::Vector<String>> = Rc::new(im::vector![
                "rest_success_reaches_the_answered_arm".to_string()
            ]);
            let census = infer::build_symbol_index_census(modules.clone(), si.clone());
            let realization = infer::realization_of(modules.clone(), seeds, census, si.clone());
            let edge = |name: &str| {
                Rc::new(infer::RealizationEdge {
                    reader: "witness_frame_host_reads".to_string(),
                    name: name.to_string(),
                    span: Rc::new(crate::v1_std_core::SourceSpan {
                        file: "test.dag".to_string(),
                        start: 0,
                        end: 1,
                    }),
                })
            };
            let audit = |names: &[&str]| -> Vec<String> {
                infer::realization_audit(
                    realization.clone(),
                    Rc::new(names.iter().map(|n| edge(n)).collect()),
                    "v2.std.witness_evaluation".to_string(),
                )
                .iter()
                .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
                .collect()
            };
            let resolved = audit(&["v2.std.operation_realization.operation_realization_duplicate"]);
            assert!(
                resolved.is_empty(),
                "a resolving path is silent: {resolved:?}"
            );
            let misspelled =
                audit(&["v2.std.operation_realization.operation_realization_duplicat"]);
            assert_eq!(
                misspelled.len(),
                1,
                "a path naming nothing refuses once: {misspelled:?}"
            );
            assert!(
                misspelled[0].contains("unresolved qualified reference")
                    && misspelled[0].contains("operation_realization_duplicat'"),
                "the refusal names the path: {}",
                misspelled[0]
            );
            let wrong_module =
                audit(&["v2.std.witness_evaluation.operation_realization_duplicate"]);
            assert_eq!(
                wrong_module.len(),
                1,
                "a path whose declaration lives in another module refuses: {wrong_module:?}"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

const FRAME_REFERENCE_FIXTURE: &str =
    "dag/test/fixture/demanded_scope/frame_operation_reference.dag";

fn frame_reference_roots() -> Vec<String> {
    vec!["dag".to_string(), "src/v2".to_string()]
}

fn with_frame_reference_run(
    root: &'static str,
    check: impl FnOnce(crate::v1_interpreter::InterpResult<crate::v1_interpreter::Value>)
        + Send
        + 'static,
) {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(move || {
            let entry = corpus_root().join(FRAME_REFERENCE_FIXTURE);
            let (graph, source_indices) =
                match crate::cli_run::resolve_entry_graph_demand_acquired_scoped(
                    &frame_reference_roots(),
                    &entry.to_string_lossy(),
                    &[root.to_string()],
                ) {
                    Ok(pair) => pair,
                    Err(cause) => panic!("the run route resolves {root}: {cause}"),
                };
            let ctx = crate::cli_run::make_eval_context(
                graph.as_ref(),
                source_indices.clone(),
                crate::v1_interpreter::ExecutionMode::Hermetic,
            );
            check(crate::v1_interpreter::run_in_context(&ctx, root, false));
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn a_demanded_frame_binding_realizes_the_service_its_reference_names() {
    std::thread::Builder::new()
        .stack_size(512 << 20)
        .spawn(|| {
            let (_sources, _intern, si, modules, _graph) = graph_from_scoped(
                "dag/test/claim/modeled_filesystem_witness.dag",
                &frame_reference_roots(),
            );
            let demand = grain_demand(&modules, &["a_listing_is_sorted_immediate_children"], &si);
            let realization = match &*demand {
                DeclarationDemand::OnlyDeclarations { realization, .. } => realization.clone(),
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            let missing: Vec<&str> = ["shell.Move", "shell.Mkdir", "shell.Path"]
                .into_iter()
                .filter(|service| !realization.realized.contains_key(*service))
                .collect();
            assert!(
                missing.is_empty(),
                "a frame claim's demanded run realizes every service its bindings name: missing {missing:?}"
            );

            let (_sources, _intern, si, modules, _graph) =
                graph_from_scoped(FRAME_REFERENCE_FIXTURE, &frame_reference_roots());
            let realizes_move = |root: &str| match &*grain_demand(&modules, &[root], &si) {
                DeclarationDemand::OnlyDeclarations { realization, .. } => {
                    realization.realized.contains_key("shell.Move")
                }
                DeclarationDemand::AllDeclarations => panic!("scoped demand expected"),
            };
            assert!(
                realizes_move("a_literal_reference_is_admitted"),
                "a literal reference realizes its service"
            );
            assert!(
                !realizes_move("unrelated"),
                "a root that reaches no literal reference gains no service from this reader"
            );
            assert!(
                !realizes_move("a_computed_reference_is_admitted"),
                "a service that is not a literal is no key, so nothing realizes it"
            );
        })
        .unwrap()
        .join()
        .unwrap();
}

#[test]
fn a_literal_frame_reference_is_admitted_on_the_demanded_route() {
    with_frame_reference_run("a_literal_reference_is_admitted", |result| {
        assert!(
            matches!(result, Ok(crate::v1_interpreter::Value::Bool(true))),
            "the frame admits a binding whose literal reference names a declared operation: {result:?}"
        );
    });
}

#[test]
fn invalid_frame_references_still_refuse_on_the_demanded_route() {
    for root in [
        "a_reference_naming_no_service_is_refused",
        "a_reference_at_the_wrong_path_is_refused",
        "a_duplicate_reference_is_refused",
    ] {
        with_frame_reference_run(root, move |result| {
            assert!(
                matches!(result, Ok(crate::v1_interpreter::Value::Bool(true))),
                "{root}: the frame refuses with the binding's own reason: {result:?}"
            );
        });
    }
}

#[test]
fn a_declared_but_unloaded_frame_reference_is_no_verdict() {
    with_frame_reference_run("a_computed_reference_is_admitted", |result| match result {
        Err(crate::v1_interpreter::InterpError::NoSuchFunction { name }) => assert!(
            name.contains("shell.Move.File") && name.contains("dag/extdeps/shell.dag"),
            "the error names the operation and where it is declared: {name}"
        ),
        other => {
            panic!("a declared but unloaded operation leaves the frame as an error: {other:?}")
        }
    });
}


fn key_authority_census(entry: &str, seed: &str) -> Rc<infer::Realization> {
    let roots = ["dag".to_string(), "src/v2".to_string()];
    let (_sources, _intern, si, modules, _graph) = graph_from_scoped(entry, &roots);
    let census = infer::build_symbol_index_census(modules.clone(), si.clone());
    let seeds: Rc<im::Vector<String>> = Rc::new(
        vec![seed.to_string()]
            .into_iter()
            .collect::<im::Vector<String>>(),
    );
    infer::realization_of(modules.clone(), seeds.clone(), census, si.clone())
}

#[test]
fn a_demanded_keyed_position_loads_its_admitted_authorities() {
    let roots = ["dag".to_string(), "src/v2".to_string()];
    let (_sources, intern, si, _modules, graph) = graph_from_scoped(
        "dag/test/fixture/key_realization_seeding_demanded.dag",
        &roots,
    );
    let realization = key_authority_census(
        "dag/test/fixture/key_realization_seeding_demanded.dag",
        "kr_seed_entry_with_homonyms",
    );
    assert!(
        realization.realized.contains_key("kr_seed_reader"),
        "the keyed reader is demanded -- the entry spells it: {:?}",
        realization.realized.keys().collect::<Vec<_>>()
    );
    for name in ["node_occurrence_eq", "node_occurrence_hash"] {
        assert!(
            realization
                .grown
                .contains_key(&format!("v2.std.node.{name}")),
            "the scan earned the EXACT authority identity {name}: {:?}",
            realization.grown.keys().collect::<Vec<_>>()
        );
        assert!(
            !realization.grown.contains_key(name),
            "no bare-name population may enter the scan-earned census: {name}"
        );
    }
    for name in ["node_occurrence_eq", "node_occurrence_hash"] {
        assert!(
            realization.grown.contains_key(&format!(
                "test.fixture.key_realization_seeding_demanded.{name}"
            )),
            "the homonym {name} is scanned under its own module-earned identity"
        );
    }
    let scope = Rc::new(infer::DeclarationScope::ReachableFrom {
        requested: Rc::new(im::Vector::from(vec![
            "kr_seed_entry_with_homonyms".to_string()
        ])),
    });
    let pass = infer::typecheck_with_provider_roots(
        graph.clone(),
        si.clone(),
        intern.clone(),
        scope,
        Rc::new(im::Vector::new()),
        true,
        Rc::new(im::Vector::new()),
        Rc::new(im::Vector::new()),
    );
    for d in pass.graph.diagnostics.iter() {
        let names_authority = matches!(
            &*d.diagnostic,
            crate::v1_std_core::CompilerDiagnostic::DeclarationRealizationGap { name, .. }
                if name.contains("node_occurrence")
        ) || matches!(
            &*d.diagnostic,
            crate::v1_std_core::CompilerDiagnostic::UnresolvedQualifiedReference { path, .. }
                if path.contains("node_occurrence")
        );
        let m = crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone());
        assert!(
            !names_authority
                && !m.starts_with("key realization authority ungrounded:")
                && !m.starts_with("key realization authority is not effect free:"),
            "the fixed point settled: no refusal of the demanded key authorities survives in the pass: {m}"
        );
    }
}

#[test]
fn an_unused_keyed_declaration_seeds_no_key_authorities() {
    let roots = ["dag".to_string(), "src/v2".to_string()];
    let (_sources, intern, si, _modules, graph) = graph_from_scoped(
        "dag/test/fixture/key_realization_seeding_unused.dag",
        &roots,
    );
    let scope = Rc::new(infer::DeclarationScope::ReachableFrom {
        requested: Rc::new(im::Vector::from(vec!["kr_unused_entry".to_string()])),
    });
    let pass = infer::typecheck_with_provider_roots(
        graph.clone(),
        si.clone(),
        intern.clone(),
        scope,
        Rc::new(im::Vector::new()),
        true,
        Rc::new(im::Vector::new()),
        Rc::new(im::Vector::new()),
    );
    for d in pass.graph.diagnostics.iter() {
        let names_authority = matches!(
            &*d.diagnostic,
            crate::v1_std_core::CompilerDiagnostic::DeclarationRealizationGap { name, .. }
                if name.contains("node_occurrence")
        ) || matches!(
            &*d.diagnostic,
            crate::v1_std_core::CompilerDiagnostic::UnresolvedQualifiedReference { path, .. }
                if path.contains("node_occurrence")
        );
        let m = crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone());
        assert!(
            !names_authority
                && !m.starts_with("key realization authority ungrounded:")
                && !m.starts_with("key realization authority is not effect free:"),
            "an unreachable keyed declaration asks the audit for nothing: {m}"
        );
    }
    let realization = key_authority_census(
        "dag/test/fixture/key_realization_seeding_unused.dag",
        "kr_unused_entry",
    );
    for name in ["node_occurrence_eq", "node_occurrence_hash"] {
        assert!(
            !realization.realized.contains_key(name),
            "an unreachable keyed declaration must not realize the authority {name}: {:?}",
            realization.realized.keys().collect::<Vec<_>>()
        );
        assert!(
            !realization
                .grown
                .contains_key(&format!("v2.std.node.{name}")),
            "no scan of the authority item may be recorded for an unreachable keyed declaration"
        );
        assert!(
            realization
                .declared
                .contains_key(&format!("v2.std.node.{name}")),
            "the unseeded authority is still DECLARED -- that is what keeps a real gap a refusal"
        );
    }
}


fn purity_authority_identity() -> Rc<crate::v1_std_core::DeclaredCallableIdentity> {
    Rc::new(crate::v1_std_core::DeclaredCallableIdentity {
        owner_module_path: "v2.std.node".to_string(),
        decl_name: "node_occurrence_eq".to_string(),
    })
}

fn purity_derived_edges(
) -> Rc<im::HashMap<String, Rc<im::Vector<Rc<crate::v1_compiler_infer_service::CalleeEdge>>>>> {
    let edge = Rc::new(
        crate::v1_compiler_infer_service::CalleeEdge::ResolvedCallee {
            identity: purity_authority_identity(),
            call_site: Rc::new(crate::std_types::SourceSpan {
                file: "dag/test/fixture/purity.dag".to_string(),
                start: 0,
                end: 1,
            }),
        },
    );
    crate::v1_rt::rc_map_insert(
        crate::v1_rt::rc_empty_map::<
            String,
            Rc<im::Vector<Rc<crate::v1_compiler_infer_service::CalleeEdge>>>,
        >(),
        "test.fixture.purity_reader".to_string(),
        Rc::new(im::Vector::from(vec![edge])),
    )
}

fn purity_item_info(service_names: Vec<String>) -> Rc<crate::v1_compiler_infer_items::ItemInfo> {
    Rc::new(crate::v1_compiler_infer_items::ItemInfo {
        name: "node_occurrence_eq".to_string(),
        module_name: "v2.std.node".to_string(),
        kind: crate::v1_compiler_infer_items::ItemKind::FnItem,
        service_names: Rc::new(service_names.into_iter().collect::<im::Vector<String>>()),
        resource_requirements: Rc::new(im::Vector::new()),
        params: Rc::new(im::Vector::new()),
        is_self_recursive: false,
        has_non_tail_self_call: false,
    })
}

fn purity_registry(
    service_names: Vec<String>,
) -> Rc<im::HashMap<String, Rc<crate::v1_compiler_infer_items::ItemInfo>>> {
    crate::v1_rt::rc_map_insert(
        crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_compiler_infer_items::ItemInfo>>(),
        crate::v1_std_core::callable_identity(purity_authority_identity()),
        purity_item_info(service_names),
    )
}

#[test]
fn an_effectful_admitted_authority_refuses_at_the_completed_summary_boundary() {
    for effect in [
        ["FileWrite".to_string()]
            .into_iter()
            .collect::<Vec<String>>(),
        ["TransitiveHelperEffect".to_string()]
            .into_iter()
            .collect::<Vec<String>>(),
    ] {
        let findings = crate::v1_compiler_infer_service::admitted_key_authority_purity_findings(
            purity_derived_edges(),
            purity_registry(effect),
        );
        assert!(
            findings.len() == 1
                && matches!(
                    findings[0].as_ref(),
                    crate::v1_compiler_infer_service::EffectIncompleteness::AdmittedKeyAuthorityNotEffectFree { .. }
                ),
            "an authority whose COMPLETED summary names an effect (direct or transitive) refuses"
        );
        let existence = crate::v1_compiler_infer_service::admitted_key_authority_findings(
            purity_derived_edges(),
            purity_registry(vec![]),
        );
        assert!(
            existence.is_empty(),
            "existence carries no purity opinion: the pre-loop pass stays silent on a present authority"
        );
    }
}

#[test]
fn a_pure_effect_free_admitted_authority_admits() {
    let registry = purity_registry(vec![]);
    assert!(
        crate::v1_compiler_infer_service::admitted_key_authority_purity_findings(
            purity_derived_edges(),
            registry.clone(),
        )
        .is_empty(),
        "an empty COMPLETE summary is purity: nothing refuses"
    );
    assert!(
        crate::v1_compiler_infer_service::admitted_key_authority_findings(
            purity_derived_edges(),
            registry
        )
        .is_empty(),
        "the authority is grounded: no ungrounded finding"
    );
}

#[test]
fn a_missing_admitted_authority_is_ungrounded_not_impure() {
    let empty_registry =
        crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_compiler_infer_items::ItemInfo>>();
    let findings = crate::v1_compiler_infer_service::admitted_key_authority_findings(
        purity_derived_edges(),
        empty_registry.clone(),
    );
    assert!(
        findings.len() == 1
            && matches!(
                findings[0].as_ref(),
                crate::v1_compiler_infer_service::EffectIncompleteness::AdmittedKeyAuthorityUngrounded { .. }
            ),
        "the missing authority refuses as ungrounded, at the keyed position"
    );
    assert!(
        crate::v1_compiler_infer_service::admitted_key_authority_purity_findings(
            purity_derived_edges(),
            empty_registry,
        )
        .is_empty(),
        "absence is not impurity: the boundary pass produces no purity finding for a row that does not exist"
    );
}

#[test]
fn a_transitively_effectful_admitted_authority_refuses_only_after_the_closure_runs() {
    let roots = ["dag".to_string(), "src/v2".to_string()];
    let (_sources, intern, si, _modules, graph) = graph_from_scoped(
        "dag/test/fixture/key_realization_seeding_demanded.dag",
        &roots,
    );
    let scope = Rc::new(infer::DeclarationScope::ReachableFrom {
        requested: Rc::new(im::Vector::from(vec!["kr_seed_entry".to_string()])),
    });
    let pass = infer::typecheck_with_provider_roots(
        graph.clone(),
        si.clone(),
        intern.clone(),
        scope,
        Rc::new(im::Vector::new()),
        true,
        Rc::new(im::Vector::new()),
        Rc::new(im::Vector::new()),
    );
    let authority = Rc::new(crate::v1_std_core::DeclaredCallableIdentity {
        owner_module_path: "test.fixture.key_realization_seeding_demanded".to_string(),
        decl_name: "kr_seed_purity_authority".to_string(),
    });
    let reader = Rc::new(crate::v1_std_core::DeclaredCallableIdentity {
        owner_module_path: "test.fixture.key_realization_seeding_demanded".to_string(),
        decl_name: "kr_seed_reader".to_string(),
    });
    let helper = Rc::new(crate::v1_std_core::DeclaredCallableIdentity {
        owner_module_path: "test.fixture.key_realization_seeding_demanded".to_string(),
        decl_name: "kr_seed_effectful_helper".to_string(),
    });
    let span = Rc::new(crate::std_types::SourceSpan {
        file: "dag/test/fixture/key_realization_seeding_demanded.dag".to_string(),
        start: 0,
        end: 1,
    });
    let edge = |identity: Rc<crate::v1_std_core::DeclaredCallableIdentity>| {
        Rc::new(
            crate::v1_compiler_infer_service::CalleeEdge::ResolvedCallee {
                identity,
                call_site: span.clone(),
            },
        )
    };
    let derived = crate::v1_rt::rc_map_insert(
        crate::v1_rt::rc_empty_map::<
            String,
            Rc<im::Vector<Rc<crate::v1_compiler_infer_service::CalleeEdge>>>,
        >(),
        crate::v1_std_core::callable_identity(reader.clone()),
        Rc::new(im::Vector::from(vec![edge(authority.clone())])),
    );
    let item = |identity: &Rc<crate::v1_std_core::DeclaredCallableIdentity>,
                services: Vec<String>|
     -> Rc<crate::v1_compiler_infer_items::ItemInfo> {
        Rc::new(crate::v1_compiler_infer_items::ItemInfo {
            name: identity.decl_name.clone(),
            module_name: identity.owner_module_path.clone(),
            kind: crate::v1_compiler_infer_items::ItemKind::FnItem,
            service_names: Rc::new(services.into_iter().collect::<im::Vector<String>>()),
            resource_requirements: Rc::new(im::Vector::new()),
            params: Rc::new(im::Vector::new()),
            is_self_recursive: false,
            has_non_tail_self_call: false,
        })
    };
    let pre_registry = crate::v1_rt::rc_map_insert(
        crate::v1_rt::rc_map_insert(
            crate::v1_rt::rc_map_insert(
                crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_compiler_infer_items::ItemInfo>>(
                ),
                crate::v1_std_core::callable_identity(authority.clone()),
                item(&authority, vec![]),
            ),
            crate::v1_std_core::callable_identity(reader.clone()),
            item(&reader, vec![]),
        ),
        crate::v1_std_core::callable_identity(helper.clone()),
        item(&helper, vec!["KrTransitiveHelperEffect".to_string()]),
    );
    assert!(
        crate::v1_compiler_infer_service::admitted_key_authority_findings(
            derived.clone(),
            pre_registry.clone(),
        )
        .is_empty(),
        "the authority is grounded pre-loop"
    );
    assert!(
        crate::v1_compiler_infer_service::admitted_key_authority_purity_findings(
            derived.clone(),
            pre_registry.clone(),
        )
        .is_empty(),
        "pre-loop the authority looks pure: a purity call placed BEFORE the closure would wave it through"
    );
    let analysis = crate::v1_compiler_infer_service::expand_transitive_services(
        pass.graph.modules.clone(),
        pre_registry.clone(),
        derived.clone(),
    );
    let closed = match analysis.as_ref() {
        crate::v1_compiler_infer_service::ServiceEffectAnalysis::EffectsIncomplete {
            partial,
            causes,
        } => {
            assert!(
                causes.iter().any(|c| matches!(
                    c.as_ref(),
                    crate::v1_compiler_infer_service::EffectIncompleteness::AdmittedKeyAuthorityNotEffectFree { authority, service, .. }
                        if authority.decl_name == "kr_seed_purity_authority"
                            && service == "KrTransitiveHelperEffect"
                )),
                "the closed summary refuses the transitively effectful authority: {:?}",
                causes.iter().map(|c| format!("{:?}", c)).collect::<Vec<_>>()
            );
            partial
        }
        crate::v1_compiler_infer_service::ServiceEffectAnalysis::EffectsComplete { .. } => {
            panic!("the closure folded nothing: an initially effect-free authority calling an effectful helper must refuse after closure")
        }
    };
    let closed_authority = closed
        .get(&crate::v1_std_core::callable_identity(authority.clone()))
        .expect("the authority row survives closure");
    assert!(
        closed_authority
            .service_names
            .iter()
            .any(|s| s == "KrTransitiveHelperEffect"),
        "the helper's effect is folded into the AUTHORITY's completed summary: {:?}",
        closed_authority.service_names
    );
}

fn typed_fixture_param_type(
    fn_name: &str,
    param_name: &str,
) -> Option<Rc<crate::v1_std_core::Node>> {
    let roots = ["dag".to_string(), "src/v2".to_string()];
    let (_sources, intern, si, _modules, graph) = graph_from_scoped(
        "dag/test/fixture/key_realization_seeding_demanded.dag",
        &roots,
    );
    let scope = Rc::new(infer::DeclarationScope::ReachableFrom {
        requested: Rc::new(im::Vector::from(vec![
            "kr_seed_entry_with_homonyms".to_string()
        ])),
    });
    let pass = infer::typecheck_with_provider_roots(
        graph.clone(),
        si.clone(),
        intern.clone(),
        scope,
        Rc::new(im::Vector::new()),
        true,
        Rc::new(im::Vector::new()),
        Rc::new(im::Vector::new()),
    );
    for m in pass.graph.modules.iter() {
        for item in m.items.iter() {
            if item.name == fn_name {
                for p in item.params.iter() {
                    if p.name == param_name {
                        if p.inferred.is_some() {
                            return Some(p.clone());
                        }
                        if p.type_annotation.is_some() {
                            return Some(p.clone());
                        }
                    }
                }
            }
        }
    }
    None
}

fn typed_fixture_frame_operand(
    fn_name: &str,
    param_name: &str,
) -> Option<(
    Rc<crate::v1_std_core::Node>,
    Rc<crate::v1_std_core::Node>,
    Rc<im::HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
)> {
    let roots = ["dag".to_string(), "src/v2".to_string()];
    let (_sources, intern, si, _modules, graph) = graph_from_scoped(
        "dag/test/fixture/key_realization_seeding_demanded.dag",
        &roots,
    );
    let scope = Rc::new(infer::DeclarationScope::ReachableFrom {
        requested: Rc::new(im::Vector::from(vec![
            "kr_seed_entry_with_homonyms".to_string()
        ])),
    });
    let pass = infer::typecheck_with_provider_roots(
        graph.clone(),
        si.clone(),
        intern.clone(),
        scope,
        Rc::new(im::Vector::new()),
        true,
        Rc::new(im::Vector::new()),
        Rc::new(im::Vector::new()),
    );
    for m in pass.graph.modules.iter() {
        for item in m.items.iter() {
            if item.name == fn_name {
                let param = item.params.iter().find(|p| p.name == param_name)?.clone();
                let operand = item
                    .body
                    .clone()
                    .or_else(|| item.children.last().cloned())?;
                return Some((param, operand, si.clone()));
            }
        }
    }
    None
}

#[test]
fn the_write_site_verdict_joins_the_one_judgment_at_typed_map_arguments() {
    let no_frame = Rc::new(im::Vector::<String>::new());
    let no_value_params = Rc::new(im::Vector::<Rc<crate::v1_std_core::Node>>::new());
    let no_let_inits = crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_std_core::Node>>();
    let admitted_param = typed_fixture_param_type("kr_seed_reader", "m")
        .expect("typed kr_seed_reader has its map parameter");
    assert_eq!(
        crate::v1_compiler_emit_rust::admitted_map_write_bridge_verdict(
            "rc_map_insert".to_string(),
            Some(admitted_param.clone()),
            crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_std_core::NewlineIndex>>(),
            no_frame.clone(),
            no_value_params.clone(),
            no_let_inits.clone(),
        ),
        Rc::new(crate::v1_compiler_emit_rust::MapWriteBridgeVerdict::AdoptAdmittedBridge),
        "a declared Map<NodeOccurrence, _> parameter position rides the representative-preserving authority"
    );
    assert_eq!(
        crate::v1_compiler_emit_rust::admitted_map_write_bridge_verdict(
            "rc_list_push".to_string(),
            Some(admitted_param.clone()),
            crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_std_core::NewlineIndex>>(),
            no_frame.clone(),
            no_value_params.clone(),
            no_let_inits.clone(),
        ),
        Rc::new(crate::v1_compiler_emit_rust::MapWriteBridgeVerdict::KeepSelectedBridge),
        "the override redirects only the plain map-write bridge the rows already selected"
    );
    let structural_param = typed_fixture_param_type("kr_seed_int_reader", "m")
        .expect("typed kr_seed_int_reader has its map parameter");
    assert_eq!(
        crate::v1_compiler_emit_rust::admitted_map_write_bridge_verdict(
            "rc_map_insert".to_string(),
            Some(structural_param.clone()),
            crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_std_core::NewlineIndex>>(),
            no_frame.clone(),
            no_value_params.clone(),
            no_let_inits.clone(),
        ),
        Rc::new(crate::v1_compiler_emit_rust::MapWriteBridgeVerdict::KeepSelectedBridge),
        "a kernel-keyed map keeps the bridge its rows chose"
    );
    let (m_param, m_operand, fixture_si) =
        typed_fixture_frame_operand("kr_seed_generic_param", "m")
            .expect("kr_seed_generic_param carries its parameter and its reference body");
    let m_frame = Rc::new(im::vector![m_param.clone()]);
    assert_eq!(
        crate::v1_compiler_emit_rust::admitted_map_write_bridge_verdict(
            "rc_map_insert".to_string(),
            Some(m_operand.clone()),
            fixture_si.clone(),
            no_frame.clone(),
            m_frame.clone(),
            no_let_inits.clone(),
        ),
        Rc::new(crate::v1_compiler_emit_rust::MapWriteBridgeVerdict::KeepSelectedBridge),
        "a generic binder key WITHOUT a supplied disposition is UNJUDGED -- never assumed admitted"
    );
    let supplied_k = Rc::new(im::vector!["K".to_string()]);
    assert_eq!(
        crate::v1_compiler_emit_rust::admitted_map_write_bridge_verdict(
            "rc_map_insert".to_string(),
            Some(m_operand),
            fixture_si.clone(),
            supplied_k,
            m_frame,
            no_let_inits.clone(),
        ),
        Rc::new(
            crate::v1_compiler_emit_rust::MapWriteBridgeVerdict::BranchOnGenericKeyRetention {
                binder: "K".to_string()
            }
        ),
        "a demanded key binder with a recorded instantiation branches on the call site's disposition"
    );
}

fn key_retention_door_node(
    name: &str,
    expr: crate::v1_std_core::ExprData,
) -> Rc<crate::v1_std_core::Node> {
    Rc::new(crate::v1_std_core::Node {
        ident: std::option::Option::None,
        occurrence_identity: Rc::new(
            crate::v1_std_core::NodeOccurrenceIdentity::OccurrenceSynthetic,
        ),
        name: name.to_string(),
        span: crate::v1_std_core::no_span(),
        ident_span: std::option::Option::None,
        children: Rc::new(im::Vector::new()),
        connective: crate::v1_std_core::Connective::NoConnective,
        params: Rc::new(im::Vector::new()),
        inferred: std::option::Option::None,
        return_cardinality: crate::v1_std_core::Cardinality::Required,
        uses: Rc::new(im::Vector::new()),
        body: std::option::Option::None,
        transport: std::option::Option::None,
        properties: Rc::new(im::Vector::new()),
        type_annotation: std::option::Option::None,
        is_self_recursive: false,
        has_non_tail_self_call: false,
        match_pattern: std::option::Option::None,
        module_item_kind: crate::v1_std_core::ParsedModuleItemKind::NotAModuleItem,
        declaration_marker: crate::v1_std_core::DeclarationMarker::Unmarked,
        declaration: std::option::Option::None,
        expr_data: Rc::new(expr),
    })
}

#[test]
fn a_demanded_key_binder_with_no_supplied_evidence_refuses_at_the_lowering_door() {
    let callee_key =
        "test.fixture.key_realization_seeding_demanded.kr_generic_write_needs_evidence";
    let mut binder_map: im::HashMap<String, String> = im::HashMap::new();
    binder_map.insert("K".to_string(), "K".to_string());
    let mut fn_binders: im::HashMap<String, Rc<im::HashMap<String, String>>> = im::HashMap::new();
    fn_binders.insert(callee_key.to_string(), Rc::new(binder_map));
    let emit_info = Rc::new(crate::v1_compiler_infer_emit_info::EmitGraphInfo {
        fn_key_retention_binders: Rc::new(fn_binders),
        frame_key_retention_binders: Rc::new(im::Vector::new()),
        ..(*crate::v1_compiler_infer_emit_info::empty_emit_graph_info()).clone()
    });
    let plan: Rc<im::Vector<Rc<crate::v1_std_core::ResolvedCallFormal>>> = Rc::new(
        im::Vector::unit(Rc::new(crate::v1_std_core::ResolvedCallFormal {
            formal_index: 1,
            formal: Rc::new(crate::v1_std_core::ResolvedFormal {
                parameter_identity: "key".to_string(),
                declared_type: key_retention_door_node(
                    "K",
                    crate::v1_std_core::ExprData::NoExprData,
                ),
                declaration_bound_conformance: key_retention_door_node(
                    "",
                    crate::v1_std_core::ExprData::NoExprData,
                ),
                substitution_basis: key_retention_door_node(
                    "",
                    crate::v1_std_core::ExprData::NoExprData,
                ),
            }),
            matched_argument_index: Some(0),
        })),
    );
    let call_semantics = Rc::new(
        crate::v1_std_core::CallSemantics::ResolvedDirectCallSemantics {
            target: Rc::new(crate::v1_std_core::CallTargetIdentity::CallableTargetUndetermined),
            application_plan: plan.clone(),
        },
    );
    let opaque_operand = key_retention_door_node(
        "unsolved_placeholder",
        crate::v1_std_core::ExprData::ExprVar {
            binding_kind: std::option::Option::None,
        },
    );
    let scope = Rc::new(crate::v1_compiler_infer::InferScope {
        type_env: crate::v1_compiler_infer_env::empty_type_env(),
        func_env: Rc::new(crate::v1_compiler_infer_sigs::ResolvedFuncEnv {
            name: String::new(),
            local: crate::v1_rt::rc_empty_map::<
                String,
                Rc<crate::v1_compiler_infer_sigs::ResolvedFuncSig>,
            >(),
            parents: Rc::new(im::Vector::new()),
        }),
        locals: crate::v1_rt::rc_empty_map::<String, Rc<crate::v1_compiler_infer_env::TypeBinding>>(
        ),
        body_locals: crate::v1_rt::rc_empty_map::<String, bool>(),
        match_bound_names: crate::v1_rt::rc_empty_map::<String, bool>(),
        module_name: "test.fixture.key_realization_seeding_demanded".to_string(),
        service_registry: crate::v1_rt::rc_empty_map::<
            String,
            Rc<im::Vector<Rc<crate::v1_compiler_infer_service::OpEntry>>>,
        >(),
        item_registry: crate::v1_rt::rc_empty_map::<
            String,
            Rc<crate::v1_compiler_infer_items::ItemInfo>,
        >(),
        lambda_param_provenance: crate::v1_rt::rc_empty_map::<
            String,
            Rc<crate::std_induction::SubValueRelation>,
        >(),
        caller_decl_name: "kr_unsupplied_caller".to_string(),
        in_flight_lambda_param_names: Rc::new(im::Vector::new()),
        enclosing_declared_type_param_names: Rc::new(im::Vector::new()),
    });
    let hidden = crate::v1_compiler_emit_rust::map_key_retention_call_args(
        callee_key.to_string(),
        scope.module_name.clone(),
        std::option::Option::None,
        Some(call_semantics),
        std::option::Option::None,
        Rc::new(im::Vector::unit(opaque_operand)),
        scope.type_env.source_indices.clone(),
        Some(scope.type_env.clone()),
        emit_info,
    );
    assert_eq!(
        hidden.len(),
        1,
        "one demanded binder yields exactly one hidden disposition: {hidden:?}"
    );
    let text = hidden
        .iter()
        .next()
        .unwrap_or_else(|| panic!("the demanded binder produced no disposition at all"));
    assert!(
        text.contains("EMIT REFUSED: the key-retention disposition for generic map-key binder K could not be decided at the call site"),
        "a demanded binder whose key-carrying argument carries no resolved type and names no binding lowers to the LOCATED refusal, not a silent bridge: {text}"
    );
    assert!(
        !text.contains("rc_map_insert") && !text.contains("OrdinaryInsert"),
        "the refusal must never smuggle in the ordinary insert for a demanded binder: {text}"
    );
}
