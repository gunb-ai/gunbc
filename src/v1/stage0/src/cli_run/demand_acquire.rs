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
use crate::std_types::SourceSpan;
use crate::v1_compiler_compile::{
    self, CompilePipelineOptions, ResolvedPipelineResult, SourceFile,
};
use crate::v1_compiler_infer;
use crate::v1_compiler_infer_demand_key as demand;
use crate::v1_std_core::{
    is_error_diagnostic, is_interpreter_blocking_diagnostic, ErrorNode, NewlineIndex,
};
use im::HashMap;
use std::cell::RefCell;
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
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
}

pub(crate) type ReadFacts = Rc<AcquiredReads>;

thread_local! {
    static READ_FACT_FRAMES: RefCell<Vec<AcquiredReads>> = const { RefCell::new(Vec::new()) };
}

struct ReadFactFrame;

impl Drop for ReadFactFrame {
    fn drop(&mut self) {
        READ_FACT_FRAMES.with(|frames| {
            frames.borrow_mut().pop();
        });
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

fn read_set_record_chain(kind: &str, path: &str, consumed: Option<&str>) {
    let out = std::env::var("GUNBC_READ_SET_OUT")
        .ok()
        .filter(|o| !o.is_empty());
    if out.is_none() && !read_set_collecting() && !read_fact_frame_open() {
        return;
    }
    read_set_record_to(out.clone(), kind, path, consumed);
    let root = workspace_root();
    let original = root.join(path);
    if original
        .canonicalize()
        .is_ok_and(|actual| actual == original)
    {
        return;
    }

    // A change to a followed link or to its referent can invalidate the original spelling.
    // Keep negative probes under linked directories as well. On a cycle the file operation
    // refuses; the links already observed still account for that refusal.
    let mut current = root;
    let mut remaining = std::path::PathBuf::from(path);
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
            read_set_record_to(
                out.clone(),
                "file",
                &super::module_index_path_key(&current),
                None,
            );
            if !links.insert(current.clone())
                && original.canonicalize().is_err_and(|e| {
                    !matches!(
                        e.kind(),
                        std::io::ErrorKind::NotFound | std::io::ErrorKind::NotADirectory
                    )
                })
            {
                return;
            }
            current.pop();
            remaining = target.join(tail);
        } else {
            remaining = tail;
        }
    }
    if !links.is_empty() {
        read_set_record_to(out, kind, &super::module_index_path_key(&current), consumed);
    }
}

/// The recorder with its destination passed in, so a test never touches the process-wide variable.
fn read_set_record_to(out: Option<String>, kind: &str, path: &str, consumed: Option<&str>) {
    let held = read_fact_frame_open() || read_set_collecting();
    let observation = match kind {
        "dir" if held => Some(super::resolved_program_store::observe_directory(
            &workspace_root(),
            path,
        )),
        "file" if held => Some(super::resolved_program_store::file_observation(
            &workspace_root(),
            path,
            consumed,
        )),
        _ => None,
    };
    read_set_record_acquired(out, kind, path, observation.as_deref());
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
    let (module, source) = read_entry(entry_file).map_err(|e| e.message().to_string())?;
    let entry = acquisition
        .resolve(&module, &source, requested)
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
    pub omitted: crate::v1_interpreter::OmittedDeclarations,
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
        omitted: Default::default(),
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
    let (module, source) = read_entry(entry_file).map_err(|e| e.message().to_string())?;
    acquisition
        .settle(&module, &source, options)
        .map_err(ResolveFailure::into_message)
}

/// One entry's settled compile: its closure, in order, and the resolution of exactly that closure.
pub(crate) type SettledCompile = (Vec<Rc<SourceFile>>, Rc<ResolvedPipelineResult>);

/// A settle's compile together with the index it settled over.
type IndexedSettle = (
    Vec<Rc<SourceFile>>,
    Rc<ResolvedPipelineResult>,
    Rc<MultiEntryIndex>,
);

/// Several entries settled by ONE acquisition and ONE reconcile ([`settle_shared`]).
/// The union's own result is kept beside the reconcile it was analysed from, so a caller can read
/// what an unrestricted emission of the union would be; an entry's own compile is
/// [`shared_entry_settle`].
pub(crate) struct SharedSettle<'a> {
    acquisition: &'a DemandAcquisition,
    options: Rc<CompilePipelineOptions>,
    pub(crate) sources: Vec<Rc<SourceFile>>,
    pub(crate) resolved: Rc<ResolvedPipelineResult>,
    index: Rc<MultiEntryIndex>,
    reconciled: Rc<v1_compiler_compile::ReconciledFrontend>,
}

/// ONE SETTLE FOR SEVERAL ENTRIES. The acquisition is seeded by every entry, so the settled closure
/// is the union of theirs and is reconciled once; the reconcile is kept, unanalysed, so each entry
/// can be restricted to its own closure ([`shared_entry_settle`]) instead of being resolved
/// again. The running-program closure handed in is the union's, which is why a restriction refuses
/// a closure that realizes it (`v1.compiler.compile` `reconciled_restricted_to`).
pub(crate) fn settle_shared<'a>(
    acquisition: &'a DemandAcquisition,
    entries: &[(String, Rc<SourceFile>)],
    options: Rc<CompilePipelineOptions>,
) -> Result<SharedSettle<'a>, ResolveFailure> {
    let reconciled: RefCell<Option<Rc<v1_compiler_compile::ReconciledFrontend>>> =
        RefCell::new(None);
    let (sources, resolved, index) = acquisition.settle_with(
        entries,
        &options,
        |_| {},
        |sources, options, syntax| {
            let round =
                acquisition
                    .frontend
                    .borrow()
                    .reconcile_acquired(sources, options.clone(), syntax);
            *reconciled.borrow_mut() = Some(round.clone());
            v1_compiler_compile::resolved_from_reconciled(round, options)
        },
    )?;
    let reconciled = reconciled
        .into_inner()
        .ok_or_else(|| "a shared settle completed without a reconcile".to_string())?;
    Ok(SharedSettle {
        acquisition,
        options,
        sources,
        resolved,
        index,
        reconciled,
    })
}

/// ONE ENTRY'S COMPILE, READ FROM THE SHARED RECONCILE. The entry's closure starts where a solo
/// settle starts -- the entry's own closure in the settled index -- and grows by the same provider
/// fixed point a solo settle runs; each round is answered by restricting the shared reconcile to the
/// round's sources (`v1.compiler.compile` `reconciled_restricted_to`) and analysing the restriction,
/// rather than by a resolve. A restriction that refuses stops the entry with its typed cause. A
/// provider the union never acquired cannot be reached from the restriction, so asking for one
/// refuses rather than reading it here.
pub(crate) fn shared_entry_settle(
    shared: &SharedSettle<'_>,
    module: &str,
) -> Result<SettledCompile, ResolveFailure> {
    use super::entry_resolve::provider_closure_of;
    use super::provider_acquire::PoolAnswer;
    let sources =
        provider_closure_of(&shared.index, module).map_err(|e| format!("entry {module}: {e:?}"))?;
    let refused: RefCell<Option<String>> = RefCell::new(None);
    let restrict = |files: &[Rc<SourceFile>]| -> Rc<ResolvedPipelineResult> {
        let modules: im::Vector<String> = files
            .iter()
            .filter_map(|file| extract_module_path(&file.content))
            .collect();
        let scope = v1_compiler_compile::closure_scope_of(
            Rc::new(files.iter().cloned().collect()),
            Rc::new(modules),
        );
        match &*v1_compiler_compile::reconciled_restricted_to(shared.reconciled.clone(), scope) {
            v1_compiler_compile::ClosureRestriction::RestrictedToClosure { reconciled } => {
                v1_compiler_compile::resolved_from_reconciled(
                    reconciled.clone(),
                    shared.options.clone(),
                )
            }
            v1_compiler_compile::ClosureRestriction::RestrictionRefused { cause } => {
                *refused.borrow_mut() = Some(cause.to_string());
                Rc::new(ResolvedPipelineResult {
                    declarations: None,
                    graph: None,
                    ..(*shared.resolved).clone()
                })
            }
        }
    };
    let pool = |name: &str| {
        if shared.index.source_files.contains_key(name) {
            return PoolAnswer::Holds;
        }
        match shared.acquisition.read(name) {
            Ok(Some(_)) => PoolAnswer::Holds,
            Ok(None) => PoolAnswer::Lacks,
            Err(_) => PoolAnswer::Unreadable,
        }
    };
    let outside = |outside: &[String], _previous: &[Rc<SourceFile>]| {
        Err(format!(
            "SharedClosureProviderOutsideUnion: entry {module} demands generated providers \
             {outside:?} that the shared settle never acquired; resolve this entry alone"
        )
        .into())
    };
    let settled = super::provider_acquire::compile_to_provider_fixed_point_with(
        sources,
        restrict,
        |_, _| Ok(None),
        &pool,
        &|name| provider_closure_of(&shared.index, name),
        &outside,
    )?;
    match refused.into_inner() {
        Some(cause) => Err(format!("entry {module}: {cause}").into()),
        None => Ok(settled),
    }
}

/// THE SHARED ENTRY COMPILE: every entry file settled by one acquisition and one reconcile, each then
/// read as its own compile. Entries are returned in the order given.
pub(crate) fn demand_acquired_entries_shared(
    source_roots: &[String],
    entry_files: &[String],
    duplicates: CustomRootDuplicate,
    options: Rc<v1_compiler_compile::CompilePipelineOptions>,
) -> Result<(SettledCompile, Vec<SettledCompile>), String> {
    let acquisition = DemandAcquisition::for_entry(source_roots, duplicates)?;
    let entries = entry_files
        .iter()
        .map(|file| read_entry(file).map_err(|e| e.message().to_string()))
        .collect::<Result<Vec<_>, String>>()?;
    let shared =
        settle_shared(&acquisition, &entries, options).map_err(ResolveFailure::into_message)?;
    let settled = entries
        .iter()
        .map(|(module, _)| {
            shared_entry_settle(&shared, module).map_err(ResolveFailure::into_message)
        })
        .collect::<Result<Vec<_>, String>>()?;
    Ok(((shared.sources.clone(), shared.resolved.clone()), settled))
}

/// Observe attempts at their call sites, including repeats and failed probes.
/// The manifest records distinct facts and cannot reconstruct their order.
#[cfg(feature = "interp_test_witness")]
pub(super) fn observe_load(action: &str, subject: &str) {
    if observing_load() {
        eprintln!("[load-sequence] {action} {subject}");
    }
}

#[cfg(feature = "interp_test_witness")]
fn observing_load() -> bool {
    static ENABLED: std::sync::OnceLock<bool> = std::sync::OnceLock::new();
    *ENABLED.get_or_init(|| std::env::var("GUNBC_LOAD_SEQUENCE").as_deref() == Ok("1"))
}

/// These are ordered stage inputs and outputs. A typed item is an output of
/// the checker, not a count of how often inference visited its expression.
#[cfg(feature = "interp_test_witness")]
pub(super) fn observe_items(
    action: &str,
    module: &crate::v1_std_core::Node,
    items: &im::Vector<Rc<crate::v1_std_core::Node>>,
) {
    if observing_load() {
        for item in items {
            eprintln!("[load-sequence] {action} {}.{}", module.name, item.name);
        }
    }
}

#[cfg(feature = "interp_test_witness")]
pub(super) fn observe_graph(action: &str, graph: &v1_compiler_compile::ResolvedGraph) {
    if observing_load() {
        for module in graph.modules.iter() {
            observe_items(action, &module.module, &module.items);
        }
    }
}

/// A missing path can acquire a binding later. A located, unreadable source refuses.
pub(super) fn read_source_snapshot(path: &Path, rel: &str) -> std::io::Result<Option<String>> {
    use std::io::{Error, ErrorKind};
    #[cfg(feature = "interp_test_witness")]
    observe_load("snapshot", rel);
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
    read_set_record(if regular.is_ok() { "file" } else { "probe" }, rel);
    regular?;
    std::fs::read_to_string(path).map(Some)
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
#[derive(Default, Clone)]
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

type Members = BTreeMap<String, BTreeSet<String>>;

fn selected_roots(
    scope: &Rc<v1_compiler_infer::DeclarationScope>,
) -> Result<Option<Members>, ResolveFailure> {
    if matches!(
        &**scope,
        v1_compiler_infer::DeclarationScope::EveryDeclaration
    ) {
        return Ok(None);
    }
    let mut roots = Members::new();
    enqueue_reads(&mut roots, &demand::named_roots(scope.clone()));
    if roots.is_empty() {
        return Err(
            "a named load requires a nonempty selection of declaration paths"
                .to_string()
                .into(),
        );
    }
    Ok(Some(roots))
}

// A list literal, for example, can produce a declared type the author never
// spelled. Use the checker's exact results, including synthesized calls. An
// undetermined call, a type parameter, or a primitive is not a declaration.
fn inferred_reads(
    graph: &v1_compiler_compile::ResolvedGraph,
    excluded: BTreeMap<(String, String), Rc<SourceSpan>>,
    mut read: impl FnMut(&str, &str, &Rc<SourceSpan>),
) {
    for ((owner, name), span) in excluded {
        read(&owner, &name, &span);
    }
    for module in graph.modules.iter() {
        for item in module.items.iter() {
            super::declaration_index::for_each_node(item, &mut |node| {
                for binding in demand::checked_reads(Rc::clone(node)).iter() {
                    if let Some(member) = &binding.decl_name {
                        read(&binding.module_path, member, &node.span);
                    }
                }
            });
        }
    }
}

fn enqueue_reads(targets: &mut Members, reads: &im::Vector<Rc<demand::SourceDemand>>) {
    for request in reads {
        targets
            .entry(request.module_path.clone())
            .or_default()
            .extend(request.decl_name.clone());
    }
}

struct LookupFile {
    owner: String,
    tree: Rc<crate::v1_std_core::Node>,
    indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
}

impl LookupFile {
    // A miss may concern a borrowed parameter in a different file. The
    // parser orders declarations by start, but their spans need not cover
    // the body. Use the same extent as test_marker, up to the next head.
    fn binds(&self, name: &str, start: i64) -> bool {
        let items = &self.tree.children;
        let index = match items.binary_search_by_key(&start, |item| item.span.start) {
            Ok(i) => i,
            Err(0) => return false,
            Err(i) => i - 1,
        };
        let item = &items[index];
        if !item.params.is_empty()
            && crate::v1_compiler_infer_env::borrowed_generic_param_names(
                item.params.clone(),
                self.indices.clone(),
            )
            .contains_key(name)
        {
            return true;
        }
        Self::binds_field(item, name, start)
    }

    // The resolver walks the children of resolved type arguments, including
    // labels. In a parsed product (also a variant payload or an anonymous
    // result) field_to_child_node puts the type under inferred. Only the
    // label itself binds here, never a type use of the same spelling.
    fn binds_field(item: &Rc<crate::v1_std_core::Node>, name: &str, start: i64) -> bool {
        use crate::v1_std_core::{Connective, InferredNode};
        let mut found = false;
        super::declaration_index::for_each_node(item, &mut |n| {
            if !found && n.connective == Connective::Conj {
                found = n.children.iter().any(|field| {
                    field.inferred.is_some()
                        && field.name == name
                        && field
                            .ident_span
                            .as_ref()
                            .is_some_and(|span| span.start == start)
                });
            }
            if !found {
                if let Some(InferredNode::Resolved { node }) = n.inferred.as_deref() {
                    found = Self::binds_field(node, name, start);
                }
            }
        });
        found
    }
}

// This is evidence for a failed consultation only. Headers never supply
// bindings. A subsequent pass of the ordinary checker must read the body.
#[derive(Default)]
struct TypeLookups {
    headers: BTreeMap<String, BTreeMap<String, String>>,
    files: BTreeMap<String, LookupFile>,
    selected: BTreeMap<String, Rc<demand::ModuleSelection>>,
    excluded: BTreeMap<(String, String), Rc<SourceSpan>>,
    absent: BTreeMap<(String, i64), String>,
}

impl TypeLookups {
    fn index(
        &mut self,
        owner: &str,
        tree: &Rc<crate::v1_std_core::Node>,
        selection: &demand::ModuleSelection,
        si: Rc<HashMap<String, Rc<NewlineIndex>>>,
    ) {
        use crate::v1_std_core::ParsedModuleItemKind::ModuleItemTypeDeclaration;
        self.files.insert(
            tree.span.file.clone(),
            LookupFile {
                owner: owner.to_owned(),
                tree: tree.clone(),
                indices: si.clone(),
            },
        );
        for (name, indices) in selection.bindings.iter() {
            for index in indices.iter() {
                let item = &tree.children[*index as usize];
                if item.module_item_kind == ModuleItemTypeDeclaration {
                    self.headers.entry(name.clone()).or_default().insert(
                        owner.to_owned(),
                        crate::v1_compiler_resolve::get_item_name(item.clone(), si.clone()),
                    );
                }
            }
        }
    }

    fn miss(&mut self, owner: String, name: String, start: i64, file: String) {
        if owner.is_empty() && file == crate::v1_std_core::kernel_span(name.clone()).file {
            return;
        }
        let site = self.files.get(&file);
        if owner.is_empty() && site.is_some_and(|origin| origin.binds(&name, start)) {
            return;
        }
        let Some(headers) = self.headers.get(&name) else {
            if owner.is_empty() {
                self.absent.entry((file, start)).or_insert(name);
            }
            return;
        };
        let exact = if owner.is_empty() {
            site.map(|origin| &origin.owner)
                .filter(|module| headers.contains_key(*module))
        } else {
            Some(&owner)
        };
        for (module, declaration) in headers {
            if exact.is_some_and(|expected| expected != module) {
                continue;
            }
            if demand::declaration_was_excluded(self.selected[module].clone(), declaration.clone())
            {
                self.excluded
                    .entry((module.clone(), declaration.clone()))
                    .or_insert_with(|| {
                        Rc::new(SourceSpan {
                            file: file.clone(),
                            start,
                            end: start + 1,
                        })
                    });
            }
        }
    }
}

struct Selection {
    state: Rc<demand::ModuleSelection>,
    // These names are values in a declared reader table. A missing binding
    // must be diagnosed at that table, before the host can consult it.
    keyed_reads: BTreeMap<(String, String), Rc<crate::std_types::SourceSpan>>,
}

impl Default for Selection {
    fn default() -> Self {
        Self {
            state: demand::empty_selection(),
            keyed_reads: BTreeMap::new(),
        }
    }
}

impl Selection {
    fn request(&mut self, names: BTreeSet<String>) -> bool {
        self.state =
            demand::request_members(self.state.clone(), Rc::new(names.into_iter().collect()));
        !self.state.pending.is_empty()
    }
}

// The provider fixed point can ask for a declaration in an already
// admitted module. Keep the same worklist state between rounds. The inputs
// compiled in the previous round are immutable projections of these parses.
#[derive(Default)]
struct DeclarationWork {
    type_lookups: Rc<RefCell<TypeLookups>>,
    candidates: RefCell<BTreeMap<String, LayoutReadAnswer>>,
    selections: BTreeMap<String, Selection>,
    edges: HashSet<(String, String)>,
    acquired: AcquiredLayoutClosure,
    wire: Option<Rc<demand::WireDemands>>,
}

impl DeclarationWork {
    fn lookup(&self, name: &str, read: LayoutRead) -> LayoutReadAnswer {
        self.candidates
            .borrow_mut()
            .entry(name.to_owned())
            .or_insert_with(|| read(name))
            .clone()
    }

    fn verify_keyed_reads(&self) -> Result<(), ResolveFailure> {
        for (module, selection) in &self.selections {
            for ((owner, name), site) in &selection.keyed_reads {
                let present = self.selections.get(owner).is_some_and(|target| {
                    demand::declaration_was_selected(target.state.clone(), name.clone())
                });
                if !present {
                    let lines = &self.acquired.syntax[&self.acquired.sources[module].path].lines;
                    let at = crate::v1_std_core::render_span_location(
                        site.clone(),
                        Rc::new(im::hashmap! {
                            lines.file.clone() => lines.clone()
                        }),
                    );
                    return Err(ResolveFailure::Diagnostics(format!(
                        "{at}: declared runtime lookup requires '{owner}.{name}' outside the selected declarations"
                    )));
                }
            }
        }
        Ok(())
    }

    fn extend(
        &mut self,
        entry: &str,
        source: &Rc<SourceFile>,
        roots: &Members,
        acquisition: &DemandAcquisition,
        frontend: &mut BatchFrontend,
    ) -> Result<AcquiredLayoutClosure, ResolveFailure> {
        let mut queue = VecDeque::new();
        let read: LayoutRead = &|name| acquisition.read(name);
        if self.acquired.sources.is_empty() {
            self.acquired
                .sources
                .insert(entry.to_owned(), source.clone());
            self.selections.entry(entry.to_owned()).or_default();
            queue.push_back(entry.to_owned());
        }
        for (module, names) in roots {
            if !self.acquired.sources.contains_key(module) {
                let Some(snapshot) = self.lookup(module, read)? else {
                    return Err(format!("no source for selected module '{module}'").into());
                };
                self.acquired.sources.insert(module.clone(), snapshot);
            }
            if self
                .selections
                .entry(module.clone())
                .or_default()
                .request(names.clone())
                && !queue.contains(module)
            {
                queue.push_back(module.clone());
            }
        }
        let mut known: HashSet<_> = self.acquired.sources.keys().cloned().collect();
        let mut queued: HashSet<_> = queue.iter().cloned().collect();
        let mut changed = BTreeSet::new();
        while let Some(module) = queue.pop_front() {
            queued.remove(&module);
            let source = self.acquired.sources[&module].clone();
            let first = !self.acquired.syntax.contains_key(&source.path);
            let parsed = frontend.parse(&source);
            let tree = parsed.tree().map_err(ResolveFailure::Diagnostics)?;
            let mut targets = Members::new();
            let si = Rc::new(im::hashmap! { parsed.lines.file.clone() => parsed.lines.clone() });
            let scope = self.selections.get_mut(&module).unwrap();
            if first {
                scope.state = demand::bind_module_headers(
                    scope.state.clone(),
                    module.clone(),
                    tree.children.clone(),
                    si.clone(),
                );
                self.type_lookups
                    .borrow_mut()
                    .index(&module, &tree, &scope.state, si.clone());
                self.acquired
                    .admitted
                    .push((module.clone(), source.path.clone()));
                self.acquired
                    .syntax
                    .insert(source.path.clone(), parsed.clone());
            }
            let step = demand::next_declaration_batch(scope.state.clone());
            scope.state = step.selection.clone();
            self.type_lookups
                .borrow_mut()
                .selected
                .insert(module.clone(), scope.state.clone());
            let batch = &step.indices;
            if first || !batch.is_empty() {
                changed.insert(module.clone());
            }
            let mut references = im::Vector::new();
            let local_names = scope.state.bindings.clone();
            if first {
                self.acquired.imports.extend(
                    tree.params
                        .iter()
                        .map(|i| (source.path.clone(), i.name.clone())),
                );
            }
            let mut wire = Rc::new(im::Vector::new());
            if !batch.is_empty() {
                let items = batch
                    .iter()
                    .map(|&i| {
                        let item = &tree.children[i as usize];
                        #[cfg(feature = "interp_test_witness")]
                        observe_load("expand", &format!("{module}.{}", item.name));
                        item.clone()
                    })
                    .collect();
                let part = parsed
                    .with_items(items)
                    .map_err(ResolveFailure::Diagnostics)?;
                let refs = part
                    .references(&module, &known)
                    .map_err(ResolveFailure::Diagnostics)?;
                let reads = demand::declaration_reads(
                    module.clone(),
                    part.tree()
                        .map_err(ResolveFailure::Diagnostics)?
                        .children
                        .clone(),
                    Rc::new(refs.positions.callees.iter().cloned().collect()),
                    Rc::new(refs.cast_targets.iter().cloned().collect()),
                    si.clone(),
                );
                enqueue_reads(&mut targets, &reads.sources);
                wire = reads.wire.clone();
                for op in reads.operations.iter() {
                    if let Some(owner) = acquisition.operation_owner(&op.path)? {
                        targets.entry(owner).or_default().extend(op.service.clone());
                    }
                }
                references = refs
                    .bare
                    .iter()
                    .chain(refs.authored_types.iter())
                    .chain(refs.positions.undotted.iter())
                    .chain(refs.positions.dotted_heads.iter())
                    .cloned()
                    .collect();
                let declared = local_names.keys().cloned().collect();
                super::for_each_reference_target(
                    &refs,
                    &declared,
                    |name| known.contains(name) || !matches!(self.lookup(name, read), Ok(None)),
                    |owner, tail| {
                        let Some(owner) = owner else {
                            targets
                                .entry(module.clone())
                                .or_default()
                                .insert(tail.join("."));
                            return;
                        };
                        let names = targets.entry(owner).or_default();
                        for end in 1..=tail.len() {
                            names.insert(tail[..end].join("."));
                        }
                    },
                );
                // A local key does not form a module edge. It still names
                // a declaration, exactly as a handler at a full path does.
                for key in &refs.declared_keys {
                    let (owner, member) = key.name.rsplit_once('.').unwrap_or((&module, &key.name));
                    targets
                        .entry(owner.to_owned())
                        .or_default()
                        .insert(member.to_owned());
                    self.selections
                        .get_mut(&module)
                        .unwrap()
                        .keyed_reads
                        .insert((owner.to_owned(), member.to_owned()), key.span.clone());
                }
            }
            if first || !wire.is_empty() {
                let batch = demand::wire_reads(
                    self.wire.take().unwrap_or_else(demand::empty_wire_demands),
                    module.clone(),
                    if first {
                        tree.children.clone()
                    } else {
                        Rc::new(im::Vector::new())
                    },
                    wire,
                    si.clone(),
                );
                self.wire = Some(batch.index.clone());
                enqueue_reads(&mut targets, &batch.sources);
            }
            let visible = demand::visible_reads(
                module.clone(),
                tree.params.clone(),
                first,
                local_names,
                Rc::new(references),
                step.forwarded.clone(),
                si,
            );
            enqueue_reads(&mut targets, &visible);
            for (owner, members) in targets {
                let fresh = !known.contains(&owner);
                if fresh {
                    let Some(snapshot) = self.lookup(&owner, read)? else {
                        continue;
                    };
                    known.insert(owner.clone());
                    self.acquired.sources.insert(owner.clone(), snapshot);
                }
                if owner != module
                    && !tree.params.iter().any(|i| i.name == owner)
                    && self.edges.insert((source.path.clone(), owner.clone()))
                {
                    self.acquired
                        .reference_demands
                        .push((source.path.clone(), owner.clone()));
                }
                let requested = self
                    .selections
                    .entry(owner.clone())
                    .or_default()
                    .request(members);
                if (fresh || requested) && queued.insert(owner.clone()) {
                    queue.push_back(owner);
                }
            }
        }
        self.verify_keyed_reads()?;
        for module in changed {
            let source = &self.acquired.sources[&module];
            let parsed = frontend.parse(source);
            let tree = parsed.tree().map_err(ResolveFailure::Diagnostics)?;
            let items = demand::project_declarations(
                self.selections[&module].state.clone(),
                tree.children.clone(),
            );
            self.acquired.syntax.insert(
                source.path.clone(),
                parsed
                    .with_items((*items).clone())
                    .map_err(ResolveFailure::Diagnostics)?,
            );
        }
        Ok(self.acquired.clone())
    }
}

// The equivalence fixtures supply a resolved, in-memory population. Reuse the
// entry loader for the slice and keep the original nodes for the comparison.
#[cfg(test)]
pub(super) fn fixture_projection(
    modules: &im::Vector<Rc<crate::v1_compiler_resolve::ResolvedModule>>,
    requested: &[&str],
    indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> Rc<im::Vector<Rc<crate::v1_compiler_resolve::ResolvedModule>>> {
    use crate::v1_std_core::authored_name_at;
    let session = DemandAcquisition::for_entry(&[], CustomRootDuplicate::Refuse).unwrap();
    let mut roots = Members::new();
    for resolved in modules {
        let node = &resolved.module;
        let owner = authored_name_at(indices.clone(), node.clone());
        let file = &node.span.file;
        let source = Rc::new(SourceFile {
            path: file.clone(),
            content: indices[file]
                .char_codes
                .iter()
                .map(|c| char::from_u32(*c as u32).unwrap())
                .collect(),
        });
        session
            .reads
            .borrow_mut()
            .insert(owner.clone(), (Ok(Some(source)), ReadFacts::default()));
        for item in node.children.iter() {
            let name = authored_name_at(indices.clone(), item.clone());
            if requested.contains(&name.as_str())
                || requested.contains(&format!("{owner}.{name}").as_str())
            {
                roots.entry(owner.clone()).or_default().insert(name);
            }
        }
    }
    let mut work = DeclarationWork::default();
    let entry = roots.keys().next().expect("a fixture needs a root");
    let source = session.read(entry).unwrap().unwrap();
    work.extend(
        entry,
        &source,
        &roots,
        &session,
        &mut session.frontend.borrow_mut(),
    )
    .unwrap_or_else(|e| panic!("{}", e.into_message()));
    Rc::new(
        modules
            .iter()
            .filter_map(|resolved| {
                let owner = authored_name_at(indices.clone(), resolved.module.clone());
                let selection = work.selections.get(&owner)?;
                let mut projected = resolved.clone();
                let node = Rc::make_mut(&mut Rc::make_mut(&mut projected).module);
                node.children =
                    demand::project_declarations(selection.state.clone(), node.children.clone());
                Some(projected)
            })
            .collect(),
    )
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

    /// An OperationRef supplies a file, not a module. Read its declared
    /// name and check the layout in the usual direction. Custom files
    /// already supplied their owners when the root was admitted.
    fn operation_owner(&self, file: &str) -> Result<Option<String>, String> {
        if let Some((owner, _)) = self.custom.iter().find(|(_, src)| src.path == file) {
            return Ok(Some(owner.clone()));
        }
        let path = Path::new(file);
        if !file.ends_with(".dag")
            || file.split('/').any(|part| matches!(part, "" | "." | ".."))
            || !LAYOUT_GOVERNED_ROOTS
                .iter()
                .any(|root| path.starts_with(root))
        {
            return Ok(None);
        }
        let abs = workspace_root().join(path);
        if !self.source_roots.iter().any(|root| {
            source_root_is_governed_layout(root)
                && under_source_roots(std::slice::from_ref(root), &abs)
        }) {
            return Ok(None);
        }
        for (owner, (answer, facts)) in self.reads.borrow().iter() {
            if matches!(answer, Ok(Some(source)) if source.path == file) {
                read_set_replay(facts);
                return Ok(Some(owner.clone()));
            }
        }
        let (snapshot, facts) = with_read_facts(|| read_source_snapshot(&abs, file));
        let Some(content) =
            snapshot.map_err(|err| format!("cannot read operation file {file}: {err}"))?
        else {
            return Ok(None);
        };
        let owner = extract_module_path(&content)
            .ok_or_else(|| format!("operation file {file} declares no module"))?;
        if module_storage_relative(&owner)? != file {
            return Err(format!(
                "operation file {file} declares a misplaced module {owner}"
            ));
        }
        // Preserve custom-root precedence and duplicate checking. In the
        // unambiguous case, share this very snapshot with normal acquisition.
        if !self.custom.contains_key(&owner) {
            let source = Rc::new(SourceFile {
                path: file.into(),
                content,
            });
            self.reads
                .borrow_mut()
                .entry(owner.clone())
                .or_insert((Ok(Some(source)), facts));
        }
        Ok(Some(owner))
    }

    pub(crate) fn read(&self, name: &str) -> LayoutReadAnswer {
        #[cfg(feature = "interp_test_witness")]
        observe_load("lookup", name);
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
        self.build_demand_acquired_index_for_entries(
            &[(module.to_string(), source.clone())],
            providers,
        )
    }

    /// The acquired index for one or more entry seeds: each entry in the order given, then every
    /// acquired provider that is not itself an entry.
    fn build_demand_acquired_index_for_entries(
        &self,
        entries: &[(String, Rc<SourceFile>)],
        providers: &[String],
    ) -> Result<Rc<MultiEntryIndex>, ResolveFailure> {
        let mut seeds = entries.to_vec();
        for provider in providers {
            if !entries.iter().any(|(module, _)| module == provider) {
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
        self.index_from_closure(closure)
    }

    fn index_from_closure(
        &self,
        closure: AcquiredLayoutClosure,
    ) -> Result<Rc<MultiEntryIndex>, ResolveFailure> {
        super::pre_entry_phase::record_demand_acquired_modules(closure.sources.len());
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
            &[(module.to_string(), source.clone())],
            &options,
            |_| {},
            |sources, options, syntax| {
                self.frontend
                    .borrow()
                    .compile_acquired(sources, options, syntax)
            },
        )
        .map(|(sources, resolved, _)| (sources, resolved))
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

    fn settle_with(
        &self,
        entries: &[(String, Rc<SourceFile>)],
        options: &Rc<CompilePipelineOptions>,
        observe_authored: impl FnOnce(&[Rc<SourceFile>]),
        resolve: impl FnMut(
            &[Rc<SourceFile>],
            Rc<CompilePipelineOptions>,
            &ParsedSources,
        ) -> Rc<ResolvedPipelineResult>,
    ) -> Result<IndexedSettle, ResolveFailure> {
        use super::entry_resolve::provider_closure_of;
        use super::provider_acquire::PoolAnswer;
        // The running-program closure handed to every round is THIS
        // acquisition's admitted result (see `admitted_program_closure`),
        // recomputed per round against the index the round compiles against.
        // A refusal hands an empty closure, which makes the synthesized
        // subject row REFUSE -- the consumer then refuses by name rather than
        // evaluating an authored placeholder (P1-4 of
        // gunbc.plans.interpreter_back_doors::running-program-closure-is-compiler-generated).
        let (module, source) = match entries {
            [(module, source), ..] => (module.as_str(), source),
            [] => return Err("a settle names at least one entry".to_string().into()),
        };
        let entry_path = source.path.clone();
        let roots = selected_roots(&options.declaration_scope)?;
        if roots.is_some() && entries.len() > 1 {
            return Err(format!(
                "SharedSettleUnderDeclarationScope: {} entries were handed one settle, but a \
                 declaration-scoped settle acquires declarations for one entry's roots; settle \
                 each entry alone",
                entries.len()
            )
            .into());
        }
        let mut work = DeclarationWork::default();
        let type_lookups = work.type_lookups.clone();
        let extend = |work: &mut DeclarationWork, roots: &Members| {
            super::pre_entry_phase::mark_demand_acquired_path();
            let closure = super::pre_entry_phase::timed(
                "demand_layout_acquire",
                super::pre_entry_phase::PhaseScale::Closure,
                || work.extend(module, source, roots, self, &mut self.frontend.borrow_mut()),
            )?;
            self.index_from_closure(closure)
        };
        let index = RefCell::new(match &roots {
            Some(roots) => extend(&mut work, roots)?,
            None => self.build_demand_acquired_index_for_entries(entries, &[])?,
        });
        let mut resolve = resolve;
        let mut inferred = BTreeSet::<String>::new();
        let resolve_round = |files: &[Rc<SourceFile>]| -> Rc<ResolvedPipelineResult> {
            let options = match self.admitted_program_closure(&entry_path) {
                Ok(closure) => Rc::new(CompilePipelineOptions {
                    program_source_closure: Rc::new(closure.into()),
                    ..(&**options).clone()
                }),
                Err(cause) => {
                    eprintln!("gunbc: running-program closure refused: {cause}");
                    Rc::new(CompilePipelineOptions {
                        program_source_closure: Rc::new(im::Vector::new()),
                        ..(&**options).clone()
                    })
                }
            };
            let run = || resolve(files, options, &index.borrow().acquired_syntax);
            if roots.is_some() {
                let lookups = type_lookups.clone();
                crate::v1_rt::with_type_lookup_receiver(
                    Rc::new(move |owner, name, start, file| {
                        lookups.borrow_mut().miss(owner, name, start, file)
                    }),
                    run,
                )
            } else {
                run()
            }
        };
        let entry_files =
            |acquired: &MultiEntryIndex| -> Result<Vec<Rc<SourceFile>>, ResolveFailure> {
                if roots.is_some() {
                    // The queue already followed implicit as well as authored edges.
                    // A second walk through imports would drop implicit-only providers.
                    let mut files: Vec<_> = acquired.source_files.values().cloned().collect();
                    files.sort_by(|a, b| a.path.cmp(&b.path));
                    Ok(files)
                } else {
                    // Every entry's closure, in entry order, each path once: one entry's closure is
                    // exactly the solo closure.
                    let mut files: Vec<Rc<SourceFile>> = Vec::new();
                    let mut seen: HashSet<String> = HashSet::new();
                    for (entry, _) in entries {
                        for file in provider_closure_of(acquired, entry)
                            .map_err(|e| format!("entry {entry}: {e:?}"))?
                        {
                            if seen.insert(file.path.clone()) {
                                files.push(file);
                            }
                        }
                    }
                    Ok(files)
                }
            };
        let sources = entry_files(&index.borrow())?;
        observe_authored(&sources);
        // Provider demands are already declaration references. Extend only
        // for fresh identities. The existing judge diagnoses a missing or
        // refused provider once no requested declaration can be added.
        let extend_scoped =
            |demands: &super::provider_acquire::ProviderDemands,
             graph: &v1_compiler_compile::ResolvedGraph| {
                if roots.is_none() {
                    return Ok(None);
                }
                let mut extra = Members::new();
                // Every retry adds an exact, previously unrequested identity.
                // Record the site before extending. A second miss must refuse
                // there, never widen the request or spin the provider loop.
                let mut missing = None;
                let (excluded, absent) = {
                    let mut lookups = type_lookups.borrow_mut();
                    (
                        std::mem::take(&mut lookups.excluded),
                        std::mem::take(&mut lookups.absent),
                    )
                };
                inferred_reads(graph, excluded, |owner, name, span| {
                    if let Some(selection) = work.selections.get(owner) {
                        if !demand::declaration_was_excluded(
                            selection.state.clone(),
                            name.to_owned(),
                        ) {
                            return;
                        }
                    }
                    // A kernel-backed type can be synthesized even in a
                    // standalone source root with no declaration provider.
                    // Establish absence through the same recorded layout
                    // lookup. A failed read is never evidence of absence.
                    else {
                        match work.lookup(owner, &|module| self.read(module)) {
                            Ok(None) => return,
                            Err(error) => {
                                missing.get_or_insert(error);
                                return;
                            }
                            Ok(Some(_)) => {}
                        }
                    }
                    let key = format!("{owner}.{name}");
                    if inferred.contains(&key) {
                        missing.get_or_insert_with(|| {
                            let si = work.acquired.syntax.get(&span.file)
                                .map(|parsed| im::hashmap!{parsed.lines.file.clone() => parsed.lines.clone()})
                                .unwrap_or_default();
                            let location = crate::v1_std_core::render_span_location(span.clone(), Rc::new(si));
                            format!("{location}: inference requires excluded declaration '{key}'")
                        });
                    } else {
                        extra
                            .entry(owner.to_owned())
                            .or_default()
                            .insert(name.to_owned());
                    }
                });
                if let Some(cause) = missing {
                    return Err(ResolveFailure::Diagnostics(cause));
                }
                for (owner, names) in &extra {
                    for name in names {
                        let key = format!("{owner}.{name}");
                        #[cfg(feature = "interp_test_witness")]
                        observe_load("inferred", &key);
                        inferred.insert(key);
                    }
                }
                for demand in demands.iter() {
                    let owner = &demand.declaration.module_path;
                    let member = &demand.declaration.decl_name;
                    if let Some(selection) = work.selections.get(owner) {
                        if !demand::needs_generated_provider(
                            selection.state.clone(),
                            member.clone(),
                        ) {
                            continue;
                        }
                    } else if !matches!(work.lookup(owner, &|name| self.read(name)), Ok(Some(_))) {
                        continue;
                    }
                    extra
                        .entry(owner.clone())
                        .or_default()
                        .insert(member.clone());
                }
                if extra.is_empty() {
                    if let Some(((file, start), name)) = absent.into_iter().next() {
                        // Keep the checker's own refusal, including any other diagnostics.
                        if !graph
                            .diagnostics
                            .iter()
                            .any(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
                        {
                            let si = work.acquired.syntax.get(&file)
                                .map(|parsed| im::hashmap!{parsed.lines.file.clone() => parsed.lines.clone()})
                                .unwrap_or_default();
                            let span = Rc::new(SourceSpan {
                                file,
                                start,
                                end: start + 1,
                            });
                            let error = crate::v1_std_core::make_error_node(
                                Rc::new(crate::v1_std_core::CompilerDiagnostic::UnresolvedType {
                                    name,
                                    span,
                                }),
                                module.to_owned(),
                            );
                            return Err(ResolveFailure::Diagnostics(format_error_node(
                                &error,
                                &Rc::new(si),
                            )));
                        }
                    }
                    return Ok(None);
                }
                let fresh = extend(&mut work, &extra)?;
                let sources = entry_files(&fresh)?;
                *index.borrow_mut() = fresh;
                Ok(Some(sources))
            };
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
            if roots.is_some() {
                return Err(format!(
                    "provider outside the selected declarations: {}",
                    outside.join(", ")
                )
                .into());
            }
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
            let fresh = self.build_demand_acquired_index_for_entries(entries, &providers)?;
            let mut sources = entry_files(&fresh)?;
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
        let (sources, resolved) = super::provider_acquire::compile_to_provider_fixed_point_with(
            sources,
            resolve_round,
            extend_scoped,
            &pool,
            &|name| provider_closure_of(&index.borrow(), name),
            &rebuild,
        )?;
        let settled_index = index.borrow().clone();
        Ok((sources, resolved, settled_index))
    }

    pub(super) fn resolve(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        functions: &[impl AsRef<str>],
    ) -> Result<ResolvedEntry, EntryResolveRefusal> {
        let roots: Vec<_> = functions
            .iter()
            .map(|f| {
                let name = f.as_ref();
                if name.contains('.') {
                    name.to_owned()
                } else {
                    format!("{module}.{name}")
                }
            })
            .collect();
        self.resolve_roots(module, source, &roots)
    }

    fn resolve_roots(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        roots: &[String],
    ) -> Result<ResolvedEntry, EntryResolveRefusal> {
        let scope = if roots.is_empty() {
            v1_compiler_infer::DeclarationScope::EveryDeclaration
        } else {
            v1_compiler_infer::DeclarationScope::ReachableFrom {
                requested: Rc::new(roots.iter().cloned().collect()),
            }
        };
        #[cfg(feature = "interp_test_witness")]
        match &scope {
            v1_compiler_infer::DeclarationScope::EveryDeclaration => observe_load("all", module),
            v1_compiler_infer::DeclarationScope::ReachableFrom { requested } => {
                for name in requested.iter() {
                    observe_load("root", name);
                }
            }
        }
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
        let mut entry = resolved_entry(sources, resolved)?;
        if !roots.is_empty() {
            self.frontend
                .borrow()
                .record_omissions(&mut entry, |file| self.operation_owner(file))
                .map_err(|message| EntryResolveRefusal::ClosureDiagnostics { message })?;
        }
        Ok(entry)
    }

    pub(super) fn resolve_path(
        &self,
        path: &str,
        functions: &[impl AsRef<str>],
    ) -> Result<ResolvedEntry, EntryResolveRefusal> {
        let (module, source) = read_entry(path)?;
        self.resolve(&module, &source, functions)
    }

    // Only data declarations can supply a live-tree disposition or a wire row.
    // If the full parse failed, keep discovery's head and diagnostic path.
    pub(super) fn needs_source_policy(&self, source: &Rc<SourceFile>) -> bool {
        self.frontend
            .borrow_mut()
            .parse(source)
            .tree()
            .map_or(true, |tree| {
                tree.children.iter().any(|item| {
                    item.module_item_kind
                        == crate::v1_std_core::ParsedModuleItemKind::ModuleItemDataValue
                })
            })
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
        // Labels select distinct functions later. Source requests have
        // only two identities per module: its file and its descendants.
        let mut files = HashSet::new();
        let mut subtrees = HashSet::new();
        for scope in scopes {
            let name = scope.module_segments.join(".");
            if !name.is_empty() && files.insert(&scope.module_segments) {
                if let Some(source) = self.read(&name)? {
                    admit_claim_candidate(&mut candidates, name.clone(), source)?;
                }
            }
            if scope.beneath && subtrees.insert(&scope.module_segments) {
                for (module, source) in layout_modules_beneath(&self.source_roots, &name)? {
                    admit_claim_candidate(&mut candidates, module, source)?;
                }
            }
        }
        for (module, source) in &self.custom {
            admit_claim_candidate(&mut candidates, module.clone(), source.clone())?;
        }
        let selected = candidates
            .into_iter()
            .filter(|(module, _)| module_selected(module))
            .collect();
        Ok(selected)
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
            let rel = super::module_index_path_key(path);
            let content = acquired
                .read()
                .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
            if !acquired.is_derived() {
                read_set_record_consumed(&rel, &content);
            }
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
            let content = acquired
                .read()
                .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
            if !acquired.is_derived() {
                read_set_record_consumed(&rel, &content);
            }
            let Some(name) = extract_module_path(&content) else {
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
                if existing.path != src.path {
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
            }
            by_module.insert(name, src);
        }
    }
    Ok(by_module)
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
    for root in source_roots {
        let held = if source_root_is_governed_layout(root) {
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
            Some(first) if first.path == held.path => {}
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
    if !admit(&dir) {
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
    source_roots.iter().any(|root| {
        let anchored = super::anchor_source_root(root);
        let root_path = Path::new(&anchored);
        let root_abs = if root_path.is_absolute() {
            root_path.to_path_buf()
        } else {
            ws.join(root_path)
        };
        abs.starts_with(&root_abs)
    })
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
    // THE READ-SET RECEIPT records each fact once, in arrival order, as `<kind> <path>`; with no
    // destination it writes nothing (the control: no file appears). The destination is passed in, so
    // this test never sets GUNBC_READ_SET_OUT and cannot race a sibling test's acquisition.
    #[test]
    fn read_set_receipt_records_each_fact_once_and_only_when_asked() {
        let dir = std::env::temp_dir().join(format!("gunbc-read-set-{}", std::process::id()));
        std::fs::create_dir_all(&dir).expect("temp dir");
        let out = dir.join("read-set.txt");
        let _ = std::fs::remove_file(&out);
        let dest = Some(out.to_string_lossy().into_owned());
        super::read_set_record_to(None, "file", "dag/never/recorded.dag", None);
        super::read_set_record_to(Some(String::new()), "file", "dag/never/recorded.dag", None);
        assert!(!out.exists(), "no destination must write nothing");
        super::read_set_record_to(dest.clone(), "file", "dag/a.dag", None);
        super::read_set_record_to(dest.clone(), "probe", "dag/b.dag", None);
        super::read_set_record_to(dest.clone(), "file", "dag/a.dag", None);
        super::read_set_record_to(dest, "dir", "dag/gunbc/rung_drop", None);
        let text = std::fs::read_to_string(&out).expect("receipt written");
        assert_eq!(
            text,
            "file dag/a.dag\nprobe dag/b.dag\ndir dag/gunbc/rung_drop\n"
        );
        let _ = std::fs::remove_dir_all(&dir);
    }

    use super::{
        demand_acquired_entries_shared, demand_acquired_entry_resolved, read_derived_roster_module,
        resolve_entry_graph_demand_acquired, CustomRootDuplicate, CustomRootPopulation,
        DemandAcquisition, ResolvedPipelineResult,
    };
    use crate::source_layout_seed_projection_generated::LAYOUT_GOVERNED_ROOTS;
    use crate::v1_compiler_compile;
    use std::fs;
    use std::path::{Path, PathBuf};
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static FIXTURE: AtomicUsize = AtomicUsize::new(0);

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

    fn fixture_dir_under(root: &Path) -> PathBuf {
        let dir = root.join("target").join(format!(
            "gunbc-demand-acquire-{}-{}",
            std::process::id(),
            FIXTURE.fetch_add(1, Ordering::Relaxed)
        ));
        fs::create_dir_all(&dir).expect("fixture dir");
        dir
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
        let (sources, settled, _) = session
            .settle_with(
                &[("probe".to_string(), source.clone())],
                &options,
                |_| {},
                |files, options, _| {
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

    /// ONE SETTLE FOR TWO ENTRIES GIVES EACH ENTRY ITS OWN SOLO COMPILE. The crossing entry demands a
    /// generated provider (dag/std/coercion.dag) its authored closure lacks; the plain entry does not.
    /// Settled together, each entry's closure (in order), diagnostics and module set equal its solo
    /// settle's, and the provider joins the crossing entry's closure only -- the union holds it, so an
    /// entry closure read off the union rather than grown by the entry's own provider fixed point would
    /// carry it into the plain entry. The plain entry's emitted Rust is compared byte for byte. CONTROL:
    /// the union's own closure and emission differ from the plain entry's, so the equalities can go red.
    #[test]
    fn a_shared_settle_gives_each_entry_its_own_solo_compile() {
        let ws = crate::cli_run::process_workspace_root();
        let entry = |path: &str| ws.join(path).to_string_lossy().to_string();
        let crossing = entry("dag/test/fixture/host_text_crossing_only.dag");
        let plain = entry("dag/test/fixture/shared_front_end_plain_entry.dag");
        let roots = vec![entry("dag"), entry("src/v2")];
        let options = v1_compiler_compile::default_compile_pipeline_options();
        let solo: Vec<_> = [&crossing, &plain]
            .iter()
            .map(|e| {
                demand_acquired_entry_resolved(
                    &roots,
                    e,
                    CustomRootDuplicate::FirstRootWins,
                    options.clone(),
                )
                .expect("a solo settle")
            })
            .collect();
        let ((union_sources, union_resolved), shared) = demand_acquired_entries_shared(
            &roots,
            &[crossing.clone(), plain.clone()],
            CustomRootDuplicate::FirstRootWins,
            options.clone(),
        )
        .expect("the shared settle");
        let paths = |v: &[Rc<v1_compiler_compile::SourceFile>]| {
            v.iter().map(|s| s.path.clone()).collect::<Vec<_>>()
        };
        let diagnostics = |r: &ResolvedPipelineResult| {
            let mut out: Vec<String> = r
                .diagnostics
                .iter()
                .map(|d| crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()))
                .collect();
            out.sort();
            out
        };
        let modules = |r: &ResolvedPipelineResult| {
            let mut out: Vec<String> = r
                .graph
                .as_ref()
                .expect("a settled graph")
                .modules
                .iter()
                .map(|m| m.module.span.file.to_string())
                .collect();
            out.sort();
            out
        };
        let emitted = |r: Rc<ResolvedPipelineResult>| {
            v1_compiler_compile::emit_resolved_for_target(
                r,
                crate::v1_compiler_artifact::RenderTarget::Rust,
            )
            .files
            .iter()
            .map(|f| (f.path.to_string(), f.content.clone()))
            .collect::<std::collections::BTreeMap<_, _>>()
        };
        for ((solo_sources, solo_resolved), (shared_sources, shared_resolved)) in
            solo.iter().zip(&shared)
        {
            assert_eq!(
                paths(solo_sources),
                paths(shared_sources),
                "closure, in order"
            );
            assert_eq!(diagnostics(solo_resolved), diagnostics(shared_resolved));
            assert_eq!(modules(solo_resolved), modules(shared_resolved));
        }
        let has_route = |v: &[Rc<v1_compiler_compile::SourceFile>]| {
            v.iter().any(|s| s.path == "dag/std/coercion.dag")
        };
        assert!(
            has_route(&shared[0].0),
            "the crossing entry acquires its provider"
        );
        assert!(
            !has_route(&shared[1].0),
            "the plain entry does not inherit it"
        );
        assert!(has_route(&union_sources), "the union holds it");
        assert_eq!(emitted(solo[1].1.clone()), emitted(shared[1].1.clone()));
        assert_ne!(paths(&union_sources), paths(&solo[1].0), "control: closure");
        assert_ne!(
            emitted(union_resolved),
            emitted(solo[1].1.clone()),
            "control: emission"
        );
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
    fn selected_and_full_graphs_evaluate_the_same_reached_declarations() {
        let (dir, root, entry) = qualified_fixture(
            "consumer",
            "fn main() -> Bool { qp.lib.twice(x: qp.lib.base) == 6 }\n\nfn unused() -> Int { 0 }\n",
        );
        let roots = [root];
        let (full, full_lines) = resolve_entry_graph_demand_acquired(&roots, &entry).unwrap();
        let (selected, selected_lines) =
            super::resolve_entry_graph_demand_acquired_scoped(&roots, &entry, &["main".into()])
                .unwrap();
        fs::remove_dir_all(dir).unwrap();
        let item = |graph: &v1_compiler_compile::ResolvedGraph, owner: &str, name: &str| {
            graph
                .modules
                .iter()
                .find(|m| m.type_env.module_path == owner)
                .and_then(|m| m.items.iter().find(|item| item.name == name))
                .cloned()
        };
        for (owner, name) in [
            ("qp.consumer", "main"),
            ("qp.lib", "twice"),
            ("qp.lib", "base"),
        ] {
            let expected = item(&full, owner, name).unwrap();
            let actual = item(&selected, owner, name).unwrap();
            assert_eq!(
                actual.type_annotation, expected.type_annotation,
                "{owner}.{name}"
            );
            assert_eq!(actual.inferred, expected.inferred, "{owner}.{name}");
            let full_body = expected.body.as_ref().expect("full typed body");
            let selected_body = actual.body.as_ref().expect("selected typed body");
            assert_eq!(selected_body, full_body, "{owner}.{name}");
        }
        assert!(item(&full, "qp.consumer", "unused").is_some());
        assert!(item(&selected, "qp.consumer", "unused").is_none());
        let expected = main_value(&full, full_lines);
        assert_eq!(expected, "Bool(true)");
        assert_eq!(main_value(&selected, selected_lines), expected);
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
        let variant: Vec<_> = stamped
            .iter()
            .filter(|(name, _)| name == "qp.lib.Color.Red")
            .collect();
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
            assert_eq!(d.module_path, "qp.lib");
            assert_eq!(d.decl_name, "Color");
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
