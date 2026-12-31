//! Check both directions of the dispatch contract on a tiny crate. The real
//! roster and handler changes are exercised by interpreter_dispatch_bijection_real_roster_red.

use std::process::{Command, Output};
use v1_compiler::cli_run::local_emit_compile_probe_root;

fn cargo_build_status(last_arm: &str) -> Output {
    let root = local_emit_compile_probe_root().expect("private fixture");
    std::fs::write(
        root.join("Cargo.toml"),
        "[package]\nname = \"dispatch_bijection_red\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[lib]\npath = \"lib.rs\"\n",
    )
    .unwrap();
    let source = r#"
pub enum Arm { A, B, C }
macro_rules! arm_macro {
    (A) => { Arm::A };
    (B) => { Arm::B };
    (C) => { Arm::C };
}
pub fn dispatch(arm: Arm) -> &'static str {
    match arm {
        arm_macro!(A) => "a",
        arm_macro!(B) => "b",
        LAST_ARM
    }
}
"#;
    std::fs::write(root.join("lib.rs"), source.replace("LAST_ARM", last_arm)).unwrap();
    Command::new("cargo")
        .args(["build", "--lib", "--offline"])
        .current_dir(root.path())
        .env("CARGO_TARGET_DIR", root.target_dir())
        .env("RUSTC_WRAPPER", "")
        .output()
        .expect("compile dispatch fixture")
}

#[test]
fn w_control_bijection_intact_compiles() {
    let out = cargo_build_status(r#"arm_macro!(C) => "c","#);
    assert!(out.status.success(), "{out:?}");
}

#[test]
fn w_red_roster_row_with_no_handler_arm_refuses_compile() {
    let out = cargo_build_status("");
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success() && stderr.contains("E0004") && stderr.contains("Arm::C"),
        "{stderr}"
    );
}

#[test]
fn w_red_handler_arm_with_no_roster_row_refuses_compile() {
    let out = cargo_build_status(r#"arm_macro!(C) => "c", arm_macro!(D) => "d","#);
    let stderr = String::from_utf8_lossy(&out.stderr);
    assert!(
        !out.status.success()
            && stderr.contains("arm_macro!(D)")
            && (stderr.contains("no rules expected") || stderr.contains("unexpected token")),
        "{stderr}"
    );
}
