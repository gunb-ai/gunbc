//! Local admission for the remote-build client (the `gunbc test` claim route and the remote routes that share its client).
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

use crate::gunbc_cli_dispatch_surface::gunbc_cli_test_command;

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

/// Where a `.dag`-backed CLI verb's program is resolved from: the realization of
/// `gunbc.cli_dispatch_surface::CliBootstrapSourceOrigin`.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum BootstrapSourceOrigin {
    CallerWorktree,
    RunningBinary,
}

/// Table/data-driven specification for a `.dag`-backed CLI verb (`build`, `converge`, or
/// default remote execution).
pub struct DagVerbSpec<'a> {
    pub origin: BootstrapSourceOrigin,
    pub source_roots: &'a [String],
    pub entry_path: &'a str,
    pub declaration_module: &'a str,
    pub declaration_name: &'a str,
    pub public_operands: Vec<(String, String)>,
    pub receipt_parameter: &'a str,
    pub receipt_root: &'a str,
}

const REMOTE_BUILD_CLIENT_MODULE: &str = "gunbc.compute.remote_build_client";
const REMOTE_BUILD_CLIENT_ENTRY_DECL: &str = "remote_build_operator_cli_entry";
const REMOTE_BUILD_RECEIPT_ROOT: &str = ".gunbc-remote-receipts";
const REMOTE_BUILD_IDENTITY_ENV: &str = "GUNBC_REMOTE_BUILD_IDENTITY_FILE";
const REMOTE_BUILD_IDENTITY_HOME_REL: &str = ".ssh/gunbc-remote-build";

pub fn run_bootstrap_dag_operation(
    source_roots: &[String],
    entry_path: &str,
    declaration_module: &str,
    declaration_name: &str,
    public_operands: Vec<(String, String)>,
    receipt_parameter: &str,
    receipt_root: &str,
) -> ! {
    execute_dag_verb(DagVerbSpec {
        origin: BootstrapSourceOrigin::CallerWorktree,
        source_roots,
        entry_path,
        declaration_module,
        declaration_name,
        public_operands,
        receipt_parameter,
        receipt_root,
    })
}

pub fn run_bootstrap_dag_operation_from_running_binary(
    source_roots: &[String],
    entry_path: &str,
    declaration_module: &str,
    declaration_name: &str,
    public_operands: Vec<(String, String)>,
    receipt_parameter: &str,
    receipt_root: &str,
) -> ! {
    execute_dag_verb(DagVerbSpec {
        origin: BootstrapSourceOrigin::RunningBinary,
        source_roots,
        entry_path,
        declaration_module,
        declaration_name,
        public_operands,
        receipt_parameter,
        receipt_root,
    })
}

/// The word a local-admission line carries for this client. The branch that admits it is keyed on
/// the module, not the operation, and `gunbc.compute.remote_build_client` hosts the compile
/// operation, the test operation and the declared-operation rows alike -- so the word cannot be a
/// constant: it comes from the `operation` operand the client was dispatched with, the one
/// `remote_build_operator_cli_entry` takes. A test run or a declared row names the command its own
/// declaration spells (`gunbc.cli_dispatch_surface::gunbc_cli_test_command`); any other operation,
/// and a dispatch that carried no operation at all, names the route rather than a command nobody
/// asked for. `main.rs` `RemoteVerb` is what supplies this operand ("test", "compile").
fn remote_client_command(public_operands: &[(String, String)]) -> String {
    match public_operands
        .iter()
        .find(|(name, _)| name == "operation")
        .map(|(_, value)| value.as_str())
    {
        Some(operation) if operation == "test" => gunbc_cli_test_command(),
        _ => "remote-build client".to_string(),
    }
}

/// One place renders a refused local admission: `<command>: REFUSED: <cause>`. The command is
/// already complete, so no call site may prefix it with the binary name a second time.
fn remote_client_refusal_line(command: &str, why: &str) -> String {
    format!("{command}: REFUSED: {why}")
}

fn exit_without_teardown(status: i32) -> ! {
    use std::io::Write;
    let _ = std::io::stdout().flush();
    let _ = std::io::stderr().flush();
    unsafe { libc::_exit(status) }
}

pub fn execute_dag_verb(mut spec: DagVerbSpec<'_>) -> ! {
    let Some(seed_identity) = super::SEED_BUILD_IDENTITY.get().copied() else {
        eprintln!(
            "REFUSED: no seed build identity was bound before dispatch, so a bootstrap receipt could not name the seed that ran it"
        );
        std::process::exit(2);
    };
    if spec.source_roots.is_empty()
        || spec.entry_path.is_empty()
        || spec.declaration_module.is_empty()
    {
        eprintln!("REFUSED: known bootstrap operation has an incomplete modeled binding");
        std::process::exit(2);
    }
    let _remote_client_slots = if spec.declaration_module == REMOTE_BUILD_CLIENT_MODULE {
        let command = remote_client_command(&spec.public_operands);
        match admit_remote_client(&command) {
            Ok(slots) => slots,
            Err(why) => {
                eprintln!("{}", remote_client_refusal_line(&command, &why));
                std::process::exit(2);
            }
        }
    } else {
        None
    };
    let receipt_path = match bootstrap_invocation_receipt_path(spec.receipt_root) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("REFUSED: {error}");
            std::process::exit(1);
        }
    };
    let receipt_path = receipt_path.to_string_lossy().into_owned();
    spec.public_operands
        .push((spec.receipt_parameter.to_string(), receipt_path.clone()));
    let qualified_declaration = format!("{}.{}", spec.declaration_module, spec.declaration_name);
    let store = match super::resolved_program_store_beside_running_binary() {
        Ok(store) => store,
        Err(cause) => {
            eprintln!(
                "REFUSED: bootstrap operation at `{}`: {cause}",
                spec.entry_path
            );
            std::process::exit(cause.exit_status());
        }
    };
    let loaded = match spec.origin {
        BootstrapSourceOrigin::CallerWorktree => {
            if let Err(cause) = super::bind_process_workspace_root(spec.source_roots) {
                eprintln!(
                    "REFUSED: bootstrap operation at `{}`: {cause}",
                    spec.entry_path
                );
                std::process::exit(2);
            }
            super::load_entry_for_functions(
                &super::EntrySession::per_entry(spec.source_roots),
                super::ProgramEntry::Path(spec.entry_path),
                std::slice::from_ref(&qualified_declaration),
                crate::v1_interpreter::ExecutionMode::Wet,
                store.as_deref(),
                None,
            )
        }
        BootstrapSourceOrigin::RunningBinary => {
            let (repo, slice) = match super::running_binary_source_slice(
                seed_identity,
                spec.source_roots,
            ) {
                Ok(found) => found,
                Err(cause) => {
                    eprintln!(
                            "REFUSED: bootstrap operation `{qualified_declaration}` runs from the running \
                             binary's sources and could not read them: {cause}. Nothing was resolved or \
                             sent"
                        );
                    std::process::exit(2);
                }
            };
            super::load_entry_from_binary_slice(
                &repo,
                &slice,
                spec.source_roots,
                spec.entry_path,
                std::slice::from_ref(&qualified_declaration),
                crate::v1_interpreter::ExecutionMode::Wet,
                store.as_deref(),
            )
        }
    };
    let (graph, ctx) = match loaded {
        Ok((graph, ctx, _subject)) => (graph, ctx),
        Err(cause) => {
            let what = match cause {
                super::LoadEntryRefusal::Resolve(_) => "resolve failed",
                super::LoadEntryRefusal::Store(_) | super::LoadEntryRefusal::WrongAccount(_) => {
                    "refused"
                }
            };
            eprintln!(
                "REFUSED: bootstrap operation {what} at `{}`: {cause}",
                spec.entry_path
            );
            std::process::exit(cause.exit_status());
        }
    };
    let terminal = match super::run_named_function(
        &ctx,
        &qualified_declaration,
        &spec.public_operands,
    ) {
        Ok(value) => super::classify_exit(&value, &ctx),
        Err(super::NamedFunctionRefusal::FunctionAbsent) => {
            std::mem::forget(ctx);
            std::mem::forget(graph);
            eprintln!(
                "REFUSED: bound bootstrap declaration `{qualified_declaration}` \
                 is absent from `{}`",
                spec.entry_path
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
                "BOOTSTRAP-RECEIPT seed={seed_identity} entry={} \
                 declaration={}.{} \
                 class=BootstrapSuccessorOperation terminal=ExitSuccess",
                spec.entry_path, spec.declaration_module, spec.declaration_name
            );
            exit_without_teardown(0);
        }
        super::ExitClass::Failure { code, reason } => {
            let status = if code == 0 { 1 } else { code };
            eprintln!(
                "BOOTSTRAP-RECEIPT seed={seed_identity} entry={} \
                 declaration={}.{} \
                 class=BootstrapSuccessorOperation terminal=ExitFailure({status}){}",
                spec.entry_path,
                spec.declaration_module,
                spec.declaration_name,
                reason
                    .map(|text| format!(" reason={text}"))
                    .unwrap_or_default()
            );
            exit_without_teardown(status);
        }
        super::ExitClass::NotProcessExit { type_name } => {
            eprintln!(
                "REFUSED: bootstrap declaration `{}.{}` \
                 returned `{type_name}`, not ProcessExit",
                spec.declaration_module, spec.declaration_name
            );
            exit_without_teardown(2);
        }
    }
}

/// Outcome of sending a `gunbc test` request to a remote-build serving host.
///
/// There is no third arm that runs the request here: when the remote client cannot be asked at
/// all, the answer is a typed refusal with its receipt (operator ruling 2026-12-20: `gunbc test`
/// never falls back to local execution; `--wet` and `--record` are the local routes).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RemoteDispatchOutcome {
    /// The remote client ran and decided the terminal: its receipt and reason are printed and the
    /// process exits with `status`. A walk that found no host free is one of these -- the client's
    /// own typed not-sent answer, carrying its own receipt.
    Completed { status: i32 },
    /// The remote client could not be asked: nothing was sent and nothing ran here.
    Refused { cause: RemoteClientUnavailable },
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

/// Run `operation` (`"test"` or `"compile"`) for `target` on a remote-build serving host in-process, through the
/// remote client's own entry, with `host` as its pin (empty: the client walks the roster). The pin
/// is read by the client (`gunbc.compute.remote_build` `remote_build_host_pin`), never here.
/// The program the remote client runs: one entry function, read from the running binary's own
/// sources under these roots. `try_remote_dag_operation` loads it on every dispatch and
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
    let (repo, slice) = super::running_binary_source_slice(seed_identity, &program.source_roots)?;
    let functions = std::slice::from_ref(&program.qualified_declaration);
    let (graph, ctx, _subject) = super::load_entry_from_binary_slice(
        &repo,
        &slice,
        &program.source_roots,
        &program.entry_path,
        functions,
        crate::v1_interpreter::ExecutionMode::Hermetic,
        Some(&root),
    )
    .map_err(|cause| cause.to_string())?;
    std::mem::forget(ctx);
    std::mem::forget(graph);
    super::binary_slice_stored_key(
        &root,
        &slice,
        &program.source_roots,
        &program.entry_path,
        functions,
    )
}

pub fn try_remote_dag_operation(
    operation: &str,
    target: &str,
    host: &str,
) -> RemoteDispatchOutcome {
    let refused = |cause| RemoteDispatchOutcome::Refused { cause };
    let env = |name: &str| std::env::var(name).ok();
    let Some(identity_path) = remote_identity_file_from_env(&env) else {
        return refused(RemoteClientUnavailable::IdentityUnconfigured);
    };
    if !identity_path.is_file() {
        return refused(RemoteClientUnavailable::IdentityFileAbsent {
            path: identity_path.display().to_string(),
        });
    }
    let Some(seed_identity) = super::SEED_BUILD_IDENTITY.get().copied() else {
        return refused(RemoteClientUnavailable::SeedIdentityUnbound);
    };
    let _remote_client_slots = match admit_remote_client(&format!("gunbc {operation} (remote)")) {
        Ok(slots) => slots,
        Err(detail) => return refused(RemoteClientUnavailable::ClientSlotRefused { detail }),
    };
    let receipt_path = match bootstrap_invocation_receipt_path(REMOTE_BUILD_RECEIPT_ROOT) {
        Ok(path) => path.to_string_lossy().into_owned(),
        Err(detail) => return refused(RemoteClientUnavailable::ReceiptPathRefused { detail }),
    };
    let program = match RemoteClientProgram::of_running_binary() {
        Ok(program) => program,
        Err(detail) => return refused(RemoteClientUnavailable::ClientSourceUnresolved { detail }),
    };
    let qualified_declaration = program.qualified_declaration.clone();
    let store = match super::resolved_program_store_beside_running_binary() {
        Ok(store) => store,
        Err(cause) => {
            return refused(RemoteClientUnavailable::ClientSourceUnresolved {
                detail: cause.to_string(),
            })
        }
    };
    let (repo, slice) =
        match super::running_binary_source_slice(seed_identity, &program.source_roots) {
            Ok(found) => found,
            Err(detail) => {
                return refused(RemoteClientUnavailable::ClientSourceUnresolved { detail })
            }
        };
    let (graph, ctx, _subject) = match super::load_entry_from_binary_slice(
        &repo,
        &slice,
        &program.source_roots,
        &program.entry_path,
        std::slice::from_ref(&qualified_declaration),
        crate::v1_interpreter::ExecutionMode::Wet,
        store.as_deref(),
    ) {
        Ok(loaded) => loaded,
        Err(cause) => {
            return refused(RemoteClientUnavailable::ClientLoadRefused {
                detail: cause.to_string(),
            })
        }
    };
    let operands = vec![
        ("operation".to_string(), operation.to_string()),
        ("target".to_string(), target.to_string()),
        ("identity_file".to_string(), String::new()),
        ("host".to_string(), host.to_string()),
        ("isolation".to_string(), String::new()),
        ("wait_bound".to_string(), String::new()),
        ("receipt_path".to_string(), receipt_path.clone()),
    ];
    let terminal = match super::run_named_function(&ctx, &qualified_declaration, &operands) {
        Ok(value) => super::classify_exit(&value, &ctx),
        Err(err) => {
            std::mem::forget(ctx);
            std::mem::forget(graph);
            return refused(RemoteClientUnavailable::ClientRunRefused {
                detail: format!("{err:?}"),
            });
        }
    };
    std::mem::forget(ctx);
    std::mem::forget(graph);
    let receipt = std::fs::read_to_string(&receipt_path).unwrap_or_default();
    if !receipt.is_empty() {
        print!("{receipt}");
        if !receipt.ends_with('\n') {
            println!();
        }
    }
    match terminal {
        super::ExitClass::Success => RemoteDispatchOutcome::Completed { status: 0 },
        super::ExitClass::Failure { code, reason } => {
            if let Some(text) = reason.filter(|text| !text.is_empty()) {
                eprintln!("{text}");
            }
            RemoteDispatchOutcome::Completed {
                status: if code == 0 { 1 } else { code },
            }
        }
        super::ExitClass::NotProcessExit { type_name } => {
            refused(RemoteClientUnavailable::ClientNotProcessExit { type_name })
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

    /// The command a person was told to run appears in its own refusal exactly once. The retired
    /// call site prefixed the declared command with the binary name a second time, which rendered
    /// as `gunbc gunbc test: REFUSED:`. The word also comes from the operation the client was
    /// dispatched with: a client that was not asked to run a test does not call itself `gunbc test`.
    #[test]
    fn a_refused_local_admission_names_one_command_exactly_once() {
        let cases = [
            (
                vec![("operation".to_string(), "test".to_string())],
                gunbc_cli_test_command(),
            ),
            (
                vec![("operation".to_string(), "compile".to_string())],
                "remote-build client".to_string(),
            ),
            (vec![], "remote-build client".to_string()),
        ];
        for (operands, command) in cases {
            assert_eq!(
                remote_client_command(&operands),
                command,
                "the word comes from the operation the client was dispatched with"
            );
            let line = remote_client_refusal_line(&command, "no local client slot is free");
            assert!(line.starts_with(&format!("{command}: REFUSED: ")), "{line}");
            assert_eq!(line.matches(command.as_str()).count(), 1, "{line}");
            assert_eq!(
                line.matches("gunbc ").count(),
                usize::from(command.starts_with("gunbc ")),
                "{line}"
            );
        }
    }
}
