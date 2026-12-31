//! Compile the emitted module unchanged against this test build and run the supplied main.
use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::rc::Rc;

use v1_compiler::v1_compiler_artifact::RenderTarget;
use v1_compiler::v1_compiler_compile::{compile_sources, SourceFile};
use v1_compiler::v1_std_core::diagnostic_to_message;

fn unique_rlib(deps: &Path, name: &str) -> PathBuf {
    let prefix = format!("lib{name}-");
    let matches: Vec<_> = std::fs::read_dir(deps)
        .expect("read test dependency directory")
        .map(|entry| entry.expect("read dependency entry").path())
        .filter(|path| {
            let filename = path.file_name().unwrap().to_string_lossy();
            filename.starts_with(&prefix) && filename.ends_with(".rlib")
        })
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "ambiguous or absent {name} artifact: {matches:?}; rerun in a fresh CARGO_TARGET_DIR"
    );
    matches.into_iter().next().unwrap()
}

pub fn run(
    module: &str,
    sources: Rc<im::Vector<Rc<SourceFile>>>,
    inspect: impl FnOnce(&str),
    main: &str,
) -> Output {
    let result = compile_sources(sources, RenderTarget::Rust);
    let path = format!("src/{module}.rs");
    let modules: Vec<_> = result
        .files
        .iter()
        .filter(|file| file.path == path)
        .collect();
    let [file] = modules.as_slice() else {
        panic!(
            "expected one {path}, found {}. Diagnostics: {:?}",
            modules.len(),
            result
                .diagnostics
                .iter()
                .map(|d| diagnostic_to_message(d.diagnostic.clone()))
                .collect::<Vec<_>>()
        );
    };
    inspect(&file.content);

    let scratch =
        v1_compiler::cli_run::local_emit_compile_probe_root().expect("private specimen directory");
    std::fs::write(scratch.join(format!("{module}.rs")), &file.content)
        .expect("write emitted module");
    std::fs::write(scratch.join("main.rs"), main).expect("write harness");
    let executable = std::env::current_exe().expect("locate test executable");
    let deps = executable.parent().expect("test dependency directory");
    let mut rustc = Command::new("rustc");
    rustc
        .arg("--edition=2021")
        .arg(scratch.join("main.rs"))
        .arg("-L")
        .arg(format!("dependency={}", deps.display()));
    for name in ["v1_compiler", "im", "serde"] {
        rustc
            .arg("--extern")
            .arg(format!("{name}={}", unique_rlib(deps, name).display()));
    }
    let binary = scratch.join("specimen");
    let output = rustc
        .arg("-o")
        .arg(&binary)
        .output()
        .expect("invoke rustc on emitted specimen");
    assert!(
        output.status.success(),
        "{module} refused: {}\n{}",
        String::from_utf8_lossy(&output.stderr),
        file.content
    );
    let run = Command::new(binary)
        .output()
        .expect("execute compiled specimen");
    assert!(
        run.status.success(),
        "{module} failed: {}",
        String::from_utf8_lossy(&run.stderr)
    );
    run
}
