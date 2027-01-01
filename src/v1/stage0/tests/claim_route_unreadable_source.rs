// AN UNREADABLE CLAIM SOURCE IS NO OBSERVATION, AND THE ROUTE NAMES THE FILE.
//
// `gunbc test //test/claim/x:c` used to read a header-less claim file as "the pattern selected no
// discovered claim" (the index silently dropped it) and a header-bearing unparseable one as exit 1
// (`module index refused`, process exit). Both are refusals located at the file; `run_claims`
// returns them as `Err`, which `target_invocation_host` terminates `SubjectUnreached` (exit 2).
//
// THE CONTROL IS THE POINT OF THE THIRD TEST: the same scratch root with a healthy claim must
// still select and HOLD it, so a refusal that fires on everything cannot pass the two REDs.
// The scratch root is added beside the real witness roots because discovery resolves the floor's
// own authority module from them.

mod claim;
use claim::{create_package, held_count, in_workspace, run_members};
use std::path::{Path, PathBuf};
use v1_compiler::cli_run::target_invocation_host::{
    test_verb, InvocationOutcome, TestInvocationOptions,
};
use v1_compiler::cli_run::{create_private_probe_root, workspace_root, PrivateProbeRoot};
use v1_compiler::gunbc_invocation_termination::InvocationTermination;

fn observe_exact(label: &str, receipt: &Path) -> InvocationOutcome {
    in_workspace(Some(receipt), || {
        test_verb(&TestInvocationOptions {
            operands: vec![label.to_owned()],
            ..Default::default()
        })
    })
}

fn scratch_claim_root(file: &str, body: &str) -> PrivateProbeRoot {
    // The resolver only accepts paths in this workspace.
    let dir = create_private_probe_root(&workspace_root().join("target")).unwrap();
    let source = dir.join("test/claim").join(file);
    std::fs::create_dir_all(source.parent().unwrap()).expect("scratch claim dir");
    std::fs::write(source, body).expect("scratch claim source");
    dir
}

fn route(scratch: PrivateProbeRoot) -> Result<usize, String> {
    let exact = "test.claim.zz_scratch";
    run_members(exact, false, &|m| m == exact, Some(&scratch), None).map(|v| held_count(&v))
}

fn mixed_package_route(with_headerless: bool) -> Result<usize, String> {
    let root = scratch_claim_root(
        "zz_mixed/ok.dag",
        "module test.claim.zz_mixed.ok\n\ntest fn zz_claim() -> Bool {\n  true\n}\n",
    );
    if with_headerless {
        std::fs::write(
            root.join("test/claim/zz_mixed/broken.dag"),
            "test fn zz_broken() -> Bool {\n  true\n}\n",
        )
        .expect("header-less sibling");
    }
    let package = "test.claim.zz_mixed";
    run_members(
        package,
        true,
        &|m| m.starts_with(package),
        Some(&root),
        None,
    )
    .map(|v| held_count(&v))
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
    let root = scratch_claim_root("ok.dag", "module test.claim.zz_ok\n");
    let dir = root.join("test/claim/zz_dir.dag");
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
    let root = scratch_claim_root("ok.dag", "module test.claim.zz_ok\n");
    let link = root.join("test/claim/zz_dangling.dag");
    std::os::unix::fs::symlink("/nonexistent/zz_target.dag", &link).expect("dangling symlink");
    let err = route(root).expect_err("an unreadable claim source must refuse, not panic");
    assert!(err.contains("zz_dangling.dag"), "must name the file: {err}");
}

#[test]
fn two_claim_sources_declaring_one_module_refuse_naming_both_paths() {
    let root = scratch_claim_root("a.dag", "module test.claim.zz_dup\n");
    let second = root.join("test/claim/b.dag");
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
    use std::{collections::BTreeSet, fs};

    use std::io::Write;
    struct Fixture(PathBuf, bool);
    impl Drop for Fixture {
        fn drop(&mut self) {
            if self.1 {
                let _ = fs::remove_file(self.0.with_extension("dag"));
            }
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let (dir, module) = create_package("manual", "zz_claim_reads");
    let mut fixture = Fixture(dir, false);
    let relative = format!("dag/{}", module.replace('.', "/"));
    let label = format!("//{}/chosen:selected_claim", module.replace('.', "/"));
    fs::write(
        fixture.0.join("support.dag"),
        format!("module {module}.support\n\nfn holds() -> Bool {{ true }}\n"),
    )
    .expect("claim dependency");
    let write_chosen = |data: &str| {
        fs::write(
            fixture.0.join("chosen.dag"),
            format!("module {module}.chosen\n\n{data}test fn selected_claim() -> Bool {{ {module}.support.holds() }}\n"),
        ).expect("selected claim");
    };
    write_chosen("");

    let observe = |receipt_name: &str| -> BTreeSet<String> {
        let receipt = fixture.0.join(receipt_name);
        let outcome = observe_exact(&label, &receipt);
        // THE ROUTE'S OWN TWO OBSERVABLES. The per-claim lines a child printed are folded from the
        // judged members inside the host (`claim_route_fold`) and written to stdout; they are not part
        // of what the route returns. The operand the route renders back IS this exact label, so "this
        // label selected one claim, it held, and nothing came back unobserved" is the same claim as the
        // child's single `<label> HELD ` line, and states one more thing the child's lines left to the
        // exit code.
        assert_eq!(
            outcome.termination,
            InvocationTermination::InvocationObservationHeld,
            "{}",
            outcome.message
        );
        assert!(
            outcome.message.contains(&label)
                && outcome
                    .message
                    .contains("1 claim(s): 1 held, 0 did not hold, 0 unobserved"),
            "{}",
            outcome.message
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
        fixture.0.join("unrelated.dag"),
        format!("module {module}.unrelated\n\nfn broken(\n"),
    )
    .expect("unrelated source");
    let after = observe("after.reads");
    assert_eq!(before, after);
    assert!(after.contains(&format!("file {relative}/chosen.dag")));
    assert!(after.contains(&format!("file {relative}/support.dag")));
    let policy = "file src/v2/workflow/floor_discovery_source_authority.dag";
    assert!(!after.contains(policy));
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
    let mut file = fs::File::create_new(fixture.0.with_extension("dag")).expect("new ancestor");
    fixture.1 = true;
    writeln!(
        file,
        "module {module}\n\nfn ancestor_value() -> Int {{ 7 }}"
    )
    .expect("eligible ancestor");
    drop(file);
    let with_ancestor = observe("with_ancestor.reads");
    assert!(with_ancestor.contains(&format!("file {relative}.dag")));
    assert!(!with_ancestor.contains(&format!("probe {relative}.dag")));
    assert!(!with_ancestor.contains(policy));

    // A data declaration requires source policy even when the test body stays the same.
    write_chosen("data enabled: Bool = true\n\n");
    assert!(observe("with_data.reads").contains(policy));
}

#[cfg(unix)]
#[test]
fn an_exact_linked_module_records_its_referent_and_locates_a_dangling_link() {
    use std::{fs, os::unix::fs::symlink};
    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let (path, module) = create_package("manual", "zz_claim_link");
    let fixture = Fixture(path);
    let dir = format!("dag/{}", module.replace('.', "/"));
    symlink("alias", fixture.0.join("chosen.dag")).expect("module link");
    symlink("bytes", fixture.0.join("alias")).expect("dangling link");
    let label = format!("//{}/chosen:chosen", dir.strip_prefix("dag/").unwrap());
    let invoke = |receipt: &str| observe_exact(&label, &fixture.0.join(receipt));

    let missing = invoke("missing.reads");
    let rendered = missing.message.clone();
    // THE SAME REFUSAL THE WIRE RENDERS AS EXIT 2, asserted at the route: `SubjectUnreached` is the
    // termination `cli_wire_invocation_contract` maps to 2, and the map itself is
    // `gunbc.invocation_termination`'s since #18507. The sentence under test is byte-identical.
    assert_eq!(
        missing.termination,
        InvocationTermination::InvocationSubjectUnreached,
        "{rendered}"
    );
    assert!(
        rendered.contains("failed to read layout module")
            && rendered.contains(&format!("{dir}/chosen.dag")),
        "{rendered}"
    );

    fs::write(
        fixture.0.join("bytes"),
        format!(
            "module {}.chosen\n\ntest fn chosen() -> Bool {{ true }}\n",
            module
        ),
    )
    .expect("source bytes");
    let held = invoke("held.reads");
    assert_eq!(
        held.termination,
        InvocationTermination::InvocationObservationHeld,
        "{}",
        held.message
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
    use std::{fs, os::unix::fs::symlink};
    struct Fixture(PathBuf);
    impl Drop for Fixture {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.0);
        }
    }
    let (dir, module) = create_package("claim", "zz_claim_members");
    let fixture = Fixture(dir);
    let workspace = workspace_root();
    let linked = create_private_probe_root(&workspace.join("target")).unwrap();
    let target = linked.strip_prefix(&workspace).unwrap().to_string_lossy();
    symlink(linked.path(), fixture.0.join("members")).unwrap();
    fs::write(
        fixture.0.join("first.dag"),
        format!("module {module}.first\n\ntest fn first() -> Bool {{ true }}\n"),
    )
    .unwrap();
    // Test the members that the route would render, including their function names and outcomes.
    let run = |receipt_name: &str| -> (Vec<(String, String, bool)>, String) {
        let receipt = linked.join(receipt_name);
        let members = run_members(
            &module,
            true,
            &|m| m.starts_with(&module),
            None,
            Some(&receipt),
        )
        .expect("the recursive selection must be judged");
        (
            members
                .iter()
                .map(|m| (m.module_path.clone(), m.function.clone(), claim::held(m)))
                .collect(),
            fs::read_to_string(receipt).unwrap(),
        )
    };
    let first = (format!("{module}.first"), "first".to_string(), true);
    let (initial, reads) = run("initial.reads");
    assert_eq!(initial, vec![first.clone()], "{initial:?}");
    assert!(reads.lines().any(|row| row == format!("dir {target}")));

    fs::write(
        linked.join("second.dag"),
        format!("module {module}.members.second\n\ntest fn second() -> Bool {{ true }}\n"),
    )
    .unwrap();
    let (extended, _) = run("extended.reads");
    let second = (
        format!("{module}.members.second"),
        "second".to_string(),
        true,
    );
    assert_eq!(extended, vec![first, second], "{extended:?}");
}
