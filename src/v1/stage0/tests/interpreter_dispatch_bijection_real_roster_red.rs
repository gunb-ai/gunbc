//! Perturb the real roster and interpreter in disposable checkouts. The two
//! names below are also used by the live-tree test in
//! gunbc.instruments.interpreter_dispatch_bijection_real_roster_transport.
//! Regeneration must succeed before Rust can report the planted mismatch.

use std::path::Path;
use std::process::Command;
use v1_compiler::cli_run::local_emit_compile_probe_root;

fn build_with_insertion(path: &str, after: &str, insertion: &str) -> String {
    let root = local_emit_compile_probe_root().expect("private checkout");
    let workspace = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let clone = Command::new("git")
        .args(["clone", "--shared", "--quiet"])
        .arg(workspace)
        .arg(root.path())
        .output()
        .expect("clone the tested revision");
    assert!(clone.status.success(), "{clone:?}");

    let file = root.join(path);
    let source = std::fs::read_to_string(&file).expect("fixture source");
    let (prefix, suffix) = source
        .split_once(after)
        .unwrap_or_else(|| panic!("missing insertion point in {path}: {after}"));
    assert!(
        !suffix.contains(after),
        "ambiguous insertion point in {path}: {after}"
    );
    std::fs::write(file, format!("{prefix}{after}{insertion}{suffix}")).expect("inject fault");

    let regen = Command::new(env!("CARGO_BIN_EXE_gunbc"))
        .current_dir(root.path())
        .env("CARGO_TARGET_DIR", root.target_dir())
        .args([
            "run",
            "--source-root",
            "dag",
            "--source-root",
            "src/v2",
            "--entry",
            "dag/gunbc/instruments/generated_artifact_gate.dag",
            "--function",
            "main_wet",
        ])
        .output()
        .expect("regenerate the mutated checkout");
    assert!(regen.status.success(), "{regen:?}");

    let build = Command::new("cargo")
        .current_dir(root.path())
        .env("CARGO_TARGET_DIR", root.target_dir())
        .env("RUSTC_WRAPPER", "")
        .args(["build", "--locked", "-p", "v1-compiler", "--lib"])
        .output()
        .expect("build the mutated checkout");
    assert!(
        !build.status.success(),
        "cargo accepted the mismatch in {path}"
    );
    String::from_utf8(build.stderr).expect("compiler diagnostics")
}

#[test]
#[ignore = "Regenerates and rebuilds a copy of the workspace"]
fn w_red_real_roster_row_with_no_real_handler_arm_refuses_compile() {
    let stderr = build_with_insertion(
        "dag/gunbc/v1/v1_interpreter_primitive_surface.dag",
        "fn v1_interpreter_authored_roster_arms() -> List<InterpreterPrimitiveDispatchArm> {\n  [",
        r#"
    InterpreterPrimitiveDispatchArm {
      arm: InterpreterPrimitiveArmId { identity: "free_call.dispatch_bijection_missing_handler_probe" },
      form: FreeCall,
      authored_spelling: "dispatch_bijection_missing_handler_probe",
      realization_module: "v1_interpreter",
      dispatch_symbol: "eval_builtin_inner",
      dispatch_emit_site: EvalBuiltinInnerSite,
      enumeration: AuthoredInRoster,
    },"#,
    );
    assert!(
        stderr.contains("E0004") && stderr.contains("FreeCallDispatchBijectionMissingHandlerProbe"),
        "{stderr}"
    );
}

#[test]
#[ignore = "Regenerates and rebuilds a copy of the workspace"]
fn w_red_real_handler_arm_with_no_real_roster_row_refuses_compile() {
    // Insert at the callback boundary so retiring a particular builtin cannot disable this test.
    let stderr = build_with_insertion(
        "src/v1/stage0/src/v1_interpreter.rs",
        "$name, $positional, $ctx;",
        r#"
            arm "free_call.dispatch_bijection_orphan_probe" { "dispatch_bijection_orphan_probe" } => Ok(Some(Value::Bool(true))),"#,
    );
    assert!(
        stderr.contains("dispatch_bijection_orphan_probe")
            && (stderr.contains("no rules expected")
                || stderr.contains("unexpected token")
                || stderr.contains("no rule expected")),
        "{stderr}"
    );
}
