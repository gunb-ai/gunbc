//! Positive control for the collection-grounding gate's SET family: `Set<String>` answers on
//! the native route, and the authored `std.algebra` bodies are not what answered.
//!
//! Part of the #15743 control trio required by review 90465 (DESIGN §5 "Done means executed").
//! The trio is: this module (the set cluster answers correctly),
//! `set_int_item_refusal_test` (a non-String item is refused AT THE SEAM with a per-family
//! cause), and `set_cluster_delegate_routing_test` (the `*_primitive_delegate` spellings route
//! to the host too, so the self-calling bodies in `std.algebra` are never entered).
//!
//! WHY A POSITIVE CONTROL IS ENOUGH TO BE DISCRIMINATING HERE. The three assertions below pin
//! VALUES, not shapes: an insert that ignored its item, an insert that stored the wrong slot, or
//! a `set_contains` that answered from the carrier's length would each flip at least one of
//! them. And because `set_insert`/`set_contains` reach the host only through the generalized
//! grounding added in this change, a regression that restores the old fall-through sends the
//! call into the authored body, which calls itself -- so the expected `Value::Bool` never
//! arrives and this control goes red instead of passing quietly. See the MUTATION block below.
//!
//! COUNTER AS EVIDENCE OF ROUTE, NOT OF VALUE. `MutationCounters::set_insert_calls` is
//! incremented at exactly one site in the interpreter, on the builtin (host-realized) path. So
//! `set_insert_calls == n` after n inserts is evidence that every insert was answered by the
//! host and none fell through into the `.dag` body, which increments nothing. That is the
//! cheapest available proof that the authored self-call body is not the thing that answered.
//!
//! MUTATION (the discriminating arm; run it in the same session as the green): in
//! `src/v1/stage0/src/v1_interpreter.rs`, remove the three `collection_grounding.*` arms so the
//! set cluster falls through to `eval_builtin_inner` again. Expected: this module turns RED --
//! `inserted_item_is_found` and `uninserted_item_is_absent` no longer observe a `Value::Bool`,
//! and `set_insert_calls` stops tracking the inserts. A control that stayed green under that
//! mutation would not be observing the route it claims to observe.
//!
//! Clippy `--all-targets` compiles this crate. `gunbc.rung_drop`
//! `rust_unit_tests_off_the_merge_path` means no required lane runs the assertions today;
//! `cargo test -p v1-compiler-tests --release set_cluster_string_answers_test` does. NOT
//! COMPILED OR RUN BY THE AUTHOR: written offline with no matched toolchain, so it carries no
//! execution verdict of its own -- see the pull request body's owed-receipts list.

use std::rc::Rc;

use v1_compiler::cli_run;
use v1_compiler::v1_compiler_compile::{compile_to_resolved, ResolvedPipelineResult};
use v1_compiler::v1_interpreter;

use crate::helpers::{resolve_imports_transitively_with_source_roots, workspace_root};

const PROBE: &str = r#"
module test.set_cluster_string_answers

import std.algebra { FinitePowerSet, empty_set, set_insert, set_contains }

fn inserted_item_is_found() -> Bool {
  set_contains(set: set_insert(set: empty_set(), item: "b"), item: "b")
}

fn uninserted_item_is_absent() -> Bool {
  set_contains(set: set_insert(set: empty_set(), item: "b"), item: "z")
}

fn empty_set_answers_absent() -> Bool {
  set_contains(set: empty_set(), item: "b")
}

fn insert_from(s: FinitePowerSet<String>, i: Int, n: Int) -> FinitePowerSet<String> {
  if i >= n {
    s
  } else {
    insert_from(s: set_insert(set: s, item: "k"), i: i + 1, n: n)
  }
}

fn set_of_size(n: Int) -> FinitePowerSet<String> {
  insert_from(s: empty_set(), i: 0, n: n)
}

fn set_size_seven() -> FinitePowerSet<String> {
  set_of_size(n: 7)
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
    let ctx = cli_run::make_eval_context(
        graph,
        resolved.source_indices.clone(),
        v1_interpreter::ExecutionMode::Wet,
    );
    body(&ctx)
}

/// `Value::Bool` with exactly the expected truth value. Anything else -- an Err, a Variant, a
/// Set -- is a failure: the point is that the HOST answered with a decision, not that a call
/// completed.
fn assert_bool(
    ctx: &v1_interpreter::InterpContext,
    got: &v1_interpreter::Value,
    want: bool,
    what: &str,
) {
    match got {
        v1_interpreter::Value::Bool(actual) => assert_eq!(
            *actual, want,
            "{what}: expected Bool({want}), got Bool({actual})"
        ),
        other => panic!("{what}: expected Value::Bool({want}), got {other:?}"),
    }
}

#[test]
fn inserted_string_item_is_found_by_contains() {
    with_probe_ctx(|ctx| {
        let found = v1_interpreter::run_in_context(ctx, "inserted_item_is_found", false)
            .expect("inserted_item_is_found must answer on the native route");
        assert_bool(ctx, &found, true, "set_contains after one insert");
    });
}

#[test]
fn uninserted_string_item_is_absent() {
    // The wrong-correspondence catcher: an insert that stored its item in the wrong slot, or a
    // contains that answered from the carrier's size, would report true here.
    with_probe_ctx(|ctx| {
        let absent = v1_interpreter::run_in_context(ctx, "uninserted_item_is_absent", false)
            .expect("uninserted_item_is_absent must answer on the native route");
        assert_bool(
            ctx,
            &absent,
            false,
            "set_contains for an item never inserted",
        );
    });
}

#[test]
fn empty_set_answers_absent_without_a_carrier_written() {
    // `free_call.empty_set` answers unconditionally, so this pins that the empty carrier really
    // is empty rather than sharing one with a previous call.
    with_probe_ctx(|ctx| {
        let absent = v1_interpreter::run_in_context(ctx, "empty_set_answers_absent", false)
            .expect("empty_set_answers_absent must answer on the native route");
        assert_bool(ctx, &absent, false, "set_contains on a fresh empty_set()");
    });
}

#[test]
fn every_native_insert_is_counted_so_no_call_entered_the_authored_body() {
    const INSERTS: u64 = 7;
    with_probe_ctx(|ctx| {
        let built = v1_interpreter::run_in_context(ctx, "set_size_seven", false)
            .expect("set_size_seven must build on the native route");
        assert!(
            matches!(built, v1_interpreter::Value::Set(_)),
            "set_of_size must produce a Value::Set carrier, got {built:?}"
        );
        let counted = ctx.mutation_counters_snapshot().set_insert_calls;
        assert_eq!(
            counted, INSERTS,
            "every set_insert must be answered by the host builtin, which is the only site that \
             increments set_insert_calls; a count below {INSERTS} means a call fell through into \
             the authored std.algebra body"
        );
    });
}
