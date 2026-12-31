//! Both integration suites exercise the same claim route and the same governed layout.

use std::cell::Cell;
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;
use v1_compiler::cli_run::{
    run_claims, witness_layer_roots, workspace_root, ClaimMemberOutcome, ClaimOutcome,
    ClaimRouteMember, ClaimSelectionScope, DemandAcquisition,
};
use v1_compiler::v1_interpreter::ExecutionMode;

pub struct GovernedPackage {
    pub dir: PathBuf,
    pub module: String,
    ancestor: Cell<bool>,
}

impl GovernedPackage {
    /// Layout lookup requires a module identifier under the actual governed root.
    pub fn create(namespace: &str, stem: &str) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        let parent = workspace_root().join("dag/test").join(namespace);
        for _ in 0..64 {
            let id = NEXT.fetch_add(1, Ordering::Relaxed);
            let name = format!("{stem}_{}_{id}", std::process::id());
            let dir = parent.join(&name);
            match fs::create_dir(&dir) {
                Ok(()) => {
                    return Self {
                        dir,
                        module: format!("test.{namespace}.{name}"),
                        ancestor: Cell::new(false),
                    }
                }
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("fixture package {}: {e}", dir.display()),
            }
        }
        panic!("no unclaimed fixture package under {}", parent.display());
    }

    pub fn relative(&self) -> String {
        format!("dag/{}", self.module.replace('.', "/"))
    }

    pub fn write(&self, file: &str, body: &str) {
        fs::write(self.dir.join(file), body).expect("fixture claim source");
    }

    /// A package's ancestor sits beside its directory. Own it only after exclusive creation.
    pub fn write_ancestor(&self, body: &str) {
        let mut file = fs::File::create_new(self.dir.with_extension("dag")).expect("new ancestor");
        self.ancestor.set(true);
        file.write_all(body.as_bytes())
            .expect("fixture ancestor source");
    }
}

impl Drop for GovernedPackage {
    fn drop(&mut self) {
        if self.ancestor.get() {
            let _ = fs::remove_file(self.dir.with_extension("dag"));
        }
        let _ = fs::remove_dir_all(&self.dir);
    }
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
