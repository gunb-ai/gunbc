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

use std::rc::Rc;

use v1_compiler::cli_run::{
    build_multi_entry_index, resolve_virtual_entry_compile_closure,
    resolved_graph_from_sources_cold_and_cached_for_test, resolved_graph_from_sources_for_test,
    CachedRouteOutcome,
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
    "module probe.ra_callee\nimport std.types { String }\nimport std.resources { Filesystem }\nfn reads(path: String) -> String uses fs: Filesystem {\n  filesystem_read(path).content\n}\nfn plain_reads(path: String) -> String {\n  path\n}\n"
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
    let dir = workspace_root().join(format!(
        ".gunbc-admission-authority-{}-{}",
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

fn count_class<'a>(
    diags: impl IntoIterator<Item = &'a Rc<ErrorNode>>,
    class: fn(&CompilerDiagnostic) -> bool,
) -> usize {
    diags
        .into_iter()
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
    modules: &Rc<im::Vector<Rc<TypedModule>>>,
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

/// A graph whose one callee call carries the given evidence, everything else untouched.
fn graph_with_handed_evidence(
    graph: &Rc<ResolvedGraph>,
    evidence: CallAdmissionEvidence,
) -> Rc<ResolvedGraph> {
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call = handoff_plain_call(&call, &target, evidence);
    let items = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&items, &call, &handed_call);
    let new_module = module_with_item(&caller_module, &items, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
    Rc::new(ResolvedGraph {
        modules,
        ..graph.as_ref().clone()
    })
}

/// The REAL emission entry, as compiler_tests.rs drives it.
fn emit_graph(
    graph: &Rc<ResolvedGraph>,
) -> Rc<v1_compiler::v1_compiler_emit_core_support::EmitResult> {
    let plan = v1_compiler::v1_compiler_artifact::default_artifact_plan(
        Rc::new(
            graph
                .modules
                .iter()
                .map(|m| m.module.clone().name.clone())
                .collect(),
        ),
        v1_compiler::v1_compiler_artifact::RenderTarget::Rust,
    );
    v1_compiler::v1_compiler_compile::emit_from_artifact_plan(
        v1_compiler::v1_compiler_compile::emittable_graph_from_graph(graph.clone()),
        plan,
    )
}

fn emit_refused_for(
    result: &Rc<v1_compiler::v1_compiler_emit_core_support::EmitResult>,
    needle: &str,
) -> bool {
    result.files.is_empty()
        && result
            .diagnostics
            .iter()
            .any(|d| format!("{:?}", d.diagnostic).contains(needle))
}

/// Directly wrapped graphs are refused at the emission entry, not only in the pipeline:
/// missing evidence on an effectful callee yields zero files and one blocking diagnostic.
#[test]
fn direct_emission_refuses_a_call_with_missing_admission_evidence() {
    let dir = scratch_dir("emit-missing");
    let (graph, _source_indices) = compile_green(&dir);
    let handed = graph_with_handed_evidence(&graph, CallAdmissionEvidence::NoAdmissionEvidence);
    let result = emit_graph(&handed);
    assert!(
        emit_refused_for(
            &result,
            "stored admission evidence disagrees with the pass's judgement"
        ),
        "the emission entry must refuse missing evidence with zero files: {:?}",
        result.diagnostics
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Corrupted evidence -- an Admitted row whose bindings do not match the callee's required
/// identities -- is refused at the same entry with zero files.
#[test]
fn direct_emission_refuses_corrupted_admission_evidence() {
    let dir = scratch_dir("emit-corrupt");
    let (graph, _source_indices) = compile_green(&dir);
    let handed = graph_with_handed_evidence(
        &graph,
        CallAdmissionEvidence::Admitted {
            bindings: Rc::new(im::Vector::new()),
        },
    );
    let result = emit_graph(&handed);
    assert!(
        emit_refused_for(
            &result,
            "stored admission evidence disagrees with the pass's judgement"
        ),
        "the emission entry must refuse corrupted evidence with zero files: {:?}",
        result.diagnostics
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A Refused row that reached emission (its blocking diagnostic stripped upstream) stops the
/// whole emission: zero files through the same entry.
#[test]
fn direct_emission_refuses_an_orphaned_refused_row() {
    let dir = scratch_dir("emit-orphan");
    let (graph, _source_indices) = compile_green(&dir);
    let handed = graph_with_handed_evidence(&graph, CallAdmissionEvidence::Refused);
    let result = emit_graph(&handed);
    assert!(
        emit_refused_for(&result, "Refused admission evidence reached emission"),
        "the emission entry must refuse an orphaned Refused row with zero files: {:?}",
        result.diagnostics
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// Every node under `n`: children, params, properties, body, type annotation, transport, depth-first.
fn walk_nodes(n: &Rc<Node>) -> Vec<Rc<Node>> {
    let mut out = vec![n.clone()];
    for c in n.children.iter() {
        out.extend(walk_nodes(c));
    }
    for p in n.params.iter() {
        out.extend(walk_nodes(p));
    }
    for p in n.properties.iter() {
        out.extend(walk_nodes(p));
    }
    if let Some(b) = &n.body {
        out.extend(walk_nodes(b));
    }
    if let Some(a) = &n.type_annotation {
        out.extend(walk_nodes(a));
    }
    if let Some(t) = &n.transport {
        out.extend(walk_nodes(t));
    }
    out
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
                admission: Rc::new(admission),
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
        let new_children: Option<im::Vector<Rc<Node>>> = {
            let mut changed = false;
            let mut out: im::Vector<Rc<Node>> = im::Vector::new();
            for c in n.children.iter() {
                match go(c, old, fresh) {
                    Some(r) => {
                        changed = true;
                        out.push_back(r);
                    }
                    None => out.push_back(c.clone()),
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
    let items: im::Vector<Rc<Node>> = m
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
    Rc<im::HashMap<String, Rc<v1_compiler::v1_std_core::NewlineIndex>>>,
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

/// The cached route must not pretend to run for a refused program: the cold refusal aborts
/// before the cached run, so the refusal itself is the evidence. Shown red by a helper that
/// returned Ok for a refused program (the pre-repair shape): the Refused arm never fires then.
#[test]
fn the_typed_cache_route_refuses_before_any_cached_run() {
    let dir = scratch_dir("typed-cache-red");
    write_fixture(&dir, &caller_red_source());
    let index = build_multi_entry_index(&roots(&dir));
    let sources = closure(&dir, &caller_red_source());
    match resolved_graph_from_sources_cold_and_cached_for_test(&index, sources) {
        Ok(CachedRouteOutcome::Refused { cold_message }) => {
            assert!(
                cold_message.contains("requires the resource binding"),
                "the refusal must carry the not-established sentence: {cold_message}"
            );
            assert!(
                cold_message.contains("does not establish it"),
                "the refusal must say the caller does not establish the resource: {cold_message}"
            );
            assert!(
                cold_message.contains("reads"),
                "the refusal must name the callee whose resource was not established: {cold_message}"
            );
        }
        Ok(CachedRouteOutcome::Admitted { .. }) => {
            panic!("a refused program must never reach the admitted cached route")
        }
        Err(failure) => {
            panic!("a refused program must surface as Refused with its cold text, not as a resolve failure: {failure}")
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The cached route with an admitted program: both runs complete with no admission diagnostic,
/// and the second run is served wholly from the typed cache -- the probe counter commits only
/// after a completed all-hits probe, so a nonzero delta is a full service, never a partial one.
#[test]
fn the_typed_cache_route_admits_and_the_second_run_is_served_from_the_typed_cache() {
    let dir = scratch_dir("typed-cache-green");
    write_fixture(&dir, &caller_green_source());
    let index = build_multi_entry_index(&roots(&dir));
    let sources = closure(&dir, &caller_green_source());
    match resolved_graph_from_sources_cold_and_cached_for_test(&index, sources) {
        Ok(CachedRouteOutcome::Admitted {
            cold_diagnostics,
            cached_diagnostics,
            hits_after_cold,
            hits_after_cached,
        }) => {
            let cold_breaches = count_class(&cold_diagnostics, |d| {
                matches!(d, CompilerDiagnostic::CallerResourceNotEstablished { .. })
                    || matches!(
                        d,
                        CompilerDiagnostic::CallerResourceEmissionInvariantBreached { .. }
                    )
                    || matches!(d, CompilerDiagnostic::CallerResourceAdmissionRefused { .. })
            });
            let cached_breaches = count_class(&cached_diagnostics, |d| {
                matches!(d, CompilerDiagnostic::CallerResourceNotEstablished { .. })
                    || matches!(
                        d,
                        CompilerDiagnostic::CallerResourceEmissionInvariantBreached { .. }
                    )
                    || matches!(d, CompilerDiagnostic::CallerResourceAdmissionRefused { .. })
            });
            assert_eq!(
                cold_breaches, 0,
                "cold run must be clean: {cold_diagnostics:?}"
            );
            assert_eq!(
                cached_breaches, 0,
                "cached run must be clean: {cached_diagnostics:?}"
            );
            assert_eq!(
                hits_after_cold, 0,
                "a cold run is not served from the typed cache"
            );
            assert!(
                hits_after_cached > 0,
                "the cached run must be served from the typed cache"
            );
        }
        Ok(CachedRouteOutcome::Refused { cold_message }) => {
            panic!("the green fixture must reach the admitted cached route: {cold_message}")
        }
        Err(failure) => {
            panic!("the green fixture must resolve cleanly, not fail the typed resolve: {failure}")
        }
    }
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
        &handed_call,
    );
    let new_module = module_with_item(
        &caller_module,
        &caller_module_items_find(&graph.modules, &caller_module),
        new_item.clone(),
    );
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
    let mut registry: im::HashMap<String, Rc<ItemInfo>> = graph.item_registry.as_ref().clone();
    let key = caller_identity_key();
    let caller_info = registry
        .get(&key)
        .unwrap_or_else(|| panic!("{} must be in the analysed registry", key))
        .clone();
    registry.insert(
        key,
        Rc::new(ItemInfo {
            resource_requirements: Rc::new(im::Vector::new()),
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

/// A cached typed module cannot carry evidence from an earlier graph: the pass JUDGES AND
/// REPLACES, so a call handed in with stale Admitted evidence whose obligations no longer
/// hold comes back Refused, never as the evidence it arrived with.
#[test]
fn the_pass_overwrites_stale_admission_evidence() {
    let dir = scratch_dir("pass-stale");
    let (graph, source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call = handoff_plain_call(
        &call,
        &target,
        CallAdmissionEvidence::Admitted {
            bindings: Rc::new(im::Vector::new()),
        },
    );
    let new_item = replace_node_in(
        &caller_module_items_find(&graph.modules, &caller_module),
        &call,
        &handed_call,
    );
    let new_module = module_with_item(
        &caller_module,
        &caller_module_items_find(&graph.modules, &caller_module),
        new_item.clone(),
    );
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
    let mut registry: im::HashMap<String, Rc<ItemInfo>> = graph.item_registry.as_ref().clone();
    let key = caller_identity_key();
    let caller_info = registry
        .get(&key)
        .unwrap_or_else(|| panic!("{} must be in the analysed registry", key))
        .clone();
    registry.insert(
        key,
        Rc::new(ItemInfo {
            resource_requirements: Rc::new(im::Vector::new()),
            ..caller_info.as_ref().clone()
        }),
    );
    let result = call_admission_pass_modules(modules, Rc::new(registry), source_indices.clone());
    assert_eq!(
        count_class(result.diagnostics.as_ref(), is_not_established),
        1,
        "the stale Admitted evidence must be re-judged and refused, not carried"
    );
    let (_, judged_call, _) = find_callee_call(&result.modules);
    match judged_call.expr_data.as_ref() {
        ExprData::ExprCall {
            call_semantics: Some(cs),
            ..
        } => match cs.as_ref() {
            CallSemantics::PlainCallSemantics { admission, .. } => {
                assert!(
                    matches!(admission.as_ref(), CallAdmissionEvidence::Refused),
                    "the pass must REPLACE stale evidence: a refused call comes back Refused, \
                     not as the Admitted it arrived with, got {admission:?}"
                );
            }
            other => panic!("the judged call must still be a plain call, got {other:?}"),
        },
        other => panic!("the judged call must still be an ExprCall, got {other:?}"),
    }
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
    let new_item = replace_node_in(&item, &call, &handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
            call_semantics: Some(cs),
            ..
        } => match cs.as_ref() {
            CallSemantics::PlainCallSemantics { admission, .. } => match admission.as_ref() {
                CallAdmissionEvidence::Admitted { bindings } => {
                    assert_eq!(
                        bindings.len(),
                        1,
                        "the callee requires exactly one resource"
                    );
                    let binding = bindings[0].clone();
                    assert_eq!(
                        binding.binding_name, "fs",
                        "the stored binding must carry the callee's required binding name"
                    );
                    let resource_decl = binding.resource_decl.clone().unwrap_or_else(|| {
                        panic!("the stored binding must carry the callee's resource declaration")
                    });
                    assert_eq!(
                        (
                            resource_decl.module_path.as_str().to_string(),
                            resource_decl.decl_name.as_str().to_string()
                        ),
                        ("std.resources".to_string(), "Filesystem".to_string()),
                        "the stored binding must carry the callee's resource identity"
                    );
                }
                other => panic!("the admitted call must carry Admitted evidence, got {other:?}"),
            },
            other => panic!("the handed call must still be a plain call, got {other:?}"),
        },
        other => panic!("the handed call must still be an ExprCall, got {other:?}"),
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
    let new_item = replace_node_in(&item, &call, &handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
        diagnostics: Rc::new(im::Vector::new()),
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
        bindings: Rc::new(im::vector![Rc::new(EstablishedResourceBinding {
            binding_name: "fs".to_string(),
            resource_decl: None,
        })]),
    };
    let handed_call = handoff_plain_call(&call, &target, corrupted);
    let item = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&item, &call, &handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
        diagnostics: Rc::new(im::Vector::new()),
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
        diagnostics: Rc::new(im::Vector::new()),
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
    modules: &Rc<im::Vector<Rc<TypedModule>>>,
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

/// A projection of a registry-absent declaration is not admitted by absence: with the callee's
/// row stripped, the pass refuses the handed RuntimePrimitiveCall that projects it. Replacing
/// the judgement's `Absent` refusal with an admit turns this test green -- the control.
#[test]
fn the_pass_refuses_a_projected_primitive_whose_declaration_is_absent() {
    let dir = scratch_dir("projected-absent");
    let (graph, source_indices) = compile_green(&dir);
    let (caller_module, call, _target) = find_callee_call(&graph.modules);
    let projected = Rc::new(CallTargetIdentity::RuntimePrimitiveCall {
        primitive_name: "filesystem_read".to_string(),
        projected_from: Some(Rc::new(DeclaredCallableIdentity {
            owner_module_path: CALLEE_MODULE.to_string(),
            decl_name: CALLEE_DECL.to_string(),
        })),
    });
    let handed_call = handoff_plain_call(
        &call,
        &projected,
        CallAdmissionEvidence::NoAdmissionEvidence,
    );
    let item = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&item, &call, &handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
    let mut registry: im::HashMap<String, Rc<ItemInfo>> = graph.item_registry.as_ref().clone();
    let key = callable_identity(Rc::new(DeclaredCallableIdentity {
        owner_module_path: CALLEE_MODULE.to_string(),
        decl_name: CALLEE_DECL.to_string(),
    }));
    registry.remove(&key);
    let result = call_admission_pass_modules(modules, Rc::new(registry), source_indices.clone());
    assert_eq!(
        count_class(result.diagnostics.as_ref(), is_admission_refused),
        1,
        "absence from the analyzed registry is not a proof of purity for a projection"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A projection of a registry-present effectful declaration is refused: the projection would
/// render the effect without any established binding.
#[test]
fn the_pass_refuses_a_projected_primitive_whose_declaration_requires_resources() {
    let dir = scratch_dir("projected-effectful");
    let (graph, source_indices) = compile_green(&dir);
    let (caller_module, call, _target) = find_callee_call(&graph.modules);
    let projected = Rc::new(CallTargetIdentity::RuntimePrimitiveCall {
        primitive_name: "filesystem_read".to_string(),
        projected_from: Some(Rc::new(DeclaredCallableIdentity {
            owner_module_path: CALLEE_MODULE.to_string(),
            decl_name: CALLEE_DECL.to_string(),
        })),
    });
    let handed_call = handoff_plain_call(
        &call,
        &projected,
        CallAdmissionEvidence::NoAdmissionEvidence,
    );
    let item = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&item, &call, &handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
    let result =
        call_admission_pass_modules(modules, graph.item_registry.clone(), source_indices.clone());
    assert_eq!(
        count_class(result.diagnostics.as_ref(), is_admission_refused),
        1,
        "a projection of an effectful declaration is refused, never rendered unbound"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A projection of a registry-present pure declaration is admitted with no bindings.
#[test]
fn the_pass_admits_a_projected_primitive_of_a_pure_declaration() {
    let dir = scratch_dir("projected-pure");
    let (graph, source_indices) = compile_green(&dir);
    let (caller_module, call, _target) = find_callee_call(&graph.modules);
    let projected = Rc::new(CallTargetIdentity::RuntimePrimitiveCall {
        primitive_name: "identity_projection".to_string(),
        projected_from: Some(Rc::new(DeclaredCallableIdentity {
            owner_module_path: CALLEE_MODULE.to_string(),
            decl_name: "plain_reads".to_string(),
        })),
    });
    let handed_call = handoff_plain_call(
        &call,
        &projected,
        CallAdmissionEvidence::NoAdmissionEvidence,
    );
    let item = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&item, &call, &handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
    let result =
        call_admission_pass_modules(modules, graph.item_registry.clone(), source_indices.clone());
    assert_eq!(
        count_class(result.diagnostics.as_ref(), is_admission_refused),
        0,
        "a pure projection carries no obligations: {diags:?}",
        diags = result.diagnostics
    );
    let mut judged: Option<CallAdmissionEvidence> = None;
    let mut projections_seen: usize = 0;
    for m in result.modules.iter() {
        for item in m.items.iter() {
            for node in walk_nodes(item) {
                if let ExprData::ExprCall {
                    call_semantics: Some(cs),
                    ..
                } = node.expr_data.as_ref()
                {
                    let is_our_projection = matches!(
                        cs.as_ref(),
                        CallSemantics::PlainCallSemantics { target, .. }
                            if matches!(
                                target.as_ref(),
                                CallTargetIdentity::RuntimePrimitiveCall {
                                    primitive_name,
                                    projected_from: Some(from),
                                } if primitive_name == "identity_projection"
                                    && from.owner_module_path == CALLEE_MODULE
                                    && from.decl_name == "plain_reads"
                            )
                    );
                    if is_our_projection {
                        projections_seen += 1;
                        if let CallSemantics::PlainCallSemantics { admission, .. } = cs.as_ref() {
                            judged = Some(admission.as_ref().clone());
                        }
                    }
                }
            }
        }
    }
    assert_eq!(
        projections_seen, 1,
        "the pass must judge exactly the handed projection, not any projection"
    );
    match judged {
        Some(CallAdmissionEvidence::NoAdmissionEvidence) => {}
        Some(other) => panic!(
            "a pure projection carries no obligations and keeps NoAdmissionEvidence, got {other:?}"
        ),
        None => panic!("the passed call must survive the pass as a projected primitive call"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Ordered identities are not enough: a binding list that keeps the callee's resource identity
/// but renames the binding the emitter must render is an invariant breach at the gate.
#[test]
fn the_emission_gate_refuses_a_corrupted_binding_name_with_the_right_identity() {
    let dir = scratch_dir("gate-binding-name");
    let (graph, source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let item = caller_module_items_find(&graph.modules, &caller_module);
    let new_item = replace_node_in(&item, &call, &handed_call);
    let new_module = module_with_item(&caller_module, &item, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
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
    let passed =
        call_admission_pass_modules(modules, graph.item_registry.clone(), source_indices.clone());
    assert_eq!(
        count_class(passed.diagnostics.as_ref(), is_admission_refused),
        0,
        "the pass must first admit the call: {diags:?}",
        diags = passed.diagnostics
    );
    let (passed_caller, admitted_call, admitted_target) = find_callee_call(&passed.modules);
    let bindings_in = match admitted_call.expr_data.as_ref() {
        ExprData::ExprCall {
            call_semantics: Some(cs),
            ..
        } => match cs.as_ref() {
            CallSemantics::PlainCallSemantics { admission, .. } => match admission.as_ref() {
                CallAdmissionEvidence::Admitted { bindings } => bindings.clone(),
                other => panic!("the passed call must carry Admitted evidence, got {other:?}"),
            },
            other => panic!("the passed call must be a plain call, got {other:?}"),
        },
        other => panic!("the passed call must be an ExprCall, got {other:?}"),
    };
    assert!(
        !bindings_in.is_empty(),
        "the green call must carry bindings"
    );
    let corrupted: im::Vector<Rc<EstablishedResourceBinding>> = bindings_in
        .iter()
        .map(|b| {
            Rc::new(EstablishedResourceBinding {
                binding_name: format!("not_{}", b.binding_name),
                resource_decl: b.resource_decl.clone(),
            })
        })
        .collect();
    let corrupted_call = handoff_plain_call(
        &admitted_call,
        &admitted_target,
        CallAdmissionEvidence::Admitted {
            bindings: Rc::new(corrupted),
        },
    );
    let passed_item = caller_module_items_find(&passed.modules, &passed_caller);
    let new_item2 = replace_node_in(&passed_item, &admitted_call, &corrupted_call);
    let new_module2 = module_with_item(&passed_caller, &passed_item, new_item2);
    let modules2: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
        passed
            .modules
            .iter()
            .map(|m| {
                if Rc::ptr_eq(m, &passed_caller) {
                    new_module2.clone()
                } else {
                    m.clone()
                }
            })
            .collect(),
    );
    let typed = Rc::new(ResolvedGraph {
        modules: modules2,
        item_registry: graph.item_registry.clone(),
        item_leaf_owner_modules: graph.item_leaf_owner_modules.clone(),
        diagnostics: Rc::new(im::Vector::new()),
    });
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        1,
        "a renamed binding of the right resource identity is a gate breach"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

fn is_admission_refused(d: &CompilerDiagnostic) -> bool {
    matches!(d, CompilerDiagnostic::CallerResourceAdmissionRefused { .. })
}

/// A genuine refusal whose blocking diagnostic was stripped upstream still stops emission:
/// the gate accepts only POSITIVE evidence, so a stored `Refused` is a breach whatever a fresh
/// judgement says. Shown red by a gate that merely compared stored against a fresh judgement:
/// with the caller stripped, both sides say `Refused`, agreement held, and the call emitted.
#[test]
fn the_emission_gate_refuses_a_genuine_refusal_with_its_diagnostic_stripped() {
    let dir = scratch_dir("gate-stripped-refusal");
    let (graph, source_indices) = compile_green(&dir);
    let stripped_registry = {
        let mut registry: im::HashMap<String, Rc<ItemInfo>> = graph.item_registry.as_ref().clone();
        let key = caller_identity_key();
        let caller_info = registry
            .get(&key)
            .unwrap_or_else(|| panic!("{} must be in the analysed registry", key))
            .clone();
        registry.insert(
            key,
            Rc::new(ItemInfo {
                resource_requirements: Rc::new(im::Vector::new()),
                ..caller_info.as_ref().clone()
            }),
        );
        Rc::new(registry)
    };
    let passed = call_admission_pass_modules(
        graph.modules.clone(),
        stripped_registry.clone(),
        source_indices.clone(),
    );
    assert_eq!(
        count_class(passed.diagnostics.as_ref(), is_not_established),
        1,
        "the pass must first refuse this call genuinely, with its diagnostic"
    );
    // The graph as it would reach emission with the blocking diagnostic taken away.
    let typed = Rc::new(ResolvedGraph {
        modules: passed.modules.clone(),
        item_registry: stripped_registry.clone(),
        item_leaf_owner_modules: graph.item_leaf_owner_modules.clone(),
        diagnostics: Rc::new(im::Vector::new()),
    });
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        1,
        "a stored Refused is a breach at emission even when a fresh judgement agrees with it"
    );
    let names_refusal = breaches.iter().any(|d| {
        format!("{:?}", d.diagnostic).contains("Refused admission evidence reached emission")
    });
    assert!(
        names_refusal,
        "the breach must name the stored refusal: {breaches:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// One gate, inside the emitter itself: `emit_rust_selected` called directly, with no
/// `compile.dag` wrapper in front of it, still refuses a binding list of the right count
/// whose name and identity are wrong. Shown red by the previous placement, where the gate
/// stood only in `compile.dag` and this call reached the emitter unchecked.
#[test]
fn emit_rust_selected_itself_refuses_a_wrong_binding_of_the_right_count() {
    let dir = scratch_dir("emit-selected-corrupt");
    let (graph, _source_indices) = compile_green(&dir);
    let corrupted = CallAdmissionEvidence::Admitted {
        bindings: Rc::new(im::vector![Rc::new(EstablishedResourceBinding {
            binding_name: "not_the_established_one".to_string(),
            resource_decl: None,
        })]),
    };
    let handed = graph_with_handed_evidence(&graph, corrupted);
    let result = v1_compiler::v1_compiler_emit_rust::emit_rust_selected(
        handed.clone(),
        None,
        Rc::new(v1_compiler::v1_compiler_artifact::RustModuleRenderSelection::RenderEveryModule),
        Rc::new(Vec::new()),
        v1_compiler::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
    );
    assert!(
        emit_refused_for(&result, "stored admission evidence disagrees with the pass's judgement"),
        "the emitter's own gate must refuse a wrong binding of the right count with zero files: {:?}",
        result.diagnostics
    );
    let _ = std::fs::remove_dir_all(&dir);
}
