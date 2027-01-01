//! A field with the same shape can belong to a different declaration. This
//! includes a ByteRange passed to a list of RefusalRange through list_snoc_item.
//! See gunbc.recurring_failure_mode.nominal_isomorphic_record_admitted_at_sibling_declaration.
//!
//! Keep each probe in its own closure. The Rust harness creates the entry and
//! observes the same load, call and exit decisions as gunbc run. A bad input
//! must fail during resolution. An execution failure cannot satisfy the test.

use v1_compiler::cli_run::{
    self, create_private_probe_root,
    http_ingress_host::{ingress_answer, IngressAnswer},
    EntrySession, LoadEntryRefusal, ProgramEntry,
};
use v1_compiler::v1_interpreter::ExecutionMode;

fn run_fixture(name: &str, preamble: &str, body: &str) -> Result<(), LoadEntryRefusal> {
    let workspace = cli_run::workspace_root();
    let root = create_private_probe_root(&workspace.join("target")).expect("private fixture");
    let entry = root.join(name);
    std::fs::write(&entry, format!("{preamble}{body}")).expect("write fixture");

    let roots = [
        root.path(),
        &workspace.join("dag"),
        &workspace.join("src/v2"),
    ]
    .map(|p| p.to_string_lossy().into_owned());
    let (_, ctx, _) = cli_run::load_entry_for_functions(
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(&entry.to_string_lossy()),
        &["probe"],
        ExecutionMode::Hermetic,
        None,
        None,
    )?;
    let value = cli_run::run_named_function(&ctx, "probe", &[]).expect("call the resolved probe");
    assert!(matches!(
        ingress_answer(&value, &ctx),
        IngressAnswer::NotABinding
    ));
    assert!(cli_run::cli_wire_outcome(cli_run::classify_cli_wire(&value), "probe").is_none());
    assert_eq!(
        cli_run::exit_status_for_class(cli_run::classify_exit(&value), "probe"),
        (0, None),
        "{name}"
    );
    Ok(())
}

fn assert_refused(result: Result<(), LoadEntryRefusal>, other: &[&str]) {
    let refusal = result.expect_err("a field-isomorphic sibling must not resolve");
    assert!(matches!(refusal, LoadEntryRefusal::Resolve(_)), "{refusal}");
    assert_eq!(refusal.exit_status(), 1);
    let message = refusal.to_string();
    assert!(
        message.contains("does not inhabit its declared type")
            && message.contains("RefusalRange")
            && other.iter().any(|name| message.contains(name)),
        "{message}"
    );
}

const PREAMBLE: &str = r#"module test.fixtures.nominal_isomorphic_record_admission

import std.algebra { Cons, Empty, FreeMonoid, length, list_snoc_item }
import v2.std.diagnostic { ByteRange }

type ProcessExit = ExitSuccess | ExitFailure { code: Int, reason: String }

type RefusalRange {
  start: Int
  end: Int
}

type RefusalCover {
  anchored: Int
  ranges: FreeMonoid<RefusalRange>
}
"#;

const LOCAL_PREAMBLE: &str = r#"module test.fixtures.nominal_isomorphic_record_local

import std.algebra { Cons, Empty, FreeMonoid, length }

type ProcessExit = ExitSuccess | ExitFailure { code: Int, reason: String }

type RefusalRange {
  start: Int
  end: Int
}

type OtherRange {
  start: Int
  end: Int
}

fn local_snoc<T>(xs: FreeMonoid<T>, item: T) -> FreeMonoid<T> {
  Cons { head: item, tail: xs }
}
"#;

#[test]
fn field_isomorphic_sibling_at_generic_slot_refuses_naming_both_declarations() {
    let result = run_fixture(
        "nominal_real_mismatch.dag",
        PREAMBLE,
        r#"
fn probe() -> ProcessExit {
  let c = RefusalCover { anchored: 0, ranges: Empty }
  let g = list_snoc_item(xs: c.ranges, item: ByteRange { start: 1, end: 2 })
  if length(xs: g) == 1 { ExitSuccess } else { ExitFailure { code: 1, reason: "unexpected" } }
}
"#,
    );
    assert_refused(result, &["ByteRange", "Extent"]);
}

#[test]
fn same_nominal_at_generic_slot_is_accepted() {
    run_fixture("nominal_real_control.dag", PREAMBLE, r#"
fn probe() -> ProcessExit {
  let c = RefusalCover { anchored: 0, ranges: Empty }
  let g = list_snoc_item(xs: c.ranges, item: RefusalRange { start: 1, end: 2 })
  if length(xs: g) == 1 { ExitSuccess } else { ExitFailure { code: 1, reason: "control shape broken" } }
}
"#).expect("resolve control");
}

#[test]
fn local_record_sibling_at_local_generic_slot_refuses_naming_both_declarations() {
    let result = run_fixture(
        "nominal_local_mismatch.dag",
        LOCAL_PREAMBLE,
        r#"
fn probe() -> ProcessExit {
  let g = local_snoc(xs: Empty, item: OtherRange { start: 1, end: 2 })
  let h = local_snoc(xs: g, item: RefusalRange { start: 3, end: 4 })
  if length(xs: h) == 2 { ExitSuccess } else { ExitFailure { code: 1, reason: "unexpected" } }
}
"#,
    );
    assert_refused(result, &["OtherRange"]);
}

#[test]
fn local_same_nominal_at_local_generic_slot_is_accepted() {
    run_fixture("nominal_local_control.dag", LOCAL_PREAMBLE, r#"
fn probe() -> ProcessExit {
  let g = local_snoc(xs: Empty, item: RefusalRange { start: 1, end: 2 })
  let h = local_snoc(xs: g, item: RefusalRange { start: 3, end: 4 })
  if length(xs: h) == 2 { ExitSuccess } else { ExitFailure { code: 1, reason: "control shape broken" } }
}
"#).expect("resolve control");
}

#[test]
fn direct_record_sibling_at_direct_slot_still_refuses() {
    let result = run_fixture(
        "nominal_direct_guard.dag",
        LOCAL_PREAMBLE,
        r#"
fn takes_range(r: RefusalRange) -> Int {
  r.start
}

fn probe() -> ProcessExit {
  let n = takes_range(r: OtherRange { start: 1, end: 2 })
  if n == 1 { ExitSuccess } else { ExitFailure { code: 1, reason: "guard control shape broken" } }
}
"#,
    );
    assert_refused(result, &["OtherRange"]);
}

#[test]
fn same_generic_fn_at_two_different_instantiations_is_accepted() {
    run_fixture("nominal_multi_instantiation.dag", LOCAL_PREAMBLE, r#"
fn identity<T>(x: T) -> T {
  x
}

fn probe() -> ProcessExit {
  let a = identity(x: RefusalRange { start: 1, end: 2 })
  let b = identity(x: OtherRange { start: 3, end: 4 })
  if a.start + b.start == 4 { ExitSuccess } else { ExitFailure { code: 1, reason: "control shape broken" } }
}
"#).expect("resolve control");
}

#[test]
fn generic_slot_at_coproduct_and_its_arm_is_accepted() {
    run_fixture("nominal_coproduct_arm.dag", LOCAL_PREAMBLE, r#"
type Shape
  = Circle { r: Int }
  | Square { side: Int }

fn identity<T>(x: T) -> T {
  x
}

fn probe() -> ProcessExit {
  let a = identity(x: Circle { r: 3 })
  let b: Shape = Square { side: 4 }
  let c = identity(x: b)
  match a {
   Circle { r: r } =>
    match c {
     Circle { r: r2 } => ExitFailure { code: 1, reason: "control shape broken" }
     Square { side: s } => if r + s == 7 { ExitSuccess } else { ExitFailure { code: 1, reason: "control shape broken" } }
    }
   Square { side: _ } => ExitFailure { code: 1, reason: "control shape broken" }
  }
}
"#).expect("resolve control");
}

#[test]
fn arm_at_second_slot_sharing_a_coproduct_constrained_type_variable_is_accepted() {
    run_fixture("nominal_shared_t_coproduct.dag", LOCAL_PREAMBLE, r#"
type Shape
  = Circle { r: Int }
  | Square { side: Int }

fn keep_and_check<T>(keeper: T, candidate: T) -> T {
  candidate
}

fn probe() -> ProcessExit {
  let s: Shape = Square { side: 4 }
  let kept = keep_and_check(keeper: s, candidate: Circle { r: 3 })
  match kept {
   Circle { r: r } => if r == 3 { ExitSuccess } else { ExitFailure { code: 1, reason: "control shape broken" } }
   Square { side: _ } => ExitFailure { code: 1, reason: "control shape broken" }
  }
}
"#).expect("resolve control");
}
