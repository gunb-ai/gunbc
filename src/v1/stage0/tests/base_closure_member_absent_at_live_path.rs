//! A base can declare a module at another path or depend on a module absent
//! from the live checkout. Require the resolved sources to include that file.

mod revision;

use revision::{Tree, SYNTAX};
use std::fs;
use std::path::Path;

#[test]
fn the_base_environment_loads_when_a_live_closure_path_is_absent_at_the_base() {
    let repo = Tree::fixture();
    let original = "dag/extdeps/uri.dag";
    let moved = "dag/extdeps/zz_moved_uri.dag";
    fs::rename(repo.root().join(original), repo.root().join(moved)).unwrap();
    let base = repo.commit("move extdeps.uri without changing its module header");
    fs::rename(repo.root().join(moved), repo.root().join(original)).unwrap();

    let (_, sources) = repo.environment_at(&base).unwrap();
    assert!(sources.contains(Path::new(moved)));
    assert!(!sources.contains(Path::new(original)));
}

#[test]
fn the_base_environment_loads_a_member_the_live_closure_no_longer_has() {
    let repo = Tree::fixture();
    let member = "dag/zz_closure_probe/deleted_member.dag";
    let path = repo.root().join(member);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(
        &path,
        "module zz_closure_probe.deleted_member\n\ndata zz_closure_probe_deleted_marker: Int = 1\n",
    )
    .unwrap();
    let env = repo.root().join(SYNTAX);
    let source = fs::read_to_string(&env).unwrap();
    let (header, rest) = source.split_once('\n').unwrap();
    let import = "import zz_closure_probe.deleted_member { zz_closure_probe_deleted_marker }";
    fs::write(&env, format!("{header}\n{import}\n{rest}")).unwrap();
    let base = repo.commit("base imports the member");
    fs::remove_file(path).unwrap();
    fs::write(env, source).unwrap();

    let (_, sources) = repo.environment_at(&base).unwrap();
    assert!(sources.contains(Path::new(member)));
}
