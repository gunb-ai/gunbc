//! CALLER-RESOURCE ADMISSION IS JUDGED ONCE, AT INFERENCE, OVER THE COMPLETED GRAPH (PR #18223).
//!
//! Two authorities, both proven here:
//!
//! 1. THE TYPED-CACHE ASSEMBLY ROUTE. `resolved_graph_from_sources_cold_and_cached_for_test`
//!    runs the typed resolve cold, then again with ONLY the per-closure graph memo cleared, so
//!    the second run must be served by the typed-module all-hits probe
//!    (`finish_resolved_graph_assembly`). Both runs refuse a cross-module offending call with
//!    exactly one `CallerResourceNotEstablished` and zero `CallerResourceEmissionInvariantBreached`,
//!    and the probe counter (not an assumption) proves the second run's service. Removing the
//!    pass call in `finish_resolved_graph_assembly` turns BOTH runs green -- that mutation is
//!    the discriminating control for this second assembly point.
//!
//! 2. THE PASS AT ITS OWN INTERFACE. The emitter consumes inference-established bindings and
//!    refuses missing or inconsistent evidence as an invariant breach; it never re-judges. A
//!    typed call handed to `call_admission_pass_modules` with exactly the semantics shape the
//!    borrowed-declaration route types (`PlainCallSemantics`) is judged from the complete
//!    registry: red with the caller's binding absent, green with it present. The emission gate
//!    (`admission_evidence_diagnostics`) then refuses `NoAdmissionEvidence` and equal-length
//!    corrupted bindings on an effectful callee, and admits what the pass established.
//!    No authored source is known to reach the borrowed-declaration arm in `04_infer.dag`; the
//!    pass judges the completed graph, whatever route typed the call.

use std::collections::HashMap;
use std::rc::Rc;

use v1_compiler::cli_run::{
    build_multi_entry_index, resolve_virtual_entry_compile_closure,
    resolved_graph_from_sources_cold_and_cached_for_test, resolved_graph_from_sources_for_test,
};
use v1_compiler::v1_compiler_compile::{ResolvedGraph, SourceFile};
use v1_compiler::v1_compiler_emit_rust::admission_evidence_diagnostics;
use v1_compiler::v1_compiler_infer::call_admission_pass_modules;
use v1_compiler::v1_compiler_infer_items::{ItemInfo, TypedModule};
use v1_compiler::v1_std_core::{
    callable_identity, CallAdmissionEvidence, CallSemantics, CallTargetIdentity,
    CompilerDiagnostic, DeclaredCallableIdentity, ErrorNode, EstablishedResourceBinding, ExprData,
    Node,
};

use crate::helpers::workspace_root;

const CALLEE_PATH: &str = "probe/ra_callee.dag";
const CALLER_PATH: &str = "probe/ra_caller.dag";
const CALLEE_MODULE: &str = "probe.ra_callee";
const CALLER_MODULE: &str = "probe.ra_caller";
const CALLEE_DECL: &str = "reads";
const CALLER_DECL: &str = "go";

fn callee_source() -> String {
    "module probe.ra_callee\nimport std.types { String }\nimport std.resources { Filesystem }\nfn reads(path: String) -> String uses fs: Filesystem {\n  filesystem_read(path)\n}\n"
        .to_string()
}

/// Caller without the callee's `Filesystem` binding: the offense the pass must refuse.
fn caller_red_source() -> String {
    "module probe.ra_caller\nimport std.types { String }\nimport probe.ra_callee\nfn go(path: String) -> String {\n  reads(path: path)\n}\n"
        .to_string()
}

/// Caller with the binding established: the same call is admitted.
fn caller_green_source() -> String {
    "module probe.ra_caller\nimport std.types { String }\nimport std.resources { Filesystem }\nimport probe.ra_callee\nfn go(path: String) -> String uses fs: Filesystem {\n  reads(path: path)\n}\n"
        .to_string()
}

fn scratch_dir(tag: &str) -> std::path::PathBuf {
    let dir = std::env::temp_dir().join(format!(
        "gunbc-admission-authority-{}-{}",
        tag,
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(dir.join("probe")).expect("scratch probe dir");
    dir
}

fn write_fixture(dir: &std::path::Path, caller: &str) {
    std::fs::write(dir.join(CALLEE_PATH), callee_source()).expect("write callee");
    std::fs::write(dir.join(CALLER_PATH), caller).expect("write caller");
}

fn roots(dir: &std::path::Path) -> Vec<String> {
    vec![
        workspace_root().join("dag").to_string_lossy().into_owned(),
        dir.to_string_lossy().into_owned(),
    ]
}

fn closure(dir: &std::path::Path, caller: &str) -> Vec<Rc<SourceFile>> {
    resolve_virtual_entry_compile_closure(CALLER_PATH, caller, &roots(dir))
        .unwrap_or_else(|e| panic!("compile closure: {e}"))
}

fn count_class(diags: &[Rc<ErrorNode>], class: fn(&CompilerDiagnostic) -> bool) -> usize {
    diags
        .iter()
        .filter(|d| class(d.diagnostic.as_ref()))
        .count()
}

fn is_not_established(d: &CompilerDiagnostic) -> bool {
    matches!(d, CompilerDiagnostic::CallerResourceNotEstablished { .. })
}

fn is_invariant_breach(d: &CompilerDiagnostic) -> bool {
    matches!(
        d,
        CompilerDiagnostic::CallerResourceEmissionInvariantBreached { .. }
    )
}

/// The caller's typed call node: the `ExprCall` under `probe.ra_caller`'s `go` that names the
/// callee as a source declaration. Panics if the fixture no longer reaches that route, so the
/// control cannot pass silently on a drifted fixture.
fn find_callee_call(
    modules: &Rc<Vec<Rc<TypedModule>>>,
) -> (Rc<TypedModule>, Rc<Node>, Rc<CallTargetIdentity>) {
    fn search(n: &Node) -> Option<Rc<CallTargetIdentity>> {
        if let ExprData::ExprCall {
            call_semantics: Some(cs),
            ..
        } = n.expr_data.as_ref()
        {
            let target = match cs.as_ref() {
                CallSemantics::PlainCallSemantics { target, .. } => Some(target.clone()),
                CallSemantics::ResolvedDirectCallSemantics { target, .. } => Some(target.clone()),
                _ => None,
            };
            if let Some(t) = target {
                if matches!(
                    t.as_ref(),
                    CallTargetIdentity::SourceDeclarationCall { owner_module_path, decl_name }
                        if owner_module_path == CALLEE_MODULE && decl_name == CALLEE_DECL
                ) {
                    return Some(t);
                }
            }
        }
        for c in n.children.iter() {
            if let Some(t) = search(c) {
                return Some(t);
            }
        }
        if let Some(b) = &n.body {
            if let Some(t) = search(b) {
                return Some(t);
            }
        }
        None
    }
    for m in modules.iter() {
        if m.type_env.module_path != CALLER_MODULE {
            continue;
        }
        for item in m.items.iter() {
            if let Some(target) = search(item) {
                // Rebuild to the CALL node itself: re-search from each child/body to locate it.
                fn find_node<'a>(n: &'a Rc<Node>, out: &mut Option<Rc<Node>>) {
                    if let ExprData::ExprCall {
                        call_semantics: Some(cs),
                        ..
                    } = n.expr_data.as_ref()
                    {
                        let hits = match cs.as_ref() {
                            CallSemantics::PlainCallSemantics { target, .. }
                            | CallSemantics::ResolvedDirectCallSemantics { target, .. } => {
                                matches!(
                                    target.as_ref(),
                                    CallTargetIdentity::SourceDeclarationCall { owner_module_path, decl_name }
                                        if owner_module_path == CALLEE_MODULE && decl_name == CALLEE_DECL
                                )
                            }
                            _ => false,
                        };
                        if hits {
                            if out.is_none() {
                                *out = Some(n.clone());
                            }
                            return;
                        }
                    }
                    for c in n.children.iter() {
                        find_node(c, out);
                    }
                    if let Some(b) = &n.body {
                        find_node(b, out);
                    }
                }
                let mut call: Option<Rc<Node>> = None;
                find_node(item, &mut call);
                let call = call.expect("fixture must reach a source-declaration call");
                return (m.clone(), call, target);
            }
        }
    }
    panic!("fixture must type a call from {CALLER_MODULE}.{CALLER_DECL} to {CALLEE_MODULE}.{CALLEE_DECL}")
}

fn handoff_plain_call(
    call: &Rc<Node>,
    target: &Rc<CallTargetIdentity>,
    admission: CallAdmissionEvidence,
) -> Rc<Node> {
    Rc::new(Node {
        expr_data: Rc::new(ExprData::ExprCall {
            call_semantics: Some(Rc::new(CallSemantics::PlainCallSemantics {
                target: target.clone(),
                admission,
            })),
            descent_evidence: None,
        }),
        ..call.as_ref().clone()
    })
}

fn replace_node_in(item: &Rc<Node>, old: &Rc<Node>, fresh: &Rc<Node>) -> Rc<Node> {
    fn go(n: &Rc<Node>, old: &Rc<Node>, fresh: &Rc<Node>) -> Option<Rc<Node>> {
        if Rc::ptr_eq(n, old) {
            return Some(fresh.clone());
        }
        let new_children: Option<Vec<Rc<Node>>> = {
            let mut changed = false;
            let mut out = Vec::with_capacity(n.children.len());
            for c in n.children.iter() {
                match go(c, old, fresh) {
                    Some(r) => {
                        changed = true;
                        out.push(r);
                    }
                    None => out.push(c.clone()),
                }
            }
            if changed {
                Some(out)
            } else {
                None
            }
        };
        let new_body = n.body.as_ref().and_then(|b| go(b, old, fresh));
        if new_children.is_none() && new_body.is_none() {
            return None;
        }
        Some(Rc::new(Node {
            children: Rc::new(new_children.unwrap_or_else(|| n.children.as_ref().clone())),
            body: new_body.or_else(|| n.body.clone()),
            ..n.as_ref().clone()
        }))
    }
    go(item, old, fresh).expect("call node must be reachable from the item")
}

fn module_with_item(
    m: &Rc<TypedModule>,
    old_item: &Rc<Node>,
    new_item: Rc<Node>,
) -> Rc<TypedModule> {
    let items: Vec<Rc<Node>> = m
        .items
        .iter()
        .map(|i| {
            if Rc::ptr_eq(i, old_item) {
                new_item.clone()
            } else {
                i.clone()
            }
        })
        .collect();
    Rc::new(TypedModule {
        items: Rc::new(items),
        ..m.as_ref().clone()
    })
}

fn caller_identity_key() -> String {
    callable_identity(Rc::new(DeclaredCallableIdentity {
        owner_module_path: CALLER_MODULE.to_string(),
        decl_name: CALLER_DECL.to_string(),
    }))
}

fn compile_green(
    dir: &std::path::Path,
) -> (
    Rc<ResolvedGraph>,
    Rc<HashMap<String, Rc<v1_compiler::v1_std_core::NewlineIndex>>>,
) {
    write_fixture(dir, &caller_green_source());
    let roots = roots(dir);
    let index = build_multi_entry_index(&roots);
    let sources = closure(dir, &caller_green_source());
    let (graph, source_indices, diags) =
        resolved_graph_from_sources_for_test(&index, sources.clone())
            .unwrap_or_else(|e| panic!("green fixture must resolve: {e}"));
    let breaches = count_class(&diags, |d| {
        matches!(d, CompilerDiagnostic::CallerResourceNotEstablished { .. })
            || matches!(
                d,
                CompilerDiagnostic::CallerResourceEmissionInvariantBreached { .. }
            )
            || matches!(d, CompilerDiagnostic::CallerResourceAdmissionRefused { .. })
    });
    assert_eq!(
        breaches, 0,
        "green fixture must compile with no admission diagnostics: {diags:?}"
    );
    (graph, source_indices)
}

/// The typed-cache route refuses on BOTH runs, with exact totals, and the probe counter proves
/// the second run was served from the typed cache.
#[test]
fn the_typed_cache_route_refuses_both_runs_and_the_probe_counter_proves_service() {
    let dir = scratch_dir("typed-cache");
    write_fixture(&dir, &caller_red_source());
    let index = build_multi_entry_index(&roots(&dir));
    let sources = closure(&dir, &caller_red_source());
    let (cold, cached, hits_after_cold, hits_after_cached) =
        resolved_graph_from_sources_cold_and_cached_for_test(&index, sources)
            .unwrap_or_else(|e| panic!("red fixture must resolve to diagnostics: {e}"));
    assert_eq!(
        count_class(&cold, is_not_established),
        1,
        "the cold run must refuse exactly once: {cold:?}"
    );
    assert_eq!(
        count_class(&cached, is_not_established),
        1,
        "the cached run must refuse exactly once: {cached:?}"
    );
    assert_eq!(
        count_class(&cold, is_invariant_breach),
        0,
        "an ordinary refusal is not a breach"
    );
    assert_eq!(
        count_class(&cached, is_invariant_breach),
        0,
        "an ordinary refusal is not a breach"
    );
    assert_eq!(
        hits_after_cold, 0,
        "a cold run is not served by the all-hits probe"
    );
    assert!(
        hits_after_cached > hits_after_cold,
        "the second run must be served from the typed cache (hits {} > {})",
        hits_after_cached,
        hits_after_cold
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A typed call handed to the pass in the shape the borrowed-declaration route types, with the
/// caller's registry row stripped of its bindings, is refused. Disabling the pass's judging arm
/// turns this test red -- it is the arm's own control.
#[test]
fn the_pass_refuses_a_handed_call_whose_caller_establishes_nothing() {
    let dir = scratch_dir("pass-red");
    let (graph, source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let new_item = replace_node_in(
        &caller_module_items_find(&graph.modules, &caller_module),
        &call,
        handed_call,
    );
    let new_module = module_with_item(
        &caller_module,
        &caller_module_items_find(&graph.modules, &caller_module),
        new_item.clone(),
    );
    let modules: Rc<Vec<Rc<TypedModule>>> = Rc::new(
        graph
            .modules
            .iter()
            .map(|m| {
                if Rc::ptr_eq(m, &caller_module) {
                    new_module.clone()
                } else {
                    m.clone()
                }
            })
            .collect(),
    );
    // Strip the caller's established bindings: the callee still requires Filesystem.
    let mut registry = graph.item_registry.as_ref().clone();
    let key = caller_identity_key();
    let caller_info = registry
        .get(&key)
        .unwrap_or_else(|| panic!("{} must be in the analysed registry", key))
        .clone();
    registry.insert(
        key,
        Rc::new(ItemInfo {
            resource_requirements: Rc::new(vec![]),
            ..caller_info.as_ref().clone()
        }),
    );
    let result = call_admission_pass_modules(modules, Rc::new(registry), source_indices.clone());
    assert_eq!(
        count_class(result.diagnostics.as_ref(), is_not_established),
        1,
        "the pass must refuse the handed call whose caller establishes nothing"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same handed call, judged against the complete registry with the caller's binding intact,
/// is admitted and stores the ordered bindings on the typed call.
#[test]
fn the_pass_admits_a_handed_call_and_stores_the_ordered_bindings() {
    let dir = scratch_dir("pass-green");
    let (graph, source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let item = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&item, &call, handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<Vec<Rc<TypedModule>>> = Rc::new(
        graph
            .modules
            .iter()
            .map(|m| {
                if Rc::ptr_eq(m, &caller_module) {
                    new_module.clone()
                } else {
                    m.clone()
                }
            })
            .collect(),
    );
    let result = call_admission_pass_modules(
        modules.clone(),
        graph.item_registry.clone(),
        source_indices.clone(),
    );
    assert_eq!(
        count_class(result.diagnostics.as_ref(), is_not_established),
        0
    );
    assert_eq!(
        count_class(result.diagnostics.as_ref(), is_invariant_breach),
        0
    );
    // The rewritten node carries Admitted evidence with the callee's one requirement bound.
    let (mutated_module, mutated_call, _) = find_callee_call(&result.modules);
    let _ = mutated_module;
    match mutated_call.expr_data.as_ref() {
        ExprData::ExprCall {
            call_semantics:
                Some(Rc::new(CallSemantics::PlainCallSemantics {
                    admission: CallAdmissionEvidence::Admitted { bindings },
                    ..
                })),
            ..
        } => assert_eq!(
            bindings.len(),
            1,
            "the callee requires exactly one resource"
        ),
        other => panic!("the admitted call must carry Admitted evidence, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The emission gate refuses a typed call on an effectful callee that carries no admission
/// evidence at all: an invariant breach, never emitted Rust that panics.
#[test]
fn the_emission_gate_refuses_a_call_with_missing_admission_evidence() {
    let dir = scratch_dir("gate-missing");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let item = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&item, &call, handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<Vec<Rc<TypedModule>>> = Rc::new(
        graph
            .modules
            .iter()
            .map(|m| {
                if Rc::ptr_eq(m, &caller_module) {
                    new_module.clone()
                } else {
                    m.clone()
                }
            })
            .collect(),
    );
    let typed = Rc::new(ResolvedGraph {
        modules,
        item_registry: graph.item_registry.clone(),
        item_leaf_owner_modules: graph.item_leaf_owner_modules.clone(),
        diagnostics: Rc::new(vec![]),
    });
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        1,
        "missing evidence on an effectful callee is an invariant breach at emission"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Equal length is not agreement: a binding list the same length as the callee's requirements
/// but with the resource identities erased is refused by the gate.
#[test]
fn the_emission_gate_refuses_equal_length_corrupted_evidence() {
    let dir = scratch_dir("gate-corrupt");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let corrupted = CallAdmissionEvidence::Admitted {
        bindings: Rc::new(vec![Rc::new(EstablishedResourceBinding {
            binding_name: "fs".to_string(),
            resource_decl: None,
        })]),
    };
    let handed_call = handoff_plain_call(&call, &target, corrupted);
    let item = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&item, &call, handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<Vec<Rc<TypedModule>>> = Rc::new(
        graph
            .modules
            .iter()
            .map(|m| {
                if Rc::ptr_eq(m, &caller_module) {
                    new_module.clone()
                } else {
                    m.clone()
                }
            })
            .collect(),
    );
    let typed = Rc::new(ResolvedGraph {
        modules,
        item_registry: graph.item_registry.clone(),
        item_leaf_owner_modules: graph.item_leaf_owner_modules.clone(),
        diagnostics: Rc::new(vec![]),
    });
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        1,
        "a swapped or erased resource identity of equal length is an invariant breach"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// What the pass establishes, the gate admits: the consumed evidence renders with no breach.
#[test]
fn the_emission_gate_admits_what_the_pass_established() {
    let dir = scratch_dir("gate-green");
    let (graph, source_indices) = compile_green(&dir);
    let result = call_admission_pass_modules(
        graph.modules.clone(),
        graph.item_registry.clone(),
        source_indices.clone(),
    );
    let typed = Rc::new(ResolvedGraph {
        modules: result.modules.clone(),
        item_registry: graph.item_registry.clone(),
        item_leaf_owner_modules: graph.item_leaf_owner_modules.clone(),
        diagnostics: Rc::new(vec![]),
    });
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        0,
        "pass-established evidence must render with no breach: {breaches:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The caller's typed item node (the `go` declaration) in its assembled module.
fn caller_module_items_find(
    modules: &Rc<Vec<Rc<TypedModule>>>,
    caller_module: &Rc<TypedModule>,
) -> Rc<Node> {
    let (_, call, _) = find_callee_call(modules);
    // The item is the ancestor carrying the call; recover it by the module's item list.
    for item in caller_module.items.iter() {
        let mut found = false;
        fn has(n: &Rc<Node>, needle: &Rc<Node>) -> bool {
            if Rc::ptr_eq(n, needle) {
                return true;
            }
            n.children.iter().any(|c| has(c, needle))
                || n.body.as_ref().map(|b| has(b, needle)).unwrap_or(false)
        }
        if has(item, &call) {
            found = true;
        }
        if found {
            return item.clone();
        }
    }
    panic!("the caller module must carry an item containing the call")
}
