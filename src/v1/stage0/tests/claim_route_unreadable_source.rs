// AN UNREADABLE CLAIM SOURCE IS NO OBSERVATION, AND THE ROUTE NAMES THE FILE.
//
// `gunbc test //test/claim/x:c` used to read a header-less claim file as "the pattern selected no
// discovered claim" (the index silently dropped it) and a header-bearing unparseable one as exit 1
// (`module index refused`, process exit). Both are refusals located at the file; `run_claim_route`
// returns them as `Err`, which `target_invocation_host` terminates `SubjectUnreached` (exit 2).
//
// THE CONTROL IS THE POINT OF THE THIRD TEST: the same scratch root with a healthy claim must
// still select and HOLD it, so a refusal that fires on everything cannot pass the two REDs.
// The scratch root is added beside the real witness roots because discovery resolves the floor's
// own authority module from them.

use std::path::PathBuf;

fn scratch_claim_root(name: &str, file: &str, body: &str) -> String {
    // Under the workspace root: the resolve normalizes every source path to a workspace-relative
    // key and refuses a root outside it, so a system temp dir cannot host the healthy control.
    let dir = v1_compiler::cli_run::workspace_root()
        .join("target")
        .join(format!("gunbc_claim_route_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    let claim_dir: PathBuf = dir.join("test").join("claim");
    let source = claim_dir.join(file);
    std::fs::create_dir_all(source.parent().expect("scratch source dir"))
        .expect("scratch claim dir");
    std::fs::write(source, body).expect("scratch claim source");
    dir.to_string_lossy().into_owned()
}

fn route(scratch: String) -> Result<usize, String> {
    route_selecting(
        scratch,
        v1_compiler::cli_run::ClaimSelectionScope {
            module_segments: vec!["test".into(), "claim".into(), "zz_scratch".into()],
            beneath: false,
        },
        &|module| module == "test.claim.zz_scratch",
    )
}

fn route_selecting(
    scratch: String,
    scope: v1_compiler::cli_run::ClaimSelectionScope,
    module_selected: &dyn Fn(&str) -> bool,
) -> Result<usize, String> {
    // Entry resolution reads workspace-relative paths against the process cwd, which the `gunbc`
    // binary stands at the workspace root and a cargo test stands at the crate. Every test here
    // sets the same directory, so the shared process-global is written with one value.
    std::env::set_current_dir(v1_compiler::cli_run::workspace_root()).expect("enter workspace");
    let mut roots = vec![scratch];
    roots.extend(v1_compiler::cli_run::witness_layer_roots());
    v1_compiler::cli_run::run_claim_route(
        &roots,
        &[scope],
        module_selected,
        &|_, _| true,
        // What an unspelled `gunbc test` asks for: `execution_mode_for`'s Hermetic claim default, and no
        // fixture store. This control is about an unreadable source, not about a mode.
        v1_compiler::v1_interpreter::ExecutionMode::Hermetic,
        None,
        None,
    )
    .map(|members| {
        members
            .iter()
            .filter(|m| {
                matches!(
                    m.outcome,
                    v1_compiler::cli_run::ClaimMemberOutcome::Evaluated(
                        v1_compiler::cli_run::ClaimOutcome::Pass
                    )
                )
            })
            .count()
    })
}

fn mixed_package_route(with_headerless: bool) -> Result<usize, String> {
    let root = scratch_claim_root(
        if with_headerless {
            "mixed"
        } else {
            "mixed_healthy"
        },
        "zz_mixed/ok.dag",
        "module test.claim.zz_mixed.ok\n\ntest fn zz_claim() -> Bool {\n  true\n}\n",
    );
    if with_headerless {
        std::fs::write(
            std::path::Path::new(&root).join("test/claim/zz_mixed/broken.dag"),
            "test fn zz_broken() -> Bool {\n  true\n}\n",
        )
        .expect("header-less sibling");
    }
    route_selecting(
        root,
        v1_compiler::cli_run::ClaimSelectionScope {
            module_segments: vec!["test".into(), "claim".into(), "zz_mixed".into()],
            beneath: true,
        },
        &|module| module.starts_with("test.claim.zz_mixed"),
    )
}

#[test]
fn a_recursive_selection_beside_a_headerless_source_refuses_naming_it() {
    let err = mixed_package_route(true).expect_err(
        "a header-less sibling must refuse, not leave the healthy claim reported alone",
    );
    assert!(
        err.contains("zz_mixed/broken.dag"),
        "must name the file: {err}"
    );
    assert!(
        err.contains("declares no module"),
        "must name the cause: {err}"
    );
}

#[test]
fn a_recursive_selection_of_a_healthy_package_holds() {
    assert_eq!(
        mixed_package_route(false).expect("a healthy package must not refuse"),
        1
    );
}

#[test]
fn a_headerless_claim_source_refuses_naming_the_file() {
    let root = scratch_claim_root(
        "headerless",
        "zz_scratch.dag",
        "test fn zz_claim() -> Bool {\n  true\n}\n",
    );
    let err = route(root).expect_err("a header-less claim source must refuse, not select nothing");
    assert!(err.contains("zz_scratch.dag"), "must name the file: {err}");
    assert!(
        err.contains("declares no module"),
        "must name the cause: {err}"
    );
}

#[test]
fn an_unparseable_claim_source_refuses_naming_the_file() {
    let root = scratch_claim_root(
        "unparseable",
        "zz_scratch.dag",
        "module test.claim.zz_scratch\n\ntest fn zz_claim() -> Bool {\n  true &&\n",
    );
    let err = route(root).expect_err("an unparseable claim source must refuse");
    assert!(err.contains("zz_scratch.dag"), "must name the file: {err}");
    assert!(err.contains("does not parse"), "must name the cause: {err}");
}

#[test]
fn a_healthy_claim_source_is_selected_and_holds() {
    let root = scratch_claim_root(
        "healthy",
        "zz_scratch.dag",
        "module test.claim.zz_scratch\n\ntest fn zz_claim() -> Bool {\n  true\n}\n",
    );
    assert_eq!(route(root).expect("a healthy claim must not refuse"), 1);
}

// THE RUST RENDERER IS PINNED TO THE SAME LITERALS AS THE `.dag` CARRIER. The `.dag` witness
// `a_claim_source_refusal_names_the_file_and_its_cause` asserts these exact strings for
// `gunbc.target_invocation` `claim_source_refusal_rendered`; if either renderer's wording or cause
// set moves alone, one of the two reds.
#[test]
fn the_rust_renderer_matches_the_dag_carrier_for_every_cause() {
    use v1_compiler::cli_run::{claim_source_refusal_rendered as r, ClaimSourceRefusalCause as C};
    assert_eq!(
        r(
            "dag/test/claim/x.dag",
            &C::Unparseable {
                diagnostic: "d".into()
            }
        ),
        "claim source refused: dag/test/claim/x.dag: the file does not parse: d"
    );
    assert_eq!(
        r("dag/test/claim/y.dag", &C::ModuleHeaderAbsent),
        "claim source refused: dag/test/claim/y.dag: a .dag under the claim root declares no module, so no claim label can name it (paths follow names)"
    );
    assert_eq!(
        r("p", &C::Unreadable { reason: "r".into() }),
        "claim source refused: p: unreadable: r"
    );
    assert_eq!(
        r("p", &C::ModuleCollision { other: "q".into() }),
        "claim source refused: p: declares a module also declared by q; one module, one authority (gunbc.design_argument::single_authority), so de-fork or rename one side"
    );
    assert_eq!(
        r("p", &C::DirectoryNamedDag),
        "claim source refused: p: a directory named like a .dag source; a source path is a file"
    );
    assert_eq!(
        r("p", &C::RootUnreadable { reason: "r".into() }),
        "claim source refused: p: unreadable source root: r"
    );
}

#[test]
fn a_directory_named_like_a_dag_source_refuses_naming_the_path() {
    let root = scratch_claim_root("dirdag", "ok.dag", "module test.claim.zz_ok\n");
    let dir = std::path::Path::new(&root).join("test/claim/zz_dir.dag");
    std::fs::create_dir_all(&dir).expect("directory named .dag");
    let err = route(root).expect_err("a directory named x.dag must refuse, not read as green");
    assert!(err.contains("zz_dir.dag"), "must name the path: {err}");
    assert!(
        err.contains("a directory named like a .dag source"),
        "{err}"
    );
}

// A dangling symlink named like a source cannot be read by ANY uid, root included (a mode-000 file
// can, because root bypasses permissions), so this RED discriminates wherever it runs and never
// takes a skip branch.
#[test]
fn an_unreadable_claim_source_refuses_naming_the_file() {
    let root = scratch_claim_root("dangling", "ok.dag", "module test.claim.zz_ok\n");
    let link = std::path::Path::new(&root).join("test/claim/zz_dangling.dag");
    std::os::unix::fs::symlink("/nonexistent/zz_target.dag", &link).expect("dangling symlink");
    let err = route(root).expect_err("an unreadable claim source must refuse, not panic");
    assert!(err.contains("zz_dangling.dag"), "must name the file: {err}");
}

#[test]
fn two_claim_sources_declaring_one_module_refuse_naming_both_paths() {
    let root = scratch_claim_root("collision", "a.dag", "module test.claim.zz_dup\n");
    let second = std::path::Path::new(&root).join("test/claim/b.dag");
    std::fs::write(&second, "module test.claim.zz_dup\n").expect("second declaring file");
    let err = route(root).expect_err("a module-path collision must refuse, not panic");
    assert!(
        err.contains("a.dag") && err.contains("b.dag"),
        "must name both paths: {err}"
    );
    assert!(err.contains("also declared by"), "{err}");
}

/// An exact label outside the claim namespace must first establish that its module exists.
/// Both admission and evaluation owe only their own reads. An undeclared dependency is observable
/// even when it happens to leave the claim green, so compare the complete recorded sets as well.
#[test]
fn unrelated_source_cannot_change_an_exact_claims_dependencies() {
    use std::{collections::BTreeSet, fs, process::Command};

    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
            let _ = fs::remove_file(self.0.with_extension("dag"));
        }
    }

    let workspace = v1_compiler::cli_run::workspace_root();
    let package = format!("zz_claim_reads_{}", std::process::id());
    let relative = format!("dag/test/manual/{package}");
    let dir = workspace.join(&relative);
    fs::create_dir(&dir).expect("unique governed package");
    let fixture = Fixture(dir);
    let module = format!("test.manual.{package}");
    let label = format!("//test/manual/{package}/chosen:selected_claim");
    fs::write(
        fixture.0.join("support.dag"),
        format!("module {module}.support\n\nfn holds() -> Bool {{ true }}\n"),
    )
    .expect("qualified claim dependency");
    fs::write(
        fixture.0.join("chosen.dag"),
        format!(
            "module {module}.chosen\n\ntest fn selected_claim() -> Bool {{ {module}.support.holds() }}\n"
        ),
    )
    .expect("selected claim");

    let observe = |receipt_name: &str| -> BTreeSet<String> {
        let receipt = fixture.0.join(receipt_name);
        let output = Command::new(env!("CARGO_BIN_EXE_gunbc"))
            .current_dir(&workspace)
            .args(["test", &label])
            .env("GUNBC_READ_SET_OUT", &receipt)
            .output()
            .expect("run exact claim");
        let stdout = String::from_utf8_lossy(&output.stdout);
        assert!(
            output.status.success()
                && stdout
                    .lines()
                    .any(|l| l.starts_with(&format!("{label} HELD "))),
            "{stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        fs::read_to_string(receipt)
            .expect("recorded claim reads")
            .lines()
            .map(str::to_owned)
            .collect()
    };
    let before = observe("before.reads");
    let unrelated = format!("{relative}/unrelated.dag");
    fs::write(
        workspace.join(&unrelated),
        format!("module {module}.unrelated\n\nfn broken(\n"),
    )
    .expect("unrelated source");
    let after = observe("after.reads");
    assert_eq!(before, after);
    assert!(after.contains(&format!("file {relative}/chosen.dag")));
    assert!(after.contains(&format!("file {relative}/support.dag")));
    assert!(after.contains("file src/v2/workflow/floor_discovery_source_authority.dag"));
    assert!(
        after.contains(&format!("probe {relative}.dag")),
        "adding an ancestor can change a binding"
    );
    for line in &after {
        let (kind, path) = line.split_once(' ').expect("read-set member");
        assert!(
            path != unrelated && !(kind == "dir" && unrelated.starts_with(&format!("{path}/"))),
            "unrelated source covered by {line}"
        );
    }

    // A newly populated, eligible ancestor must invalidate the previously recorded absence.
    fs::write(
        fixture.0.with_extension("dag"),
        format!("module {module}\n\nfn ancestor_value() -> Int {{ 7 }}\n"),
    )
    .expect("eligible ancestor");
    let with_ancestor = observe("with_ancestor.reads");
    assert!(with_ancestor.contains(&format!("file {relative}.dag")));
    assert!(!with_ancestor.contains(&format!("probe {relative}.dag")));
}

#[cfg(unix)]
#[test]
fn an_exact_linked_module_records_its_referent_and_locates_a_dangling_link() {
    use std::{fs, os::unix::fs::symlink, process::Command};
    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let workspace = v1_compiler::cli_run::workspace_root();
    let name = format!("zz_claim_link_{}", std::process::id());
    let dir = format!("dag/test/manual/{name}");
    fs::create_dir(workspace.join(&dir)).expect("governed fixture directory");
    let fixture = Fixture(workspace.join(&dir));
    symlink("alias", fixture.0.join("chosen.dag")).expect("module link");
    symlink("bytes", fixture.0.join("alias")).expect("dangling link");
    let invoke = |receipt: &str| {
        Command::new(env!("CARGO_BIN_EXE_gunbc"))
            .current_dir(&workspace)
            .args(["test", &format!("//test/manual/{name}/chosen:chosen")])
            .env("GUNBC_READ_SET_OUT", fixture.0.join(receipt))
            .output()
            .expect("run exact label")
    };

    let missing = invoke("missing.reads");
    let rendered = format!(
        "{}{}",
        String::from_utf8_lossy(&missing.stdout),
        String::from_utf8_lossy(&missing.stderr)
    );
    assert_eq!(missing.status.code(), Some(2), "{rendered}");
    assert!(
        rendered.contains("failed to read layout module")
            && rendered.contains(&format!("{dir}/chosen.dag")),
        "{rendered}"
    );

    fs::write(
        fixture.0.join("bytes"),
        format!("module test.manual.{name}.chosen\n\ntest fn chosen() -> Bool {{ true }}\n"),
    )
    .expect("source bytes");
    let held = invoke("held.reads");
    assert!(
        held.status.success(),
        "{}",
        String::from_utf8_lossy(&held.stderr)
    );
    let reads = fs::read_to_string(fixture.0.join("held.reads")).expect("recorded reads");
    for member in ["chosen.dag", "alias", "bytes"] {
        assert!(
            reads
                .lines()
                .any(|row| row == format!("file {dir}/{member}")),
            "missing {member} in {reads}"
        );
    }
}

#[cfg(unix)]
#[test]
fn recursive_selection_records_the_target_of_a_linked_directory() {
    use std::{fs, os::unix::fs::symlink, process::Command};
    struct Fixture(PathBuf, PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
            let _ = fs::remove_dir_all(&self.1);
        }
    }
    let workspace = v1_compiler::cli_run::workspace_root();
    let name = format!("zz_claim_members_{}", std::process::id());
    let target = format!("target/{name}");
    let fixture = Fixture(
        workspace.join("dag/test/claim").join(&name),
        workspace.join(&target),
    );
    fs::create_dir(&fixture.0).unwrap();
    fs::create_dir_all(&fixture.1).unwrap();
    symlink(&fixture.1, fixture.0.join("members")).unwrap();
    fs::write(
        fixture.0.join("first.dag"),
        format!("module test.claim.{name}.first\n\ntest fn first() -> Bool {{ true }}\n"),
    )
    .unwrap();
    let run = |receipt_name: &str| {
        let receipt = fixture.1.join(receipt_name);
        let output = Command::new(env!("CARGO_BIN_EXE_gunbc"))
            .current_dir(&workspace)
            .args(["test", &format!("//test/claim/{name}/...")])
            .env("GUNBC_READ_SET_OUT", &receipt)
            .output()
            .expect("run subtree selection");
        let stdout = String::from_utf8(output.stdout).unwrap();
        assert!(
            output.status.success(),
            "{stdout}\n{}",
            String::from_utf8_lossy(&output.stderr)
        );
        (stdout, fs::read_to_string(receipt).unwrap())
    };
    let (initial, reads) = run("initial.reads");
    let first = format!("//test/claim/{name}/first:first HELD outcome=Pass ");
    assert_eq!(initial.lines().count(), 1, "{initial}");
    assert!(initial.contains(&first), "{initial}");
    assert!(reads.lines().any(|row| row == format!("dir {target}")));

    fs::write(
        fixture.1.join("second.dag"),
        format!("module test.claim.{name}.members.second\n\ntest fn second() -> Bool {{ true }}\n"),
    )
    .unwrap();
    let (extended, _) = run("extended.reads");
    let second = format!("//test/claim/{name}/members/second:second HELD outcome=Pass ");
    assert_eq!(extended.lines().count(), 2, "{extended}");
    assert!(
        extended.contains(&first) && extended.contains(&second),
        "{extended}"
    );
}
