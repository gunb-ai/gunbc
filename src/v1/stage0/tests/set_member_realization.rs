//! `member` on a finite power set is one membership test, not a second one, and it refuses what it
//! cannot answer instead of inventing an answer.
//!
//! The seed interpreter represents a set as `Value::Set(Rc<OrdSet<String>>)`, so the only element
//! type it can hold is `String`. `gunbc.design_ruling::operations_are_declarations_with_realizations`
//! asks of an operation that each spelling reaches the one realization, and that a target which has
//! no realization for it refuses, typed. Two cells here answer the first half: a set holding `"ab"`
//! answers `true` for `"ab"` and `false` for `"a"`, which a membership test written as
//! `String::contains` would answer `true` for. The other two answer the second half: an element the
//! carrier cannot hold, and a receiver that is not a set at all, both come back as `TypeError`
//! naming the type, never as a `Bool` that happens to look right.
//!
//! Run: cargo test -p v1-compiler --test set_member_realization. Required CI does not execute Rust
//! integration tests, so the executed rows live in this file's own run.

use std::path::PathBuf;
use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_interpreter::{self, InterpError, Value};
use v1_compiler::v1_interpreter_dispatch_generated::{
    lookup_eval_algebra_method_inner, EvalAlgebraMethodArm,
};

fn repo_root() -> PathBuf {
    // CARGO_MANIFEST_DIR for this crate is <repo>/src/v1/stage0.
    PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repo root")
}

const PROBE_MODULE: &str = "set_member_realization_probe";

const PROBE_SOURCE: &str = r#"
module set_member_realization_probe
import std.types { Bool, Set }

fn answers(s: Set<String>, k: String) -> Bool { s.member(k) }

fn refuses_element_type(s: Set<String>, k: Int) -> Bool { s.member(k) }

fn refuses_receiver(s: String, k: String) -> Bool { s.member(k) }
"#;

fn sources() -> Rc<im::Vector<Rc<SourceFile>>> {
    let std_types = std::fs::read_to_string(repo_root().join("dag/std/types.dag"))
        .expect("read dag/std/types.dag");
    let std_algebra = std::fs::read_to_string(repo_root().join("dag/std/algebra.dag"))
        .expect("read dag/std/algebra.dag");
    Rc::new(
        vec![
            Rc::new(SourceFile {
                path: "dag/std/types.dag".into(),
                content: std_types.into(),
            }),
            Rc::new(SourceFile {
                path: "dag/std/algebra.dag".into(),
                content: std_algebra.into(),
            }),
            Rc::new(SourceFile {
                path: "set_member_realization_probe.dag".into(),
                content: PROBE_SOURCE.into(),
            }),
        ]
        .into(),
    )
}

fn eval(entry: &str, args: &[(Option<String>, Value)]) -> Result<Value, InterpError> {
    let resolved = compile_to_resolved(sources());
    let graph = resolved.graph.as_ref().expect("resolved graph");
    let ctx = v1_compiler::cli_run::make_eval_context(
        graph,
        resolved.source_indices.clone(),
        v1_interpreter::ExecutionMode::Wet,
    );
    v1_interpreter::evaluate_entry(&ctx, entry, args)
}

/// The set the interpreter can hold: `{"ab"}`. `"a"` is a substring of a member and is not a member.
fn set_with_ab() -> Value {
    let mut members = im::OrdSet::new();
    members.insert("ab".to_string());
    Value::Set(Rc::new(members))
}

fn text(s: &str) -> Value {
    v1_interpreter::str_value(s)
}

/// The roster row and the handler arm are one pair: the row is what the generated dispatch is
/// keyed on, and the arm is what it expands to. A row without the arm does not compile
/// (`interpreter_dispatch_bijection_real_roster_red` proves that direction); this names the pair.
#[test]
fn the_member_spelling_reaches_the_generated_dispatch_from_its_roster_row() {
    assert_eq!(
        lookup_eval_algebra_method_inner("member"),
        Some(EvalAlgebraMethodArm::MethodCallMember),
        "the roster row for method_call.member does not reach the generated dispatch"
    );
    assert_ne!(
        lookup_eval_algebra_method_inner("member"),
        lookup_eval_algebra_method_inner("contains"),
        "member and set_contains answer through different arms, so one can move without the other"
    );

    let roster = std::fs::read_to_string(
        repo_root().join("dag/gunbc/v1/v1_interpreter_primitive_surface.dag"),
    )
    .expect("read the interpreter primitive surface roster");
    assert!(
        roster.contains("arm: InterpreterPrimitiveArmId { identity: \"method_call.member\" }"),
        "the roster carries no method_call.member row"
    );
    let handler = std::fs::read_to_string(repo_root().join("src/v1/stage0/src/v1_interpreter.rs"))
        .expect("read the interpreter");
    assert!(
        handler.contains("arm \"method_call.member\" { \"member\" }"),
        "the generated key has no handler arm beside it"
    );
}

#[test]
fn member_answers_true_for_an_element_of_the_set() {
    let answer = eval(
        "answers",
        &[
            (Some("s".into()), set_with_ab()),
            (Some("k".into()), text("ab")),
        ],
    );
    match answer {
        Ok(Value::Bool(true)) => {}
        other => panic!("{PROBE_MODULE} member(ab) did not answer Bool(true): {other:?}"),
    }
}

/// The discriminating cell. A membership test that asks the String carrier whether the element is a
/// substring answers `true` here, and `false` is the only answer a set can give: `"a"` was never
/// inserted.
#[test]
fn member_answers_false_for_a_substring_of_a_member_that_is_not_a_member() {
    let answer = eval(
        "answers",
        &[
            (Some("s".into()), set_with_ab()),
            (Some("k".into()), text("a")),
        ],
    );
    match answer {
        Ok(Value::Bool(false)) => {}
        other => panic!("{PROBE_MODULE} member(a) did not answer Bool(false): {other:?}"),
    }
}

/// The carrier holds `String` elements only, so an `Int` element is not answered `false` — that
/// would look right by accident — it is refused, and the refusal names the element's type.
#[test]
fn member_refuses_an_element_the_carrier_cannot_hold_and_names_its_type() {
    let answer = eval(
        "refuses_element_type",
        &[
            (Some("s".into()), set_with_ab()),
            (Some("k".into()), Value::Int(1)),
        ],
    );
    match answer {
        Err(InterpError::TypeError { msg }) => {
            assert!(
                msg.contains("Int"),
                "the refusal does not name the element's type: {msg}"
            );
        }
        other => panic!("a non-String element was not refused as a type error: {other:?}"),
    }
}

/// A receiver that is not a set is refused the same way, naming what it was given. A receiver that
/// carries its own `member` field never reaches this: the field path returns from inside
/// `eval_method_call`, before the algebra tail where this arm lives.
#[test]
fn member_refuses_a_receiver_that_is_not_a_set_and_names_its_type() {
    let answer = eval(
        "refuses_receiver",
        &[
            (Some("s".into()), text("ab")),
            (Some("k".into()), text("a")),
        ],
    );
    match answer {
        Err(InterpError::TypeError { msg }) => {
            assert!(
                msg.contains("member not supported on String"),
                "the refusal does not name the receiver's type: {msg}"
            );
        }
        other => panic!("member on a String was not refused as a type error: {other:?}"),
    }
}
