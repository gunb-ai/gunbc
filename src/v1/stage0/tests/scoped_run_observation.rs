use std::path::{Path, PathBuf};
use std::process::{Command, Output};
use std::sync::atomic::{AtomicUsize, Ordering};

static FIXTURE_ID: AtomicUsize = AtomicUsize::new(0);

fn repo_root() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("repo root")
}

fn primary_fixture() -> (PathBuf, PathBuf) {
    let root = repo_root().join("target").join(format!(
        "gunbc-scoped-run-primary-{}-{}",
        std::process::id(),
        FIXTURE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&root).expect("create primary fixture root");
    let entry = root.join("scoped_run_observation.dag");
    std::fs::write(
        &entry,
        "module test.fixtures.scoped_run_observation\n\
         fn claim_true() -> Bool { true }\n\
         type ProcessExit = ExitSuccess | ExitFailure { code: Int, reason: String }\n\
         fn exit_failure() -> ProcessExit { ExitFailure { code: 7, reason: \"legacy failure reason\" } }\n",
    )
    .expect("write primary fixture");
    (root, entry)
}

fn run_function(root: &Path, entry: Option<&Path>, function: &str) -> Output {
    let relative_root = root
        .strip_prefix(repo_root())
        .expect("fixture is under repo root");
    let mut command = Command::new(env!("CARGO_BIN_EXE_gunbc"));
    command
        .current_dir(repo_root())
        .args(["run", "--source-root"])
        .arg(relative_root);
    if let Some(path) = entry {
        command.arg("--entry").arg(path);
    }
    command
        .args(["--function", function])
        .output()
        .expect("run gunbc")
}

#[test]
fn a_function_without_an_entry_reports_the_missing_entry() {
    let (root, _) = primary_fixture();
    let output = run_function(&root, None, "exit_failure");
    std::fs::remove_dir_all(root).unwrap();
    assert_eq!(output.status.code(), Some(2), "{output:?}");
    assert!(
        String::from_utf8_lossy(&output.stderr).contains("--entry <file.dag> is required"),
        "{output:?}"
    );
}

#[test]
fn an_entry_run_reports_the_function_exit_or_its_located_failure() {
    let (root, entry) = primary_fixture();
    let exit_failure = run_function(&root, Some(&entry), "exit_failure");
    let wrong_return = run_function(&root, Some(&entry), "claim_true");
    let runtime_error = run_function(&root, Some(&entry), "missing_function");
    std::fs::remove_dir_all(root).unwrap();
    assert_eq!(exit_failure.status.code(), Some(7), "{exit_failure:?}");
    assert!(
        String::from_utf8_lossy(&exit_failure.stderr).contains("legacy failure reason\n"),
        "{exit_failure:?}"
    );

    assert_eq!(wrong_return.status.code(), Some(2));
    assert!(
        String::from_utf8_lossy(&wrong_return.stderr)
            .contains("function `claim_true` returned `true`, not `ProcessExit`"),
        "{wrong_return:?}"
    );

    assert_eq!(runtime_error.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&runtime_error.stderr);
    assert!(
        diagnostic.contains(entry.to_string_lossy().as_ref())
            && diagnostic
                .contains("no function `missing_function` is declared in the loaded closure"),
        "{runtime_error:?}"
    );
}

/// Walked control (merry-fox-82): an unparseable module outside the entry's
/// layout closure must not change `gunbc run`'s result or exit code.
#[test]
fn unparseable_outside_closure_leaves_gunbc_run_exit_unchanged() {
    let root = repo_root().join("target").join(format!(
        "gunbc-run-garbage-sibling-{}-{}",
        std::process::id(),
        FIXTURE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&root).expect("fixture");
    let entry = root.join("entry.dag");
    std::fs::write(
        &entry,
        "module test.fixtures.demand_run_garbage_control\nfn main() -> Bool { true }\n",
    )
    .expect("entry");
    let run = |with_garbage: bool| {
        if with_garbage {
            std::fs::write(root.join("garbage.dag"), "this is not a module ((((").expect("garbage");
        }
        Command::new(env!("CARGO_BIN_EXE_gunbc"))
            .current_dir(repo_root())
            .env("GITHUB_ACTIONS", "1")
            .args([
                "run",
                "--source-root",
                root.to_str().expect("utf8"),
                "--entry",
                entry.to_str().expect("utf8"),
                "--function",
                "main",
            ])
            .output()
            .expect("gunbc run")
    };
    let without = run(false);
    let with = run(true);
    let _ = std::fs::remove_dir_all(&root);
    assert_eq!(
        without.status.code(),
        with.status.code(),
        "without={without:?} with={with:?}"
    );
    assert_eq!(without.stdout, with.stdout);
}

#[test]
fn a_run_whose_entry_does_not_resolve_still_reports_its_pre_entry_receipt() {
    let root = repo_root().join("target").join(format!(
        "gunbc-scoped-run-unresolved-{}-{}",
        std::process::id(),
        FIXTURE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    std::fs::create_dir_all(&root).expect("create fixture root");
    let entry = root.join("unresolved.dag");
    std::fs::write(
        &entry,
        "module test.fixtures.unresolved_run\nfn main() -> Int { zz_nothing_binds_this() }\n",
    )
    .expect("write fixture");
    let output = run_function(&root, Some(&entry), "main");
    std::fs::remove_dir_all(root).unwrap();
    let stderr = String::from_utf8_lossy(&output.stderr);
    assert_eq!(output.status.code(), Some(1), "{stderr}");
    assert!(
        stderr.contains("[pre-entry] phase=closure_load "),
        "{stderr}"
    );
    assert!(stderr.contains(" closure_files=refused "), "{stderr}");
}
