//! Routing control for the collection-grounding gate: the `*_primitive_delegate` spellings are
//! answered by the host as well, so the self-calling bodies in `std.algebra` are never entered.
//!
//! Part of the #15743 control trio required by review 90465 (DESIGN §5 "Done means executed");
//! see `set_cluster_string_answers_test` (positive) and `set_int_item_refusal_test` (refusal).
//!
//! WHY THIS NEEDS ITS OWN CONTROL RATHER THAN RIDING ON THE OTHER TWO. The gate grounds six
//! roster rows over three primitives, and each primitive has TWO spellings: the public name and
//! the `*_primitive_delegate` name. The public body in `std.algebra` calls the delegate, and
//! each delegate body calls ITSELF --
//!
//! ```text
//! fn set_insert(set, item)            { set_insert_primitive_delegate(set, item) }
//! fn set_insert_primitive_delegate(…) { set_insert_primitive_delegate(set, item) }
//! ```
//!
//! So the delegate is the only name whose body is a literal infinite self-call, and it is the
//! only place where "the host did not answer" turns into divergence instead of a wrong value.
//! A grounding that covered `set_insert` but dropped `set_insert_primitive_delegate` would keep
//! every assertion in `set_cluster_string_answers_test` green while leaving the divergent path
//! open, because nothing else in the trio names the delegate.
//!
//! MUTATION (the discriminating arm). In `src/v1/stage0/src/v1_interpreter.rs`, drop the
//! `*_primitive_delegate` alternatives from the three `collection_grounding.*` arm patterns,
//! leaving only the public spellings. Expected: every test here goes RED, because the delegate
//! call resolves to the authored body, which calls itself. Note for whoever runs it: that
//! recursion is bounded by `CALL_DEPTH_LIMIT`, so the red may arrive as a depth-limit error OR
//! as a stack overflow that takes the test binary down. Both are red; record which one you saw,
//! because a crash is evidence for the mutation and must not be filed as a flake.
//!
//! Clippy `--all-targets` compiles this crate. `gunbc.rung_drop`
//! `rust_unit_tests_off_the_merge_path` means no required lane runs the assertions today;
//! `cargo test -p v1-compiler-tests --release set_cluster_delegate_routing_test` does. NOT
//! COMPILED OR RUN BY THE AUTHOR: no execution verdict is claimed.

use std::rc::Rc;

use v1_compiler::cli_run;
use v1_compiler::v1_compiler_compile::{compile_to_resolved, ResolvedPipelineResult};
use v1_compiler::v1_interpreter::{self, ExecutionMode};

use crate::helpers::{resolve_imports_transitively_with_source_roots, workspace_root};

const PROBE: &str = r#"
module test.set_cluster_delegate_routing

import std.algebra {
  empty_set_primitive_delegate,
  set_insert_primitive_delegate,
  set_contains_primitive_delegate
}

fn delegate_round_trip() -> Bool {
  set_contains_primitive_delegate(
    set: set_insert_primitive_delegate(set: empty_set_primitive_delegate(), item: "b"),
    item: "b"
  )
}

fn delegate_absent() -> Bool {
  set_contains_primitive_delegate(
    set: set_insert_primitive_delegate(set: empty_set_primitive_delegate(), item: "b"),
    item: "z"
  )
}
"#;

fn assert_resolved(resolved: &ResolvedPipelineResult) {
    let msgs: Vec<String> = resolved
        .diagnostics
        .iter()
        .filter(|d| cli_run::compile_clean_diagnostic_is_hard(d))
        .map(|d| v1_compiler::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
        .collect();
    assert!(
        msgs.is_empty() && resolved.graph.is_some(),
        "probe must resolve, got {msgs:?} (graph: {})",
        resolved.graph.is_some()
    );
}

fn with_probe_ctx<R>(body: impl FnOnce(&v1_interpreter::InterpContext) -> R) -> R {
    let ws = workspace_root();
    let roots = [ws.join("src/v2"), ws.join("dag")];
    let sources = resolve_imports_transitively_with_source_roots("test.dag", PROBE, &roots);
    let resolved = compile_to_resolved(Rc::new(sources.into()));
    assert_resolved(&resolved);
    let graph = resolved.graph.as_ref().expect("graph");
    let ctx =
        cli_run::make_eval_context(graph, resolved.source_indices.clone(), ExecutionMode::Wet);
    body(&ctx)
}

/// A delegate call must ANSWER with the expected Bool. Reaching the authored body cannot produce
/// a Bool at all -- it recurses -- so an `Ok(Bool)` is itself the routing evidence, and the
/// `expect` message says what an `Err` would mean.
fn assert_delegate_answered(ctx: &v1_interpreter::InterpContext, entry: &str, want: bool) {
    match v1_interpreter::run_in_context(ctx, entry, false) {
        Ok(v1_interpreter::Value::Bool(actual)) => assert_eq!(
            actual, want,
            "{entry}: delegate round-trip must answer Bool({want}), got Bool({actual})"
        ),
        Ok(other) => panic!(
            "{entry}: delegate call must answer Value::Bool({want}) from the host, got {other:?} \
             -- some other carrier answered, which is not the route this control claims"
        ),
        Err(err) => panic!(
            "{entry}: delegate call must be answered by the host; an error here is the signature \
             of the call reaching the self-calling std.algebra body: {err:?}"
        ),
    }
}

#[test]
fn delegate_round_trip_is_answered_by_the_host() {
    with_probe_ctx(|ctx| {
        assert_delegate_answered(ctx, "delegate_round_trip", true);
    });
}

#[test]
fn delegate_round_trip_reports_absence_for_an_uninserted_item() {
    with_probe_ctx(|ctx| {
        assert_delegate_answered(ctx, "delegate_absent", false);
    });
}

#[test]
fn delegate_calls_are_counted_as_native_inserts() {
    // Same counter argument as the positive control, applied to the delegate spelling: the only
    // increment site for set_insert_calls is the builtin path, so the one delegate insert in
    // delegate_round_trip must count one. A delegate call that reached the body would answer
    // nothing and count nothing. set_contains carries no counter field, so only the insert is
    // expected to move.
    with_probe_ctx(|ctx| {
        let answered = v1_interpreter::run_in_context(ctx, "delegate_round_trip", false).is_ok();
        let counted = ctx.mutation_counters_snapshot().set_insert_calls;
        assert!(
            answered,
            "precondition: the delegate round trip must answer"
        );
        assert_eq!(
            counted, 1,
            "delegate_round_trip performs exactly one set_insert_primitive_delegate call, which \
             must be counted by the host builtin, got {counted}"
        );
    });
}
