use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::atomic::{AtomicUsize, Ordering};

// Preserve the final newline in a source blob and the NUL ending a path listing.
pub fn stdout(root: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .current_dir(root)
        // Pin the repository even if invoked by a Git hook. A detached
        // maintenance process could outlive a short-lived fixture.
        .env("GIT_DIR", ".git")
        .env("GIT_WORK_TREE", ".")
        .env_remove("GIT_COMMON_DIR")
        .env_remove("GIT_INDEX_FILE")
        .env_remove("GIT_OBJECT_DIRECTORY")
        .args(["-c", "maintenance.auto=false", "-c", "gc.auto=0"])
        .args(args)
        .output()
        .expect("run git");
    assert!(
        out.status.success(),
        "git {args:?} in {} failed: {}",
        root.display(),
        String::from_utf8_lossy(&out.stderr)
    );
    String::from_utf8(out.stdout).expect("UTF-8 git output")
}

pub struct Tree {
    root: PathBuf,
}

impl Drop for Tree {
    fn drop(&mut self) {
        if let Err(e) = fs::remove_dir_all(&self.root) {
            assert!(
                std::thread::panicking(),
                "removing {} failed: {e}",
                self.root.display()
            );
        }
    }
}

impl Tree {
    pub fn root(&self) -> &Path {
        &self.root
    }

    pub(super) fn new_in(parent: &Path) -> Self {
        static NEXT: AtomicUsize = AtomicUsize::new(0);
        fs::create_dir_all(parent).unwrap();
        loop {
            let root = parent.join(format!(
                "gunbc-revision-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&root) {
                Ok(()) => return Self { root },
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("creating {} failed: {e}", root.display()),
            }
        }
    }

    pub fn repository() -> Self {
        let repo = Self::new_in(&std::env::temp_dir());
        stdout(repo.root(), &["init", "--quiet"]);
        stdout(
            repo.root(),
            &["config", "--local", "user.email", "probe@example.invalid"],
        );
        stdout(repo.root(), &["config", "--local", "user.name", "probe"]);
        repo
    }

    pub fn commit(&self, message: &str) -> String {
        stdout(&self.root, &["add", "-A"]);
        stdout(
            &self.root,
            &["commit", "--quiet", "--no-gpg-sign", "-m", message],
        );
        stdout(&self.root, &["rev-parse", "HEAD"]).trim().to_owned()
    }
}
