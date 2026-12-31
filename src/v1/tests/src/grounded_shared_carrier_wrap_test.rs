//! THE GROUNDED FREEMONOID CARRIER IS WRAPPED ONCE, AND THE PRE-FIX SHAPE IS THE RED CONTROL.
//!
//! `Empty {}` for a seed-host container emits the grounded SHARED value
//! (`v1.compiler.emit_rust` `emit_freemonoid_empty_rc_value`, `Rc::new(vec![])`). The two
//! record-literal sites then applied the sharing constructor a second time because the carrier's
//! parent enum is a shared type, so `Cons { head: x, tail: Empty {} }` rendered
//! `(*Rc::new(Rc::new(vec![]))).clone()` — which rustc refuses with `Rc<Vector<T>>` where
//! `Vector<T>` was expected. Measured on the required-v2-native lane's emitted closure: 43 of its
//! 152 rustc errors were this one shape, every one a roster data row of the form
//! `Cons { head: "...", tail: Empty {} }` in `v2.workflow.floor_expected_red` /
//! `v2.workflow.floor_route_gap` — the admission's own rosters, which the lane must compile.
//!
//! WHERE THIS EXECUTES, STATED RATHER THAN ASSUMED. No CI step runs a Rust unit test today
//! (`gunbc.rung_drop` `rust_unit_tests_off_the_merge_path`); the clippy `--all-targets` step
//! COMPILES this target, so a shape change that stops type-checking is caught, and the assertions
//! below execute under any local `cargo test`. NO REQUIRED LANE EXECUTES THIS WALL TODAY: the
//! required-v2-native job was deleted by the 2026-09-11 ruling (`gunbc.rung_drop`
//! `v2_native_route_off_the_merge_path`), so the emitted-closure cargo build that refused before
//! this wall and compiles after it is now reached by `claim_executor --v2-native-route`, an
//! operator-invoked instrument. Saying otherwise would claim a rung the merge path does not hold.

use crate::helpers::{emit_fixture, emitted_file};

const PROBE_ENTRY: &str = "fixtures/grounded_shared_carrier/probe.dag";

#[test]
fn the_grounded_empty_is_shared_once_and_never_twice() {
    let result = emit_fixture(PROBE_ENTRY, true);
    let emitted = emitted_file(&result, "test_fixture_grounded_shared_carrier.rs");
    assert!(
        emitted.contains("(*Rc::new(vec![])).clone()"),
        "Cons must deref the carrier the grounded empty already shares; emitted:\n{emitted}"
    );
    assert!(
        !emitted.contains("Rc::new(Rc::new(vec![]))"),
        "RED CONTROL: the record-literal sites must not wrap the already-shared grounded empty a \
         second time - that shape is what rustc refuses; emitted:\n{emitted}"
    );
}
