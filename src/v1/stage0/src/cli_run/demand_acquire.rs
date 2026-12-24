//! Demand acquisition for entry compile, run, and selected claims.
//!
//! Governed roots supply imports, qualified references and proper ancestors by layout. A custom root permits other storage paths
//! and therefore supplies a census. One invocation retains those layout answers and the
//! parser's work. Each entry and its generated providers resolve in their own closure.
//!
//! Seed-growth receipt: `gunbc.run_demand_acquire_seed_growth`
//! `run_demand_acquire_seed_growth_justification`.

use super::entry_resolve::{
    new_multi_entry_index_acquired, EntryResolveRefusal, ReferenceSelectionTier, ResolveFailure,
};
use super::format_error_node;
use super::provider_acquire::{BatchFrontend, ParsedSource, ParsedSources};
use super::source_layout_lookup::module_storage_relative;
use super::{
    extract_module_path, workspace_relative_repo_path, workspace_root, ImportResolutionFactRaw,
    ModuleDeclarationFactRaw, ModuleGraphFactsLive, ModuleSourceIndex, MultiEntryIndex,
};
use crate::source_layout_seed_projection_generated::{
    layout_root_is_governed, LAYOUT_DEFAULT_TREE_DIRECTORY, LAYOUT_GOVERNED_ROOTS,
};
use crate::v1_compiler_compile::{
    self, CompilePipelineOptions, ResolvedPipelineResult, SourceFile,
};
use crate::v1_compiler_infer;
use crate::v1_std_core::{
    is_error_diagnostic, is_interpreter_blocking_diagnostic, ErrorNode, NewlineIndex,
};
use im::HashMap;
use std::cell::RefCell;
use std::collections::{BTreeSet, HashSet, VecDeque};
use std::path::Path;
use std::rc::Rc;

// THE READ-SET RECEIPT: the one seed addition the operator admitted for the planning fast lane
// (#gunbc.design_ruling::seed_read_set_receipt_is_admitted). Every filesystem fact demand acquisition
// consumes is recorded: a file it read, a path it probed and found absent (or could not admit), and a
// directory it enumerated. A change to any recorded path -- or under any recorded directory -- can change
// what this process acquires; a change to no recorded path cannot. When `GUNBC_READ_SET_OUT` names a file,
// each new fact is appended to it as one `<kind> <workspace-relative path>` line (kinds: file, probe, dir);
// unset, nothing is recorded or written. Appending as facts arrive (rather than at exit) keeps the receipt
// complete on every exit route, including process::exit and a refusal.
thread_local! {
    static READ_SET_SEEN: std::cell::RefCell<HashSet<String>> = std::cell::RefCell::new(HashSet::new());
}

// THE SAME RECEIPT, HELD IN PROCESS FOR THE RESOLVED-PROGRAM STORE (`resolved_program_store`). The
// store keys a stored program by the facts its resolve consulted, and those facts are exactly the ones
// this recorder sees -- so the store reads THIS receipt rather than keeping a second account of what a
// resolve read (gunbc.design_argument::single_authority). A process-wide set, not a thread-local one,
// so a fact recorded on another thread is not lost to the key. `None` when no store is collecting.
static READ_SET_COLLECTOR: std::sync::Mutex<Option<AcquiredReads>> = std::sync::Mutex::new(None);

/// The read-set facts an acquisition recorded, and for each directory and file what it held when the
/// acquisition first read it, so a publication can refuse a fact that moved after it was read.
#[derive(Default, Clone, Debug, PartialEq, Eq)]
pub(crate) struct AcquiredReads {
    pub facts: BTreeSet<(String, String)>,
    pub observed: std::collections::BTreeMap<(String, String), String>,
    /// How many times each file fact's digest had to be taken from disk because the recorder was
    /// never handed the bytes the route consumed. Ordinary routes cannot enter this map: a file fact
    /// without its bytes is refused by [`read_set_record_to`] where the only legitimate bytes-less
    /// record is a followed link, recorded by [`read_set_record_followed_link`] from the ancestor
    /// walk. A source read that is misrouted through the link entry lands here, and that is the
    /// second acquisition of unchanged bytes this spine forbids
    /// (gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once).
    pub disk_observed: std::collections::BTreeMap<(String, String), usize>,
    /// How many times each fact was RECORDED by a route, per `(kind, path)`. [`AcquiredReads::facts`]
    /// is a set, so it cannot show that the same file was acquired twice; this is what makes
    /// multiplicity visible, and its readers are this spine's controls (the settle controls, which
    /// must refuse a second acquisition of unchanged bytes). A cached answer replays its facts
    /// through [`read_set_replay`], which enters them without re-reading anything, so a replay is
    /// not an acquisition and does not raise this count. It is not written to the read-set receipt
    /// text: no consumer reads it there, and the receipt's format is not this spine's to change.
    pub acquisitions: std::collections::BTreeMap<(String, String), usize>,
}

impl AcquiredReads {
    fn insert(&mut self, kind: &str, path: &str, observation: Option<&str>) {
        self.facts.insert((kind.to_string(), path.to_string()));
        if let Some(observation) = observation {
            self.observed
                .entry((kind.to_string(), path.to_string()))
                .or_insert_with(|| observation.to_string());
        }
    }

    pub(crate) fn observed(&self, kind: &str, path: &str) -> Option<&str> {
        self.observed
            .get(&(kind.to_string(), path.to_string()))
            .map(String::as_str)
    }

    /// How many times this run digested `path` from disk instead of from bytes handed over.
    pub(crate) fn disk_observed(&self, path: &str) -> usize {
        self.disk_observed
            .get(&("file".to_string(), path.to_string()))
            .copied()
            .unwrap_or(0)
    }

    /// How many times a route recorded the `(kind, path)` fact: one per acquisition. A replay of a
    /// cached answer's facts is not an acquisition and is not counted here.
    pub(crate) fn acquisitions(&self, kind: &str, path: &str) -> usize {
        self.acquisitions
            .get(&(kind.to_string(), path.to_string()))
            .copied()
            .unwrap_or(0)
    }
}

pub(crate) type ReadFacts = Rc<AcquiredReads>;

thread_local! {
    static READ_FACT_FRAMES: RefCell<Vec<AcquiredReads>> = const { RefCell::new(Vec::new()) };
    /// What this run has already taken out of a physical row file: the bytes, under the size and
    /// modification time they were acquired at, and whether the ledger saw that acquisition. Keyed by
    /// the ONE canonical-path relation, so two routes that spell the same row differently are the same
    /// row. Kept only while an acquisition is in progress; see [`acquire_row_bytes`].
    static ACQUIRED_ROW_BYTES: RefCell<
        std::collections::BTreeMap<std::path::PathBuf, AcquiredRowBytes>,
    > = const { RefCell::new(std::collections::BTreeMap::new()) };
}

/// A physical row file as this run last held it.
struct AcquiredRowBytes {
    size: u64,
    mtime_ns: i64,
    content: String,
    /// Whether the ledger saw the acquisition that read these bytes. An unrecorded read is not an
    /// acquisition the ledger can answer for, so a later route that DOES record must read and record.
    recorded: bool,
}

/// How a caller is to account for the bytes it asked for.
pub(crate) enum RowAcquisition {
    /// These bytes came off disk now: record them beside the fact, they are this route's acquisition.
    Read(String),
    /// This run already acquired these unchanged bytes and the ledger already saw it; the fact is
    /// recorded and must not be recorded a second time.
    AlreadyAcquired(String),
}

/// THE ONE ACQUISITION A PHYSICAL ROW IS REMEMBERED UNDER. A row file is identified by the
/// canonical-path relation above -- the same identity the roots, the containment test and the store's
/// scope are keyed by -- beside the size and modification time its bytes carried when this run took
/// them. A second route to a row that has not moved is therefore THE SAME ACQUISITION: the caller keeps
/// the bytes already in hand, records nothing new, and the unchanged bytes leave the disk once
/// (gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once). A row whose size or
/// modification time moved is a different answer and is read again: this is the condition the piece
/// states, "a file with UNCHANGED bytes", not a licence to serve stale content.
///
/// Reuse is offered only while an acquisition is in progress, and only for a read the ledger saw: the
/// table is emptied when the last acquisition frame closes and when a collection starts, so no answer
/// crosses from one run into the next.
pub(crate) fn acquire_row_bytes(
    path: &Path,
    read: impl FnOnce() -> Result<String, String>,
) -> Result<RowAcquisition, String> {
    use std::os::unix::fs::MetadataExt;
    let recording = read_fact_frame_open() || read_set_collecting();
    let key = canonical_under_workspace(&workspace_root(), path);
    let identity = std::fs::metadata(path)
        .ok()
        .map(|meta| (meta.size(), meta.mtime_nsec()));
    if recording {
        if let Some((size, mtime_ns)) = identity {
            let held = ACQUIRED_ROW_BYTES.with(|rows| {
                rows.borrow().get(&key).and_then(|row| {
                    (row.recorded && row.size == size && row.mtime_ns == mtime_ns)
                        .then(|| row.content.clone())
                })
            });
            if let Some(content) = held {
                return Ok(RowAcquisition::AlreadyAcquired(content));
            }
        }
    }
    let content = read()?;
    if let Some((size, mtime_ns)) = identity {
        ACQUIRED_ROW_BYTES.with(|rows| {
            rows.borrow_mut().insert(
                key,
                AcquiredRowBytes {
                    size,
                    mtime_ns,
                    content: content.clone(),
                    recorded: recording,
                },
            );
        });
    }
    Ok(RowAcquisition::Read(content))
}

/// Forget every row this run acquired. Called when the last acquisition frame closes and when a
/// collection begins, so the table never outlives the acquisition it describes.
fn forget_acquired_row_bytes() {
    ACQUIRED_ROW_BYTES.with(|rows| rows.borrow_mut().clear());
}

struct ReadFactFrame;

impl Drop for ReadFactFrame {
    fn drop(&mut self) {
        let last = READ_FACT_FRAMES.with(|frames| {
            frames.borrow_mut().pop();
            frames.borrow().is_empty()
        });
        if last {
            forget_acquired_row_bytes();
        }
    }
}

fn read_fact_frame_open() -> bool {
    READ_FACT_FRAMES.with(|frames| !frames.borrow().is_empty())
}

/// Run `f` and hand back, beside its answer, every read-set fact recorded while it ran, whether or not
/// a receipt is collecting. A cache that keeps an answer keeps these with it and replays them on every
/// later hit, so an answer served from memory accounts for the reads that produced it.
pub(crate) fn with_read_facts<T>(f: impl FnOnce() -> T) -> (T, ReadFacts) {
    READ_FACT_FRAMES.with(|frames| frames.borrow_mut().push(AcquiredReads::default()));
    let frame = ReadFactFrame;
    let answer = f();
    let facts = READ_FACT_FRAMES.with(|frames| frames.borrow_mut().last_mut().map(std::mem::take));
    drop(frame);
    (answer, Rc::new(facts.unwrap_or_default()))
}

/// Record again facts a cached answer was produced from.
pub(crate) fn read_set_replay(reads: &AcquiredReads) {
    let out = std::env::var("GUNBC_READ_SET_OUT")
        .ok()
        .filter(|o| !o.is_empty());
    if out.is_none() && !read_set_collecting() && !read_fact_frame_open() {
        return;
    }
    for (kind, path) in &reads.facts {
        read_set_record_acquired(out.clone(), kind, path, reads.observed(kind, path));
    }
}

/// Start collecting every read-set fact this process records, until [`read_set_collect_take`].
pub(crate) fn read_set_collect_begin() {
    forget_acquired_row_bytes();
    if let Ok(mut slot) = READ_SET_COLLECTOR.lock() {
        *slot = Some(AcquiredReads::default());
    }
}

/// Stop collecting and hand back the facts as `(kind, workspace-relative path)` pairs. `None` when no
/// collection was running, or when the collector's lock was poisoned -- a collection that may have lost
/// facts is never answered as complete.
pub(crate) fn read_set_collect_take() -> Option<AcquiredReads> {
    READ_SET_COLLECTOR
        .lock()
        .ok()
        .and_then(|mut slot| slot.take())
}

fn read_set_collecting() -> bool {
    READ_SET_COLLECTOR.lock().is_ok_and(|slot| slot.is_some())
}

/// Whether any consumer of the read-set receipt is listening: the `GUNBC_READ_SET_OUT` file or the
/// in-process collection. A recording site that does extra work only for the receipt asks this.
pub(crate) fn read_set_recording() -> bool {
    read_fact_frame_open()
        || read_set_collecting()
        || std::env::var_os("GUNBC_READ_SET_OUT").is_some_and(|o| !o.is_empty())
}

pub(crate) fn read_set_record(kind: &str, path: &str) {
    read_set_record_chain(kind, path, None);
}

/// Record a source file and the links it was reached through, with the digest of the bytes that
/// were consumed bound to the file the chain ends at.
pub(crate) fn read_set_record_consumed(path: &str, content: &str) {
    read_set_record_chain("file", path, Some(content));
}

/// Whether recording a fact is an ACQUISITION. Every route counts as one except the one handing back
/// bytes this run already took out of the same physical file: that fact belongs to this frame (an answer
/// served here must account for the file it was built from), but the unchanged bytes left the disk once
/// already, so counting it again would report an acquisition that never happened
/// (gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once).
enum CountAcquisition {
    Yes,
    AlreadyAcquired,
    /// Recorded at the spelling a chain started from. The acquisition itself is noted
    /// where the chain ends, so one read of a file is never charged at both ends.
    Deferred,
}

/// Record the bytes of a row this run had already acquired. The fact enters the frame -- a roster
/// derived from these bytes is built here and must account for its source -- and raises no second
/// acquisition, because no read happened: the bytes came from the acquisition [`acquire_row_bytes`]
/// already remembers. The link chain is not walked again either; the links this path is reached through
/// were recorded by the acquisition that actually read it.
pub(crate) fn read_set_record_already_acquired(path: &str, content: &str) {
    let out = std::env::var("GUNBC_READ_SET_OUT")
        .ok()
        .filter(|o| !o.is_empty());
    if out.is_none() && !read_set_collecting() && !read_fact_frame_open() {
        return;
    }
    read_set_record_to_with(
        out,
        "file",
        path,
        Some(content),
        None,
        CountAcquisition::AlreadyAcquired,
    );
}

fn read_set_record_chain(kind: &str, path: &str, consumed: Option<&str>) {
    read_set_record_chain_from(kind, path, consumed, None);
}

fn read_set_record_chain_from(
    kind: &str,
    path: &str,
    consumed: Option<&str>,
    decided: Option<&str>,
) {
    let out = std::env::var("GUNBC_READ_SET_OUT")
        .ok()
        .filter(|o| !o.is_empty());
    if out.is_none() && !read_set_collecting() && !read_fact_frame_open() {
        return;
    }
    // ONE READ IS ONE ACQUISITION, NOTED WHERE THE CHAIN ENDS. A file fact carried by bytes travels to
    // the file the walk resolves to, so the spelling it was asked under and that referent are ONE
    // acquisition: the fact still enters at the asked spelling, and the count is taken after the walk,
    // at the referent when links were followed and at the spelling when they were not
    // (gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once).
    let defer_count = kind == "file" && consumed.is_some();
    read_set_record_to_with(
        out.clone(),
        kind,
        path,
        consumed,
        decided,
        if defer_count {
            CountAcquisition::Deferred
        } else {
            CountAcquisition::Yes
        },
    );
    let root = workspace_root();
    let original = root.join(path);
    if original
        .canonicalize()
        .is_ok_and(|actual| actual == original)
    {
        if defer_count {
            read_set_note_acquisition(kind, path);
        }
        return;
    }

    // A containment decision is made about the DIRECTORY the candidate sits in, so its walk covers the
    // parent only: a link in the last component is not part of the decision, and following one there
    // digests bytes the decision never reads.
    let walked = if kind == "contain" {
        Path::new(path)
            .parent()
            .map(|dir| dir.to_path_buf())
            .unwrap_or_default()
    } else {
        std::path::PathBuf::from(path)
    };
    // A change to a followed link or to its referent can invalidate the original spelling.
    // Keep negative probes under linked directories as well. On a cycle the file operation
    // refuses; the links already observed still account for that refusal.
    let mut current = root;
    let mut remaining = walked;
    let mut links = HashSet::new();
    loop {
        let mut parts = remaining.components();
        let Some(part) = parts.next() else {
            break;
        };
        let tail = parts.as_path().to_owned();
        match part {
            std::path::Component::ParentDir => {
                current.pop();
            }
            _ => current.push(part.as_os_str()),
        }
        if let Ok(target) = current.read_link() {
            read_set_record_followed_link(out.clone(), &super::module_index_path_key(&current));
            if !links.insert(current.clone())
                && original.canonicalize().is_err_and(|e| {
                    !matches!(
                        e.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                    )
                })
            {
                if defer_count {
                    read_set_note_acquisition(kind, path);
                }
                return;
            }
            current.pop();
            remaining = target.join(tail);
        } else {
            remaining = tail;
        }
    }
    if links.is_empty() {
        if defer_count {
            read_set_note_acquisition(kind, path);
        }
        return;
    }
    if kind == "contain" {
        // The walk resolved the directory the candidate sits in. The candidate is accounted for at
        // that place, as a probe: its existence is a fact the store must see, and its bytes are not,
        // because the containment decision never read them.
        let referent = match Path::new(path).file_name() {
            Some(name) => super::module_index_path_key(&current.join(name)),
            None => super::module_index_path_key(&current),
        };
        read_set_record_to(out, "probe", &referent, None, None);
        return;
    }
    let referent = super::module_index_path_key(&current);
    if kind == "file" && consumed.is_none() {
        // The walk saw a link and never read what it points at, so this is the one
        // legitimate bytes-less file fact and it goes by the followed-link route.
        read_set_record_followed_link(out, &referent);
    } else {
        // The chain ends here, and this is where the one acquisition of these bytes is noted.
        read_set_record_to(out, kind, &referent, consumed, None);
    }
}

/// The recorder with its destination passed in, so a test never touches the process-wide variable.
///
/// A file fact is recorded WITH the bytes the route consumed. A route that holds no bytes has read
/// nothing to account for, and recording one anyway would leave the digest to be taken from disk
/// later -- a second acquisition of bytes nobody changed, which this spine forbids
/// (gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once). The one route with a
/// legitimate bytes-less file fact is a followed link, and it arrives through
/// [`read_set_record_followed_link`].
fn read_set_record_to(
    out: Option<String>,
    kind: &str,
    path: &str,
    consumed: Option<&str>,
    decided: Option<&str>,
) {
    read_set_record_to_with(out, kind, path, consumed, decided, CountAcquisition::Yes);
}

fn read_set_record_to_with(
    out: Option<String>,
    kind: &str,
    path: &str,
    consumed: Option<&str>,
    decided: Option<&str>,
    count: CountAcquisition,
) {
    assert!(
        !(kind == "file" && consumed.is_none()),
        "a file fact is recorded with the bytes it consumed: {path} was recorded without them"
    );
    read_set_record_observed_with(out, kind, path, consumed, decided, count);
}

/// Record a followed link. The walk saw the link with `fs::read_link` and never read what it points
/// at, so this is the only route allowed to record a file fact whose bytes nobody handed over: the
/// digest has to come from the referent, and it must, because retargeting the link has to change the
/// read-set note that keys a stored program.
fn read_set_record_followed_link(out: Option<String>, path: &str) {
    read_set_record_observed_with(out, "file", path, None, None, CountAcquisition::Yes);
}

fn read_set_record_observed_with(
    out: Option<String>,
    kind: &str,
    path: &str,
    consumed: Option<&str>,
    decided: Option<&str>,
    count: CountAcquisition,
) {
    // The count counts reads. A file fact recorded without bytes is the walk noting a link it
    // followed and never read, so it is an observation of a path already acquired and raises no
    // second acquisition of bytes nobody changed. A fact recorded with bytes this run already holds
    // (`CountAcquisition::AlreadyAcquired`) is the same case from the other side: nobody read.
    if matches!(count, CountAcquisition::Yes) && !(kind == "file" && consumed.is_none()) {
        read_set_note_acquisition(kind, path);
    }
    let held = read_fact_frame_open() || read_set_collecting();
    let observation = match kind {
        "dir" if held => Some(super::resolved_program_store::observe_directory(
            &workspace_root(),
            path,
        )),
        "file" if held => {
            if consumed.is_none() {
                read_set_note_disk_observation(path);
            }
            Some(super::resolved_program_store::file_observation(
                &workspace_root(),
                path,
                consumed,
            ))
        }
        "contain" if held => Some(match decided {
            Some(observed) => observed.to_string(),
            None => super::resolved_program_store::containment_observation(&workspace_root(), path),
        }),
        _ => None,
    };
    read_set_record_acquired(out, kind, path, observation.as_deref());
}

fn read_set_note_acquisition(kind: &str, path: &str) {
    let key = (kind.to_string(), path.to_string());
    READ_FACT_FRAMES.with(|frames| {
        for frame in frames.borrow_mut().iter_mut() {
            *frame.acquisitions.entry(key.clone()).or_insert(0) += 1;
        }
    });
    if let Ok(mut slot) = READ_SET_COLLECTOR.lock() {
        if let Some(reads) = slot.as_mut() {
            *reads.acquisitions.entry(key).or_insert(0) += 1;
        }
    }
}

fn read_set_note_disk_observation(path: &str) {
    let key = ("file".to_string(), path.to_string());
    READ_FACT_FRAMES.with(|frames| {
        for frame in frames.borrow_mut().iter_mut() {
            *frame.disk_observed.entry(key.clone()).or_insert(0) += 1;
        }
    });
    if let Ok(mut slot) = READ_SET_COLLECTOR.lock() {
        if let Some(reads) = slot.as_mut() {
            *reads.disk_observed.entry(key).or_insert(0) += 1;
        }
    }
}

fn read_set_record_acquired(out: Option<String>, kind: &str, path: &str, listing: Option<&str>) {
    READ_FACT_FRAMES.with(|frames| {
        for frame in frames.borrow_mut().iter_mut() {
            frame.insert(kind, path, listing);
        }
    });
    if let Ok(mut slot) = READ_SET_COLLECTOR.lock() {
        if let Some(reads) = slot.as_mut() {
            reads.insert(kind, path, listing);
        }
    }
    let Some(out) = out.filter(|o| !o.is_empty()) else {
        return;
    };
    if !matches!(kind, "file" | "probe" | "dir") {
        return;
    }
    let line = format!("{kind} {path}");
    let fresh = READ_SET_SEEN.with(|seen| seen.borrow_mut().insert(format!("{out}\t{line}")));
    if !fresh {
        return;
    }
    use std::io::Write;
    let written = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&out)
        .and_then(|mut f| writeln!(f, "{line}"));
    if let Err(e) = written {
        // A receipt that silently lost a fact would let a skip decision trust an incomplete read set.
        eprintln!("error: read-set receipt {out} could not record `{line}`: {e}");
        std::process::exit(2);
    }
}

/// Resolve an entry for the interpreter with the compiler's complete occurrence transport.
/// Every provider round goes through the shared entry compiler.
///
/// DIAGNOSTIC BOUNDARY (the correctness condition this preserves): the lossy core refused
/// parse / resolve / normalize / typed-blocking failures BEFORE a graph was ever handed to the
/// interpreter. The `.dag` pipeline instead returns those failures as DATA -- and some live OUTSIDE
/// `graph.diagnostics`, only in `ResolvedPipelineResult.diagnostics` (front-end and normalize diags).
/// So the COMPLETE settled set is classified here, in the lossy stage order, and an absent graph is
/// refused -- before any interpreter effect or listener is created. run's own downstream gate (on
/// `graph.diagnostics` alone) cannot see the front-end / normalize diags; this wrapper must.
///
/// The run-settle option set (complexity / ownership / test-reference off) keeps run's diagnostic set
/// and cost equal to the loop it replaces: run's consumer reads no ownership facts and no complexity
/// report, and the interpreter does not enforce the test-reference gate (a `test` declaration is
/// entered only by the witness runner), so none of the three may be added to a run.
#[allow(clippy::type_complexity)]
pub fn resolve_entry_graph_demand_acquired(
    source_roots: &[String],
    entry_file: &str,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        Rc<HashMap<String, Rc<NewlineIndex>>>,
    ),
    String,
> {
    resolve_entry_graph_demand_acquired_scoped(source_roots, entry_file, &[])
}

/// The same settle, owing bodies only for what `requested` functions transitively demand
/// (`DeclarationScope::ReachableFrom`); an empty `requested` is `EveryDeclaration`, the whole-closure
/// typecheck. Signatures of every function still resolve, so imports and names refuse as before;
/// only the bodies of declarations no requested function can reach go uninferred.
#[allow(clippy::type_complexity)]
pub fn resolve_entry_graph_demand_acquired_scoped(
    source_roots: &[String],
    entry_file: &str,
    requested: &[String],
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        Rc<HashMap<String, Rc<NewlineIndex>>>,
    ),
    String,
> {
    let acquisition = DemandAcquisition::for_entry(source_roots, CustomRootDuplicate::Refuse)?;
    let entry = acquisition
        .resolve_path(entry_file, requested)
        .map_err(|e| e.message().to_string())?;
    Ok((entry.graph, entry.source_indices))
}

fn pre_typecheck_errors<'a>(
    resolved: &'a ResolvedPipelineResult,
    graph: &'a v1_compiler_compile::ResolvedGraph,
) -> impl Iterator<Item = &'a Rc<ErrorNode>> {
    resolved
        .diagnostics
        .iter()
        .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
        .filter(|d| !graph.diagnostics.iter().any(|g| Rc::ptr_eq(g, d)))
}

pub(super) struct ResolvedEntry {
    pub sources: Vec<Rc<SourceFile>>,
    pub graph: Rc<v1_compiler_compile::ResolvedGraph>,
    pub source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
}

fn resolved_entry(
    sources: Vec<Rc<SourceFile>>,
    resolved: Rc<ResolvedPipelineResult>,
) -> Result<ResolvedEntry, EntryResolveRefusal> {
    let graph = match resolved.graph.clone() {
        Some(graph) => graph,
        // No settled graph: a front-end failure (parse / resolve / occurrence). Reproduce the lossy
        // parse / resolve refusal text. Rebuild the source-index map from the front-end's newline
        // indices so locations still carry line:column even with no graph.
        None => {
            let source_indices = Rc::new(
                resolved
                    .newline_indices
                    .iter()
                    .map(|nl| (nl.file.clone(), nl.clone()))
                    .collect::<HashMap<String, Rc<NewlineIndex>>>(),
            );
            return Err(EntryResolveRefusal::ClosureDiagnostics {
                message: super::format_error_nodes(&resolved.diagnostics, &source_indices),
            });
        }
    };
    // The pipeline carries a `std` source-index map; the run contract carries an `im` map, as before.
    let source_indices: Rc<HashMap<String, Rc<NewlineIndex>>> = Rc::new(
        resolved
            .source_indices
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect::<HashMap<String, Rc<NewlineIndex>>>(),
    );
    // Resolve / normalize / front-end errors: settled diagnostics that are errors but are NOT part of
    // the typed graph (front-end + normalize diags live only on the pipeline result). The lossy core
    // refused these with `is_error_diagnostic` BEFORE its typed stage -- reproduce that ordering.
    let pre_typed: Vec<_> = pre_typecheck_errors(&resolved, &graph).collect();
    if !pre_typed.is_empty() {
        return Err(EntryResolveRefusal::ClosureDiagnostics {
            message: pre_typed
                .iter()
                .map(|d| format_error_node(d, &source_indices))
                .collect::<Vec<_>>()
                .join("\n"),
        });
    }
    // Typed stage: the interpreter-blocking typecheck diagnostics -- exactly the lossy typed branch
    // (filter `is_interpreter_blocking_diagnostic`, one `format_error_node` each, joined).
    let typed_blocking: Vec<String> = graph
        .diagnostics
        .iter()
        .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
        .map(|d| format_error_node(d, &source_indices))
        .collect();
    if !typed_blocking.is_empty() {
        return Err(EntryResolveRefusal::ClosureDiagnostics {
            message: typed_blocking.join("\n"),
        });
    }
    // No blocking diagnostic (clean, or advisory-only): run may evaluate -- it re-gates on
    // `graph.diagnostics` downstream, which now carries the full typed set the interpreter enforces.
    Ok(ResolvedEntry {
        sources,
        graph,
        source_indices,
    })
}

/// What an ENTRY COMPILE emits from: the final ordered closure and the ONE complete `.dag` resolution
/// of it. Generated providers the entry demands join the closure exactly as `gunbc run` acquires
/// them (same layout answers, same snapshot-seeded rebuild for a provider outside the acquired
/// index), but every provider round is a complete `.dag` compile and the round that settles is the
/// result emission starts from: the settled closure is never resolved a second time.
pub(crate) fn demand_acquired_entry_resolved(
    source_roots: &[String],
    entry_file: &str,
    duplicates: CustomRootDuplicate,
    options: Rc<v1_compiler_compile::CompilePipelineOptions>,
) -> Result<
    (
        Vec<Rc<v1_compiler_compile::SourceFile>>,
        Rc<v1_compiler_compile::ResolvedPipelineResult>,
    ),
    String,
> {
    let acquisition = DemandAcquisition::for_entry(source_roots, duplicates)?;
    if let Some(refusal) = entry_spelling_refusal(source_roots, entry_file) {
        return Err(refusal);
    }
    let (module, source) = read_entry(entry_file).map_err(|e| e.message().to_string())?;
    acquisition
        .settle(&module, &source, options)
        .map_err(ResolveFailure::into_message)
}

/// A missing path can acquire a binding later. A located, unreadable source refuses.
pub(super) fn read_source_snapshot(path: &Path, rel: &str) -> std::io::Result<Option<String>> {
    use std::io::{Error, ErrorKind};
    let link = match path.symlink_metadata() {
        Ok(metadata) => metadata,
        Err(error) => {
            read_set_record("probe", rel);
            return if matches!(error.kind(), ErrorKind::NotFound | ErrorKind::NotADirectory) {
                Ok(None)
            } else {
                Err(error)
            };
        }
    };
    let metadata = if link.is_symlink() {
        path.metadata()
    } else {
        Ok(link)
    };
    let regular = metadata.and_then(|m| {
        if m.is_file() {
            Ok(())
        } else {
            Err(Error::new(
                ErrorKind::InvalidData,
                "expected a regular source file",
            ))
        }
    });
    if regular.is_err() {
        read_set_record("probe", rel);
        regular?;
    }
    // ONE READ-THEN-RECORD ROUTE: the bytes are read first and the fact is recorded with them in
    // hand, so digesting the file never opens it a second time. Recording before the read made the
    // recorder observe the bytes from disk and then read them again for the caller. A file this route
    // could not read is not a file it consumed, so it is never a file fact -- but the path was still
    // consulted, and the receipt's contract covers paths a resolve never got in, so the refusal
    // leaves a probe behind like the two arms above it.
    match acquire_row_bytes(path, || {
        std::fs::read_to_string(path).map_err(|e| e.to_string())
    }) {
        Ok(RowAcquisition::Read(content)) => {
            read_set_record_consumed(rel, &content);
            Ok(Some(content))
        }
        Ok(RowAcquisition::AlreadyAcquired(content)) => {
            read_set_record_already_acquired(rel, &content);
            Ok(Some(content))
        }
        Err(message) => {
            read_set_record("probe", rel);
            Err(Error::new(ErrorKind::Other, message))
        }
    }
}

fn normalize_spelling(spelled: &Path) -> std::path::PathBuf {
    let mut parts: Vec<std::path::Component> = Vec::new();
    for part in spelled.components() {
        match part {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                if parts.last().is_some_and(|last| {
                    !matches!(
                        last,
                        std::path::Component::RootDir
                            | std::path::Component::Prefix(_)
                            | std::path::Component::ParentDir
                    )
                }) {
                    parts.pop();
                    continue;
                }
                parts.push(part);
            }
            other => parts.push(other),
        }
    }
    let mut out = std::path::PathBuf::new();
    for part in parts {
        out.push(part.as_os_str());
    }
    out
}

fn entry_spelling_refusal(source_roots: &[String], entry_file: &str) -> Option<String> {
    if source_roots.is_empty() {
        return None;
    }
    let ws = workspace_root();
    let written = workspace_anchored(&ws, Path::new(entry_file));
    let spelled = normalize_spelling(&written);
    let anchored_roots: Vec<std::path::PathBuf> = source_roots
        .iter()
        .map(|root| normalize_spelling(&workspace_anchored(&ws, Path::new(root))))
        .collect();
    if !anchored_roots.iter().any(|root| spelled.starts_with(root)) {
        return None;
    }
    let dir = located_directory_identity(&written);
    let root_identities: Vec<std::path::PathBuf> = source_roots
        .iter()
        .map(|root| normalize_spelling(&source_root_identity(root)))
        .collect();
    if root_identities.iter().any(|root| dir.starts_with(root)) {
        return None;
    }
    Some(format!(
        "the entry {entry_file} is spelled under a source root, but its directory is {}, which no \
         source root holds; a keyed read of that module refuses it",
        dir.display()
    ))
}

fn read_entry(path: &str) -> Result<(String, Rc<SourceFile>), EntryResolveRefusal> {
    let rel = super::workspace_relative_entry_path(path);
    let content = read_source_snapshot(Path::new(path), &rel)
        .map_err(|e| EntryResolveRefusal::ResolveInfrastructure {
            message: format!("failed to read entry {path}: {e}"),
        })?
        .ok_or_else(|| EntryResolveRefusal::EntryMissing {
            message: format!("entry file does not exist or is not a file: {path}"),
        })?;
    let module =
        extract_module_path(&content).ok_or_else(|| EntryResolveRefusal::ClosureDiagnostics {
            message: format!(
                "entry {path} has no `module` declaration, so a layout closure cannot start"
            ),
        })?;
    Ok((module, Rc::new(SourceFile { path: rel, content })))
}

type LayoutRead<'a> =
    &'a dyn Fn(&str) -> Result<Option<Rc<v1_compiler_compile::SourceFile>>, String>;

/// The parsed imports of the source snapshots that supplied this index.
struct AcquiredLayoutClosure {
    syntax: ParsedSources,
    sources: ModuleSourceIndex,
    imports: Vec<(String, String)>,
    /// The acquisition's second edge source, from the SAME front-end parse as
    /// `imports`: a module this closure admitted because a parsed source
    /// REFERENCES it (a qualified use with no `import` for it). Ancestors of a
    /// declaring module and already-imported targets are excluded -- those
    /// edges the `imports` list already carries. The running-program closure
    /// (gunbc.plans.interpreter_back_doors::running-program-closure-is-compiler-generated)
    /// is the transitive reach over `imports` THEN these, first-seen-wins, so
    /// the strict reference-derived provider a consumer-body value needs is
    /// admitted by the compiler ONCE and handed forward, never re-derived.
    reference_demands: Vec<(String, String)>,
    /// Every module this acquisition admitted, as (module, workspace path) in
    /// admission order. The running-program closure resolves edge targets
    /// through THIS table only; a target absent from it was never admitted.
    admitted: Vec<(String, String)>,
}

fn close_over_layout(
    seeds: Vec<(String, Rc<SourceFile>)>,
    read: LayoutRead,
    frontend: &mut BatchFrontend,
) -> Result<AcquiredLayoutClosure, ResolveFailure> {
    let mut index: ModuleSourceIndex = seeds.iter().cloned().collect();
    let mut queue = VecDeque::from(seeds);
    let mut syntax = ParsedSources::new();
    let mut imports = Vec::new();
    let mut reference_demands = Vec::new();
    let mut admitted: Vec<(String, String)> = Vec::new();
    let mut known: HashSet<String> = index.keys().cloned().collect();
    while let Some((module, source)) = queue.pop_front() {
        admitted.push((module.clone(), source.path.clone()));
        let parsed = frontend.parse(&source);
        let (demanded, parsed_imports) =
            demanded_module_names(&parsed, &module, &known, &|name| match index.get(name) {
                Some(seed) => Ok(Some(seed.clone())),
                None => read(name),
            })?;
        syntax.insert(source.path.clone(), parsed);
        // The second edge source, from this same parse: demanded names that are
        // not already-recorded imports, INCLUDING this module's ancestors. An
        // ancestor declarer is a source the compilation really acquires
        // (`extend_with_layout_ancestor_declarers` joins it to the program), so
        // the handed-forward closure must carry the edge -- dropping ancestor
        // names here made the hand-in incomplete for the fx.a.b/AncestorRecord
        // class (side-chat P1-1a, msg_94c1e0bc). Sorted by demanded's own order.
        reference_demands.extend(
            demanded
                .iter()
                .filter(|name| !parsed_imports.iter().any(|i| i == *name))
                .cloned()
                .map(|target| (source.path.clone(), target)),
        );
        imports.extend(
            parsed_imports
                .into_iter()
                .map(|target| (source.path.clone(), target)),
        );
        for name in demanded {
            if index.contains_key(&name) {
                continue;
            }
            let Some(acquired) = read(&name)? else {
                continue;
            };
            known.insert(name.clone());
            index.insert(name.clone(), acquired.clone());
            queue.push_back((name, acquired));
        }
    }
    Ok(AcquiredLayoutClosure {
        syntax,
        sources: index,
        imports,
        reference_demands,
        admitted,
    })
}

/// Layout answers and parse work live for one invocation. Each entry still resolves in its own closure.
pub(crate) struct DemandAcquisition {
    source_roots: Vec<String>,
    duplicates: CustomRootDuplicate,
    population: CustomRootPopulation,
    custom: std::collections::HashMap<String, Rc<SourceFile>>,
    census_facts: ReadFacts,
    reads: RefCell<std::collections::HashMap<String, (LayoutReadAnswer, ReadFacts)>>,
    frontend: RefCell<BatchFrontend>,
    /// The LAST layout acquisition's edge tables, kept for the running-program
    /// closure (see `AcquiredLayoutClosure::reference_demands`). `settle_with`
    /// recomputes each round's index through `build_demand_acquired_index`, so
    /// these always describe the index the round compiles against.
    layout_edges: RefCell<Vec<(String, String)>>,
    layout_reference_edges: RefCell<Vec<(String, String)>>,
    layout_admitted: RefCell<std::collections::HashMap<String, String>>,
    /// The admission-ordered PATHS of the most recent acquisition round
    /// (seeds in seed order, then FIFO worklist). THE RUNNING-PROGRAM CLOSURE
    /// IS THIS TABLE, handed forward unchanged -- the actual per-round source
    /// population the compilation acquires, including generated-provider seeds
    /// and ancestor declarers. Ordering contract: seeds first in seed order
    /// (entry, then providers in discovery order, the `providers` vector is
    /// append-only), then each newly admitted module once, in worklist order;
    /// first-seen-wins, no duplicates.
    layout_admitted_order: RefCell<Vec<String>>,
}

type LayoutReadAnswer = Result<Option<Rc<SourceFile>>, String>;

impl DemandAcquisition {
    fn new(
        source_roots: &[String],
        duplicates: CustomRootDuplicate,
        population: CustomRootPopulation,
    ) -> Result<Self, String> {
        let (custom, census_facts) =
            with_read_facts(|| custom_root_census_walk(source_roots, duplicates, population));
        Ok(Self {
            source_roots: source_roots.to_vec(),
            duplicates,
            population,
            custom: custom?,
            census_facts,
            reads: RefCell::default(),
            frontend: RefCell::default(),
            layout_edges: RefCell::default(),
            layout_reference_edges: RefCell::default(),
            layout_admitted: RefCell::default(),
            layout_admitted_order: RefCell::default(),
        })
    }

    pub(super) fn for_entry(
        roots: &[String],
        duplicates: CustomRootDuplicate,
    ) -> Result<Self, String> {
        Self::new(roots, duplicates, CustomRootPopulation::Modules)
    }

    pub(crate) fn for_claims(roots: &[String]) -> Result<Self, String> {
        Self::new(
            &super::claim_route_admitted_roots(roots)?,
            CustomRootDuplicate::Refuse,
            CustomRootPopulation::ClaimSources,
        )
    }

    pub(crate) fn read(&self, name: &str) -> LayoutReadAnswer {
        let cached = self.reads.borrow().get(name).cloned();
        if let Some((answer, facts)) = cached {
            read_set_replay(&facts);
            return answer;
        }
        let (answer, facts) = with_read_facts(|| {
            read_layout_module(&self.source_roots, &self.custom, name, self.duplicates)
        });
        self.reads
            .borrow_mut()
            .insert(name.to_string(), (answer.clone(), facts));
        answer
    }

    /// Record the facts this session's root admission read, which every resolve through it consumed.
    pub(crate) fn replay_admission_facts(&self) {
        read_set_replay(&self.census_facts);
    }

    /// What distinguishes one session's resolves from another's over the same roots: the custom-root
    /// population it admitted and how it treats a duplicate module.
    pub(crate) fn admission_identity(&self) -> String {
        admission_identity(self.population, self.duplicates)
    }

    pub(crate) fn entry_admission_identity(duplicates: CustomRootDuplicate) -> String {
        admission_identity(CustomRootPopulation::Modules, duplicates)
    }

    pub(crate) fn source_roots(&self) -> &[String] {
        &self.source_roots
    }

    pub(super) fn read_fixture_module(&self, module: &str) -> LayoutReadAnswer {
        let fresh = !self.reads.borrow().contains_key(module);
        let source = self.read(module)?;
        if fresh {
            if let Some(source) = &source {
                use std::sync::atomic::Ordering::Relaxed;
                super::CENSUS_COST_DISK_READS.fetch_add(1, Relaxed);
                super::CENSUS_COST_DISK_READ_BYTES.fetch_add(source.content.len() as u64, Relaxed);
            }
        }
        Ok(source)
    }

    fn build_demand_acquired_index(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        providers: &[String],
    ) -> Result<Rc<MultiEntryIndex>, ResolveFailure> {
        let mut seeds = vec![(module.to_string(), source.clone())];
        for provider in providers {
            if provider != module {
                let snapshot = self
                    .read(provider)?
                    .ok_or_else(|| format!("acquired provider {provider} has no layout source"))?;
                seeds.push((provider.clone(), snapshot));
            }
        }
        self.index_for_seeds(seeds, &|name| self.read(name))
    }

    fn index_for_seeds(
        &self,
        seeds: Vec<(String, Rc<SourceFile>)>,
        read: LayoutRead,
    ) -> Result<Rc<MultiEntryIndex>, ResolveFailure> {
        super::pre_entry_phase::mark_demand_acquired_path();
        let closure = super::pre_entry_phase::timed(
            "demand_layout_acquire",
            super::pre_entry_phase::PhaseScale::Closure,
            || close_over_layout(seeds, read, &mut self.frontend.borrow_mut()),
        )?;
        super::pre_entry_phase::record_demand_acquired_modules(closure.sources.len());
        *self.layout_edges.borrow_mut() = closure.imports.clone();
        *self.layout_reference_edges.borrow_mut() = closure.reference_demands.clone();
        *self.layout_admitted.borrow_mut() = closure
            .admitted
            .iter()
            .cloned()
            .collect::<std::collections::HashMap<_, _>>();
        *self.layout_admitted_order.borrow_mut() = closure
            .admitted
            .iter()
            .map(|(_, path)| path.clone())
            .collect();
        let facts =
            module_graph_facts_from_acquired(&closure.sources, closure.imports, &self.source_roots);
        Ok(Rc::new(new_multi_entry_index_acquired(
            closure.sources,
            &self.source_roots,
            facts,
            closure.syntax,
            self.frontend.borrow().symbols.clone(),
        )))
    }

    /// A custom seed root was already enumerated when this session admitted its roots.
    pub(super) fn seed_root_closure(&self, root: &Path) -> Result<Vec<Rc<SourceFile>>, String> {
        let spelling = root.to_string_lossy().into_owned();
        let retained = self
            .source_roots
            .iter()
            .any(|r| super::same_canonical_file(r, &spelling))
            && !source_root_is_governed_layout(&spelling);
        let mut seeds = Vec::new();
        if retained {
            let ws = workspace_root();
            for source in self.custom.values() {
                if under_source_roots(std::slice::from_ref(&spelling), &ws.join(&source.path)) {
                    seeds.push(source.clone());
                }
            }
        } else {
            let mut entries = Vec::new();
            read_set_record("dir", &workspace_relative_repo_path(&spelling));
            super::collect_dag_files_result(root, &mut entries)?;
            for entry in entries {
                let path = super::module_index_path_key(entry.path());
                let content = entry
                    .read()
                    .map_err(|e| format!("read {}: {e}", entry.path().display()))?;
                if !entry.is_derived() {
                    read_set_record_consumed(&path, &content);
                }
                if extract_module_path(&content).is_some() {
                    seeds.push(Rc::new(SourceFile { path, content }));
                }
            }
        }
        // Calls from the Rust host and its generated entry points are invisible
        // to the DAG reference walk. Give only seed assembly these extra entry
        // modules. Their own dependencies follow the ordinary closure below.
        let policy = seeds
            .iter()
            .find(|source| {
                extract_module_path(&source.content).as_deref()
                    == Some("v1.compiler.seed_host_policy")
            })
            .ok_or_else(|| "seed assembly requires v1.compiler.seed_host_policy".to_owned())?;
        let inputs = super::string_list_data_from_module_source(
            &policy.path,
            &policy.content,
            "seed_rust_module_inputs",
            false,
        )?;
        for name in inputs {
            let source = self
                .read(&name)?
                .ok_or_else(|| format!("seed_rust_module_inputs: no provider for {name}"))?;
            seeds.push(source);
        }
        seeds.sort_by(|a, b| a.path.cmp(&b.path));
        seeds.dedup_by(|a, b| a.path == b.path);
        self.seeded_closure(seeds)
    }

    pub(super) fn seeded_closure(
        &self,
        seeds: Vec<Rc<SourceFile>>,
    ) -> Result<Vec<Rc<SourceFile>>, String> {
        self.seeded_closure_with(seeds, &|name| self.read(name))
    }

    pub(super) fn seeded_closure_with(
        &self,
        seeds: Vec<Rc<SourceFile>>,
        read: LayoutRead,
    ) -> Result<Vec<Rc<SourceFile>>, String> {
        if seeds.is_empty() {
            return Ok(seeds);
        }
        let modules = seeds
            .iter()
            .map(|source| {
                (
                    extract_module_path(&source.content).unwrap_or_default(),
                    source.clone(),
                )
            })
            .collect();
        let index = self
            .index_for_seeds(modules, read)
            .map_err(ResolveFailure::into_message)?;
        super::extend_sources_to_both_closure_fixpoint(seeds, &index)
    }

    fn settle(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        options: Rc<CompilePipelineOptions>,
    ) -> Result<(Vec<Rc<SourceFile>>, Rc<ResolvedPipelineResult>), ResolveFailure> {
        self.settle_with(
            module,
            source,
            &options,
            |_| {},
            |sources, options| self.frontend.borrow_mut().compile(sources, options),
        )
    }

    /// THE RUNNING-PROGRAM CLOSURE, AS THE COMPILER SUPPLIES IT
    /// (gunbc.plans.interpreter_back_doors::running-program-closure-is-compiler-generated).
    /// This is THE ACTUAL PER-ROUND SOURCE POPULATION of the layout acquisition,
    /// handed forward unchanged: the admission-ordered paths of the round that
    /// acquired the index the program compiles against -- entry seed,
    /// generated-provider seeds and their appended closures, ancestor
    /// declarers, imports, and strict reference demands, each once. It is not
    /// a second derivation: no path here exists that `close_over_layout` did
    /// not walk, and no source the acquisition walked is missing from it
    /// (side-chat P1-1, msg_94c1e0bc: ancestors and generated providers are
    /// acquisition facts, not derivations from the entry). Ordering contract:
    /// see `layout_admitted_order`. An empty table means no acquisition has
    /// run -- a refusal, never an empty list.
    pub(super) fn admitted_program_closure(
        &self,
        _entry_path: &str,
    ) -> Result<Vec<String>, String> {
        let admitted = self.layout_admitted_order.borrow();
        if admitted.is_empty() {
            return Err(
                "no layout acquisition has run, so no closure can be handed forward".to_string(),
            );
        }
        Ok(admitted.clone())
    }

    /// THE PER-MODULE IMPORT FACTS, AS THE COMPILER SUPPLIES THEM
    /// (gunbc.plans.interpreter_back_doors::running-program-closure-is-compiler-generated,
    /// ImportFacts leaf, manager ruling msg_b694d053 option (ii)). This is the acquisition's OWN
    /// per-file parsed-import capture -- `close_over_layout`'s `imports`, recorded while the loader
    /// admitted this program, one (importer path, imported module name) edge per parsed `import`
    /// declaration, first-seen order. It is not a second derivation and never a hand-copied list:
    /// the rows exist exactly for the files the entry's demand acquired, which is why the registry
    /// fold answers from emitted data instead of re-lowering every frontier file through the keyed
    /// door (whose full reading refuses unmodeled bodies by design). An empty table means no
    /// acquisition has run -- a refusal, never an empty list, exactly as `admitted_program_closure`.
    pub(super) fn admitted_import_facts(
        &self,
    ) -> Result<Vec<Rc<crate::v1_compiler_infer::ImportFact>>, String> {
        let edges = self.layout_edges.borrow();
        if edges.is_empty() {
            return Err(
                "no layout acquisition has run, so no import facts can be handed forward"
                    .to_string(),
            );
        }
        Ok(edges
            .iter()
            .map(|(importer, target)| {
                Rc::new(crate::v1_compiler_infer::ImportFact {
                    importer: importer.clone(),
                    target: target.clone(),
                })
            })
            .collect())
    }

    fn settle_with(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        options: &Rc<CompilePipelineOptions>,
        observe_authored: impl FnOnce(&[Rc<SourceFile>]),
        resolve: impl FnMut(&[Rc<SourceFile>], Rc<CompilePipelineOptions>) -> Rc<ResolvedPipelineResult>,
    ) -> Result<(Vec<Rc<SourceFile>>, Rc<ResolvedPipelineResult>), ResolveFailure> {
        use super::entry_resolve::provider_closure_of;
        use super::provider_acquire::PoolAnswer;
        // The running-program closure handed to every round is THIS
        // acquisition's admitted result (see `admitted_program_closure`),
        // recomputed per round against the index the round compiles against.
        // A refusal hands an empty closure, which makes the synthesized
        // subject row REFUSE -- the consumer then refuses by name rather than
        // evaluating an authored placeholder (P1-4 of
        // gunbc.plans.interpreter_back_doors::running-program-closure-is-compiler-generated).
        let entry_path = source.path.clone();
        let mut resolve = resolve;
        let resolve_round = move |files: &[Rc<SourceFile>]| -> Rc<ResolvedPipelineResult> {
            let options = match self.admitted_program_closure(&entry_path) {
                Ok(closure) => Rc::new(CompilePipelineOptions {
                    program_source_closure: Rc::new(closure.into()),
                    program_import_facts: Rc::new(
                        self.admitted_import_facts().unwrap_or_default().into(),
                    ),
                    ..(&**options).clone()
                }),
                Err(cause) => {
                    eprintln!("gunbc: running-program closure refused: {cause}");
                    Rc::new(CompilePipelineOptions {
                        program_source_closure: Rc::new(im::Vector::new()),
                        program_import_facts: Rc::new(im::Vector::new()),
                        ..(&**options).clone()
                    })
                }
            };
            resolve(files, options)
        };
        let index = RefCell::new(self.build_demand_acquired_index(module, source, &[])?);
        let sources = provider_closure_of(&index.borrow(), module)
            .map_err(|e| format!("entry {module}: {e:?}"))?;
        observe_authored(&sources);
        let providers = RefCell::new(Vec::new());
        let pool = |name: &str| {
            if index.borrow().source_files.contains_key(name) {
                return PoolAnswer::Holds;
            }
            match self.read(name) {
                Ok(Some(_)) => PoolAnswer::Holds,
                Ok(None) => PoolAnswer::Lacks,
                Err(_) => PoolAnswer::Unreadable,
            }
        };
        let rebuild = |outside: &[String], previous: &[Rc<SourceFile>]| {
            let mut providers = providers.borrow_mut();
            let before = providers.len();
            for name in outside {
                if !providers.contains(name) {
                    providers.push(name.clone());
                }
            }
            if before == providers.len() {
                return Err("generated provider acquisition made no progress: every requested provider is already in the index".to_string().into());
            }
            let fresh = self.build_demand_acquired_index(module, source, &providers)?;
            let mut sources = provider_closure_of(&fresh, module)
                .map_err(|e| format!("entry {module}: {e:?}"))?;
            for name in providers.iter() {
                let closure = provider_closure_of(&fresh, name)
                    .map_err(|e| format!("acquired provider {name}: {e:?}"))?;
                for file in closure {
                    if !sources.iter().any(|s| s.path == file.path) {
                        sources.push(file);
                    }
                }
            }
            // In-index provider steps can precede a later layout extension.
            for file in previous {
                if !sources.iter().any(|s| s.path == file.path) {
                    sources.push(file.clone());
                }
            }
            *index.borrow_mut() = fresh;
            Ok(sources)
        };
        super::provider_acquire::compile_to_provider_fixed_point_with(
            sources,
            resolve_round,
            &pool,
            &|name| provider_closure_of(&index.borrow(), name),
            &rebuild,
        )
    }

    pub(super) fn resolve(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        functions: &[impl AsRef<str>],
    ) -> Result<ResolvedEntry, EntryResolveRefusal> {
        let scope = if functions.is_empty() {
            v1_compiler_infer::DeclarationScope::EveryDeclaration
        } else {
            v1_compiler_infer::DeclarationScope::ReachableFrom {
                requested: Rc::new(
                    functions
                        .iter()
                        .map(|f| f.as_ref().rsplit('.').next().unwrap_or_default().to_owned())
                        .collect(),
                ),
            }
        };
        // THE COMPILER HANDS IN THE RUNNING-PROGRAM SOURCE CLOSURE on every settle
        // route (manager ruling 2026-12-07, P1-1 of the node): `settle_with` derives
        // it from this acquisition's admitted layout edges per round -- the claim
        // route included. No caller derives it beside the loader any more.
        let (sources, resolved) = self
            .settle(
                module,
                source,
                v1_compiler_compile::run_settle_compile_options(Rc::new(scope)),
            )
            .map_err(EntryResolveRefusal::from)?;
        resolved_entry(sources, resolved)
    }

    pub(super) fn resolve_path(
        &self,
        path: &str,
        functions: &[impl AsRef<str>],
    ) -> Result<ResolvedEntry, EntryResolveRefusal> {
        if let Some(refusal) = entry_spelling_refusal(&self.source_roots, path) {
            return Err(EntryResolveRefusal::EntryMissing { message: refusal });
        }
        let (module, source) = read_entry(path)?;
        self.resolve(&module, &source, functions)
    }

    pub(super) fn marked_decls(
        &self,
        source: &Rc<SourceFile>,
        repo_path: &str,
    ) -> Result<Vec<super::test_marker::TestMarkedDecl>, String> {
        let parsed = self.frontend.borrow_mut().parse(source);
        match parsed.tree() {
            Ok(tree) => Ok(super::test_marker::marked_decls_in_tree(
                &tree,
                parsed.lines.clone(),
                source.content.len(),
            )),
            // A malformed body can still have a readable test head. Discover that identity
            // so its cached full-parse diagnostic reaches the member's outcome.
            Err(_) => super::test_marker::test_marked_decls(&source.content, repo_path),
        }
    }

    pub(super) fn select(
        &self,
        scopes: &[super::ClaimSelectionScope],
        module_selected: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<(String, Rc<SourceFile>)>, String> {
        let mut candidates: std::collections::BTreeMap<
            String,
            Rc<v1_compiler_compile::SourceFile>,
        > = std::collections::BTreeMap::new();
        for scope in scopes {
            let name = scope.module_segments.join(".");
            if !name.is_empty() {
                if let Some(source) = self.read(&name)? {
                    admit_claim_candidate(&mut candidates, name.clone(), source)?;
                }
            }
            if scope.beneath {
                for (module, source) in layout_modules_beneath(&self.source_roots, &name)? {
                    admit_claim_candidate(&mut candidates, module, source)?;
                }
            }
        }
        for (module, source) in self
            .custom
            .iter()
            .filter(|(_, source)| under_source_roots(&self.source_roots, &source_absolute(source)))
        {
            admit_claim_candidate(&mut candidates, module.clone(), source.clone())?;
        }
        let selected = candidates
            .into_iter()
            .filter(|(module, _)| module_selected(module))
            .collect();
        Ok(selected)
    }
}

fn source_absolute(source: &v1_compiler_compile::SourceFile) -> std::path::PathBuf {
    let path = Path::new(&source.path);
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        workspace_root().join(path)
    }
}

fn claim_source_collision(first: &str, second: &str) -> String {
    super::claim_source_refusal_rendered(
        second,
        &super::ClaimSourceRefusalCause::ModuleCollision {
            other: first.to_string(),
        },
    )
}

fn admit_claim_candidate(
    candidates: &mut std::collections::BTreeMap<String, Rc<v1_compiler_compile::SourceFile>>,
    module: String,
    source: Rc<v1_compiler_compile::SourceFile>,
) -> Result<(), String> {
    match candidates.get(&module) {
        Some(first) if first.path != source.path => {
            Err(claim_source_collision(&first.path, &source.path))
        }
        Some(_) => Ok(()),
        None => {
            candidates.insert(module, source);
            Ok(())
        }
    }
}

fn layout_modules_beneath(
    source_roots: &[String],
    module: &str,
) -> Result<Vec<(String, Rc<v1_compiler_compile::SourceFile>)>, String> {
    let mut found = Vec::new();
    for root in source_roots {
        if !source_root_is_governed_layout(root) {
            continue;
        }
        let root_rel = root.trim_end_matches('/').to_string();
        let dir_rel = if module.is_empty() {
            root_rel.clone()
        } else {
            let Ok(file_rel) = module_storage_relative(module) else {
                continue;
            };
            file_rel.trim_end_matches(".dag").to_string()
        };
        if !dir_rel.starts_with(&format!("{root_rel}/")) && dir_rel != root_rel {
            continue;
        }
        let dir = workspace_root().join(&dir_rel);
        // A new descendant can change a subtree selection even if this directory is
        // absent today. A change list names the new file, not its parent directory.
        read_set_record("dir", &dir_rel);
        let is_dir = match dir.metadata() {
            Ok(meta) => meta.is_dir(),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => false,
            Err(e) => return Err(format!("failed to inspect claim package {dir_rel}: {e}")),
        };
        if !is_dir {
            read_set_record("probe", &dir_rel);
            continue;
        }
        let mut files = Vec::new();
        super::collect_dag_files_result(&dir, &mut files)?;
        for acquired in files {
            let path = acquired.path();
            if !under_source_roots(source_roots, path) {
                continue;
            }
            let rel = super::module_index_path_key(path);
            // A WALK OVER A ROOT'S FILES IS ONE OF THE ROUTES TO A FILE, so it asks the one table that
            // remembers what this run already acquired. Two roots naming one custom directory walk the
            // same physical row under two spellings, and a walk that read it twice left the disk a
            // second time for bytes that had not changed -- an acquisition the piece says happens once
            // per run. When the bytes are already held the fact still enters the ledger, through the
            // constructor that does not raise a second acquisition, so a walk never becomes a route that
            // accounts for nothing.
            let content =
                match acquire_row_bytes(path, || acquired.read().map_err(|e| format!("{e}")))
                    .map_err(|e| format!("failed to read {}: {e}", path.display()))?
                {
                    RowAcquisition::Read(content) => {
                        if !acquired.is_derived() {
                            read_set_record_consumed(&rel, &content);
                        }
                        content
                    }
                    RowAcquisition::AlreadyAcquired(content) => {
                        if !acquired.is_derived() {
                            read_set_record_already_acquired(&rel, &content);
                        }
                        content
                    }
                };
            let Some(declared) = extract_module_path(&content) else {
                return Err(format!(
                    "cause=ClaimSourceWithoutModule path={rel} -- a source under a selected \
                     package declares no module"
                ));
            };
            if acquired.is_derived() {
                found.push((
                    declared,
                    Rc::new(v1_compiler_compile::SourceFile { path: rel, content }),
                ));
                continue;
            }
            let expected = module_storage_relative(&declared)?;
            if expected != rel {
                return Err(format!(
                    "cause=ModuleOffLayoutPath module={declared} path={rel} expected={expected} \
                     -- a module is found by its layout path, so one stored elsewhere refuses"
                ));
            }
            found.push((
                declared,
                Rc::new(v1_compiler_compile::SourceFile { path: rel, content }),
            ));
        }
    }
    Ok(found)
}

/// THE DECISION SEAM for a failed reference-walker reading (loader hardening, node
/// namespace-reference-derived-closure). A file's qualified references are dependency edges, so an imports-only
/// admission after a walker failure silently narrows the program: the modules a file reaches
/// only through qualified use would never be acquired. This seam answers Err (located) at
/// HEAD; the RED twin below executes its base behaviour (Ok, imports-only).
pub(crate) fn admission_on_walker_failure(
    cause: &str,
    self_module: &str,
) -> Result<Vec<String>, ResolveFailure> {
    Err(ResolveFailure::Diagnostics(format!(
        "{self_module}: the reference walker refused to classify this file: {cause}; imports-only admission is forbidden because a file's qualified references are dependency edges (namespace-reference-derived-closure)"
    )))
}

fn demanded_module_names(
    parsed: &ParsedSource,
    self_module: &str,
    known: &HashSet<String>,
    read: LayoutRead,
) -> Result<(BTreeSet<String>, Vec<String>), ResolveFailure> {
    // The parse itself must refuse before any demand decision: a file whose tree cannot be
    // produced has no admissible edge set at all. The tree value is no longer read here --
    // the imports-only fallback was its only consumer at base (deleted by this change).
    parsed.tree().map_err(ResolveFailure::Diagnostics)?;
    let mut names = BTreeSet::new();
    // Bare references may bind at any proper ancestor of the declared module.
    // An absent intermediate module does not cut off its own ancestors.
    for (dot, _) in self_module.match_indices('.') {
        names.insert(self_module[..dot].to_string());
    }
    let imports = match parsed.references(self_module, known) {
        Ok(refs) => {
            // A refused prefix still owns the name. Acquisition returns its cached, located refusal.
            names.extend(super::qualified_reference_module_paths(&refs, |name| {
                !matches!(read(name), Ok(None))
            }));
            refs.imports.clone()
        }
        Err(cause) => admission_on_walker_failure(&cause, self_module)?,
    };
    names.extend(imports.iter().cloned());
    Ok((names, imports))
}

/// The layout trees are the governed roots; every other `--source-root` is a custom
/// tree whose files are not at `<root(a)>/b/c.dag` under the workspace. The spellings are the
/// projection of `gunbc.source_layout` `layout_governed_roots`, so admission and the layout have
/// one authority.
pub(super) fn source_root_is_governed_layout(root: &str) -> bool {
    let spelling = root.trim_end_matches('/');
    if layout_root_is_governed(spelling) {
        return true;
    }
    let anchored = super::anchor_source_root(root);
    let abs = Path::new(&anchored);
    let abs = if abs.is_absolute() {
        abs.to_path_buf()
    } else {
        workspace_root().join(abs)
    };
    let Ok(canon) = abs.canonicalize() else {
        return false;
    };
    let ws = workspace_root();
    LAYOUT_GOVERNED_ROOTS.iter().any(|directory| {
        matches!(ws.join(directory).canonicalize(), Ok(candidate) if candidate == canon)
    })
}

/// Walk only non-governed roots. A wet `gunbc run --source-root dag --source-root src/v2`
/// never enters this walk.
/// WHAT A MODULE DECLARED IN TWO NON-GOVERNED ROOTS MEANS. `gunbc run` has no precedence policy, so
/// it refuses. A compile whose request declares `primary_precedence` keeps the FIRST root's
/// declaration, which is what the whole-tree index did for it (review 90897): the acquired route
/// honours the field the caller declared rather than silently changing its meaning.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum CustomRootDuplicate {
    Refuse,
    FirstRootWins,
}

pub(super) fn custom_root_module_census(
    source_roots: &[String],
) -> Result<std::collections::HashMap<String, Rc<v1_compiler_compile::SourceFile>>, String> {
    custom_root_module_census_under(source_roots, CustomRootDuplicate::Refuse)
}

fn custom_root_module_census_under(
    source_roots: &[String],
    duplicates: CustomRootDuplicate,
) -> Result<std::collections::HashMap<String, Rc<v1_compiler_compile::SourceFile>>, String> {
    custom_root_census_walk(source_roots, duplicates, CustomRootPopulation::Modules)
}

fn admission_identity(population: CustomRootPopulation, duplicates: CustomRootDuplicate) -> String {
    format!("{population:?}/{duplicates:?}")
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum CustomRootPopulation {
    Modules,
    ClaimSources,
}

fn census_candidate_under_walked_root(walked_root: &str, rel: &str) -> bool {
    let located = workspace_anchored(&workspace_root(), Path::new(rel));
    located_directory_identity(&located).starts_with(source_root_identity(walked_root))
}

fn same_custom_census_identity(existing: &str, candidate: &str) -> bool {
    if existing == candidate {
        return true;
    }
    if super::same_canonical_file(existing, candidate) {
        return true;
    }
    let ws = workspace_root();
    let a = workspace_anchored(&ws, Path::new(existing));
    let b = workspace_anchored(&ws, Path::new(candidate));
    if a.file_name() != b.file_name()
        || a.file_name()
            != Some(std::ffi::OsStr::new(
                super::derived_row_roster::ROSTER_BASENAME,
            ))
    {
        return false;
    }
    if a.exists() || b.exists() {
        return false;
    }
    let dir = |p: &Path| {
        std::fs::canonicalize(p.parent().unwrap_or(p)).unwrap_or_else(|_| p.to_path_buf())
    };
    dir(&a) == dir(&b)
}

fn custom_root_census_walk(
    source_roots: &[String],
    duplicates: CustomRootDuplicate,
    population: CustomRootPopulation,
) -> Result<std::collections::HashMap<String, Rc<v1_compiler_compile::SourceFile>>, String> {
    let mut by_module: std::collections::HashMap<String, Rc<v1_compiler_compile::SourceFile>> =
        std::collections::HashMap::new();
    for root in source_roots {
        if source_root_is_governed_layout(root) {
            continue;
        }
        // A ROOT THAT IS NOT A DIRECTORY REFUSES; IT IS NOT SKIPPED. Skipping dropped a typo'd or
        // uncommitted root from the population silently (review 90892); the admission is the
        // whole-tree builder's own (`admit_source_root`).
        let anchored = super::admit_source_root(root)?;
        read_set_record("dir", &workspace_relative_repo_path(&anchored));
        let root_path = Path::new(&anchored);
        let mut files = Vec::new();
        super::collect_dag_files_result(root_path, &mut files)?;
        for acquired in files {
            let path = acquired.path();
            let rel = super::module_index_path_key(path);
            if !census_candidate_under_walked_root(&anchored, &rel) {
                continue;
            }
            // A WALK OVER A ROOT'S FILES IS ONE OF THE ROUTES TO A FILE, so it asks the one table that
            // remembers what this run already acquired. Two roots naming one custom directory walk the
            // same physical row under two spellings, and a walk that read it twice left the disk a
            // second time for bytes that had not changed -- an acquisition the piece says happens once
            // per run. When the bytes are already held the fact still enters the ledger, through the
            // constructor that does not raise a second acquisition, so a walk never becomes a route that
            // accounts for nothing.
            let content =
                match acquire_row_bytes(path, || acquired.read().map_err(|e| format!("{e}")))
                    .map_err(|e| format!("failed to read {}: {e}", path.display()))?
                {
                    RowAcquisition::Read(content) => {
                        if !acquired.is_derived() {
                            read_set_record_consumed(&rel, &content);
                        }
                        content
                    }
                    RowAcquisition::AlreadyAcquired(content) => {
                        if !acquired.is_derived() {
                            read_set_record_already_acquired(&rel, &content);
                        }
                        content
                    }
                };
            let Some(name) = extract_module_path(&content).filter(|declared| {
                super::source_layout_lookup::module_name_is_wellformed(declared)
            }) else {
                if population == CustomRootPopulation::ClaimSources
                    && path.starts_with(super::claim_root_of(&anchored))
                {
                    return Err(super::claim_source_refusal_rendered(
                        &super::claim_source_location(path),
                        &super::ClaimSourceRefusalCause::ModuleHeaderAbsent,
                    ));
                }
                continue;
            };
            let src = Rc::new(v1_compiler_compile::SourceFile { path: rel, content });
            if let Some(existing) = by_module.get(&name) {
                if same_custom_census_identity(&existing.path, &src.path) {
                    continue;
                }
                match duplicates {
                    CustomRootDuplicate::Refuse
                        if population == CustomRootPopulation::ClaimSources =>
                    {
                        return Err(claim_source_collision(&existing.path, &src.path))
                    }
                    CustomRootDuplicate::Refuse => {
                        return Err(format!(
                            "module {name} is declared in both {} and {}",
                            existing.path, src.path
                        ))
                    }
                    CustomRootDuplicate::FirstRootWins => continue,
                }
            }
            by_module.insert(name, src);
        }
    }
    Ok(by_module)
}

pub(crate) fn workspace_anchored(anchored_at: &Path, path: &Path) -> std::path::PathBuf {
    if path.is_absolute() {
        path.to_path_buf()
    } else {
        anchored_at.join(path)
    }
}

pub(crate) fn canonical_under_workspace(anchored_at: &Path, path: &Path) -> std::path::PathBuf {
    let anchored = workspace_anchored(anchored_at, path);
    std::fs::canonicalize(&anchored).unwrap_or(anchored)
}

fn source_root_identity(root: &str) -> std::path::PathBuf {
    canonical_under_workspace(&workspace_root(), Path::new(root))
}

/// ONE MODULE'S SOURCE UNDER THE POOL ROOTS, BY SOURCE-ROOT AUTHORITY: each root, in order, is asked
/// whether it holds `name` -- a governed root through the layout path (`read_governed_layout_module`),
/// a custom root through the custom census (only a file that lies under that root). The first root
/// that holds it owns it under `FirstRootWins`; under `Refuse` a second DISTINCT file in another root
/// is the duplicate refusal, whichever kinds the two roots are. This is the whole-tree builders'
/// meaning (`try_build_module_index[_primary_precedence]`), which the census-first read had changed:
/// the custom census skips governed roots, so a governed/custom duplicate was never seen and custom
/// won silently under either policy and either root order. `gunbc run` (Refuse) shares the rule.
fn read_layout_module(
    source_roots: &[String],
    custom: &std::collections::HashMap<String, Rc<v1_compiler_compile::SourceFile>>,
    name: &str,
    duplicates: CustomRootDuplicate,
) -> Result<Option<std::rc::Rc<crate::v1_compiler_compile::SourceFile>>, String> {
    let mut owner: Option<Rc<v1_compiler_compile::SourceFile>> = None;
    // ONE CONSULT PER GOVERNED ROOT: a root listed twice is the same authority, so it is asked once.
    // Asking it twice and collapsing identical paths afterwards acquired the same unchanged file
    // twice, and a set-shaped receipt could not see it
    // (gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once). A DISTINCT file in
    // another root is untouched by this and still reaches the duplicate rule below.
    let mut consulted_governed: std::collections::HashSet<String> =
        std::collections::HashSet::new();
    for root in source_roots {
        let held = if source_root_is_governed_layout(root) {
            let consulted_key = source_root_identity(root).to_string_lossy().into_owned();
            if !consulted_governed.insert(consulted_key) {
                continue;
            }
            read_governed_layout_module(std::slice::from_ref(root), name)?
        } else {
            custom
                .get(name)
                .filter(|src| {
                    let path = Path::new(&src.path);
                    let abs = if path.is_absolute() {
                        path.to_path_buf()
                    } else {
                        workspace_root().join(path)
                    };
                    under_source_roots(std::slice::from_ref(root), &abs)
                })
                .cloned()
        };
        let Some(held) = held else { continue };
        match &owner {
            None => {
                if duplicates == CustomRootDuplicate::FirstRootWins {
                    return Ok(Some(held));
                }
                owner = Some(held);
            }
            Some(first)
                if first.path == held.path
                    || super::same_canonical_file(&first.path, &held.path) => {}
            Some(first) => {
                return Err(format!(
                    "module {name} is declared in both {} and {}",
                    first.path, held.path
                ))
            }
        }
    }
    Ok(owner)
}

/// The layout-path read of a governed module, admitted only when its file lies under one of `roots`.
pub(super) fn read_governed_layout_module(
    source_roots: &[String],
    name: &str,
) -> Result<Option<std::rc::Rc<crate::v1_compiler_compile::SourceFile>>, String> {
    if let Some(derived) = read_derived_roster_module(source_roots, name)? {
        return Ok(Some(derived));
    }
    let Some((_, rel, content)) =
        read_layout_file(name, |abs| under_source_roots(source_roots, abs))?
    else {
        return Ok(None);
    };
    Ok(Some(Rc::new(v1_compiler_compile::SourceFile {
        path: workspace_relative_repo_path(&rel),
        content,
    })))
}

/// THE ONE PATH-DERIVED READ of a layout module: `gunbc.source_layout` maps `name` to its file,
/// the file is read, and its own `module` line must say `name` (a misfiled file is a refusal, never
/// a quiet miss). `None` when the name has no layout path or no file stands there. `admit` is asked before the read (a file outside the roots is never opened). Shared by
/// `read_layout_module` (closure acquisition) and the keyed module/declaration reads
/// (`keyed_module_lookup`): the name-to-path mapping is applied in one place. Returns the absolute
/// path, the workspace-relative layout path, and the content.
fn read_layout_file(
    name: &str,
    admit: impl Fn(&Path) -> bool,
) -> Result<Option<(std::path::PathBuf, String, String)>, String> {
    let Ok(rel) = module_storage_relative(name) else {
        return Ok(None);
    };
    let abs = workspace_root().join(&rel);
    if !admit(&abs) {
        return Ok(None);
    }
    let Some(content) = read_source_snapshot(&abs, &rel).map_err(|e| {
        format!(
            "failed to read layout module {name} at {}: {e}",
            abs.display()
        )
    })?
    else {
        return Ok(None);
    };
    let declared = extract_module_path(&content);
    if declared.as_deref() != Some(name) {
        return Err(format!(
            "layout file {} for module {name} declares {}",
            abs.display(),
            declared.unwrap_or_else(|| "<no module line>".to_string())
        ));
    }
    Ok(Some((abs, rel, content)))
}

/// The `DERIVED_ROW_ROSTERS` modules (`gunbc.rung_drop.roster`, `gunbc.recurring_failure_mode.roster`,
/// `gunbc.guarantee_stall.roster`) have no file;
/// the tree walk mints them in memory (`derived_row_roster::acquire_dir_files`).
///
/// THE DIRECTORY FACT AND THE ROWS ARE ONE ACQUISITION. Recording this directory observes it by walking
/// it, and the walk opens every row file; the roster read then walked the same directory again, so one
/// physical row's unchanged bytes left the disk twice per run and the ledger counted two acquisitions for
/// one file. The second route is now the same acquisition: `acquire_row_bytes` answers for the row this
/// run already holds, unchanged, at the same canonical path
/// (gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once). CONTROL:
/// `a_derived_roster_directory_acquires_every_physical_row_once`.
fn read_derived_roster_module(
    roots: &[String],
    name: &str,
) -> Result<Option<std::rc::Rc<crate::v1_compiler_compile::SourceFile>>, String> {
    read_derived_roster_module_under(&workspace_root(), name, |dir| {
        under_source_roots(roots, dir)
    })
}

pub(super) fn read_derived_roster_module_under(
    workspace: &Path,
    name: &str,
    admit: impl FnOnce(&Path) -> bool,
) -> Result<Option<std::rc::Rc<crate::v1_compiler_compile::SourceFile>>, String> {
    let Some(roster) = super::derived_row_roster::DERIVED_ROW_ROSTERS
        .iter()
        .copied()
        .find(|r| r.roster_module == name)
    else {
        return Ok(None);
    };
    let dir = workspace
        .join(LAYOUT_DEFAULT_TREE_DIRECTORY)
        .join(roster.row_dir_rel);
    if !admit(&dir.join(super::derived_row_roster::ROSTER_BASENAME)) {
        return Ok(None);
    }
    read_set_record(
        "dir",
        &format!("{}/{}", LAYOUT_DEFAULT_TREE_DIRECTORY, roster.row_dir_rel),
    );
    if !dir.is_dir() {
        return Ok(None);
    }
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for ent in std::fs::read_dir(&dir).map_err(|e| format!("read {}: {e}", dir.display()))? {
        let ent = ent.map_err(|e| format!("read {}: {e}", dir.display()))?;
        let path = ent.path();
        if path.extension().and_then(|e| e.to_str()) == Some("dag") {
            files.push(path);
        }
    }
    files.sort();
    let acquired = super::derived_row_roster::acquire_dir_files(&dir, files)?;
    let Some(roster_src) = acquired.into_iter().find(|a| a.is_derived()) else {
        return Ok(None);
    };
    let content = roster_src
        .read()
        .map_err(|e| format!("derived roster {name}: {e}"))?;
    let rel = format!("dag/{}/roster.dag", roster.row_dir_rel);
    Ok(Some(Rc::new(v1_compiler_compile::SourceFile {
        path: workspace_relative_repo_path(&rel),
        content,
    })))
}

pub(super) fn under_source_roots(source_roots: &[String], abs: &Path) -> bool {
    let ws = workspace_root();
    let located = workspace_anchored(&ws, abs);
    let located_dir = located_directory_identity(&located);
    let held = source_roots
        .iter()
        .any(|root| located_dir.starts_with(source_root_identity(root)));
    let rel = located
        .strip_prefix(&ws)
        .unwrap_or(&located)
        .to_string_lossy()
        .into_owned();
    let observation = located_dir.to_string_lossy().into_owned();
    read_set_record_chain_from("contain", &rel, None, Some(&observation));
    held
}

pub(crate) fn located_directory_identity(located: &Path) -> std::path::PathBuf {
    match located.parent() {
        Some(dir) => std::fs::canonicalize(dir).unwrap_or_else(|_| dir.to_path_buf()),
        None => located.to_path_buf(),
    }
}

fn module_graph_facts_from_acquired(
    source_files: &ModuleSourceIndex,
    imports: Vec<(String, String)>,
    source_roots: &[String],
) -> ModuleGraphFactsLive {
    let mut nodes: Vec<ModuleDeclarationFactRaw> = source_files
        .iter()
        .map(|(module, source)| ModuleDeclarationFactRaw {
            module: module.clone(),
            path: source.path.clone(),
        })
        .collect();
    nodes.sort_by(|a, b| a.module.cmp(&b.module));
    let edges: Vec<ImportResolutionFactRaw> = imports
        .into_iter()
        .map(|(path, import_module)| {
            let target_declared = source_files.contains_key(&import_module);
            ImportResolutionFactRaw {
                path,
                import_module,
                target_declared,
            }
        })
        .collect();
    let adjacency = super::entry_resolve::build_import_adjacency(&edges, &nodes);
    let declared_paths: std::collections::HashSet<String> = nodes
        .iter()
        .map(|n| workspace_relative_repo_path(&n.path))
        .collect();
    let path_to_module: HashMap<String, String> = nodes
        .iter()
        .map(|n| (workspace_relative_repo_path(&n.path), n.module.clone()))
        .collect();
    let selection = Rc::new(ReferenceSelectionTier::new(
        source_roots.to_vec(),
        edges,
        &nodes,
    ));
    ModuleGraphFactsLive {
        build_id: crate::cli_run::next_facts_build_id(),
        nodes,
        adjacency,
        declared_paths,
        selection,
        path_to_module,
        read_refusals: Vec::new(),
    }
}

#[cfg(test)]
mod tests {

    /// CONTROL FOR `gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once`: provider
    /// expansion acquires a file whose bytes nobody changed ONCE PER RUN, and it acquires it through
    /// the ONE read-then-record route. Two successive `DemandAcquisition::settle_with` runs over the
    /// same unchanged bytes under the GOVERNED `dag` root must hand the resolve closure the SAME
    /// `SourceFile` allocation for every path the run already acquired, and the run's own read set
    /// must report that the provider's file digest was never taken from disk.
    ///
    /// The provider is acquired, never seeded: round one of a run compiles against the entry alone and
    /// owes the provider, so the provider's file enters the run only through provider expansion --
    /// `DemandAcquisition::build_demand_acquired_index` -- which under a governed root answers through
    /// `read_governed_layout_module` -> `read_layout_file` -> `read_source_snapshot`. A custom root
    /// would answer from the retained census instead and could not show any of this.
    ///
    /// What each assertion discriminates:
    /// - the round shapes, and that the provider's file is absent from round one and present in round
    ///   two: provider expansion is what acquired it;
    /// - one `Rc` allocation per path across both runs: the second run reused the retained snapshot
    ///   rather than acquiring unchanged bytes again;
    /// - `AcquiredReads::disk_observed` zero for the provider's path: the read-set route digested the
    ///   bytes the acquisition consumed, instead of recording the file and then reading it a second
    ///   time to digest it. Allocation identity alone cannot tell those two apart; this can.
    ///
    /// No clock and no wall-time counter appears here.
    ///
    /// REDS, each a sole child of the head, production-only, one rule each, each flipping exactly
    /// one of these. The rules are what belongs here; the exact ref names, their commits and the
    /// receipts that ran them are the PR body's, so re-cutting a red onto a new head cannot leave a
    /// stale pointer in this file.
    /// - provider expansion stops honouring the retained snapshot rows for its providers, so the
    ///   second run acquires the unchanged bytes again and the shared-allocation assertion is the
    ///   one that fails.
    /// - `read_source_snapshot` records the file fact before it reads, so the recorder digests the
    ///   bytes from disk: the recorded-without-bytes guard refuses the record, and the
    ///   `disk_observed` assertion is the one that names it.
    /// - an ordinary source read is recorded through the followed-link constructor, so a file nobody
    ///   retargeted carries a disk-taken digest and the `disk_observed` assertion on a normally
    ///   acquired file is the one that fails.
    #[test]
    fn successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot() {
        type Acquired = Rc<v1_compiler_compile::SourceFile>;
        use crate::cli_run::provider_acquire::tests::supplied;
        let ws = crate::cli_run::process_workspace_root();
        let pid = std::process::id();
        let entry_name = format!("test.fixture.pe_rounds_entry_{pid}");
        let provider_name = format!("test.fixture.pe_rounds_provider_{pid}");
        let entry_file = ws.join(format!("dag/test/fixture/pe_rounds_entry_{pid}.dag"));
        let provider_file = ws.join(format!("dag/test/fixture/pe_rounds_provider_{pid}.dag"));
        std::fs::write(
            &entry_file,
            format!(
                "module {entry_name}\ntype Cell {{ value: Int }}\ndata late: Cell = Cell {{ value: 7 }}\nfn pick() -> Int {{ late.value }}\n"
            ),
        )
        .expect("the entry fixture");
        std::fs::write(
            &provider_file,
            format!("module {provider_name}\nfn first_route() -> Int {{ 11 }}\n"),
        )
        .expect("the provider fixture");
        struct RoundsFixtures {
            entry: std::path::PathBuf,
            provider: std::path::PathBuf,
        }
        impl Drop for RoundsFixtures {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.entry);
                let _ = std::fs::remove_file(&self.provider);
            }
        }
        let _rounds_fixtures = RoundsFixtures {
            entry: entry_file,
            provider: provider_file,
        };
        let roots = [ws.join("dag").to_string_lossy().into_owned()];
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        let source = session.read(&entry_name).unwrap().unwrap();
        let options = v1_compiler_compile::default_compile_pipeline_options();
        let rounds: std::cell::RefCell<Vec<Vec<Acquired>>> = std::cell::RefCell::new(Vec::new());
        let run = || {
            session
                .settle_with(
                    &entry_name,
                    &source,
                    &options,
                    |_| {},
                    |files, options| {
                        rounds.borrow_mut().push(files.to_vec());
                        let names: Vec<_> = files
                            .iter()
                            .map(|f| super::extract_module_path(&f.content).unwrap())
                            .collect();
                        let resolved = session.frontend.borrow_mut().compile(files, options);
                        let owed = if names.iter().any(|n| n == &provider_name) {
                            Rc::new(im::Vector::new())
                        } else {
                            supplied(&provider_name, "first_route")
                        };
                        Rc::new(v1_compiler_compile::ResolvedPipelineResult {
                            provider_demands: owed,
                            ..(*resolved).clone()
                        })
                    },
                )
                .expect("the provider loop must settle")
        };
        let ((first_run, second_run), facts) = super::with_read_facts(|| {
            let first = run();
            let second = run();
            (first, second)
        });
        let observed = rounds.borrow();
        assert_eq!(
            observed
                .iter()
                .map(|round| round.len())
                .collect::<Vec<_>>()
                .as_slice(),
            [1, 2, 1, 2].as_slice(),
            "each run must owe the provider in its first round and compile against it in its second"
        );
        let holds = |files: &[Acquired], name: &str| -> Option<Acquired> {
            files
                .iter()
                .find(|f| super::extract_module_path(&f.content).as_deref() == Some(name))
                .cloned()
        };
        // Provider expansion, not a seed, is what brought the provider's file into the run.
        assert!(
            holds(&observed[0], &provider_name).is_none()
                && holds(&observed[1], &provider_name).is_some(),
            "the provider's file must enter the run through provider expansion"
        );
        let provider = holds(&observed[1], &provider_name).expect("provider acquired");
        // One acquisition of unchanged bytes per run: across both runs every path keeps ONE
        // allocation, so the second run reused the snapshot instead of acquiring again.
        let mut acquired: std::collections::HashMap<String, Acquired> =
            std::collections::HashMap::new();
        for round in observed.iter() {
            for file in round {
                match acquired.get(&file.path) {
                    Some(held) => assert!(
                        Rc::ptr_eq(held, file),
                        "provider expansion acquired the unchanged file {} a second time: a round \
                         compiled against a fresh reading of bytes nobody changed",
                        file.path
                    ),
                    None => {
                        acquired.insert(file.path.clone(), file.clone());
                    }
                }
            }
        }
        // The second run reached the same population, from the retained snapshot.
        assert_eq!(second_run.0.len(), first_run.0.len());
        for file in &second_run.0 {
            let held = first_run
                .0
                .iter()
                .find(|f| f.path == file.path)
                .cloned()
                .unwrap_or_else(|| {
                    panic!(
                        "the second run compiled against a file the first run never acquired: {}",
                        file.path
                    )
                });
            assert!(
                Rc::ptr_eq(&held, file),
                "the second run re-acquired the unchanged file {}",
                file.path
            );
        }
        assert!(
            acquired
                .keys()
                .any(|path| path.ends_with(&format!("pe_rounds_provider_{pid}.dag"))),
            "the provider's file must be among the acquired paths"
        );
        // The read set accounts for the provider's file, and its digest came from the bytes the
        // acquisition consumed: nobody opened that file a second time to hash it.
        assert!(
            facts
                .facts
                .contains(&("file".to_string(), provider.path.clone())),
            "the run must account for the file provider expansion acquired: {}",
            provider.path
        );
        assert_eq!(
            facts.disk_observed(&provider.path),
            0,
            "the governed acquisition route digested {} from disk instead of from the bytes it read",
            provider.path
        );
    }

    /// CONTROL FOR `gunbc.planning.piece.provider-expansion-acquires-unchanged-bytes-once`, the
    /// case allocation identity cannot see: the SAME governed root supplied twice under
    /// `CustomRootDuplicate::Refuse`. Every listed governed root used to be asked in turn and the
    /// identical path collapsed afterwards, so the provider's file was read twice while the first
    /// allocation survived and `disk_observed` stayed zero -- both of those assertions pass on the
    /// double read, because `AcquiredReads::facts` is a set. `AcquiredReads::acquisitions` is what
    /// makes the multiplicity visible, and `read_layout_module` collapses an already-consulted
    /// governed root before reading it.
    ///
    /// What each assertion discriminates:
    /// - the duplicate rule still refuses a DISTINCT file: nothing here weakens `Refuse`;
    /// - the provider's file absent from round one and present in round two: provider expansion, not
    ///   a seed, acquired it;
    /// - `acquisitions("file", provider)` is one: a route that asks the same governed root twice
    ///   acquires that file twice and lands here at two;
    /// - `disk_observed` zero: the digest came from the bytes the acquisition consumed;
    /// - a cached read replays and acquires NOTHING: a replay of facts a cached answer was produced
    ///   from is not an acquisition, and counting one would make this control lie.
    ///
    /// No clock and no wall-time counter appears here.
    #[test]
    fn the_same_governed_root_supplied_twice_acquires_the_provider_once() {
        type Acquired = Rc<v1_compiler_compile::SourceFile>;
        use crate::cli_run::provider_acquire::tests::supplied;
        let ws = crate::cli_run::process_workspace_root();
        let pid = std::process::id();
        let entry_name = format!("test.fixture.pe_duproot_entry_{pid}");
        let provider_name = format!("test.fixture.pe_duproot_provider_{pid}");
        let entry_file = ws.join(format!("dag/test/fixture/pe_duproot_entry_{pid}.dag"));
        let provider_file = ws.join(format!("dag/test/fixture/pe_duproot_provider_{pid}.dag"));
        std::fs::write(
            &entry_file,
            format!(
                "module {entry_name}\ntype Cell {{ value: Int }}\ndata late: Cell = Cell {{ value: 7 }}\nfn pick() -> Int {{ late.value }}\n"
            ),
        )
        .expect("the entry fixture");
        std::fs::write(
            &provider_file,
            format!("module {provider_name}\nfn first_route() -> Int {{ 11 }}\n"),
        )
        .expect("the provider fixture");
        struct DupRootFixtures {
            entry: std::path::PathBuf,
            provider: std::path::PathBuf,
        }
        impl Drop for DupRootFixtures {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.entry);
                let _ = std::fs::remove_file(&self.provider);
            }
        }
        let _fixtures = DupRootFixtures {
            entry: entry_file,
            provider: provider_file,
        };
        // ONE ROOT, LISTED TWICE: the same authority, so the same unchanged file is owed once.
        let governed = ws.join("dag").to_string_lossy().into_owned();
        let roots = [governed.clone(), governed];
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        let source = session.read(&entry_name).unwrap().unwrap();
        let options = v1_compiler_compile::default_compile_pipeline_options();
        let rounds: std::cell::RefCell<Vec<Vec<Acquired>>> = std::cell::RefCell::new(Vec::new());
        let (run, facts) = super::with_read_facts(|| {
            session
                .settle_with(
                    &entry_name,
                    &source,
                    &options,
                    |_| {},
                    |files, options| {
                        rounds.borrow_mut().push(files.to_vec());
                        let names: Vec<_> = files
                            .iter()
                            .map(|f| super::extract_module_path(&f.content).unwrap())
                            .collect();
                        let resolved = session.frontend.borrow_mut().compile(files, options);
                        let owed = if names.iter().any(|n| n == &provider_name) {
                            Rc::new(im::Vector::new())
                        } else {
                            supplied(&provider_name, "first_route")
                        };
                        Rc::new(v1_compiler_compile::ResolvedPipelineResult {
                            provider_demands: owed,
                            ..(*resolved).clone()
                        })
                    },
                )
                .expect("a duplicated governed root must not refuse the run")
        });
        let observed = rounds.borrow();
        assert_eq!(
            observed
                .iter()
                .map(|round| round.len())
                .collect::<Vec<_>>()
                .as_slice(),
            [1, 2].as_slice(),
            "the run must owe the provider in its first round and compile against it in its second"
        );
        let provider = observed
            .iter()
            .flatten()
            .find(|f| super::extract_module_path(&f.content).as_deref() == Some(&provider_name))
            .cloned()
            .expect("provider expansion must have acquired the provider's file");
        assert!(
            observed[0]
                .iter()
                .all(|f| super::extract_module_path(&f.content).as_deref() != Some(&provider_name)),
            "the provider's file must enter the run through provider expansion"
        );
        assert_eq!(
            facts.acquisitions("file", &provider.path),
            1,
            "the governed root listed twice acquired the unchanged file {} {} times",
            provider.path,
            facts.acquisitions("file", &provider.path)
        );
        assert_eq!(
            facts.disk_observed(&provider.path),
            0,
            "the governed acquisition route digested {} from disk instead of from the bytes it read",
            provider.path
        );
        assert!(!run.0.is_empty(), "the settle must hand back its closure");
        // A cached answer replays the facts it was produced from and acquires nothing: a replay is
        // not a second acquisition, and this control would lie if it counted as one.
        let (replayed, replay_facts) = super::with_read_facts(|| session.read(&provider_name));
        assert!(
            replayed.is_ok_and(|held| held.is_some()),
            "the cached read must still answer for the provider"
        );
        assert_eq!(
            replay_facts.acquisitions("file", &provider.path),
            0,
            "reading a provider the session already holds acquired its unchanged file again"
        );
    }

    /// THE BODY THE THREE ROOT-IDENTITY CONTROLS SHARE. One entry whose provider is owed by provider
    /// expansion, acquired through `roots`, with the acquisition facts observed: the corpus is FOUND
    /// (a spelling that consumes a root's identity without being able to admit anything behind it
    /// suppresses the module and lands on the second panic below), the provider arrives through
    /// provider expansion with the workspace's own layout path, it is acquired exactly ONCE, and its
    /// digest came from the bytes the acquisition consumed. No clock and no wall-time counter appears
    /// here.
    fn one_provider_acquired_once_through(roots: &[String], tag: &str) {
        type Acquired = Rc<v1_compiler_compile::SourceFile>;
        use crate::cli_run::provider_acquire::tests::supplied;
        let ws = crate::cli_run::process_workspace_root();
        let pid = std::process::id();
        let entry_name = format!("test.fixture.pe_rootid_entry_{pid}_{tag}");
        let provider_name = format!("test.fixture.pe_rootid_provider_{pid}_{tag}");
        let entry_file = ws.join(format!("dag/test/fixture/pe_rootid_entry_{pid}_{tag}.dag"));
        let provider_file = ws.join(format!(
            "dag/test/fixture/pe_rootid_provider_{pid}_{tag}.dag"
        ));
        std::fs::write(
            &entry_file,
            format!(
                "module {entry_name}\ntype Cell {{ value: Int }}\ndata late: Cell = Cell {{ value: 7 }}\nfn pick() -> Int {{ late.value }}\n"
            ),
        )
        .expect("the root-identity entry fixture");
        std::fs::write(
            &provider_file,
            format!("module {provider_name}\nfn first_route() -> Int {{ 11 }}\n"),
        )
        .expect("the root-identity provider fixture");
        struct RootIdFixtures {
            files: Vec<PathBuf>,
        }
        impl Drop for RootIdFixtures {
            fn drop(&mut self) {
                for file in &self.files {
                    let _ = fs::remove_file(file);
                }
            }
        }
        let _fixtures = RootIdFixtures {
            files: vec![entry_file, provider_file],
        };
        let expected_provider_path = format!("dag/test/fixture/pe_rootid_provider_{pid}_{tag}.dag");
        let session = DemandAcquisition::for_entry(roots, CustomRootDuplicate::Refuse)
            .unwrap_or_else(|cause| panic!("these roots must admit a run: {roots:?}: {cause}"));
        let source = session
            .read(&entry_name)
            .unwrap_or_else(|cause| panic!("the entry must be acquired through {roots:?}: {cause}"))
            .unwrap_or_else(|| {
                panic!(
                    "the entry was suppressed: a root consumed the identity of the corpus without\
             admitting anything behind it: {roots:?}"
                )
            });
        let options = v1_compiler_compile::default_compile_pipeline_options();
        let rounds: std::cell::RefCell<Vec<Vec<Acquired>>> = std::cell::RefCell::new(Vec::new());
        let (run, facts) = super::with_read_facts(|| {
            session
                .settle_with(
                    &entry_name,
                    &source,
                    &options,
                    |_| {},
                    |files, options| {
                        rounds.borrow_mut().push(files.to_vec());
                        let names: Vec<_> = files
                            .iter()
                            .map(|f| super::extract_module_path(&f.content).unwrap())
                            .collect();
                        let resolved = session.frontend.borrow_mut().compile(files, options);
                        let owed = if names.iter().any(|n| n == &provider_name) {
                            Rc::new(im::Vector::new())
                        } else {
                            supplied(&provider_name, "first_route")
                        };
                        Rc::new(v1_compiler_compile::ResolvedPipelineResult {
                            provider_demands: owed,
                            ..(*resolved).clone()
                        })
                    },
                )
                .expect("provider expansion must not be refused by a root's spelling")
        });
        let observed = rounds.borrow();
        assert_eq!(
            observed
                .iter()
                .map(|round| round.len())
                .collect::<Vec<_>>()
                .as_slice(),
            [1, 2].as_slice(),
            "the run must owe the provider in its first round and compile against it in its second,\
             through {roots:?}"
        );
        let provider = observed
            .iter()
            .flatten()
            .find(|f| super::extract_module_path(&f.content).as_deref() == Some(&provider_name))
            .cloned()
            .expect("provider expansion must have acquired the provider's file");
        assert_eq!(
            provider.path, expected_provider_path,
            "one governed corpus reached through these roots must be accounted under the workspace's\
             own layout path, not under a spelling: {}",
            provider.path
        );
        assert_eq!(
            facts.acquisitions("file", &provider.path),
            1,
            "these roots are one governed corpus, so the unchanged file {} was acquired {} times",
            provider.path,
            facts.acquisitions("file", &provider.path)
        );
        assert_eq!(
            facts.disk_observed(&provider.path),
            0,
            "the governed acquisition route digested {} from disk instead of from the bytes it read",
            provider.path
        );
        assert!(!run.0.is_empty(), "the settle must hand back its closure");
    }

    /// CONTROL FOR THE P1 ROOT IDENTITY, ORDER ONE: the governed corpus reached FIRST through a symlink
    /// and then through its own path. Under two identities the symlink took the collapse's canonical key
    /// while containment tested its own spelling, so it admitted nothing and the corpus behind it was
    /// skipped as already consulted -- the module was suppressed by the ORDER the spellings appeared in.
    /// REDS: `18187-root-identity-containment-supplied-spelling-r1` (containment compares the supplied
    /// spelling while the collapse shares one identity) fails the suppression assertion here, and
    /// `18187-root-identity-collapse-supplied-spelling-r1` (the collapse keys on the supplied spelling)
    /// fails the once-only assertion.
    #[test]
    fn a_governed_corpus_reached_through_a_symlink_first_acquires_the_provider_once() {
        let ws = crate::cli_run::process_workspace_root();
        let alias = GovernedRootAlias::create("first");
        let roots = vec![
            alias.link.to_string_lossy().into_owned(),
            ws.join("dag").to_string_lossy().into_owned(),
        ];
        one_provider_acquired_once_through(&roots, "alias_first");
    }

    /// CONTROL FOR THE P1 ROOT IDENTITY, ORDER TWO: the same two spellings, reversed. This is the half
    /// of the order dependence that survives today's split, so no mutation of the split alone can fell
    /// it: only a collapse that stops recognizing one corpus as one authority (
    /// `18187-root-identity-collapse-supplied-spelling-r1`) does, and that red also fells the other
    /// two controls.
    #[test]
    fn a_governed_corpus_reached_through_a_symlink_second_acquires_the_provider_once() {
        let ws = crate::cli_run::process_workspace_root();
        let alias = GovernedRootAlias::create("second");
        let roots = vec![
            ws.join("dag").to_string_lossy().into_owned(),
            alias.link.to_string_lossy().into_owned(),
        ];
        one_provider_acquired_once_through(&roots, "alias_second");
    }

    /// CONTROL FOR THE P1 ROOT IDENTITY, SPELLINGS: one corpus spoken twice, once relative and once
    /// absolute, from a directory beneath the workspace. A relative spelling means the corpus at the
    /// workspace, not a directory beside wherever the process happens to be standing; under an identity
    /// that canonicalizes the supplied spelling the two become two authorities, each of which admits
    /// the same file, and the unchanged provider is acquired twice.
    #[test]
    fn a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_acquires_the_provider_once(
    ) {
        let ws = crate::cli_run::process_workspace_root();
        let _nested = enter_nested_cwd("relative_spelling");
        // The nested precondition, asserted rather than assumed: were the process already standing in
        // the workspace, the relative spelling would resolve on its own and this control would prove
        // nothing about an identity that depends on where the process stands.
        let spoken_from = std::env::current_dir().expect("the working directory of the nested leg");
        assert!(
            spoken_from.starts_with(&ws) && spoken_from != ws,
            "this control speaks from a directory beneath the workspace, found {}",
            spoken_from.display()
        );
        assert!(
            std::fs::canonicalize("dag").is_err(),
            "the relative spelling must not resolve from where this control speaks, or the two \
             spellings are one authority by an accident of the working directory"
        );
        let roots = vec![
            "dag".to_string(),
            ws.join("dag").to_string_lossy().into_owned(),
        ];
        one_provider_acquired_once_through(&roots, "nested_rel");
    }

    /// CONTROL FOR THE P1 ROOT IDENTITY, ANCHORING: the corpus spoken ONLY as a relative
    /// spelling, from a directory beneath the workspace, with no absolute spelling beside it to
    /// cover for it. A relative root means the corpus at the workspace, so the identity must be
    /// anchored there before anything asks whether a file lies under it; from here the spelling
    /// resolves nowhere, and an identity that skips the anchor names a directory beside wherever
    /// the process happens to be standing, admits nothing, and the corpus is never read at all.
    /// `18187-root-identity-without-workspace-anchoring-r2` is its red.
    #[test]
    fn a_governed_corpus_spelled_relative_alone_from_a_nested_directory_acquires_the_provider_once()
    {
        let ws = crate::cli_run::process_workspace_root();
        let _nested = enter_nested_cwd("relative_spelling");
        // The same two preconditions the paired control asserts, so that what separates the two is
        // only the second spelling: the process must not be standing in the workspace, and the
        // relative spelling must not resolve from where it speaks.
        let spoken_from = std::env::current_dir().expect("the working directory of the nested leg");
        assert!(
            spoken_from.starts_with(&ws) && spoken_from != ws,
            "this control speaks from a directory beneath the workspace, found {}",
            spoken_from.display()
        );
        assert!(
            std::fs::canonicalize("dag").is_err(),
            "the relative spelling must not resolve from where this control speaks, or the single \
             spelling proves nothing about an identity that depends on where the process stands"
        );
        let roots = vec!["dag".to_string()];
        one_provider_acquired_once_through(&roots, "nested_rel_alone");
    }

    /// CONTROL FOR THE P1 ROOT IDENTITY, CANONICALIZATION: the corpus reached ONLY through a
    /// symbolic link standing outside it, with no real spelling of it in the roster. The alias is
    /// under no root, so an identity that keeps the supplied spelling is never admitted, the real
    /// corpus is never reached, and nothing is read at all. The alias is the crate's own fixture,
    /// which removes its directory on `Drop`.
    /// `18187-root-identity-without-canonicalization-r1` is its red.
    #[test]
    fn a_governed_corpus_reached_through_a_symlink_alone_acquires_the_provider_once() {
        let ws = crate::cli_run::process_workspace_root();
        let alias = GovernedRootAlias::create("alone");
        assert!(
            !alias.link.starts_with(ws.join("dag")),
            "the alias must not stand inside the corpus it speaks for, or a real spelling of the \
             corpus is present by accident and the control says nothing about canonicalization"
        );
        let roots = vec![alias.link.to_string_lossy().into_owned()];
        one_provider_acquired_once_through(&roots, "alias_alone");
    }

    /// THE CUSTOM CORPUS BEHIND A SYMLINK ROOT, in one order or the other. The corpus is a directory
    /// of its own holding the provider; a symlink stands for that directory; both are named as roots,
    /// and the governed `dag` holds the entry that owes the provider. Under a containment test that
    /// canonicalized the root but not the candidate, the walk kept the file under the spelling it
    /// reached it through, containment refused that spelling under the other root's resolved path, and
    /// the provider vanished from both -- taking its duplicate with it. Under a census that compares
    /// path SPELLINGS, the same file reached through the symlink and through the directory is refused
    /// as a duplicate of itself. Neither is allowed: one directory is one authority.
    fn custom_corpus_behind_a_symlink_root_is_one_authority(
        roots: &[String],
        tag: &str,
        both: &[PathBuf],
    ) {
        type Acquired = Rc<v1_compiler_compile::SourceFile>;
        use crate::cli_run::provider_acquire::tests::supplied;
        let ws = crate::cli_run::process_workspace_root();
        let pid = std::process::id();
        let entry_name = format!("test.fixture.pe_custom_entry_{pid}_{tag}");
        let provider_name = format!("test.fixture.pe_custom_provider_{pid}_{tag}");
        let entry_file = ws.join(format!("dag/test/fixture/pe_custom_entry_{pid}_{tag}.dag"));
        std::fs::write(
            &entry_file,
            format!(
                "module {entry_name}\ntype Cell {{ value: Int }}\ndata late: Cell = Cell {{ value: 7 }}\nfn pick() -> Int {{ late.value }}\n"
            ),
        )
        .expect("the custom-root entry fixture");
        struct CustomFixtures {
            files: Vec<PathBuf>,
        }
        impl Drop for CustomFixtures {
            fn drop(&mut self) {
                for file in &self.files {
                    let _ = fs::remove_file(file);
                }
            }
        }
        let _fixtures = CustomFixtures {
            files: vec![entry_file],
        };
        // The provider lives in the custom corpus, under the real directory -- never under the alias.
        let corpus = both
            .iter()
            .find(|p| !p.is_symlink())
            .cloned()
            .expect("the custom corpus directory");
        let provider_file = corpus.join(format!("pe_custom_provider_{pid}_{tag}.dag"));
        std::fs::write(
            &provider_file,
            format!("module {provider_name}\nfn first_route() -> Int {{ 11 }}\n"),
        )
        .expect("the provider inside the custom corpus");
        let _provider = CustomFixtures {
            files: vec![provider_file.clone()],
        };
        let rounds: std::cell::RefCell<Vec<Vec<Acquired>>> = std::cell::RefCell::new(Vec::new());
        // THE FRAME COVERS THE ADMISSION TOO: the custom census is one of the routes to this file, so a
        // count that started after it would report the census's read as zero and call one acquisition of
        // a file nobody re-read a clean result.
        let (run, facts) = super::with_read_facts(|| {
            let session = DemandAcquisition::for_entry(roots, CustomRootDuplicate::Refuse)
                .unwrap_or_else(|cause| {
                    panic!(
                        "one custom corpus named by two spellings of one directory must admit a run, \
                         and must not be refused as a duplicate of itself: {roots:?}: {cause}"
                    )
                });
            let source = session
                .read(&entry_name)
                .unwrap_or_else(|cause| panic!("the entry must be acquired: {cause}"))
                .expect("the entry is in the governed corpus");
            let options = v1_compiler_compile::default_compile_pipeline_options();
            session
                .settle_with(
                    &entry_name,
                    &source,
                    &options,
                    |_| {},
                    |files, options| {
                        rounds.borrow_mut().push(files.to_vec());
                        let names: Vec<_> = files
                            .iter()
                            .map(|f| super::extract_module_path(&f.content).unwrap())
                            .collect();
                        let resolved = session.frontend.borrow_mut().compile(files, options);
                        let owed = if names.iter().any(|n| n == &provider_name) {
                            Rc::new(im::Vector::new())
                        } else {
                            supplied(&provider_name, "first_route")
                        };
                        Rc::new(v1_compiler_compile::ResolvedPipelineResult {
                            provider_demands: owed,
                            ..(*resolved).clone()
                        })
                    },
                )
                .expect("provider expansion across a symlinked custom root must not be refused")
        });
        let observed = rounds.borrow();
        let provider = observed
            .iter()
            .flatten()
            .find(|f| super::extract_module_path(&f.content).as_deref() == Some(&provider_name))
            .cloned()
            .unwrap_or_else(|| {
                panic!(
                    "the provider was suppressed: the census kept a spelling of it that containment \
                     refused under the root that named the same directory: {roots:?}"
                )
            });
        assert!(
            crate::cli_run::same_canonical_file(
                &provider.path,
                &crate::cli_run::module_index_path_key(&provider_file),
            ),
            "the provider must be accounted as the one file it is: {}",
            provider.path
        );
        // THE PHYSICAL ROW, WHATEVER SPELLING THE WALK REACHED IT UNDER: the alias spelling and the
        // directory's own are one file, so the counts recorded under either name sum to ONE, not to one
        // apiece. Summing both is what makes "the same file acquired twice under two names" impossible
        // to pass this assertion with.
        let row_name = provider_file
            .file_name()
            .and_then(|n| n.to_str())
            .expect("the provider row's file name");
        let mut acquisitions = 0;
        let mut disk_observed = 0;
        for spelling in both {
            let key = crate::cli_run::module_index_path_key(&spelling.join(row_name));
            acquisitions += facts.acquisitions("file", &key);
            disk_observed += facts.disk_observed(&key);
        }
        assert_eq!(
            acquisitions, 1,
            "one physical provider file behind two spellings of its directory was acquired {} times \
             through {roots:?}",
            acquisitions
        );
        assert_eq!(
            disk_observed, 0,
            "the provider's digest was taken from disk rather than from the bytes the acquisition \
             consumed: {}",
            provider.path
        );
        assert!(!run.0.is_empty(), "the settle must hand back its closure");
    }

    /// CONTROL FOR P1a, ORDER ONE: the symlink standing for the custom corpus is named FIRST.
    /// REDS: `18187-custom-root-candidate-lexical-r1` (containment canonicalizes the root and keeps the
    /// candidate lexical) fails the "provider was suppressed" assertion;
    /// `18187-census-duplicate-by-spelling-r1` (the census compares path spellings) fails the admission
    /// assertion, refusing the corpus as a duplicate of itself.
    #[test]
    fn a_custom_corpus_behind_a_symlink_root_named_first_is_one_authority() {
        let (dir, alias, corpus) = custom_corpus_with_alias("first");
        let ws = crate::cli_run::process_workspace_root();
        let roots = vec![
            ws.join("dag").to_string_lossy().into_owned(),
            alias.to_string_lossy().into_owned(),
            corpus.to_string_lossy().into_owned(),
        ];
        let both = vec![alias.clone(), corpus.clone()];
        custom_corpus_behind_a_symlink_root_is_one_authority(&roots, "alias_first", &both);
        let _ = fs::remove_dir_all(&dir);
    }

    /// CONTROL FOR P1a, ORDER TWO: the same two spellings of one custom directory, reversed. The
    /// containment decision is made once per root, so a mutation of the containment side fells this
    /// control exactly as it fells the other order; it is here because the reviewer asked for both
    /// orders, and an order that was never run is an order nobody tested.
    #[test]
    fn a_custom_corpus_behind_a_symlink_root_named_second_is_one_authority() {
        let (dir, alias, corpus) = custom_corpus_with_alias("second");
        let ws = crate::cli_run::process_workspace_root();
        let roots = vec![
            ws.join("dag").to_string_lossy().into_owned(),
            corpus.to_string_lossy().into_owned(),
            alias.to_string_lossy().into_owned(),
        ];
        let both = vec![alias.clone(), corpus.clone()];
        custom_corpus_behind_a_symlink_root_is_one_authority(&roots, "alias_second", &both);
        let _ = fs::remove_dir_all(&dir);
    }

    /// A directory under the build directory -- outside every source root -- holding a corpus directory
    /// and a symlink that stands for it. The caller removes the whole thing.
    fn custom_corpus_with_alias(role: &str) -> (PathBuf, PathBuf, PathBuf) {
        let ws = crate::cli_run::process_workspace_root();
        let dir = ws.join("target").join(format!(
            "gunbc-demand-acquire-custom-{}-{}-{}",
            std::process::id(),
            FIXTURE.fetch_add(1, Ordering::Relaxed),
            role
        ));
        let corpus = dir.join("corpus");
        fs::create_dir_all(&corpus).expect("the custom corpus directory");
        let alias = dir.join("alias");
        std::os::unix::fs::symlink(&corpus, &alias)
            .expect("a symlink standing for the custom corpus");
        (dir, alias, corpus)
    }

    /// CONTROL FOR P1b: the running-program scope is keyed by the DIRECTORY a root names, not by the
    /// spelling argv handed over. An alias retargeted from one corpus to another is a different
    /// admission -- a program stored under the first must not be handed back under the second, whose
    /// providers were never admitted -- and the same directory keeps ONE key, so nothing is invalidated
    /// for the shape of a string. The store-inside-a-root refusal asks the same identity, so a store
    /// planted inside the corpus is refused through the alias too.
    /// RED: `18187-program-scope-keys-spelling-r1` (the scope hashes the supplied spelling) makes the
    /// retarget and the stability assertions disagree, and lets the planted store through.
    #[test]
    fn the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling() {
        use crate::cli_run::resolved_program_store::program_scope;
        let ws = crate::cli_run::process_workspace_root();
        let dir = ws.join("target").join(format!(
            "gunbc-demand-acquire-scope-{}-{}",
            std::process::id(),
            FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let first = dir.join("first");
        let second = dir.join("second");
        let alias = dir.join("alias");
        let store = dir.join("store");
        fs::create_dir_all(&first).expect("the first corpus");
        fs::create_dir_all(&second).expect("the second corpus");
        fs::create_dir_all(&store).expect("the store directory");
        struct ScopeFixtures {
            dir: PathBuf,
        }
        impl Drop for ScopeFixtures {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.dir);
            }
        }
        let _fixtures = ScopeFixtures { dir: dir.clone() };
        let scope_under = |roots: &[String]| {
            program_scope(
                "v1-compiler",
                &store,
                &ws,
                roots,
                "entry-admission",
                "test.fixture.scope_entry.dag",
                &[],
            )
            .unwrap_or_else(|cause| panic!("a store outside every root must be admitted: {cause}"))
        };
        std::os::unix::fs::symlink(&first, &alias).expect("the alias points at the first corpus");
        let alias_root = alias.to_string_lossy().into_owned();
        let first_as_alias = scope_under(&[alias_root.clone()]);
        // SAME DIRECTORY, SAME ANSWER: the key cannot depend on how the directory is spelled, so a
        // second spelling of the same directory is the same scope.
        let first_by_name = scope_under(&[first.to_string_lossy().into_owned()]);
        assert_eq!(
            first_as_alias.scope, first_by_name.scope,
            "one directory spoken two ways must be one program scope"
        );
        // RETARGET: the alias now stands for a different corpus. The admission changed, so the key must
        // change; a program stored under the first corpus names providers the second never admitted.
        fs::remove_file(&alias).expect("remove the alias before retargeting it");
        std::os::unix::fs::symlink(&second, &alias).expect("the alias points at the second corpus");
        let second_by_name = scope_under(&[second.to_string_lossy().into_owned()]);
        assert_ne!(
            first_as_alias.scope, second_by_name.scope,
            "an alias retargeted from one corpus to another is a different admission, and reusing the \
             first corpus's stored program hands back providers the second never admitted"
        );
        // THE REFUSAL ASKS THE SAME IDENTITY: a store planted inside the corpus is inside that root
        // whoever spells it, alias included. The alias stands for the SECOND corpus by now -- that is the
        // retarget the assertion above just made -- so the corpus this store is planted in is the second
        // one: a store inside a corpus no root names any more is not inside any root, and refusing it
        // would prove nothing about the identity under test.
        let planted = second.join("store");
        fs::create_dir_all(&planted).expect("the planted store");
        let refusal = program_scope(
            "v1-compiler",
            &planted,
            &ws,
            &[alias_root],
            "entry-admission",
            "test.fixture.scope_entry.dag",
            &[],
        )
        .err()
        .expect("a store inside the corpus a root's alias stands for is inside that root");
        assert!(
            refusal.contains("lies inside the source root"),
            "the refusal is the store-inside-a-root one, got: {refusal}"
        );
    }

    /// CONTROL FOR P1c: reading a derived roster module acquires every physical row ONCE. The roster
    /// directory's own fact is recorded by a walk that opens each row file, and the roster read used to
    /// walk the same directory again immediately after it, so each row's unchanged bytes left the disk
    /// twice in one run and the ledger counted two acquisitions for one file. The counts here are per
    /// PHYSICAL ROW, at the row's own recorded path; the roster is still produced from those same bytes.
    /// RED: `18187-row-double-acquisition-r1` (a row is read and recorded on every route to it, ignoring
    /// what this run already holds) doubles every count below.
    #[test]
    fn a_derived_roster_directory_acquires_every_physical_row_once() {
        let ws = crate::cli_run::process_workspace_root();
        let roster_module = "gunbc.rung_drop.roster";
        let row_dir = ws.join("dag").join("gunbc").join("rung_drop");
        let mut rows: Vec<PathBuf> = Vec::new();
        for ent in fs::read_dir(&row_dir).expect("the rung_drop row directory exists") {
            let path = ent.expect("a row directory entry").path();
            if path.extension().and_then(|e| e.to_str()) == Some("dag") {
                rows.push(path);
            }
        }
        assert!(
            rows.len() >= 2,
            "this control counts acquisitions over several rows; the row directory held {}",
            rows.len()
        );
        let (answer, facts) = super::with_read_facts(|| {
            super::read_derived_roster_module_under(&ws, roster_module, |_| true)
                .expect("the derived roster is read")
        });
        let roster = answer.expect("rung_drop has a derived roster");
        assert!(
            roster.content.contains("module gunbc.rung_drop.roster"),
            "the roster read must hand back the roster module itself"
        );
        let mut total = 0;
        for row in &rows {
            let key = crate::cli_run::module_index_path_key(row);
            let count = facts.acquisitions("file", &key);
            total += count;
            assert!(
                count <= 1,
                "{} was acquired {} times in one run: a directory observation that reads the row files \
                 and a second walk that reads them again are one physical row acquired twice",
                key,
                count
            );
            assert_eq!(
                facts.disk_observed(&key),
                0,
                "{} was digested from disk instead of from the bytes the route consumed",
                key
            );
        }
        assert!(
            total >= 1,
            "no row of the roster directory was accounted at all: the roster was not derived from the \
             rows this control counted"
        );
    }

    /// CONTROL FOR THE RECEIPT'S COVERAGE OF UNADMITTED PATHS: a regular file the route could not
    /// read into a string is not a file it consumed, so it is never a file fact -- but it was
    /// consulted, and the receipt's contract covers paths a resolve never got in. RED: an arm that
    /// returns the io error without recording leaves no probe, and the second assertion fails.
    #[test]
    fn a_regular_file_that_cannot_be_read_still_stays_in_the_receipt() {
        let ws = crate::cli_run::process_workspace_root();
        // OUTSIDE EVERY GOVERNED ROOT. This fixture's whole content is bytes no source parser can
        // take, and the corpus is walked whole by other controls: one standing file of these is
        // enough to refuse their index build, in any run that fails before its own cleanup. It lives
        // under the build directory instead, which is no source root and is never committed, and a
        // Drop guard takes the directory with it whether this control passes or fails.
        let dir = ws.join("target").join(format!(
            "gunbc-demand-acquire-unreadable-{}-{}",
            std::process::id(),
            FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("the directory holding the unreadable fixture");
        struct UnreadableFixture {
            dir: PathBuf,
        }
        impl Drop for UnreadableFixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.dir);
            }
        }
        let _fixture = UnreadableFixture { dir: dir.clone() };
        let file = dir.join("consulted_but_unreadable.dag");
        let rel = String::from(
            file.strip_prefix(&ws)
                .expect("the consulted path is under the workspace")
                .to_str()
                .expect("the consulted path is text"),
        );
        // A regular file whose bytes are not valid UTF-8: present, regular, and unreadable as source.
        std::fs::write(&file, [0xff_u8, 0xfe, 0x00, 0x41]).expect("the unreadable fixture");
        let (answer, facts) = super::with_read_facts(|| {
            super::read_source_snapshot(std::path::Path::new(&file), &rel)
        });
        assert!(
            answer.is_err(),
            "a regular file holding invalid UTF-8 must refuse the read: {rel}"
        );
        assert!(
            facts.facts.contains(&("probe".to_string(), rel.clone())),
            "a path this route consulted but could not read must still be accounted as a probe: {rel}"
        );
        assert!(
            !facts.facts.iter().any(|(k, p)| k == "file" && p == &rel),
            "a file nobody read entered the receipt as a file fact: {rel}"
        );
        assert_eq!(
            facts.acquisitions("probe", &rel),
            1,
            "the consulted path was recorded as a probe {} times",
            facts.acquisitions("probe", &rel)
        );
    }

    /// CONTROL FOR THE RECORDING GUARD: a file fact is recorded with the bytes the route consumed,
    /// so a route holding no bytes has nothing to account for and the recorder refuses it. The one
    /// entry allowed to record a file it never read is the followed link, and it is a distinct
    /// constructor (`read_set_record_followed_link`, reached only from the ancestor walk), not a flag
    /// on this one. RED: dropping the guard in `read_set_record_to` admits the bytes-less fact, so the
    /// first assertion here fails -- that is the refusal the guard carries. The second, that the refused
    /// record stayed out of the read set, is never reached, because the panic lands at the first.
    #[test]
    fn a_file_fact_recorded_without_the_bytes_consumed_is_refused() {
        let ws = crate::cli_run::process_workspace_root();
        // OUTSIDE EVERY SOURCE ROOT, for the same reason as the unreadable fixture above: this file's
        // bytes are a valid module, and the recorder under test never reads it -- so its only job is to
        // name a real file whose bytes exist on disk and are held by nobody. Nothing here needs it in
        // the walked corpus, and a fixture the corpus walk can meet is a fact other controls cannot know
        // about, in any run that fails before its cleanup.
        let dir = ws.join("target").join(format!(
            "gunbc-demand-acquire-bytes-less-{}-{}",
            std::process::id(),
            FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("the directory holding the bytes-less fixture");
        struct BytesLessFixture {
            dir: PathBuf,
        }
        impl Drop for BytesLessFixture {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.dir);
            }
        }
        let _fixture = BytesLessFixture { dir: dir.clone() };
        let file = dir.join("bytes_exist_and_nobody_holds_them.dag");
        let rel = String::from(
            file.strip_prefix(&ws)
                .expect("the consulted path is under the workspace")
                .to_str()
                .expect("the consulted path is text"),
        );
        std::fs::write(
            &file,
            format!(
                "module test.fixture.pe_bytes_less_{}\nfn held() -> Int {{ 1 }}\n",
                std::process::id()
            ),
        )
        .expect("the bytes-less fixture");
        let (refused, facts) = super::with_read_facts(|| {
            std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
                super::read_set_record("file", &rel)
            }))
        });
        assert!(
            refused.is_err(),
            "a file fact was recorded without the bytes its route consumed: {rel}"
        );
        assert!(
            !facts.facts.iter().any(|(_, p)| p == &rel),
            "the refused record still entered the read set for {rel}"
        );
    }

    /// CONTROL FOR THE LINK EXCEPTION: the one path-derived read of a layout module acquires a
    /// governed file through `read_source_snapshot`, which records the fact with the bytes it
    /// consumed. When the file standing at the layout path is a real symlink, the walk in
    /// `read_set_record_chain` is what follows it, with `fs::read_link` and never a read behind it,
    /// so the link is the one file fact whose digest legitimately comes from disk
    /// (`disk_observed` names it, and its digest is the `link:` digest of the target it points at,
    /// never a digest of bytes). Its terminal referent is recorded with the bytes the route holds,
    /// so its digest is of those bytes and it never enters that count, and each of the two is
    /// acquired once however many arms record them. An ordinary governed module read through the
    /// same route lands in neither count.
    ///
    /// REDS: making the followed-link branch record the terminal referent without its bytes moves
    /// the referent into `disk_observed` and drops its acquisition, failing the referent assertions;
    /// routing an ordinary read through that branch does the same to the ordinary module, failing
    /// the last two assertions.
    #[test]
    fn a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk() {
        let ws = crate::cli_run::process_workspace_root();
        let pid = std::process::id();
        let module = format!("test.fixture.pe_link_{pid}");
        let link_rel = format!("dag/test/fixture/pe_link_{pid}.dag");
        let link = ws.join(&link_rel);
        let plain_module = format!("test.fixture.pe_plain_{pid}");
        let plain_rel = format!("dag/test/fixture/pe_plain_{pid}.dag");
        let plain = ws.join(&plain_rel);
        // The bytes behind the link live OUTSIDE the walked corpus: a second `.dag` beside the link
        // would give the corpus two files declaring one module, which refuses every whole-corpus
        // index build and would take the harness down with them.
        let store = ws
            .join("target")
            .join(format!("gunbc-demand-acquire-link-{pid}"));
        std::fs::create_dir_all(&store).expect("the link's store directory");
        let store = store.canonicalize().expect("a canonical store directory");
        let referent = store.join(format!("pe_link_referent_{pid}.dag.source"));
        let body = "fn held() -> Int { 2 }\ndata twice: Int = 2\n";
        let content = format!("module {module}\n{body}");
        std::fs::write(&referent, &content).expect("the link's referent");
        std::os::unix::fs::symlink(&referent, &link)
            .expect("a real symlink at the module's layout path");
        std::fs::write(&plain, format!("module {plain_module}\n{body}"))
            .expect("the ordinary fixture");
        struct LinkFixture {
            link: std::path::PathBuf,
            plain: std::path::PathBuf,
            store: std::path::PathBuf,
        }
        impl Drop for LinkFixture {
            fn drop(&mut self) {
                let _ = std::fs::remove_file(&self.link);
                let _ = std::fs::remove_file(&self.plain);
                let _ = std::fs::remove_dir_all(&self.store);
            }
        }
        let _fixture = LinkFixture {
            link: link.clone(),
            plain: plain.clone(),
            store: store.clone(),
        };
        assert!(
            std::fs::symlink_metadata(&link).is_ok_and(|m| m.file_type().is_symlink()),
            "the fixture must be a real link, not a regular file: {link_rel}"
        );
        let roots = vec![
            ws.join("dag").to_string_lossy().into_owned(),
            ws.join("src/v2").to_string_lossy().into_owned(),
        ];

        // THE ROUTE: the one path-derived read of a layout module, over the governed roots.
        let (linked, facts) =
            super::with_read_facts(|| super::read_governed_layout_module(&roots, &module));
        let source = linked
            .expect("the governed layout read of the linked module")
            .expect("the linked module stands at its layout path");
        assert_eq!(
            source.content, content,
            "the read through the link did not return the referent's bytes"
        );
        let link_key = crate::cli_run::module_index_path_key(&link);
        let referent_key = crate::cli_run::module_index_path_key(&referent);
        assert!(
            facts
                .facts
                .contains(&("file".to_string(), link_key.clone())),
            "the followed link itself must be accounted as a file fact: {link_key}"
        );
        assert_eq!(
            facts.disk_observed(&link_key),
            1,
            "the followed link's digest must be taken from the referent on disk: {link_key}"
        );
        assert_eq!(
            facts.acquisitions("file", &link_key),
            0,
            "one read of a linked file is noted where its chain ends, at the referent; the \
             spelling the link stands at carries the fact, never a second acquisition of the \
             bytes this route took from the referent"
        );
        assert!(
            facts
                .observed("file", &link_key)
                .is_some_and(|o| o.starts_with("link:")),
            "a followed link is accounted by the target it points at, never by bytes it never \
             read, so its fact must carry a link digest, not {}",
            facts.observed("file", &link_key).unwrap_or("nothing")
        );
        assert!(
            facts
                .facts
                .contains(&("file".to_string(), referent_key.clone())),
            "the file the link points at must be accounted for too: {referent_key}"
        );
        assert_eq!(
            facts.disk_observed(&referent_key),
            0,
            "the link's referent was digested from disk instead of from the bytes the route consumed: {referent_key}"
        );
        assert!(
            facts
                .observed("file", &referent_key)
                .is_some_and(|o| o.starts_with("sha256:")),
            "the referent's fact must carry the digest of the bytes consumed, not {}",
            facts.observed("file", &referent_key).unwrap_or("nothing")
        );
        assert_eq!(
            facts.acquisitions("file", &referent_key),
            1,
            "the route acquired the link's referent {referent_key} more than once"
        );

        // The contrast, on the same route: an ordinary governed module recorded with the bytes it
        // consumed is digested from neither place and acquired once.
        let (ordinary, ordinary_facts) =
            super::with_read_facts(|| super::read_governed_layout_module(&roots, &plain_module));
        ordinary
            .expect("the governed layout read of the ordinary module")
            .expect("the ordinary module stands at its layout path");
        let plain_key = crate::cli_run::module_index_path_key(&plain);
        assert_eq!(
            ordinary_facts.disk_observed(&plain_key),
            0,
            "an ordinary read recorded with the bytes it consumed digested {plain_key} from disk"
        );
        assert_eq!(
            ordinary_facts.acquisitions("file", &plain_key),
            1,
            "one read of {plain_key} acquired it {} times",
            ordinary_facts.acquisitions("file", &plain_key)
        );
    }

    // THE READ-SET RECEIPT records each fact once, in arrival order, as `<kind> <path>`; with no
    // destination it writes nothing (the control: no file appears). The destination is passed in, so
    // this test never sets GUNBC_READ_SET_OUT and cannot race a sibling test's acquisition. A file
    // fact carries the bytes its route consumed (see
    // `a_file_fact_recorded_without_the_bytes_consumed_is_refused`), so the file records here hand
    // their bytes over; `probe` and `dir` facts never have bytes to hand over.
    #[test]
    fn read_set_receipt_records_each_fact_once_and_only_when_asked() {
        let dir = std::env::temp_dir().join(format!("gunbc-read-set-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let out = dir.join("read-set.txt");
        let _ = std::fs::remove_file(&out);
        let dest = Some(out.to_string_lossy().into_owned());
        super::read_set_record_to(
            None,
            "file",
            "dag/never/recorded.dag",
            Some("never bytes"),
            None,
        );
        super::read_set_record_to(
            Some(String::new()),
            "file",
            "dag/never/recorded.dag",
            Some("never bytes"),
            None,
        );
        assert!(!out.exists(), "no destination must write nothing");
        super::read_set_record_to(dest.clone(), "file", "dag/a.dag", Some("a bytes"), None);
        super::read_set_record_to(dest.clone(), "probe", "dag/b.dag", None, None);
        super::read_set_record_to(dest.clone(), "file", "dag/a.dag", Some("a bytes"), None);
        super::read_set_record_to(dest, "dir", "dag/gunbc/rung_drop", None, None);
        let text = std::fs::read_to_string(&out).expect("receipt written");
        assert_eq!(
            text,
            "file dag/a.dag\nprobe dag/b.dag\ndir dag/gunbc/rung_drop\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::{
        demand_acquired_entry_resolved, read_derived_roster_module,
        resolve_entry_graph_demand_acquired, CustomRootDuplicate, CustomRootPopulation,
        DemandAcquisition,
    };
    use crate::source_layout_seed_projection_generated::LAYOUT_GOVERNED_ROOTS;
    use crate::v1_compiler_compile;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE: AtomicUsize = AtomicUsize::new(0);

    struct GovernedRootAlias {
        dir: PathBuf,
        link: PathBuf,
    }

    impl GovernedRootAlias {
        fn create(role: &str) -> Self {
            let ws = crate::cli_run::process_workspace_root();
            let dir = exclusive_dir_under(&ws, &format!("alias-{role}"));
            let link = dir.join("dag");
            std::os::unix::fs::symlink(ws.join("dag"), &link)
                .expect("a symlink standing for the governed dag corpus");
            Self { dir, link }
        }
    }

    impl Drop for GovernedRootAlias {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    struct NestedCwd {
        dir: PathBuf,
        previous: PathBuf,
    }

    fn enter_nested_cwd(tag: &str) -> NestedCwd {
        let ws = crate::cli_run::process_workspace_root();
        let dir = exclusive_dir_under(&ws, &format!("nested-{tag}"));
        let previous =
            std::env::current_dir().expect("the working directory before the nested leg");
        std::env::set_current_dir(&dir).expect("enter the nested directory");
        NestedCwd { dir, previous }
    }

    impl Drop for NestedCwd {
        fn drop(&mut self) {
            let _ = std::env::set_current_dir(&self.previous);
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn spawn_nested_leg(body: &str, tag: &str) {
        let exe = std::env::current_exe().expect("this test binary, to spawn the nested leg in");
        let outcome = std::process::Command::new(exe)
            .arg("--exact")
            .arg(format!("cli_run::demand_acquire::tests::{body}"))
            .arg("--test-threads=1")
            .arg("--nocapture")
            .env(NESTED_LEG_MARKER, tag)
            .output()
            .expect("the nested leg spawns");
        let stdout = String::from_utf8_lossy(&outcome.stdout).into_owned();
        let stderr = String::from_utf8_lossy(&outcome.stderr).into_owned();
        assert!(
            stdout.contains(&format!("NESTED_LEG_DONE {tag}")),
            "the nested leg {body} ({tag}) never reported that its body ran, so nothing here is evidence \
             of a leg that moved the working directory: {stdout}\n{stderr}"
        );
        assert!(
            outcome.status.success(),
            "the nested leg {body} ({tag}) failed: {stdout}\n{stderr}"
        );
    }

    const NESTED_LEG_MARKER: &str = "GUNBC_DEMAND_ACQUIRE_NESTED_LEG";

    fn run_nested_leg(roots: Vec<String>) {
        let tag = match std::env::var(NESTED_LEG_MARKER) {
            Ok(tag) => tag,
            Err(_) => {
                println!("NESTED_LEG_SKIPPED: a nested leg runs only when its control spawns it");
                return;
            }
        };
        let ws = crate::cli_run::process_workspace_root();
        let _nested = enter_nested_cwd(&tag);
        let spoken_from = std::env::current_dir().expect("the working directory of the nested leg");
        assert!(
            spoken_from.starts_with(&ws) && spoken_from != ws,
            "this leg speaks from a directory beneath the workspace, found {}",
            spoken_from.display()
        );
        assert!(
            std::fs::canonicalize("dag").is_err(),
            "the relative spelling must not resolve from where this leg speaks, or the authority it tests \
             is an accident of the working directory"
        );
        one_provider_admitted_under_one_authority(&roots, &tag);
        println!("NESTED_LEG_DONE {tag}");
    }
    fn one_provider_admitted_under_one_authority(roots: &[String], tag: &str) {
        use crate::cli_run::provider_acquire::tests::supplied;
        let ws = crate::cli_run::process_workspace_root();
        let pid = std::process::id();
        let entry_name = format!("test.fixture.pe_rootid_entry_{pid}_{tag}");
        let provider_name = format!("test.fixture.pe_rootid_provider_{pid}_{tag}");
        let entry_file = ws.join(format!("dag/test/fixture/pe_rootid_entry_{pid}_{tag}.dag"));
        let provider_file = ws.join(format!(
            "dag/test/fixture/pe_rootid_provider_{pid}_{tag}.dag"
        ));
        std::fs::write(
            &entry_file,
            format!(
                "module {entry_name}\ntype Cell {{ value: Int }}\ndata late: Cell = Cell {{ value: 7 }}\nfn pick() -> Int {{ late.value }}\n"
            ),
        )
        .expect("the root-identity entry fixture");
        std::fs::write(
            &provider_file,
            format!("module {provider_name}\nfn first_route() -> Int {{ 11 }}\n"),
        )
        .expect("the root-identity provider fixture");
        struct RootIdFixtures {
            files: Vec<PathBuf>,
        }
        impl Drop for RootIdFixtures {
            fn drop(&mut self) {
                for file in &self.files {
                    let _ = fs::remove_file(file);
                }
            }
        }
        let _fixtures = RootIdFixtures {
            files: vec![entry_file, provider_file],
        };
        let expected_provider_path = format!("dag/test/fixture/pe_rootid_provider_{pid}_{tag}.dag");
        let session = DemandAcquisition::for_entry(roots, CustomRootDuplicate::Refuse)
            .unwrap_or_else(|cause| panic!("these roots must admit a run: {roots:?}: {cause}"));
        let source = session
            .read(&entry_name)
            .unwrap_or_else(|cause| panic!("the entry must be acquired through {roots:?}: {cause}"))
            .unwrap_or_else(|| {
                panic!(
                    "the entry was suppressed: a root consumed the identity of the corpus without\
             admitting anything behind it: {roots:?}"
                )
            });
        let options = v1_compiler_compile::default_compile_pipeline_options();
        let rounds: std::cell::RefCell<Vec<Vec<Rc<v1_compiler_compile::SourceFile>>>> =
            std::cell::RefCell::new(Vec::new());
        let (run, _facts) = super::with_read_facts(|| {
            session
                .settle_with(
                    &entry_name,
                    &source,
                    &options,
                    |_| {},
                    |files, options| {
                        rounds.borrow_mut().push(files.to_vec());
                        let names: Vec<_> = files
                            .iter()
                            .map(|f| super::extract_module_path(&f.content).unwrap())
                            .collect();
                        let resolved = session.frontend.borrow_mut().compile(files, options);
                        let owed = if names.iter().any(|n| n == &provider_name) {
                            Rc::new(im::Vector::new())
                        } else {
                            supplied(&provider_name, "first_route")
                        };
                        Rc::new(v1_compiler_compile::ResolvedPipelineResult {
                            provider_demands: owed,
                            ..(*resolved).clone()
                        })
                    },
                )
                .expect("provider expansion must not be refused by a root's spelling")
        });
        let observed = rounds.borrow();
        assert_eq!(
            observed
                .iter()
                .map(|round| round.len())
                .collect::<Vec<_>>()
                .as_slice(),
            [1, 2].as_slice(),
            "the run must owe the provider in its first round and compile against it in its second,\
             through {roots:?}"
        );
        let provider = observed
            .iter()
            .flatten()
            .find(|f| super::extract_module_path(&f.content).as_deref() == Some(&provider_name))
            .cloned()
            .expect("provider expansion must have acquired the provider's file");
        assert_eq!(
            provider.path, expected_provider_path,
            "one governed corpus reached through these roots must be accounted under the workspace's\
             own layout path, not under a spelling: {}",
            provider.path
        );
        assert!(!run.0.is_empty(), "the settle must hand back its closure");
    }
    #[test]
    fn a_governed_corpus_reached_through_a_symlink_first_is_one_authority() {
        let ws = crate::cli_run::process_workspace_root();
        let alias = GovernedRootAlias::create("first");
        let roots = vec![
            alias.link.to_string_lossy().into_owned(),
            ws.join("dag").to_string_lossy().into_owned(),
        ];
        one_provider_admitted_under_one_authority(&roots, "alias_first");
    }

    #[test]
    fn a_governed_corpus_reached_through_a_symlink_second_is_one_authority() {
        let ws = crate::cli_run::process_workspace_root();
        let alias = GovernedRootAlias::create("second");
        let roots = vec![
            ws.join("dag").to_string_lossy().into_owned(),
            alias.link.to_string_lossy().into_owned(),
        ];
        one_provider_admitted_under_one_authority(&roots, "alias_second");
    }

    #[test]
    fn a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_is_one_authority() {
        let tag = format!("nested_rel_{}", FIXTURE.fetch_add(1, Ordering::Relaxed));
        spawn_nested_leg("nested_leg_body_spoken_relative_and_absolute", &tag);
    }

    #[test]
    fn nested_leg_body_spoken_relative_and_absolute() {
        let ws = crate::cli_run::process_workspace_root();
        run_nested_leg(vec![
            "dag".to_string(),
            ws.join("dag").to_string_lossy().into_owned(),
        ]);
    }

    #[test]
    fn a_governed_corpus_spelled_relative_alone_from_a_nested_directory_is_one_authority() {
        let tag = format!(
            "nested_rel_alone_{}",
            FIXTURE.fetch_add(1, Ordering::Relaxed)
        );
        spawn_nested_leg("nested_leg_body_spoken_relative_alone", &tag);
    }

    #[test]
    fn nested_leg_body_spoken_relative_alone() {
        run_nested_leg(vec!["dag".to_string()]);
    }

    #[test]
    fn a_governed_corpus_reached_through_a_symlink_alone_is_one_authority() {
        let ws = crate::cli_run::process_workspace_root();
        let alias = GovernedRootAlias::create("alone");
        assert!(
            !alias.link.starts_with(ws.join("dag")),
            "the alias must not stand inside the corpus it speaks for, or a real spelling of the \
             corpus is present by accident and the control says nothing about canonicalization"
        );
        let roots = vec![alias.link.to_string_lossy().into_owned()];
        one_provider_admitted_under_one_authority(&roots, "alias_alone");
    }

    struct CarriedModule {
        files: Vec<PathBuf>,
        module: String,
        located: String,
        referent: String,
    }

    impl CarriedModule {
        fn create(role: &str) -> Self {
            let ws = crate::cli_run::process_workspace_root();
            let uniq = format!("gunbc_18368_{role}_{}", std::process::id());
            let module = format!("test.fixture.{uniq}");
            let located = format!("dag/test/fixture/{uniq}.dag");
            let referent = format!("src/v2/test/fixture/{uniq}.dag");
            let located_abs = ws.join(&located);
            let referent_abs = ws.join(&referent);
            fs::create_dir_all(referent_abs.parent().expect("the referent's directory"))
                .expect("the referent's directory");
            fs::write(
                &referent_abs,
                format!("module {module}\nfn carried() -> Int {{ 5 }}\n"),
            )
            .expect("the bytes the link carries");
            let _ = fs::remove_file(&located_abs);
            std::os::unix::fs::symlink(&referent_abs, &located_abs)
                .expect("the layout path is a link into the other tree");
            Self {
                files: vec![located_abs, referent_abs],
                module,
                located,
                referent,
            }
        }
    }

    impl Drop for CarriedModule {
        fn drop(&mut self) {
            for file in &self.files {
                let _ = fs::remove_file(file);
            }
        }
    }

    #[test]
    fn a_module_carried_out_of_a_governed_root_by_a_symlink_is_located_by_the_layout_alone() {
        let carried = CarriedModule::create("loc");
        let refused = super::read_governed_layout_module(&["src/v2".to_string()], &carried.module)
            .expect("a root that does not hold the module is a refusal to hold it, not an error");
        assert!(
            refused.is_none(),
            "the layout read admitted, by the root the link's BYTES landed in, a module whose layout path \
             lies in the other tree: {:?} -- {} lies under dag, {} is only where the bytes are",
            refused.map(|s| s.path.clone()),
            carried.located,
            carried.referent
        );
        let session =
            DemandAcquisition::for_entry(&["src/v2".to_string()], CustomRootDuplicate::Refuse)
                .expect("src/v2 alone is a run's worth of roots");
        let run_answer = session
            .read(&carried.module)
            .unwrap_or_else(|cause| panic!("a root that holds nothing is not an error: {cause}"));
        assert!(
            run_answer.is_none(),
            "the run's own acquisition answered for the module from the root its bytes resolve under: \
             {:?} -- containment asked the referent, which is a second authority besides the layout",
            run_answer.map(|s| s.path.clone())
        );
        let held = super::read_governed_layout_module(&["dag".to_string()], &carried.module)
            .expect("the layout's own root reads cleanly")
            .expect("the root the layout names must admit the module it locates, link or no link");
        assert_eq!(
            held.path, carried.located,
            "the module is accounted under the path the layout gave it, not under where its bytes resolve"
        );
        let both = super::read_governed_layout_module(
            &["src/v2".to_string(), "dag".to_string()],
            &carried.module,
        )
        .expect("both roots read cleanly")
        .expect("the located path is under one of the two roots, so the module is held");
        assert_eq!(
            both.path, carried.located,
            "one name is one location: the pair of roots must not produce a second admission spelled at \
             the referent"
        );
    }

    struct CustomCorpus {
        dir: PathBuf,
        corpus: PathBuf,
        alias: PathBuf,
        module: String,
    }

    impl CustomCorpus {
        fn create(role: &str, file_is_link: bool) -> Self {
            let dir = fixture_dir();
            let corpus = dir.join("corpus");
            let outside = dir.join("outside");
            fs::create_dir_all(&corpus).expect("the custom corpus");
            fs::create_dir_all(&outside).expect("the directory no root names");
            let module = format!("cust_probe_{role}_{}.m", std::process::id());
            let body = format!("module {module}\nfn which() -> Int {{ 3 }}\n");
            let referent = outside.join(format!("{module}.dag"));
            fs::write(&referent, &body).expect("the module's bytes, outside every root");
            let located = corpus.join(format!("{module}.dag"));
            if file_is_link {
                std::os::unix::fs::symlink(&referent, &located)
                    .expect("the corpus' file is a link out of the corpus");
            } else {
                fs::write(&located, &body).expect("the corpus' own file");
            }
            let alias = dir.join("alias");
            std::os::unix::fs::symlink(&corpus, &alias).expect("the alias stands for the corpus");
            Self {
                dir,
                corpus,
                alias,
                module,
            }
        }

        fn roots(&self, first: RootSpelling) -> Vec<String> {
            let corpus = self.corpus.to_string_lossy().into_owned();
            let alias = self.alias.to_string_lossy().into_owned();
            match first {
                RootSpelling::CorpusFirst => vec![corpus, alias],
                RootSpelling::AliasFirst => vec![alias, corpus],
                RootSpelling::CorpusAlone => vec![corpus],
                RootSpelling::AliasAlone => vec![alias],
            }
        }

        fn admitted_at(&self, roots: &[String]) -> Result<Option<String>, String> {
            let session = DemandAcquisition::for_entry(roots, CustomRootDuplicate::Refuse)
                .map_err(|cause| format!("these roots must admit a run: {roots:?}: {cause}"))?;
            session
                .read(&self.module)
                .map(|held| held.map(|src| src.path.clone()))
                .map_err(|cause| format!("reading {} through {roots:?}: {cause}", self.module))
        }
    }

    impl Drop for CustomCorpus {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    #[derive(Debug, Clone, Copy)]
    enum RootSpelling {
        CorpusFirst,
        AliasFirst,
        CorpusAlone,
        AliasAlone,
    }

    #[test]
    fn one_custom_corpus_reached_through_a_root_spelled_as_a_link_admits_its_module_once() {
        let corpus = CustomCorpus::create("linkroot", false);
        let expected = format!("corpus/{}.dag", corpus.module);
        let expected_alias = format!("alias/{}.dag", corpus.module);
        for first in [
            RootSpelling::CorpusAlone,
            RootSpelling::AliasAlone,
            RootSpelling::CorpusFirst,
            RootSpelling::AliasFirst,
        ] {
            let roots = corpus.roots(first);
            let held = corpus
                .admitted_at(&roots)
                .unwrap_or_else(|cause| panic!("{first:?} {roots:?}: {cause}"));
            let path = held.unwrap_or_else(|| {
                panic!(
                    "{first:?} {roots:?}: the run's own acquisition suppressed the module it walks, so the \
                     root consumed the identity of a directory without admitting anything behind it"
                )
            });
            assert!(
                path.ends_with(&expected) || path.ends_with(&expected_alias),
                "{first:?}: the module was accounted at {path}, which is neither the corpus' located path \
                 nor the alias' -- the bytes' directory answered for location"
            );
            assert!(
                !path.contains("outside/"),
                "{first:?}: the module was accounted under the directory no root names, so the referent \
                 supplied the admission: {path}"
            );
        }
    }

    fn one_linked_custom_file_in_one_order(first: RootSpelling, expect_suffix: &str) {
        let corpus = CustomCorpus::create("linkedfile", true);
        let roots = corpus.roots(first);
        let held = corpus
            .admitted_at(&roots)
            .unwrap_or_else(|cause| panic!("{first:?} {roots:?}: {cause}"));
        let path = held.unwrap_or_else(|| {
            panic!(
                "{first:?} {roots:?}: the run refused to admit a module whose own file lies at a located \
                 path under the root it was given -- a file's being a link is not a reason to refuse it, \
                 and the located path is what containment asks"
            )
        });
        assert!(
            path.ends_with(expect_suffix),
            "{first:?}: the module was accounted at {path}, not at the located path {expect_suffix} of the \
             root the run walked first"
        );
        assert!(
            !path.contains("outside/"),
            "{first:?}: the module was accounted under the directory no root names, so the referent \
             supplied the admission: {path}"
        );
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse)
            .unwrap_or_else(|cause| panic!("the same roots admit a run twice: {cause}"));
        let again = session
            .read(&corpus.module)
            .unwrap_or_else(|cause| panic!("the module reads cleanly the second time too: {cause}"))
            .unwrap_or_else(|| panic!("the module is held on the second ask as well as the first"));
        assert_eq!(
            again.content.lines().next().expect("a module line").trim(),
            format!("module {}", corpus.module),
            "the acquired bytes are the module's own, unchanged by the link it was read through"
        );
    }

    #[test]
    fn a_custom_file_that_is_a_symlink_outside_its_corpus_is_admitted_with_the_corpus_root_first() {
        let module = format!("cust_probe_linkedfile_{}.m", std::process::id());
        one_linked_custom_file_in_one_order(
            RootSpelling::CorpusFirst,
            &format!("corpus/{module}.dag"),
        );
    }

    #[test]
    fn a_custom_file_that_is_a_symlink_outside_its_corpus_is_admitted_with_the_alias_root_first() {
        let module = format!("cust_probe_linkedfile_{}.m", std::process::id());
        one_linked_custom_file_in_one_order(
            RootSpelling::AliasFirst,
            &format!("alias/{module}.dag"),
        );
    }

    #[test]
    fn the_stored_program_scope_keys_each_root_by_its_directory_and_the_name_it_was_given() {
        use crate::cli_run::resolved_program_store::program_scope;
        let ws = crate::cli_run::process_workspace_root();
        let dir = ws.join("target").join(format!(
            "gunbc-demand-acquire-scope-{}-{}",
            std::process::id(),
            FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        let first = dir.join("first");
        let second = dir.join("second");
        let alias = dir.join("alias");
        let store = dir.join("store");
        fs::create_dir_all(&first).expect("the first corpus");
        fs::create_dir_all(&second).expect("the second corpus");
        fs::create_dir_all(&store).expect("the store directory");
        struct ScopeFixtures {
            dir: PathBuf,
        }
        impl Drop for ScopeFixtures {
            fn drop(&mut self) {
                let _ = fs::remove_dir_all(&self.dir);
            }
        }
        let _fixtures = ScopeFixtures { dir: dir.clone() };
        let scope_under = |roots: &[String]| {
            program_scope(
                "v1-compiler",
                &store,
                &ws,
                roots,
                "entry-admission",
                "test.fixture.scope_entry.dag",
                &[],
            )
            .unwrap_or_else(|cause| panic!("a store outside every root must be admitted: {cause}"))
        };
        std::os::unix::fs::symlink(&first, &alias).expect("the alias points at the first corpus");
        let alias_root = alias.to_string_lossy().into_owned();
        let first_as_alias = scope_under(&[alias_root.clone()]);
        let first_by_name = scope_under(&[first.to_string_lossy().into_owned()]);
        assert_ne!(
            first_as_alias.scope, first_by_name.scope,
            "the result depends on the spelling the walk followed, so one directory spoken two ways is \
             two keys; each still keys its own answer, and a run that repeats its own argv repeats its \
             key"
        );
        assert_eq!(
            first_as_alias.scope,
            scope_under(&[alias_root.clone()]).scope,
            "the same argv must key the same scope, or a reuse could never be reached at all"
        );
        fs::remove_file(&alias).expect("remove the alias before retargeting it");
        std::os::unix::fs::symlink(&second, &alias).expect("the alias points at the second corpus");
        let second_by_alias = scope_under(&[alias_root.clone()]);
        let second_by_name = scope_under(&[second.to_string_lossy().into_owned()]);
        assert_ne!(
            second_by_alias.scope, second_by_name.scope,
            "an alias standing for the second corpus and the second corpus named directly are two names, \
             so two keys, even though they key one directory"
        );
        assert_eq!(
            second_by_alias.scope,
            scope_under(&[alias_root.clone()]).scope,
            "the retargeted alias repeated is the same argv and must key the same scope"
        );
        assert_ne!(
            first_as_alias.scope, second_by_alias.scope,
            "an alias retargeted from one corpus to another is a different admission, and reusing the \
             first corpus's stored program hands back providers the second never admitted"
        );
        let planted = second.join("store");
        fs::create_dir_all(&planted).expect("the planted store");
        let refusal = program_scope(
            "v1-compiler",
            &planted,
            &ws,
            &[alias_root],
            "entry-admission",
            "test.fixture.scope_entry.dag",
            &[],
        )
        .err()
        .expect("a store inside the corpus a root's alias stands for is inside that root");
        assert!(
            refusal.contains("lies inside the source root"),
            "the refusal is the store-inside-a-root one, got: {refusal}"
        );
    }

    struct RosterCorpus {
        dir: PathBuf,
    }

    impl RosterCorpus {
        fn create(_stem: &str) -> Self {
            let dir = fixture_dir();
            let row_rel = crate::cli_run::derived_row_roster::GUNBC_RUNG_DROP.row_dir_rel;
            let row_dir = dir.join(super::LAYOUT_DEFAULT_TREE_DIRECTORY).join(row_rel);
            fs::create_dir_all(&row_dir).expect("a row directory under the custom root");
            let ledger = repo_root().join("dag").join(row_rel);
            let mut entries: Vec<PathBuf> = fs::read_dir(&ledger)
                .expect("the ledger's row directory")
                .filter_map(|e| e.ok())
                .map(|e| e.path())
                .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("dag"))
                .collect();
            entries.sort();
            let mut copied = 0;
            for entry in entries {
                if copied == 2 {
                    break;
                }
                let dest = row_dir.join(entry.file_name().expect("a row file name"));
                fs::copy(&entry, &dest)
                    .expect("a row file copied into the custom root's row directory");
                copied += 1;
            }
            assert_eq!(
                copied, 2,
                "two real rows of the ledger were copied into the fixture"
            );
            Self { dir }
        }

        fn root(&self) -> String {
            self.dir.to_string_lossy().into_owned()
        }
    }

    impl Drop for RosterCorpus {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    #[test]
    fn a_derived_roster_row_directory_behind_a_link_is_not_located_through_its_parent() {
        let row_rel = crate::cli_run::derived_row_roster::GUNBC_RUNG_DROP.row_dir_rel;
        let name = crate::cli_run::derived_row_roster::GUNBC_RUNG_DROP.roster_module;
        let ws = fixture_dir();
        let escaped = fixture_dir();
        let ledger = repo_root().join("dag").join(row_rel);
        let mut entries: Vec<PathBuf> = fs::read_dir(&ledger)
            .expect("the ledger's row directory")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|p| p.extension().and_then(|e| e.to_str()) == Some("dag"))
            .collect();
        entries.sort();
        for entry in entries.iter().take(2) {
            fs::copy(
                entry,
                escaped.join(entry.file_name().expect("a row file name")),
            )
            .expect("a row file copied into the escaped directory");
        }
        let row_dir = ws.join("dag").join(row_rel);
        fs::create_dir_all(row_dir.parent().expect("the tree above the row directory"))
            .expect("the tree above the row directory");
        std::os::unix::fs::symlink(&escaped, &row_dir)
            .expect("the row directory itself is a link out of the tree");
        let inside = ws.join("dag").to_string_lossy().into_owned();
        let refused = super::read_derived_roster_module_under(&ws, name, |candidate| {
            super::under_source_roots(&[inside.clone()], candidate)
        })
        .expect("asking for a roster whose row directory is a link is not an error");
        assert!(
            refused.is_none(),
            "the row directory the roster's bytes sit in resolves outside the only selected root, \
             so the layout must refuse the roster"
        );
        let escaped_root = escaped.to_string_lossy().into_owned();
        let admitted = super::read_derived_roster_module_under(&ws, name, |candidate| {
            super::under_source_roots(&[inside.clone(), escaped_root.clone()], candidate)
        })
        .expect("a run whose roots name the escaped directory is admitted")
        .expect("a root naming the directory the roster's bytes sit in acquires the roster");
        assert!(
            admitted.path.ends_with("roster.dag"),
            "the roster is accounted at its reserved identity, got {}",
            admitted.path
        );
        let _ = fs::remove_dir_all(&ws);
        let _ = fs::remove_dir_all(&escaped);
    }

    #[test]
    fn repeating_a_custom_root_does_not_duplicate_its_derived_roster() {
        let corpus = RosterCorpus::create("rosterdup");
        let cust = corpus.root();
        let census = super::custom_root_module_census_under(
            &[cust.clone(), cust],
            CustomRootDuplicate::Refuse,
        )
        .expect(
            "one custom root given twice is one census: the roster it contributes is one module, \
                     and repeating the root is not a second declaration of it",
        );
        assert!(
            census.contains_key(crate::cli_run::derived_row_roster::GUNBC_RUNG_DROP.roster_module),
            "the census carries the derived roster the custom root's row directory contributes"
        );
    }

    #[test]
    fn a_custom_corpus_and_its_alias_admit_their_roster_in_either_root_order() {
        let corpus = RosterCorpus::create("rosteralias");
        let alias = FixtureLink {
            link: fixture_sibling_link(&corpus.dir, "alias"),
        };
        let cust = corpus.root();
        let alias_root = alias.link.to_string_lossy().into_owned();
        for roots in [
            vec![cust.clone(), alias_root.clone()],
            vec![alias_root.clone(), cust.clone()],
        ] {
            let census =
                super::custom_root_module_census_under(&roots, CustomRootDuplicate::Refuse)
                    .unwrap_or_else(|cause| {
                        panic!(
                    "{roots:?}: one directory standing under two names contributes one roster, \
                             not a duplicate: {cause}"
                )
                    });
            assert!(
                census.contains_key(
                    crate::cli_run::derived_row_roster::GUNBC_RUNG_DROP.roster_module
                ),
                "{roots:?}: the roster contributed through either spelling is the same module"
            );
        }
    }

    struct GovernedPackage {
        dir: PathBuf,
        module: String,
    }

    impl GovernedPackage {
        fn create_unique(stem: &str) -> Self {
            let parent = repo_root().join("dag/test/claim");
            for _ in 0..64 {
                let name = format!(
                    "{stem}_{}_{}",
                    std::process::id(),
                    FIXTURE.fetch_add(1, Ordering::Relaxed)
                );
                let dir = parent.join(&name);
                match fs::create_dir(&dir) {
                    Ok(()) => {
                        return GovernedPackage {
                            dir,
                            module: format!("test.claim.{name}"),
                        }
                    }
                    Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(e) => panic!("fixture package {}: {e}", dir.display()),
                }
            }
            panic!(
                "no unclaimed fixture package name under {}",
                parent.display()
            )
        }

        fn rel(&self) -> String {
            format!("dag/{}", self.module.replace('.', "/"))
        }
    }

    impl Drop for GovernedPackage {
        fn drop(&mut self) {
            let _ = fs::remove_dir_all(&self.dir);
        }
    }

    fn beneath(module: &str) -> crate::cli_run::ClaimSelectionScope {
        crate::cli_run::ClaimSelectionScope {
            module_segments: module.split('.').map(str::to_string).collect(),
            beneath: true,
        }
    }

    fn governed_roots() -> Vec<String> {
        std::env::set_current_dir(repo_root()).expect("enter workspace");
        LAYOUT_GOVERNED_ROOTS
            .iter()
            .map(|directory| (*directory).to_string())
            .collect()
    }

    #[test]
    fn a_file_declaring_a_derived_roster_name_off_its_layout_path_refuses() {
        let roots = governed_roots();
        let package = GovernedPackage::create_unique("zz_stray_roster");
        fs::write(
            package.dir.join("stray.dag"),
            "module gunbc.layout_namespace_row.roster\n",
        )
        .expect("stray source");
        let refused = match DemandAcquisition::for_claims(&roots)
            .unwrap()
            .select(&[beneath(&package.module)], &|_| true)
        {
            Ok(selected) => panic!(
                "a stray roster declaration must refuse, not be acquired: {:?}",
                selected
                    .iter()
                    .map(|(m, s)| (m, &s.path))
                    .collect::<Vec<_>>()
            ),
            Err(refused) => refused,
        };
        assert!(refused.contains("cause=ModuleOffLayoutPath"), "{refused}");
        assert!(
            refused.contains("module=gunbc.layout_namespace_row.roster"),
            "{refused}"
        );
        assert!(
            refused.contains(&format!("path={}/stray.dag", package.rel())),
            "{refused}"
        );
    }

    #[test]
    fn the_derived_roster_is_acquired_beneath_its_row_directory() {
        let roots = governed_roots();
        let roster = crate::cli_run::derived_row_roster::GUNBC_LAYOUT_NAMESPACE_ROW.roster_module;
        let selected = DemandAcquisition::for_claims(&roots)
            .unwrap()
            .select(
                &[beneath(
                    crate::cli_run::derived_row_roster::GUNBC_LAYOUT_NAMESPACE_ROW.row_module,
                )],
                &|_| true,
            )
            .expect("the row directory's walk admits the derived roster");
        let walked = selected
            .iter()
            .find(|(module, _)| module == roster)
            .map(|(_, source)| source.clone())
            .expect("the derived roster is acquired");
        let v2_only = &["src/v2".to_string()];
        assert!(
            DemandAcquisition::for_entry(v2_only, CustomRootDuplicate::Refuse)
                .unwrap()
                .read(roster)
                .unwrap()
                .is_none()
        );
        let exact = read_derived_roster_module(&roots, roster)
            .expect("exact read")
            .expect("the roster exists");
        assert_eq!(walked.path, exact.path);
        assert_eq!(walked.content, exact.content);
        assert!(selected.len() > 1, "the row files are acquired beside it");
    }

    fn repo_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("repo root")
    }

    fn fixture_dir() -> PathBuf {
        fixture_dir_under(&repo_root())
    }

    fn exclusive_dir_under(root: &Path, label: &str) -> PathBuf {
        let parent = root.join("target");
        fs::create_dir_all(&parent).expect("fixture parent");
        for _ in 0..64 {
            let dir = parent.join(format!(
                "gunbc-demand-acquire-{}-{}-{}",
                label,
                std::process::id(),
                FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&dir) {
                Ok(()) => return dir,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("fixture directory: {e}"),
            }
        }
        panic!("no exclusive fixture directory in 64 attempts");
    }

    fn fixture_dir_under(root: &Path) -> PathBuf {
        let parent = root.join("target");
        fs::create_dir_all(&parent).expect("fixture parent");
        for _ in 0..64 {
            let dir = parent.join(format!(
                "gunbc-demand-acquire-{}-{}",
                std::process::id(),
                FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            match fs::create_dir(&dir) {
                Ok(()) => return dir,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("fixture dir {}: {e}", dir.display()),
            }
        }
        panic!("no unclaimed fixture directory under {}", parent.display());
    }

    fn fixture_sibling_link(target: &Path, tag: &str) -> PathBuf {
        let parent = target.parent().expect("a fixture parent");
        let base = target
            .file_name()
            .expect("a fixture name")
            .to_string_lossy();
        for _ in 0..64 {
            let link = parent.join(format!(
                "{base}-{tag}-{}",
                FIXTURE.fetch_add(1, Ordering::Relaxed)
            ));
            match std::os::unix::fs::symlink(target, &link) {
                Ok(()) => return link,
                Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => continue,
                Err(e) => panic!("fixture alias {}: {e}", link.display()),
            }
        }
        panic!("no unclaimed fixture alias beside {}", parent.display());
    }

    struct FixtureLink {
        link: PathBuf,
    }

    impl Drop for FixtureLink {
        fn drop(&mut self) {
            let _ = fs::remove_file(&self.link);
        }
    }

    #[test]
    fn scoped_generated_call_realizes_its_provider_in_either_closure() {
        use crate::v1_std_core::authored_name_at;

        let dir = fixture_dir();
        let roots = [
            repo_root().join("dag"),
            repo_root().join("src/v2"),
            dir.clone(),
        ]
        .map(|path| path.to_string_lossy().into_owned());
        // Import this module in both arms so its same-named function is present but uncalled.
        fs::write(dir.join("other.dag"), "module test.fixture.provider_other\nfn marker() -> Bool { true }\nfn unicode_scalar_unfold() -> Int { \"wrong\" }\n").unwrap();
        for (stem, imported) in [
            ("generated_only", ""),
            (
                "already_present",
                "import std.coercion { realization_refusal_label }\n",
            ),
        ] {
            fs::write(dir.join(format!("{stem}.dag")), format!("module test.fixture.{stem}\nimport v2.std.text {{ string_is_empty }}\nimport test.fixture.provider_other {{ marker }}\n{imported}fn take(t: v2.std.text.String) -> Int {{ 0 }}\nfn host_into(s: String) -> Int {{ take(t: s) }}\n")).unwrap();
        }
        let acquisition =
            DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for (stem, initially_present) in [("generated_only", false), ("already_present", true)] {
            let (module, source) =
                super::read_entry(dir.join(format!("{stem}.dag")).to_str().unwrap()).unwrap();
            let initial = acquisition
                .build_demand_acquired_index(&module, &source, &[])
                .unwrap();
            let closure =
                super::super::entry_resolve::provider_closure_of(&initial, &module).unwrap();
            assert_eq!(
                closure
                    .iter()
                    .any(|s| s.path.ends_with("dag/std/coercion.dag")),
                initially_present
            );
            let result = acquisition
                .resolve(&module, &source, &["host_into"])
                .unwrap_or_else(|e| panic!("{stem}: {}", e.message()));
            for (owner, inferred) in [
                ("std.coercion", true),
                ("test.fixture.provider_other", false),
            ] {
                let typed = result
                    .graph
                    .modules
                    .iter()
                    .find(|m| m.type_env.module_path == owner)
                    .expect("both modules in settled graph");
                let has_body = typed.items.iter().any(|item| {
                    authored_name_at(result.source_indices.clone(), item.clone())
                        == "unicode_scalar_unfold"
                        && item.body.is_some()
                });
                assert_eq!(has_body, inferred, "{stem}: {owner}.unicode_scalar_unfold");
            }
        }
        // The homonym cannot stand in for a missing or invalid declaration in the true owner.
        let mut overlay_first = roots;
        overlay_first.rotate_right(1);
        let (module, source) =
            super::read_entry(dir.join("generated_only.dag").to_str().unwrap()).unwrap();
        for (declaration, cause) in [
            (
                "fn unrelated() -> Int { 1 }",
                "its module does not declare it",
            ),
            (
                "fn unicode_scalar_unfold(s: String) -> Int { \"wrong\" }",
                "its declaration was refused",
            ),
        ] {
            fs::write(
                dir.join("override.dag"),
                format!("module std.coercion\n{declaration}\n"),
            )
            .unwrap();
            let overlay =
                DemandAcquisition::for_entry(&overlay_first, CustomRootDuplicate::FirstRootWins)
                    .unwrap();
            let refusal = match overlay.resolve(&module, &source, &["host_into"]) {
                Ok(_) => panic!("expected provider refusal: {cause}"),
                Err(refusal) => refusal,
            };
            assert!(refusal.message().contains(cause), "{}", refusal.message());
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn unparseable_module_outside_the_closure_does_not_change_resolve() {
        let dir = fixture_dir();
        let entry = dir.join("entry.dag");
        fs::write(
            &entry,
            "module test.fixtures.demand_acquire_control\nfn main() -> Bool { true }\n",
        )
        .unwrap();
        let roots = [dir.to_string_lossy().into_owned()];
        let entry_s = entry.to_string_lossy().into_owned();
        let without = resolve_entry_graph_demand_acquired(&roots, &entry_s);
        fs::write(dir.join("garbage.dag"), "this is not a module ((((").unwrap();
        let with = resolve_entry_graph_demand_acquired(&roots, &entry_s);
        let _ = fs::remove_dir_all(&dir);
        assert!(without.is_ok(), "{without:?}");
        assert_eq!(
            without.is_ok(),
            with.is_ok(),
            "an unparseable sibling outside the layout closure must not change resolve: without={without:?} with={with:?}"
        );
    }

    fn write_identity_fixture(dir: &PathBuf) -> (String, String) {
        fs::write(
            dir.join("imported.dag"),
            "module test.scoped_identity.imported\n\nfn imported_claim() -> Bool { true }\n",
        )
        .unwrap();
        let entry = dir.join("entry.dag");
        fs::write(
            &entry,
            "module test.scoped_identity.entry\n\nimport test.scoped_identity.imported { imported_claim }\n",
        )
        .unwrap();
        (
            dir.to_string_lossy().into_owned(),
            entry.to_string_lossy().into_owned(),
        )
    }

    fn acquired_module_names(g: &crate::v1_compiler_compile::ResolvedGraph) -> Vec<String> {
        let mut names: Vec<String> = g
            .modules
            .iter()
            .map(|m| m.type_env.module_path.clone())
            .collect();
        names.sort();
        names
    }

    /// Custom `--source-root` files are not at `dag/<a>/<b>.dag`. Acquisition must
    /// still bind `import test.scoped_identity.imported` to `imported.dag` in the
    /// same temp tree (`scoped_declaration_identity_follows_the_selected_function_node`).
    #[test]
    fn custom_source_root_acquires_an_imported_sibling() {
        let dir = fixture_dir();
        let (root, entry) = write_identity_fixture(&dir);
        let roots = [root];
        let outcome = resolve_entry_graph_demand_acquired(&roots, &entry);
        let names = match &outcome {
            Ok((g, _)) => acquired_module_names(g),
            Err(e) => {
                let _ = fs::remove_dir_all(&dir);
                panic!("demand acquire of custom-root import: {e}");
            }
        };
        let _ = fs::remove_dir_all(&dir);
        assert!(
            names.iter().any(|n| n == "test.scoped_identity.imported"),
            "imported sibling must be in the acquired graph: {names:?}"
        );
    }

    /// Demand-acquire and the tree walk of the *same* custom root (not `dag`/`src/v2`)
    /// both bind the imported module. Walking the custom root is the preserved
    /// `--source-root` semantics; it is not a walk of the repo trees.
    #[test]
    fn custom_source_root_demand_and_tree_arms_acquire_the_imported_module() {
        let dir = fixture_dir();
        let (root, entry) = write_identity_fixture(&dir);
        let roots = [root];
        let demand = resolve_entry_graph_demand_acquired(&roots, &entry);
        let tree = crate::cli_run::resolve_entry_graph(&roots, &entry);
        let demand_names = match &demand {
            Ok((g, _)) => acquired_module_names(g),
            Err(e) => {
                let _ = fs::remove_dir_all(&dir);
                panic!("demand arm: {e}");
            }
        };
        let tree_names = match &tree {
            Ok((g, _)) => acquired_module_names(g),
            Err(e) => {
                let _ = fs::remove_dir_all(&dir);
                panic!("tree arm: {e}");
            }
        };
        let _ = fs::remove_dir_all(&dir);
        assert!(
            demand_names
                .iter()
                .any(|n| n == "test.scoped_identity.imported"),
            "demand arm missing imported: {demand_names:?}"
        );
        assert!(
            tree_names
                .iter()
                .any(|n| n == "test.scoped_identity.imported"),
            "tree arm missing imported: {tree_names:?}"
        );
    }

    #[test]
    fn bare_type_binds_to_an_ancestor_and_refuses_an_off_chain_declarer() {
        for (declarer, binds) in [("fx.a", true), ("fx.other", false)] {
            let dir = fixture_dir();
            fs::write(
                dir.join("declarer.dag"),
                format!("module {declarer}\n\ntype AncestorRecord {{ value: Int }}\n"),
            )
            .unwrap();
            let entry = dir.join("entry.dag");
            fs::write(
                &entry,
                "module fx.a.b\n\nfn read_value(input: AncestorRecord) -> Int { input.value }\n",
            )
            .unwrap();
            let roots = [dir.to_string_lossy().into_owned()];
            let entry = entry.to_string_lossy().into_owned();
            for (arm, resolve) in [
                (
                    "tree",
                    crate::cli_run::resolve_entry_graph as fn(&[String], &str) -> _,
                ),
                ("demand", resolve_entry_graph_demand_acquired),
            ] {
                let answer = std::thread::scope(|scope| {
                    scope
                        .spawn(|| resolve(&roots, &entry).map(|_| ()))
                        .join()
                        .unwrap()
                });
                eprintln!("{arm} fx.a.b with {declarer}: {answer:?}");
                if binds {
                    answer.unwrap_or_else(|err| panic!("{arm}: {err}"));
                } else {
                    let refusal = answer.expect_err("off-chain declarer is outside binding scope");
                    assert!(
                        refusal.contains("unresolved type 'AncestorRecord'"),
                        "{arm}: {refusal}"
                    );
                }
            }
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn acquired_graph_records_the_parsed_import_edge() {
        for whitespace in [" ", "\t"] {
            let dir = fixture_dir();
            let (root, entry) = write_identity_fixture(&dir);
            let text = fs::read_to_string(&entry)
                .unwrap()
                .replace("import ", &format!("import{whitespace}"));
            fs::write(&entry, text).unwrap();
            let roots = [root];
            let acquisition =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            let (module, source) = super::read_entry(&entry).unwrap();
            let index = acquisition
                .build_demand_acquired_index(&module, &source, &[])
                .unwrap();
            let source = &index.source_files["test.scoped_identity.entry"];
            let target = &index.source_files["test.scoped_identity.imported"];
            let path = super::workspace_relative_repo_path(&source.path);
            let target_path = super::workspace_relative_repo_path(&target.path);
            let edges = index.module_graph_facts.adjacency.get(&path);
            eprintln!("import separator {whitespace:?}: edge from {path} = {edges:?}");
            assert_eq!(
                edges,
                Some(&vec![target_path]),
                "import separator {whitespace:?}"
            );
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn a_bad_test_body_still_has_a_discoverable_head() {
        let acquisition = DemandAcquisition::for_entry(&[], CustomRootDuplicate::Refuse).unwrap();
        let source = Rc::new(v1_compiler_compile::SourceFile {
            path: "bad_body.dag".to_owned(),
            content: "module fx.bad_body\n\ntest fn observed() -> Bool { true + }\n".to_owned(),
        });
        assert!(acquisition
            .frontend
            .borrow_mut()
            .parse(&source)
            .tree()
            .is_err());
        let marked = acquisition.marked_decls(&source, &source.path).unwrap();
        assert_eq!(marked.len(), 1);
        assert_eq!(marked[0].name, "observed");
    }

    #[test]
    fn acquired_reference_rows_reuse_the_layout_parse() {
        let dir = fixture_dir();
        let (root, entry) = write_identity_fixture(&dir);
        let acquisition =
            DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        let (module, source) = super::read_entry(&entry).unwrap();
        let index = acquisition
            .build_demand_acquired_index(&module, &source, &[])
            .unwrap();
        let closure = crate::cli_run::entry_resolve::provider_closure_of(&index, &module).unwrap();
        let (readings, fresh_parses) =
            crate::cli_run::reference_reading_parse_control(&index).unwrap();
        fs::remove_dir_all(dir).unwrap();
        assert!(
            closure.len() >= 2 && readings >= 2,
            "the imported module must be read"
        );
        assert_eq!(fresh_parses, 0, "{readings} acquired reference rows");
    }

    #[test]
    fn acquired_claim_preserves_a_located_import_parse_refusal() {
        use crate::cli_run::EntryResolveRefusal;
        let dir = fixture_dir_under(&std::env::current_dir().unwrap());
        let (root, _) = write_identity_fixture(&dir);
        fs::write(
            dir.join("imported.dag"),
            "module test.scoped_identity.imported\n\nfn broken( {\n",
        )
        .unwrap();
        let acquisition = DemandAcquisition::for_claims(&[root]).unwrap();
        let selected = acquisition
            .select(&[], &|m| m == "test.scoped_identity.entry")
            .unwrap();
        let (module, source) = &selected[0];
        let outcome = acquisition.resolve(module, source, &[] as &[String]);
        fs::remove_dir_all(dir).unwrap();
        match outcome {
            Err(EntryResolveRefusal::ClosureDiagnostics { message }) => {
                eprintln!("import parse diagnostic: {message}");
                assert!(message.contains("imported.dag:3:"), "{message}");
            }
            Err(other) => panic!("expected a corpus parse diagnostic: {other:?}"),
            Ok(_) => panic!("the malformed import resolved"),
        }
    }

    fn diag_msgs(g: &crate::v1_compiler_compile::ResolvedGraph) -> Vec<String> {
        let mut v: Vec<String> = g
            .diagnostics
            .iter()
            .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
            .collect();
        v.sort();
        v
    }

    fn demand_entry_with_equality_census(
        roots: &[String],
        path: &str,
    ) -> Result<super::ResolvedEntry, String> {
        // The whole-tree resolver's typecheck_module requests the collection-key census.
        // Request it on this arm too so the control compares every diagnostic.
        let mut options = v1_compiler_compile::run_settle_compile_options(Rc::new(
            crate::v1_compiler_infer::DeclarationScope::EveryDeclaration,
        ));
        Rc::make_mut(&mut options).analyze_equality_key_census = true;
        let (sources, result) =
            demand_acquired_entry_resolved(roots, path, CustomRootDuplicate::Refuse, options)?;
        super::resolved_entry(sources, result).map_err(|refusal| refusal.message().to_owned())
    }

    fn function_result(
        graph: &crate::v1_compiler_compile::ResolvedGraph,
        si: std::rc::Rc<im::HashMap<String, std::rc::Rc<crate::v1_std_core::NewlineIndex>>>,
        function: &str,
    ) -> String {
        let ctx = crate::cli_run::make_eval_context(
            graph,
            si,
            crate::v1_interpreter::ExecutionMode::Hermetic,
        );
        match crate::v1_interpreter::evaluate_entry(&ctx, function, &[]) {
            Ok(_) => "ok".to_string(),
            Err(crate::v1_interpreter::InterpError::NoSuchFunction { name }) => {
                format!("NoSuchFunction:{name}")
            }
            Err(e) => format!("{e:?}"),
        }
    }

    /// Each resolve models a separate CLI invocation. Its thread owns the route flags and
    /// the shared index, including cached diagnostics from earlier entries.
    #[test]
    fn demand_matches_whole_tree_resolve_on_selected_entries() {
        let root = repo_root();
        let roots = ["dag".to_string(), "src/v2".to_string()];
        let entries = [
            "dag/gunbc/machine_intake/mtcollins1_boot_admission.dag",
            "dag/gunbc/machine_intake/mtcollins1_boot_run.dag",
            "dag/gunbc/machine_intake/mtcollins1_sol_notice.dag",
            "dag/std/optional.dag",
            "dag/std/syllogism.dag",
            "dag/extdeps/network/ipv4.dag",
            "dag/gunbc/source_layout.dag",
            "dag/gunbc/v1/v1_maintenance_standing.dag",
        ];
        let function = "__no_such_function__";
        let selected: Vec<&str> = match std::env::var("GUNBC_EQ_ENTRY") {
            Ok(raw) if !raw.is_empty() => {
                let wanted: Vec<&str> = raw
                    .split(',')
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .collect();
                entries
                    .iter()
                    .copied()
                    .filter(|e| {
                        wanted
                            .iter()
                            .any(|w| *e == *w || e.ends_with(w) || e.contains(w))
                    })
                    .collect()
            }
            _ => entries.to_vec(),
        };
        assert!(
            !selected.is_empty(),
            "GUNBC_EQ_ENTRY matched no probe entry"
        );
        let run_arm = |rel: &str, arm: &str| {
            std::thread::scope(|scope| {
                scope
                    .spawn(|| {
                        let entry = root.join(rel).to_string_lossy().into_owned();
                        let started = std::time::Instant::now();
                        let resolved = match arm {
                            "demand" => demand_entry_with_equality_census(&roots, &entry)
                                .map(|e| (e.graph, e.source_indices)),
                            "tree" => crate::cli_run::resolve_entry_graph(&roots, &entry),
                            _ => panic!("unknown equivalence arm: {arm}"),
                        };
                        let answer = resolved
                            .map(|(g, s)| (diag_msgs(&g), function_result(&g, s, function)));
                        eprintln!(
                            "eq_arm {arm} {rel} elapsed_s={:.3} {answer:?}",
                            started.elapsed().as_secs_f64()
                        );
                        answer
                    })
                    .join()
                    .unwrap()
            })
        };
        let single_arm = std::env::var("GUNBC_EQ_ARM").ok();
        for entry in selected {
            if let Some(arm) = &single_arm {
                let _ = run_arm(entry, arm);
            } else {
                assert_eq!(run_arm(entry, "demand"), run_arm(entry, "tree"), "{entry}");
            }
        }
    }

    /// The demand-acquired layout answer at its real read boundary, under the governed `dag` root:
    /// a readable module is Holds with the bytes read, an absent one is Lacks, and a file whose bytes
    /// are not UTF-8 is Unreadable -- never Lacks.
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn layout_provider_answer_keeps_unreadable_distinct_from_absent() {
        let ws = crate::cli_run::process_workspace_root();
        let roots = vec![ws.join("dag").to_string_lossy().to_string()];
        let custom = std::collections::HashMap::new();
        let name = format!("test.fixture.gp_layout_probe_{}", std::process::id());
        let file = ws.join(format!(
            "dag/test/fixture/gp_layout_probe_{}.dag",
            std::process::id()
        ));
        std::fs::write(
            &file,
            format!("module {name}\n\nfn probe() -> Int {{ 1 }}\n"),
        )
        .expect("probe file");
        let holds = matches!(super::read_layout_module(&roots, &custom, &name, super::CustomRootDuplicate::Refuse), Ok(Some(src)) if src.content.contains("fn probe"));
        std::fs::write(&file, [0xffu8, 0xfe, 0xfd]).expect("corrupt the probe");
        let unreadable =
            super::read_layout_module(&roots, &custom, &name, super::CustomRootDuplicate::Refuse)
                .is_err();
        let _ = std::fs::remove_file(&file);
        let lacks = matches!(
            super::read_layout_module(&roots, &custom, &name, super::CustomRootDuplicate::Refuse),
            Ok(None)
        );
        assert!(holds, "a readable module must be Holds with its bytes");
        assert!(
            unreadable,
            "an unreadable module must be Unreadable, not Lacks"
        );
        assert!(lacks, "an absent module must be Lacks");
    }

    /// A MODULE DECLARED IN TWO CUSTOM ROOTS: `gunbc run` (Refuse) refuses and names both files; an
    /// entry compile declaring primary precedence (FirstRootWins) keeps the FIRST root's file, as the
    /// whole-tree index did (review 90897). RED: drop the FirstRootWins arm and the second assertion
    /// fails with the duplicate refusal.
    #[test]
    fn a_module_in_two_custom_roots_refuses_on_run_and_keeps_the_first_root_under_precedence() {
        let first = fixture_dir();
        let second = fixture_dir();
        std::fs::write(
            first.join("m.dag"),
            "module dup_probe\n\nfn which() -> Int { 1 }\n",
        )
        .expect("first");
        std::fs::write(
            second.join("m.dag"),
            "module dup_probe\n\nfn which() -> Int { 2 }\n",
        )
        .expect("second");
        let roots = vec![
            first.to_string_lossy().to_string(),
            second.to_string_lossy().to_string(),
        ];
        let refused =
            super::custom_root_module_census_under(&roots, super::CustomRootDuplicate::Refuse);
        assert!(
            matches!(&refused, Err(cause) if cause.contains("module dup_probe is declared in both")),
            "run must refuse a module declared in two roots: {refused:?}"
        );
        let kept = super::custom_root_module_census_under(
            &roots,
            super::CustomRootDuplicate::FirstRootWins,
        )
        .expect("primary precedence admits the duplicate");
        assert!(
            kept.get("dup_probe")
                .is_some_and(|src| src.content.contains("{ 1 }")),
            "primary precedence keeps the first root's declaration"
        );
    }

    /// GOVERNED/CUSTOM DUPLICATE, BOTH ROOT ORDERS x BOTH POLICIES (operator finding 2): the module
    /// `test.fixture.gc_dup_<pid>` is declared under the governed `dag` root AND in a custom root.
    /// Whole-tree meaning: FirstRootWins keeps the first root's file; Refuse refuses either order.
    /// RED: the census-first read picked custom in all four cells.
    #[test]
    fn a_governed_custom_duplicate_obeys_root_order_and_policy() {
        let ws = crate::cli_run::process_workspace_root();
        let pid = std::process::id();
        let name = format!("test.fixture.gc_dup_{pid}");
        let gfile = ws.join(format!("dag/test/fixture/gc_dup_{pid}.dag"));
        std::fs::write(
            &gfile,
            format!("module {name}\n\nfn which() -> Int {{ 1 }}\n"),
        )
        .expect("gov");
        let dir = fixture_dir();
        std::fs::write(
            dir.join("c.dag"),
            format!("module {name}\n\nfn which() -> Int {{ 2 }}\n"),
        )
        .expect("custom");
        let dag = ws.join("dag").to_string_lossy().to_string();
        let cust = dir.to_string_lossy().to_string();
        let read = |roots: &Vec<String>, d| {
            let census = super::custom_root_module_census_under(roots, d).expect("census");
            super::read_layout_module(roots, &census, &name, d)
        };
        let gov_first = vec![dag.clone(), cust.clone()];
        let cust_first = vec![cust, dag];
        let which =
            |r: Result<Option<std::rc::Rc<crate::v1_compiler_compile::SourceFile>>, String>| {
                r.expect("admitted")
                    .expect("held")
                    .content
                    .contains("{ 1 }")
            };
        let outcome = (
            which(read(&gov_first, super::CustomRootDuplicate::FirstRootWins)),
            !which(read(&cust_first, super::CustomRootDuplicate::FirstRootWins)),
            read(&gov_first, super::CustomRootDuplicate::Refuse).err(),
            read(&cust_first, super::CustomRootDuplicate::Refuse).err(),
        );
        let _ = std::fs::remove_file(&gfile);
        let _ = std::fs::remove_dir_all(&dir);
        assert!(outcome.0, "[dag, custom] primary precedence: governed wins");
        assert!(outcome.1, "[custom, dag] primary precedence: custom wins");
        assert!(
            outcome
                .2
                .as_deref()
                .is_some_and(|c| c.contains("declared in both")),
            "[dag, custom] strict refuses: {:?}",
            outcome.2
        );
        assert!(
            outcome
                .3
                .as_deref()
                .is_some_and(|c| c.contains("declared in both")),
            "[custom, dag] strict refuses: {:?}",
            outcome.3
        );
    }

    /// The seeded rebuild under a custom source root uses the retained snapshot: the provider's file
    /// is corrupted after the layout answered Holds, and acquisition still succeeds with the bytes
    /// the answer read. A census taken inside the rebuild would read the corrupted file and refuse.
    #[test]
    fn seeded_rebuild_under_a_custom_root_uses_the_snapshot_and_reads_nothing_again() {
        let dir = fixture_dir();
        let roots = vec![dir.to_string_lossy().to_string()];
        let entry = dir.join("entry.dag");
        std::fs::write(&entry, "module probe_entry\n\nfn main() -> Int { 1 }\n").expect("entry");
        let provider = dir.join("provider.dag");
        std::fs::write(
            &provider,
            "module probe_provider\n\nfn route() -> Int { 2 }\n",
        )
        .expect("provider");
        let session = DemandAcquisition::new(
            &roots,
            CustomRootDuplicate::Refuse,
            CustomRootPopulation::Modules,
        )
        .expect("census");
        let provider_source = session
            .read("probe_provider")
            .expect("readable")
            .expect("present");
        let (module, source) = super::read_entry(&entry.to_string_lossy()).expect("entry");
        std::fs::write(&provider, [0xffu8, 0xfe, 0xfd]).expect("corrupt the provider");
        let rebuilt =
            session.build_demand_acquired_index(&module, &source, &["probe_provider".to_owned()]);
        let _ = std::fs::remove_dir_all(&dir);
        let index = rebuilt.expect("the seeded rebuild must not read the provider again");
        assert!(
            Rc::ptr_eq(&index.source_files["probe_provider"], &provider_source),
            "the rebuild must hold the snapshot's bytes"
        );
    }

    #[test]
    fn two_provider_steps_recheck_the_visible_names_and_match_a_fresh_compile() {
        use crate::cli_run::provider_acquire::tests::supplied;
        use crate::v1_compiler_artifact::RenderTarget;
        let dir = fixture_dir();
        for (module, body) in [
            ("probe", "type Cell { value: Int }\ndata late: Cell = Cell { value: 7 }\nfn pick() -> Int { late.value }"),
            ("first", "fn first_route() -> Int { 11 }"),
            ("late", "fn late_route() -> Int { 13 }\ndata value: Int = 29"),
        ] {
            fs::write(dir.join(format!("{module}.dag")), format!("module {module}\n{body}\n")).unwrap();
        }
        let roots = [dir.to_string_lossy().into_owned()];
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        let source = session.read("probe").unwrap().unwrap();
        let options = v1_compiler_compile::default_compile_pipeline_options();
        let mut rounds = Vec::new();
        // Inference currently generates one conversion provider. Supply two typed demands at its
        // result boundary and let the ordinary acquisition loop judge and satisfy each one.
        let (sources, settled) = session
            .settle_with(
                "probe",
                &source,
                &options,
                |_| {},
                |files, options| {
                    let names: Vec<_> = files
                        .iter()
                        .map(|f| super::extract_module_path(&f.content).unwrap())
                        .collect();
                    let resolved = session.frontend.borrow_mut().compile(files, options);
                    let demands = if names.iter().any(|n| n == "first") {
                        supplied("late", "late_route")
                    } else {
                        supplied("first", "first_route")
                    };
                    rounds.push(names);
                    Rc::new(v1_compiler_compile::ResolvedPipelineResult {
                        provider_demands: demands,
                        ..(*resolved).clone()
                    })
                },
            )
            .unwrap();
        assert_eq!(
            rounds,
            [
                ["probe"].as_slice(),
                &["probe", "first"],
                &["probe", "first", "late"]
            ]
        );
        let fresh =
            v1_compiler_compile::compile_to_resolved(Rc::new(sources.iter().cloned().collect()));
        assert_eq!(settled.diagnostics, fresh.diagnostics);
        for result in [&settled, &fresh] {
            let entry = super::resolved_entry(sources.clone(), (*result).clone()).unwrap();
            let ctx = crate::cli_run::make_eval_context(
                &entry.graph,
                entry.source_indices,
                crate::v1_interpreter::ExecutionMode::Hermetic,
            );
            let value = crate::v1_interpreter::evaluate_entry(&ctx, "pick", &[]).unwrap();
            assert_eq!(ctx.format_value(&value), "7");
        }
        let actual = v1_compiler_compile::emit_resolved_for_target(settled, RenderTarget::Rust);
        let expected = v1_compiler_compile::emit_resolved_for_target(fresh, RenderTarget::Rust);
        assert_eq!(actual.diagnostics, expected.diagnostics);
        assert!(!actual.files.is_empty());
        assert_eq!(actual.files, expected.files);
        fs::remove_dir_all(dir).unwrap();
    }

    /// CONTROL FOR THE COMPILE PROVIDER LOOP: `host_text_crossing_only` imports only
    /// `v2.std.text`, so its authored closure lacks the coercion route its text crossing demands;
    /// only the provider loop acquires it. RED: the unseeded authored closure (what the entry
    /// compile resolved over before it shared run's loop) is strictly smaller and lacks the route.
    #[test]
    fn an_entry_compile_acquires_the_generated_provider_a_crossing_demands() {
        let ws = crate::cli_run::process_workspace_root();
        let entry = ws
            .join("dag/test/fixture/host_text_crossing_only.dag")
            .to_string_lossy()
            .to_string();
        let roots = vec![
            ws.join("dag").to_string_lossy().to_string(),
            ws.join("src/v2").to_string_lossy().to_string(),
        ];
        let (acquired, resolved) = demand_acquired_entry_resolved(
            &roots,
            &entry,
            CustomRootDuplicate::FirstRootWins,
            v1_compiler_compile::default_compile_pipeline_options(),
        )
        .expect("the loop settles");
        // The returned resolution IS the compile of the returned ordered closure: emission starts
        // from it with no second resolve, so its module set is exactly the closure's.
        let graph = resolved
            .graph
            .clone()
            .expect("the settled closure resolves");
        assert_eq!(graph.modules.len(), acquired.len());
        let session = DemandAcquisition::new(
            &roots,
            CustomRootDuplicate::FirstRootWins,
            CustomRootPopulation::Modules,
        )
        .expect("census");
        let (module, source) = super::read_entry(&entry).expect("entry");
        let unseeded_index = session
            .build_demand_acquired_index(&module, &source, &[])
            .expect("index");
        let unseeded = crate::cli_run::entry_resolve::load_sources_for_entry_with_pool(
            &unseeded_index,
            &entry,
        )
        .expect("authored closure");
        let has_route = |v: &[Rc<v1_compiler_compile::SourceFile>]| {
            v.iter().any(|s| s.path == "dag/std/coercion.dag")
        };
        assert!(
            !has_route(&unseeded),
            "authored closure must lack the route"
        );
        assert!(has_route(&acquired), "the provider loop must acquire it");
        assert!(acquired.len() > unseeded.len());
    }

    const QUALIFIED_PROVIDER: &str = "module qp.lib\n\ntype Color\n  = Red\n  | Green\n\ntype Pair = Pair { left: Int, right: Int }\n\ntype Config = Config { enabled: Bool }\n\ndata base: Int = 3\n\ndata config: Config = Config { enabled: true }\n\ntype Row = Row { lib: Int }\n\ndata rows: List<Row> = [Row { lib: 5 }]\n\nfn twice(x: Int) -> Int { x + x }\n";

    fn qualified_fixture(entry_module: &str, entry_body: &str) -> (PathBuf, String, String) {
        let dir = fixture_dir();
        fs::create_dir_all(dir.join("qp")).expect("fixture qp dir");
        fs::write(dir.join("qp/lib.dag"), QUALIFIED_PROVIDER).expect("provider");
        let entry = dir.join(format!("qp/{entry_module}.dag"));
        fs::write(&entry, format!("module qp.{entry_module}\n\n{entry_body}")).expect("entry");
        let root = dir.to_string_lossy().into_owned();
        let entry = entry.to_string_lossy().into_owned();
        (dir, root, entry)
    }

    fn main_value(
        graph: &crate::v1_compiler_compile::ResolvedGraph,
        si: std::rc::Rc<im::HashMap<String, std::rc::Rc<crate::v1_std_core::NewlineIndex>>>,
    ) -> String {
        let ctx = crate::cli_run::make_eval_context(
            graph,
            si,
            crate::v1_interpreter::ExecutionMode::Hermetic,
        );
        let value = match crate::v1_interpreter::evaluate_entry(&ctx, "main", &[]) {
            Ok(v) => format!("{v:?}"),
            Err(e) => format!("{e:?}"),
        };
        std::mem::forget(ctx);
        value
    }

    fn qualified_outcome(roots: &[String], entry: &str) -> (Vec<String>, Vec<String>, String) {
        match resolve_entry_graph_demand_acquired(roots, entry) {
            Ok((g, s)) => {
                let names = acquired_module_names(&g);
                let diags: Vec<String> = g
                    .diagnostics
                    .iter()
                    .filter(|d| {
                        crate::v1_std_core::is_interpreter_blocking_diagnostic(d.diagnostic.clone())
                    })
                    .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
                    .collect();
                let value = if diags.is_empty() {
                    main_value(&g, s)
                } else {
                    "not evaluated".to_string()
                };
                (names, diags, value)
            }
            Err(e) => (Vec::new(), vec![e], "not resolved".to_string()),
        }
    }

    #[test]
    fn a_qualified_reference_acquires_its_module_from_every_position() {
        let rows = [
            ("call_and_value", "fn main() -> Bool { qp.lib.twice(x: qp.lib.base) == 6 }\n"),
            ("call_only", "fn main() -> Bool { qp.lib.twice(x: 3) == 6 }\n"),
            (
                "type_and_constructor",
                "fn pick(c: qp.lib.Color) -> Int { 1 }\n\nfn main() -> Bool { qp.type_and_constructor.pick(c: qp.lib.Color.Red) == 1 }\n",
            ),
            (
                "pattern",
                "fn main() -> Bool {\n  match qp.lib.Color.Green {\n    qp.lib.Color.Red => false\n    qp.lib.Color.Green => true\n  }\n}\n",
            ),
            (
                "record",
                "fn main() -> Bool {\n  let p = qp.lib.Pair { left: 1, right: 2 }\n  p.left + p.right == 3\n}\n",
            ),
            ("field_of_value", "fn main() -> Bool { qp.lib.config.enabled }\n"),
        ];
        for (module, body) in rows {
            let (dir, root, entry) = qualified_fixture(module, body);
            let (names, diags, value) = qualified_outcome(&[root], &entry);
            let _ = fs::remove_dir_all(&dir);
            assert!(
                names.iter().any(|n| n == "qp.lib"),
                "{module}: qp.lib must be acquired from its qualified reference: {names:?} {diags:?}"
            );
            assert!(diags.is_empty(), "{module}: {diags:?}");
            assert_eq!(value, "Bool(true)", "{module}");
        }
    }

    #[test]
    fn a_projection_off_a_binder_acquires_no_same_named_module() {
        let (dir, root, entry) = qualified_fixture(
            "projection",
            "type Wrap = Wrap { lib: Int }\n\nfn read(qp: qp.projection.Wrap) -> Int { qp.lib }\n\nfn main() -> Bool { qp.projection.read(qp: qp.projection.Wrap { lib: 4 }) == 4 }\n",
        );
        let (names, diags, value) = qualified_outcome(&[root], &entry);
        let _ = fs::remove_dir_all(&dir);
        assert!(
            !names.iter().any(|n| n == "qp.lib"),
            "a projection off the parameter `qp` read the module qp.lib: {names:?}"
        );
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(value, "Bool(true)");
    }

    #[test]
    fn a_type_parameter_of_a_sibling_declaration_does_not_hide_a_qualified_root() {
        let (dir, root, entry) = qualified_fixture(
            "sibling_type_parameter",
            "type Box<qp> = Box { item: qp }\n\nfn main() -> Bool { qp.lib.twice(x: 3) == 6 }\n",
        );
        let (names, diags, value) = qualified_outcome(&[root], &entry);
        let _ = fs::remove_dir_all(&dir);
        assert!(
            names.iter().any(|n| n == "qp.lib"),
            "a type parameter named qp in a sibling declaration hid qp.lib: {names:?} {diags:?}"
        );
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(value, "Bool(true)");
    }

    #[test]
    fn a_qualified_path_naming_no_declaration_refuses_naming_the_path() {
        let rows = [
            (
                "absent_module_call",
                "fn main() -> Bool { qp.nomod.twice(x: 3) == 6 }\n",
                "unresolved qualified reference 'qp.nomod.twice'",
            ),
            (
                "absent_module_value",
                "fn main() -> Bool { qp.nomod.base == 3 }\n",
                "unresolved qualified reference 'qp.nomod.base'",
            ),
            (
                "absent_member_value",
                "fn main() -> Bool { qp.lib.nosuch == 3 }\n",
                "unresolved qualified reference 'qp.lib.nosuch'",
            ),
            (
                "absent_member_call",
                "fn main() -> Bool { qp.lib.nosuch(x: 3) == 6 }\n",
                "function 'qp.lib.nosuch' not found in scope",
            ),
            (
                "absent_field_of_value",
                "fn main() -> Bool { qp.lib.config.missing }\n",
                "no field 'missing' on type 'Config'",
            ),
        ];
        for (module, body, expected) in rows {
            let (dir, root, entry) = qualified_fixture(module, body);
            let (_, diags, _) = qualified_outcome(&[root], &entry);
            let _ = fs::remove_dir_all(&dir);
            assert!(
                diags.iter().any(|d| d.contains(expected)),
                "{module}: expected a refusal naming the path ({expected}): {diags:?}"
            );
            assert!(
                !diags.iter().any(|d| d.contains("undefined variable 'qp'")
                    || (module == "absent_field_of_value"
                        && d.contains("unresolved qualified reference"))),
                "{module}: the refusal named the root or the whole path, not what is missing: {diags:?}"
            );
        }
    }

    #[test]
    fn a_bare_cross_module_reference_refuses_as_unbound() {
        let (dir, root, entry) = qualified_fixture(
            "bare",
            "fn anchor(c: qp.lib.Color) -> Int { 0 }\n\nfn main() -> Bool { twice(x: 3) == 6 }\n",
        );
        let (sources, resolved) = demand_acquired_entry_resolved(
            &[root],
            &entry,
            CustomRootDuplicate::Refuse,
            v1_compiler_compile::run_settle_compile_options(Rc::new(
                crate::v1_compiler_infer::DeclarationScope::EveryDeclaration,
            )),
        )
        .expect("the settle reaches a result");
        let _ = fs::remove_dir_all(&dir);
        let settled: Vec<String> = sources.iter().map(|s| s.path.clone()).collect();
        let diags: Vec<String> = resolved
            .diagnostics
            .iter()
            .chain(resolved.graph.iter().flat_map(|g| g.diagnostics.iter()))
            .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
            .collect();
        assert!(
            settled.iter().any(|p| p.ends_with("qp/lib.dag")),
            "the red must hold with the provider in the settled closure: {settled:?}"
        );
        assert!(
            diags
                .iter()
                .any(|d| d.contains("function 'twice' not found in scope")),
            "{diags:?}"
        );
    }

    #[test]
    fn a_for_binder_scopes_its_body_not_its_collection() {
        let (dir, root, entry) = qualified_fixture(
            "for_local",
            "type Row = Row { lib: Int }\n\nfn main() -> Bool {\n  let rows = [qp.for_local.Row { lib: 4 }]\n  let seen = for qp in rows { qp.lib }\n  true\n}\n",
        );
        let (names, diags, value) = qualified_outcome(&[root], &entry);
        let _ = fs::remove_dir_all(&dir);
        assert!(
            !names.iter().any(|n| n == "qp.lib"),
            "a projection off the for binder `qp` read the module qp.lib: {names:?}"
        );
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(value, "Bool(true)");
        let (dir, root, entry) = qualified_fixture(
            "for_collection",
            "fn main() -> Bool {\n  let seen = for qp in qp.lib.rows { qp.lib }\n  true\n}\n",
        );
        let (names, diags, value) = qualified_outcome(&[root], &entry);
        let _ = fs::remove_dir_all(&dir);
        assert!(
            names.iter().any(|n| n == "qp.lib"),
            "the collection reads qp.lib before the binder is in scope: {names:?} {diags:?}"
        );
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(value, "Bool(true)");
    }

    #[test]
    fn a_parameter_default_acquires_its_module_in_module_scope() {
        let rows = [
            (
                "defaults",
                "fn read(x: Int = qp.lib.base) -> Int { x }\n\nfn main() -> Bool { qp.defaults.read() == 3 }\n",
            ),
            (
                "defaults_shadow",
                "fn read(qp: Int, x: Int = qp.lib.base) -> Int { x + qp }\n\nfn main() -> Bool { qp.defaults_shadow.read(qp: 1) == 4 }\n",
            ),
        ];
        for (module, body) in rows {
            let (dir, root, entry) = qualified_fixture(module, body);
            let (names, diags, value) = qualified_outcome(&[root], &entry);
            let _ = fs::remove_dir_all(&dir);
            assert!(
                names.iter().any(|n| n == "qp.lib"),
                "{module}: the default's qualified reference must acquire qp.lib: {names:?} {diags:?}"
            );
            assert!(diags.is_empty(), "{module}: {diags:?}");
            assert_eq!(value, "Bool(true)", "{module}");
        }
    }

    fn nodes_with_declaration(
        node: &Rc<crate::v1_std_core::Node>,
        depth: usize,
        out: &mut Vec<(String, Rc<crate::std_decl_ref::DeclarationRef>)>,
    ) {
        if depth > 64 {
            return;
        }
        if let Some(d) = &node.declaration {
            out.push((node.name.clone(), d.clone()));
        }
        let mut next: Vec<Rc<crate::v1_std_core::Node>> = Vec::new();
        next.extend(node.children.iter().cloned());
        next.extend(node.params.iter().cloned());
        next.extend(node.properties.iter().cloned());
        next.extend(node.uses.iter().cloned());
        next.extend(node.body.iter().cloned());
        next.extend(node.type_annotation.iter().cloned());
        if let Some(inferred) = &node.inferred {
            if let crate::v1_std_core::InferredNode::Resolved { node: r, .. } = &**inferred {
                next.push(r.clone());
            }
        }
        for n in next.iter() {
            nodes_with_declaration(n, depth + 1, out);
        }
    }

    #[test]
    fn a_qualified_unit_variant_type_reference_names_its_declaring_type() {
        let (dir, root, entry) = qualified_fixture(
            "phantom",
            "type Tag<T> = Tag { n: Int }\n\nfn read(t: qp.phantom.Tag<qp.lib.Color.Red>) -> Int { t.n }\n\nfn main() -> Bool { qp.phantom.read(t: qp.phantom.Tag { n: 2 }) == 2 }\n",
        );
        let outcome = resolve_entry_graph_demand_acquired(&[root], &entry);
        let _ = fs::remove_dir_all(&dir);
        let (graph, _) = outcome.unwrap_or_else(|e| panic!("the phantom fixture resolves: {e}"));
        let modules: Vec<String> = acquired_module_names(&graph);
        let entry_module = graph
            .modules
            .iter()
            .find(|m| m.type_env.module_path == "qp.phantom")
            .expect("entry module typed");
        let index = &entry_module.type_env.symbol_index.entries;
        let mut stamped = Vec::new();
        for item in entry_module.items.iter() {
            nodes_with_declaration(item, 0, &mut stamped);
        }
        let variant: Vec<_> = stamped.iter().filter(|(name, _)| name == "Color").collect();
        assert!(
            !variant.is_empty(),
            "the qualified variant reference carries a declaration: {:?}",
            stamped
                .iter()
                .map(|(n, d)| format!("{n} -> {}.{}", d.module_path, d.decl_name))
                .collect::<Vec<_>>()
        );
        let selected = index
            .get("qp.lib.Color.Red")
            .expect("the index holds the variant key");
        for (_, d) in variant {
            assert!(
                modules.iter().any(|m| m == &d.module_path),
                "the stamped owner {}.{} names no module: {modules:?}",
                d.module_path,
                d.decl_name
            );
            let back = index
                .get(&format!("{}.{}", d.module_path, d.decl_name))
                .unwrap_or_else(|| panic!("{}.{} resolves to nothing", d.module_path, d.decl_name));
            assert_eq!(
                back.span, selected.span,
                "{}.{} resolves to a different declaration than the reference selected",
                d.module_path, d.decl_name
            );
        }
    }

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn a_derived_roster_reference_acquires_the_roster_from_its_authority() {
        let ws = crate::cli_run::process_workspace_root();
        let roster = "gunbc.layout_namespace_row.roster";
        let authority = super::read_derived_roster_module_under(&ws, roster, |_| true)
            .expect("roster authority reads")
            .expect("roster authority holds the roster");
        let dir = fixture_dir();
        fs::create_dir_all(dir.join("qp")).expect("fixture qp dir");
        let entry = dir.join("qp/roster_entry.dag");
        fs::write(
            &entry,
            "module qp.roster_entry\n\nfn main() -> Bool { (gunbc.layout_namespace_row.roster.layout_namespace_row_roster |> count) > 0 }\n",
        )
        .expect("entry");
        let roots = [
            ws.join("dag").to_string_lossy().into_owned(),
            dir.to_string_lossy().into_owned(),
        ];
        let entry = entry.to_string_lossy().into_owned();
        let acquisition = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse)
            .expect("roster fixture roots");
        let (module, source) = super::read_entry(&entry).expect("roster fixture entry");
        let index = acquisition
            .build_demand_acquired_index(&module, &source, &[])
            .expect("layout closure");
        let (names, diags, value) = qualified_outcome(&roots, &entry);
        let _ = fs::remove_dir_all(&dir);
        let held = index
            .source_files
            .get(roster)
            .expect("roster in the closure");
        assert_eq!(
            held.content, authority.content,
            "the roster bytes come from its authority"
        );
        assert!(names.iter().any(|n| n == roster), "{names:?}");
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(value, "Bool(true)");
    }

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn the_import_free_machine_width_range_loads_and_its_bare_red_refuses() {
        let ws = crate::cli_run::process_workspace_root();
        let source =
            fs::read_to_string(ws.join("dag/std/machine_width_range.dag")).expect("module");
        let qualified_call = "  std.integer_interval.integer_extent_admits(";
        assert!(
            !source.contains("\nimport "),
            "std.machine_width_range must carry no import line"
        );
        assert!(
            source.contains(qualified_call),
            "the qualified call the red bares"
        );
        let main = "\nfn main() -> Bool {\n  qp.mwr.machine_width_admits(signedness: std.integer.Signedness.Unsigned, bits: std.measure.bit_width(count: 8), value: 255)\n    && !qp.mwr.machine_width_admits(signedness: std.integer.Signedness.Unsigned, bits: std.measure.bit_width(count: 8), value: 256)\n}\n";
        let probe = |text: &str| {
            let dir = fixture_dir();
            fs::create_dir_all(dir.join("qp")).expect("fixture qp dir");
            let entry = dir.join("qp/mwr.dag");
            let renamed = text.replacen("module std.machine_width_range", "module qp.mwr", 1);
            fs::write(&entry, format!("{renamed}{main}")).expect("entry");
            let roots = [
                ws.join("dag").to_string_lossy().into_owned(),
                dir.to_string_lossy().into_owned(),
            ];
            let outcome = qualified_outcome(&roots, &entry.to_string_lossy());
            let _ = fs::remove_dir_all(&dir);
            outcome
        };
        let (names, diags, value) = probe(&source);
        assert!(
            names.iter().any(|n| n == "std.integer_interval"),
            "{names:?}"
        );
        assert!(diags.is_empty(), "{diags:?}");
        assert_eq!(value, "Bool(true)");
        let (_, red, red_value) =
            probe(&source.replacen(qualified_call, "  integer_extent_admits(", 1));
        assert!(
            red.iter()
                .any(|d| d.contains("bare reference 'integer_extent_admits'")
                    || d.contains("function 'integer_extent_admits' not found in scope")),
            "{red:?}"
        );
        assert_ne!(red_value, "Bool(true)");
    }

    /// THE EQUALITY KEY CENSUS IS AN ANALYSIS OF THE GATING ROUTES, NOT OF THE RUN SETTLE. One fixture
    /// whose declared field type keys a Map by `v2.std.node` Node (a routed equality declaration) is
    /// settled twice through the SAME demand acquisition: once by the production run resolve
    /// (`resolve_entry_graph_demand_acquired_scoped`, which selects
    /// `v1.compiler.compile` `run_settle_compile_options`), once under
    /// `default_compile_pipeline_options` (the compile / typecheck / claim census route). The census
    /// row must be present on the second and absent on the first, so what decides it is the route's
    /// option row and not the fixture. RED: a run settle that still walks the census reports the row.
    #[test]
    fn the_run_settle_skips_the_equality_key_census_its_resolve_never_reads() {
        let ws = repo_root();
        let dir = fixture_dir();
        fs::create_dir_all(dir.join("qp")).expect("fixture qp dir");
        let entry = dir.join("qp/census_key.dag");
        fs::write(
            &entry,
            "module qp.census_key\nimport std.types { Map, Int }\nimport v2.std.node { Node }\ntype Keyed { by_node: Map<Node, Int> }\n\nfn main() -> Bool { true }\n",
        )
        .expect("entry");
        let roots = vec![
            dir.to_string_lossy().into_owned(),
            ws.join("dag").to_string_lossy().into_owned(),
            ws.join("src/v2").to_string_lossy().into_owned(),
        ];
        let entry = entry.to_string_lossy().into_owned();
        let census_rows = |diags: &mut dyn Iterator<Item = &Rc<crate::v1_std_core::ErrorNode>>| {
            diags
                .filter(|d| {
                    matches!(
                        &*d.diagnostic,
                        crate::v1_std_core::CompilerDiagnostic::CollectionKeyReachesEqualityRoute { .. }
                    )
                })
                .count()
        };
        let run = super::resolve_entry_graph_demand_acquired_scoped(&roots, &entry, &[]);
        let gating = demand_acquired_entry_resolved(
            &roots,
            &entry,
            CustomRootDuplicate::Refuse,
            v1_compiler_compile::default_compile_pipeline_options(),
        );
        let _ = fs::remove_dir_all(&dir);
        let (run_graph, _) = run.expect("the run resolve settles the fixture");
        let (_, gating) = gating.expect("the gating settle reaches a result");
        let gating_graph = gating
            .graph
            .clone()
            .expect("the gating settle types the fixture");
        assert!(
            census_rows(&mut gating_graph.diagnostics.iter()) >= 1,
            "the gating route must still take the census"
        );
        assert_eq!(
            census_rows(&mut run_graph.diagnostics.iter()),
            0,
            "the run settle must not take the census its resolve never reads"
        );
    }

    #[test]
    fn a_refused_containment_is_a_recorded_fact_and_its_reverse_transition_is_visible() {
        let ws = fixture_dir();
        let outside = fixture_dir();
        fs::write(outside.join("x.dag"), "module tc.x\n").expect("a module outside the roots");
        let governed_dir = ws.join("dag").join("pkg");
        fs::create_dir_all(governed_dir.parent().expect("the tree above the corpus"))
            .expect("the tree above the corpus");
        std::os::unix::fs::symlink(&outside, &governed_dir)
            .expect("the governed directory is a link out of dag");
        let inside = ws.join("dag").to_string_lossy().into_owned();
        let candidate = ws.join("dag").join("pkg").join("x.dag");

        let (refused, reads) =
            super::with_read_facts(|| super::under_source_roots(&[inside.clone()], &candidate));
        assert!(
            !refused,
            "the directory the module sits in links out of dag, so the only selected root does not hold it"
        );
        let asked = ws
            .join("dag")
            .join("pkg")
            .join("x.dag")
            .strip_prefix(repo_root())
            .expect("the candidate is inside the workspace")
            .to_string_lossy()
            .into_owned();
        let referent = outside
            .join("x.dag")
            .strip_prefix(repo_root())
            .expect("the referent is inside the workspace")
            .to_string_lossy()
            .into_owned();
        let contained: Vec<&String> = reads
            .facts
            .iter()
            .filter(|(kind, _)| kind == "contain")
            .map(|(_, path)| path)
            .collect();
        assert!(
            contained.contains(&&asked),
            "the refusal records the containment decision at the spelling it was asked about; the \
             frame holds {:?}",
            reads.facts
        );
        assert!(
            !contained.contains(&&referent),
            "containment is one decision about the located spelling: the referent was never judged \
             against a root, so it carries no containment line of its own; the frame holds {:?}",
            reads.facts
        );
        assert!(
            reads
                .facts
                .iter()
                .any(|(kind, path)| path == &referent && kind != "contain"),
            "the referent is still accounted for, by the link and content facts beside the spelling \
             that was judged; the frame holds {:?}",
            reads.facts
        );
        let rel = asked.as_str();
        let before = reads
            .observed("contain", rel)
            .expect("a refusal carries the observation it was answered from")
            .to_string();

        let _ = fs::remove_file(&governed_dir);
        let _ = fs::remove_dir_all(&governed_dir);
        fs::create_dir_all(&governed_dir).expect("the directory is retargeted inside dag");
        fs::write(governed_dir.join("x.dag"), "module tc.x\n").expect("a module inside dag");
        let (admitted, fresh) =
            super::with_read_facts(|| super::under_source_roots(&[inside.clone()], &candidate));
        assert!(
            admitted,
            "the same path under the same root, with the directory now standing inside dag, is admitted"
        );
        let after = fresh
            .observed("contain", rel)
            .expect("the admitted answer carries its observation")
            .to_string();
        assert_ne!(
            before, after,
            "retargeting the directory changes the observation the refusal was recorded against, so a \
             stored program that served the other answer is a miss rather than a replay; both were \
             {before}"
        );
        let _ = fs::remove_dir_all(&ws);
        let _ = fs::remove_dir_all(&outside);
    }
    #[test]
    fn the_custom_census_retains_the_spelling_the_containment_route_admits_in_either_root_order() {
        let base = fixture_dir();
        let a = base.join("A");
        let b = base.join("B");
        let outside = base.join("outside");
        fs::create_dir_all(&a).expect("root A");
        fs::create_dir_all(&b).expect("root B");
        fs::create_dir_all(&outside).expect("the corpus neither root holds");
        fs::write(outside.join("p.dag"), "module tc.p\n").expect("the module the alias spells");
        std::os::unix::fs::symlink("../outside/p.dag", b.join("p.dag"))
            .expect("B/p.dag is a second spelling of the one file outside holds");
        std::os::unix::fs::symlink("../outside", a.join("sub"))
            .expect("A/sub links to the corpus, so A spells one file two ways");
        let ra = base
            .strip_prefix(repo_root())
            .expect("the fixture is inside the workspace")
            .join("A")
            .to_string_lossy()
            .into_owned();
        let rb = base
            .strip_prefix(repo_root())
            .expect("the fixture is inside the workspace")
            .join("B")
            .to_string_lossy()
            .into_owned();

        for roots in [&[ra.clone(), rb.clone()], &[rb.clone(), ra.clone()]] {
            let census =
                super::custom_root_module_census_under(roots, super::CustomRootDuplicate::Refuse)
                    .expect(
                    "one module spelled twice, two spellings of one file, is one census in either \
                     root order",
                );
            assert_eq!(
                census.len(),
                1,
                "two spellings of one file are one census entry, whichever root is walked first; \
                 walking {roots:?} gave {census:?}"
            );
            let (key, held) = census
                .iter()
                .next()
                .unwrap_or_else(|| panic!("no census entry at all for {roots:?}"));
            assert_eq!(
                key.as_str(),
                "tc.p",
                "the census keys the module by its NAME, the bare name a reader asks with; not by a \
                 slice of the header text"
            );
            assert!(
                held.path.ends_with("B/p.dag"),
                "the retained spelling must be the one the containment route admits, whichever root \
                 is walked first; walking {roots:?} retained {}",
                held.path
            );
        }
        let _ = fs::remove_dir_all(&base);
    }
    #[test]
    fn two_distinct_custom_files_declaring_one_module_are_refused_in_either_root_order() {
        let base = fixture_dir();
        let a = base.join("A");
        let b = base.join("B");
        fs::create_dir_all(&a).expect("root A");
        fs::create_dir_all(&b).expect("root B");
        fs::write(a.join("p.dag"), "module tc.p\n").expect("the module under A");
        fs::write(b.join("p.dag"), "module tc.p\n").expect("a different file declaring it too");
        let ra = base
            .strip_prefix(repo_root())
            .expect("the fixture is inside the workspace")
            .join("A")
            .to_string_lossy()
            .into_owned();
        let rb = base
            .strip_prefix(repo_root())
            .expect("the fixture is inside the workspace")
            .join("B")
            .to_string_lossy()
            .into_owned();

        for roots in [&[ra.clone(), rb.clone()], &[rb.clone(), ra.clone()]] {
            let error = super::custom_root_module_census_under(
                roots,
                super::CustomRootDuplicate::Refuse,
            )
            .expect_err(
                "two distinct files declaring one module is a duplicate, whichever root is walked \
                     first",
            );
            assert!(
                error.contains("declared in both"),
                "the refusal says which module is declared by which two files, got {error}"
            );
        }
        let _ = fs::remove_dir_all(&base);
    }
    #[test]
    fn a_custom_root_file_whose_header_is_not_a_name_is_never_censused_under_a_key_no_reader_can_ask_for(
    ) {
        let base = fixture_dir();
        let root = base.join("custom");
        fs::create_dir_all(crate::cli_run::claim_root_of(&root.to_string_lossy()))
            .expect("a claim root under the custom root");
        fs::write(
            crate::cli_run::claim_root_of(&root.to_string_lossy()).join("malformed.dag"),
            "module tc.p;\n",
        )
        .expect("a file whose module header carries a terminator the language does not have");
        let rel_root = base
            .strip_prefix(repo_root())
            .expect("the fixture is inside the workspace")
            .join("custom")
            .to_string_lossy()
            .into_owned();
        let roots = [rel_root.clone()];

        let census = super::custom_root_module_census_under(
            &roots,
            super::CustomRootDuplicate::Refuse,
        )
        .expect(
            "a custom root whose only file declares no proper header is an empty census, not a \
                     census holding a key nobody can ask for",
        );
        assert!(
            census.is_empty(),
            "a header that is not a name declares no module, so the root contributes nothing; the \
             census holds {census:?}"
        );
        assert!(
            census
                .keys()
                .all(|k| crate::cli_run::source_layout_lookup::module_name_is_wellformed(k)),
            "every key the census mints is a module name a reader could ask with; the census holds \
             {census:?}"
        );
        assert!(
            !census.contains_key("tc.p"),
            "the malformed file is not admitted under the name it only almost spells: {census:?}"
        );
        assert!(
            !census.contains_key("tc.p;"),
            "nor under the header's raw text, which no reader can spell: {census:?}"
        );

        let error = super::custom_root_census_walk(
            &roots,
            super::CustomRootDuplicate::Refuse,
            super::CustomRootPopulation::ClaimSources,
        )
        .expect_err("under a claim root the same file is refused, not silently skipped");
        assert!(
            error.contains("malformed.dag"),
            "the refusal names the file it refuses, got {error}"
        );
        assert!(
            error.contains("declares no module"),
            "the answer is the missing-header cause, the same one a headerless file gets, because a \
             header that is not a name declares no module; got {error}"
        );
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn the_receipt_a_run_writes_holds_only_the_kinds_its_consumer_reads() {
        let base = fixture_dir();
        fs::create_dir_all(base.join("pkg")).expect("a corpus directory");
        fs::write(base.join("pkg").join("x.dag"), "module tc.x\n").expect("a module file");
        let out = base.join("receipt").to_string_lossy().into_owned();
        let file_rel = base
            .strip_prefix(repo_root())
            .expect("the fixture is inside the workspace")
            .join("pkg")
            .join("x.dag")
            .to_string_lossy()
            .into_owned();
        let dir_rel = base
            .strip_prefix(repo_root())
            .expect("the fixture is inside the workspace")
            .join("pkg")
            .to_string_lossy()
            .into_owned();
        for kind in ["file", "probe", "dir"] {
            // A file fact is recorded with the bytes its route consumed; the other kinds have none.
            let consumed = if kind == "file" {
                Some("a module file")
            } else {
                None
            };
            super::read_set_record_to(Some(out.clone()), kind, &file_rel, consumed, None);
        }
        super::read_set_record_to(Some(out.clone()), "dir", &dir_rel, None, None);
        let ((), frame) = super::with_read_facts(|| {
            super::read_set_record_to(Some(out.clone()), "contain", &file_rel, None, None)
        });

        let text = fs::read_to_string(&out).expect("the receipt the run wrote");
        let lines: Vec<&str> = text.lines().collect();
        assert_eq!(
            lines.len(),
            4,
            "the receipt holds one line per recorded fact the consumer can read, got {text:?}"
        );
        for line in &lines {
            let (kind, path) = line
                .split_once(' ')
                .unwrap_or_else(|| panic!("the receipt line `{line}` is not a kind and a path"));
            assert!(
                matches!(kind, "file" | "probe" | "dir"),
                "the receipt line `{line}` names a kind std.read_set::read_set_member_of_line cannot \
                 read, which forces every consumer to re-verify the whole tree"
            );
            assert!(
                !path.is_empty() && !path.starts_with('/') && !path.contains(' '),
                "the receipt line `{line}` does not carry a workspace-relative path the consumer can \
                 resolve"
            );
        }
        assert!(
            frame
                .facts
                .contains(&("contain".to_string(), file_rel.clone())),
            "the containment answer still travels to the resolved-program store, which keys a program \
             by it; the frame holds {:?}",
            frame.facts
        );
        let _ = fs::remove_dir_all(&base);
    }

    #[test]
    fn a_module_carried_out_of_a_custom_root_by_a_directory_link_is_neither_keyed_nor_selected() {
        let corpus = fixture_dir();
        let escaped = fixture_dir();
        let module = format!("test.pfdirlink_{}.entry", std::process::id());
        fs::write(
            escaped.join(format!("{module}.dag")),
            format!("module {module}\n\nfn which() -> Int {{ 1 }}\n"),
        )
        .expect("a source outside the custom root");
        fs::create_dir_all(corpus.join("test")).expect("the tree above the link");
        std::os::unix::fs::symlink(&escaped, corpus.join("test").join("claim"))
            .expect("the subdirectory is a link out of the root");
        let custom = corpus.to_string_lossy().into_owned();

        let keyed =
            crate::cli_run::keyed_module_lookup::keyed_module_sources(&[custom.clone()], &module);
        assert!(
            keyed.is_empty(),
            "the keyed reader answers a module only from a root that holds it; these bytes were \
             reached through a directory link leading out, got {:?}",
            keyed.iter().map(|s| s.path.clone()).collect::<Vec<_>>()
        );
        let census =
            super::custom_root_module_census_under(&[custom.clone()], CustomRootDuplicate::Refuse)
                .expect("the census over a root with a linked subdirectory");
        assert!(
            census.get(&module).is_none(),
            "the census holds only what the admission admitted, and no root holds this module; it \
             answers {}",
            census
                .get(&module)
                .map(|source| source.path.clone())
                .unwrap_or_default()
        );
        let acquisition =
            DemandAcquisition::for_entry(&[custom.clone()], CustomRootDuplicate::Refuse)
                .expect("an entry acquisition over the custom root");
        let read = acquisition
            .read(&module)
            .expect("asking a root that does not hold the module is not an error");
        assert!(
            read.is_none(),
            "a keyed read must refuse what the walk reached through a link out of the root"
        );
        let selected = acquisition
            .select(&[], &|candidate: &str| candidate == module)
            .expect("discovery over the same root");
        assert!(
            selected.iter().all(|(name, _)| name != &module),
            "discovery must refuse what the keyed read refused, got {:?}",
            selected
                .iter()
                .map(|(name, source)| (name.clone(), source.path.clone()))
                .collect::<Vec<_>>()
        );
        let _ = fs::remove_dir_all(&corpus);
        let _ = fs::remove_dir_all(&escaped);
    }

    #[test]
    fn the_census_admits_a_candidate_against_the_root_being_walked_before_either_duplicate_policy_runs(
    ) {
        let pid = std::process::id();
        let mut mismatches: Vec<String> = Vec::new();
        let rows = census_walk_admission_rows();
        for (index, (policy, order, expectation)) in rows.into_iter().enumerate() {
            let module = format!("test.pfw_{pid}_{index}");
            let a = fixture_dir();
            let b = fixture_dir();
            let outside = fixture_dir();
            std::os::unix::fs::symlink(&outside, a.join("sub"))
                .expect("A/sub links out to the real directory");
            fs::write(
                outside.join(format!("{module}.dag")),
                format!("module {module}\n\nfn far() -> Int {{ 1 }}\n"),
            )
            .expect("the file behind the link");
            fs::write(
                b.join("p.dag"),
                format!("module {module}\n\nfn near() -> Int {{ 2 }}\n"),
            )
            .expect("a distinct file in the second root for the same module");
            let dir_of = |label: &str| -> &PathBuf {
                match label {
                    "A" => &a,
                    "B" => &b,
                    "outside" => &outside,
                    other => panic!("unknown root label {other}"),
                }
            };
            let roots: Vec<String> = order
                .iter()
                .map(|label| dir_of(label).to_string_lossy().into_owned())
                .collect();
            let tail = |label: &str, name: &str| -> String {
                let file = if name == "MODULE" {
                    format!("{module}.dag")
                } else {
                    name.to_string()
                };
                format!(
                    "{}/{}",
                    dir_of(label)
                        .file_name()
                        .expect("a fixture directory name")
                        .to_string_lossy(),
                    file
                )
            };
            let actual = match super::custom_root_module_census_under(&roots, policy) {
                Ok(census) => match census.get(&module) {
                    Some(source) => format!("admitted {}", source.path),
                    None => "absent".to_string(),
                },
                Err(refusal) => format!("refused {refusal}"),
            };
            let (held, expected) = match &expectation {
                CensusAdmission::AdmittedUnder(label, name) => {
                    let want = tail(label, name);
                    (
                        actual.starts_with("admitted ") && actual.ends_with(&want),
                        format!("admitted the spelling ending {want}"),
                    )
                }
                CensusAdmission::RefusalNaming(first, first_name, second, second_name) => {
                    let one = tail(first, first_name);
                    let two = tail(second, second_name);
                    (
                        actual.starts_with("refused ")
                            && actual.contains(&one)
                            && actual.contains(&two),
                        format!("refused naming {one} and {two}"),
                    )
                }
            };
            if !held {
                mismatches.push(format!(
                    "row {index} ({policy:?} roots {order:?}): expected {expected}, got {actual}"
                ));
            }
            let _ = fs::remove_dir_all(&a);
            let _ = fs::remove_dir_all(&b);
            let _ = fs::remove_dir_all(&outside);
        }
        assert!(
            mismatches.is_empty(),
            "the census must answer every root order as the admission dictates; {} of 12 rows \
             differ:\n{}",
            mismatches.len(),
            mismatches.join("\n")
        );
    }

    #[derive(Clone, Copy)]
    enum CensusAdmission {
        AdmittedUnder(&'static str, &'static str),
        RefusalNaming(&'static str, &'static str, &'static str, &'static str),
    }

    fn census_walk_admission_rows() -> Vec<(
        CustomRootDuplicate,
        &'static [&'static str],
        CensusAdmission,
    )> {
        use CensusAdmission::{AdmittedUnder, RefusalNaming};
        use CustomRootDuplicate::{FirstRootWins, Refuse};
        let refuse: [(&'static [&'static str], CensusAdmission); 6] = [
            (&["A", "B"], AdmittedUnder("B", "p.dag")),
            (&["B", "A"], AdmittedUnder("B", "p.dag")),
            (
                &["A", "B", "outside"],
                RefusalNaming("B", "p.dag", "outside", "MODULE"),
            ),
            (
                &["B", "A", "outside"],
                RefusalNaming("B", "p.dag", "outside", "MODULE"),
            ),
            (
                &["outside", "A", "B"],
                RefusalNaming("B", "p.dag", "outside", "MODULE"),
            ),
            (
                &["outside", "B", "A"],
                RefusalNaming("B", "p.dag", "outside", "MODULE"),
            ),
        ];
        let first_wins: [(&'static [&'static str], CensusAdmission); 6] = [
            (&["A", "B"], AdmittedUnder("B", "p.dag")),
            (&["B", "A"], AdmittedUnder("B", "p.dag")),
            (&["A", "B", "outside"], AdmittedUnder("B", "p.dag")),
            (&["B", "A", "outside"], AdmittedUnder("B", "p.dag")),
            (&["outside", "A", "B"], AdmittedUnder("outside", "MODULE")),
            (&["outside", "B", "A"], AdmittedUnder("outside", "MODULE")),
        ];
        let mut rows = Vec::new();
        for (policy, table) in [(Refuse, &refuse[..]), (FirstRootWins, &first_wins[..])] {
            for (order, expectation) in table {
                rows.push((policy, *order, *expectation));
            }
        }
        rows
    }

    #[test]
    fn the_entry_route_refuses_only_the_file_whose_directory_escapes_the_root_that_names_it() {
        let pid = std::process::id();
        let root_a = fixture_dir();
        let root_b = fixture_dir();
        let no_root = fixture_dir();
        let escaped = fixture_dir();
        std::os::unix::fs::symlink(&root_b, root_a.join("through"))
            .expect("A/through links into the second root");
        std::os::unix::fs::symlink(&escaped, root_a.join("out"))
            .expect("A/out links out of every root");
        let write = |dir: &Path, stem: &str| -> String {
            let module = format!("test.pfentry_{pid}_{stem}");
            fs::write(
                dir.join(format!("{stem}.dag")),
                format!("module {module}\n\nfn hold() -> Int {{ 1 }}\n"),
            )
            .expect("an entry the caller can name");
            dir.join(format!("{stem}.dag"))
                .to_string_lossy()
                .into_owned()
        };
        let plain = write(&root_a, "plain");
        let unrooted = write(&no_root, "unrooted");
        let through_b = write(&root_b, "through_b");
        let escaping = write(&escaped, "escaping");
        let spell =
            |dir: &Path, name: &str| -> String { dir.join(name).to_string_lossy().into_owned() };
        let through_b_spelled = spell(&root_a.join("through"), "through_b.dag");
        let escaping_spelled = spell(&root_a.join("out"), "escaping.dag");
        let dotted = spell(
            &root_a
                .join("..")
                .join(no_root.file_name().expect("a fixture directory name")),
            "unrooted.dag",
        );
        let far = fixture_dir();
        let far_b = far.join("B");
        fs::create_dir_all(&far_b).expect("a directory inside the far fixture");
        std::os::unix::fs::symlink(&far_b, root_a.join("away"))
            .expect("A/away links into a directory no root holds");
        let far_x = write(&far, "x");
        let link_dot = spell(&root_a.join("away").join(".."), "x.dag");
        let roots = vec![
            root_a.to_string_lossy().into_owned(),
            root_b.to_string_lossy().into_owned(),
        ];
        let fixtures: [(&Path, &str); 5] = [
            (&root_a, "A"),
            (&root_b, "B"),
            (&no_root, "no_root_dir"),
            (&escaped, "escaped_dir"),
            (&far, "far"),
        ];
        let spelled_under = |spelled: &str| -> Option<&'static str> {
            fixtures
                .iter()
                .find(|(dir, _)| Path::new(spelled).starts_with(dir))
                .map(|(_, label)| *label)
        };
        let real_directory_under = |spelled: &str| -> Option<&'static str> {
            let parent = Path::new(spelled)
                .parent()
                .expect("every entry is spelled inside a directory");
            let real = fs::canonicalize(parent).unwrap_or_else(|_| parent.to_path_buf());
            fixtures
                .iter()
                .find(|(dir, _)| real.starts_with(dir))
                .map(|(_, label)| *label)
        };
        for (what, spelled, spelling_claim, directory_claim) in [
            ("plain", plain.as_str(), Some("A"), Some("A")),
            (
                "unrooted",
                unrooted.as_str(),
                Some("no_root_dir"),
                Some("no_root_dir"),
            ),
            (
                "through_b spelled through A",
                through_b_spelled.as_str(),
                Some("A"),
                Some("B"),
            ),
            (
                "escaping spelled through A",
                escaping_spelled.as_str(),
                Some("A"),
                Some("escaped_dir"),
            ),
            ("dotted", dotted.as_str(), Some("A"), Some("no_root_dir")),
            (
                "through_b named by its own directory",
                through_b.as_str(),
                Some("B"),
                Some("B"),
            ),
            (
                "escaping named by its own directory",
                escaping.as_str(),
                Some("escaped_dir"),
                Some("escaped_dir"),
            ),
            (
                "x spelled through A/away and a .. back out of it",
                link_dot.as_str(),
                Some("A"),
                Some("far"),
            ),
        ] {
            assert_eq!(
                (spelled_under(spelled), real_directory_under(spelled)),
                (spelling_claim, directory_claim),
                "the fixture for {what} is not the file its label claims: {spelled}"
            );
        }
        let settle_entry = |path: &str| -> Result<(), String> {
            let options = v1_compiler_compile::run_settle_compile_options(Rc::new(
                crate::v1_compiler_infer::DeclarationScope::EveryDeclaration,
            ));
            demand_acquired_entry_resolved(&roots, path, CustomRootDuplicate::Refuse, options)
                .map(|_| ())
                .map_err(|refusal| refusal)
        };
        let settle_path = |path: &str| -> Result<(), String> {
            let acquisition = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse)?;
            acquisition
                .resolve_path(path, &[] as &[String])
                .map(|_| ())
                .map_err(|refusal| refusal.message().to_string())
        };
        let escaped_name = escaped
            .file_name()
            .expect("a fixture directory name")
            .to_string_lossy()
            .into_owned();
        assert_eq!(
            fs::canonicalize(&link_dot).ok().as_deref(),
            Some(Path::new(far_x.as_str())),
            "the file opened through A/away/../x.dag is the one under the far fixture, outside every root"
        );
        let mut mismatches: Vec<String> = Vec::new();
        let far_name = far
            .file_name()
            .expect("a far fixture directory name")
            .to_string_lossy()
            .into_owned();
        let cases: [(&str, &str, bool, &str, &str); 6] = [
            (
                "an entry plainly under a root",
                plain.as_str(),
                true,
                "",
                "",
            ),
            (
                "an entry inside the workspace under no root",
                unrooted.as_str(),
                true,
                "",
                "",
            ),
            (
                "an entry spelled under one root whose real directory is another root",
                through_b_spelled.as_str(),
                true,
                "",
                "",
            ),
            (
                "an entry spelled under a root whose real directory is under no root",
                escaping_spelled.as_str(),
                false,
                "escaping.dag",
                escaped_name.as_str(),
            ),
            (
                "an entry whose spelling leaves the root it hangs under with a .. , landing in a \
                 directory under no root",
                dotted.as_str(),
                true,
                "",
                "",
            ),
            (
                "an entry spelled under a root, through a directory link, that a .. walks back out of \
                 into a directory no root holds",
                link_dot.as_str(),
                false,
                "x.dag",
                far_name.as_str(),
            ),
        ];
        for (route, settle) in [
            (
                "demand_acquired_entry_resolved",
                &settle_entry as &dyn Fn(&str) -> Result<(), String>,
            ),
            (
                "DemandAcquisition::resolve_path",
                &settle_path as &dyn Fn(&str) -> Result<(), String>,
            ),
        ] {
            for (what, path, accepted_by_the_rule, must_name_file, must_name_dir) in cases {
                match (settle(path), accepted_by_the_rule) {
                (Ok(()), true) => {}
                (Err(refusal), true) => mismatches.push(format!(
                    "[{route}] {what}: the caller named this file, so the entry route must accept it; \
                     it refused with {refusal}"
                )),
                (Ok(()), false) => mismatches.push(format!(
                    "[{route}] {what}: accepted, though a keyed read of the same module refuses it (its \
                     directory lies under no root)"
                )),
                (Err(refusal), false) => {
                    if !refusal.contains(must_name_file) {
                        mismatches.push(format!(
                            "[{route}] {what}: the refusal must name the file it refused \
                             ({must_name_file}), got {refusal}"
                        ));
                    }
                    if !refusal.contains(must_name_dir) {
                        mismatches.push(format!(
                            "[{route}] {what}: the refusal must say where the file's directory really \
                             is ({must_name_dir}), got {refusal}"
                        ));
                    }
                }
                }
            }
        }
        assert!(
            mismatches.is_empty(),
            "the entry route accepts the caller's own file and refuses only the escapes; {} of 12 \
             cases differ (six through each route):\n{}",
            mismatches.len(),
            mismatches.join("\n")
        );
        for dir in [&root_a, &root_b, &no_root, &escaped, &far] {
            let _ = fs::remove_dir_all(dir);
        }
    }

    #[test]
    fn the_census_admits_a_module_from_the_root_that_holds_it_before_the_duplicate_policy_runs() {
        let first = fixture_dir();
        let second = fixture_dir();
        let escaped = fixture_dir();
        let module = format!("test.pfcand_{}.entry", std::process::id());
        fs::write(
            escaped.join(format!("{module}.dag")),
            format!("module {module}\n\nfn far() -> Int {{ 1 }}\n"),
        )
        .expect("the first root reaches the source only through a link");
        fs::create_dir_all(first.join("test")).expect("the tree above the link");
        std::os::unix::fs::symlink(&escaped, first.join("test").join("claim"))
            .expect("the link out of the first root");
        fs::write(
            second.join("p.dag"),
            format!("module {module}\n\nfn near() -> Int {{ 2 }}\n"),
        )
        .expect("the second root holds a distinct source for the same module");
        let roots = [
            first.to_string_lossy().into_owned(),
            second.to_string_lossy().into_owned(),
        ];
        let census =
            super::custom_root_module_census_under(&roots, CustomRootDuplicate::FirstRootWins)
                .expect("the census over both custom roots");
        let keyed =
            super::read_layout_module(&roots, &census, &module, CustomRootDuplicate::FirstRootWins)
                .expect("the keyed lookup over both roots is not an error");
        let source = keyed.expect(
            "a module the first root only reaches through a link out of it must be admitted from the \
             root that holds it",
        );
        assert!(
            source.path.ends_with("p.dag"),
            "the module is accounted at the second root's own file, got {}",
            source.path
        );
    }

    #[test]
    fn a_retargeted_directory_cannot_be_admitted_under_one_identity_and_recorded_under_another() {
        let ws = fixture_dir();
        let pkg = ws.join("dag").join("pkg");
        fs::create_dir_all(&pkg).expect("the directory the source sits in");
        fs::write(pkg.join("x.dag"), "module tc.retarget.entry\n")
            .expect("a source inside the root");
        let moved = ws.join("moved").join("pkg");
        fs::create_dir_all(&moved).expect("the directory it moves to");
        fs::write(moved.join("x.dag"), "module tc.retarget.entry\n")
            .expect("the source outside the root");
        let root = ws.join("dag").to_string_lossy().into_owned();
        let candidate = pkg.join("x.dag");
        let (admitted, cold) =
            super::with_read_facts(|| super::under_source_roots(&[root.clone()], &candidate));
        assert!(
            admitted,
            "the directory lies inside the root, so the admission holds it"
        );
        let rel = cold
            .facts
            .iter()
            .find(|(kind, path)| kind == "contain" && path.ends_with("pkg/x.dag"))
            .map(|(_, path)| path.clone())
            .expect("the containment decision is recorded beside the read");
        let decided = cold
            .observed("contain", &rel)
            .expect("the admission records the observation it decided from")
            .to_string();
        let observed = super::super::resolved_program_store::observe_read_set(
            &repo_root(),
            &cold,
            &Default::default(),
        )
        .expect("the cold resolve observes what it read");

        fs::remove_dir_all(&pkg).expect("the directory is removed");
        std::os::unix::fs::symlink(&moved, &pkg)
            .expect("the directory is retargeted out of the root");

        let replayed = super::super::resolved_program_store::acquired_reads(observed);
        assert_eq!(
            replayed.observed("contain", &rel),
            Some(decided.as_str()),
            "the warm answer replays the containment observation the decision made, so it cannot be \
             published against the identity the decision never compared"
        );
        assert!(
            !super::with_read_facts(|| super::under_source_roots(&[root], &candidate)).0,
            "a fresh acquisition over the retargeted directory refuses it"
        );
        let refused = super::super::resolved_program_store::observe_read_set(
            &repo_root(),
            &replayed,
            &Default::default(),
        );
        match refused {
            Err(cause) => assert!(
                cause.contains(&rel),
                "the moved directory is refused by name, got {cause}"
            ),
            Ok(_) => panic!(
                "a program keyed by the identity the decision compared is never validated \
             against the tree the directory moved to"
            ),
        }
    }

    #[test]
    fn the_recorded_containment_observation_is_the_one_the_admission_compared() {
        let corpus = fixture_dir();
        let module = format!("test.pfidentity_{}.entry", std::process::id());
        fs::write(
            corpus.join(format!("{module}.dag")),
            format!("module {module}\n\nfn which() -> Int {{ 1 }}\n"),
        )
        .expect("a source inside the root");
        let custom = corpus.to_string_lossy().into_owned();
        let candidate = corpus.join(format!("{module}.dag"));
        let compared = super::located_directory_identity(&candidate)
            .to_string_lossy()
            .into_owned();
        let (admitted, reads) =
            super::with_read_facts(|| super::under_source_roots(&[custom], &candidate));
        assert!(admitted, "the source sits inside the only root");
        let rel = reads
            .facts
            .iter()
            .find(|(kind, path)| kind == "contain" && path.ends_with(&format!("{module}.dag")))
            .map(|(_, path)| path.clone())
            .expect("the containment decision is recorded beside the read");
        assert_eq!(
            reads.observed("contain", &rel),
            Some(compared.as_str()),
            "the observation the recorder writes is the identity the admission compared, not a \
             second resolve of the same path"
        );
    }
}

#[cfg(test)]
mod sc267_admission_twin_tests {
    use super::admission_on_walker_failure;

    // RED twin for the imports-only fallback (loader hardening, node
    // namespace-reference-derived-closure). A walker failure must refuse the resolve,
    // located by file and cause -- never narrow the program to imports only. At base the
    // seam answers Ok (the historical fallback), so this test is RED at base and GREEN at
    // the head that deletes the fallback. v1 unit tests run on no required CI lane: this
    // is executed evidence at the PR head, not an enrolled guard.
    #[test]
    fn walker_failure_refuses_located_never_narrows_to_imports() {
        let outcome = admission_on_walker_failure(
            "bail.demo: unsupported binder syntax parameter (declared parameter carries no name)",
            "bail.demo",
        );
        let Err(refusal) = outcome else {
            panic!("a failed reference walk must refuse the resolve, not admit imports only");
        };
        let text = match refusal {
            super::ResolveFailure::Diagnostics(text)
            | super::ResolveFailure::Infrastructure(text) => text,
        };
        assert!(
            text.contains("bail.demo"),
            "refusal must name the file, got: {text}"
        );
        assert!(
            text.contains("unsupported binder syntax parameter"),
            "refusal must carry the walker cause, got: {text}"
        );
    }
}
