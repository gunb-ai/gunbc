//! A NULLARY function passed as a VALUE must emit to Rust that compiles and computes what the
//! interpreter computes (gunbc.design_argument::self_hosting: emitted is behaviourally equivalent to the seed).
//! The emitter decided "is this parameter an arrow" by counting the arrow's parameters, so
//! `f: fn() -> Int` fell to the value renderer as `Rc<dyn Fn() -> i64>` while the named value
//! `seven` arrived bare -- rustc E0308. Run with
//! cargo test -p v1-compiler --test nullary_fn_value_emitted_rust. Like its sibling
//! named_filter_emitted_rust, this is enrolled as an integration target that all-target clippy
//! compiles; required CI does not execute Rust integration tests.

mod emitted;

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_interpreter::{self, Value};

const SOURCE: &str = r#"module nullary_fn_value_probe

fn seven() -> Int { 7 }
fn eleven(x: Int) -> Int { x + 4 }

fn apply0(f: fn() -> Int) -> Int { f() }
fn apply1(f: fn(Int) -> Int, x: Int) -> Int { f(x) }

fn probe() -> Int { apply0(f: seven) * 100 + apply1(f: eleven, x: 3) }
"#;

fn source() -> Rc<im::Vector<Rc<SourceFile>>> {
    Rc::new(
        vec![Rc::new(SourceFile {
            path: "nullary_fn_value_probe.dag".into(),
            content: SOURCE.into(),
        })]
        .into(),
    )
}

#[test]
fn nullary_fn_value_emits_buildable_rust_equal_to_the_interpreter() {
    let resolved = compile_to_resolved(source());
    let graph = resolved.graph.as_ref().expect("resolved graph");
    let probe_ctx = v1_compiler::cli_run::make_eval_context(
        graph,
        resolved.source_indices.clone(),
        v1_interpreter::ExecutionMode::Wet,
    );
    let interpreted = match v1_interpreter::evaluate_entry(&probe_ctx, "probe", &[]) {
        Ok(Value::Int(n)) => n,
        other => panic!("interpreter did not produce an Int: {other:?}"),
    };
    assert_eq!(interpreted, 707, "interpreter control");

    let run = emitted::run("nullary_fn_value_probe",source(),|_| {},
        "pub use v1_compiler::*;\nmod nullary_fn_value_probe;\nfn main() { print!(\"{}\", nullary_fn_value_probe::probe()); }\n",
    );
    assert_eq!(
        String::from_utf8_lossy(&run.stdout),
        interpreted.to_string(),
        "emitted result diverges from the interpreter"
    );
}
