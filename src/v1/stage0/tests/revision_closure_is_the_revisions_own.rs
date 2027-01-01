//! Ask two commits in one repository for the files that supplied their own
//! parse environments. The working tree can only agree with one of them.

mod revision;

use revision::{Tree, SYNTAX};
use std::fs;
use std::path::Path;

const MEMBER: &str = "dag/zz_closure_probe/member.dag";
const IMPORT: &str = "import zz_closure_probe.member { zz_closure_probe_marker }\n";

fn write_member(repo: &Tree, value: &str) {
    let member = repo.root().join(MEMBER);
    fs::create_dir_all(member.parent().unwrap()).unwrap();
    fs::write(
        member,
        format!("module zz_closure_probe.member\n\ndata zz_closure_probe_marker: Int = {value}\n"),
    )
    .unwrap();
}

fn add_import(repo: &Tree) {
    let entry = repo.root().join(SYNTAX);
    let source = fs::read_to_string(&entry).unwrap();
    let (header, rest) = source.split_once('\n').unwrap();
    fs::write(entry, format!("{header}\n{IMPORT}{rest}")).unwrap();
}

fn includes_member(repo: &Tree, revision: &str) -> bool {
    let (_, sources) = repo.environment_at(revision).unwrap();
    sources.contains(Path::new(MEMBER))
}

#[test]
fn the_environment_follows_a_qualified_reference_but_ignores_quoted_text() {
    let repo = Tree::fixture();
    write_member(&repo, "1");
    let entry = repo.root().join(SYNTAX);
    let source = fs::read_to_string(&entry).unwrap();
    let name = "zz_closure_probe.member.zz_closure_probe_marker";
    fs::write(
        &entry,
        format!("{source}\nfn probe() -> String {{ \"{name}\" }}\n"),
    )
    .unwrap();
    let quoted = repo.commit("quoted");
    fs::write(
        &entry,
        format!("{source}\nfn probe() -> Int {{ {name} }}\n"),
    )
    .unwrap();
    let referenced = repo.commit("qualified");
    assert!(!includes_member(&repo, &quoted));
    assert!(includes_member(&repo, &referenced));
}

#[test]
fn a_member_the_head_adds_is_not_demanded_of_the_base() {
    let repo = Tree::fixture();
    let base = repo.commit("base");
    write_member(&repo, "1");
    add_import(&repo);
    let head = repo.commit("head adds a closure member");
    assert!(!includes_member(&repo, &base));
    assert!(includes_member(&repo, &head));
}

#[test]
fn a_member_only_the_base_has_is_read_from_the_base() {
    let repo = Tree::fixture();
    write_member(&repo, "1");
    add_import(&repo);
    let base = repo.commit("base imports a closure member");
    fs::remove_file(repo.root().join(MEMBER)).unwrap();
    let entry = repo.root().join(SYNTAX);
    let source = fs::read_to_string(&entry).unwrap();
    fs::write(entry, source.replacen(IMPORT, "", 1)).unwrap();
    let head = repo.commit("head drops it");
    assert!(includes_member(&repo, &base));
    assert!(!includes_member(&repo, &head));
}

#[test]
fn an_import_no_file_declares_refuses_with_the_missing_module() {
    let repo = Tree::fixture();
    add_import(&repo);
    let broken = repo.commit("environment imports a module no file declares");
    let Err(cause) = repo.environment_at(&broken) else {
        panic!("an environment with a missing import loaded");
    };
    for expected in [
        &broken,
        SYNTAX,
        "unresolved import",
        "zz_closure_probe.member",
    ] {
        assert!(cause.contains(expected), "{cause}");
    }
}

#[test]
fn an_unrelated_malformed_body_only_refuses_when_the_environment_reaches_it() {
    let repo = Tree::fixture();
    write_member(&repo, "(");
    let unrelated = repo.commit("broken source outside the environment");
    add_import(&repo);
    let reached = repo.commit("the environment now imports the broken source");
    assert!(!includes_member(&repo, &unrelated));
    let Err(error) = repo.environment_at(&reached) else {
        panic!("the imported malformed body was accepted");
    };
    assert!(
        error.contains(&reached) && error.contains(MEMBER),
        "{error}"
    );
}
