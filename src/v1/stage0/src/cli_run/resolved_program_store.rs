//! THE RESOLVED-PROGRAM STORE OF `gunbc run` (roadmap node demand-serve-program-image,
//! gunbc.design_ruling::resolved_program_reuse_operator_ruled_2026_12_05, hold lifted by
//! gunbc.design_ruling::resolved_program_store_host_wiring_hold_lifted_2026_12_09; the store's place
//! beside the binary is gunbc.design_ruling::resolved_program_store_beside_the_binary_operator_ruled_2026_12_10).
//!
//! Every `gunbc run` resolves its entry closure before it evaluates anything, and the
//! recurring-failure row `gunbc.recurring_failure_mode`
//! `gunbc_run_pays_a_large_fixed_pre_entry_cost_per_invocation` measured that pre-entry resolve at
//! about 175 of 176 s for the roadmap serve entry. The ruling stores the RESOLVED PROGRAM once and
//! reuses it across invocations, keyed by seed build + closure content + scope; `load_entry_for_functions`
//! -- the one execution route -- looks the program up here and commits it here, and the resolve
//! survives only as this store's miss path.
//!
//! A SEED-SIDE STORE, DIVERGING FROM THE `.dag` STORE WITH A STATED REASON
//! (gunbc.design_argument::conformance; the operator's 2026-12-09 ruling on this node, Q4). The
//! instance's materialization store (`extdeps.realization.materialization_store_local`) is the
//! modeled provider for the family, but the lookup happens in the seed BEFORE any `.dag` program is
//! resolved, and that store's own import closure is hundreds of modules the seed does not carry. So
//! this store is the seed's own, with its own layout, at its own root -- never inside the `.dag`
//! store's root, whose sweep owns every name under it. The precedent is `native_product_cache`, which
//! diverges for the same reason. The family budget is the modeled row's, restated below and pinned by
//! a claim. RETIREMENT TRIGGER: the resolved program of a run is produced and served by a self-emitted
//! compiler through `std.materialization_provider` `provider_serve` against the instance store, so the
//! seed no longer resolves an entry closure itself (`gunbc.resolved_program_store_seed_growth`); this
//! module, its layout and its stated copies are deleted in that change.
//!
//! WHERE THE STORE IS: BESIDE THE RUNNING BINARY, AND ONLY IF IT WAS PROVISIONED. The store root is
//! the directory `resolved-programs` next to the executable this process runs
//! (`gunbc.resolved_program_materialization` `resolved_program_store_root`, restated here as
//! `STORE_LEAF`). Every unit that runs `gunbc` already names its binary -- the forced command, the
//! hand-off, a service's start line -- so naming the binary names the store, and no flag and no
//! environment variable carries it (gunbc.design_ruling
//! resolved_program_store_beside_the_binary_operator_ruled_2026_12_10). The
//! directory is created by the instance's own provisioning (today the restricted-compile setup plan's
//! directory rows and the dashboard instance directory plan), never by this module.
//! An explicitly provisioned private service directory selects only its owner.
//! Other accounts running that same executable have no store. An ordinary
//! single-account store still refuses denied reads, as does the service owner.
//!
//! THE KEY. Three axes in declared order, as a seed-local SHA-256 fold under a fixed tag (the
//! `native_product_cache` construction, for the same reason: a collision serves a WRONG PROGRAM, and
//! `std.materialization_provider` `request_key` is not in the seed corpus):
//! - COMPILER: the causal compiler identity this image carries (`closure_identity`
//!   `carried_compiler_identity`): the fold of the build slice it was compiled from
//!   (`cli_run::build_slice_identity`) and the toolchain that compiled it, the same authority the
//!   typed-module key and the census-reuse key consume, read unprojected because this key is SHA-256.
//!   It is not `GUNBC_BUILD_IDENTITY` (the commit plus `-dirty`, a reporting quantity): under that,
//!   two dirty builds of different seed code at one commit shared one key, and a corpus-only commit
//!   moved it.
//! - CLOSURE: the facts the resolve CONSULTED, read off the seed's one read-set receipt
//!   (`demand_acquire::read_set_record`): every file it read with its content digest, every path it
//!   probed with the state it found, every directory it enumerated with its listing digest. A file the
//!   resolve never read is not in the key, so editing it still hits; one byte of a file it did read
//!   misses. The closure axis is the digest of that manifest.
//! - SCOPE: what argv makes of the run -- the format version, the workspace root, the source roots in
//!   order, the entry and the requested functions in order.
//!
//! The closure axis is known only after a resolve, so a lookup reads the MANIFESTS stored under the
//! run's scope, re-observes each recorded fact against the filesystem, and takes the first manifest
//! every fact of which still holds; its digest completes the key.
//!
//! A MISS IS FINE; A CORRUPT READ IS A TYPED REFUSAL AND THE RUN STOPS (operator, 2026-12-09, Q3). A
//! stored program or manifest that cannot be opened, verified or decoded refuses the run with exit 2,
//! the entry named; the run never resolves past it and never rewrites it. Removing the named entry is
//! the remedy, and it is an operator's act.
//!
//! WRITES ARE CREATE-NEW. An entry appears complete or not at all: bytes are written to a private
//! sibling and hard-linked into place, so a second writer of the same name gets AlreadyExists and a
//! crash never leaves a half entry under an entry name. A commit that cannot complete is named and the
//! run proceeds: the run resolved correctly, so the answer it gives is not in question.
//!
//! RETENTION IS BOUNDED BY THE FAMILY BUDGET. After a commit, the least recently used programs are
//! removed until the programs held fit `FAMILY_BUDGET_BYTES`; a hit refreshes its program's recency.
//! `FAMILY_BUDGET_BYTES` restates `gunbc.materialization_store_budgets`
//! `materialization_store_resolved_program_budget_policy`, and
//! `test.claim.resolved_program_store_seed_copy_witness::the_seed_carries_the_modeled_entry_budget_verbatim`
//! pins the copy to the row.

use crate::shared_codec::{
    self, decode_root, encode_root, DecodeError, Decoder, Encoder, SharedCodec,
};
use crate::v1_compiler_compile::ResolvedGraph;
use crate::v1_std_core::NewlineIndex;
use im::HashMap;
use sha2::{Digest, Sha256};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// Mirrors `gunbc.resolved_program_materialization::resolved_program_store_leaf`.
const STORE_LEAF: &str = "resolved-programs";
/// Mirrors gunbc.resolved_program_store_root::resolved_program_service_leaf.
const SERVICE_LEAF: &str = "service";
const LAYOUT_DIR: &str = "v2";
const SCOPES_DIR: &str = "scopes";
const PROGRAMS_DIR: &str = "programs";
const PROGRAM_SUFFIX: &str = "rp";
const MANIFEST_SUFFIX: &str = "readset";
const KEY_TAG: &[u8] = b"gunbc-resolved-program-v2\n";
const MANIFEST_HEADER: &str = "gunbc-resolved-program-readset v2";
/// Mirrors `gunbc.materialization_store_budgets::materialization_store_resolved_program_budget_policy`.
const FAMILY_BUDGET_BYTES: u64 = 4_294_967_296;

/// The stored program: the resolved graph AND the source-index map its evaluation context is built
/// from. Both are the resolve's output, so both are stored; a payload that carried only the graph
/// would force a second read pass on every reuse and silently re-derive indices from bytes that the
/// key already committed to.
pub struct ResolvedProgramRecord {
    pub(super) checks: Option<CheckInputs>,
    pub(crate) omitted: crate::v1_interpreter::OmittedDeclarations,
    pub graph: Rc<ResolvedGraph>,
    pub source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    pub subject: crate::v1_rt::Hash,
}

impl SharedCodec for ResolvedProgramRecord {
    fn encode(&self, enc: &mut Encoder) {
        self.graph.encode(enc);
        self.source_indices.encode(enc);
        self.subject.encode(enc);
        // Static answers were audited before publication. Only dynamic reads
        // need their negative evidence on reuse.
        self.omitted.wire.encode(enc);
        self.omitted.operations.encode(enc);
        self.omitted.absent_operation_files.encode(enc);
        self.checks.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(ResolvedProgramRecord {
            graph: SharedCodec::decode(dec)?,
            source_indices: SharedCodec::decode(dec)?,
            subject: SharedCodec::decode(dec)?,
            omitted: crate::v1_interpreter::OmittedDeclarations {
                wire: SharedCodec::decode(dec)?,
                operations: SharedCodec::decode(dec)?,
                absent_operation_files: SharedCodec::decode(dec)?,
            },
            checks: SharedCodec::decode(dec)?,
        })
    }
}

pub(super) type CheckInputs = (
    String,
    std::collections::BTreeMap<(String, String), (String, String)>,
);

fn hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

// ── WHERE ────────────────────────────────────────────────────────────────────────────────────────────

/// The store root beside an executable, as `gunbc.resolved_program_materialization`
/// `resolved_program_store_root` derives it from a serve binary's path.
pub(crate) fn store_root_beside(executable: &Path) -> Option<PathBuf> {
    executable.parent().map(|dir| dir.join(STORE_LEAF))
}

/// The store this process may use: the provisioned directory beside the running binary. `Ok(None)`
/// when nothing is there -- no store, the run resolves as before -- and then a `no store` line naming the
/// derived path is printed, on every run, so a missing store is visible and countable rather than silent
/// (gunbc.design_ruling resolved_program_store_beside_the_binary_operator_ruled_2026_12_10). A path that
/// is there and is not a directory, or that
/// cannot be inspected, REFUSES: a store the instance provisioned and this process cannot read is not the
/// same fact as no store, and treating it as absent would resolve silently past it. A path the running
/// account was DENIED is refused as [`AccountMismatch`], never as an unusable or corrupt store.
pub(crate) fn store_beside_running_binary() -> Result<Option<PathBuf>, super::LoadEntryRefusal> {
    let exe = std::env::current_exe().map_err(|e| {
        super::LoadEntryRefusal::Store(format!("the running binary's path could not be read: {e}"))
    })?;
    let root = store_root_beside(&exe).ok_or_else(|| {
        super::LoadEntryRefusal::Store(format!(
            "the running binary's path {} has no directory to look for a store in",
            exe.display()
        ))
    })?;
    // SAFETY: geteuid has no preconditions.
    provisioned_store(root, unsafe { libc::geteuid() })
}

fn provisioned_store(root: PathBuf, uid: u32) -> Result<Option<PathBuf>, super::LoadEntryRefusal> {
    use std::os::unix::fs::MetadataExt;
    match std::fs::symlink_metadata(&root) {
        Ok(parent) if parent.is_dir() => {
            let service = root.join(SERVICE_LEAF);
            match std::fs::symlink_metadata(&service) {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(Some(root)),
                Err(e) => Err(match fault(&root, "inspecting", &service, e) {
                    Fault::Denied(m) => super::LoadEntryRefusal::WrongAccount(m),
                    Fault::Cause(cause) => super::LoadEntryRefusal::Store(cause),
                }),
                Ok(m) if !m.is_dir() || m.uid() != parent.uid() || parent.mode() & 0o022 != 0
                    || m.mode() & 0o777 != 0o700 =>
                    Err(super::LoadEntryRefusal::Store(format!(
                        "{} must be a private directory (0700) owned by the owner of its protected parent",
                        service.display()
                    ))),
                Ok(m) if m.uid() == uid => Ok(Some(service)),
                Ok(m) => {
                    eprintln!(
                        "[resolved-program] no store: {} is provisioned for service uid {}, running uid {uid}",
                        service.display(), m.uid()
                    );
                    Ok(None)
                }
            }
        }
        Ok(_) => Err(super::LoadEntryRefusal::Store(format!(
            "{} is beside the running binary but is not a directory",
            root.display()
        ))),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
            eprintln!(
                "[resolved-program] no store: {} does not exist; this run resolves and stores nothing",
                root.display()
            );
            Ok(None)
        }
        Err(e) => Err(match fault(&root, "inspecting", &root, e) {
            Fault::Denied(m) => super::LoadEntryRefusal::WrongAccount(m),
            Fault::Cause(cause) => super::LoadEntryRefusal::Store(cause),
        }),
    }
}

// ── THE RUNNING ACCOUNT ──────────────────────────────────────────────────────────────────────────────

/// A store operation the file system DENIED to the account this process runs as. Its own cause, never a
/// corrupt or unusable store: the entry is not damaged, the account is not the one the store was
/// provisioned for (or the store's mode admits no account). The diagnostic names the store, the path
/// denied, the running uid, and the owner uid and mode of the directory that denied it -- the nearest
/// path, walking up from the denied one, whose own metadata this account can read -- so the operator
/// reads an account or mode mismatch off the line without a second observation.
#[derive(Debug)]
pub struct AccountMismatch {
    pub store: PathBuf,
    pub operation: &'static str,
    pub path: PathBuf,
    pub cause: String,
    pub running_uid: u32,
    /// The denying directory with its owner uid and permission bits; `None` when no ancestor's metadata
    /// could be read either.
    pub denier: Option<(PathBuf, u32, u32)>,
}

impl AccountMismatch {
    fn observe(store: &Path, operation: &'static str, path: &Path, e: &std::io::Error) -> Self {
        use std::os::unix::fs::MetadataExt;
        let denier = path.ancestors().find_map(|at| {
            std::fs::symlink_metadata(at)
                .ok()
                .map(|m| (at.to_path_buf(), m.uid(), m.mode() & 0o7777))
        });
        AccountMismatch {
            store: store.to_path_buf(),
            operation,
            path: path.to_path_buf(),
            cause: e.to_string(),
            // SAFETY: geteuid takes no arguments, cannot fail and touches no memory of this process.
            running_uid: unsafe { libc::geteuid() },
            denier,
        }
    }
}

impl std::fmt::Display for AccountMismatch {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(
            f,
            "wrong account or mode: the running uid {} was denied {} {} ({}) in the store {}; ",
            self.running_uid,
            self.operation,
            self.path.display(),
            self.cause,
            self.store.display()
        )?;
        match &self.denier {
            Some((at, owner, mode)) => write!(
                f,
                "{} is owned by uid {owner} with mode {mode:04o}",
                at.display()
            )?,
            None => f.write_str("no directory on its path could be inspected for its owner")?,
        }
        write!(
            f,
            ". This is a permissions refusal, not a corrupt store: run the binary as the account that \
             owns the store, or give the store to uid {}",
            self.running_uid
        )
    }
}

/// A store I/O failure: DENIED to this account, or any other cause, rendered as `{operation} {path}: {e}`.
#[derive(Debug)]
pub(super) enum Fault {
    Denied(AccountMismatch),
    Cause(String),
}

impl std::fmt::Display for Fault {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Fault::Denied(m) => m.fmt(f),
            Fault::Cause(cause) => f.write_str(cause),
        }
    }
}

fn fault(store: &Path, operation: &'static str, path: &Path, e: std::io::Error) -> Fault {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        Fault::Denied(AccountMismatch::observe(store, operation, path, &e))
    } else {
        Fault::Cause(format!("{operation} {}: {e}", path.display()))
    }
}

// ── THE SCOPE AXIS ───────────────────────────────────────────────────────────────────────────────────

/// What argv makes of a run, plus the compiler it ran under: the part of the key known BEFORE a resolve.
#[derive(Debug, Clone)]
pub(super) struct ProgramScope {
    pub compiler: String,
    pub scope: String,
    /// Directory name under `scopes/`: the compiler and the scope folded, so manifests of another
    /// compiler are never read.
    pub slot: String,
}

fn field(h: &mut Sha256, bytes: &[u8]) {
    h.update((bytes.len() as u64).to_le_bytes());
    h.update(bytes);
}

/// The scope axis. `store_root` is taken so a store nested inside a source root it keys is refused:
/// the store would then be enumerated by a resolve that reads that root, so the run that publishes an
/// entry would change the facts that key it, and every later lookup would miss.
pub(super) fn program_scope(
    compiler: &str,
    store_root: &Path,
    workspace_root: &Path,
    source_roots: &[String],
    admission: &str,
    entry_file: &str,
    functions: &[String],
) -> Result<ProgramScope, String> {
    for root in source_roots {
        if store_root.starts_with(workspace_root.join(root)) {
            return Err(format!(
                "the store root {} lies inside the source root {root}. The store must sit outside \
                 every --source-root: a store inside the closure it keys can never be hit, because \
                 the run that publishes it changes the facts it is looked up under.",
                store_root.display()
            ));
        }
    }
    let mut h = Sha256::new();
    field(&mut h, KEY_TAG);
    field(&mut h, b"scope");
    field(&mut h, workspace_root.to_string_lossy().as_bytes());
    Ok(finish_scope(
        h,
        compiler,
        source_roots,
        admission,
        entry_file,
        functions,
    ))
}

/// Both scope tags use the same ordered invocation fields and compiler slot.
fn finish_scope(
    mut h: Sha256,
    compiler: &str,
    source_roots: &[String],
    admission: &str,
    entry_file: &str,
    functions: &[String],
) -> ProgramScope {
    h.update((source_roots.len() as u64).to_le_bytes());
    for root in source_roots {
        field(&mut h, root.as_bytes());
    }
    field(&mut h, admission.as_bytes());
    field(&mut h, entry_file.as_bytes());
    h.update((functions.len() as u64).to_le_bytes());
    for f in functions {
        field(&mut h, f.as_bytes());
    }
    let scope = format!("{:x}", h.finalize());
    let mut s = Sha256::new();
    field(&mut s, KEY_TAG);
    field(&mut s, b"slot");
    field(&mut s, compiler.as_bytes());
    field(&mut s, scope.as_bytes());
    ProgramScope {
        compiler: compiler.to_string(),
        scope,
        slot: format!("{:x}", s.finalize()),
    }
}

/// THE FOLD: tag | compiler | closure | scope -> the program's address.
pub(super) fn program_key(scope: &ProgramScope, closure: &str) -> String {
    let mut fold = Vec::with_capacity(KEY_TAG.len() + 3 * 72);
    fold.extend_from_slice(KEY_TAG);
    fold.extend_from_slice(scope.compiler.as_bytes());
    fold.push(b'\n');
    fold.extend_from_slice(closure.as_bytes());
    fold.push(b'\n');
    fold.extend_from_slice(scope.scope.as_bytes());
    hex(&fold)
}

fn key_bytes(digest: &str) -> Result<[u8; 32], String> {
    if digest.len() != 64 {
        return Err(format!("program key {digest} is not a SHA-256"));
    }
    let mut out = [0u8; 32];
    for (i, byte) in out.iter_mut().enumerate() {
        *byte = u8::from_str_radix(&digest[i * 2..i * 2 + 2], 16)
            .map_err(|_| format!("program key {digest} is not hexadecimal"))?;
    }
    Ok(out)
}

fn layout(root: &Path) -> PathBuf {
    root.join(LAYOUT_DIR)
}

fn scope_dir(root: &Path, scope: &ProgramScope) -> PathBuf {
    layout(root).join(SCOPES_DIR).join(&scope.slot)
}

pub(super) fn program_path(root: &Path, key: &str) -> PathBuf {
    layout(root)
        .join(PROGRAMS_DIR)
        .join(format!("{key}.{PROGRAM_SUFFIX}"))
}

#[cfg(test)]
type PreparationRead = (String, String, bool);
#[cfg(test)]
thread_local! {
    static PREPARATION_READS: std::cell::RefCell<Vec<PreparationRead>> = const {std::cell::RefCell::new(Vec::new())};
}
#[cfg(test)]
pub(super) fn take_preparation_reads() -> Vec<PreparationRead> {
    PREPARATION_READS.take()
}

/// Preparation runs before a .dag evaluator exists. Use the seed store's provisioned
/// root, causal compiler, envelope and budget. Only pure source answers live here.
/// A key addresses a candidate. The consumer also validates any dynamic inputs.
pub(super) struct PreparationStore<'a> {
    root: &'a Path,
    scope: Sha256,
    produced: usize,
    reused: usize,
    waited: usize,
    written: u64,
    read: u64,
    lookup: std::time::Duration,
    derive: std::time::Duration,
}

impl<'a> PreparationStore<'a> {
    pub(super) fn new(
        root: &'a Path,
        workspace: &Path,
        compiler: &str,
        roots: &[String],
        admission: &str,
        mode: crate::v1_interpreter::ExecutionMode,
    ) -> Self {
        let mut scope = Sha256::new();
        field(&mut scope, b"gunbc-preparation-v1");
        field(&mut scope, workspace.as_os_str().as_encoded_bytes());
        field(&mut scope, compiler.as_bytes());
        field(&mut scope, admission.as_bytes());
        field(&mut scope, format!("{mode:?}").as_bytes());
        field(&mut scope, &(roots.len() as u64).to_le_bytes());
        for path in roots {
            field(&mut scope, path.as_bytes());
        }
        Self {
            root,
            scope,
            produced: 0,
            reused: 0,
            waited: 0,
            written: 0,
            read: 0,
            lookup: Default::default(),
            derive: Default::default(),
        }
    }

    pub(super) fn source(
        &self,
        module: &str,
        file: &crate::v1_compiler_compile::SourceFile,
    ) -> [u8; 32] {
        let mut h = self.scope.clone();
        field(&mut h, b"source");
        field(&mut h, module.as_bytes());
        field(&mut h, file.path.as_bytes());
        field(&mut h, file.content.as_bytes());
        h.finalize().into()
    }

    pub(super) fn serve<T: serde::Serialize + serde::de::DeserializeOwned, E: From<String>>(
        &mut self,
        source: &[u8; 32],
        operation: &str,
        indices: &im::Vector<i64>,
        valid: impl Fn(&T) -> bool,
        make: impl FnOnce() -> Result<T, E>,
    ) -> Result<T, E> {
        let start = std::time::Instant::now();
        let mut h = Sha256::new();
        field(&mut h, source);
        field(&mut h, operation.as_bytes());
        for index in indices {
            h.update(index.to_le_bytes());
        }
        let digest = h.finalize();
        let key = format!("{digest:x}");
        let digest: [u8; 32] = digest.into();
        let path = program_path(self.root, &key).with_extension(PREPARATION_SUFFIX);
        let directory = layout(self.root).join(PROGRAMS_DIR);
        let failure = |e: std::io::Error| format!("preparation {}: {e}", path.display());
        let read = || -> Result<Option<(T, u64)>, String> {
            use std::io::Read;
            let file = match std::fs::File::open(&path) {
                Ok(file) => file,
                Err(e) if is_absent(&e) => return Ok(None),
                Err(e) => return Err(failure(e)),
            };
            let mut bytes = Vec::new();
            file.take(MAX_PREPARATION_BYTES + 1)
                .read_to_end(&mut bytes)
                .map_err(failure)?;
            if bytes.len() as u64 > MAX_PREPARATION_BYTES {
                return Err(format!("oversized preparation {}", path.display()));
            }
            let payload = shared_codec::open(&digest, &bytes)
                .map_err(|e| format!("corrupt preparation {}: {e:?}", path.display()))?;
            let value = serde_json::from_slice(payload)
                .map_err(|e| format!("invalid preparation {}: {e}", path.display()))?;
            Ok(valid(&value).then_some((value, bytes.len() as u64)))
        };
        // Lock only on a miss. Stripes bound lock-file growth. No production
        // inside this section can demand another key or wait on another lease.
        let mut lease = None;
        loop {
            if let Some((answer, size)) = read()? {
                self.read += size;
                self.reused += 1;
                self.lookup += start.elapsed();
                #[cfg(feature = "interp_test_witness")]
                super::demand_acquire::observe_load("reuse-preparation", &key);
                #[cfg(test)]
                PREPARATION_READS
                    .with_borrow_mut(|rows| rows.push((key.clone(), operation.into(), true)));
                return Ok(answer);
            }
            if lease.is_some() {
                break;
            }
            std::fs::create_dir_all(&directory).map_err(failure)?;
            let file = std::fs::File::options()
                .write(true)
                .create(true)
                .truncate(false)
                .open(directory.join(format!("prepare-{:02x}.lock", digest[0])))
                .map_err(failure)?;
            match file.try_lock() {
                Ok(()) => {}
                Err(std::fs::TryLockError::WouldBlock) => {
                    self.waited += 1;
                    file.lock().map_err(failure)?;
                }
                Err(std::fs::TryLockError::Error(e)) => return Err(failure(e).into()),
            }
            lease = Some(file);
        }
        self.lookup += start.elapsed();
        let begin = std::time::Instant::now();
        let answer = make()?;
        self.derive += begin.elapsed();
        self.produced += 1;
        #[cfg(feature = "interp_test_witness")]
        super::demand_acquire::observe_load("produce-preparation", &key);
        #[cfg(test)]
        PREPARATION_READS.with_borrow_mut(|rows| rows.push((key.clone(), operation.into(), false)));
        let encoded =
            serde_json::to_vec(&answer).map_err(|e| format!("encoding {}: {e}", path.display()))?;
        let bytes = shared_codec::seal(&digest, &encoded);
        if bytes.len() as u64 > MAX_PREPARATION_BYTES {
            return Ok(answer);
        }
        // One staging name per stripe bounds abandoned files after a killed producer.
        let staging = directory.join(format!("prepare-{:02x}.staging", digest[0]));
        if let Err(e) =
            std::fs::write(&staging, &bytes).and_then(|()| std::fs::rename(&staging, &path))
        {
            let _ = std::fs::remove_file(&staging);
            return Err(failure(e).into());
        }
        self.written += bytes.len() as u64;
        Ok(answer)
    }
}

// The JSON decoder reads a whole product. Larger answers may still be computed.
const MAX_PREPARATION_BYTES: u64 = FAMILY_BUDGET_BYTES / 64;
const PREPARATION_SUFFIX: &str = "prep";

impl Drop for PreparationStore<'_> {
    fn drop(&mut self) {
        // A diagnostic can stop resolution before a program is committed.
        // Enforce the same budget on this path too.
        if self.written > 0 {
            if let Err(fault) = bound_to_budget(self.root, "", FAMILY_BUDGET_BYTES) {
                eprintln!("[preparation] budget enforcement failed: {fault:?}");
            }
        }
        eprintln!("[preparation] produced={} reused={} waits={} read_bytes={} written_bytes={} lookup_us={} derive_us={}",self.produced,self.reused,self.waited,self.read,self.written,self.lookup.as_micros(),self.derive.as_micros());
    }
}

fn manifest_path(root: &Path, scope: &ProgramScope, closure: &str) -> PathBuf {
    scope_dir(root, scope).join(format!("{closure}.{MANIFEST_SUFFIX}"))
}

// ── THE CLOSURE AXIS: THE READ SET, OBSERVED ──────────────────────────────────────────────────────────

/// One fact the resolve consulted, with what it found. The kinds are the receipt's own
/// (`demand_acquire::read_set_record`): a file it read, a path it probed, a directory it enumerated.
#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub(super) struct ObservedFact {
    pub kind: String,
    pub observation: String,
    pub path: String,
}

/// What a recorded path holds now. A FILE fact is its content digest, or the link text when the path
/// itself is a link (a followed link is recorded as a file fact on the link); a PROBE fact is the
/// path's kind; a DIRECTORY fact is the digest of the `.dag` listing beneath it as the resolve's own
/// walker (`collect_dag_files_result`) enumerates it. `Err` when the observation could not be made.
fn observe(workspace_root: &Path, kind: &str, path: &str) -> Result<String, String> {
    let at = workspace_root.join(path);
    match kind {
        "file" => match std::fs::symlink_metadata(&at) {
            Ok(m) if m.file_type().is_symlink() => {
                let target = std::fs::read_link(&at)
                    .map_err(|e| format!("reading the link {}: {e}", at.display()))?;
                Ok(format!("link:{}", hex(target.to_string_lossy().as_bytes())))
            }
            Ok(m) if m.is_file() => {
                let bytes =
                    std::fs::read(&at).map_err(|e| format!("reading {}: {e}", at.display()))?;
                Ok(format!("sha256:{}", hex(&bytes)))
            }
            Ok(_) => Ok("nonfile".to_string()),
            Err(e) if is_absent(&e) => Ok("absent".to_string()),
            Err(e) => Err(format!("inspecting {}: {e}", at.display())),
        },
        "probe" => Ok(path_kind(&at)?),
        "dir" => match std::fs::metadata(&at) {
            Ok(m) if m.is_dir() => {
                let mut files = Vec::new();
                super::collect_dag_files_result(&at, &mut files)
                    .map_err(|e| format!("listing {}: {e}", at.display()))?;
                let mut names: Vec<String> = files
                    .iter()
                    .map(|f| f.path().to_string_lossy().into_owned())
                    .collect();
                names.sort();
                let mut h = Sha256::new();
                for n in names {
                    field(&mut h, n.as_bytes());
                }
                Ok(format!("listing:{:x}", h.finalize()))
            }
            Ok(_) => Ok("nondir".to_string()),
            Err(e) if is_absent(&e) => Ok("absent".to_string()),
            Err(e) => Err(format!("inspecting {}: {e}", at.display())),
        },
        other => Err(format!("unknown read-set kind `{other}` for {path}")),
    }
}

/// What a directory fact observes now, for an acquisition to keep beside the fact it records.
pub(super) fn observe_directory(workspace_root: &Path, path: &str) -> String {
    observe(workspace_root, "dir", path).unwrap_or_else(|cause| format!("unobserved:{cause}"))
}

/// What a file fact observes for an acquisition to keep: a link keeps its link observation, and a
/// file whose bytes were consumed keeps their digest, otherwise its content now.
pub(super) fn file_observation(
    workspace_root: &Path,
    path: &str,
    consumed: Option<&str>,
) -> String {
    match consumed {
        Some(content)
            if !std::fs::symlink_metadata(workspace_root.join(path))
                .is_ok_and(|m| m.file_type().is_symlink()) =>
        {
            format!("sha256:{}", hex(content.as_bytes()))
        }
        _ => observe(workspace_root, "file", path)
            .unwrap_or_else(|cause| format!("unobserved:{cause}")),
    }
}

fn is_absent(e: &std::io::Error) -> bool {
    matches!(
        e.kind(),
        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
    )
}

fn path_kind(at: &Path) -> Result<String, String> {
    match std::fs::metadata(at) {
        Ok(m) if m.is_file() => Ok("file".to_string()),
        Ok(m) if m.is_dir() => Ok("dir".to_string()),
        Ok(_) => Ok("other".to_string()),
        Err(e) if is_absent(&e) => Ok("absent".to_string()),
        Err(e) => Err(format!("inspecting {}: {e}", at.display())),
    }
}

/// The manifest's text: the header, the compiler and scope it belongs to, then one line per fact in order.
pub(super) fn manifest_text(scope: &ProgramScope, facts: &[ObservedFact]) -> String {
    let mut out = format!(
        "{MANIFEST_HEADER}\ncompiler {}\nscope {}\n",
        scope.compiler, scope.scope
    );
    for f in facts {
        out.push_str(&format!("{} {} {}\n", f.kind, f.observation, f.path));
    }
    out
}

/// The closure axis: the digest of the facts, in order.
pub(super) fn closure_digest(facts: &[ObservedFact]) -> String {
    let mut h = Sha256::new();
    field(&mut h, KEY_TAG);
    field(&mut h, b"closure");
    h.update((facts.len() as u64).to_le_bytes());
    for f in facts {
        field(&mut h, f.kind.as_bytes());
        field(&mut h, f.observation.as_bytes());
        field(&mut h, f.path.as_bytes());
    }
    format!("{:x}", h.finalize())
}

pub(super) fn parse_manifest(
    text: &str,
    scope: &ProgramScope,
) -> Result<Vec<ObservedFact>, String> {
    let mut lines = text.lines();
    if lines.next() != Some(MANIFEST_HEADER) {
        return Err("the manifest header is not this format's".to_string());
    }
    if lines.next() != Some(&format!("compiler {}", scope.compiler)) {
        return Err("the manifest names another compiler".to_string());
    }
    if lines.next() != Some(&format!("scope {}", scope.scope)) {
        return Err("the manifest names another scope".to_string());
    }
    let mut facts = Vec::new();
    for line in lines {
        let mut parts = line.splitn(3, ' ');
        match (parts.next(), parts.next(), parts.next()) {
            (Some(kind), Some(observation), Some(path))
                if matches!(kind, "file" | "probe" | "dir") && !path.is_empty() =>
            {
                facts.push(ObservedFact {
                    kind: kind.to_string(),
                    observation: observation.to_string(),
                    path: path.to_string(),
                })
            }
            _ => return Err(format!("the manifest line `{line}` is not a fact")),
        }
    }
    if facts.windows(2).any(|w| w[0] >= w[1]) {
        return Err("the manifest's facts are not in order".to_string());
    }
    Ok(facts)
}

/// Observe the recorded facts at commit. `Err` names why this resolve's read set cannot key a program:
/// a fact that could not be observed, or a file whose bytes on disk are not the bytes the resolve read
/// (the tree moved under the resolve), or a probe that now finds a regular file where the resolve
/// found none. A program keyed by facts the resolve did not see would be served for a tree it never
/// read, so such a resolve commits nothing.
pub(super) fn observe_read_set(
    workspace_root: &Path,
    recorded: &super::demand_acquire::AcquiredReads,
    source_indices: &HashMap<String, Rc<NewlineIndex>>,
) -> Result<Vec<ObservedFact>, String> {
    let mut facts = Vec::with_capacity(recorded.facts.len());
    for (kind, path) in &recorded.facts {
        if path.contains('\n') {
            return Err(format!("the read-set path {path:?} cannot be recorded"));
        }
        let observation = observe(workspace_root, kind, path)?;
        if kind == "file" {
            if let Some(index) = source_indices.get(path) {
                let read: String = index
                    .char_codes
                    .iter()
                    .filter_map(|c| char::from_u32(*c as u32))
                    .collect();
                if observation != format!("sha256:{}", hex(read.as_bytes())) {
                    return Err(format!(
                        "{path} changed while it was being resolved; this resolve's program is not \
                         keyed by what is on disk now"
                    ));
                }
            }
        }
        let held = recorded.observed(kind, path);
        if (kind == "dir" && held != Some(observation.as_str()))
            || (kind == "file" && held.is_some_and(|held| held != observation))
        {
            return Err(format!(
                "{path} changed after it was read; this resolve's program is not keyed by what is \
                 on disk now"
            ));
        }
        if kind == "probe" && observation == "file" {
            return Err(format!(
                "{path} appeared while it was being resolved; this resolve's program is not keyed \
                 by what is on disk now"
            ));
        }
        facts.push(ObservedFact {
            kind: kind.clone(),
            observation,
            path: path.clone(),
        });
    }
    facts.sort();
    Ok(facts)
}

pub(super) fn acquired_reads(facts: Vec<ObservedFact>) -> super::demand_acquire::AcquiredReads {
    let mut held = super::demand_acquire::AcquiredReads::default();
    for fact in facts {
        if fact.kind == "dir" || fact.kind == "file" {
            held.observed
                .insert((fact.kind.clone(), fact.path.clone()), fact.observation);
        }
        held.facts.insert((fact.kind, fact.path));
    }
    held
}

/// Whether every fact of a manifest still holds. `Ok(false)` when one does not -- the tree moved, a
/// miss for this manifest. `Err` when an observation cannot be made at all.
pub(super) fn manifest_holds(
    workspace_root: &Path,
    facts: &[ObservedFact],
) -> Result<bool, String> {
    for f in facts {
        #[cfg(feature = "interp_test_witness")]
        super::demand_acquire::observe_load("validate", &f.path);
        if observe(workspace_root, &f.kind, &f.path)? != f.observation {
            return Ok(false);
        }
    }
    Ok(true)
}

// ── LOOKUP ───────────────────────────────────────────────────────────────────────────────────────────

pub(super) enum Lookup {
    /// A manifest held and its program verified and decoded.
    Hit {
        record: ResolvedProgramRecord,
        key: String,
        closure: String,
        facts: Vec<ObservedFact>,
    },
    /// No manifest under this scope holds for the tree as it is now, or the one that holds has no
    /// program (it was removed for the budget). The run resolves and commits.
    Miss,
    /// A stored manifest or program could not be read, verified or decoded. The run REFUSES: nothing
    /// is resolved past it and nothing is rewritten. `entry` is the file to remove.
    Corrupt { entry: PathBuf, cause: String },
    /// The file system denied this account a read inside the store. The run REFUSES, as for a corrupt
    /// entry, but under its own cause: nothing in the store is damaged and nothing should be removed.
    Denied(AccountMismatch),
}

/// The lookup's answer for a store read of `entry` that failed with `e`: [`Lookup::Denied`] when the
/// file system denied this account, otherwise the entry is corrupt for `{operation}: {e}`.
fn unreadable(root: &Path, operation: &'static str, entry: &Path, e: std::io::Error) -> Lookup {
    if e.kind() == std::io::ErrorKind::PermissionDenied {
        Lookup::Denied(AccountMismatch::observe(root, operation, entry, &e))
    } else {
        Lookup::Corrupt {
            entry: entry.to_path_buf(),
            cause: format!("{operation}: {e}"),
        }
    }
}

fn manifests_newest_first(root: &Path, dir: &Path) -> Result<Vec<PathBuf>, Lookup> {
    let listing = match std::fs::read_dir(dir) {
        Ok(l) => l,
        Err(e) if is_absent(&e) => return Ok(Vec::new()),
        Err(e) => return Err(unreadable(root, "listing", dir, e)),
    };
    let mut found = Vec::new();
    for entry in listing {
        let entry = entry.map_err(|e| unreadable(root, "listing", dir, e))?;
        let path = entry.path();
        if path.extension().is_some_and(|x| x == MANIFEST_SUFFIX) {
            let modified = entry
                .metadata()
                .and_then(|m| m.modified())
                .map_err(|e| unreadable(root, "reading the time of", &path, e))?;
            found.push((modified, path));
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0).then_with(|| a.1.cmp(&b.1)));
    Ok(found.into_iter().map(|(_, p)| p).collect())
}

pub(super) fn lookup(root: &Path, workspace_root: &Path, scope: &ProgramScope) -> Lookup {
    lookup_for_check(root, workspace_root, scope, None)
}

pub(super) fn lookup_for_check(
    root: &Path,
    workspace_root: &Path,
    scope: &ProgramScope,
    previous: Option<&mut Option<ResolvedProgramRecord>>,
) -> Lookup {
    let mut newest = None;
    let manifests = match manifests_newest_first(root, &scope_dir(root, scope)) {
        Ok(m) => m,
        Err(refused) => return refused,
    };
    for manifest in manifests {
        let corrupt = |cause: String| Lookup::Corrupt {
            entry: manifest.clone(),
            cause,
        };
        let text = match std::fs::read_to_string(&manifest) {
            Ok(t) => t,
            // Removed between the listing and the read (the budget's sweep): not this lookup's answer.
            Err(e) if is_absent(&e) => continue,
            Err(e) => return unreadable(root, "reading", &manifest, e),
        };
        let facts = match parse_manifest(&text, scope) {
            Ok(f) => f,
            Err(cause) => return corrupt(cause),
        };
        let closure = closure_digest(&facts);
        let named = manifest
            .file_stem()
            .map(|s| s.to_string_lossy().into_owned())
            .unwrap_or_default();
        if named != closure {
            return corrupt(format!(
                "its facts digest to {closure}, not to the closure {named} it is stored under"
            ));
        }
        match manifest_holds(workspace_root, &facts) {
            Ok(false) => {
                if previous.is_some() && newest.is_none() {
                    newest = Some(closure);
                }
                continue;
            }
            Ok(true) => {}
            Err(cause) => return corrupt(format!("a recorded fact cannot be observed: {cause}")),
        }
        return read_program(root, &program_key(scope, &closure), &closure, facts);
    }
    if let (Some(slot), Some(closure)) = (previous, newest) {
        match read_program(root, &program_key(scope, &closure), &closure, Vec::new()) {
            Lookup::Hit { record, .. } => *slot = Some(record),
            other => return other,
        }
    }
    Lookup::Miss
}

/// Read, verify and decode the program stored under `key`: [`Lookup::Hit`] carrying `closure` and
/// `facts` for the receipt, [`Lookup::Miss`] when no program is there, and the typed refusals for a
/// program that cannot be read, verified or decoded. Shared by the manifest lookup and the addressed
/// lookup, so a program is served through one envelope check whichever axis completed its key.
fn read_program(root: &Path, key: &str, closure: &str, facts: Vec<ObservedFact>) -> Lookup {
    let program = program_path(root, key);
    // The program is decoded as it is read, never held whole: a load costs the program it
    // rebuilds, not the file besides (shared_codec::open_root_from).
    let opened = std::fs::File::open(&program).and_then(|f| f.metadata().map(|m| (f, m.len())));
    let (mut file, size) = match opened {
        Ok(opened) => opened,
        Err(e) if is_absent(&e) => return Lookup::Miss,
        Err(e) => return unreadable(root, "reading", &program, e),
    };
    let corrupt_program = |cause: String| Lookup::Corrupt {
        entry: program.clone(),
        cause,
    };
    if size > FAMILY_BUDGET_BYTES {
        return corrupt_program(format!(
            "{size} bytes exceed the family budget of {FAMILY_BUDGET_BYTES}"
        ));
    }
    let key32 = match key_bytes(key) {
        Ok(k) => k,
        Err(cause) => return corrupt_program(cause),
    };
    match shared_codec::open_root_from::<ResolvedProgramRecord>(&key32, &mut file, size) {
        Ok(record) => {
            // Recency for the budget's least-recently-used order. A program whose time cannot be
            // refreshed is still the verified program; only its place in the eviction order is stale.
            let _ = std::fs::File::options()
                .write(true)
                .open(&program)
                .and_then(|f| f.set_modified(std::time::SystemTime::now()));
            Lookup::Hit {
                record,
                key: key.to_string(),
                closure: closure.to_string(),
                facts,
            }
        }
        Err(e) => corrupt_program(e.to_string()),
    }
}

// ── COMMIT ───────────────────────────────────────────────────────────────────────────────────────────

pub(super) enum Commit {
    Stored {
        key: String,
        bytes: usize,
        facts: usize,
        evicted: usize,
    },
    /// Another writer published this program first; its entry stands (create-new, never overwrite).
    Occupied { key: String },
    /// Nothing was committed, for the named reason. The run proceeds: it resolved correctly.
    Refused { cause: String },
    /// Nothing was committed because the file system denied this account a write in the store -- a
    /// store provisioned for another account, or one whose mode admits no writer. The run proceeds, and
    /// the line names the account mismatch on every run until the store or the account is changed.
    Denied(AccountMismatch),
}

impl From<Fault> for Commit {
    fn from(f: Fault) -> Self {
        match f {
            Fault::Denied(m) => Commit::Denied(m),
            Fault::Cause(cause) => Commit::Refused { cause },
        }
    }
}

/// A private sibling of `dest` that this process writes before linking it into place.
fn staging_path(dest: &Path) -> PathBuf {
    dest.with_extension(format!("staging.{}", std::process::id()))
}

/// Publish `bytes` at `dest`, create-new: a private sibling is written and hard-linked into place.
fn publish(dest: &Path, bytes: &[u8]) -> std::io::Result<()> {
    let staging = staging_path(dest);
    std::fs::write(&staging, bytes)?;
    let linked = std::fs::hard_link(&staging, dest);
    let _ = std::fs::remove_file(&staging);
    linked
}

/// Verify the reads before sealing either product. Worktree reads determine the closure and
/// require a manifest. An exported slice supplies its own closure and must cover every read.
pub(super) fn commit(
    root: &Path,
    workspace_root: &Path,
    scope: &ProgramScope,
    slice: Option<&BinarySourceSlice>,
    recorded: Option<super::demand_acquire::AcquiredReads>,
    record: &ResolvedProgramRecord,
) -> Commit {
    let Some(recorded) = recorded else {
        return Commit::Refused {
            cause: "the resolve's read set was not collected".to_string(),
        };
    };
    if recorded.facts.is_empty() {
        return Commit::Refused {
            cause: "the resolve recorded no read set".to_string(),
        };
    }
    if let Some(slice) = slice {
        if let Some((kind, path)) = recorded
            .facts
            .iter()
            .find(|(_, path)| !inside_a_source_root(path, slice))
        {
            return Commit::Refused {
                cause: format!(
                    "the resolve consulted {kind} {path}, outside the binary's source slice, so the \
                     slice does not address this program"
                ),
            };
        }
    }
    let facts = match observe_read_set(workspace_root, &recorded, &record.source_indices) {
        Ok(f) => f,
        Err(cause) => return Commit::Refused { cause },
    };
    let closure = match slice {
        Some(slice) => slice.closure.clone(),
        None => {
            let dir = scope_dir(root, scope);
            if let Err(e) = std::fs::create_dir_all(&dir) {
                return fault(root, "creating", &dir, e).into();
            }
            closure_digest(&facts)
        }
    };
    let key = program_key(scope, &closure);
    let (size, occupied) = match seal_program(root, &key, record) {
        Ok(sealed) => sealed,
        Err(refused) => return refused,
    };
    if slice.is_none() {
        // The manifest is published AFTER the program, so a manifest names a program that was complete
        // when it appeared. An existing manifest for these facts is the same text.
        let manifest = manifest_path(root, scope, &closure);
        match publish(manifest.as_path(), manifest_text(scope, &facts).as_bytes()) {
            Ok(()) => {}
            Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
            Err(e) => return fault(root, "publishing", &manifest, e).into(),
        }
    }
    if occupied {
        return Commit::Occupied { key };
    }
    stored_within_budget(root, key, size, facts.len())
}

/// The commit's last step, after a program of `size` bytes was linked under `key`: hold the family
/// budget, never evicting `key`, and answer [`Commit::Stored`].
fn stored_within_budget(root: &Path, key: String, size: u64, facts: usize) -> Commit {
    let evicted = match bound_to_budget(root, &key, FAMILY_BUDGET_BYTES) {
        Ok(n) => n,
        Err(Fault::Denied(m)) => return Commit::Denied(m),
        Err(Fault::Cause(cause)) => {
            return Commit::Refused {
                cause: format!("the program was stored but the budget could not be held: {cause}"),
            }
        }
    };
    Commit::Stored {
        key,
        bytes: size as usize,
        facts,
        evicted,
    }
}

/// Seal the resolve's product into a private staging file under `key` and link it into place
/// create-new. `Ok((size, occupied))`: `occupied` when another writer published this program first,
/// whose entry then stands. Shared by the manifest commit and the addressed commit, so a program is
/// published through one create-new path whichever axis completed its key.
fn seal_program(
    root: &Path,
    key: &str,
    record: &ResolvedProgramRecord,
) -> Result<(u64, bool), Commit> {
    let key32 = key_bytes(key).map_err(|cause| Commit::Refused { cause })?;
    let programs = layout(root).join(PROGRAMS_DIR);
    if let Err(e) = std::fs::create_dir_all(&programs) {
        return Err(fault(root, "creating", &programs, e).into());
    }
    // The program is encoded straight into its private staging file and sealed there, never held
    // whole (shared_codec::seal_root_to), then linked into place create-new.
    let program = program_path(root, key);
    let staging = staging_path(&program);
    let sealed = std::fs::File::options()
        .write(true)
        .create(true)
        .truncate(true)
        .open(&staging)
        .and_then(|file| shared_codec::seal_root_to(&key32, record, file));
    let size = match sealed {
        Ok((_, size)) => size,
        Err(e) => {
            let _ = std::fs::remove_file(&staging);
            return Err(fault(root, "writing", &staging, e).into());
        }
    };
    if size > FAMILY_BUDGET_BYTES {
        let _ = std::fs::remove_file(&staging);
        return Err(Commit::Refused {
            cause: format!(
                "the program is {size} bytes, over the family budget of {FAMILY_BUDGET_BYTES}"
            ),
        });
    }
    let linked = std::fs::hard_link(&staging, &program);
    let _ = std::fs::remove_file(&staging);
    match linked {
        Ok(()) => Ok((size, false)),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Ok((size, true)),
        Err(e) => Err(fault(root, "publishing", &program, e).into()),
    }
}

/// Remove the least recently used programs until the programs held fit `budget`, never the one just
/// committed; then remove every manifest whose program is gone, so a lookup does not observe a read set
/// for a program that no longer exists. Answers how many programs were removed.
pub(super) fn bound_to_budget(root: &Path, keep: &str, budget: u64) -> Result<usize, Fault> {
    let dir = layout(root).join(PROGRAMS_DIR);
    let mut held = Vec::new();
    let mut total: u64 = 0;
    for entry in std::fs::read_dir(&dir).map_err(|e| fault(root, "listing", &dir, e))? {
        let entry = entry.map_err(|e| fault(root, "listing", &dir, e))?;
        let path = entry.path();
        if path
            .extension()
            .is_none_or(|x| x != PROGRAM_SUFFIX && x != PREPARATION_SUFFIX)
        {
            continue;
        }
        let m = match entry.metadata() {
            Ok(metadata) => metadata,
            // A concurrent producer may already have swept this record.
            Err(e) if is_absent(&e) => continue,
            Err(e) => return Err(fault(root, "inspecting", &path, e)),
        };
        let modified = m
            .modified()
            .map_err(|e| fault(root, "reading the time of", &path, e))?;
        total += m.len();
        held.push((modified, m.len(), path));
    }
    held.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.2.cmp(&b.2)));
    let mut removed = 0;
    for (_, size, path) in held {
        if total <= budget {
            break;
        }
        if path.file_stem().is_some_and(|s| s == keep) {
            continue;
        }
        match std::fs::remove_file(&path) {
            Ok(()) => {
                total = total.saturating_sub(size);
                removed += 1;
            }
            Err(e) if is_absent(&e) => total = total.saturating_sub(size),
            Err(e) => return Err(fault(root, "removing", &path, e)),
        }
    }
    if removed > 0 {
        remove_orphan_manifests(root)?;
    }
    Ok(removed)
}

fn remove_orphan_manifests(root: &Path) -> Result<(), Fault> {
    let scopes = layout(root).join(SCOPES_DIR);
    let listing = match std::fs::read_dir(&scopes) {
        Ok(l) => l,
        Err(e) if is_absent(&e) => return Ok(()),
        Err(e) => return Err(fault(root, "listing", &scopes, e)),
    };
    for slot in listing {
        let slot = slot.map_err(|e| fault(root, "listing", &scopes, e))?;
        let Ok(manifests) = std::fs::read_dir(slot.path()) else {
            continue;
        };
        for m in manifests.flatten() {
            let path = m.path();
            let Ok(text) = std::fs::read_to_string(&path) else {
                continue;
            };
            let mut lines = text.lines().skip(1);
            let (Some(compiler), Some(scope)) = (
                lines.next().and_then(|l| l.strip_prefix("compiler ")),
                lines.next().and_then(|l| l.strip_prefix("scope ")),
            ) else {
                continue;
            };
            let Some(closure) = path.file_stem().map(|s| s.to_string_lossy().into_owned()) else {
                continue;
            };
            let owner = ProgramScope {
                compiler: compiler.to_string(),
                scope: scope.to_string(),
                slot: String::new(),
            };
            if !program_path(root, &program_key(&owner, &closure)).exists() {
                let _ = std::fs::remove_file(&path);
            }
        }
    }
    Ok(())
}

// ── THE RUNNING BINARY'S SOURCE SLICE ───────────────────────────────────────────────────────────────
//
// The remote-build client ships the caller's worktree as its payload. Resolving the client
// from that payload would force every request to resolve it again, and an edit in the client's
// closure could prevent the sender from submitting the worktree. Instead the client reads
// the source roots at the binary's revision from the checkout's object store.
//
// THE KEY, READ THROUGH std.materialization_ladder. The demand recurs once per process, unavoidably;
// the provider is this store, whose retention is the family budget
// (gunbc.resolved_program_materialization resolved_program_ladder_verdict discharges a
// ResolveClosureRequest by it). The request's three axes are the ruling's: COMPILER is the carried
// compiler identity, as for every program here; CLOSURE is the slice -- each source root's tree object
// at the binary's revision, a content address of every file the resolve can read under it -- so it
// is known BEFORE a resolve, needs no manifest and no re-observation of a read set, and a hit loads
// the program with no source tree on disk at all; SCOPE is the roots, entry and functions, and not
// the workspace root, because nothing in the caller's worktree is an input of this program. The key
// is complete only if the resolve read nothing outside the slice, so the commit refuses a resolve
// whose read set leaves it.

/// The revision a build identity names (`GUNBC_BUILD_IDENTITY`, as `build.rs` stamps it): a commit,
/// a commit built beside uncommitted edits, or the tree of a materialized source snapshot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum BinarySourceRevision {
    Commit { commit: String },
    CommitBuiltDirty { commit: String },
    MaterializedTree { tree: String },
}

/// The object a slice is read from.
pub(super) fn binary_source_object(revision: &BinarySourceRevision) -> &str {
    match revision {
        BinarySourceRevision::Commit { commit }
        | BinarySourceRevision::CommitBuiltDirty { commit } => commit,
        BinarySourceRevision::MaterializedTree { tree } => tree,
    }
}

fn is_lower_hex(text: &str, len: usize) -> bool {
    text.len() == len
        && text
            .bytes()
            .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b))
}

/// Parse a build identity into the revision it names. Anything else REFUSES: a binary whose identity
/// names no revision has no source slice, and guessing one would run a client the binary never named.
pub(super) fn binary_source_revision(identity: &str) -> Result<BinarySourceRevision, String> {
    if let Some(commit) = identity.strip_suffix("-dirty") {
        if is_lower_hex(commit, 40) {
            return Ok(BinarySourceRevision::CommitBuiltDirty {
                commit: commit.to_string(),
            });
        }
    }
    if is_lower_hex(identity, 40) {
        return Ok(BinarySourceRevision::Commit {
            commit: identity.to_string(),
        });
    }
    for (prefix, len) in [("tree:sha1:", 40), ("tree:sha256:", 64)] {
        if let Some(tree) = identity.strip_prefix(prefix) {
            if is_lower_hex(tree, len) {
                return Ok(BinarySourceRevision::MaterializedTree {
                    tree: tree.to_string(),
                });
            }
        }
    }
    Err(format!(
        "the running binary's build identity `{identity}` names no source revision (a 40-hex commit, \
         a commit with -dirty, or tree:sha1:/tree:sha256:)"
    ))
}

/// The client's sources as the running binary names them: each source root's tree object at the
/// binary's revision, and the closure axis they fold to.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct BinarySourceSlice {
    pub revision: BinarySourceRevision,
    /// `(source root, tree object id)` in the binding's root order.
    pub roots: Vec<(String, String)>,
    /// The closure axis: the slice's digest.
    pub closure: String,
}

/// The closure axis of a slice: its roots and their tree objects, in order, under the key tag.
pub(super) fn binary_slice_closure(roots: &[(String, String)]) -> String {
    let mut h = Sha256::new();
    field(&mut h, KEY_TAG);
    field(&mut h, b"binary-slice");
    h.update((roots.len() as u64).to_le_bytes());
    for (root, tree) in roots {
        field(&mut h, root.as_bytes());
        field(&mut h, tree.as_bytes());
    }
    format!("{:x}", h.finalize())
}

fn git_in(repo: &Path, args: &[&str]) -> Result<std::process::Output, String> {
    std::process::Command::new("git")
        .current_dir(repo)
        .arg("--no-optional-locks")
        .args(args)
        .output()
        .map_err(|e| {
            format!(
                "git {} could not be run in {}: {e}",
                args.join(" "),
                repo.display()
            )
        })
}

/// Read the slice out of the object store of the checkout at `repo`. REFUSES when the revision is not
/// held there or a root has no tree at it: the slice is the binary's, and a checkout that cannot
/// produce it cannot stand in for it.
pub(super) fn observe_binary_source_slice(
    repo: &Path,
    revision: BinarySourceRevision,
    source_roots: &[String],
) -> Result<BinarySourceSlice, String> {
    let object = binary_source_object(&revision).to_string();
    let held = git_in(repo, &["cat-file", "-e", &format!("{object}^{{tree}}")])?;
    if !held.status.success() {
        return Err(format!(
            "the running binary was built from {object}, which the object store of the checkout at \
             {} does not hold. Fetch that revision, or run a binary built from one this checkout \
             holds; the client's sources are the binary's, never the worktree's",
            repo.display()
        ));
    }
    let mut roots = Vec::with_capacity(source_roots.len());
    for root in source_roots {
        let spec = format!("{object}:{root}");
        let out = git_in(repo, &["rev-parse", "--verify", "--quiet", &spec])?;
        let tree = String::from_utf8_lossy(&out.stdout).trim().to_string();
        let is_tree = out.status.success()
            && (is_lower_hex(&tree, 40) || is_lower_hex(&tree, 64))
            && git_in(repo, &["cat-file", "-t", &tree]).map(|t| {
                t.status.success() && String::from_utf8_lossy(&t.stdout).trim() == "tree"
            })?;
        if !is_tree {
            return Err(format!(
                "the running binary's revision {object} has no tree at the source root {root}"
            ));
        }
        roots.push((root.clone(), tree));
    }
    let closure = binary_slice_closure(&roots);
    Ok(BinarySourceSlice {
        revision,
        roots,
        closure,
    })
}

/// The scope axis of a program keyed by a slice: what argv makes of the run, without the workspace
/// root, under its own tag so it can never equal a worktree scope.
pub(super) fn binary_slice_scope(
    compiler: &str,
    source_roots: &[String],
    admission: &str,
    entry_file: &str,
    functions: &[String],
) -> ProgramScope {
    let mut h = Sha256::new();
    field(&mut h, KEY_TAG);
    field(&mut h, b"binary-slice-scope");
    finish_scope(h, compiler, source_roots, admission, entry_file, functions)
}

/// The addressed lookup: the slice completes the key before any resolve, so the program is read
/// straight from its address. A program stored for another compiler or another slice has another
/// address and is never read; a file at this address that was sealed under another key is refused by
/// the envelope as corrupt, never served.
pub(super) fn lookup_addressed(root: &Path, scope: &ProgramScope, closure: &str) -> Lookup {
    read_program(root, &program_key(scope, closure), closure, Vec::new())
}

/// Whether a workspace-relative read-set path lies inside one of the slice's source roots.
fn inside_a_source_root(path: &str, slice: &BinarySourceSlice) -> bool {
    let spelled = Path::new(path);
    !spelled.is_absolute()
        && spelled
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
        && slice
            .roots
            .iter()
            .any(|(root, _)| spelled.starts_with(root))
}

/// The directory prefix of a slice exported for one resolve.
const SLICE_EXPORT_PREFIX: &str = "gunbc-binary-slice-";

/// Remove a slice exported for one resolve. Removal is best effort: a slice left behind by a failed
/// removal, or by a process killed mid-resolve, is removed by the next export
/// (`remove_orphan_exports`).
pub(super) fn remove_exported_slice(dir: &Path) {
    let _ = std::fs::remove_dir_all(dir);
}

fn process_is_gone(pid: i32) -> bool {
    // SAFETY: kill with signal 0 sends nothing; it only reports whether the pid can be signalled.
    let answer = unsafe { libc::kill(pid, 0) };
    answer != 0 && std::io::Error::last_os_error().raw_os_error() == Some(libc::ESRCH)
}

fn remove_orphan_exports(parent: &Path) {
    let Ok(listing) = std::fs::read_dir(parent) else {
        return;
    };
    for entry in listing.flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Some(rest) = name.strip_prefix(SLICE_EXPORT_PREFIX) else {
            continue;
        };
        let pid = rest.split('-').next().and_then(|p| p.parse::<i32>().ok());
        if pid.is_some_and(process_is_gone) {
            let _ = std::fs::remove_dir_all(entry.path());
        }
    }
}

/// Export the slice's source roots at the binary's revision into a fresh directory, materialized from
/// the roots' tree objects themselves ([`unpack_binary_source_slice`]). REFUSES on any failure,
/// naming it.
pub(super) fn export_binary_source_slice(
    repo: &Path,
    slice: &BinarySourceSlice,
) -> Result<PathBuf, String> {
    static EXPORT_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    let parent = std::env::temp_dir();
    remove_orphan_exports(&parent);
    let sequence = EXPORT_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let dir = parent.join(format!(
        "{SLICE_EXPORT_PREFIX}{}-{sequence}",
        std::process::id()
    ));
    let _ = std::fs::remove_dir_all(&dir);
    std::fs::create_dir_all(&dir)
        .map_err(|e| format!("creating the slice directory {}: {e}", dir.display()))?;
    let unpacked = unpack_binary_source_slice(repo, slice, &dir);
    if unpacked.is_err() {
        remove_exported_slice(&dir);
    }
    unpacked.map(|()| dir)
}

/// One file of a root's tree, as `git ls-tree -r -z` lists it.
struct SliceBlob {
    mode: String,
    oid: String,
    path: String,
}

/// List every file of `tree` with its mode and object id. A gitlink (a submodule commit) has no
/// bytes in this object store, and a path that is not a plain relative path would land outside the
/// export, so either REFUSES rather than being skipped.
fn slice_tree_blobs(repo: &Path, root: &str, tree: &str) -> Result<Vec<SliceBlob>, String> {
    let listed = git_in(repo, &["ls-tree", "-r", "-z", "--full-tree", tree])?;
    if !listed.status.success() {
        return Err(format!(
            "git ls-tree of {root}'s tree {tree} failed ({}): {}",
            listed.status,
            String::from_utf8_lossy(&listed.stderr).trim()
        ));
    }
    let mut blobs = Vec::new();
    for record in listed.stdout.split(|b| *b == 0).filter(|r| !r.is_empty()) {
        let record = std::str::from_utf8(record)
            .map_err(|_| format!("{root}'s tree {tree} lists a path that is not UTF-8"))?;
        let (meta, path) = record
            .split_once('\t')
            .ok_or_else(|| format!("{root}'s tree {tree} lists a malformed entry {record:?}"))?;
        let mut fields = meta.split(' ');
        let (Some(mode), Some(kind), Some(oid), None) =
            (fields.next(), fields.next(), fields.next(), fields.next())
        else {
            return Err(format!(
                "{root}'s tree {tree} lists a malformed entry {record:?}"
            ));
        };
        if kind != "blob" {
            return Err(format!(
                "{root}/{path} is a {kind} in the binary's tree, which has no bytes to export"
            ));
        }
        if !Path::new(path)
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
        {
            return Err(format!(
                "{root}'s tree {tree} lists a path {path:?} outside it"
            ));
        }
        blobs.push(SliceBlob {
            mode: mode.to_string(),
            oid: oid.to_string(),
            path: path.to_string(),
        });
    }
    Ok(blobs)
}

/// Materialize the slice's roots into `dir` from their TREE OBJECTS: every blob each root's tree
/// names, with its bytes read raw by `git cat-file --batch` and its mode applied. Nothing between
/// the object store and the export reads attributes -- no `export-ignore`, `export-subst`, filter or
/// end-of-line conversion from the checkout's `.git/info/attributes` or the tree's own
/// `.gitattributes` -- so the export is exactly the bytes the closure axis (the tree object ids)
/// addresses, whatever the checkout it is read from has configured.
fn unpack_binary_source_slice(
    repo: &Path,
    slice: &BinarySourceSlice,
    dir: &Path,
) -> Result<(), String> {
    use std::io::{BufRead, Read, Write};
    use std::process::{Command, Stdio};
    let mut files: Vec<(PathBuf, SliceBlob)> = Vec::new();
    for (root, tree) in &slice.roots {
        let base = dir.join(root);
        std::fs::create_dir_all(&base)
            .map_err(|e| format!("creating {} for the slice: {e}", base.display()))?;
        for blob in slice_tree_blobs(repo, root, tree)? {
            files.push((base.join(&blob.path), blob));
        }
    }
    let mut batch = Command::new("git")
        .current_dir(repo)
        .args(["--no-optional-locks", "cat-file", "--batch"])
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| {
            format!(
                "git cat-file could not be started in {}: {e}",
                repo.display()
            )
        })?;
    let (Some(mut requests), Some(answers)) = (batch.stdin.take(), batch.stdout.take()) else {
        let _ = batch.kill();
        let _ = batch.wait();
        return Err("git cat-file gave no request or answer stream".to_string());
    };
    let oids: Vec<String> = files.iter().map(|(_, blob)| blob.oid.clone()).collect();
    let writer = std::thread::spawn(move || -> std::io::Result<()> {
        for oid in oids {
            writeln!(requests, "{oid}")?;
        }
        Ok(())
    });
    let mut answers = std::io::BufReader::new(answers);
    let written = (|| -> Result<(), String> {
        for (at, blob) in &files {
            let mut header = String::new();
            answers
                .read_line(&mut header)
                .map_err(|e| format!("reading git cat-file's answer for {}: {e}", blob.oid))?;
            let fields: Vec<&str> = header.trim_end().split(' ').collect();
            let size = match fields.as_slice() {
                [oid, "blob", size] if *oid == blob.oid => size
                    .parse::<usize>()
                    .map_err(|_| format!("git cat-file answered {header:?} for {}", blob.oid))?,
                _ => {
                    return Err(format!(
                        "git cat-file answered {:?} for the blob {} of {}",
                        header.trim_end(),
                        blob.oid,
                        at.display()
                    ))
                }
            };
            let mut bytes = vec![0u8; size + 1];
            answers
                .read_exact(&mut bytes)
                .map_err(|e| format!("reading the blob {} of {}: {e}", blob.oid, at.display()))?;
            if bytes.pop() != Some(b'\n') {
                return Err(format!(
                    "git cat-file's answer for {} did not end its record",
                    blob.oid
                ));
            }
            if let Some(parent) = at.parent() {
                std::fs::create_dir_all(parent)
                    .map_err(|e| format!("creating {}: {e}", parent.display()))?;
            }
            match blob.mode.as_str() {
                "100644" | "100755" => {
                    std::fs::write(at, &bytes)
                        .map_err(|e| format!("writing {}: {e}", at.display()))?;
                    if blob.mode == "100755" {
                        use std::os::unix::fs::PermissionsExt;
                        std::fs::set_permissions(at, std::fs::Permissions::from_mode(0o755))
                            .map_err(|e| format!("setting the mode of {}: {e}", at.display()))?;
                    }
                }
                "120000" => {
                    let target = String::from_utf8(bytes)
                        .map_err(|_| format!("the link target of {} is not UTF-8", at.display()))?;
                    std::os::unix::fs::symlink(&target, at)
                        .map_err(|e| format!("linking {}: {e}", at.display()))?;
                }
                other => {
                    return Err(format!(
                        "{} has the mode {other}, which names no file this export writes",
                        at.display()
                    ))
                }
            }
        }
        Ok(())
    })();
    if written.is_err() {
        let _ = batch.kill();
    }
    let requested = writer
        .join()
        .map_err(|_| "the git cat-file request writer panicked".to_string())?;
    let finished = batch
        .wait_with_output()
        .map_err(|e| format!("git cat-file could not be waited on: {e}"))?;
    written?;
    requested.map_err(|e| format!("writing requests to git cat-file: {e}"))?;
    if !finished.status.success() {
        return Err(format!(
            "git cat-file failed ({}): {}",
            finished.status,
            String::from_utf8_lossy(&finished.stderr).trim()
        ));
    }
    Ok(())
}

#[cfg(test)]
mod key_algebra_tests {
    use super::*;

    /// A private temporary directory per case, removed at the end of it.
    struct Scratch(PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "gunbc-resolved-program-{name}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("scratch dir");
            Self(dir)
        }
        fn write(&self, rel: &str, content: &str) {
            let path = self.0.join(rel);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("parent");
            }
            std::fs::write(path, content).expect("write");
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    fn preparation_scope_and_dynamic_reads_are_both_checked() {
        use crate::v1_interpreter::ExecutionMode::{Hermetic, Wet};
        let ws = Scratch::new("preparation-scope");
        let make = |compiler: &str, roots: &[String], mode| {
            PreparationStore::new(&ws.0, &ws.0, compiler, roots, "refuse-duplicates", mode)
        };
        let roots = ["dag".into(), "src/v2".into()];
        let mut store = make("build", &roots, Hermetic);
        let mut file = crate::v1_compiler_compile::SourceFile {
            path: "dag/demo.dag".into(),
            content: "module demo".into(),
        };
        let key = store.source("demo", &file);
        for other in [
            make("build", &roots, Wet),
            make("other", &roots, Hermetic),
            make("build", &[roots[1].clone(), roots[0].clone()], Hermetic),
        ] {
            assert_ne!(key, other.source("demo", &file));
        }
        file.content.push(' ');
        assert_ne!(key, store.source("demo", &file));
        let mut ask = |indices: im::Vector<i64>, present: bool| {
            store
                .serve(
                    &key,
                    "declaration-reads",
                    &indices,
                    |v: &bool| *v == present,
                    || Ok::<_, String>(present),
                )
                .unwrap()
        };
        assert!(!ask(im::vector![1], false));
        assert!(!ask(im::vector![1], false));
        assert!(ask(im::vector![1], true));
        assert!(ask(im::vector![2], true));
        assert_eq!((store.produced, store.reused), (3, 1));
        assert_eq!(bound_to_budget(&ws.0, "", 0).unwrap(), 2);
    }

    #[test]
    fn preparation_coalesces_overlapping_producers_and_releases_a_failed_lease() {
        use std::sync::{
            atomic::{AtomicUsize, Ordering},
            Barrier,
        };
        let ws = Scratch::new("preparation-share");
        let attempts = AtomicUsize::new(0);
        let start = Barrier::new(2);
        let make = || {
            PreparationStore::new(
                &ws.0,
                &ws.0,
                "compiler",
                &[],
                "admission",
                crate::v1_interpreter::ExecutionMode::Hermetic,
            )
        };
        let source = [7; 32];
        let refused = make().serve(
            &source,
            "tokenize",
            &im::Vector::new(),
            |_: &u64| true,
            || Err::<_, String>("production refused".into()),
        );
        assert_eq!(refused.unwrap_err(), "production refused");
        std::thread::scope(|scope| {
            for _ in 0..2 {
                scope.spawn(|| {
                    let mut store = make();
                    start.wait();
                    let answer = store
                        .serve(
                            &source,
                            "tokenize",
                            &im::Vector::new(),
                            |_: &u64| true,
                            || {
                                attempts.fetch_add(1, Ordering::SeqCst);
                                Ok::<_, String>(42)
                            },
                        )
                        .unwrap();
                    assert_eq!(answer, 42);
                });
            }
        });
        assert_eq!(attempts.load(Ordering::SeqCst), 1);
    }

    fn scope(ws: &Path, compiler: &str, functions: &[&str]) -> ProgramScope {
        program_scope(
            compiler,
            &ws.join("bin").join(STORE_LEAF),
            ws,
            &["dag".to_string()],
            "Modules/Refuse",
            "dag/probe/serve.dag",
            &functions.iter().map(|f| f.to_string()).collect::<Vec<_>>(),
        )
        .expect("scope")
    }

    fn read_set(entries: &[(&str, &str)]) -> BTreeSet<(String, String)> {
        entries
            .iter()
            .map(|(k, p)| (k.to_string(), p.to_string()))
            .collect()
    }

    fn facts(ws: &Path, recorded: &BTreeSet<(String, String)>) -> Vec<ObservedFact> {
        let acquired = super::super::demand_acquire::AcquiredReads {
            facts: recorded.clone(),
            observed: recorded
                .iter()
                .filter(|(kind, _)| kind == "dir")
                .map(|(kind, path)| ((kind.clone(), path.clone()), observe_directory(ws, path)))
                .collect(),
        };
        observe_read_set(ws, &acquired, &HashMap::new()).expect("observed")
    }

    /// THE COMPILER AXIS IS THE CAUSAL FOLD: a build slice differing anywhere, or the same slice under
    /// another toolchain observation, is another compiler and reads none of the other's manifests;
    /// the same causes are the same compiler. The axis is `compiler_identity_from_sources`, the fold
    /// `carried_compiler_identity` applies to what the image carries, never a commit stamp.
    #[test]
    fn the_compiler_axis_moves_with_the_slice_and_the_toolchain_and_nothing_else() {
        use crate::closure_identity::compiler_identity_from_sources;
        let s = Scratch::new("compiler-fold");
        let base = compiler_identity_from_sources("sha256:slice-a", "rustc 1.93.0; host: x");
        let same = compiler_identity_from_sources("sha256:slice-a", "rustc 1.93.0; host: x");
        let slice = compiler_identity_from_sources("sha256:slice-b", "rustc 1.93.0; host: x");
        let toolchain = compiler_identity_from_sources("sha256:slice-a", "rustc 1.93.0; host: y");
        let slot = |c: &str| scope(&s.0, c, &["serve"]).slot;
        assert_eq!(slot(&base), slot(&same), "one cause set is one compiler");
        assert_ne!(
            slot(&base),
            slot(&slice),
            "another slice is another compiler"
        );
        assert_ne!(
            slot(&base),
            slot(&toolchain),
            "another toolchain is another compiler"
        );
        assert_eq!(
            crate::closure_identity::carried_compiler_identity(),
            compiler_identity_from_sources(
                crate::cli_run::target_invocation_host::CARRIED_BUILD_SLICE_IDENTITY,
                crate::cli_run::target_invocation_host::CARRIED_BUILD_TOOLCHAIN_IDENTITY,
            ),
            "the key reads the fold of what this image carries"
        );
    }

    /// THE COMPILER AXIS ALONE moves the address and the slot, and nothing else: the same closure
    /// and scope under another compiler must not find the previous program.
    #[test]
    fn a_different_compiler_moves_only_the_compiler_axis() {
        let s = Scratch::new("compiler-axis");
        s.write("dag/probe/serve.dag", "module probe.serve\n");
        let recorded = read_set(&[("file", "dag/probe/serve.dag")]);
        let closure = closure_digest(&facts(&s.0, &recorded));
        let a = scope(&s.0, "sha256:aaaa", &["serve"]);
        let b = scope(&s.0, "sha256:bbbb", &["serve"]);
        assert_eq!(a.scope, b.scope, "the scope axis is build-independent");
        assert_ne!(
            a.slot, b.slot,
            "another build reads none of this build's manifests"
        );
        assert_ne!(program_key(&a, &closure), program_key(&b, &closure));
    }

    /// THE CLOSURE AXIS IS THE READ SET: one byte of a file the resolve read moves it; a file it did
    /// not read does not.
    #[test]
    fn only_a_consulted_file_moves_the_closure_axis() {
        let s = Scratch::new("closure-axis");
        s.write(
            "dag/probe/serve.dag",
            "module probe.serve\nfn serve() -> Int { 1 }\n",
        );
        s.write("dag/probe/unread.dag", "module probe.unread\n");
        let recorded = read_set(&[
            ("file", "dag/probe/serve.dag"),
            ("probe", "dag/probe/absent.dag"),
        ]);
        let before = closure_digest(&facts(&s.0, &recorded));
        s.write(
            "dag/probe/unread.dag",
            "module probe.unread\nfn x() -> Int { 2 }\n",
        );
        assert_eq!(
            before,
            closure_digest(&facts(&s.0, &recorded)),
            "an unread file is not in the key"
        );
        s.write(
            "dag/probe/serve.dag",
            "module probe.serve\nfn serve() -> Int { 2 }\n",
        );
        assert_ne!(
            before,
            closure_digest(&facts(&s.0, &recorded)),
            "one byte of a read file is"
        );
    }

    /// A PROBED PATH THAT APPEARS moves the closure axis: the resolve chose without it.
    #[test]
    fn a_probed_path_that_appears_invalidates_the_manifest() {
        let s = Scratch::new("probe-axis");
        s.write("dag/probe/serve.dag", "module probe.serve\n");
        let recorded = read_set(&[("probe", "dag/probe/shadow")]);
        let held = facts(&s.0, &recorded);
        assert!(manifest_holds(&s.0, &held).expect("observable"));
        s.write("dag/probe/shadow/x.dag", "module probe.shadow.x\n");
        assert!(
            !manifest_holds(&s.0, &held).expect("observable"),
            "the probe now finds a directory"
        );
    }

    /// THE SCOPE AXIS: the same closure asked for another function is another program.
    #[test]
    fn a_different_requested_function_moves_the_scope_axis() {
        let s = Scratch::new("scope-axis");
        let one = scope(&s.0, "sha256:aaaa", &["serve"]);
        let two = scope(&s.0, "sha256:aaaa", &["serve", "helper"]);
        assert_ne!(one.scope, two.scope);
        assert_ne!(one.slot, two.slot);
    }

    /// THE MANIFEST ROUND-TRIPS, and a manifest of another compiler or with a flipped observation does not
    /// parse as this scope's or does not digest to its name.
    #[test]
    fn a_manifest_parses_back_to_its_facts_and_nothing_else() {
        let s = Scratch::new("manifest");
        s.write("dag/probe/serve.dag", "module probe.serve\n");
        let sc = scope(&s.0, "sha256:aaaa", &["serve"]);
        let f = facts(
            &s.0,
            &read_set(&[("file", "dag/probe/serve.dag"), ("dir", "dag/probe")]),
        );
        let text = manifest_text(&sc, &f);
        assert_eq!(parse_manifest(&text, &sc).expect("parses"), f);
        let other = scope(&s.0, "sha256:bbbb", &["serve"]);
        assert!(
            parse_manifest(&text, &other).is_err(),
            "another compiler's manifest is refused"
        );
        let mut flipped = f.clone();
        flipped[0].observation.push('0');
        assert_ne!(
            closure_digest(&flipped),
            closure_digest(&f),
            "a flipped observation digests elsewhere"
        );
    }

    /// A store nested inside a source root is REFUSED with both paths named.
    #[test]
    fn a_store_nested_in_a_source_root_is_refused() {
        let s = Scratch::new("nested");
        let err = program_scope(
            "sha256:aaaa",
            &s.0.join("dag").join(STORE_LEAF),
            &s.0,
            &["dag".to_string()],
            "Modules/Refuse",
            "dag/probe/serve.dag",
            &["serve".to_string()],
        )
        .expect_err("a nested store is refused");
        assert!(err.contains("store root"), "{err}");
        assert!(err.contains("outside"), "{err}");
    }

    #[test]
    fn a_private_service_store_is_selected_only_for_its_owner() {
        use std::os::unix::fs::{MetadataExt, PermissionsExt};
        let scratch = Scratch::new("private-service");
        let root = scratch.0.join(STORE_LEAF);
        let service = root.join(SERVICE_LEAF);
        std::fs::create_dir_all(&service).unwrap();
        let owner = service.metadata().unwrap().uid();
        let other = owner.wrapping_add(1);
        let select = |uid| provisioned_store(root.clone(), uid);
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o711)).unwrap();
        std::fs::set_permissions(&service, std::fs::Permissions::from_mode(0o700)).unwrap();
        assert_eq!(select(owner).unwrap(), Some(service.clone()));
        assert_eq!(select(other).unwrap(), None);
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o731)).unwrap();
        assert!(select(owner).is_err());
        std::fs::set_permissions(&root, std::fs::Permissions::from_mode(0o711)).unwrap();
        std::fs::remove_dir(&service).unwrap();
        assert_eq!(select(owner).unwrap(), Some(root.clone()));
        std::os::unix::fs::symlink(&scratch.0, &service).unwrap();
        assert!(select(owner).is_err());
    }

    /// THE STORE IS BESIDE THE BINARY: the leaf next to the executable's own path.
    #[test]
    fn the_store_root_is_the_leaf_beside_the_executable() {
        assert_eq!(
            store_root_beside(Path::new("/srv/instance/bin/gunbc")),
            Some(PathBuf::from("/srv/instance/bin/resolved-programs"))
        );
    }

    /// THE BUDGET REMOVES THE LEAST RECENTLY USED PROGRAM, never the one just committed, and the
    /// manifest of a removed program goes with it.
    #[test]
    fn the_budget_removes_the_least_recently_used_program_and_its_manifest() {
        let s = Scratch::new("budget");
        let root = s.0.join(STORE_LEAF);
        let sc = scope(&s.0, "sha256:aaaa", &["serve"]);
        std::fs::create_dir_all(layout(&root).join(PROGRAMS_DIR)).unwrap();
        std::fs::create_dir_all(scope_dir(&root, &sc)).unwrap();
        let old_key = program_key(&sc, "old");
        let new_key = program_key(&sc, "new");
        std::fs::write(program_path(&root, &old_key), vec![0u8; 600]).unwrap();
        std::fs::write(manifest_path(&root, &sc, "old"), manifest_text(&sc, &[])).unwrap();
        let earlier = std::time::SystemTime::now() - std::time::Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(program_path(&root, &old_key))
            .unwrap()
            .set_modified(earlier)
            .unwrap();
        std::fs::write(program_path(&root, &new_key), vec![0u8; 600]).unwrap();
        assert_eq!(bound_to_budget(&root, &new_key, 1000).expect("bounded"), 1);
        assert!(!program_path(&root, &old_key).exists());
        assert!(program_path(&root, &new_key).exists());
        assert!(
            !manifest_path(&root, &sc, "old").exists(),
            "the orphan manifest is removed"
        );
    }
}

#[cfg(test)]
mod binary_slice_tests {
    use super::*;
    use im::vector as im_vec;
    use std::process::Command;

    /// A private git repository per case, removed at the end of it.
    struct Repo(PathBuf);
    impl Repo {
        fn new(name: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "gunbc-binary-slice-test-{name}-{}",
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("repo dir");
            let repo = Self(dir);
            repo.git(&["init", "-q"]);
            repo
        }
        fn git(&self, args: &[&str]) -> String {
            let out = Command::new("git")
                .current_dir(&self.0)
                .args([
                    "-c",
                    "user.name=t",
                    "-c",
                    "user.email=t@t",
                    "-c",
                    "commit.gpgsign=false",
                ])
                .args(args)
                .output()
                .expect("git runs");
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }
        fn write(&self, rel: &str, content: &str) {
            let path = self.0.join(rel);
            std::fs::create_dir_all(path.parent().expect("parent")).expect("parent");
            std::fs::write(path, content).expect("write");
        }
        fn commit(&self) -> String {
            self.git(&["add", "-A"]);
            self.git(&["commit", "-q", "-m", "c"]);
            self.git(&["rev-parse", "HEAD"])
        }
    }
    impl Drop for Repo {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn roots() -> Vec<String> {
        vec!["dag".to_string(), "src/v2".to_string()]
    }

    fn two_root_repo(name: &str) -> (Repo, String) {
        let r = Repo::new(name);
        r.write(
            "dag/probe/entry.dag",
            "module probe.entry\nfn main() -> Int { 1 }\n",
        );
        r.write("src/v2/std/x.dag", "module v2.std.x\nfn x() -> Int { 2 }\n");
        r.write("README", "outside every root\n");
        let c = r.commit();
        (r, c)
    }

    fn empty_graph() -> Rc<ResolvedGraph> {
        Rc::new(ResolvedGraph {
            modules: Rc::new(im_vec![]),
            item_registry: Rc::new(HashMap::new()),
            item_leaf_owner_modules: Rc::new(HashMap::new()),
            diagnostics: Rc::new(im_vec![]),
        })
    }

    fn empty_record() -> ResolvedProgramRecord {
        ResolvedProgramRecord {
            checks: None,
            graph: empty_graph(),
            source_indices: Rc::new(HashMap::new()),
            subject: "subject".to_string(),
            omitted: Default::default(),
        }
    }

    /// The reads an acquisition over `ws` would hand the commit: each directory fact keeps the listing
    /// it held when it was read, as `demand_acquire` records it.
    fn read_set(
        ws: &Path,
        entries: &[(&str, &str)],
    ) -> Option<super::super::demand_acquire::AcquiredReads> {
        let facts: BTreeSet<(String, String)> = entries
            .iter()
            .map(|(k, p)| (k.to_string(), p.to_string()))
            .collect();
        let observed = facts
            .iter()
            .filter(|(kind, _)| kind == "dir")
            .map(|(kind, path)| ((kind.clone(), path.clone()), observe_directory(ws, path)))
            .collect();
        Some(super::super::demand_acquire::AcquiredReads { facts, observed })
    }

    /// A build identity names its revision in exactly the three spellings build.rs stamps; anything
    /// else names none and refuses rather than being guessed at.
    #[test]
    fn a_build_identity_names_its_revision_or_refuses() {
        let c = "0123456789abcdef0123456789abcdef01234567";
        assert_eq!(
            binary_source_revision(c),
            Ok(BinarySourceRevision::Commit {
                commit: c.to_string()
            })
        );
        assert_eq!(
            binary_source_revision(&format!("{c}-dirty")),
            Ok(BinarySourceRevision::CommitBuiltDirty {
                commit: c.to_string()
            })
        );
        assert_eq!(
            binary_source_revision(&format!("tree:sha1:{c}")),
            Ok(BinarySourceRevision::MaterializedTree {
                tree: c.to_string()
            })
        );
        for refused in [
            "",
            "main",
            "0123",
            &c.to_uppercase(),
            &format!("{c}-clean"),
            "tree:sha1:00",
        ] {
            assert!(
                binary_source_revision(refused).is_err(),
                "{refused:?} names no revision"
            );
        }
    }

    #[test]
    fn a_cold_remote_batch_exports_one_slice_and_gives_each_operand_its_own_receipt() {
        use crate::cli_run::{
            bind_seed_build_identity, remote_client_slots::try_remote_dag_operations,
        };

        // Both workspace bindings are process-wide. Exercise them in a child
        // with a private repository and a pure fixture in place of the client.
        const CHILD: &str = "GUNBC_BINARY_SLICE_BATCH_FIXTURE";
        if let Ok(revision) = std::env::var(CHILD) {
            bind_seed_build_identity(revision.leak());
            let operands = ["first".to_string(), "second".to_string()];
            assert_eq!(
                try_remote_dag_operations("compile", &operands, "fixture"),
                Ok(2)
            );
            return;
        }
        let repo = Repo::new("cold-batch");
        repo.write("src/v2/fixture.dag", "module v2.fixture\n");
        repo.write("dag/gunbc/compute/remote_build_client.dag", r#"module gunbc.compute.remote_build_client
type ProcessExit = ExitSuccess | ExitFailure { code: Int, reason: String }
fn remote_build_operator_cli_entry(operation: String, target: String, receipt_path: String, identity_file: String, host: String, isolation: String, wait_bound: String) -> ProcessExit {
  let status = if target == "first" { 2 } else { 1 }
  ExitFailure { code: status, reason: concat(operation, "/", host, "/", target, "/", receipt_path) }
}
"#);
        let revision = repo.commit();
        repo.write("fixture-id", "");
        let result = Command::new(std::env::current_exe().unwrap())
            .current_dir(&repo.0)
            .env(CHILD, revision)
            .env(
                "GUNBC_REMOTE_BUILD_IDENTITY_FILE",
                repo.0.join("fixture-id"),
            )
            .env("GUNBC_REMOTE_CLIENT_SLOT_DIR", repo.0.join("slots"))
            .args([
                "--exact",
                std::thread::current().name().unwrap(),
                "--nocapture",
            ])
            .output()
            .expect("run the batch in its own process");
        let stderr = String::from_utf8_lossy(&result.stderr);
        assert!(result.status.success(), "{stderr}");
        assert_eq!(
            stderr
                .matches("[client-source] the running binary's sources:")
                .count(),
            1,
            "{stderr}"
        );
        let rows: Vec<_> = stderr
            .lines()
            .filter_map(|line| line.strip_prefix("compile/fixture/"))
            .collect();
        let [first, second] = rows.as_slice() else {
            panic!("{stderr}")
        };
        assert!(
            first.starts_with("first/.gunbc-remote-receipts/receipt-") && first.ends_with("-0"),
            "{stderr}"
        );
        assert!(
            second.starts_with("second/.gunbc-remote-receipts/receipt-") && second.ends_with("-1"),
            "{stderr}"
        );
    }
    /// THE ROUTE DOES NOT DEPEND ON THE PAYLOAD. The slice is read from the binary's revision, so an
    /// uncommitted edit in the worktree -- here one that breaks a module of the closure -- moves
    /// neither its trees nor its closure axis, and the exported slice carries the committed bytes.
    /// The red: a slice read from the worktree's files would carry the broken module.
    #[test]
    fn an_edit_in_the_worktree_is_neither_in_the_key_nor_in_the_exported_slice() {
        let (r, c) = two_root_repo("worktree-edit");
        let before = observe_binary_source_slice(
            &r.0,
            BinarySourceRevision::Commit { commit: c.clone() },
            &roots(),
        )
        .expect("slice");
        r.write(
            "dag/probe/entry.dag",
            "module probe.entry\nfn main( -> Int {\n",
        );
        let after = observe_binary_source_slice(
            &r.0,
            BinarySourceRevision::Commit { commit: c.clone() },
            &roots(),
        )
        .expect("slice");
        assert_eq!(before, after, "the worktree is not an input of the slice");
        let exported = export_binary_source_slice(&r.0, &after).expect("exported");
        assert_eq!(
            std::fs::read_to_string(exported.join("dag/probe/entry.dag")).expect("read"),
            "module probe.entry\nfn main() -> Int { 1 }\n"
        );
        assert!(
            !exported.join("README").exists(),
            "only the source roots are exported"
        );
        remove_exported_slice(&exported);
        assert!(!exported.exists(), "the export is removed");
    }

    /// THE EXPORT IS THE TREE OBJECTS' BYTES, WHATEVER THE CHECKOUT'S ATTRIBUTES SAY. A rule in the
    /// reading checkout's `.git/info/attributes` moves no object id, so it moves neither the key nor
    /// the export: an `export-ignore`d entry is still exported, and an end-of-line conversion rewrites
    /// nothing. The red: `git archive` honours both while archiving any tree, so it drops the entry
    /// and the warm hit and the cold resolve under one key would read different sources.
    #[test]
    fn a_checkout_attribute_neither_drops_nor_rewrites_an_exported_file() {
        let (r, c) = two_root_repo("export-attributes");
        let info = r.0.join(".git").join("info");
        std::fs::create_dir_all(&info).expect("info");
        std::fs::write(
            info.join("attributes"),
            "dag/probe/entry.dag export-ignore\n*.dag text eol=crlf\n",
        )
        .expect("attributes");
        let slice =
            observe_binary_source_slice(&r.0, BinarySourceRevision::Commit { commit: c }, &roots())
                .expect("slice");
        let exported = export_binary_source_slice(&r.0, &slice).expect("exported");
        assert_eq!(
            std::fs::read(exported.join("dag/probe/entry.dag")).ok(),
            Some(b"module probe.entry\nfn main() -> Int { 1 }\n".to_vec()),
            "the export-ignored entry is exported, byte for byte"
        );
        assert_eq!(
            std::fs::read(exported.join("src/v2/std/x.dag")).ok(),
            Some(b"module v2.std.x\nfn x() -> Int { 2 }\n".to_vec()),
            "no end-of-line conversion is applied"
        );
        remove_exported_slice(&exported);
    }

    /// THE CLOSURE AXIS MOVES WITH A ROOT'S TREE AND WITH NOTHING ELSE: a commit that changes a file
    /// under a source root is another slice; a commit that changes only a file outside every root is
    /// the same slice, so the binaries of both share one program.
    #[test]
    fn the_closure_axis_moves_with_a_source_root_and_nothing_else() {
        let (r, c1) = two_root_repo("closure-axis");
        let slice = |c: &str| {
            observe_binary_source_slice(
                &r.0,
                BinarySourceRevision::Commit {
                    commit: c.to_string(),
                },
                &roots(),
            )
            .expect("slice")
            .closure
        };
        r.write("README", "still outside every root\n");
        let c2 = r.commit();
        assert_eq!(slice(&c1), slice(&c2));
        r.write("src/v2/std/x.dag", "module v2.std.x\nfn x() -> Int { 3 }\n");
        let c3 = r.commit();
        assert_ne!(slice(&c2), slice(&c3));
    }

    /// A revision the checkout's object store does not hold, or a root with no tree at it, refuses.
    #[test]
    fn a_revision_the_checkout_does_not_hold_refuses() {
        let (r, _) = two_root_repo("absent-revision");
        let absent = BinarySourceRevision::Commit {
            commit: "1111111111111111111111111111111111111111".to_string(),
        };
        let refused = observe_binary_source_slice(&r.0, absent, &roots()).expect_err("refused");
        assert!(refused.contains("does not hold"), "{refused}");
        let c = r.git(&["rev-parse", "HEAD"]);
        let missing_root = observe_binary_source_slice(
            &r.0,
            BinarySourceRevision::Commit { commit: c },
            &["dag".to_string(), "nowhere".to_string()],
        )
        .expect_err("refused");
        assert!(
            missing_root.contains("no tree at the source root nowhere"),
            "{missing_root}"
        );
    }

    /// A SECOND CALL HITS: a program committed under a slice is read back by the addressed lookup,
    /// with no source tree on disk, from any working directory (the scope has no workspace axis).
    #[test]
    fn a_committed_program_is_read_back_by_its_slice() {
        let (r, c) = two_root_repo("round-trip");
        let store = r.0.join("bin").join(STORE_LEAF);
        let slice =
            observe_binary_source_slice(&r.0, BinarySourceRevision::Commit { commit: c }, &roots())
                .expect("slice");
        let scope = binary_slice_scope(
            "sha256:compiler-a",
            &roots(),
            "Modules/Refuse",
            "dag/probe/entry.dag",
            &["main".to_string()],
        );
        assert!(matches!(
            lookup_addressed(&store, &scope, &slice.closure),
            Lookup::Miss
        ));
        let exported = export_binary_source_slice(&r.0, &slice).expect("exported");
        let committed = commit(
            &store,
            &exported,
            &scope,
            Some(&slice),
            read_set(
                &exported,
                &[("file", "dag/probe/entry.dag"), ("dir", "src/v2")],
            ),
            &empty_record(),
        );
        assert!(matches!(committed, Commit::Stored { .. }), "stored");
        remove_exported_slice(&exported);
        assert!(matches!(
            lookup_addressed(&store, &scope, &slice.closure),
            Lookup::Hit { .. }
        ));
        let other_admission = binary_slice_scope(
            "sha256:compiler-a",
            &roots(),
            "Modules/Admit",
            "dag/probe/entry.dag",
            &["main".to_string()],
        );
        assert!(
            matches!(
                lookup_addressed(&store, &other_admission, &slice.closure),
                Lookup::Miss
            ),
            "a program stored under one custom-root admission is not served to another"
        );
    }

    /// A STALE ENTRY OF ANOTHER BINARY IS NEVER USED. A program of another compiler identity lives at
    /// another address, so this binary's lookup misses; and that program's bytes placed at THIS
    /// binary's address are refused as corrupt by the envelope, which names the key it was sealed
    /// under. The red: a lookup that served whatever file sat at the address would answer Hit.
    #[test]
    fn a_program_of_another_binary_is_missed_or_refused_never_served() {
        let (r, c) = two_root_repo("stale-identity");
        let store = r.0.join("bin").join(STORE_LEAF);
        let slice =
            observe_binary_source_slice(&r.0, BinarySourceRevision::Commit { commit: c }, &roots())
                .expect("slice");
        let scope_of = |compiler: &str| {
            binary_slice_scope(
                compiler,
                &roots(),
                "Modules/Refuse",
                "dag/probe/entry.dag",
                &["main".to_string()],
            )
        };
        let exported = export_binary_source_slice(&r.0, &slice).expect("exported");
        let other = scope_of("sha256:another-binary");
        assert!(matches!(
            commit(
                &store,
                &exported,
                &other,
                Some(&slice),
                read_set(&exported, &[("file", "dag/probe/entry.dag")]),
                &empty_record(),
            ),
            Commit::Stored { .. }
        ));
        let this = scope_of("sha256:this-binary");
        assert!(matches!(
            lookup_addressed(&store, &this, &slice.closure),
            Lookup::Miss
        ));
        std::fs::copy(
            program_path(&store, &program_key(&other, &slice.closure)),
            program_path(&store, &program_key(&this, &slice.closure)),
        )
        .expect("planted");
        assert!(matches!(
            lookup_addressed(&store, &this, &slice.closure),
            Lookup::Corrupt { .. }
        ));
        remove_exported_slice(&exported);
    }

    /// THE KEY IS COMPLETE ONLY OVER THE SLICE: a resolve that consulted anything outside the source
    /// roots commits nothing, because the slice does not address that input.
    #[test]
    fn a_read_set_outside_the_slice_commits_nothing() {
        let (r, c) = two_root_repo("outside-read");
        let store = r.0.join("bin").join(STORE_LEAF);
        let slice =
            observe_binary_source_slice(&r.0, BinarySourceRevision::Commit { commit: c }, &roots())
                .expect("slice");
        let scope = binary_slice_scope(
            "sha256:compiler-a",
            &roots(),
            "Modules/Refuse",
            "dag/probe/entry.dag",
            &["main".to_string()],
        );
        let exported = export_binary_source_slice(&r.0, &slice).expect("exported");
        for outside in ["README", "/etc/hostname", "dag/../README", "dagger/x.dag"] {
            let refused = commit(
                &store,
                &exported,
                &scope,
                Some(&slice),
                read_set(
                    &exported,
                    &[("file", "dag/probe/entry.dag"), ("probe", outside)],
                ),
                &empty_record(),
            );
            assert!(
                matches!(&refused, Commit::Refused { cause } if cause.contains("outside the binary's source slice")),
                "{outside} must refuse the commit"
            );
        }
        assert!(matches!(
            lookup_addressed(&store, &scope, &slice.closure),
            Lookup::Miss
        ));
        remove_exported_slice(&exported);
    }
}
