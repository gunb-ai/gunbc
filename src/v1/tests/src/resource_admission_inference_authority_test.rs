//! CALLER-RESOURCE ADMISSION IS JUDGED ONCE, AT INFERENCE, AND READ AT EMISSION (PR #18223).
//!
//! Two authorities, both proven here:
//!
//! 1. THE TYPED-CACHE ASSEMBLY ROUTE. `resolved_graph_from_sources_cold_and_cached_for_test`
//!    runs the typed resolve cold, then again with ONLY the per-closure graph memo cleared, so
//!    the second run must be served by the typed-module all-hits probe
//!    (`finish_resolved_graph_assembly`). Both runs refuse a cross-module offending call with
//!    exactly one `CallerResourceNotEstablished` and zero `CallerResourceEmissionInvariantBreached`,
//!    and the probe counter (not an assumption) proves the second run's service. Removing the
//!    judgment arm in inference turns BOTH runs green -- that mutation is the discriminating
//!    control for this assembly point.
//!
//! 2. THE JUDGMENT AT ITS OWN INTERFACE AND THE GATE AT ITS OWN. A typed call handed to
//!    `call_admission_exit` -- the inference arm's single judging point, called once per
//!    constructed call -- is judged from the complete registry: red with the caller's binding
//!    absent, green with it present, and a call that already carries a stored answer is never
//!    re-judged. The emission gate (`admission_evidence_diagnostics`) reads the stored answer
//!    only: it refuses a declared call that carries none, refuses one stored `Refused`, and
//!    computes nothing else -- an answer of any content is read as the inference left it.

use std::rc::Rc;

use v1_compiler::cli_run::{
    build_multi_entry_index, resolve_virtual_entry_compile_closure,
    resolved_graph_from_sources_cold_and_cached_for_test, resolved_graph_from_sources_for_test,
    CachedRouteOutcome,
};
use v1_compiler::v1_compiler_compile::{ResolvedGraph, SourceFile};
use v1_compiler::v1_compiler_emit_rust::admission_evidence_diagnostics;
use v1_compiler::v1_compiler_infer::{
    call_admission_exit, call_admission_scope_from_module, infer_emissions_empty, InferResult,
};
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

/// Caller without the callee's `Filesystem` binding: the offense the inference must refuse.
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
    // Shipped subtrees only: the whole `dag` tree holds deliberately-broken
    // witness fixtures (e.g. dag/test/fixture/unit_variant_binding), which an
    // all-roots index would refuse before any judgement is reached.
    vec![
        workspace_root()
            .join("dag/std")
            .to_string_lossy()
            .into_owned(),
        workspace_root()
            .join("dag/extdeps")
            .to_string_lossy()
            .into_owned(),
        workspace_root()
            .join("dag/product")
            .to_string_lossy()
            .into_owned(),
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

fn is_admission_refused(d: &CompilerDiagnostic) -> bool {
    matches!(d, CompilerDiagnostic::CallerResourceAdmissionRefused { .. })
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
    fn matches_target(t: &CallTargetIdentity) -> bool {
        matches!(
            t,
            CallTargetIdentity::SourceDeclarationCall { owner_module_path, decl_name }
                if owner_module_path == CALLEE_MODULE && decl_name == CALLEE_DECL
        )
    }
    fn call_target(n: &Node) -> Option<Rc<CallTargetIdentity>> {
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
                if matches_target(t.as_ref()) {
                    return Some(t);
                }
            }
        }
        None
    }
    fn search(n: &Node) -> Option<Rc<CallTargetIdentity>> {
        if let Some(t) = call_target(n) {
            return Some(t);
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
                fn find_node(n: &Rc<Node>, out: &mut Option<Rc<Node>>) {
                    if out.is_some() {
                        return;
                    }
                    if call_target(n).is_some() {
                        *out = Some(n.clone());
                        return;
                    }
                    for c in n.children.iter() {
                        find_node(c, out);
                    }
                    if out.is_none() {
                        if let Some(b) = &n.body {
                            find_node(b, out);
                        }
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

/// The inference's single judging point, driven at its own interface: the handed node enters
/// exactly as a constructed call would and returns with its stored answer and diagnostics.
fn exit_judge(
    node: &Rc<Node>,
    caller_module: &Rc<TypedModule>,
    registry: im::HashMap<String, Rc<ItemInfo>>,
    caller_decl: &str,
) -> (Rc<Node>, Rc<im::Vector<Rc<ErrorNode>>>) {
    let scope = call_admission_scope_from_module(
        caller_module.clone(),
        Rc::new(registry),
        caller_decl.to_string(),
    );
    let result = call_admission_exit(
        Rc::new(InferResult {
            typed: node.clone(),
            emissions: Rc::new(infer_emissions_empty()),
        }),
        Rc::new(scope),
    );
    (result.typed.clone(), result.emissions.diagnostics.clone())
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

/// A value occurrence of a declared callee stored as a function value with the given answer.
fn handoff_projection(
    carrier: &Rc<Node>,
    declared: &DeclaredCallableIdentity,
    admission: CallAdmissionEvidence,
) -> Rc<Node> {
    Rc::new(Node {
        expr_data: Rc::new(ExprData::ExprVar {
            binding_kind: Some(Rc::new(
                v1_compiler::v1_std_core::BindingKind::FunctionValueBinding {
                    declared: Rc::new(declared.clone()),
                    admission: Rc::new(admission),
                },
            )),
        }),
        ..carrier.as_ref().clone()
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

fn caller_module_items_find(
    modules: &Rc<im::Vector<Rc<TypedModule>>>,
    caller_module: &Rc<TypedModule>,
    needle: &Rc<Node>,
) -> Rc<Node> {
    fn has(n: &Rc<Node>, needle: &Rc<Node>) -> bool {
        if Rc::ptr_eq(n, needle) {
            return true;
        }
        for c in n.children.iter() {
            if has(c, needle) {
                return true;
            }
        }
        if let Some(b) = &n.body {
            return has(b, needle);
        }
        false
    }
    for m in modules.iter() {
        if !Rc::ptr_eq(m, caller_module) {
            continue;
        }
        for item in m.items.iter() {
            if has(item, needle) {
                return item.clone();
            }
        }
    }
    panic!("the handed node must be reachable from a caller item")
}

fn replace_call_in_graph(
    graph: &Rc<ResolvedGraph>,
    caller_module: &Rc<TypedModule>,
    call: &Rc<Node>,
    handed_call: &Rc<Node>,
) -> Rc<ResolvedGraph> {
    let item = caller_module_items_find(&graph.modules, caller_module, call);
    let new_item = replace_node_in(&item, call, handed_call);
    let new_module = module_with_item(caller_module, &item, new_item);
    let modules: Rc<im::Vector<Rc<TypedModule>>> = Rc::new(
        graph
            .modules
            .iter()
            .map(|m| {
                if Rc::ptr_eq(m, caller_module) {
                    new_module.clone()
                } else {
                    m.clone()
                }
            })
            .collect(),
    );
    Rc::new(ResolvedGraph {
        modules,
        item_registry: graph.item_registry.clone(),
        item_leaf_owner_modules: graph.item_leaf_owner_modules.clone(),
        diagnostics: Rc::new(im::Vector::new()),
    })
}

fn caller_identity_key() -> String {
    callable_identity(Rc::new(DeclaredCallableIdentity {
        owner_module_path: CALLER_MODULE.to_string(),
        decl_name: CALLER_DECL.to_string(),
    }))
}

fn stripped_caller_registry(graph: &Rc<ResolvedGraph>) -> im::HashMap<String, Rc<ItemInfo>> {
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
    registry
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

/// A typed call handed to the inference arm with the caller's registry row stripped of its
/// bindings is refused. Disabling the judging arm in `call_admission_exit` turns this test red
/// -- it is the arm's own control.
#[test]
fn the_inference_refuses_a_handed_call_whose_caller_establishes_nothing() {
    let dir = scratch_dir("hook-red");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let (_, diags) = exit_judge(
        &handed_call,
        &caller_module,
        stripped_caller_registry(&graph),
        CALLER_DECL,
    );
    assert_eq!(
        count_class(diags.as_ref(), is_not_established),
        1,
        "the inference arm must refuse the handed call whose caller establishes nothing"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A call that already carries a stored answer is never re-judged: the inference arm judges
/// once, so a node arriving with an answer leaves with that same answer and no diagnostics.
#[test]
fn the_inference_judges_a_call_only_once() {
    let dir = scratch_dir("hook-once");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call = handoff_plain_call(
        &call,
        &target,
        CallAdmissionEvidence::Admitted {
            bindings: Rc::new(im::vector![Rc::new(EstablishedResourceBinding {
                binding_name: "fs".to_string(),
                resource_decl: None,
            })]),
        },
    );
    let (judged, diags) = exit_judge(
        &handed_call,
        &caller_module,
        stripped_caller_registry(&graph),
        CALLER_DECL,
    );
    assert_eq!(
        count_class(diags.as_ref(), |d| is_not_established(d)
            || is_admission_refused(d)),
        0,
        "a call with a stored answer must not be judged a second time: {diags:?}"
    );
    match judged.expr_data.as_ref() {
        ExprData::ExprCall {
            call_semantics: Some(CallSemantics::PlainCallSemantics { admission, .. }),
            ..
        } => {
            assert!(
                matches!(admission.as_ref(), CallAdmissionEvidence::Admitted { .. }),
                "the stored answer must survive untouched, got {admission:?}"
            );
        }
        other => panic!("the judged call must still be a plain call, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// The same handed call, judged against the complete registry with the caller's binding intact,
/// is admitted and stores the ordered bindings on the typed call.
#[test]
fn the_inference_admits_a_handed_call_and_stores_the_ordered_bindings() {
    let dir = scratch_dir("hook-green");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let (judged, diags) = exit_judge(
        &handed_call,
        &caller_module,
        graph.item_registry.as_ref().clone(),
        CALLER_DECL,
    );
    assert_eq!(
        count_class(diags.as_ref(), |d| is_not_established(d)
            || is_admission_refused(d)),
        0,
        "the complete registry must admit the call: {diags:?}"
    );
    match judged.expr_data.as_ref() {
        ExprData::ExprCall {
            call_semantics: Some(CallSemantics::PlainCallSemantics { admission, .. }),
            ..
        } => match admission.as_ref() {
            CallAdmissionEvidence::Admitted { bindings } => {
                assert_eq!(
                    bindings.len(),
                    1,
                    "the callee requires exactly one resource, got {admission:?}"
                );
                let binding = bindings.front().expect("one binding");
                assert_eq!(binding.binding_name, "fs");
            }
            other => panic!("the call must be admitted with bindings, got {other:?}"),
        },
        other => panic!("the judged call must still be an ExprCall, got {other:?}"),
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// Directly wrapped graphs are refused at the emission entry, not only in the pipeline: a
/// declared call carrying no stored answer yields zero files and one blocking diagnostic.
#[test]
fn direct_emission_refuses_a_call_with_missing_admission_evidence() {
    let dir = scratch_dir("emit-missing");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let typed = replace_call_in_graph(&graph, &caller_module, &call, &handed_call);
    let result = emit_graph(&typed);
    assert!(
        emit_refused_for(
            &result,
            "reached emission without a stored admission answer"
        ),
        "the emission entry must refuse a call with no stored answer with zero files: {:?}",
        result.diagnostics
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A function value of a declared callee that carries no stored answer is refused at the same
/// entry with zero files: inference stores the answer for every projection too.
#[test]
fn direct_emission_refuses_a_projection_without_a_stored_answer() {
    let dir = scratch_dir("emit-projection-missing");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, _target) = find_callee_call(&graph.modules);
    let handed = handoff_projection(
        &call,
        &DeclaredCallableIdentity {
            owner_module_path: CALLEE_MODULE.to_string(),
            decl_name: CALLEE_DECL.to_string(),
        },
        CallAdmissionEvidence::NoAdmissionEvidence,
    );
    let typed = replace_call_in_graph(&graph, &caller_module, &call, &handed);
    let result = emit_graph(&typed);
    assert!(
        emit_refused_for(
            &result,
            "function value of a declared callee reached emission without a stored admission answer"
        ),
        "the emission entry must refuse a projection with no stored answer: {:?}",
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
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call = handoff_plain_call(&call, &target, CallAdmissionEvidence::Refused);
    let typed = replace_call_in_graph(&graph, &caller_module, &call, &handed_call);
    let result = emit_graph(&typed);
    assert!(
        emit_refused_for(&result, "Refused admission evidence reached emission"),
        "the emission entry must refuse an orphaned Refused row with zero files: {:?}",
        result.diagnostics
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The gate refuses a declared call that carries no stored answer: an invariant breach, never
/// emitted Rust that panics.
#[test]
fn the_emission_gate_refuses_a_call_with_missing_admission_evidence() {
    let dir = scratch_dir("gate-missing");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let typed = replace_call_in_graph(&graph, &caller_module, &call, &handed_call);
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        1,
        "a declared call with no stored answer is an invariant breach at emission"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The gate refuses a projection of a declared callee that carries no stored answer.
#[test]
fn the_emission_gate_refuses_a_projection_without_a_stored_answer() {
    let dir = scratch_dir("gate-projection");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, _target) = find_callee_call(&graph.modules);
    let handed = handoff_projection(
        &call,
        &DeclaredCallableIdentity {
            owner_module_path: CALLEE_MODULE.to_string(),
            decl_name: CALLEE_DECL.to_string(),
        },
        CallAdmissionEvidence::NoAdmissionEvidence,
    );
    let typed = replace_call_in_graph(&graph, &caller_module, &call, &handed);
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        1,
        "a projection with no stored answer is an invariant breach at emission"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The gate refuses a call whose target stayed undetermined: the inference refused it, so a
/// node reaching emission in that shape is the gate's own finding.
#[test]
fn the_emission_gate_refuses_a_call_whose_target_stayed_undetermined() {
    let dir = scratch_dir("gate-undetermined");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, _target) = find_callee_call(&graph.modules);
    let handed_call = handoff_plain_call(
        &call,
        &Rc::new(CallTargetIdentity::CallableTargetUndetermined),
        CallAdmissionEvidence::NoAdmissionEvidence,
    );
    let typed = replace_call_in_graph(&graph, &caller_module, &call, &handed_call);
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        1,
        "an undetermined call target at emission is an invariant breach"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// What inference establishes, the gate admits: the green graph's own stored answers render
/// with no breach, at every call and projection of the completed graph.
#[test]
fn the_emission_gate_admits_what_inference_established() {
    let dir = scratch_dir("gate-green");
    let (graph, _source_indices) = compile_green(&dir);
    let breaches = admission_evidence_diagnostics(graph.clone());
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        0,
        "inference-established evidence must render with no breach: {breaches:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A projected primitive whose borrowed declaration is absent from the registry is refused:
/// absence is not a proof of purity. Disabling the judging arm turns this red.
#[test]
fn the_inference_refuses_a_handed_projected_primitive_whose_declaration_is_absent() {
    let dir = scratch_dir("projected-absent");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, _target) = find_callee_call(&graph.modules);
    let projected = Rc::new(CallTargetIdentity::RuntimePrimitiveCall {
        primitive_name: "filesystem_read".to_string(),
        projected_from: Some(Rc::new(DeclaredCallableIdentity {
            owner_module_path: "nowhere.present".to_string(),
            decl_name: "reads".to_string(),
        })),
    });
    let handed_call = handoff_plain_call(
        &call,
        &projected,
        CallAdmissionEvidence::NoAdmissionEvidence,
    );
    let (_, diags) = exit_judge(
        &handed_call,
        &caller_module,
        graph.item_registry.as_ref().clone(),
        CALLER_DECL,
    );
    assert_eq!(
        count_class(diags.as_ref(), is_admission_refused),
        1,
        "a projection of an absent declaration must be refused, never admitted by absence"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A projected primitive whose borrowed declaration requires resources is refused: a
/// projection would render it without any established binding.
#[test]
fn the_inference_refuses_a_handed_projected_primitive_whose_declaration_requires_resources() {
    let dir = scratch_dir("projected-effectful");
    let (graph, _source_indices) = compile_green(&dir);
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
    let (_, diags) = exit_judge(
        &handed_call,
        &caller_module,
        graph.item_registry.as_ref().clone(),
        CALLER_DECL,
    );
    assert_eq!(
        count_class(diags.as_ref(), is_admission_refused),
        1,
        "a projection of a resource-requiring declaration must be refused"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// A projected primitive of a pure declaration is admitted with an empty ordered answer.
#[test]
fn the_inference_admits_a_handed_projected_primitive_of_a_pure_declaration() {
    let dir = scratch_dir("projected-pure");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, _target) = find_callee_call(&graph.modules);
    let projected = Rc::new(CallTargetIdentity::RuntimePrimitiveCall {
        primitive_name: "string_concat".to_string(),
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
    let (judged, diags) = exit_judge(
        &handed_call,
        &caller_module,
        graph.item_registry.as_ref().clone(),
        CALLER_DECL,
    );
    assert_eq!(
        count_class(diags.as_ref(), is_admission_refused),
        0,
        "a projection of a pure declaration must be admitted: {diags:?}"
    );
    match judged.expr_data.as_ref() {
        ExprData::ExprCall {
            call_semantics: Some(CallSemantics::PlainCallSemantics { admission, .. }),
            ..
        } => {
            assert!(
                matches!(admission.as_ref(), CallAdmissionEvidence::Admitted { .. }),
                "the pure projection must carry an admitted answer, got {admission:?}"
            );
        }
        other => {
            panic!("the judged call must survive as a projected primitive call, got {other:?}")
        }
    }
    let _ = std::fs::remove_dir_all(&dir);
}

/// A genuine refusal whose blocking diagnostic was stripped upstream still stops the gate:
/// a call stored `Refused` reaching emission is the invariant breach the gate reads.
#[test]
fn the_emission_gate_refuses_a_genuine_refusal_with_its_diagnostic_stripped() {
    let dir = scratch_dir("gate-stripped");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    // Judge it for real first: the caller stripped of bindings, the node stored Refused.
    let judged_no_binding =
        handoff_plain_call(&call, &target, CallAdmissionEvidence::NoAdmissionEvidence);
    let (refused_node, diags) = exit_judge(
        &judged_no_binding,
        &caller_module,
        stripped_caller_registry(&graph),
        CALLER_DECL,
    );
    assert_eq!(
        count_class(diags.as_ref(), is_not_established),
        1,
        "the judgment must refuse the stripped caller"
    );
    let typed = replace_call_in_graph(&graph, &caller_module, &call, &refused_node);
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        1,
        "a Refused row at emission is the breach the gate reads: {breaches:?}"
    );
    assert!(
        breaches.iter().any(|d| format!("{:?}", d.diagnostic)
            .contains("Refused admission evidence reached emission")),
        "the breach must say a Refused row reached emission"
    );
    let _ = std::fs::remove_dir_all(&dir);
}

/// The gate reads the stored answer and computes nothing: any `Admitted` answer -- even one
/// this fixture's judgment would never have produced -- renders without a breach, because
/// re-judging at emission is exactly what the gate must NOT do.
#[test]
fn emit_rust_selected_itself_reads_the_stored_answer_and_computes_nothing() {
    let dir = scratch_dir("gate-computes-nothing");
    let (graph, _source_indices) = compile_green(&dir);
    let (caller_module, call, target) = find_callee_call(&graph.modules);
    let handed_call = handoff_plain_call(
        &call,
        &target,
        CallAdmissionEvidence::Admitted {
            bindings: Rc::new(im::vector![Rc::new(EstablishedResourceBinding {
                binding_name: "anything".to_string(),
                resource_decl: None,
            })]),
        },
    );
    let typed = replace_call_in_graph(&graph, &caller_module, &call, &handed_call);
    let breaches = admission_evidence_diagnostics(typed);
    assert_eq!(
        count_class(breaches.as_ref(), is_invariant_breach),
        0,
        "the gate must read any stored answer, not judge it again: {breaches:?}"
    );
    let _ = std::fs::remove_dir_all(&dir);
}
