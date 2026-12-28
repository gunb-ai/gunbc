//! Local admission for the remote-build client (`gunbc remote compile|test`).
//!
//! WHY. The remote client loads its own program on the session host before it dispatches
//! anything, and keeps that memory for the rest of its run, including the whole capacity wait
//! (up to the re-attach window, ~2 h) while the serving roster is full. On 2026-12-20, 30-47
//! loaded clients held ~80 GB on srv2 and wedged it. The wait itself is the design
//! (gunbc.compute.remote_build_client, the interim queue); what this module bounds is the memory
//! the loaded clients hold at once. A fixed count bounded it while every client was ~2.5-3 GB;
//! once the installed client shipped its resolved program a count of 6 held about 4 GB while 28
//! of 38 remote seats sat idle, so the admission is against the resource itself.
//!
//! WHAT. Before any resolve, load or snapshot, a client is charged its footprint against the
//! host's remote-client memory budget, in kernel `flock` units of
//! `REMOTE_CLIENT_MEMORY_UNIT_KIB`. Its footprint follows its load mode (a stored program it
//! loads, or a program it resolves in process), and the budget and a headroom floor are derived
//! from the host's installed memory; every figure is read from
//! `crate::remote_client_admission_generated`, the projection of
//! `gunbc.compute.remote_client_admission`, and the decision too. A client that does not fit
//! waits here -- a few MB, polling -- and says so on one line. Waiters are served in arrival
//! order: on arrival each draws a ticket from a monotonic sequence kept in the unit directory,
//! under the admission lock, and only the oldest live waiter is ever decided -- a younger one waits
//! while any older one does, however much is free -- so the head of the queue is held back by
//! nothing but its own footprint, and an expensive client is never starved by cheap ones. One
//! request loads its program once and is charged once, whatever its operand count, and the charge
//! is held until the request's last operand has finished and released on every way out of it,
//! refusals and errors included; a charge that must grow (a stored program gone since the probe,
//! resolved instead) releases its units and re-registers at its own ticket in one step under the
//! admission lock. A directory or a file the
//! accounting cannot read refuses rather than counting as empty. The locks live on open file descriptors
//! (close-on-exec), so the kernel releases them when the process ends, however it ends; there are
//! no pid files to go stale.
//!
//! WHERE. The unit directory is `<git common dir>/gunbc-remote-client-slots`: every worktree of
//! one clone shares it, and on the session hosts the clone's `.git` is bind-mounted at the same
//! path into every session container, so the budget is host-wide across the host's tmux agents
//! and its containers alike. The containers read the host kernel's `/proc/meminfo`, so every
//! process of the pool derives the same budget. `GUNBC_REMOTE_CLIENT_SLOT_DIR` overrides it.
//!
//! NOT A FALLBACK. Admission only delays the client; it never runs anything here instead. A
//! request larger than the host's whole budget can never be admitted, and under strict arrival
//! order it would hold every waiter behind it for good, so it refuses (exit 2) at once, naming its
//! need and the budget. An unreadable `/proc/meminfo` or a retired count variable refuses (exit 2)
//! rather than running uncapped.

use crate::remote_client_admission_generated::{
    remote_client_admission, remote_client_budget_units, RemoteClientAdmission,
    RemoteClientLoadMode, REMOTE_CLIENT_MEMORY_UNIT_KIB,
};
use std::fs::{File, OpenOptions};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::time::{Duration, Instant};

pub(crate) const SLOT_DIR_ENV: &str = "GUNBC_REMOTE_CLIENT_SLOT_DIR";
const RETIRED_COUNT_ENVS: [&str; 2] = [
    "GUNBC_REMOTE_CLIENT_SLOTS",
    "GUNBC_REMOTE_CLIENT_WORKTREE_SLOTS",
];
const SLOT_DIR_NAME: &str = "gunbc-remote-client-slots";
const UNIT_PREFIX: &str = "mem";
const ADMIT_LOCK: &str = "admit.lock";
const TICKET_SEQ: &str = "ticket.seq";
const POLL: Duration = Duration::from_secs(2);
const REPORT_EVERY: Duration = Duration::from_secs(60);

/// The host's memory as the kernel reports it: what the budget and the headroom are derived from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct HostMemory {
    pub installed_kib: u64,
    pub available_kib: u64,
}

/// `MemTotal` and `MemAvailable` from a `/proc/meminfo` text. Either missing is a refusal, never a
/// guess: the budget cannot be derived without the first, nor the headroom judged without the second.
pub(crate) fn parse_meminfo(text: &str) -> Result<HostMemory, String> {
    let field = |name: &str| {
        text.lines()
            .find_map(|line| line.strip_prefix(name)?.strip_prefix(':'))
            .and_then(|rest| rest.trim().strip_suffix("kB"))
            .and_then(|n| n.trim().parse::<u64>().ok())
            .ok_or_else(|| format!("/proc/meminfo carries no readable {name} in kB"))
    };
    Ok(HostMemory {
        installed_kib: field("MemTotal")?,
        available_kib: field("MemAvailable")?,
    })
}

fn read_host_memory() -> Result<HostMemory, String> {
    let text = std::fs::read_to_string("/proc/meminfo")
        .map_err(|e| format!("/proc/meminfo could not be read: {e}"))?;
    parse_meminfo(&text)
}

/// The memory units one remote request holds for its one loaded program. It is a local of the
/// request ([`run_charged_batch`]), so every way out of the request -- an answer, a refusal or an
/// error -- drops it, and dropping it (or the process ending) releases every unit.
#[derive(Debug, Default)]
pub(crate) struct ClientCharge {
    units: Vec<File>,
    /// The ticket this process drew when it first asked, so a later label that extends the
    /// charge keeps its place.
    ticket: Option<u64>,
}

impl ClientCharge {
    pub(crate) fn units(&self) -> u64 {
        self.units.len() as u64
    }
}

/// Whether this process is exempt: a served/deployed unit (`GUNBC_WORKSPACE_ROOT`) or CI
/// (`GITHUB_ACTIONS=true`) -- the same exemptions `gunbc test`'s route reads.
pub(crate) fn exempt(env: &dyn Fn(&str) -> Option<String>) -> bool {
    env("GUNBC_WORKSPACE_ROOT").is_some_and(|v| !v.trim().is_empty())
        || env("GITHUB_ACTIONS").as_deref() == Some("true")
}

/// A count variable of the retired slot admission, if one is set: it no longer bounds anything, so
/// leaving it set would silently mean something it does not.
pub(crate) fn retired_count_env(env: &dyn Fn(&str) -> Option<String>) -> Option<&'static str> {
    RETIRED_COUNT_ENVS
        .into_iter()
        .find(|name| env(name).is_some_and(|v| !v.trim().is_empty()))
}

fn open_lock(path: &Path) -> std::io::Result<File> {
    OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(path)
}

fn unit_path(dir: &Path, i: u64) -> PathBuf {
    dir.join(format!("{UNIT_PREFIX}-{i}.lock"))
}

/// Whether the lock file at `path` is held right now by any open file description, this process's
/// own included (probe: lock then release). A file that cannot be opened or probed REFUSES: an
/// unknown unit is not a free one.
fn is_held(path: &Path) -> Result<bool, String> {
    let f = open_lock(path)
        .map_err(|e| format!("the unit {} cannot be opened: {e}", path.display()))?;
    match f.try_lock() {
        Ok(()) => {
            let _ = f.unlock();
            Ok(false)
        }
        Err(std::fs::TryLockError::WouldBlock) => Ok(true),
        Err(std::fs::TryLockError::Error(e)) => {
            Err(format!("the unit {} cannot be probed: {e}", path.display()))
        }
    }
}

/// The entries of the admission directory. A directory, or an entry, that cannot be read REFUSES:
/// accounting read from part of the directory would be a guess.
fn admission_entries(dir: &Path) -> Result<Vec<PathBuf>, String> {
    let unread = |e: std::io::Error| {
        format!(
            "the admission directory {} cannot be read: {e}; the memory charged on this host is unknown, so nothing is admitted",
            dir.display()
        )
    };
    std::fs::read_dir(dir)
        .map_err(unread)?
        .map(|entry| entry.map(|e| e.path()).map_err(unread))
        .collect()
}

/// Every unit charged on this host right now, this process's own included. Units are counted by the
/// directory listing rather than below this budget, so a client built from other rows is still seen.
fn charged_units(dir: &Path) -> Result<u64, String> {
    let mut held = 0;
    for p in admission_entries(dir)? {
        let is_unit = p
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(|s| s.strip_prefix(UNIT_PREFIX)?.strip_prefix('-'))
            .and_then(|s| s.strip_suffix(".lock"))
            .is_some_and(|n| n.parse::<u64>().is_ok());
        if is_unit && is_held(&p)? {
            held += 1;
        }
    }
    Ok(held)
}

/// The prefix of a waiter's ticket file, `ticket-<20-digit ticket>-<units needed>.lock`. It is not
/// the slot-count clients' `wait-<pid>-<nanos>.lock`: both kinds share the directory while old
/// binaries drain, and a name of the other kind must never read as a ticket.
const TICKET_FILE_PREFIX: &str = "ticket-";
const TICKET_DIGITS: usize = 20;

/// One waiter's place, its ticket.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
struct WaitPlace {
    ticket: u64,
}

fn wait_name(place: WaitPlace, need: u64) -> String {
    format!("{TICKET_FILE_PREFIX}{:020}-{need}.lock", place.ticket)
}

/// The last ticket drawn in `dir`, 0 before the first.
fn last_ticket(dir: &Path) -> Result<u64, String> {
    let path = dir.join(TICKET_SEQ);
    match std::fs::read_to_string(&path) {
        Ok(text) => text.trim().parse().map_err(|e| {
            format!(
                "the ticket sequence {} reads {text:?}, not a count ({e}); the queue order is unknown, so no ticket is drawn",
                path.display()
            )
        }),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(0),
        Err(e) => Err(format!(
            "the ticket sequence {} failed: {e}",
            path.display()
        )),
    }
}

/// Draw the next ticket. Called only under the admission lock, so the sequence is one writer's:
/// the new value is written beside it and renamed over it, so a reader sees the old or the new.
fn draw_ticket(dir: &Path) -> Result<u64, String> {
    let next = last_ticket(dir)? + 1;
    let path = dir.join(TICKET_SEQ);
    let staged = dir.join(format!("{TICKET_SEQ}.{}", std::process::id()));
    std::fs::write(&staged, format!("{next}\n"))
        .and_then(|()| std::fs::rename(&staged, &path))
        .map_err(|e| format!("the ticket sequence {} failed: {e}", path.display()))?;
    Ok(next)
}

/// The largest footprint any client asks for, so the largest need a ticket can carry.
fn largest_footprint_units() -> u64 {
    RemoteClientLoadMode::StoredProgramLoad
        .footprint_units()
        .max(RemoteClientLoadMode::InProcessResolve.footprint_units())
}

/// Read a ticket file's name. `None` is a file that is not a ticket (no ticket prefix: the unit
/// files, the lock, the sequence, and the slot-count clients' `wait-` files); a name with the
/// ticket prefix that does not carry a 20-digit ticket and a need between 1 and the largest
/// footprint REFUSES, naming it, rather than being guessed into the queue.
fn parse_wait_name(name: &str) -> Option<Result<(WaitPlace, u64), String>> {
    let body = name.strip_prefix(TICKET_FILE_PREFIX)?;
    let largest = largest_footprint_units();
    let read = || -> Option<(WaitPlace, u64)> {
        let (ticket, need) = body.strip_suffix(".lock")?.split_once('-')?;
        if ticket.len() != TICKET_DIGITS || !ticket.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        let need: u64 = need.parse().ok()?;
        (1..=largest).contains(&need).then_some((
            WaitPlace {
                ticket: ticket.parse().ok()?,
            },
            need,
        ))
    };
    Some(read().ok_or_else(|| {
        format!(
            "{name} has the ticket prefix but is not a ticket {TICKET_FILE_PREFIX}<{TICKET_DIGITS}-digit ticket>-<need 1..={largest}>.lock; the queue ahead is unknown, so nothing is admitted until it is removed"
        )
    }))
}

/// How many live waiters are older than `mine`. A ticket file whose holder is gone is unlocked, and
/// is removed here; one removed between the listing and the probe has ended too. A malformed ticket
/// file, or one that cannot be opened or probed, REFUSES: the queue ahead would otherwise be a guess.
fn older_live_waiters(dir: &Path, mine: WaitPlace) -> Result<u64, String> {
    let mut older = 0;
    for p in admission_entries(dir)? {
        let Some(read) = p
            .file_name()
            .and_then(|s| s.to_str())
            .and_then(parse_wait_name)
        else {
            continue;
        };
        let (place, _need) = read.map_err(|why| format!("in {}: {why}", dir.display()))?;
        if place >= mine {
            continue;
        }
        let f = match OpenOptions::new().write(true).open(&p) {
            Ok(f) => f,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                return Err(format!(
                    "the ticket {} cannot be opened: {e}; the queue ahead is unknown, so nothing is admitted",
                    p.display()
                ))
            }
        };
        match f.try_lock() {
            Ok(()) => {
                let _ = std::fs::remove_file(&p);
            }
            Err(std::fs::TryLockError::WouldBlock) => older += 1,
            Err(std::fs::TryLockError::Error(e)) => {
                return Err(format!(
                    "the ticket {} cannot be probed: {e}; the queue ahead is unknown, so nothing is admitted",
                    p.display()
                ))
            }
        }
    }
    Ok(older)
}

/// Take `n` units this process does not hold, among `mem-0..budget`. Called under the admission
/// lock after the decision found at least `n` free, so a unit seen free stays free until taken.
fn take_units(dir: &Path, budget: u64, n: u64) -> std::io::Result<Vec<File>> {
    let mut taken = Vec::new();
    for i in 0..budget {
        if taken.len() as u64 == n {
            break;
        }
        let f = open_lock(&unit_path(dir, i))?;
        match f.try_lock() {
            Ok(()) => taken.push(f),
            Err(std::fs::TryLockError::WouldBlock) => continue,
            Err(std::fs::TryLockError::Error(e)) => return Err(e),
        }
    }
    if (taken.len() as u64) < n {
        return Err(std::io::Error::other(format!(
            "the admission found {n} units free under its lock and could take only {}",
            taken.len()
        )));
    }
    Ok(taken)
}

fn mib(units: u64) -> u128 {
    u128::from(units) * u128::from(REMOTE_CLIENT_MEMORY_UNIT_KIB) / 1024
}

fn now_nanos() -> u128 {
    std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0)
}

/// Block until `charge` holds the footprint of `mode`, against a budget of `budget` units in `dir`.
/// A charge that already covers the footprint returns at once: a later label reuses it. A charge that
/// must grow -- a stored load found evicted, upgraded to a resolve -- first releases the units it
/// holds and then waits for the whole footprint under its original ticket, so no client ever waits
/// while holding units: holding while waiting would let a host full of upgrading clients deadlock.
/// Growth is only ever asked before the load it charges, so nothing it released was resident.
pub(crate) fn charge(
    dir: &Path,
    mut charge: ClientCharge,
    mode: RemoteClientLoadMode,
    budget: u64,
    memory: &dyn Fn() -> Result<HostMemory, String>,
    verb: &str,
    mut report: impl FnMut(&str),
) -> Result<ClientCharge, String> {
    let need = mode.footprint_units();
    if charge.units() >= need {
        return Ok(charge);
    }
    let io = |e: std::io::Error| format!("the memory units in {} failed: {e}", dir.display());
    std::fs::create_dir_all(dir).map_err(io)?;
    let admit_path = dir.join(ADMIT_LOCK);
    let (place, wait_path, wait_file) = {
        let admit = open_lock(&admit_path).map_err(io)?;
        admit.lock().map_err(io)?;
        // Release and register are one step under the admission lock: no other client can be
        // decided between this charge's units going free and its place being on file, so a younger
        // client never takes what a growing one let go of.
        charge.units.clear();
        let ticket = match charge.ticket {
            Some(t) => t,
            None => draw_ticket(dir)?,
        };
        charge.ticket = Some(ticket);
        let place = WaitPlace { ticket };
        let wait_path = dir.join(wait_name(place, need));
        let wait_file = open_lock(&wait_path).map_err(io)?;
        wait_file.try_lock().map_err(|e| {
            format!(
                "the waiting marker {} could not be locked: {e}",
                wait_path.display()
            )
        })?;
        (place, wait_path, wait_file)
    };
    let started = Instant::now();
    let mut last_report: Option<(Instant, String)> = None;
    loop {
        let admit = open_lock(&admit_path).map_err(io)?;
        admit.lock().map_err(io)?;
        let older = older_live_waiters(dir, place)?;
        let charged = charged_units(dir)?;
        let host = memory()?;
        let decision = remote_client_admission(
            need,
            budget,
            charged,
            older,
            host.available_kib,
            host.installed_kib,
        )
        .map_err(|o| {
            format!(
                "the admission's accounting in {} does not fit a count (need {} units, {} charged); nothing is admitted",
                dir.display(),
                o.need,
                o.charged
            )
        })?;
        if let RemoteClientAdmission::Admitted { .. } = decision {
            charge
                .units
                .extend(take_units(dir, budget, need).map_err(io)?);
            drop(admit);
            let _ = std::fs::remove_file(&wait_path);
            drop(wait_file);
            if last_report.is_some() {
                report(&format!(
                    "{verb}: local client memory charged after {} s ({} MiB, {}); dispatching",
                    started.elapsed().as_secs(),
                    mib(charge.units()),
                    mode.word()
                ));
            }
            return Ok(charge);
        }
        if let RemoteClientAdmission::NeverFits { need, budget } = decision {
            drop(admit);
            let _ = std::fs::remove_file(&wait_path);
            drop(wait_file);
            return Err(format!(
                "{verb}: this {} client's need of {need} units ({} MiB) exceeds the host's remote-client budget of {budget} units ({} MiB), so it can never be admitted (gunbc.compute.remote_client_admission); nothing is compiled or sent, and no waiter behind it is held",
                mode.word(),
                mib(need),
                mib(budget),
            ));
        }
        drop(admit);
        let line = match decision {
            RemoteClientAdmission::Admitted { .. } | RemoteClientAdmission::NeverFits { .. } => {
                continue
            }
            RemoteClientAdmission::WaitsBehindOlder { older } => format!(
                "{verb}: waiting for local client memory: this {} client is behind {older} older waiters, admitted in the order they arrived (gunbc.compute.remote_client_admission); nothing is compiled or sent until it is first and fits",
                mode.word(),
            ),
            RemoteClientAdmission::WaitsForBudget { need, free } => format!(
                "{verb}: waiting for local client memory: this {} client needs {} MiB; {} of the host's {} MiB remote-client budget is charged (gunbc.compute.remote_client_admission); nothing is compiled or sent until it fits",
                mode.word(),
                mib(need),
                mib(budget.saturating_sub(free)),
                mib(budget),
            ),
            RemoteClientAdmission::WaitsForHeadroom { need_kib, available_kib, headroom_kib } => format!(
                "{verb}: waiting for local client memory: this {} client needs {} MiB, and with {} MiB already charged the host's {} MiB available would fall below its {} MiB headroom (gunbc.compute.remote_client_admission); nothing is compiled or sent until it fits",
                mode.word(),
                need_kib / 1024,
                mib(charged),
                available_kib / 1024,
                headroom_kib / 1024,
            ),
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

/// The unit directory for a client run from `worktree`.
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

/// Where and against what a remote request is charged: the host's unit directory, its budget and
/// its memory reading. `None` for the directory is an exempt process (a served unit or CI), which
/// is charged nothing.
struct RemoteClientAdmissionSite {
    dir: Option<PathBuf>,
    budget: u64,
    memory: Box<dyn Fn() -> Result<HostMemory, String>>,
    verb: String,
}

impl RemoteClientAdmissionSite {
    fn of_host(verb: &str) -> Result<Self, String> {
        let env = |name: &str| std::env::var(name).ok();
        let verb = verb.to_string();
        if exempt(&env) {
            return Ok(Self {
                dir: None,
                budget: 0,
                memory: Box::new(read_host_memory),
                verb,
            });
        }
        if let Some(name) = retired_count_env(&env) {
            return Err(format!(
                "{name} is set, but the remote client is no longer admitted by a count: it is charged its memory footprint against the host's budget (gunbc.compute.remote_client_admission). Unset {name}"
            ));
        }
        let host = read_host_memory()?;
        let worktree = std::env::current_dir().map_err(|e| {
            format!("cannot read the working directory to find its unit directory: {e}")
        })?;
        let worktree = worktree.canonicalize().unwrap_or(worktree);
        Ok(Self {
            dir: Some(slot_dir(&env, &worktree)),
            budget: remote_client_budget_units(host.installed_kib),
            memory: Box::new(read_host_memory),
            verb,
        })
    }

    /// Charge `current` up to `mode`'s footprint, waiting as the admission decides.
    fn charge(
        &self,
        current: ClientCharge,
        mode: RemoteClientLoadMode,
    ) -> Result<ClientCharge, String> {
        let Some(dir) = &self.dir else {
            return Ok(current);
        };
        charge(
            dir,
            current,
            mode,
            self.budget,
            &*self.memory,
            &self.verb,
            |l| eprintln!("{l}"),
        )
        .map_err(|e| format!("{e} (set {SLOT_DIR_ENV} to a writable directory)"))
    }
}

/// The load mode of a client whose program comes from the running binary's slice: a stored program
/// at the slice's address is loaded, anything else is resolved in process. The probe reads whether
/// the address exists and nothing more, so it costs a stat, not the load it predicts.
pub(crate) fn binary_slice_load_mode(
    store: Option<&Path>,
    slice: &super::resolved_program_store::BinarySourceSlice,
    source_roots: &[String],
    entry_file: &str,
    functions: &[String],
) -> RemoteClientLoadMode {
    match store {
        Some(root)
            if super::binary_slice_program_is_stored(
                root,
                slice,
                source_roots,
                entry_file,
                functions,
            ) =>
        {
            RemoteClientLoadMode::StoredProgramLoad
        }
        _ => RemoteClientLoadMode::InProcessResolve,
    }
}

/// Repository-owned command bindings name their declaration. The retained seed projects its
/// repository path with the same layout lookup used for demand acquisition.
pub(crate) fn bootstrap_declaration_entry(module: &str) -> String {
    super::source_layout_lookup::module_storage_relative(module).unwrap_or_else(|cause| {
        eprintln!("REFUSED: no repository source path for bootstrap module `{module}`: {cause}");
        std::process::exit(2);
    })
}

pub(crate) fn bootstrap_invocation_receipt_path(receipt_root: &str) -> Result<PathBuf, String> {
    static INVOCATION_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    std::fs::create_dir_all(receipt_root).map_err(|error| {
        format!("could not create bootstrap receipt root `{receipt_root}`: {error}")
    })?;
    let sequence = INVOCATION_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Ok(Path::new(receipt_root).join(format!("receipt-{}-{sequence}", std::process::id())))
}

const REMOTE_BUILD_CLIENT_MODULE: &str = "gunbc.compute.remote_build_client";
const REMOTE_BUILD_CLIENT_ENTRY_DECL: &str = "remote_build_operator_cli_entry";
const REMOTE_BUILD_RECEIPT_ROOT: &str = ".gunbc-remote-receipts";
const REMOTE_BUILD_IDENTITY_ENV: &str = "GUNBC_REMOTE_BUILD_IDENTITY_FILE";
const REMOTE_BUILD_IDENTITY_HOME_REL: &str = ".ssh/gunbc-remote-build";

fn exit_without_teardown(status: i32) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    unsafe { libc::_exit(status) }
}

/// Build and converge resolve their modeled declaration in the caller's worktree.
pub fn run_bootstrap_dag_operation(
    source_roots: &[String],
    entry_path: &str,
    declaration_module: &str,
    declaration_name: &str,
    mut public_operands: Vec<(String, String)>,
    receipt_parameter: &str,
    receipt_root: &str,
) -> ! {
    let Some(seed_identity) = super::SEED_BUILD_IDENTITY.get().copied() else {
        eprintln!(
            "REFUSED: no seed build identity was bound before dispatch, so a bootstrap receipt could not name the seed that ran it"
        );
        std::process::exit(2);
    };
    if source_roots.is_empty() || entry_path.is_empty() || declaration_module.is_empty() {
        eprintln!("REFUSED: known bootstrap operation has an incomplete modeled binding");
        std::process::exit(2);
    }
    let receipt_path = match bootstrap_invocation_receipt_path(receipt_root) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("REFUSED: {error}");
            std::process::exit(1);
        }
    };
    let receipt_path = receipt_path.to_string_lossy().into_owned();
    public_operands.push((receipt_parameter.to_string(), receipt_path.clone()));
    let qualified_declaration = format!("{declaration_module}.{declaration_name}");
    let store = match super::resolved_program_store_beside_running_binary() {
        Ok(store) => store,
        Err(cause) => {
            eprintln!("REFUSED: bootstrap operation at `{entry_path}`: {cause}");
            std::process::exit(cause.exit_status());
        }
    };
    if let Err(cause) = super::bind_process_workspace_root(source_roots) {
        eprintln!("REFUSED: bootstrap operation at `{entry_path}`: {cause}");
        std::process::exit(2);
    }
    let loaded = super::load_entry_for_functions(
        &super::EntrySession::per_entry(source_roots),
        super::ProgramEntry::Path(entry_path),
        std::slice::from_ref(&qualified_declaration),
        crate::v1_interpreter::ExecutionMode::Wet,
        store.as_deref(),
        None,
    );
    let (graph, ctx) = match loaded {
        Ok((graph, ctx, _subject)) => (graph, ctx),
        Err(cause) => {
            let what = match cause {
                super::LoadEntryRefusal::Resolve(_) => "resolve failed",
                super::LoadEntryRefusal::Store(_) | super::LoadEntryRefusal::WrongAccount(_) => {
                    "refused"
                }
            };
            eprintln!("REFUSED: bootstrap operation {what} at `{entry_path}`: {cause}");
            std::process::exit(cause.exit_status());
        }
    };
    let terminal = match super::run_named_function(&ctx, &qualified_declaration, &public_operands) {
        Ok(value) => super::classify_exit(&value, &ctx),
        Err(super::NamedFunctionRefusal::FunctionAbsent) => {
            std::mem::forget(ctx);
            std::mem::forget(graph);
            eprintln!(
                "REFUSED: bound bootstrap declaration `{qualified_declaration}` \
                 is absent from `{entry_path}`"
            );
            exit_without_teardown(1);
        }
        Err(super::NamedFunctionRefusal::ArgumentRefused(cause)) => {
            std::mem::forget(ctx);
            std::mem::forget(graph);
            eprintln!(
                "REFUSED: bootstrap operation `{qualified_declaration}` refused its modeled \
                 bindings: {cause}"
            );
            exit_without_teardown(2);
        }
        Err(super::NamedFunctionRefusal::EvaluationFailed(error)) => {
            std::mem::forget(ctx);
            std::mem::forget(graph);
            eprintln!(
                "REFUSED: bootstrap operation `{qualified_declaration}` evaluation failed: {error:?}"
            );
            exit_without_teardown(1);
        }
    };
    std::mem::forget(ctx);
    std::mem::forget(graph);
    let receipt = match std::fs::read_to_string(&receipt_path) {
        Ok(receipt) => receipt,
        Err(error) => {
            eprintln!("REFUSED: bootstrap operation receipt `{receipt_path}` unreadable: {error}");
            exit_without_teardown(1);
        }
    };
    print!("{receipt}");
    if !receipt.ends_with('\n') {
        println!();
    }
    match terminal {
        super::ExitClass::Success => {
            eprintln!(
                "BOOTSTRAP-RECEIPT seed={seed_identity} entry={entry_path} \
                 declaration={qualified_declaration} \
                 class=BootstrapSuccessorOperation terminal=ExitSuccess"
            );
            exit_without_teardown(0);
        }
        super::ExitClass::Failure { code, reason } => {
            let status = crate::std_process::failure_exit_status(code.into()) as i32;
            eprintln!(
                "BOOTSTRAP-RECEIPT seed={seed_identity} entry={entry_path} \
                 declaration={qualified_declaration} \
                 class=BootstrapSuccessorOperation terminal=ExitFailure({status}){}",
                reason
                    .map(|text| format!(" reason={text}"))
                    .unwrap_or_default()
            );
            exit_without_teardown(status);
        }
        super::ExitClass::NotProcessExit { type_name } => {
            eprintln!(
                "REFUSED: bootstrap declaration `{qualified_declaration}` \
                 returned `{type_name}`, not ProcessExit"
            );
            exit_without_teardown(2);
        }
    }
}

/// Why the remote client could not be asked. Each arm is located at the step that failed.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteClientUnavailable {
    IdentityUnconfigured,
    IdentityFileAbsent { path: String },
    SeedIdentityUnbound,
    ClientSlotRefused { detail: String },
    ReceiptPathRefused { detail: String },
    ClientSourceUnresolved { detail: String },
    ClientLoadRefused { detail: String },
    ClientRunRefused { detail: String },
    ClientNotProcessExit { type_name: String },
}

impl RemoteClientUnavailable {
    /// The cause's wire word, written to the refusal receipt.
    pub fn word(&self) -> &'static str {
        match self {
            Self::IdentityUnconfigured => "identity-unconfigured",
            Self::IdentityFileAbsent { .. } => "identity-file-absent",
            Self::SeedIdentityUnbound => "seed-identity-unbound",
            Self::ClientSlotRefused { .. } => "client-slot-refused",
            Self::ReceiptPathRefused { .. } => "receipt-path-refused",
            Self::ClientSourceUnresolved { .. } => "client-source-unresolved",
            Self::ClientLoadRefused { .. } => "client-load-refused",
            Self::ClientRunRefused { .. } => "client-run-refused",
            Self::ClientNotProcessExit { .. } => "client-not-process-exit",
        }
    }

    pub fn detail(&self) -> String {
        match self {
            Self::IdentityUnconfigured => {
                "no remote-build SSH identity path is configured".to_string()
            }
            Self::IdentityFileAbsent { path } => {
                format!("the remote-build SSH identity file {path} is not present")
            }
            Self::SeedIdentityUnbound => "no seed build identity is bound".to_string(),
            Self::ClientSlotRefused { detail }
            | Self::ReceiptPathRefused { detail }
            | Self::ClientSourceUnresolved { detail }
            | Self::ClientLoadRefused { detail }
            | Self::ClientRunRefused { detail } => detail.clone(),
            Self::ClientNotProcessExit { type_name } => {
                format!("the remote client returned {type_name}, not ProcessExit")
            }
        }
    }
}

/// The refusal receipt's one line: the same `served`/`refused_at` keys the remote client writes,
/// so a reader of `.gunbc-remote-receipts/` reads one shape whichever side refused.
pub fn remote_client_unavailable_receipt(cause: &RemoteClientUnavailable) -> String {
    let string = |text: &str| serde_json::Value::String(text.to_string()).to_string();
    format!(
        "{{\"served\":false,\"refused_at\":\"remote-client\",\"cause\":{},\"detail\":{}}}\n",
        string(cause.word()),
        string(&cause.detail())
    )
}

/// Write the refusal receipt beside the remote client's own receipts and return its path.
pub fn write_remote_client_unavailable_receipt(
    cause: &RemoteClientUnavailable,
) -> Result<PathBuf, String> {
    let path = bootstrap_invocation_receipt_path(REMOTE_BUILD_RECEIPT_ROOT)?;
    std::fs::write(&path, remote_client_unavailable_receipt(cause))
        .map_err(|e| format!("cannot write the refusal receipt {}: {e}", path.display()))?;
    Ok(path)
}

/// Resolve the remote-build SSH identity file path from `env`, matching
/// `gunbc.compute.remote_build_client::remote_build_client_identity_file_of`.
pub(crate) fn remote_identity_file_from_env(
    env: &dyn Fn(&str) -> Option<String>,
) -> Option<PathBuf> {
    if let Some(named) = env(REMOTE_BUILD_IDENTITY_ENV) {
        let trimmed = named.trim();
        if !trimmed.is_empty() {
            return Some(PathBuf::from(trimmed));
        }
    }
    let home = env("HOME")?;
    let trimmed = home.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(PathBuf::from(trimmed).join(REMOTE_BUILD_IDENTITY_HOME_REL))
    }
}

/// The program the remote client runs: one entry function, read from the running binary's own
/// sources under these roots. `try_remote_dag_operations` loads it once per batch and
/// [`prepare_remote_client_program`] stores it at publish time, so both name the program from here and
/// the stored program's key (compiler, roots, entry, function, slice) is the one the dispatch looks up.
struct RemoteClientProgram {
    source_roots: Vec<String>,
    entry_path: String,
    qualified_declaration: String,
}

impl RemoteClientProgram {
    fn of_running_binary() -> Result<Self, String> {
        let entry_path =
            super::source_layout_lookup::module_storage_relative(REMOTE_BUILD_CLIENT_MODULE)
                .map_err(|_| format!("no source path for {REMOTE_BUILD_CLIENT_MODULE}"))?;
        Ok(Self {
            source_roots: vec!["dag".to_string(), "src/v2".to_string()],
            entry_path,
            qualified_declaration: format!(
                "{REMOTE_BUILD_CLIENT_MODULE}.{REMOTE_BUILD_CLIENT_ENTRY_DECL}"
            ),
        })
    }

    /// The running binary's source slice for this program. It is read before the request is
    /// charged, because whether its program is already stored decides the load mode it is charged
    /// for; reading it costs a few git object lookups, not the load.
    fn slice(
        &self,
        seed_identity: &str,
    ) -> Result<(PathBuf, super::resolved_program_store::BinarySourceSlice), RemoteClientUnavailable>
    {
        super::running_binary_source_slice(seed_identity, &self.source_roots)
            .map_err(|detail| RemoteClientUnavailable::ClientSourceUnresolved { detail })
    }

    /// The load mode the slice's program would be loaded in.
    fn load_mode(
        &self,
        store: Option<&Path>,
        slice: &super::resolved_program_store::BinarySourceSlice,
    ) -> RemoteClientLoadMode {
        binary_slice_load_mode(
            store,
            slice,
            &self.source_roots,
            &self.entry_path,
            std::slice::from_ref(&self.qualified_declaration),
        )
    }

    /// Load the program once. `before_resolve` runs on the loader's resolve arm only, before it
    /// resolves anything, so a stored entry gone since the probe is charged as the resolve it is.
    fn load(
        &self,
        repo: &Path,
        slice: &super::resolved_program_store::BinarySourceSlice,
        mode: crate::v1_interpreter::ExecutionMode,
        store: Option<&Path>,
        before_resolve: &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<crate::v1_interpreter::InterpContext, RemoteClientUnavailable> {
        let (graph, ctx, _) = super::load_entry_from_binary_slice(
            repo,
            slice,
            &self.source_roots,
            &self.entry_path,
            std::slice::from_ref(&self.qualified_declaration),
            mode,
            store,
            before_resolve,
        )
        .map_err(|cause| RemoteClientUnavailable::ClientLoadRefused {
            detail: cause.to_string(),
        })?;
        // The launcher leaves the deeply nested graph for process teardown.
        std::mem::forget(graph);
        Ok(ctx)
    }
}

/// THE CLIENT'S PROGRAM, RESOLVED ONCE WHERE THE CLIENT IS BUILT (`gunbc stage0
/// prepare-client-program`, run by `gunbc.host.gunbc_client_publish`). The program a client dispatch
/// loads is a pure function of the running binary and its source slice, so the binary that will be
/// published resolves it here into the store beside itself, and the published archive carries that
/// store. Nothing is sent and no identity file is read: this loads the program and evaluates nothing.
/// The store must already be provisioned (a missing store would resolve and store nothing, which is
/// not a preparation), and the answer is a readback AFTER the resolve: a commit that did not land, or
/// an entry that cannot be read back under the dispatch's own key, refuses rather than reporting
/// ready.
pub fn prepare_remote_client_program() -> Result<String, String> {
    let seed_identity = super::SEED_BUILD_IDENTITY
        .get()
        .copied()
        .ok_or_else(|| "no seed build identity is bound".to_string())?;
    let program = RemoteClientProgram::of_running_binary()?;
    let root = super::resolved_program_store_beside_running_binary()
        .map_err(|cause| cause.to_string())?
        .ok_or_else(|| {
            "no provisioned store beside this executable; create its resolved-programs directory \
             first"
                .to_string()
        })?;
    let (repo, slice) = program
        .slice(seed_identity)
        .map_err(|cause| cause.detail())?;
    let _ctx = program
        .load(
            &repo,
            &slice,
            crate::v1_interpreter::ExecutionMode::Hermetic,
            Some(&root),
            &mut || Ok(()),
        )
        .map_err(|cause| cause.detail())?;
    super::binary_slice_stored_key(
        &root,
        &slice,
        &program.source_roots,
        &program.entry_path,
        std::slice::from_ref(&program.qualified_declaration),
    )
}

fn check_remote_identity() -> Result<(), RemoteClientUnavailable> {
    let path = remote_identity_file_from_env(&|name| std::env::var(name).ok())
        .ok_or(RemoteClientUnavailable::IdentityUnconfigured)?;
    if !path.is_file() {
        return Err(RemoteClientUnavailable::IdentityFileAbsent {
            path: path.display().to_string(),
        });
    }
    Ok(())
}

/// The operation whose operands the remote client answers together
/// (`gunbc.compute.remote_build_client` `remote_build_operator_cli_test_word`).
const REMOTE_TEST_OPERATION: &str = "test";

/// Operands are joined by this line break for the client
/// (`gunbc.compute.remote_build_client` `remote_build_operator_cli_target_separator`).
const REMOTE_TARGET_SEPARATOR: &str = "\n";

/// The dispatches one remote invocation makes: a test invocation's labels are ONE dispatch, so one
/// process takes one snapshot, makes one selection and demands one build however many labels it
/// names -- the client answers operands joined by the target separator together
/// (`gunbc.compute.remote_build_client` `remote_build_operator_cli_dispatch`). A dispatch per label
/// asked for one snapshot, one selection and one build per label. A compile names one entry per
/// request, so it stays one dispatch per operand.
pub fn remote_dispatch_batches(operation: &str, operands: &[String]) -> Vec<String> {
    if operation == REMOTE_TEST_OPERATION {
        vec![operands.join(REMOTE_TARGET_SEPARATOR)]
    } else {
        operands.to_vec()
    }
}

/// A cold binary slice binds the process to its export directory. Resolve it once, and hold its
/// one memory charge until the last operand has finished.
pub(super) fn try_remote_dag_operations<'a>(
    operation: &str,
    targets: &'a [String],
    host: &str,
) -> Result<i32, (&'a str, RemoteClientUnavailable)> {
    let Some(first) = targets.first() else {
        return Ok(0);
    };
    let opening = |cause| (first.as_str(), cause);
    check_remote_identity().map_err(opening)?;
    let seed_identity = super::SEED_BUILD_IDENTITY
        .get()
        .copied()
        .ok_or_else(|| opening(RemoteClientUnavailable::SeedIdentityUnbound))?;
    let unresolved = |detail| opening(RemoteClientUnavailable::ClientSourceUnresolved { detail });
    let program = RemoteClientProgram::of_running_binary().map_err(unresolved)?;
    let store = super::resolved_program_store_beside_running_binary()
        .map_err(|cause| unresolved(cause.to_string()))?;
    let (repo, slice) = program.slice(seed_identity).map_err(opening)?;
    let mode = program.load_mode(store.as_deref(), &slice);
    let site = RemoteClientAdmissionSite::of_host(&format!("gunbc {operation} (remote)"))
        .map_err(|detail| opening(RemoteClientUnavailable::ClientSlotRefused { detail }))?;
    run_charged_batch(
        targets,
        &site,
        mode,
        |before_resolve| {
            program.load(
                &repo,
                &slice,
                crate::v1_interpreter::ExecutionMode::Wet,
                store.as_deref(),
                before_resolve,
            )
        },
        check_remote_identity,
        |ctx, target| {
            let path = bootstrap_invocation_receipt_path(REMOTE_BUILD_RECEIPT_ROOT)
                .map_err(|detail| RemoteClientUnavailable::ReceiptPathRefused { detail })?;
            send_remote_operand(
                ctx,
                &program.qualified_declaration,
                operation,
                target,
                host,
                &path,
            )
        },
    )
}

/// One request's operands against one loaded program, charged once. The charge is a local here, so
/// every way out -- the last answer, a refusal, an error at any operand -- drops it and releases its
/// units. The program is loaded once and charged once whatever the operand count; between operands
/// its mutable evaluation state is discarded (`InterpContext::fresh_evaluation`), so no operand sees
/// another's memos, effects or deadlines.
fn run_charged_batch<'a>(
    targets: &'a [String],
    site: &RemoteClientAdmissionSite,
    mode: RemoteClientLoadMode,
    load: impl FnOnce(
        &mut dyn FnMut() -> Result<(), String>,
    ) -> Result<crate::v1_interpreter::InterpContext, RemoteClientUnavailable>,
    before_operand: impl Fn() -> Result<(), RemoteClientUnavailable>,
    mut send: impl FnMut(
        &crate::v1_interpreter::InterpContext,
        &'a str,
    ) -> Result<i32, RemoteClientUnavailable>,
) -> Result<i32, (&'a str, RemoteClientUnavailable)> {
    let Some(first) = targets.first() else {
        return Ok(0);
    };
    let opening = |cause| (first.as_str(), cause);
    let mut held = site
        .charge(ClientCharge::default(), mode)
        .map_err(|detail| opening(RemoteClientUnavailable::ClientSlotRefused { detail }))?;
    let mut resolve_refused: Option<String> = None;
    let loaded = load(&mut || match site.charge(
        std::mem::take(&mut held),
        RemoteClientLoadMode::InProcessResolve,
    ) {
        Ok(grown) => {
            held = grown;
            Ok(())
        }
        Err(detail) => {
            resolve_refused = Some(detail.clone());
            Err(detail)
        }
    });
    let mut ctx = match (loaded, resolve_refused) {
        (Ok(ctx), _) => ctx,
        (Err(_), Some(detail)) => {
            return Err(opening(RemoteClientUnavailable::ClientSlotRefused {
                detail,
            }))
        }
        (Err(cause), None) => return Err(opening(cause)),
    };
    let mut worst = 0;
    for (i, target) in targets.iter().enumerate() {
        let at_target = |cause| (target.as_str(), cause);
        if i != 0 {
            before_operand().map_err(at_target)?;
            ctx = ctx.fresh_evaluation();
        }
        let status = send(&ctx, target).map_err(at_target)?;
        worst = worst.max(status.clamp(0, 2));
    }
    drop(held);
    Ok(worst)
}

fn send_remote_operand(
    ctx: &crate::v1_interpreter::InterpContext,
    declaration: &str,
    operation: &str,
    target: &str,
    host: &str,
    receipt_path: &Path,
) -> Result<i32, RemoteClientUnavailable> {
    let operands = [
        ("operation".to_string(), operation.to_string()),
        ("target".to_string(), target.to_string()),
        ("identity_file".to_string(), String::new()),
        ("host".to_string(), host.to_string()),
        ("isolation".to_string(), String::new()),
        ("wait_bound".to_string(), String::new()),
        (
            "receipt_path".to_string(),
            receipt_path.to_string_lossy().into_owned(),
        ),
    ];
    let value = super::run_named_function(ctx, declaration, &operands).map_err(|err| {
        RemoteClientUnavailable::ClientRunRefused {
            detail: format!("{err:?}"),
        }
    })?;
    let receipt = std::fs::read_to_string(receipt_path).unwrap_or_default();
    if !receipt.is_empty() {
        print!("{receipt}");
        if !receipt.ends_with('\n') {
            println!();
        }
    }
    match super::classify_exit(&value, ctx) {
        super::ExitClass::Success => Ok(0),
        super::ExitClass::Failure { code, reason } => {
            if let Some(text) = reason.filter(|text| !text.is_empty()) {
                eprintln!("{text}");
            }
            Ok(crate::std_process::failure_exit_status(code.into()) as i32)
        }
        super::ExitClass::NotProcessExit { type_name } => {
            Err(RemoteClientUnavailable::ClientNotProcessExit { type_name })
        }
    }
}

#[cfg(test)]
mod bootstrap_operation_launcher_tests {
    use super::{
        bootstrap_invocation_receipt_path, remote_client_unavailable_receipt,
        remote_identity_file_from_env, RemoteClientUnavailable,
    };

    #[test]
    fn the_refusal_receipt_is_one_json_line_in_the_remote_clients_shape() {
        let detail = "a \"quoted\" slot\nsecond line\twith a tab\r, a CR and \u{1} a C0 control";
        let line =
            remote_client_unavailable_receipt(&RemoteClientUnavailable::IdentityFileAbsent {
                path: detail.to_string(),
            });
        assert_eq!(line.matches('\n').count(), 1, "{line}");
        assert!(line.starts_with("{\"served\":false,\"refused_at\":\"remote-client\",\"cause\":\"identity-file-absent\""), "{line}");
        let parsed: serde_json::Value =
            serde_json::from_str(line.trim_end()).expect("the receipt is JSON");
        assert_eq!(parsed["served"], serde_json::Value::Bool(false), "{line}");
        assert_eq!(parsed["refused_at"], "remote-client", "{line}");
        assert_eq!(parsed["cause"], "identity-file-absent", "{line}");
        assert_eq!(
            parsed["detail"].as_str(),
            Some(
                RemoteClientUnavailable::IdentityFileAbsent {
                    path: detail.to_string()
                }
                .detail()
                .as_str()
            ),
            "{line}"
        );
        let words = [
            RemoteClientUnavailable::IdentityUnconfigured.word(),
            RemoteClientUnavailable::IdentityFileAbsent {
                path: String::new(),
            }
            .word(),
            RemoteClientUnavailable::SeedIdentityUnbound.word(),
            RemoteClientUnavailable::ClientSlotRefused {
                detail: String::new(),
            }
            .word(),
            RemoteClientUnavailable::ReceiptPathRefused {
                detail: String::new(),
            }
            .word(),
            RemoteClientUnavailable::ClientSourceUnresolved {
                detail: String::new(),
            }
            .word(),
            RemoteClientUnavailable::ClientLoadRefused {
                detail: String::new(),
            }
            .word(),
            RemoteClientUnavailable::ClientRunRefused {
                detail: String::new(),
            }
            .word(),
            RemoteClientUnavailable::ClientNotProcessExit {
                type_name: String::new(),
            }
            .word(),
        ];
        let mut unique = words.to_vec();
        unique.sort_unstable();
        unique.dedup();
        assert_eq!(unique.len(), words.len());
    }

    #[test]
    fn concurrent_threads_receive_distinct_paths_and_each_path_carries_process_identity() {
        let root =
            std::env::temp_dir().join(format!("gunbc-bootstrap-path-test-{}", std::process::id()));
        let root_text = root.to_string_lossy().into_owned();
        let left = std::thread::spawn({
            let root_text = root_text.clone();
            move || bootstrap_invocation_receipt_path(&root_text).unwrap()
        });
        let right = std::thread::spawn({
            let root_text = root_text.clone();
            move || bootstrap_invocation_receipt_path(&root_text).unwrap()
        });
        let left = left.join().unwrap();
        let right = right.join().unwrap();
        let process_component = format!("receipt-{}-", std::process::id());
        assert!(left
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(&process_component)));
        assert!(right
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(&process_component)));
        assert_ne!(left, right);
        assert_ne!(
            left.with_extension("artifact"),
            right.with_extension("artifact")
        );
        let _ = std::fs::remove_dir_all(root);
    }

    #[test]
    fn remote_identity_file_resolves_override_or_home_and_none_when_unset() {
        assert_eq!(remote_identity_file_from_env(&|_| None), None);
        assert_eq!(
            remote_identity_file_from_env(&|k| (k == "HOME").then(|| "/home/u".to_string())),
            Some(std::path::PathBuf::from("/home/u/.ssh/gunbc-remote-build"))
        );
        assert_eq!(
            remote_identity_file_from_env(&|k| match k {
                "GUNBC_REMOTE_BUILD_IDENTITY_FILE" => Some("/custom/key".to_string()),
                "HOME" => Some("/home/u".to_string()),
                _ => None,
            }),
            Some(std::path::PathBuf::from("/custom/key"))
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::{mpsc, Arc, Mutex};

    const CHEAP: RemoteClientLoadMode = RemoteClientLoadMode::StoredProgramLoad;
    const EXPENSIVE: RemoteClientLoadMode = RemoteClientLoadMode::InProcessResolve;

    fn scratch(name: &str) -> PathBuf {
        let d = std::env::temp_dir().join(format!(
            "gunbc-memory-admission-test-{name}-{}-{}",
            std::process::id(),
            now_nanos()
        ));
        std::fs::create_dir_all(&d).unwrap();
        d
    }

    /// A host with plenty of memory above its headroom: only the budget can bind.
    fn roomy() -> Result<HostMemory, String> {
        Ok(HostMemory {
            installed_kib: 1 << 40,
            available_kib: 1 << 40,
        })
    }

    struct Waiter {
        admitted: mpsc::Receiver<ClientCharge>,
        lines: Arc<Mutex<Vec<String>>>,
        _thread: std::thread::JoinHandle<()>,
    }

    impl Waiter {
        fn within(&self, wait: Duration) -> Option<ClientCharge> {
            self.admitted.recv_timeout(wait).ok()
        }
    }

    /// A client asking for `mode`'s footprint on its own thread, as another process would. It
    /// returns once the client has drawn its ticket, so clients arrive in the order they are asked.
    fn ask(
        dir: &Path,
        mode: RemoteClientLoadMode,
        budget: u64,
        memory: Arc<dyn Fn() -> Result<HostMemory, String> + Send + Sync>,
    ) -> Waiter {
        let drawn = last_ticket(dir).unwrap();
        let (tx, rx) = mpsc::channel();
        let lines = Arc::new(Mutex::new(Vec::new()));
        let (d, l) = (dir.to_path_buf(), Arc::clone(&lines));
        let thread = std::thread::spawn(move || {
            let held = charge(
                &d,
                ClientCharge::default(),
                mode,
                budget,
                &*memory,
                "t",
                |line| l.lock().unwrap().push(line.to_string()),
            )
            .unwrap();
            let _ = tx.send(held);
        });
        let arrived = Instant::now();
        while last_ticket(dir).unwrap() == drawn {
            assert!(
                arrived.elapsed() < Duration::from_secs(5),
                "the client drew no ticket"
            );
            std::thread::sleep(Duration::from_millis(5));
        }
        Waiter {
            admitted: rx,
            lines,
            _thread: thread,
        }
    }

    fn now_charge(dir: &Path, mode: RemoteClientLoadMode, budget: u64) -> ClientCharge {
        ask(dir, mode, budget, Arc::new(roomy))
            .within(Duration::from_secs(5))
            .expect("a client that fits is admitted at once")
    }

    #[test]
    fn the_footprints_follow_the_load_mode() {
        assert!(EXPENSIVE.footprint_units() > CHEAP.footprint_units());
        assert!(CHEAP.footprint_units() > 0);
    }

    #[test]
    fn under_the_budget_n_cheap_clients_are_admitted_at_once() {
        let d = scratch("cheap");
        let n = 4;
        let budget = n * CHEAP.footprint_units();
        let waiters: Vec<Waiter> = (0..n)
            .map(|_| ask(&d, CHEAP, budget, Arc::new(roomy)))
            .collect();
        let held: Vec<ClientCharge> = waiters
            .iter()
            .map(|w| {
                w.within(Duration::from_secs(5))
                    .expect("every cheap client fits")
            })
            .collect();
        assert_eq!(charged_units(&d).unwrap(), budget);
        let late = ask(&d, CHEAP, budget, Arc::new(roomy));
        assert!(
            late.within(Duration::from_millis(500)).is_none(),
            "one more cheap client does not fit in a full budget"
        );
        drop(held);
    }

    #[test]
    fn an_expensive_client_waits_while_the_budget_is_short_and_a_released_charge_admits_it() {
        let d = scratch("expensive");
        let budget = CHEAP.footprint_units() + EXPENSIVE.footprint_units() - 1;
        let cheap = now_charge(&d, CHEAP, budget);
        let expensive = ask(&d, EXPENSIVE, budget, Arc::new(roomy));
        assert!(expensive.within(Duration::from_millis(500)).is_none());
        assert!(expensive
            .lines
            .lock()
            .unwrap()
            .iter()
            .any(|l| l.contains("waiting for local client memory")
                && l.contains("in-process resolve")));
        drop(cheap); // what process exit does: the fds close and the kernel locks are gone
        let held = expensive
            .within(Duration::from_secs(6))
            .expect("the released units admit the waiting client");
        assert_eq!(held.units(), EXPENSIVE.footprint_units());
    }

    #[test]
    fn a_request_over_the_whole_budget_refuses_and_holds_no_waiter_behind_it() {
        let d = scratch("over");
        let budget = EXPENSIVE.footprint_units() - 1;
        let (tx, rx) = mpsc::channel();
        let dir = d.clone();
        std::thread::spawn(move || {
            let _ = tx.send(charge(
                &dir,
                ClientCharge::default(),
                EXPENSIVE,
                budget,
                &roomy,
                "t",
                |_| {},
            ));
        });
        let refused = rx
            .recv_timeout(Duration::from_secs(3))
            .expect("under strict order an over-budget head would hold every waiter behind it for good, so it refuses at once instead of waiting")
            .expect_err("a need over the whole budget can never be admitted");
        assert!(
            refused.contains(&format!("need of {} units", EXPENSIVE.footprint_units()))
                && refused.contains(&format!("budget of {budget} units"))
                && refused.contains("can never be admitted"),
            "{refused}"
        );
        assert_eq!(charged_units(&d).unwrap(), 0, "nothing was charged");
        assert_eq!(
            older_live_waiters(&d, WaitPlace { ticket: u64::MAX }),
            Ok(0),
            "the refused client left no ticket ahead of anyone"
        );
        let cheap = now_charge(&d, CHEAP, budget);
        assert_eq!(cheap.units(), CHEAP.footprint_units());
    }

    #[test]
    fn an_older_expensive_waiter_is_not_starved_by_younger_cheap_ones() {
        let d = scratch("fifo");
        let budget = EXPENSIVE.footprint_units();
        let first = now_charge(&d, CHEAP, budget);
        let expensive = ask(&d, EXPENSIVE, budget, Arc::new(roomy));
        assert!(expensive.within(Duration::from_millis(500)).is_none());
        let younger = ask(&d, CHEAP, budget, Arc::new(roomy));
        assert!(
            younger.within(Duration::from_secs(3)).is_none(),
            "free units the older waiter still needs are not given to a younger one"
        );
        drop(first);
        let held = expensive
            .within(Duration::from_secs(6))
            .expect("the oldest waiter is admitted first");
        assert!(younger.within(Duration::from_millis(500)).is_none());
        drop(held);
        assert!(younger.within(Duration::from_secs(6)).is_some());
    }

    #[test]
    fn waiters_are_admitted_in_the_order_they_arrived() {
        let d = scratch("order");
        let budget = CHEAP.footprint_units();
        let mut holder = now_charge(&d, CHEAP, budget);
        let waiters: Vec<Waiter> = (0..3)
            .map(|_| ask(&d, CHEAP, budget, Arc::new(roomy)))
            .collect();
        for (i, w) in waiters.iter().enumerate() {
            for younger in &waiters[i..] {
                assert!(
                    younger.within(Duration::from_millis(300)).is_none(),
                    "only one client fits, and it is held"
                );
            }
            drop(holder);
            holder = w
                .within(Duration::from_secs(6))
                .expect("the oldest live waiter is the one admitted");
            for younger in &waiters[i + 1..] {
                assert!(
                    younger.within(Duration::from_millis(300)).is_none(),
                    "a younger waiter is not admitted before an older one"
                );
            }
        }
        drop(holder);
    }

    #[test]
    fn an_older_waiter_held_by_the_headroom_is_not_overtaken_by_a_younger_one() {
        let d = scratch("headroom-order");
        let installed = crate::remote_client_admission_generated::REMOTE_CLIENT_BASIS_INSTALLED_KIB;
        let headroom =
            crate::remote_client_admission_generated::remote_client_headroom_kib(installed);
        let cheap_kib = CHEAP.footprint_units() * REMOTE_CLIENT_MEMORY_UNIT_KIB;
        let available = Arc::new(AtomicU64::new(headroom + cheap_kib));
        let reading = Arc::clone(&available);
        let memory: Arc<dyn Fn() -> Result<HostMemory, String> + Send + Sync> =
            Arc::new(move || {
                Ok(HostMemory {
                    installed_kib: installed,
                    available_kib: reading.load(Ordering::SeqCst),
                })
            });
        let budget = remote_client_budget_units(installed);
        let older = ask(&d, EXPENSIVE, budget, Arc::clone(&memory));
        assert!(older.within(Duration::from_millis(500)).is_none());
        let younger = ask(&d, CHEAP, budget, memory);
        assert!(
            younger.within(Duration::from_secs(3)).is_none(),
            "memory above the headroom that the older waiter still needs is not spent by a younger one"
        );
        available.store(
            headroom + EXPENSIVE.footprint_units() * REMOTE_CLIENT_MEMORY_UNIT_KIB,
            Ordering::SeqCst,
        );
        let held = older
            .within(Duration::from_secs(6))
            .expect("the older waiter is admitted once its footprint fits");
        assert!(younger.within(Duration::from_millis(500)).is_none());
        drop(held);
        drop(younger);
    }

    /// Run `body` in a child of this test binary, so the process-wide workspace-root binding it
    /// makes is that child's alone.
    fn in_child_process(test: &str, body: impl FnOnce()) {
        const CHILD: &str = "GUNBC_REMOTE_CLIENT_SLOTS_TEST_CHILD";
        if std::env::var_os(CHILD).is_some() {
            body();
            return;
        }
        let out = std::process::Command::new(std::env::current_exe().unwrap())
            .args([test, "--exact", "--nocapture", "--test-threads=1"])
            .env(CHILD, "1")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "the child running {test} failed:\n{}\n{}",
            String::from_utf8_lossy(&out.stdout),
            String::from_utf8_lossy(&out.stderr)
        );
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("test result: ok. 1 passed"),
            "the child must run {test} itself, not match nothing and pass:\n{}",
            String::from_utf8_lossy(&out.stdout)
        );
    }

    fn git(repo: &Path, args: &[&str]) -> String {
        let out = std::process::Command::new("git")
            .arg("-C")
            .arg(repo)
            .args(args)
            .env("GIT_AUTHOR_NAME", "t")
            .env("GIT_AUTHOR_EMAIL", "t@t")
            .env("GIT_COMMITTER_NAME", "t")
            .env("GIT_COMMITTER_EMAIL", "t@t")
            .output()
            .unwrap();
        assert!(
            out.status.success(),
            "git {args:?}: {}",
            String::from_utf8_lossy(&out.stderr)
        );
        String::from_utf8_lossy(&out.stdout).trim().to_string()
    }

    /// A one-module repository whose entry reads a `data` row, so an evaluation leaves a cached row
    /// behind it.
    fn one_module_slice() -> (
        PathBuf,
        super::super::resolved_program_store::BinarySourceSlice,
    ) {
        use super::super::resolved_program_store::{BinarySourceRevision, BinarySourceSlice};
        let repo = scratch("slice-repo");
        git(&repo, &["init", "-q"]);
        std::fs::create_dir_all(repo.join("dag")).unwrap();
        std::fs::write(
            repo.join("dag/carried.dag"),
            "module carried\n\ndata answer: Int = 41\n\nfn main() -> Int {\n  answer + 1\n}\n",
        )
        .unwrap();
        git(&repo, &["add", "dag"]);
        git(&repo, &["commit", "-q", "-m", "slice"]);
        let slice = BinarySourceSlice {
            revision: BinarySourceRevision::Commit {
                commit: git(&repo, &["rev-parse", "HEAD"]),
            },
            roots: vec![("dag".to_string(), git(&repo, &["rev-parse", "HEAD:dag"]))],
            closure: "carried-fixture".to_string(),
        };
        (repo, slice)
    }

    fn scratch_site(d: &Path) -> RemoteClientAdmissionSite {
        RemoteClientAdmissionSite {
            dir: Some(d.to_path_buf()),
            budget: 4 * EXPENSIVE.footprint_units(),
            memory: Box::new(roomy),
            verb: "t".to_string(),
        }
    }

    #[test]
    fn a_test_invocations_labels_are_one_dispatch_and_a_compiles_entries_are_one_each() {
        let labels: Vec<String> = [
            "//test/claim/a_witness:f",
            "//test/claim/a_witness:g",
            "//test/claim/b_witness:all",
        ]
        .iter()
        .map(|l| l.to_string())
        .collect();
        assert_eq!(
            remote_dispatch_batches("test", &labels),
            vec!["//test/claim/a_witness:f\n//test/claim/a_witness:g\n//test/claim/b_witness:all".to_string()],
            "two claims of one witness and a third label are one dispatch, so the invocation asks for one snapshot and one set of requests"
        );
        assert_eq!(
            remote_dispatch_batches("compile", &labels),
            labels,
            "a compile request names one entry, so each operand is its own dispatch"
        );
    }

    #[test]
    fn a_later_operand_refused_leaves_no_charge_and_no_operand_sees_anothers_state() {
        in_child_process(
            "cli_run::remote_client_slots::tests::a_later_operand_refused_leaves_no_charge_and_no_operand_sees_anothers_state",
            || {
                let d = scratch("batch");
                let site = scratch_site(&d);
                let (repo, slice) = one_module_slice();
                let targets: Vec<String> = ["first", "second", "third"]
                    .iter()
                    .map(|t| t.to_string())
                    .collect();
                let mut seen: Vec<(String, usize, u64)> = Vec::new();
                let mut loads = 0;
                let answer = run_charged_batch(
                    &targets,
                    &site,
                    CHEAP,
                    |before_resolve| {
                        loads += 1;
                        let (graph, ctx, _) = super::super::load_entry_from_binary_slice(
                            &repo,
                            &slice,
                            &["dag".to_string()],
                            "dag/carried.dag",
                            &["carried.main".to_string()],
                            crate::v1_interpreter::ExecutionMode::Hermetic,
                            None,
                            before_resolve,
                        )
                        .map_err(|cause| RemoteClientUnavailable::ClientLoadRefused {
                            detail: cause.to_string(),
                        })?;
                        std::mem::forget(graph);
                        Ok(ctx)
                    },
                    || Ok(()),
                    |ctx, target| {
                        seen.push((
                            target.to_string(),
                            ctx.cached_data_rows(),
                            charged_units(&d).unwrap(),
                        ));
                        super::super::run_named_function(ctx, "carried.main", &[]).map_err(
                            |err| RemoteClientUnavailable::ClientRunRefused {
                                detail: format!("{err:?}"),
                            },
                        )?;
                        assert!(
                            ctx.cached_data_rows() > 0,
                            "the operand's evaluation cached the data row it read"
                        );
                        if target == "third" {
                            Err(RemoteClientUnavailable::ClientRunRefused {
                                detail: "refused at the third operand".to_string(),
                            })
                        } else {
                            Ok(0)
                        }
                    },
                );
                assert_eq!(
                    answer,
                    Err((
                        "third",
                        RemoteClientUnavailable::ClientRunRefused {
                            detail: "refused at the third operand".to_string()
                        }
                    ))
                );
                assert_eq!(loads, 1, "three operands are one load");
                let resolve = EXPENSIVE.footprint_units();
                assert_eq!(
                    seen,
                    vec![
                        ("first".to_string(), 0, resolve),
                        ("second".to_string(), 0, resolve),
                        ("third".to_string(), 0, resolve),
                    ],
                    "each operand starts from no cached state, and the one load is charged once, as the resolve it was"
                );
                assert_eq!(
                    charged_units(&d).unwrap(),
                    0,
                    "the refused request left no charge behind"
                );
                assert_eq!(older_live_waiters(&d, WaitPlace { ticket: u64::MAX }), Ok(0));
                let refused_load = run_charged_batch(
                    &targets,
                    &site,
                    CHEAP,
                    |_| {
                        Err(RemoteClientUnavailable::ClientLoadRefused {
                            detail: "no program".to_string(),
                        })
                    },
                    || Ok(()),
                    |_, _| Ok(0),
                );
                assert!(matches!(
                    refused_load,
                    Err(("first", RemoteClientUnavailable::ClientLoadRefused { .. }))
                ));
                assert_eq!(
                    charged_units(&d).unwrap(),
                    0,
                    "a refused load leaves no charge behind"
                );
            },
        );
    }

    fn load_refusal(asked: &mut u32, answer: Result<(), String>) -> String {
        use super::super::resolved_program_store::{BinarySourceRevision, BinarySourceSlice};
        let zero = "0".repeat(40);
        let slice = BinarySourceSlice {
            revision: BinarySourceRevision::Commit {
                commit: zero.clone(),
            },
            roots: vec![("dag".to_string(), zero)],
            closure: "fixture".to_string(),
        };
        let repo = scratch("no-repo");
        let loaded = super::super::load_entry_from_binary_slice(
            &repo,
            &slice,
            &["dag".to_string()],
            "dag/fixture.dag",
            &["fixture.main".to_string()],
            crate::v1_interpreter::ExecutionMode::Hermetic,
            None,
            &mut || {
                *asked += 1;
                answer.clone()
            },
        );
        match loaded {
            Ok(_) => panic!("a slice of a repository that does not exist cannot load"),
            Err(cause) => cause.to_string(),
        }
    }

    #[test]
    fn the_resolve_arm_is_charged_before_it_exports_and_a_refused_charge_stops_the_load() {
        let mut asked = 0;
        let refused = load_refusal(&mut asked, Err("the budget refused".to_string()));
        assert_eq!(asked, 1, "the resolve arm asks for its charge exactly once");
        assert!(
            refused.contains("not admitted") && refused.contains("the budget refused"),
            "{refused}"
        );
        let mut asked = 0;
        let went_on = load_refusal(&mut asked, Ok(()));
        assert_eq!(asked, 1);
        assert!(
            !went_on.contains("not admitted"),
            "an admitted resolve goes on to the export, which is what fails here: {went_on}"
        );
    }

    #[test]
    fn a_charge_that_covers_a_later_label_is_reused_and_a_larger_one_extends_it() {
        let d = scratch("labels");
        let budget = 4 * EXPENSIVE.footprint_units();
        let first = now_charge(&d, CHEAP, budget);
        let again = charge(&d, first, CHEAP, budget, &roomy, "t", |_| {}).unwrap();
        assert_eq!(
            again.units(),
            CHEAP.footprint_units(),
            "the held charge is reused"
        );
        assert_eq!(charged_units(&d).unwrap(), CHEAP.footprint_units());
        let grown = charge(&d, again, EXPENSIVE, budget, &roomy, "t", |_| {}).unwrap();
        assert_eq!(grown.units(), EXPENSIVE.footprint_units());
        assert_eq!(
            charged_units(&d).unwrap(),
            EXPENSIVE.footprint_units(),
            "the grown charge holds its whole footprint and nothing beside it"
        );
    }

    #[test]
    fn clients_upgrading_a_full_budget_to_resolves_do_not_deadlock() {
        let d = scratch("upgrade");
        let budget = EXPENSIVE.footprint_units();
        assert_eq!(
            budget,
            2 * CHEAP.footprint_units(),
            "two stored loads fill it"
        );
        let older = now_charge(&d, CHEAP, budget);
        let younger = now_charge(&d, CHEAP, budget);
        let upgrade = |held: ClientCharge| {
            let (tx, rx) = mpsc::channel();
            let dir = d.clone();
            std::thread::spawn(move || {
                let grown = charge(&dir, held, EXPENSIVE, budget, &roomy, "t", |_| {}).unwrap();
                let _ = tx.send(grown);
            });
            rx
        };
        let older = upgrade(older);
        let younger = upgrade(younger);
        let first = older
            .recv_timeout(Duration::from_secs(6))
            .expect("a client that releases what it holds before it waits lets the oldest grow");
        assert!(younger.recv_timeout(Duration::from_millis(500)).is_err());
        drop(first);
        assert!(younger.recv_timeout(Duration::from_secs(6)).is_ok());
    }

    #[test]
    fn the_headroom_layer_holds_a_client_that_fits_the_budget() {
        let d = scratch("headroom");
        let installed = crate::remote_client_admission_generated::REMOTE_CLIENT_BASIS_INSTALLED_KIB;
        let headroom =
            crate::remote_client_admission_generated::remote_client_headroom_kib(installed);
        let available = Arc::new(AtomicU64::new(headroom));
        let reading = Arc::clone(&available);
        let memory = Arc::new(move || {
            Ok(HostMemory {
                installed_kib: installed,
                available_kib: reading.load(Ordering::SeqCst),
            })
        });
        let budget = remote_client_budget_units(installed);
        let client = ask(&d, CHEAP, budget, memory);
        assert!(client.within(Duration::from_millis(500)).is_none());
        assert!(client
            .lines
            .lock()
            .unwrap()
            .iter()
            .any(|l| l.contains("headroom")));
        available.store(headroom + 4 * 1024 * 1024, Ordering::SeqCst);
        assert!(client.within(Duration::from_secs(6)).is_some());
    }

    #[test]
    fn the_basis_host_derives_its_ruled_budget() {
        let installed = crate::remote_client_admission_generated::REMOTE_CLIENT_BASIS_INSTALLED_KIB;
        assert_eq!(
            remote_client_budget_units(installed) * REMOTE_CLIENT_MEMORY_UNIT_KIB,
            crate::remote_client_admission_generated::REMOTE_CLIENT_BASIS_BUDGET_KIB
        );
        assert_eq!(
            crate::remote_client_admission_generated::remote_client_headroom_kib(installed),
            crate::remote_client_admission_generated::REMOTE_CLIENT_BASIS_HEADROOM_KIB
        );
    }

    #[test]
    fn a_waiting_marker_whose_holder_is_gone_is_not_counted() {
        let d = scratch("wait");
        let gone = WaitPlace { ticket: 1 };
        std::fs::write(d.join(wait_name(gone, 6)), b"").unwrap();
        let mine = WaitPlace { ticket: 9 };
        assert_eq!(older_live_waiters(&d, mine), Ok(0));
        assert!(!d.join(wait_name(gone, 6)).exists());
        let live = open_lock(&d.join(wait_name(WaitPlace { ticket: 2 }, 6))).unwrap();
        live.try_lock().unwrap();
        assert_eq!(older_live_waiters(&d, mine), Ok(1));
        assert_eq!(older_live_waiters(&d, WaitPlace { ticket: 1 }), Ok(0));
    }

    #[test]
    fn a_slot_count_clients_held_wait_file_is_not_a_waiter_ahead() {
        let d = scratch("old-wait");
        let old = open_lock(&d.join("wait-120-1798411698747165750.lock")).unwrap();
        old.try_lock().unwrap();
        assert_eq!(
            older_live_waiters(&d, WaitPlace { ticket: 121 }),
            Ok(0),
            "an old client's wait-<pid>-<nanos> file is not a ticket, so it holds nothing ahead"
        );
        let admitted = now_charge(&d, CHEAP, 4 * EXPENSIVE.footprint_units());
        assert_eq!(admitted.units(), CHEAP.footprint_units());
        assert!(
            d.join("wait-120-1798411698747165750.lock").exists(),
            "a file of the other kind is never removed as a stale ticket"
        );
    }

    #[test]
    fn a_ticket_named_file_that_is_not_a_ticket_refuses_and_names_itself() {
        for bad in [
            "ticket-120-1798411698747165750.lock",
            "ticket-00000000000000000120-0.lock",
            "ticket-00000000000000000120-13.lock",
            "ticket-0000000000000000012x-6.lock",
            "ticket-00000000000000000120.lock",
        ] {
            let d = scratch("bad-ticket");
            std::fs::write(d.join(bad), b"").unwrap();
            let refused = older_live_waiters(&d, WaitPlace { ticket: 121 })
                .expect_err(&format!("{bad} must refuse, not be guessed"));
            assert!(
                refused.contains(bad) && refused.contains("nothing is admitted"),
                "{refused}"
            );
        }
        assert_eq!(
            parse_wait_name("ticket-00000000000000000120-12.lock"),
            Some(Ok((WaitPlace { ticket: 120 }, 12)))
        );
    }

    #[test]
    fn accounting_that_does_not_fit_a_count_refuses_rather_than_panicking_or_saturating() {
        let installed = crate::remote_client_admission_generated::REMOTE_CLIENT_BASIS_INSTALLED_KIB;
        let phantom = 1_798_411_698_747_165_750;
        assert_eq!(
            remote_client_admission(6, 160, phantom, 0, u64::MAX, installed),
            Err(crate::remote_client_admission_generated::RemoteClientAccountingOverflow {
                need: 6,
                charged: phantom,
            }),
            "(charged + 6) units of 128 MiB is past u64 KiB: refused, where saturating waited on a wrong figure"
        );
        assert!(
            remote_client_admission(6, 160, u64::MAX, 0, u64::MAX, installed).is_err(),
            "a sum of counts past u64 refuses"
        );
        assert_eq!(
            remote_client_admission(6, 160, 0, 0, 1 << 40, installed),
            Ok(RemoteClientAdmission::Admitted { charged: 6 })
        );
        assert_eq!(
            mib(phantom),
            u128::from(phantom) * 128,
            "the report's MiB is exact, never a trap"
        );
    }

    #[test]
    fn the_decision_answers_every_shared_case_as_the_dag_rule_does() {
        let cases = crate::remote_client_admission_generated::REMOTE_CLIENT_ADMISSION_PARITY;
        assert!(cases.len() >= 10, "the shared table is not empty");
        for c in cases {
            assert_eq!(
                remote_client_admission(
                    c.need,
                    c.budget,
                    c.charged,
                    c.older,
                    c.available_kib,
                    c.installed_kib
                ),
                Ok(c.expected),
                "{}: the seed's decision differs from gunbc.compute.remote_client_admission",
                c.name
            );
        }
    }

    #[test]
    fn a_younger_client_is_not_admitted_into_memory_an_older_waiter_is_waiting_for() {
        let d = scratch("headroom-interleave");
        let installed = crate::remote_client_admission_generated::REMOTE_CLIENT_BASIS_INSTALLED_KIB;
        let headroom =
            crate::remote_client_admission_generated::remote_client_headroom_kib(installed);
        let units = |n: u64| n * REMOTE_CLIENT_MEMORY_UNIT_KIB;
        let e = EXPENSIVE.footprint_units();
        let c = CHEAP.footprint_units();
        // The host's available memory falls as admitted clients take their footprint.
        let free = Arc::new(AtomicU64::new(headroom + units(e - 1)));
        let (reading, dir) = (Arc::clone(&free), d.clone());
        let memory: Arc<dyn Fn() -> Result<HostMemory, String> + Send + Sync> =
            Arc::new(move || {
                Ok(HostMemory {
                    installed_kib: installed,
                    available_kib: reading.load(Ordering::SeqCst) - units(charged_units(&dir)?),
                })
            });
        let budget = remote_client_budget_units(installed);
        let older = ask(&d, EXPENSIVE, budget, Arc::clone(&memory));
        assert!(
            older.within(Duration::from_millis(300)).is_none(),
            "one unit short of the older client's footprint: it waits"
        );
        free.store(headroom + units(e + c), Ordering::SeqCst);
        let younger = ask(&d, CHEAP, budget, memory);
        assert!(
            younger.within(Duration::from_millis(300)).is_none(),
            "the memory has risen while the older client sleeps between polls; the younger one is not admitted into it"
        );
        let held = older
            .within(Duration::from_secs(6))
            .expect("the older client is admitted at its next poll");
        drop(held);
        assert!(younger.within(Duration::from_secs(6)).is_some());
    }

    #[test]
    fn a_growing_charge_keeps_its_units_until_it_holds_the_admission_lock() {
        let d = scratch("grow-race");
        let budget = EXPENSIVE.footprint_units();
        let held = now_charge(&d, CHEAP, budget);
        let admit = open_lock(&d.join(ADMIT_LOCK)).unwrap();
        admit.lock().unwrap();
        let (tx, rx) = mpsc::channel();
        let dir = d.clone();
        std::thread::spawn(move || {
            let grown = charge(&dir, held, EXPENSIVE, budget, &roomy, "t", |_| {}).unwrap();
            let _ = tx.send(grown);
        });
        std::thread::sleep(Duration::from_millis(300));
        assert_eq!(
            charged_units(&d).unwrap(),
            CHEAP.footprint_units(),
            "a client that cannot yet register its place has released nothing a younger one could take"
        );
        admit.unlock().unwrap();
        drop(admit);
        let grown = rx
            .recv_timeout(Duration::from_secs(6))
            .expect("the growing client is admitted to its whole footprint");
        assert_eq!(grown.units(), EXPENSIVE.footprint_units());
        let younger = ask(&d, CHEAP, budget, Arc::new(roomy));
        assert!(younger.within(Duration::from_millis(500)).is_none());
        drop(grown);
        assert!(younger.within(Duration::from_secs(6)).is_some());
    }

    #[test]
    fn an_unreadable_admission_directory_refuses_rather_than_counting_as_empty() {
        let d = scratch("unreadable");
        let not_a_dir = d.join("units");
        std::fs::write(&not_a_dir, b"").unwrap();
        for refused in [
            charged_units(&not_a_dir).expect_err("charged"),
            older_live_waiters(&not_a_dir, WaitPlace { ticket: 9 }).expect_err("older"),
        ] {
            assert!(
                refused.contains(&not_a_dir.display().to_string())
                    && refused.contains("nothing is admitted"),
                "{refused}"
            );
        }
    }

    #[test]
    fn a_unit_or_ticket_that_cannot_be_opened_refuses_rather_than_being_skipped() {
        let d = scratch("unopenable-unit");
        let unit = unit_path(&d, 3);
        std::fs::create_dir(&unit).unwrap();
        let refused = charged_units(&d).expect_err("a unit that cannot be opened is not free");
        assert!(refused.contains(&unit.display().to_string()), "{refused}");
        let d = scratch("unopenable-ticket");
        let ticket = d.join(wait_name(WaitPlace { ticket: 2 }, 6));
        std::fs::create_dir(&ticket).unwrap();
        let refused = older_live_waiters(&d, WaitPlace { ticket: 9 })
            .expect_err("a ticket that cannot be opened is not absent");
        assert!(
            refused.contains(&ticket.display().to_string())
                && refused.contains("nothing is admitted"),
            "{refused}"
        );
    }

    #[test]
    fn meminfo_is_read_and_a_missing_field_refuses() {
        let text = "MemTotal:       131166556 kB\nMemFree:  1 kB\nMemAvailable:   80000000 kB\n";
        assert_eq!(
            parse_meminfo(text),
            Ok(HostMemory {
                installed_kib: 131166556,
                available_kib: 80000000
            })
        );
        assert!(parse_meminfo("MemTotal: 5 kB\n").is_err());
        assert!(parse_meminfo("MemTotal: lots kB\nMemAvailable: 1 kB\n").is_err());
    }

    #[test]
    fn a_retired_count_variable_refuses_rather_than_silently_meaning_nothing() {
        assert_eq!(retired_count_env(&|_: &str| None), None);
        assert_eq!(
            retired_count_env(
                &|n: &str| (n == "GUNBC_REMOTE_CLIENT_SLOTS").then(|| "12".to_string())
            ),
            Some("GUNBC_REMOTE_CLIENT_SLOTS")
        );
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
