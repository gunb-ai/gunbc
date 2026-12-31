//! Both integration suites exercise the same claim route and the same governed layout.

use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use v1_compiler::cli_run::{
    run_claims, witness_layer_roots, workspace_root, ClaimMemberOutcome, ClaimOutcome,
    ClaimRouteMember, ClaimSelectionScope, DemandAcquisition,
};
use v1_compiler::v1_interpreter::ExecutionMode;

/// Layout lookup requires a module identifier under the actual governed root.
pub fn create_package(namespace: &str, stem: &str) -> (PathBuf, String) {
    static NEXT: AtomicUsize = AtomicUsize::new(0);
    let parent = workspace_root().join("dag/test").join(namespace);
    for _ in 0..64 {
        let id = NEXT.fetch_add(1, Ordering::Relaxed);
        let name = format!("{stem}_{}_{id}", std::process::id());
        let dir = parent.join(&name);
        match fs::create_dir(&dir) {
            Ok(()) => {
                return (dir, format!("test.{namespace}.{name}"));
            }
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
            Err(e) => panic!("fixture package {}: {e}", dir.display()),
        }
    }
    panic!("no unclaimed fixture package under {}", parent.display());
}

/// Even an acquisition without its own receipt can write into another test's read set.
/// Enter the workspace as the CLI does, with one directory for the whole process.
pub fn in_workspace<T>(receipt: Option<&Path>, f: impl FnOnce() -> T) -> T {
    static READ_SET_LOCK: Mutex<()> = Mutex::new(());
    const KEY: &str = "GUNBC_READ_SET_OUT";
    struct Restore(Option<std::ffi::OsString>);
    impl Drop for Restore {
        fn drop(&mut self) {
            match &self.0 {
                Some(value) => std::env::set_var(KEY, value),
                None => std::env::remove_var(KEY),
            }
        }
    }
    let _serial = READ_SET_LOCK.lock().unwrap_or_else(|p| p.into_inner());
    std::env::set_current_dir(workspace_root()).expect("enter workspace");
    let _restore = Restore(std::env::var_os(KEY));
    match receipt {
        Some(path) => std::env::set_var(KEY, path),
        None => std::env::remove_var(KEY),
    }
    f()
}

pub fn run_members(
    package: &str,
    beneath: bool,
    selected: &dyn Fn(&str) -> bool,
    scratch: Option<&Path>,
    receipt: Option<&Path>,
) -> Result<Vec<ClaimRouteMember>, String> {
    in_workspace(receipt, || {
        let mut roots = witness_layer_roots();
        if let Some(dir) = scratch {
            roots.insert(0, dir.to_string_lossy().into_owned());
        }
        run_claims(
            &DemandAcquisition::for_claims(&roots)?,
            &[ClaimSelectionScope {
                module_segments: package.split('.').map(str::to_owned).collect(),
                beneath,
            }],
            selected,
            &|_, _| true,
            ExecutionMode::Hermetic,
            None,
            None,
        )
    })
}

pub fn held(member: &ClaimRouteMember) -> bool {
    matches!(
        member.outcome,
        ClaimMemberOutcome::Evaluated(ClaimOutcome::Pass)
    )
}

pub fn held_count(members: &[ClaimRouteMember]) -> usize {
    members.iter().filter(|m| held(m)).count()
}
