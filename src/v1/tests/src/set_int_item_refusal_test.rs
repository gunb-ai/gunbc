//! Discriminating control for the collection-grounding gate: a non-String SET item is refused
//! AT THE SEAM, with the cause its own family states -- not the map family's cause.
//!
//! Part of the #15743 control trio required by review 90465 (DESIGN §5 "Done means executed");
//! see `set_cluster_string_answers_test` for the positive arm and
//! `set_cluster_delegate_routing_test` for the delegate routing arm.
//!
//! WHAT THIS PINS, in order of how much it would hurt to lose:
//! 1. `set_insert` and `set_contains` with an `Int` item raise `InterpError::TypeError` naming
//!    the primitive and the `HostRealizedSeam`, instead of falling through to the authored
//!    `std.algebra` body -- which calls itself, so "fell through" is not a silent outcome but a
//!    divergent call chain the gate exists to prevent.
//! 2. The CAUSE is the set family's. The refusal names String element realization for the set
//!    pair, and a carrier problem for the map cluster; those are different claims and only one
//!    of them is true of any given call. Review 90377 caught the first version of this message
//!    asserting the String-only cause for `empty_map`, `map_insert` and `map_lookup` too, and
//!    the fix was to select the cause per `builtin_name`. Test 3 below is what makes that fix
//!    EXECUTED rather than asserted in prose: it drives a map call into the same arm and
//!    requires the map cause and the absence of the set cause.
//!
//! MUTATION (the discriminating arm). (a) Remove the three `collection_grounding.*` arms in
//! `src/v1/stage0/src/v1_interpreter.rs` so the set cluster falls through again: tests 1 and 2
//! must go RED, because the call now reaches the self-calling body and never yields a seam
//! `TypeError`. (b) Collapse the per-family `cause` match to a single shared sentence: test 3
//! must go RED. A control that survived either mutation would be observing nothing.
//!
//! ONE WAY THIS CAN FAIL FOR A REASON THAT IS NOT A DEFECT, recorded so a red run is read
//! correctly: an element type that is not eligible for a canonical set may be refused earlier,
//! by element eligibility rather than at this seam (compare
//! `dag/test/claim/self_host_emitted_call_target_realization_witness.dag`,
//! `canonical_set_ineligible_element_probe`). If the observed message names eligibility instead
//! of `HostRealizedSeam`, this control is pointing at the wrong gate and must be re-pointed --
//! that is a finding about the control, not a verdict on the gate.
//!
//! Clippy `--all-targets` compiles this crate. `gunbc.rung_drop`
//! `rust_unit_tests_off_the_merge_path` means no required lane runs the assertions today;
//! `cargo test -p v1-compiler-tests --release set_int_item_refusal_test` does. NOT COMPILED OR
//! RUN BY THE AUTHOR: no execution verdict is claimed.

use std::rc::Rc;

use v1_compiler::cli_run;
use v1_compiler::v1_compiler_compile::{compile_to_resolved, ResolvedPipelineResult};
use v1_compiler::v1_interpreter::{self, ExecutionMode, InterpError};

use crate::helpers::{resolve_imports_transitively_with_source_roots, workspace_root};

/// Substrings of the set-family cause, quoted from the refusal in `v1_interpreter.rs`. Asserted
/// as fragments rather than whole sentences so the control survives punctuation edits but not a
/// change of meaning.
const SET_CAUSE: &str = "realized over String elements only";
/// Fragment of the MAP-family cause, which must NOT appear on a set call -- and whose presence
/// on a map call is what test 3 requires.
const MAP_CAUSE: &str = "cannot carry";

const SET_PROBE: &str = r#"
module test.set_int_item_refusal

import std.algebra { FinitePowerSet, empty_set, set_insert, set_contains }

fn insert_int_from(s: FinitePowerSet<Int>, i: Int, n: Int) -> FinitePowerSet<Int> {
  if i >= n {
    s
  } else {
    insert_int_from(s: set_insert(set: s, item: i), i: i + 1, n: n)
  }
}

fn int_item_insert() -> FinitePowerSet<Int> {
  insert_int_from(s: empty_set(), i: 0, n: 1)
}

fn int_item_contains() -> Bool {
  set_contains(set: empty_set(), item: 1)
}
"#;

/// A map call that the native map realization cannot carry, so it reaches the same arm through
/// the map half of the grounding. Shape borrowed from
/// `map_insert_record_shaped_refusal_test`, which is the retained version of this fixture.
const MAP_PROBE: &str = r#"
module test.set_int_item_refusal_map_cause

import std.types { Map }
import std.algebra { empty_map, map_insert }
import std.optional { Absent }

fn record_shaped_insert() -> Map<String, String> {
  map_insert(m: Map { lookup: fn(_) { Absent } }, key: "k", value: "v")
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

fn with_ctx<R>(
    probe: &str,
    name: &str,
    body: impl FnOnce(&v1_interpreter::InterpContext) -> R,
) -> R {
    let ws = workspace_root();
    let roots = [ws.join("src/v2"), ws.join("dag")];
    let sources = resolve_imports_transitively_with_source_roots(name, probe, &roots);
    let resolved = compile_to_resolved(Rc::new(sources.into()));
    assert_resolved(&resolved);
    let graph = resolved.graph.as_ref().expect("graph");
    let ctx =
        cli_run::make_eval_context(graph, resolved.source_indices.clone(), ExecutionMode::Wet);
    body(&ctx)
}

/// The call must refuse with a seam TypeError whose message names `builtin` and carries `want`;
/// and must not carry `forbid`, which is how the per-family cause selection is pinned.
fn assert_seam_type_error(
    ctx: &v1_interpreter::InterpContext,
    entry: &str,
    builtin: &str,
    want: &str,
    forbid: &str,
) {
    match v1_interpreter::run_in_context(ctx, entry, false) {
        Err(InterpError::TypeError { msg }) => {
            assert!(
                msg.contains(builtin) && msg.contains("HostRealizedSeam"),
                "{entry}: TypeError must name {builtin} and the HostRealizedSeam, got: {msg}"
            );
            assert!(
                msg.contains(want),
                "{entry}: TypeError must carry its own family's cause ({want}), got: {msg}"
            );
            assert!(
                !msg.contains(forbid),
                "{entry}: TypeError must not carry the other family's cause ({forbid}), got: {msg}"
            );
        }
        Ok(value) => panic!(
            "{entry}: must refuse at the seam, but answered {value:?} -- a value here means the \
             call fell through, which is the divergence this gate exists to prevent"
        ),
        Err(other) => {
            panic!("{entry}: must refuse with InterpError::TypeError at the seam, got {other:?}")
        }
    }
}

#[test]
fn int_item_set_insert_is_refused_at_the_seam() {
    with_ctx(SET_PROBE, "set_int_insert.dag", |ctx| {
        assert_seam_type_error(ctx, "int_item_insert", "set_insert", SET_CAUSE, MAP_CAUSE);
    });
}

#[test]
fn int_item_set_contains_is_refused_at_the_seam() {
    // Membership alone was the original gate's blind spot: the grounding must cover the pair,
    // so contains gets its own assertion rather than riding on insert.
    with_ctx(SET_PROBE, "set_int_contains.dag", |ctx| {
        assert_seam_type_error(
            ctx,
            "int_item_contains",
            "set_contains",
            SET_CAUSE,
            MAP_CAUSE,
        );
    });
}

#[test]
fn a_map_call_into_the_same_arm_names_the_carrier_cause_and_not_the_element_cause() {
    // This is the executed form of the review 90377 fix: one arm, two families, two causes.
    with_ctx(MAP_PROBE, "map_cause.dag", |ctx| {
        assert_seam_type_error(
            ctx,
            "record_shaped_insert",
            "map_insert",
            MAP_CAUSE,
            SET_CAUSE,
        );
    });
}

#[test]
fn refusing_the_int_item_leaves_the_native_route_count_untouched() {
    // Telemetry half of the divergence claim: a refused call must not also be counted as a
    // native insert. If a future change counts before the shape test, this goes red.
    with_ctx(SET_PROBE, "set_int_count.dag", |ctx| {
        let before = ctx.mutation_counters_snapshot().set_insert_calls;
        let outcome = v1_interpreter::run_in_context(ctx, "int_item_insert", false);
        assert!(
            matches!(outcome, Err(InterpError::TypeError { .. })),
            "precondition: the Int insert must refuse, got {outcome:?}"
        );
        let after = ctx.mutation_counters_snapshot().set_insert_calls;
        assert_eq!(
            before, after,
            "a call refused at the seam must not be counted as a native insert"
        );
    });
}
