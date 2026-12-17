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
//! directory rows; the srv1 lab and live stores are declared by roadmap node
//! host-accounts-are-trust-boundaries and converged by roadmap node
//! instances-deploy-only-through-the-release-pair-route), never by this module: a binary with no such directory beside it has no
//! store, and runs exactly as before this module existed.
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
    pub graph: Rc<ResolvedGraph>,
    pub source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    pub subject: crate::v1_rt::Hash,
}

impl SharedCodec for ResolvedProgramRecord {
    fn encode(&self, enc: &mut Encoder) {
        self.graph.encode(enc);
        self.source_indices.encode(enc);
        self.subject.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(ResolvedProgramRecord {
            graph: SharedCodec::decode(dec)?,
            source_indices: SharedCodec::decode(dec)?,
            subject: SharedCodec::decode(dec)?,
        })
    }
}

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
    match std::fs::metadata(&root) {
        Ok(m) if m.is_dir() => Ok(Some(root)),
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
        let anchored = if Path::new(root).is_absolute() {
            PathBuf::from(root)
        } else {
            workspace_root.join(root)
        };
        if store_root.starts_with(&anchored) {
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
    Ok(ProgramScope {
        compiler: compiler.to_string(),
        scope,
        slot: format!("{:x}", s.finalize()),
    })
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

fn anchored(workspace_root: &Path, path: &str) -> PathBuf {
    if Path::new(path).is_absolute() {
        PathBuf::from(path)
    } else {
        workspace_root.join(path)
    }
}

/// What a recorded path holds now. A FILE fact is its content digest, or the link text when the path
/// itself is a link (a followed link is recorded as a file fact on the link); a PROBE fact is the
/// path's kind; a DIRECTORY fact is the digest of the `.dag` listing beneath it as the resolve's own
/// walker (`collect_dag_files_result`) enumerates it. `Err` when the observation could not be made.
fn observe(workspace_root: &Path, kind: &str, path: &str) -> Result<String, String> {
    let at = anchored(workspace_root, path);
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
            if !std::fs::symlink_metadata(anchored(workspace_root, path))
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
fn manifest_text(scope: &ProgramScope, facts: &[ObservedFact]) -> String {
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

fn parse_manifest(text: &str, scope: &ProgramScope) -> Result<Vec<ObservedFact>, String> {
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

/// Whether every fact of a manifest still holds. `Ok(false)` when one does not -- the tree moved, a
/// miss for this manifest. `Err` when an observation cannot be made at all.
fn manifest_holds(workspace_root: &Path, facts: &[ObservedFact]) -> Result<bool, String> {
    for f in facts {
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
            Ok(false) => continue,
            Ok(true) => {}
            Err(cause) => return corrupt(format!("a recorded fact cannot be observed: {cause}")),
        }
        let key = program_key(scope, &closure);
        let program = program_path(root, &key);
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
        let key32 = match key_bytes(&key) {
            Ok(k) => k,
            Err(cause) => return corrupt_program(cause),
        };
        return match shared_codec::open_root_from::<ResolvedProgramRecord>(&key32, &mut file, size)
        {
            Ok(record) => {
                // Recency for the budget's least-recently-used order. A program whose time cannot be
                // refreshed is still the verified program; only its place in the eviction order is stale.
                let _ = std::fs::File::options()
                    .write(true)
                    .open(&program)
                    .and_then(|f| f.set_modified(std::time::SystemTime::now()));
                Lookup::Hit {
                    record,
                    key,
                    closure,
                    facts,
                }
            }
            Err(e) => corrupt_program(e.to_string()),
        };
    }
    Lookup::Miss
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

/// Encode, seal and publish the resolve's product under the key its observed read set completes, then
/// its manifest, then bound the programs held to the family budget.
pub(super) fn commit(
    root: &Path,
    workspace_root: &Path,
    scope: &ProgramScope,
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
    let facts = match observe_read_set(workspace_root, &recorded, &record.source_indices) {
        Ok(f) => f,
        Err(cause) => return Commit::Refused { cause },
    };
    let closure = closure_digest(&facts);
    let key = program_key(scope, &closure);
    let key32 = match key_bytes(&key) {
        Ok(k) => k,
        Err(cause) => return Commit::Refused { cause },
    };
    for dir in [layout(root).join(PROGRAMS_DIR), scope_dir(root, scope)] {
        if let Err(e) = std::fs::create_dir_all(&dir) {
            return fault(root, "creating", &dir, e).into();
        }
    }
    // The program is encoded straight into its private staging file and sealed there, never held
    // whole (shared_codec::seal_root_to), then linked into place create-new.
    let program = program_path(root, &key);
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
            return fault(root, "writing", &staging, e).into();
        }
    };
    if size > FAMILY_BUDGET_BYTES {
        let _ = std::fs::remove_file(&staging);
        return Commit::Refused {
            cause: format!(
                "the program is {size} bytes, over the family budget of {FAMILY_BUDGET_BYTES}"
            ),
        };
    }
    let linked = std::fs::hard_link(&staging, &program);
    let _ = std::fs::remove_file(&staging);
    let occupied = match linked {
        Ok(()) => false,
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => true,
        Err(e) => return fault(root, "publishing", &program, e).into(),
    };
    // The manifest is published AFTER the program, so a manifest names a program that was complete
    // when it appeared. An existing manifest for these facts is the same text.
    let manifest = manifest_path(root, scope, &closure);
    match publish(manifest.as_path(), manifest_text(scope, &facts).as_bytes()) {
        Ok(()) => {}
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => {}
        Err(e) => return fault(root, "publishing", &manifest, e).into(),
    }
    if occupied {
        return Commit::Occupied { key };
    }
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
        facts: facts.len(),
        evicted,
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
        if path.extension().is_none_or(|x| x != PROGRAM_SUFFIX) {
            continue;
        }
        let m = entry
            .metadata()
            .map_err(|e| fault(root, "inspecting", &path, e))?;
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
