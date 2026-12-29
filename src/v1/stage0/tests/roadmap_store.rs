//! Run with --release --features interp_test_witness --test roadmap_store -- --ignored.
//! Each request starts a fresh process. Only the on-disk program store survives.
#![cfg(feature = "interp_test_witness")]

use std::fs;
use std::os::unix::fs::DirBuilderExt;
use std::path::{Path, PathBuf};
use std::process::Command;

const ENTRY: &str = "dag/gunbc/roadmap/roadmap_ingress.dag";
const FUNCTION: &str = "gunbc.roadmap.roadmap_ingress.roadmap_ingress";
const UNUSED: &str = "gunbc.http_ingress.http_ingress_run_arg_boundary_dissolve_on";

struct Scratch(PathBuf);
impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = fs::remove_dir_all(&self.0);
    }
}

fn load() {
    use sha2::{Digest, Sha256};
    use v1_compiler::cli_run::{
        bind_process_workspace_root, load_entry_for_functions, EntrySession, ProgramEntry,
    };
    use v1_compiler::v1_interpreter::ExecutionMode;
    let roots = ["dag".to_owned(), "src/v2".to_owned()];
    bind_process_workspace_root(&roots).unwrap();
    let (graph, _, subject) = load_entry_for_functions(
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(ENTRY),
        &[FUNCTION],
        ExecutionMode::Hermetic,
        Some(&std::env::current_dir().unwrap().join("store")),
        None,
    )
    .unwrap_or_else(|e| panic!("{e}"));
    assert!(graph
        .modules
        .iter()
        .any(|m| m.func_env.name == "gunbc.roadmap.roadmap_ingress"
            && m.items.iter().any(|i| i.name == "roadmap_ingress")));
    let mut diagnostics: Vec<_> = graph.diagnostics.iter().map(|d| format!("{d:?}")).collect();
    diagnostics.sort();
    assert!(!diagnostics.is_empty());
    let mut hash = Sha256::new();
    for d in &diagnostics {
        hash.update(d.as_bytes());
        hash.update([0]);
    }
    eprintln!(
        "program {} {} {:x}",
        graph.modules.len(),
        diagnostics.len(),
        hash.finalize()
    );
    eprintln!("subject {subject:?}");
}

#[test]
#[ignore = "loads the entire roadmap entry in three independent processes"]
fn roadmap_store() {
    if std::env::var_os("GUNBC_ROADMAP_STORE_CHILD").is_some() {
        return load();
    }
    let root = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .unwrap();
    let dir = std::env::temp_dir().join(format!("roadmap-store-{}", std::process::id()));
    fs::DirBuilder::new().mode(0o700).create(&dir).unwrap();
    let _scratch = Scratch(dir.clone());
    fs::create_dir(dir.join("src")).unwrap();
    fs::DirBuilder::new()
        .mode(0o700)
        .create(dir.join("store"))
        .unwrap();
    fs::write(dir.join(".gunbc-tree-receipt"), "roadmap store witness").unwrap();
    for path in ["dag", "src/v2"] {
        assert!(Command::new("cp")
            .arg("-R")
            .arg(root.join(path))
            .arg(dir.join(path))
            .status()
            .unwrap()
            .success());
    }
    let run = |label: &str| {
        let out = Command::new(std::env::current_exe().unwrap())
            .args(["--ignored", "--exact", "roadmap_store", "--nocapture"])
            .current_dir(&dir)
            .env("GUNBC_WORKSPACE_ROOT", &dir)
            .env("GUNBC_ROADMAP_STORE_CHILD", "1")
            .env("GUNBC_LOAD_SEQUENCE", "1")
            .env("RUST_MIN_STACK", "67108864")
            .output()
            .unwrap();
        let log = String::from_utf8(out.stderr).unwrap();
        assert!(
            out.status.success(),
            "{label}: {:?}",
            log.lines().rev().take(12).collect::<Vec<_>>()
        );
        let line = |prefix: &str| {
            log.lines()
                .find(|s| s.starts_with(prefix))
                .unwrap()
                .to_owned()
        };
        let count = |action: &str| log.matches(&format!("[load-sequence] {action} ")).count();
        let typed = count("typed");
        let reused = count("reuse");
        let hit = log.contains("[resolved-program] reuse key=");
        let program = line("program ");
        eprintln!("{label} {program} typed={typed} reused={reused} manifest_hit={hit}");
        assert_eq!(hit, label == "warm");
        if label == "cold" {
            assert!(typed > 0 && reused == 0);
            assert!(log.contains(&format!("[load-sequence] typed {FUNCTION}\n")));
            assert!(log.contains(&format!("[load-sequence] parsed {UNUSED}\n")));
            assert!(!log.contains(&format!("[load-sequence] typed {UNUSED}\n")));
        } else {
            assert_eq!(typed, 0, "{label} must not check any declaration");
            assert!(reused > 0 && log.contains(&format!("[load-sequence] reuse {FUNCTION}\n")));
        }
        (program, line("subject "), reused)
    };
    let cold = run("cold");
    let warm = run("warm");
    assert_eq!((&cold.0, &cold.1), (&warm.0, &warm.1));
    let source = dir.join("dag/gunbc/http_ingress.dag");
    let before = fs::read_to_string(&source).unwrap();
    let declaration = before
        .lines()
        .find(|l| l.starts_with("data http_ingress_run_arg_boundary_dissolve_on:"))
        .unwrap();
    let after = before.replacen(declaration, &declaration.replacen("binds", "BINDS", 1), 1);
    assert_ne!(before, after);
    fs::write(source, after).unwrap();
    let edited = run("unrelated");
    assert_eq!(edited.0, cold.0);
    assert_ne!(edited.1, cold.1);
    assert_eq!(edited.2, warm.2);
}
