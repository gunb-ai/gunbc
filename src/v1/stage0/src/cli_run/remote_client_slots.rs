//! Local admission for the remote-build client (`gunbc remote compile|test`).
//!
//! WHY. The remote client resolves and evaluates its own program on the session host before it
//! dispatches anything (~2.5-3 GB RSS), and then holds that memory for the whole capacity wait
//! (up to the re-attach window, ~2 h) while the serving roster is full. With ~4 serving seats and
//! agents fanning out 7-9 clients per worktree, 30-47 waiting clients held ~80 GB on srv2 on
//! 2026-12-20 and wedged it. The wait itself is the design (gunbc.compute.remote_build_client,
//! the interim queue); what this module bounds is how many clients may be *loaded* at once.
//!
//! WHAT. Before any resolve, load or snapshot, a client takes two kernel `flock` slots:
//! one of `GUNBC_REMOTE_CLIENT_WORKTREE_SLOTS` (default 2) for its worktree, then one of
//! `GUNBC_REMOTE_CLIENT_SLOTS` (default 6) for the slot directory. A client that cannot take
//! both waits here -- a few MB, polling -- and says so on one line. The locks live on open file
//! descriptors (close-on-exec), so they are released by the kernel when the process ends, however
//! it ends; there are no pid files to go stale.
//!
//! WHERE. The slot directory is `<git common dir>/gunbc-remote-client-slots`: every worktree of
//! one clone shares it, and on the session hosts the clone's `.git` is bind-mounted at the same
//! path into every session container, so the cap is host-wide across the host's tmux agents and
//! its containers alike. `GUNBC_REMOTE_CLIENT_SLOT_DIR` overrides it.
//!
//! NOT A FALLBACK. Admission only delays the client; it never runs anything here instead, and a
//! malformed cap refuses (exit 2) rather than silently running uncapped.

use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::time::{Duration, Instant};

pub(crate) const HOST_SLOTS_ENV: &str = "GUNBC_REMOTE_CLIENT_SLOTS";
pub(crate) const WORKTREE_SLOTS_ENV: &str = "GUNBC_REMOTE_CLIENT_WORKTREE_SLOTS";
pub(crate) const SLOT_DIR_ENV: &str = "GUNBC_REMOTE_CLIENT_SLOT_DIR";
pub(crate) const DEFAULT_HOST_SLOTS: usize = 6;
pub(crate) const DEFAULT_WORKTREE_SLOTS: usize = 2;
const SLOT_DIR_NAME: &str = "gunbc-remote-client-slots";
const POLL: Duration = Duration::from_secs(2);
const REPORT_EVERY: Duration = Duration::from_secs(60);

/// The two held slots. Dropping it (or the process ending) releases both.
#[derive(Debug)]
pub(crate) struct ClientSlots {
    _worktree: File,
    _host: File,
    _waiting: Option<File>,
}

/// A cap read from the environment: absent or empty means the default.
pub(crate) fn read_cap(
    env: &dyn Fn(&str) -> Option<String>,
    name: &str,
    default: usize,
) -> Result<usize, String> {
    match env(name).map(|v| v.trim().to_string()) {
        None => Ok(default),
        Some(v) if v.is_empty() => Ok(default),
        Some(v) => match v.parse::<usize>() {
            Ok(n) if n >= 1 => Ok(n),
            _ => Err(format!(
                "{name}={v:?} is not a whole number of slots >= 1 (unset it for the default {default})"
            )),
        },
    }
}

/// Whether this process is exempt: a served/deployed unit (`GUNBC_WORKSPACE_ROOT`) or CI
/// (`GITHUB_ACTIONS=true`) -- the same exemptions `gunbc test`'s route reads.
pub(crate) fn exempt(env: &dyn Fn(&str) -> Option<String>) -> bool {
    env("GUNBC_WORKSPACE_ROOT").is_some_and(|v| !v.trim().is_empty())
        || env("GITHUB_ACTIONS").as_deref() == Some("true")
}

/// FNV-1a over the worktree path: a stable, filesystem-safe key for its slot files.
fn worktree_key(worktree: &Path) -> String {
    let mut h: u64 = 0xcbf2_9ce4_8422_2325;
    for b in worktree.as_os_str().as_encoded_bytes() {
        h ^= u64::from(*b);
        h = h.wrapping_mul(0x0100_0000_01b3);
    }
    format!("{h:016x}")
}

fn open_lock(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
}

/// Take the first free slot among `<prefix>-0..cap` in `dir`, or `None` if all are held.
fn try_take(dir: &Path, prefix: &str, cap: usize) -> std::io::Result<Option<File>> {
    for i in 0..cap {
        let f = open_lock(&dir.join(format!("{prefix}-{i}.lock")))?;
        match f.try_lock() {
            Ok(()) => return Ok(Some(f)),
            Err(std::fs::TryLockError::WouldBlock) => continue,
            Err(std::fs::TryLockError::Error(e)) => return Err(e),
        }
    }
    Ok(None)
}

/// How many of `<prefix>-0..cap` are held right now (probe: lock then release).
fn held(dir: &Path, prefix: &str, cap: usize) -> usize {
    (0..cap)
        .filter(|i| {
            let Ok(f) = open_lock(&dir.join(format!("{prefix}-{i}.lock"))) else {
                return false;
            };
            match f.try_lock() {
                Ok(()) => {
                    let _ = f.unlock();
                    false
                }
                Err(_) => true,
            }
        })
        .count()
}

/// Waiting clients other than this one: `wait-*.lock` files whose lock is held. A file whose
/// holder is gone is unlocked, and is removed here.
fn waiting_others(dir: &Path, mine: Option<&Path>) -> usize {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return 0;
    };
    let mut n = 0;
    for e in entries.flatten() {
        let p = e.path();
        let is_wait = p
            .file_name()
            .and_then(|s| s.to_str())
            .is_some_and(|s| s.starts_with("wait-") && s.ends_with(".lock"));
        if !is_wait || Some(p.as_path()) == mine {
            continue;
        }
        let Ok(f) = OpenOptions::new().write(true).open(&p) else {
            continue;
        };
        match f.try_lock() {
            Ok(()) => {
                let _ = std::fs::remove_file(&p);
            }
            Err(_) => n += 1,
        }
    }
    n
}

/// The slot directory for a client run from `worktree`.
pub(crate) fn slot_dir(env: &dyn Fn(&str) -> Option<String>, worktree: &Path) -> PathBuf {
    if let Some(d) = env(SLOT_DIR_ENV).filter(|v| !v.trim().is_empty()) {
        return PathBuf::from(d);
    }
    let common = std::process::Command::new("git")
        .args(["rev-parse", "--path-format=absolute", "--git-common-dir"])
        .current_dir(worktree)
        .stderr(std::process::Stdio::null())
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .filter(|s| !s.is_empty());
    match common {
        Some(c) => PathBuf::from(c).join(SLOT_DIR_NAME),
        None => env("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(std::env::temp_dir)
            .join(".cache")
            .join(SLOT_DIR_NAME),
    }
}

/// Block until this client holds a worktree slot and a host slot in `dir`.
pub(crate) fn acquire(
    dir: &Path,
    worktree: &Path,
    host_cap: usize,
    worktree_cap: usize,
    verb: &str,
    mut report: impl FnMut(&str),
) -> std::io::Result<ClientSlots> {
    std::fs::create_dir_all(dir)?;
    let wt_prefix = format!("worktree-{}", worktree_key(worktree));
    let started = Instant::now();
    let mut waiting: Option<(PathBuf, File)> = None;
    let mut last_report: Option<(Instant, String)> = None;
    let mut wt_slot: Option<File> = None;
    loop {
        if wt_slot.is_none() {
            wt_slot = try_take(dir, &wt_prefix, worktree_cap)?;
        }
        if let Some(worktree_slot) = wt_slot.take() {
            match try_take(dir, "host", host_cap)? {
                Some(host) => {
                    if last_report.is_some() {
                        report(&format!(
                            "{verb}: local client slot taken after {} s; dispatching",
                            started.elapsed().as_secs()
                        ));
                    }
                    if let Some((p, _)) = &waiting {
                        let _ = std::fs::remove_file(p);
                    }
                    return Ok(ClientSlots {
                        _worktree: worktree_slot,
                        _host: host,
                        _waiting: waiting.map(|(_, f)| f),
                    });
                }
                None => wt_slot = Some(worktree_slot),
            }
        }
        if waiting.is_none() {
            let nanos = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map(|d| d.as_nanos())
                .unwrap_or(0);
            let p = dir.join(format!("wait-{}-{nanos}.lock", std::process::id()));
            let f = open_lock(&p)?;
            let _ = f.try_lock();
            waiting = Some((p, f));
        }
        let line = if wt_slot.is_none() {
            format!(
                "{verb}: waiting for a local client slot: this worktree already has {}/{worktree_cap} remote clients loaded ({WORKTREE_SLOTS_ENV}); nothing is compiled or sent until one ends",
                held(dir, &wt_prefix, worktree_cap)
            )
        } else {
            format!(
                "{verb}: waiting for a local client slot: {}/{host_cap} remote clients loaded on this host ({HOST_SLOTS_ENV}), {} others waiting; nothing is compiled or sent until one ends",
                held(dir, "host", host_cap),
                waiting_others(dir, waiting.as_ref().map(|(p, _)| p.as_path()))
            )
        };
        let due = match &last_report {
            None => true,
            Some((at, prev)) => at.elapsed() >= REPORT_EVERY && *prev != line,
        };
        if due {
            report(&line);
            last_report = Some((Instant::now(), line));
        }
        std::thread::sleep(POLL);
    }
}

/// The admission the remote client's launcher calls before it loads anything. Returns the held
/// slots (keep them alive for the process), `Ok(None)` when exempt, or the refusal text.
pub(crate) fn admit_remote_client(verb: &str) -> Result<Option<ClientSlots>, String> {
    let env = |name: &str| std::env::var(name).ok();
    if exempt(&env) {
        return Ok(None);
    }
    let host_cap = read_cap(&env, HOST_SLOTS_ENV, DEFAULT_HOST_SLOTS)?;
    let worktree_cap = read_cap(&env, WORKTREE_SLOTS_ENV, DEFAULT_WORKTREE_SLOTS)?;
    let worktree = std::env::current_dir()
        .map_err(|e| format!("cannot read the working directory to key its client slot: {e}"))?;
    let worktree = worktree.canonicalize().unwrap_or(worktree);
    let dir = slot_dir(&env, &worktree);
    acquire(&dir, &worktree, host_cap, worktree_cap, verb, |l| {
        eprintln!("{l}")
    })
    .map(Some)
    .map_err(|e| {
        format!(
            "cannot take a local client slot in {}: {e} (set {SLOT_DIR_ENV} to a writable directory)",
            dir.display()
        )
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::mpsc;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "gunbc-slot-test-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    fn take(dir: &Path, wt: &str, host: usize, per_wt: usize) -> ClientSlots {
        acquire(dir, Path::new(wt), host, per_wt, "t", |_| {}).unwrap()
    }

    /// Run `acquire` on a thread; report whether it completed within `wait`.
    fn admitted_within(
        dir: &Path,
        wt: &str,
        host: usize,
        per_wt: usize,
        wait: Duration,
    ) -> (bool, std::thread::JoinHandle<ClientSlots>) {
        let (tx, rx) = mpsc::channel();
        let (d, w) = (dir.to_path_buf(), wt.to_string());
        let h = std::thread::spawn(move || {
            let s = acquire(&d, Path::new(&w), host, per_wt, "t", |_| {}).unwrap();
            let _ = tx.send(());
            s
        });
        (rx.recv_timeout(wait).is_ok(), h)
    }

    #[test]
    fn the_host_cap_admits_that_many_clients_and_no_more() {
        let d = scratch("host");
        let _a = take(&d, "/w/a", 2, 2);
        let _b = take(&d, "/w/b", 2, 2);
        let (admitted, _h) = admitted_within(&d, "/w/c", 2, 2, Duration::from_millis(500));
        assert!(!admitted, "a third client must wait under a host cap of 2");
        assert_eq!(held(&d, "host", 2), 2);
    }

    #[test]
    fn the_worktree_cap_binds_one_worktree_before_the_host_cap() {
        let d = scratch("wt");
        let _a = take(&d, "/w/a", 6, 2);
        let _b = take(&d, "/w/a", 6, 2);
        let (admitted, _h) = admitted_within(&d, "/w/a", 6, 2, Duration::from_millis(500));
        assert!(!admitted, "a third client from one worktree must wait");
        let (other, _h2) = admitted_within(&d, "/w/b", 6, 2, Duration::from_secs(5));
        assert!(
            other,
            "another worktree is still admitted while host slots are free"
        );
    }

    #[test]
    fn a_released_slot_admits_the_waiting_client() {
        let d = scratch("release");
        let a = take(&d, "/w/a", 1, 2);
        let (admitted, h) = admitted_within(&d, "/w/b", 1, 2, Duration::from_millis(300));
        assert!(!admitted);
        drop(a); // what process exit does: the fd closes and the kernel lock is gone
        let s = h.join().unwrap();
        assert_eq!(held(&d, "host", 1), 1);
        drop(s);
        assert_eq!(held(&d, "host", 1), 0);
    }

    #[test]
    fn a_waiting_marker_whose_holder_is_gone_is_not_counted() {
        let d = scratch("wait");
        std::fs::write(d.join("wait-1-1.lock"), b"").unwrap();
        assert_eq!(waiting_others(&d, None), 0);
        assert!(!d.join("wait-1-1.lock").exists());
        let live = open_lock(&d.join("wait-2-2.lock")).unwrap();
        live.try_lock().unwrap();
        assert_eq!(waiting_others(&d, None), 1);
    }

    #[test]
    fn caps_default_and_refuse_nonsense() {
        let none = |_: &str| None::<String>;
        assert_eq!(read_cap(&none, HOST_SLOTS_ENV, 6), Ok(6));
        let set = |v: &'static str| move |_: &str| Some(v.to_string());
        assert_eq!(read_cap(&set("3"), HOST_SLOTS_ENV, 6), Ok(3));
        assert_eq!(read_cap(&set(" "), HOST_SLOTS_ENV, 6), Ok(6));
        assert!(read_cap(&set("0"), HOST_SLOTS_ENV, 6).is_err());
        assert!(read_cap(&set("lots"), HOST_SLOTS_ENV, 6).is_err());
    }

    #[test]
    fn served_units_and_ci_are_exempt() {
        assert!(exempt(
            &|n: &str| (n == "GUNBC_WORKSPACE_ROOT").then(|| "/w".to_string())
        ));
        assert!(exempt(
            &|n: &str| (n == "GITHUB_ACTIONS").then(|| "true".to_string())
        ));
        assert!(!exempt(&|_: &str| None));
    }
}
