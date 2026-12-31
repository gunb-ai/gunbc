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
        String::from_utf8_lossy(&wrong_return.stderr).contains(
            "function `test.fixtures.scoped_run_observation.claim_true` returned `true`, \
                 not `ProcessExit`"
        ),
        "{wrong_return:?}"
    );

    assert_eq!(runtime_error.status.code(), Some(1));
    let diagnostic = String::from_utf8_lossy(&runtime_error.stderr);
    assert!(
        diagnostic.contains(entry.to_string_lossy().as_ref())
            && diagnostic.contains("no function `missing_function` is declared in the entry")
            && diagnostic.contains(
                "its module `test.fixtures.scoped_run_observation` declares no such function",
            ),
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
    for phase in ["closure_load", "closure_resolve", "closure_typecheck"] {
        let prefix = format!("[pre-entry] phase={phase} ");
        let mut rows = stderr.lines().filter(|row| row.starts_with(&prefix));
        assert!(
            rows.next()
                .is_some_and(|row| row.ends_with(" scale=closure"))
                && rows.next().is_none(),
            "{phase} should have one closure measurement in {stderr}"
        );
    }
    assert!(stderr.contains(" closure_files=refused "), "{stderr}");
}

#[test]
fn reuse_requires_the_linked_sources_and_the_complete_toolchain_stamp() {
    use std::fs;
    use std::os::unix::fs::PermissionsExt;
    use v1_compiler::cli_run::build_slice_identity::build_slice_files;
    use v1_compiler::cli_run::target_invocation_host::CARRIED_BUILD_TOOLCHAIN_IDENTITY;

    let (root, unrelated) = primary_fixture();
    for (relative, path) in build_slice_files(&repo_root()).unwrap() {
        let dest = root.join(relative);
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(path, dest).unwrap();
    }
    let rustc = root.join("test-rustc");
    fs::write(
        &rustc,
        "#!/bin/sh\n[ \"$*\" = '--version --verbose' ] && [ \"$PWD\" = \"$CANDIDATE\" ] || exit 2\nprintf '%s\\n' \"$STAMP\"\n",
    )
    .unwrap();
    fs::set_permissions(&rustc, fs::Permissions::from_mode(0o755)).unwrap();
    let verify = |stamp: &str| {
        Command::new(env!("CARGO_BIN_EXE_gunbc"))
            .args(["stage0", "verify-compiler"])
            .arg(&root)
            .arg(&rustc)
            .env("STAMP", stamp)
            .env("CANDIDATE", &root)
            .output()
            .unwrap()
    };
    let stamp = CARRIED_BUILD_TOOLCHAIN_IDENTITY.replace("; ", "\n");
    let first = verify(&stamp);
    assert!(first.status.success(), "{first:?}");
    assert_eq!(
        String::from_utf8(first.stdout).unwrap().trim(),
        v1_compiler::closure_identity::carried_compiler_identity()
    );
    fs::write(unrelated, "module test.another_revision\n").unwrap();
    assert!(verify(&stamp).status.success());
    assert!(!verify(&format!("{stamp}\nLLVM version: changed"))
        .status
        .success());
    assert!(!verify("").status.success());
    fs::write(root.join("Cargo.toml"), "changed").unwrap();
    assert!(!verify(&stamp).status.success());
    fs::remove_dir_all(root).unwrap();
}

#[test]
fn prepare_verifies_the_programs_the_installed_binary_will_run_without_calling_them() {
    use std::os::unix::fs::PermissionsExt;
    let (root, entry) = primary_fixture();
    // Match the deployed module layout. A custom source root records a census
    // of every module, so editing one of them would invalidate both scopes.
    let sources = root.join("dag/test");
    std::fs::create_dir_all(sources.join("fixtures")).unwrap();
    std::fs::write(root.join("Cargo.toml"), "[workspace]\n").unwrap();
    let first = sources.join("fixtures/scoped_run_observation.dag");
    std::fs::rename(entry, &first).unwrap();
    let entry = first;
    let bin = root.join("bin");
    std::fs::create_dir(&bin).unwrap();
    let staged = bin.join("gunbc.new");
    let installed = bin.join("gunbc");
    std::fs::copy(env!("CARGO_BIN_EXE_gunbc"), &staged).unwrap();
    let other = sources.join("second.dag");
    std::fs::write(
        &other,
        "module test.second\nimport test.dependency { message }\n\
        type ProcessExit = ExitSuccess | ExitFailure { code: Int, reason: String }\n\
        fn second_failure() -> ProcessExit { ExitFailure { code: 9, reason: message() } }\n",
    )
    .unwrap();
    let dependency = sources.join("dependency.dag");
    let change_message = |message: &str| {
        std::fs::write(
            &dependency,
            format!("module test.dependency\nfn message() -> String {{ \"{message}\" }}\n"),
        )
        .unwrap();
    };
    change_message("before");
    let relative = "dag";
    let prepare = |binary: &Path| {
        let mut command = Command::new(binary);
        command
            .current_dir(&root)
            .env("GIT_CEILING_DIRECTORIES", root.parent().unwrap())
            .env_remove("GUNBC_WORKSPACE_ROOT")
            .args(["stage0", "prepare-programs", "--source-root"])
            .arg(relative);
        command
    };
    let both = |binary: &Path| {
        prepare(binary)
            .arg(&entry)
            .arg("exit_failure")
            .arg(&other)
            .arg("second_failure")
            .output()
            .unwrap()
    };
    let run = |path: &Path, function: &str| {
        Command::new(&installed)
            .current_dir(&root)
            .env("GIT_CEILING_DIRECTORIES", root.parent().unwrap())
            .env_remove("GUNBC_WORKSPACE_ROOT")
            .args(["run", "--source-root"])
            .arg(relative)
            .arg("--entry")
            .arg(path)
            .args(["--function", function])
            .output()
            .unwrap()
    };
    let stderr = |out: &Output| String::from_utf8_lossy(&out.stderr).into_owned();
    let absent = both(&staged);
    assert!(
        stderr(&absent).contains("requires a provisioned store"),
        "{absent:?}"
    );
    let store = bin.join("resolved-programs");
    assert!(!store.exists());
    let service = store.join("service");
    std::fs::create_dir_all(&service).unwrap();
    std::fs::set_permissions(&store, std::fs::Permissions::from_mode(0o711)).unwrap();
    std::fs::set_permissions(&service, std::fs::Permissions::from_mode(0o755)).unwrap();
    let unsafe_mode = both(&staged);
    assert!(
        !unsafe_mode.status.success() && stderr(&unsafe_mode).contains("0700"),
        "{unsafe_mode:?}"
    );
    std::fs::set_permissions(&service, std::fs::Permissions::from_mode(0o700)).unwrap();
    let incomplete = prepare(&staged).arg(&entry).output().unwrap();
    assert_eq!(incomplete.status.code(), Some(2), "{incomplete:?}");
    let missing = prepare(&staged)
        .arg(&entry)
        .arg("missing")
        .output()
        .unwrap();
    assert!(!missing.status.success(), "{missing:?}");
    let cold = both(&staged);
    assert!(cold.status.success(), "{cold:?}");
    assert!(
        stderr(&cold).contains("readbacks after writes=2"),
        "{cold:?}"
    );
    assert_eq!(
        stderr(&cold).matches("prepare-programs: ready").count(),
        2,
        "{cold:?}"
    );
    std::fs::rename(&staged, &installed).unwrap();
    let warm = both(&installed);
    assert!(warm.status.success(), "{warm:?}");
    assert!(
        stderr(&warm).contains("readbacks after writes=0"),
        "{warm:?}"
    );
    let keys = |out: &Output| {
        stderr(out)
            .lines()
            .filter_map(|line| {
                line.strip_prefix("prepare-programs: ready ")
                    .map(String::from)
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(keys(&cold), keys(&warm));
    assert_eq!(
        stderr(&warm)
            .matches("[resolved-program] reuse key=")
            .count(),
        2,
        "{warm:?}"
    );
    let first = run(&entry, "exit_failure");
    assert_eq!(first.status.code(), Some(7), "{first:?}");
    assert!(
        stderr(&first).contains("[resolved-program] reuse key="),
        "{first:?}"
    );
    assert!(
        stderr(&first).contains("[pre-entry] phase=stored_program_load"),
        "{first:?}"
    );
    assert!(
        !stderr(&first).contains("phase=resolve_entry_graph_inclusive"),
        "{first:?}"
    );
    assert!(!stderr(&first).contains("phase=closure_"), "{first:?}");
    let second = run(&other, "second_failure");
    assert_eq!(second.status.code(), Some(9), "{second:?}");
    assert!(
        stderr(&second).contains("[resolved-program] reuse key=")
            && stderr(&second).contains("before"),
        "{second:?}"
    );
    change_message("after");
    let changed = run(&other, "second_failure");
    assert_eq!(changed.status.code(), Some(9), "{changed:?}");
    assert!(
        stderr(&changed).contains("[resolved-program] miss") && stderr(&changed).contains("after"),
        "{changed:?}"
    );
    let still_warm = run(&entry, "exit_failure");
    assert!(
        stderr(&still_warm).contains("[resolved-program] reuse key="),
        "{still_warm:?}"
    );
    change_message("mixed");
    let mixed = both(&installed);
    assert!(mixed.status.success(), "{mixed:?}");
    assert_eq!(
        stderr(&mixed)
            .matches("[resolved-program] reuse key=")
            .count(),
        1
    );
    assert!(
        stderr(&mixed).contains("readbacks after writes=2"),
        "{mixed:?}"
    );
    assert_eq!(keys(&mixed)[0], keys(&warm)[0]);
    assert_ne!(keys(&mixed)[1], keys(&warm)[1]);
    change_message("reverse");
    let reverse = prepare(&installed)
        .arg(&other)
        .arg("second_failure")
        .arg(&entry)
        .arg("exit_failure")
        .output()
        .unwrap();
    assert!(reverse.status.success(), "{reverse:?}");
    assert!(
        stderr(&reverse).contains("readbacks after writes=1"),
        "{reverse:?}"
    );
    assert_eq!(keys(&reverse)[1], keys(&warm)[0]);
    std::fs::remove_dir_all(root).unwrap();
}

#[test]
fn a_selected_release_reuses_its_prepared_program_and_refuses_damaged_bytes() {
    use std::fs;
    use std::os::unix::fs::{symlink, DirBuilderExt};

    // A delivered pair lives outside the checkout and has neither .git nor Cargo.toml.
    let base = std::env::temp_dir().join(format!(
        "gunbc-selected-release-{}-{}",
        std::process::id(),
        FIXTURE_ID.fetch_add(1, Ordering::Relaxed)
    ));
    fs::DirBuilder::new().mode(0o700).create(&base).unwrap();
    let release = base.join("release");
    let current = base.join("current");
    let source = release.join("source");
    let store = release.join("resolved-programs");
    fs::create_dir_all(source.join("dag/test")).unwrap();
    fs::create_dir_all(source.join("src/v2")).unwrap();
    fs::create_dir(&store).unwrap();
    fs::copy(env!("CARGO_BIN_EXE_gunbc"), release.join("gunbc")).unwrap();
    let entry = "dag/test/health.dag";
    fs::write(
        source.join(entry),
        "module test.health\ntype ProcessExit = ExitSuccess | ExitFailure { code: Int, reason: String }\n\
         fn health() -> ProcessExit { ExitSuccess }\n",
    )
    .unwrap();
    let invoke = |dir: &Path, operation: &[&str], arguments: &[&str]| {
        Command::new(dir.join("gunbc"))
            .current_dir(dir.join("source"))
            .env_remove("GUNBC_WORKSPACE_ROOT")
            .args(operation)
            .args(["--source-root", "dag", "--source-root", "src/v2"])
            .args(arguments)
            .output()
            .unwrap()
    };
    let prepare = || {
        invoke(
            &release,
            &["stage0", "prepare-programs"],
            &[entry, "health"],
        )
    };
    let prepared = prepare();
    assert!(prepared.status.success(), "{prepared:?}");
    symlink(&release, &current).unwrap();
    let run = invoke(
        &current,
        &["run"],
        &["--entry", entry, "--function", "health"],
    );
    assert!(run.status.success(), "{run:?}");
    assert!(String::from_utf8_lossy(&run.stderr).contains("resolve 0 modules, typing 0 functions"));

    let mut programs = fs::read_dir(store.join("v2/programs")).unwrap();
    let record = programs.next().unwrap().unwrap().path();
    assert!(programs.next().is_none());
    fs::write(&record, b"damaged").unwrap();
    let refused = prepare();
    assert!(!refused.status.success(), "{refused:?}");
    assert!(String::from_utf8_lossy(&refused.stderr).contains("refusing the stored entry"));
    assert_eq!(fs::read(record).unwrap(), b"damaged");
    fs::remove_dir_all(base).unwrap();
}
