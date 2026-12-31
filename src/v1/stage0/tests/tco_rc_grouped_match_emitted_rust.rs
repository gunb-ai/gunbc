//! A tail-recursive match whose arms enumerate a nested variant under an Rc-shared field, with no
//! wildcard, must emit Rust that rustc accepts as exhaustive. The loop lowering used to render each
//! nested discrimination as a match guard, which rustc does not count toward exhaustiveness (E0004);
//! both lowerings now share v1.compiler.emit_rust rc_grouped_match_arm_strs
//! (gunbc.recurring_failure_mode tail_call_match_lowering_skips_rc_arm_grouping).
//! Run with cargo test -p v1-compiler --test tco_rc_grouped_match_emitted_rust. This test remains
//! enrolled as an integration target; all-target clippy compiles the harness, but required CI
//! does not execute Rust integration tests. Direct execution is not scheduled coverage.

mod emitted;

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::SourceFile;

const SOURCE: &str = r#"module tco_rc_grouped_probe

type TcoProbeExpr =
  | TcoLit { value: Int }
  | TcoNeg { inner: TcoProbeExpr }
  | TcoPair { head: TcoProbeExpr, tail: TcoProbeExpr }

fn walk(e: TcoProbeExpr, acc: Int) -> Int {
  match e {
    TcoLit { value: v } => acc + v
    TcoPair { head: _, tail: t } => walk(e: t, acc: acc + 1)
    TcoNeg { inner: TcoLit { value: v } } => acc - v
    TcoNeg { inner: TcoNeg { inner: _ } } => acc + 100
    TcoNeg { inner: TcoPair { head: _, tail: _ } } => acc + 1000
  }
}
"#;

#[test]
fn tail_call_match_groups_enumerated_nested_rc_arms() {
    emitted::run(
        "tco_rc_grouped_probe",
        Rc::new(im::vector![Rc::new(SourceFile {
            path: "tco_rc_grouped_probe.dag".into(),
            content: SOURCE.into()
        })]),
        |emitted| {
            assert!(
        emitted.contains("loop"),
        "the specimen must exercise the tail-call lowering, not the value lowering:\n{emitted}"
    );
        },
        r#"pub use v1_compiler::*;
mod tco_rc_grouped_probe;
fn main() {
    use std::rc::Rc;
    use tco_rc_grouped_probe::{walk, TcoProbeExpr};
    let lit = |v: i64| Rc::new(TcoProbeExpr::TcoLit { value: v });
    let neg = |e: Rc<TcoProbeExpr>| Rc::new(TcoProbeExpr::TcoNeg { inner: e });
    let pair = |h: Rc<TcoProbeExpr>, t: Rc<TcoProbeExpr>| Rc::new(TcoProbeExpr::TcoPair { head: h, tail: t });
    assert_eq!(walk(neg(lit(3)), 10), 7);
    assert_eq!(walk(neg(neg(lit(3))), 0), 100);
    assert_eq!(walk(neg(pair(lit(1), lit(2))), 0), 1000);
    assert_eq!(walk(pair(lit(1), pair(lit(9), neg(lit(5)))), 0), -3);
}
"#,
    );
}
