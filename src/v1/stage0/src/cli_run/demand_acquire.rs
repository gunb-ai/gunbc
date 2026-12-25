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
use crate::v1_interpreter::{ServiceCoverage, ServiceCoverageByFile};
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
    pub service_coverage: ServiceCoverageByFile,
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
        service_coverage: ServiceCoverageByFile::new(),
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
struct AcquiredLayoutClosure {
    service_coverage: ServiceCoverageByFile,
    implicit_edges: BTreeSet<(String, String)>,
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

#[derive(Default)]
struct DeclarationSelection {
    whole: bool,
    service_catalog: bool,
    queried_services: BTreeSet<String>,
    names: BTreeSet<String>,
    bindings: std::collections::HashMap<String, Vec<usize>>,
    declared: BTreeSet<String>,
    expanded: BTreeSet<usize>,
}

impl DeclarationSelection {
    fn request(&mut self, incoming: ModuleRequest) -> bool {
        if self.whole {
            return false;
        }
        if incoming.whole {
            self.whole = true;
            return true;
        }
        self.queried_services.extend(incoming.queried_services);
        let catalog_changed = incoming.service_catalog && !self.service_catalog;
        self.service_catalog |= incoming.service_catalog;
        let before = self.names.len();
        self.names
            .extend(incoming.members.into_iter().filter(|name| {
                self.bindings.is_empty()
                    || self
                        .bindings
                        .get(name)
                        .is_some_and(|items| items.iter().any(|idx| !self.expanded.contains(idx)))
            }));
        catalog_changed || self.names.len() != before
    }

    fn next_items(
        &mut self,
        parsed: &ParsedSource,
        module: &str,
    ) -> Result<im::Vector<Rc<crate::v1_std_core::Node>>, ResolveFailure> {
        let tree = parsed.tree().map_err(ResolveFailure::Diagnostics)?;
        let mut selected = BTreeSet::new();
        if self.whole {
            selected.extend(0..tree.children.len());
        } else {
            if self.bindings.is_empty() {
                self.declared = super::collect_module_decl_names(&tree)
                    .into_iter()
                    .collect();
                let si = Rc::new(im::hashmap! {parsed.lines.file.clone() => parsed.lines.clone()});
                for (idx, item) in tree.children.iter().enumerate() {
                    for name in
                        crate::v1_compiler_resolve::get_declared_names(item.clone(), si.clone())
                            .iter()
                    {
                        self.bindings.entry(name.clone()).or_default().push(idx);
                    }
                    if v1_compiler_infer::acquisition_runtime_root(
                        module.to_owned(),
                        tree.clone(),
                        item.clone(),
                        si.clone(),
                    ) {
                        selected.insert(idx);
                    }
                }
            }
            if self.service_catalog {
                selected.extend(tree.children.iter().enumerate().filter_map(|(i, item)| {
                    (item.module_item_kind
                        == crate::v1_std_core::ParsedModuleItemKind::ModuleItemService)
                        .then_some(i)
                }));
            }
            for name in std::mem::take(&mut self.names) {
                if let Some(indices) = self.bindings.get(&name) {
                    selected.extend(indices.iter().copied());
                }
            }
            if selected.iter().any(|idx| {
                tree.children[*idx].module_item_kind
                    == crate::v1_std_core::ParsedModuleItemKind::ModuleItemService
            }) {
                let si = Rc::new(im::hashmap! {parsed.lines.file.clone() => parsed.lines.clone()});
                selected.extend(tree.children.iter().enumerate().filter_map(|(idx, item)| {
                    v1_compiler_infer::service_mock_binding(tree.clone(), item.clone(), si.clone())
                        .then_some(idx)
                }));
            }
        }
        let items = selected
            .into_iter()
            .filter(|idx| self.expanded.insert(*idx))
            .map(|idx| tree.children[idx].clone())
            .collect();
        Ok(items)
    }
}

pub(super) fn entry_function_identity(module: &str, name: &str) -> String {
    if name.contains('.') {
        name.to_owned()
    } else {
        format!("{module}.{name}")
    }
}

type DeclarationRoots = std::collections::BTreeMap<String, BTreeSet<String>>;

fn close_over_layout(
    seeds: Vec<(String, Rc<SourceFile>)>,
    read: LayoutRead,
    custom_owners: &std::collections::HashMap<String, String>,
    frontend: &mut BatchFrontend,
    requested: Option<&DeclarationRoots>,
) -> Result<AcquiredLayoutClosure, ResolveFailure> {
    let mut index: ModuleSourceIndex = seeds.iter().cloned().collect();
    let mut pending = std::collections::BTreeMap::<String, DeclarationSelection>::new();
    for (module, _) in &seeds {
        let selection = pending.entry(module.clone()).or_default();
        match requested.and_then(|roots| roots.get(module)) {
            Some(names) => selection.names.clone_from(names),
            None => selection.whole = true,
        }
    }
    let mut queue = VecDeque::from(seeds);
    let mut queued: HashSet<_> = index.keys().cloned().collect();
    let mut syntax = ParsedSources::new();
    let mut imports = Vec::new();
    let mut reference_demands = Vec::new();
    let mut implicit_edges = BTreeSet::new();
    let mut seen_edges = HashSet::new();
    let mut admitted = Vec::new();
    let mut known = queued.clone();
    while let Some((module, source)) = queue.pop_front() {
        queued.remove(&module);
        let first = !syntax.contains_key(&source.path);
        if first {
            admitted.push((module.clone(), source.path.clone()));
        }
        let parsed = frontend.parse(&source);
        let selection = pending
            .get_mut(&module)
            .expect("queued module has a selection");
        let batch = if selection.whole && first {
            parsed.clone()
        } else {
            let items = selection.next_items(&parsed, &module)?;
            if items.is_empty() && !first {
                continue;
            }
            parsed
                .with_items(items)
                .map_err(ResolveFailure::Diagnostics)?
        };
        let (demands, parsed_imports) = demanded_module_names(
            &batch,
            &parsed,
            &module,
            &known,
            &|name| match index.get(name) {
                Some(seed) => Ok(Some(seed.clone())),
                None => read(name),
            },
            custom_owners,
            frontend,
            selection,
        )?;
        if first {
            syntax.insert(source.path.clone(), parsed);
            imports.extend(
                parsed_imports
                    .iter()
                    .map(|target| (source.path.clone(), target.clone())),
            );
        }
        for (name, targets) in demands {
            if name != module
                && !parsed_imports.contains(&name)
                && seen_edges.insert((source.path.clone(), name.clone()))
            {
                reference_demands.push((source.path.clone(), name.clone()));
            }
            let fresh = !known.contains(&name);
            if fresh {
                let Some(acquired) = read(&name)? else {
                    continue;
                };
                known.insert(name.clone());
                index.insert(name.clone(), acquired);
            }
            if targets.implicit && name != module {
                implicit_edges.insert((
                    workspace_relative_repo_path(&source.path),
                    workspace_relative_repo_path(&index[&name].path),
                ));
            }
            let target = pending.entry(name.clone()).or_default();
            let changed = target.request(targets) || fresh;
            if changed && queued.insert(name.clone()) {
                queue.push_back((name.clone(), index[&name].clone()));
            }
        }
    }
    let mut service_coverage = ServiceCoverageByFile::new();
    for (module, selection) in pending {
        let path = &index[&module].path;
        if !selection.whole {
            let parsed = &syntax[path];
            let tree = parsed.tree().map_err(ResolveFailure::Diagnostics)?;
            let items = selection
                .expanded
                .iter()
                .map(|i| tree.children[*i].clone())
                .collect();
            syntax.insert(
                path.clone(),
                parsed
                    .with_items(items)
                    .map_err(ResolveFailure::Diagnostics)?,
            );
        }
        let parsed = &syntax[path];
        let whole = selection.whole || selection.service_catalog;
        let mut operations = crate::v1_interpreter::DeclaredOperations::new();
        for name in selection.queried_services {
            operations.entry(name).or_default();
        }
        if whole || !operations.is_empty() {
            let si = Rc::new(im::hashmap! {parsed.lines.file.clone()=>parsed.lines.clone()});
            for item in parsed
                .tree()
                .map_err(ResolveFailure::Diagnostics)?
                .children
                .iter()
                .filter(|item| {
                    item.module_item_kind
                        == crate::v1_std_core::ParsedModuleItemKind::ModuleItemService
                })
            {
                let name = crate::v1_std_core::authored_name_at(si.clone(), item.clone());
                for service in
                    std::iter::once(&name).chain((item.name != name).then_some(&item.name))
                {
                    if whole || operations.contains_key(service) {
                        operations.entry(service.clone()).or_default().extend(
                            item.children.iter().map(|op| {
                                crate::v1_std_core::authored_name_at(si.clone(), op.clone())
                            }),
                        );
                    }
                }
            }
        }
        let coverage = if whole {
            ServiceCoverage::Whole(operations)
        } else {
            ServiceCoverage::Requested(operations)
        };
        service_coverage.insert(path.clone(), coverage);
    }
    Ok(AcquiredLayoutClosure {
        service_coverage,
        implicit_edges,
        syntax,
        sources: index,
        imports,
        reference_demands,
        admitted,
    })
}

pub(crate) struct DemandAcquisition {
    service_coverage: RefCell<ServiceCoverageByFile>,
    source_roots: Vec<String>,
    duplicates: CustomRootDuplicate,
    population: CustomRootPopulation,
    custom: std::collections::HashMap<String, Rc<SourceFile>>,
    custom_owners: std::collections::HashMap<String, String>,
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
        let custom = custom?;
        let custom_owners = custom
            .iter()
            .map(|(owner, source)| (source.path.clone(), owner.clone()))
            .collect();
        Ok(Self {
            source_roots: source_roots.to_vec(),
            duplicates,
            population,
            custom,
            custom_owners,
            census_facts,
            reads: RefCell::default(),
            frontend: RefCell::default(),
            layout_reference_edges: RefCell::default(),
            service_coverage: RefCell::default(),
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

    #[cfg(test)]
    fn build_demand_acquired_index(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        providers: &[String],
    ) -> Result<Rc<MultiEntryIndex>, ResolveFailure> {
        self.index_for_request(module, source, providers, None)
    }

    fn index_for_request(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        providers: &[String],
        requested: Option<&DeclarationRoots>,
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
        self.index_for_seeds(seeds, &|name| self.read(name), requested)
    }

    fn index_for_seeds(
        &self,
        seeds: Vec<(String, Rc<SourceFile>)>,
        read: LayoutRead,
        requested: Option<&DeclarationRoots>,
    ) -> Result<Rc<MultiEntryIndex>, ResolveFailure> {
        super::pre_entry_phase::mark_demand_acquired_path();
        let closure = super::pre_entry_phase::timed(
            "demand_layout_acquire",
            super::pre_entry_phase::PhaseScale::Closure,
            || {
                close_over_layout(
                    seeds,
                    read,
                    &self.custom_owners,
                    &mut self.frontend.borrow_mut(),
                    requested,
                )
            },
        )?;
        super::pre_entry_phase::record_demand_acquired_modules(closure.sources.len());
        *self.service_coverage.borrow_mut() = closure.service_coverage;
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
        let mut facts =
            module_graph_facts_from_acquired(&closure.sources, closure.imports, &self.source_roots);
        for (from, to) in closure.implicit_edges {
            let edges = facts.adjacency.entry(from).or_default();
            if !edges.contains(&to) {
                edges.push(to);
            }
        }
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
            .index_for_seeds(modules, read, None)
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
            |sources, options, syntax| {
                self.frontend
                    .borrow()
                    .compile_acquired(sources, options, syntax)
            },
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

    fn settle_with(
        &self,
        module: &str,
        source: &Rc<SourceFile>,
        options: &Rc<CompilePipelineOptions>,
        observe_authored: impl FnOnce(&[Rc<SourceFile>]),
        resolve: impl FnMut(
            &[Rc<SourceFile>],
            Rc<CompilePipelineOptions>,
            &ParsedSources,
        ) -> Rc<ResolvedPipelineResult>,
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
        let mut requested = match options.declaration_scope.as_ref() {
            v1_compiler_infer::DeclarationScope::EveryDeclaration => None,
            v1_compiler_infer::DeclarationScope::ReachableFrom { requested } => {
                let mut roots = DeclarationRoots::from([(module.to_owned(), BTreeSet::new())]);
                for name in requested.iter() {
                    let local = name
                        .strip_prefix(module)
                        .and_then(|rest| rest.strip_prefix('.'));
                    let (owner, member) = match (name.rsplit_once('.'), local) {
                        (Some((owner, _)), Some(member))
                            if owner != module && self.read(owner)?.is_none() =>
                        {
                            (module, member)
                        }
                        (Some(pair), _) => pair,
                        (None, _) => (module, name.as_str()),
                    };
                    roots
                        .entry(owner.to_owned())
                        .or_default()
                        .insert(member.to_owned());
                }
                Some(roots)
            }
        };
        let owners: Vec<_> = requested
            .iter()
            .flat_map(|roots| roots.keys().cloned())
            .collect();
        let index =
            RefCell::new(self.index_for_request(module, source, &owners, requested.as_ref())?);
        let mut resolve = resolve;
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
            resolve(files, options, &index.borrow().acquired_syntax)
        };

        let scoped = requested.is_some();
        let entry_sources =
            |index: &MultiEntryIndex| -> Result<Vec<Rc<SourceFile>>, ResolveFailure> {
                if scoped {
                    let mut sources: Vec<_> = index.source_files.values().cloned().collect();
                    sources.sort_by(|a, b| a.path.cmp(&b.path));
                    Ok(sources)
                } else {
                    provider_closure_of(index, module)
                        .map_err(|e| format!("entry {module}: {e:?}").into())
                }
            };
        let sources = entry_sources(&index.borrow())?;
        observe_authored(&sources);
        let extend_scoped = |demands: &super::provider_acquire::ProviderDemands| {
            let Some(roots) = requested.as_mut() else {
                return Ok(None);
            };
            let mut changed = false;
            for demand in demands.iter() {
                let owner = &demand.declaration.module_path;
                let member = &demand.declaration.decl_name;
                let current = index.borrow();
                if let Some(file) = current.source_files.get(owner) {
                    let parsed = &current.acquired_syntax[&file.path];
                    let tree = parsed.tree().map_err(ResolveFailure::Diagnostics)?;
                    if tree.children.iter().any(|item| &item.name == member) {
                        continue;
                    }
                } else if !matches!(self.read(owner), Ok(Some(_))) {
                    continue;
                }
                changed |= roots
                    .entry(owner.clone())
                    .or_default()
                    .insert(member.clone());
            }
            if !changed {
                return Ok(None);
            }
            let providers: Vec<_> = roots.keys().cloned().collect();
            let fresh = self.index_for_request(module, source, &providers, Some(roots))?;
            let sources = entry_sources(&fresh)?;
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
            let fresh = self.index_for_request(module, source, &providers, None)?;
            let mut sources = entry_sources(&fresh)?;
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
            extend_scoped,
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
                        .map(|f| entry_function_identity(module, f.as_ref()))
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
        let mut entry = resolved_entry(sources, resolved)?;
        entry.service_coverage = self.service_coverage.take();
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

#[derive(Default)]
struct ModuleRequest {
    implicit: bool,
    whole: bool,
    service_catalog: bool,
    queried_services: BTreeSet<String>,
    members: BTreeSet<String>,
}

type ModuleRequests = std::collections::BTreeMap<String, ModuleRequest>;

fn request_builtin_result(names: &mut ModuleRequests, result: &crate::v1_std_core::Node) {
    if result.inferred.is_some()
        || result.connective != crate::v1_std_core::Connective::NoConnective
    {
        return;
    }
    let Some((owner, member)) = result.name.rsplit_once('.') else {
        return;
    };
    let target = names.entry(owner.to_owned()).or_default();
    target.implicit = true;
    target.members.insert(member.to_owned());
    for argument in result.children.iter() {
        request_builtin_result(names, argument);
    }
}

fn demanded_module_names(
    parsed: &ParsedSource,
    original: &ParsedSource,
    self_module: &str,
    known: &HashSet<String>,
    read: LayoutRead,
    custom_owners: &std::collections::HashMap<String, String>,
    frontend: &mut BatchFrontend,
    selection: &DeclarationSelection,
) -> Result<(ModuleRequests, Vec<String>), ResolveFailure> {
    let whole = selection.whole;
    let tree = parsed.tree().map_err(ResolveFailure::Diagnostics)?;
    let mut names = ModuleRequests::new();
    let ancestors: Vec<_> = self_module
        .match_indices('.')
        .map(|(dot, _)| &self_module[..dot])
        .collect();
    for ancestor in &ancestors {
        names.entry(ancestor.to_string()).or_default();
    }
    let refs = match parsed.references(self_module, known) {
        Ok(refs) => refs,
        Err(cause) => {
            return admission_on_walker_failure(&cause, self_module).map(|imports| (names, imports))
        }
    };
    let holds = |name: &str| !matches!(read(name), Ok(None));
    let si = Rc::new(im::hashmap! {parsed.lines.file.clone() => parsed.lines.clone()});
    for read in v1_compiler_infer::acquisition_module_reads(
        self_module.to_owned(),
        tree.children.clone(),
        Rc::new(refs.positions.callees.iter().cloned().collect()),
        si.clone(),
    )
    .iter()
    {
        use v1_compiler_infer::AcquisitionModuleRead::*;
        match read.as_ref() {
            ReadInterpreterService { owner, service } => {
                let target = names.entry(owner.clone()).or_default();
                target.implicit = true;
                target.members.insert(service.clone());
            }
            ReadContractModule { home } => {
                if holds(home) {
                    let target = names.entry(home.clone()).or_default();
                    target.implicit = true;
                }
            }
        }
    }
    let mut wildcards = Vec::new();
    let mut source_bindings = HashSet::new();
    for import in crate::v1_std_core::module_imports(tree.clone()).iter() {
        let target = names.entry(import.name.clone()).or_default();
        if crate::v1_std_core::import_is_all(import.clone()) {
            wildcards.push(import.name.clone());
        } else {
            let members = crate::v1_std_core::import_specific_names_at(import.clone(), si.clone());
            source_bindings.extend(members.iter().cloned());
            target.members.extend(members.iter().cloned());
        }
    }
    let mut references: BTreeSet<String> = refs
        .bare
        .iter()
        .chain(refs.authored_types.iter())
        .chain(refs.positions.undotted.iter())
        .cloned()
        .collect();
    if !whole {
        references.extend(
            refs.positions
                .free_chains
                .iter()
                .map(|chain| chain.join(".")),
        );
        let module_node = original.tree().map_err(ResolveFailure::Diagnostics)?;
        let free_positions: Rc<im::Vector<i64>> =
            Rc::new(refs.positions.free_variables.iter().copied().collect());
        let service_owner = |file: &str, position: i64| {
            let owner = match custom_owners.get(file) {
                Some(name) => read(name)?
                    .filter(|source| source.path == file)
                    .map(|_| name.clone()),
                None => super::source_layout_lookup::module_at_path(file),
            };
            owner.ok_or_else(|| {
                let location = crate::v1_std_core::byte_to_line_col(parsed.lines.clone(), position);
                ResolveFailure::Diagnostics(format!(
                    "{}:{}:{}: error: operation reference path '{file}' is outside the source layout",
                    parsed.lines.file, location.line, location.col
                ))
            })
        };
        for item in tree.children.iter() {
            use v1_compiler_infer::AcquisitionRead::*;
            if item.module_item_kind
                == crate::v1_std_core::ParsedModuleItemKind::ModuleItemTypeDeclaration
            {
                for edge in v1_compiler_infer::realization_row_edges(
                    module_node.clone(),
                    item.clone(),
                    si.clone(),
                )
                .iter()
                {
                    if edge.reader == "alias_rhs_expansion"
                        || edge.reader == "where_refinement_chain"
                    {
                        references.insert(edge.name.clone());
                    }
                }
            }
            for dependency in v1_compiler_infer::acquisition_implicit_reads(
                self_module.to_owned(),
                item.clone(),
                module_node.clone(),
                free_positions.clone(),
                si.clone(),
            )
            .iter()
            {
                match dependency.as_ref() {
                    ReadBinding { spelling } => {
                        references.insert(spelling.clone());
                    }
                    ReadDeclaration { owner, member } => {
                        names
                            .entry(owner.clone())
                            .or_default()
                            .members
                            .insert(member.clone());
                    }
                    ReadServiceAt {
                        file,
                        service,
                        position,
                    } => {
                        let owner = service_owner(file, *position)?;
                        let target = names.entry(owner).or_default();
                        if let Some(name) = service {
                            target.queried_services.insert(name.clone());
                            target.members.insert(name.clone());
                        } else {
                            target.service_catalog = true;
                        }
                    }
                }
            }
        }
    }
    let builtins = crate::v1_compiler_infer_method::builtin_function_registry();
    for callee in &refs.positions.callees {
        if let Some(signature) = builtins.get(callee) {
            request_builtin_result(&mut names, &signature.returns);
        }
    }
    let declared = if whole {
        &refs.module_declared
    } else {
        &selection.declared
    };
    let kernels = crate::std_kernel_spelling::kernel_spelling_rows();
    for home in ancestors
        .iter()
        .copied()
        .chain(wildcards.iter().map(String::as_str))
    {
        let Some(source) = read(home)? else { continue };
        let provider = frontend
            .parse(&source)
            .tree()
            .map_err(ResolveFailure::Diagnostics)?;
        for name in super::collect_module_decl_names(&provider) {
            if !declared.contains(&name)
                && references.contains(&name)
                && kernels.iter().any(|row| row.spelling == name)
            {
                names
                    .entry(home.to_owned())
                    .or_default()
                    .members
                    .insert(name.clone());
                source_bindings.insert(name);
            }
        }
    }
    for row in kernels.iter() {
        let spelling = &row.spelling;
        if !references.remove(spelling) {
            continue;
        }
        if declared.contains(spelling) {
            names
                .entry(self_module.to_owned())
                .or_default()
                .members
                .insert(spelling.clone());
        } else if !source_bindings.contains(spelling) {
            for declaration in row.declarations.iter() {
                let target = names.entry(declaration.module_path.clone()).or_default();
                target.implicit = true;
                target.members.insert(declaration.decl_name.clone());
            }
        }
    }
    if whole {
        for name in super::qualified_reference_module_paths(&refs, holds) {
            names.entry(name).or_default();
        }
        for target in names.values_mut() {
            target.whole = true;
        }
        return Ok((names, refs.imports.clone()));
    }
    for spelling in references {
        if spelling.is_empty() || super::is_substrate_vocabulary(&spelling) {
            continue;
        }
        let root = spelling.split('.').next().unwrap();
        let local = selection.declared.contains(root);
        let request = |target: &mut ModuleRequest, tail: &str| {
            target.members.insert(tail.to_owned());
            target.members.extend(
                tail.match_indices('.')
                    .map(|(end, _)| tail[..end].to_owned()),
            );
        };
        let mut found = false;
        if !local {
            for (dot, _) in spelling.match_indices('.') {
                let home = &spelling[..dot];
                if (!home.contains('.') && !known.contains(home) && !names.contains_key(home))
                    || !holds(home)
                {
                    continue;
                }
                request(
                    names.entry(home.to_owned()).or_default(),
                    &spelling[dot + 1..],
                );
                found = true;
            }
            if root.len() < spelling.len() && holds(&spelling) {
                names.entry(spelling.clone()).or_default();
            }
        }
        if found {
            continue;
        }
        request(names.entry(self_module.to_owned()).or_default(), &spelling);
        if !local {
            for ancestor in ancestors
                .iter()
                .copied()
                .chain(wildcards.iter().map(String::as_str))
            {
                names
                    .entry(ancestor.to_string())
                    .or_default()
                    .members
                    .insert(root.to_owned());
            }
        }
    }
    Ok((names, refs.imports.clone()))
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
        fs::write(dir.join("other.dag"), "module test.fixture.provider_other\nfn marker() -> Bool { true }\nfn unicode_scalar_unfold() -> Int { \"wrong\" }\n").unwrap();
        for (stem, imported) in [
            ("generated_only", ""),
            (
                "projected",
                "data present: Bool = std.coercion.is_dag_cast_domain_type(name: \"String\")\n",
            ),
            (
                "already_present",
                "import std.coercion { realization_refusal_label }\n",
            ),
        ] {
            let body = if stem == "projected" {
                "if present { take(t: s) } else { 0 }"
            } else {
                "take(t: s)"
            };
            fs::write(dir.join(format!("{stem}.dag")), format!("module test.fixture.{stem}\nimport v2.std.text {{ string_is_empty }}\nimport test.fixture.provider_other {{ marker }}\n{imported}fn take(t: v2.std.text.String) -> Int {{ 0 }}\nfn host_into(s: String) -> Int {{ {body} }}\n")).unwrap();
        }
        let acquisition =
            DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for (stem, initially_present) in [
            ("generated_only", false),
            ("already_present", true),
            ("projected", true),
        ] {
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
                |files, options, syntax| {
                    let names: Vec<_> = files
                        .iter()
                        .map(|f| super::extract_module_path(&f.content).unwrap())
                        .collect();
                    let resolved = session
                        .frontend
                        .borrow()
                        .compile_acquired(files, options, syntax);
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
    fn selected_casts_and_builtin_results_keep_their_runtime_types() {
        let mut failures = Vec::new();
        for (expression, expected) in [
            (r#""abc" as Secret"#, "abc"),
            (r#"std.types.secret_of_text(text: "abc")"#, "abc"),
            (r#""abc" as qp.alias.Inner"#, "abc"),
            (r#""abc" as std.types.Secret"#, "abc"),
            (r#""abc" as Token"#, "abc"),
            (r#""abc" as qp.alias.Outer"#, "abc"),
            (
                r#"to_string(count(std.bytes.utf8_encode_bytes(s: "abc")))"#,
                "3",
            ),
        ] {
            let (dir, root, entry) = qualified_fixture("consumer", &format!(
                "type Token nominal_opaque = String\nfn main() -> Bool {{ (({expression}) as String) == \"{expected}\" }}\nfn other() -> std.types.Secret {{ \"x\" as std.types.Secret }}\nfn keep(n: std.nat.Nat) -> std.nat.Nat {{ n }}\n"
            ));
            fs::write(
                dir.join("qp/alias.dag"),
                "module qp.alias\ntype Inner = Secret\ntype Outer = qp.mid.Mid\n",
            )
            .unwrap();
            fs::write(
                dir.join("qp/mid.dag"),
                "module qp.mid\ntype Mid nominal_opaque = String\n",
            )
            .unwrap();
            let roots = [root, "dag".to_owned()];
            for names in [&["main"][..], &["main", "other", "keep"][..], &[][..]] {
                let session =
                    DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
                let result = session.resolve_path(&entry, names);
                let outcome = match result {
                    Ok(r) => main_value(&r.graph, r.source_indices),
                    Err(error) => error.message().to_string(),
                };
                if outcome != "Bool(true)" {
                    failures.push(format!("{expression} {names:?}: {outcome}"));
                }
            }
            fs::remove_dir_all(dir).unwrap();
        }
        assert!(failures.is_empty(), "{}", failures.join("\n"));
    }

    #[test]
    fn kernel_spelling_does_not_displace_a_source_binding() {
        let decl = "type Secret nominal_opaque = String\n";
        for (prefix, owner) in [
            (decl, "qp.consumer"),
            ("import qp.other { Secret }\n", "qp.other"),
            ("import qp.other\n", "qp.other"),
            ("import qp.unrelated\n", "std.types"),
        ] {
            let (dir, root, entry) = qualified_fixture(
                "consumer",
                &format!("{prefix}fn main() -> Bool {{ let t = \"abc\" as Secret\n (t as String) == \"abc\" }}\n"),
            );
            fs::write(dir.join("qp/other.dag"), format!("module qp.other\n{decl}")).unwrap();
            fs::write(
                dir.join("qp/unrelated.dag"),
                "module qp.unrelated\ntype Other\n",
            )
            .unwrap();
            let roots = [root, "dag".to_owned()];
            let session =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            let program = session
                .resolve_path(&entry, &["main"])
                .unwrap_or_else(|e| panic!("{prefix}: {}", e.message()));
            let owners = program
                .graph
                .modules
                .iter()
                .filter(|m| m.items.iter().any(|item| item.name == "Secret"))
                .map(|m| m.type_env.module_path.as_str())
                .collect::<Vec<_>>();
            assert_eq!(owners, [owner], "{prefix}");
            assert_eq!(
                main_value(&program.graph, program.source_indices),
                "Bool(true)"
            );
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn a_selected_helper_keeps_record_wire_keys_inside_a_list() {
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode};
        let (dir, root, entry) = qualified_fixture("consumer",
            "type Packet { state: List<qp.other.Rec> }\nfn main() -> Packet { Packet { state: [qp.other.sample()] } }\nfn sibling() -> Bool { true }\n");
        fs::write(dir.join("qp/other.dag"),
            "module qp.other\ntype Rec { inner_name: String from \"renamed\" }\nfn sample() -> Rec { Rec { inner_name: \"x\" } }\n").unwrap();
        for names in [&["main"][..], &["main", "sibling"][..], &[][..]] {
            let session = DemandAcquisition::for_entry(
                std::slice::from_ref(&root),
                CustomRootDuplicate::Refuse,
            )
            .unwrap();
            let r = session
                .resolve_path(&entry, names)
                .unwrap_or_else(|e| panic!("{names:?}: {}", e.message()));
            let ctx = crate::cli_run::make_eval_context(
                &r.graph,
                r.source_indices,
                ExecutionMode::Hermetic,
            );
            let value = evaluate_entry(&ctx, "qp.consumer.main", &[]).unwrap();
            let json = crate::cli_run::value_to_wire_json(&value, &ctx).unwrap();
            assert_eq!(
                json,
                serde_json::json!({"state":[{"renamed":"x"}]}),
                "{names:?}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn selected_references_acquire_the_declarations_in_both_registries() {
        let mut cases = Vec::new();
        for row in crate::std_kernel_spelling::kernel_spelling_rows().iter() {
            let targets = row
                .declarations
                .iter()
                .map(|d| (d.module_path.clone(), d.decl_name.clone()))
                .collect::<Vec<_>>();
            cases.push((
                format!("fn main(value: {}) -> Bool {{ true }}", row.spelling),
                targets.clone(),
            ));
            cases.push((
                format!(
                    "fn main() -> Bool {{ let v = 1 as {}\n true }}",
                    row.spelling
                ),
                targets,
            ));
        }
        for (name, signature) in crate::v1_compiler_infer_method::builtin_function_registry().iter()
        {
            let mut targets = Vec::new();
            let mut pending = vec![signature.returns.clone()];
            while let Some(node) = pending.pop() {
                if let Some((owner, member)) = node.name.rsplit_once('.') {
                    targets.push((owner.to_owned(), member.to_owned()));
                }
                pending.extend(node.children.iter().cloned());
            }
            if !targets.is_empty() {
                cases.push((
                    format!("fn main() -> Bool {{ let v = {name}()\n true }}"),
                    targets,
                ));
            }
        }
        let (dir, root, entry) = qualified_fixture("registry", "");
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for (body, targets) in cases {
            let source = Rc::new(crate::v1_compiler_compile::SourceFile {
                path: entry.clone(),
                content: format!("module qp.registry\n{body}\n"),
            });
            let owner = "qp.registry";
            let request =
                super::DeclarationRoots::from([(owner.to_owned(), ["main".to_owned()].into())]);
            let index = session
                .index_for_request(owner, &source, &[], Some(&request))
                .unwrap_or_else(|cause| panic!("{body}: {}", cause.into_message()));
            for (module, member) in targets {
                assert!(
                    index.acquired_syntax.values().any(|parsed| {
                        let tree = parsed.tree().unwrap();
                        tree.name == module
                            && crate::cli_run::collect_module_decl_names(&tree).contains(&member)
                    }),
                    "{body} must acquire {module}::{member}"
                );
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn source_functions_shadow_kernel_names_and_types_do_not_hide_builtin_results() {
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode, Value};
        let custom = r#"fn discriminant(v: Bool) -> String { "custom" }"#;
        let call = "discriminant(v: true)";
        let count = r#"to_string(count(std.bytes.utf8_encode_bytes(s: "abc")))"#;
        let ty = "type count { flag: Bool }";
        for (prefix, module, decl, expr, expected) in [
            ("import qp.other", "qp.other", custom, call, "custom"),
            ("", "qp", custom, call, "custom"),
            (ty, "qp.other", "", count, "3"),
            ("import qp.other { count }", "qp.other", ty, count, "3"),
        ] {
            let (dir, root, entry) = qualified_fixture(
                "consumer",
                &format!("{prefix}\nfn main() -> String {{ {expr} }}\n"),
            );
            if !decl.is_empty() {
                let file = dir.join(format!("{}.dag", module.replace('.', "/")));
                fs::write(file, format!("module {module}\n{decl}\n")).unwrap();
            }
            let roots = [root, "dag".to_owned()];
            for names in [&["main"][..], &[][..]] {
                let session =
                    DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
                let resolved = session
                    .resolve_path(&entry, names)
                    .unwrap_or_else(|e| panic!("{prefix} {expr} {names:?}: {}", e.message()));
                let ctx = crate::cli_run::make_eval_context(
                    &resolved.graph,
                    resolved.source_indices,
                    ExecutionMode::Hermetic,
                );
                let answer = evaluate_entry(&ctx, "qp.consumer.main", &[]);
                assert!(
                    matches!(&answer, Ok(Value::Str(value)) if value.as_str()==expected),
                    "{prefix} {expr} {names:?}: {answer:?}"
                );
            }
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn selected_and_full_graphs_evaluate_the_same_reached_declarations() {
        let (dir, root, entry) = qualified_fixture(
            "consumer",
            "fn main() -> Bool { qp.lib.twice(x: qp.lib.base) == 6 }\n\nfn unused() -> Int { 0 }\n",
        );
        let roots = [root];
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        let projected = session
            .resolve_path(&entry, &["main"])
            .unwrap_or_else(|e| panic!("{}", e.message()));
        let whole = session
            .resolve_path(&entry, &[] as &[&str])
            .unwrap_or_else(|e| panic!("{}", e.message()));
        let (full, full_lines) = (whole.graph, whole.source_indices);
        let (selected, selected_lines) = (projected.graph, projected.source_indices);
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
        assert!(item(&full, "qp.consumer", "unused").unwrap().body.is_some());
        assert!(item(&full, "qp.lib", "config").unwrap().body.is_some());
        assert!(item(&selected, "qp.lib", "config").is_none());
        assert!(item(&selected, "qp.consumer", "unused").is_none());
        let expected = main_value(&full, full_lines);
        assert_eq!(expected, "Bool(true)");
        assert_eq!(main_value(&selected, selected_lines), expected);
    }

    #[test]
    fn a_selected_entry_ignores_unreached_files_and_preserves_other_scopes() {
        let (dir, root, entry) = qualified_fixture(
            "consumer",
            "fn main() -> Bool { qp.lib.twice(x: qp.lib.base) == 6 }\nfn other() -> Bool { qp.unused.check() }\n",
        );
        fs::write(
            dir.join("qp/unused.dag"),
            "module qp.unused\nfn check() -> Bool { qp.absent.missing() }\n",
        )
        .unwrap();
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        let selected = session
            .resolve_path(&entry, &["main"])
            .unwrap_or_else(|e| panic!("{}", e.message()));
        assert!(!session.reads.borrow().contains_key("qp.unused"));
        assert_eq!(
            main_value(&selected.graph, selected.source_indices),
            "Bool(true)"
        );
        for functions in [vec!["other"], vec!["main", "other"], vec![]] {
            let refusal = session
                .resolve_path(&entry, &functions)
                .err()
                .expect("missing path");
            assert!(
                refusal.message().contains("qp.absent.missing"),
                "{}",
                refusal.message()
            );
        }
        let selected = session
            .resolve_path(&entry, &["qp.consumer.main"])
            .unwrap_or_else(|e| panic!("{}", e.message()));
        assert_eq!(
            main_value(&selected.graph, selected.source_indices),
            "Bool(true)"
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn projecting_the_probe_removes_files_before_the_same_typecheck() {
        use crate::v1_compiler_infer::DeclarationScope;
        use crate::v1_std_core::CompilerDiagnostic::DeclarationRealizationProfile;
        use std::rc::Rc;
        let roots = governed_roots();
        let path = "dag/test/claim/claim_run_loads_through_the_run_route_fixture.dag";
        let options = crate::v1_compiler_compile::run_settle_compile_options(Rc::new(
            DeclarationScope::ReachableFrom {
                requested: Rc::new(im::vector![
                    "test.claim.claim_run_loads_through_the_run_route_fixture.run_probe_entry"
                        .into()
                ]),
            },
        ));
        let measure = |project: bool| {
            let acquisition =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            let (module, source) = super::read_entry(path).unwrap();
            let compile = |files: &[Rc<crate::v1_compiler_compile::SourceFile>],
                           options: Rc<super::CompilePipelineOptions>,
                           syntax: &super::ParsedSources| {
                let tree = syntax[&source.path].tree().unwrap();
                assert_eq!(
                    tree.children
                        .iter()
                        .any(|item| item.name == "neighbour_read_key"),
                    !project
                );
                acquisition
                    .frontend
                    .borrow()
                    .compile_acquired(files, options, syntax)
            };
            let (files, result) = if project {
                acquisition
                    .settle_with(&module, &source, &options, |_| {}, compile)
                    .unwrap()
            } else {
                let index = acquisition
                    .build_demand_acquired_index(&module, &source, &[])
                    .unwrap();
                let files =
                    super::super::entry_resolve::provider_closure_of(&index, &module).unwrap();
                let result = compile(&files, options.clone(), &index.acquired_syntax);
                (files, result)
            };
            let entry =
                super::resolved_entry(files, result).unwrap_or_else(|e| panic!("{}", e.message()));
            let has_corpus = entry
                .sources
                .iter()
                .any(|s| s.path == "dag/extdeps/filesystem/mock_corpus.dag");
            assert_ne!(has_corpus, project);
            let catalog = entry
                .graph
                .modules
                .iter()
                .find(|m| m.type_env.module_path == "extdeps.filesystem.mock_corpus");
            for name in [
                "filesystem_published_mock_corpus",
                "filesystem_mock_case_read_contents",
                "filesystem_mock_case_write_committed",
            ] {
                assert_eq!(
                    catalog.is_some_and(|m| m
                        .items
                        .iter()
                        .any(|item| item.name == name && item.body.is_some())),
                    !project,
                    "{name}"
                );
            }
            let ctx = crate::cli_run::make_eval_context(
                &entry.graph,
                entry.source_indices,
                crate::v1_interpreter::ExecutionMode::Hermetic,
            );
            let result = crate::v1_interpreter::evaluate_entry(
                &ctx,
                "test.claim.claim_run_loads_through_the_run_route_fixture.run_probe_entry",
                &[],
            )
            .unwrap();
            assert!(matches!(
                crate::cli_run::classify_exit(&result, &ctx),
                crate::cli_run::ExitClass::Success
            ));
            let (modules, declarations, realized, gaps) = entry
                .graph
                .diagnostics
                .iter()
                .find_map(|d| match d.diagnostic.as_ref() {
                    DeclarationRealizationProfile {
                        modules,
                        declarations,
                        declarations_realized,
                        gaps,
                        ..
                    } => Some((*modules, *declarations, *declarations_realized, *gaps)),
                    _ => None,
                })
                .expect("declaration counts");
            assert_eq!(gaps, 0);
            assert_eq!(modules as usize, entry.sources.len());
            eprintln!("project={project} modules={modules} declarations={declarations} realized={realized} gaps={gaps}");
            (modules, declarations, realized)
        };
        let full = measure(false);
        let scoped = measure(true);
        assert!(scoped.0 < full.0 && scoped.1 < full.1);
        assert!(scoped.2 < full.2);
        assert_eq!(scoped.2, scoped.1);
    }

    #[test]
    fn qualified_members_of_a_single_segment_ancestor_survive_selection() {
        let dir = fixture_dir();
        fs::write(
            dir.join("a.dag"),
            "module a\ntype Older = X | Old\nfn x() -> Int { 1 }\n",
        )
        .unwrap();
        fs::write(
            dir.join("b.dag"),
            "module a.b\ntype Newer = X | New\nfn x() -> Int { 2 }\n",
        )
        .unwrap();
        let entry = dir.join("c.dag");
        fs::write(
            &entry,
            "module a.b.c\nfn outer() -> a.Older { a.X }\nfn main() -> Bool { a.x() == 1 && a.b.x() == 2 && outer() == a.X && a.b.X == a.b.X }\n",
        )
        .unwrap();
        let roots = [dir.to_string_lossy().into_owned()];
        for functions in [&[][..], &["main"][..]] {
            let session =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            let resolved = session
                .resolve_path(&entry.to_string_lossy(), functions)
                .unwrap_or_else(|e| panic!("{functions:?}: {}", e.message()));
            assert_eq!(
                main_value(&resolved.graph, resolved.source_indices),
                "Bool(true)"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn selecting_a_bare_call_keeps_both_ancestor_candidates() {
        let dir = fixture_dir();
        fs::write(dir.join("a.dag"), "module qp.a\nfn x() -> Int { 1 }\n").unwrap();
        fs::write(dir.join("b.dag"), "module qp.a.b\nfn x() -> Int { 2 }\n").unwrap();
        let entry = dir.join("c.dag");
        fs::write(
            &entry,
            "module qp.a.b.c\nfn reached() -> Int { qp.a.x() }\nfn main() -> Int { reached() + x() }\n",
        ).unwrap();
        let roots = [dir.to_string_lossy().into_owned()];
        for functions in [&[][..], &["main"][..]] {
            let session =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            let refusal = session
                .resolve_path(&entry.to_string_lossy(), functions)
                .err()
                .expect("both ancestors declare x");
            let message = refusal.message();
            assert!(
                message
                    .lines()
                    .any(|line| line.contains("ambiguous reference 'x'")
                        && line.contains("qp.a.b.x")
                        && line.contains("qp.a.x")),
                "{message}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn entry_binding_and_execution_keep_the_requested_owner_at_both_widths() {
        use crate::cli_run::{
            load_entry_for_functions, run_named_function, EntrySession, ProgramEntry,
        };
        use crate::v1_interpreter::{ExecutionMode, Value};
        let (dir, root, entry) = qualified_fixture("a",
            "fn main() -> Bool { true }\nfn read(n: Int) -> Bool { n == 2 }\nfn other() -> Bool { qp.z.main() || qp.z.read(n: false) }\n");
        fs::write(
            dir.join("qp/z.dag"),
            "module qp.z\nfn main() -> Bool { false }\nfn read(n: Bool) -> Bool { n }\n",
        )
        .unwrap();
        let roots = [root];
        let session = EntrySession::per_entry(&roots);
        for functions in [&["main", "read"][..], &["main", "read", "other"][..]] {
            let (_, ctx, _) = load_entry_for_functions(
                &session,
                ProgramEntry::Path(&entry),
                functions,
                ExecutionMode::Hermetic,
                None,
                None,
            )
            .unwrap_or_else(|e| panic!("{e}"));
            let result = run_named_function(&ctx, "main", &[]);
            let bound = run_named_function(&ctx, "read", &[("n".into(), "2".into())]);
            assert!(
                matches!(result, Ok(Value::Bool(true))) && matches!(bound, Ok(Value::Bool(true))),
                "{functions:?}: {result:?} {bound:?}"
            );
            if functions.contains(&"other") {
                assert!(matches!(
                    run_named_function(&ctx, "qp.z.main", &[]),
                    Ok(Value::Bool(false))
                ));
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_module_sharing_a_function_path_does_not_hide_the_function() {
        let (dir, root, entry) = qualified_fixture(
            "consumer",
            "fn main() -> Bool { qp.lib.twice(x: 3) == 6 }\n",
        );
        fs::create_dir(dir.join("qp/lib")).unwrap();
        fs::write(
            dir.join("qp/lib/twice.dag"),
            "module qp.lib.twice\nfn unrelated() -> Int { 0 }\n",
        )
        .unwrap();
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{functions:?}: {}", e.message()));
            assert_eq!(
                main_value(&resolved.graph, resolved.source_indices),
                "Bool(true)"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_expected_coproduct_can_decide_a_bare_variant() {
        let (dir, root, entry) = qualified_fixture(
            "consumer",
            "fn paint() -> qp.lib.Color { Red }\nfn main() -> Bool { paint() == qp.lib.Red }\n",
        );
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{functions:?}: {}", e.message()));
            assert_eq!(
                main_value(&resolved.graph, resolved.source_indices),
                "Bool(true)"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_named_service_request_does_not_cover_a_computed_sibling() {
        use crate::cli_run::{
            enter_loaded_program, load_program, EntrySession, LoadRoute, ProgramEntry,
        };
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode, InterpError, Value};
        let (dir, root, entry) = qualified_fixture(
            "consumer",
            r#"
data copy_service: String = "shell.Copy"
fn main() -> Bool { test.fixture.demanded_scope.frame_operation_reference.admitted(bindings: [std.operation_argv.OperationRef { path: concat("dag/extdeps/", "shell.dag"), service: "shell.Move", operation: "File" }]) }
fn copy() -> Bool { test.fixture.demanded_scope.frame_operation_reference.admitted(bindings: [std.operation_argv.OperationRef { path: "dag/extdeps/shell.dag", service: copy_service, operation: "File" }]) }
fn computed() -> Bool { test.fixture.demanded_scope.frame_operation_reference.a_computed_reference_is_admitted() }
fn moved() -> Bool { test.fixture.demanded_scope.frame_operation_reference.a_literal_reference_is_admitted() }
"#,
        );
        let mut roots = governed_roots();
        roots.push(root);
        let copy = &["main", "copy"][..];
        let moved = &["main", "moved"][..];
        for (with_shell, order) in [(false, [copy, moved]), (true, [moved, copy])] {
            if with_shell {
                let original = fs::read_to_string(&entry).unwrap();
                fs::write(&entry,format!("{original}\nfn provider() -> Bool {{ count(extdeps.shell.posix_command_v_check_argv(command: \"a\" as std.types.NonEmptyStr)) > 0 }}\n")).unwrap();
            }
            let acquisition =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            let session = EntrySession::shared(&acquisition);
            let store = fixture_dir();
            for warm in [false, true] {
                for names in [
                    &["main"][..],
                    order[0],
                    order[1],
                    &["computed"][..],
                    &["main", "computed"][..],
                    &[][..],
                ] {
                    let loaded = load_program(
                        &session,
                        ProgramEntry::Path(&entry),
                        &names
                            .iter()
                            .map(|name| name.to_string())
                            .collect::<Vec<_>>(),
                        Some(&store),
                        &super::workspace_root(),
                    )
                    .unwrap();
                    assert_eq!(
                        matches!(loaded.route, LoadRoute::Stored { .. }),
                        warm,
                        "{names:?}"
                    );
                    let (_, ctx) =
                        enter_loaded_program(loaded, &roots, ExecutionMode::Hermetic, None);
                    let target = if names == ["computed"] {
                        "qp.consumer.computed"
                    } else {
                        "qp.consumer.main"
                    };
                    let result = evaluate_entry(&ctx, target, &[]);
                    if names.is_empty() {
                        assert_eq!(
                            matches!(
                                ctx.service_coverage.get("dag/extdeps/shell.dag"),
                                Some(super::ServiceCoverage::Whole(_))
                            ),
                            with_shell
                        );
                    } else if names.contains(&"computed") {
                        assert!(
                            matches!(ctx.service_coverage.get("dag/extdeps/shell.dag"),Some(super::ServiceCoverage::Requested(requested)) if requested.get("shell.Move").is_some_and(|operations|operations.contains("File")))
                        );
                    } else if names.contains(&"copy") {
                        assert!(
                            matches!(ctx.service_coverage.get("dag/extdeps/shell.dag"),Some(super::ServiceCoverage::Requested(requested)) if requested.get("shell.Copy").is_some_and(|operations|operations.contains("File")) && !requested.contains_key("shell.Move"))
                        );
                    }
                    if names.contains(&"moved")
                        || names == ["main", "computed"]
                        || (names.is_empty() && with_shell)
                    {
                        assert!(
                            matches!(result, Ok(Value::Bool(true))),
                            "{names:?}: {result:?}"
                        );
                    } else {
                        assert!(
                            matches!(result,Err(InterpError::NoSuchFunction{ref name}) if name.contains("shell.Move.File")),
                            "{names:?}: {result:?}"
                        );
                    }
                }
            }
            fs::remove_dir_all(store).unwrap();
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_operation_path_selects_its_admitted_custom_root_owner() {
        use crate::cli_run::{enter_loaded_program, load_program, EntrySession, ProgramEntry};
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode, InterpError, Value};
        let dir = fixture_dir();
        let root = dir.join("local");
        fs::create_dir(&root).unwrap();
        let service = root.join("ops.dag");
        fs::write(
            &service,
            r#"module qp.other_home
service LocalReader {
  operation Read {
    input {}
    output { text: String from "stdout" }
    readonly
    transport shell { argv: ["true"] }
    exit { 0 => Unit
      nonzero => String "failed" }
    mock_response { 0 => { text: "local" } "local read" }
  }
}
fn available() -> Bool { true }
"#,
        )
        .unwrap();
        let file = crate::cli_run::module_index_path_key(&service);
        let entry = root.join("entry.dag");
        let mut roots = governed_roots();
        roots.push(root.to_string_lossy().into_owned());
        let missing = crate::cli_run::module_index_path_key(&root.join("missing.dag"));
        for path in [&missing, &file] {
            fs::write(
                &entry,
                format!(
                    r#"module qp.consumer
fn main() -> Bool {{
  test.fixture.demanded_scope.frame_operation_reference.admitted(bindings: [
    std.operation_argv.OperationRef {{ path: "{path}", service: "LocalReader", operation: "Read" }}
  ])
}}
fn other() -> Bool {{ qp.other_home.available() }}
"#
                ),
            )
            .unwrap();
            let session = EntrySession::per_entry(&roots);
            for functions in [vec![], vec!["main".to_owned()]] {
                let result = load_program(
                    &session,
                    ProgramEntry::Path(entry.to_str().unwrap()),
                    &functions,
                    None,
                    &super::workspace_root(),
                );
                if path == &missing && !functions.is_empty() {
                    let e = result.err().expect("unadmitted path").to_string();
                    assert!(
                        e.contains(&missing)
                            && e.contains("entry.dag:4:")
                            && e.contains("outside the source layout"),
                        "{e}"
                    );
                    continue;
                }
                let (_, ctx) =
                    enter_loaded_program(result.unwrap(), &roots, ExecutionMode::Hermetic, None);
                let answer = evaluate_entry(&ctx, "qp.consumer.main", &[]);
                if path == &missing {
                    assert!(
                        matches!(&answer, Err(InterpError::NoSuchFunction { name }) if name.contains(&missing)),
                        "{functions:?} {answer:?}"
                    );
                } else {
                    assert!(
                        matches!(answer, Ok(Value::Bool(true))),
                        "{functions:?} {answer:?}"
                    );
                }
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn foreign_and_ancestor_operation_records_are_ordinary_data() {
        let mut failures = vec![];
        for (provider, import) in [("qp.foreign", "import qp.foreign"), ("qp", "")] {
            let (dir, root, entry) = qualified_fixture(
                "consumer",
                &format!(
                    r#"{import}
fn main() -> Bool {{
  let r = OperationRef {{ path: "notes.txt", service: "text", operation: "Read" }}
  r.path == "notes.txt"
}}
"#
                ),
            );
            fs::write(dir.join(format!("{}.dag",provider.replace('.',"/"))),format!("module {provider}\ntype OperationRef {{ path: String, service: String, operation: String }}\n")).unwrap();
            let session =
                DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
            for names in [&[][..], &["main"][..]] {
                match session.resolve_path(&entry, names) {
                    Ok(r) => assert_eq!(main_value(&r.graph, r.source_indices), "Bool(true)"),
                    Err(e) => failures.push(format!("{provider} {names:?}: {}", e.message())),
                }
            }
            fs::remove_dir_all(dir).unwrap();
        }
        assert!(failures.is_empty(), "{failures:?}");
    }

    #[test]
    fn a_bare_operation_record_without_an_owner_refuses_at_its_use() {
        let (dir,root,entry)=qualified_fixture("consumer","fn main() -> Bool {\n  let r = OperationRef { path: \"notes.txt\", service: \"text\", operation: \"Read\" }\n  r.path == \"notes.txt\"\n}\n");
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        for names in [&[][..], &["main"][..]] {
            let e = session
                .resolve_path(&entry, names)
                .err()
                .expect("unbound OperationRef");
            assert!(
                e.message().contains("OperationRef")
                    && e.message().contains("consumer.dag:")
                    && !e.message().contains("outside the source layout"),
                "{names:?}: {}",
                e.message()
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "live-corpus: checks the interpreter JSON baseline on the extdeps corpus"]
    fn live_wire_contracts_keep_the_interpreter_json_from_cd95c822098() {
        use crate::{
            v1_compiler_infer as infer,
            v1_interpreter::{str_value, ExecutionMode, Value},
            v1_std_core as core,
        };
        use std::collections::{BTreeMap, BTreeSet};
        let roots = governed_roots();
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        let mut files = vec![];
        crate::cli_run::collect_dag_files_result(Path::new("dag/extdeps"), &mut files).unwrap();
        let mut paths = BTreeMap::new();
        let mut sidecars = BTreeSet::new();
        let mut covered = BTreeSet::new();
        let mut compared = BTreeSet::new();
        for file in files {
            let content = file.read().unwrap();
            let Some(owner) = super::extract_module_path(&content) else {
                continue;
            };
            if owner.ends_with("_contracts") && content.contains("wire_contract") {
                sidecars.insert(owner.clone());
            }
            paths.insert(owner, file.path().to_str().unwrap().to_string());
        }
        let mut frontend = super::BatchFrontend::default();
        let mut errors = vec![];
        for sidecar in &sidecars {
            let (_, source) = super::read_entry(&paths[sidecar]).unwrap();
            let parsed = frontend.parse(&source);
            let si = Rc::new(im::hashmap! {parsed.lines.file.clone()=>parsed.lines.clone()});
            let mut targets = BTreeMap::<String, BTreeSet<String>>::new();
            let mut rows = vec![];
            for item in parsed.tree().unwrap().children.iter() {
                if item.module_item_kind != core::ParsedModuleItemKind::ModuleItemDataValue {
                    continue;
                }
                if item.name == "wire_contract" {
                    let owner = sidecar.strip_suffix("_contracts").unwrap().to_string();
                    let (_, decls) = super::read_entry(&paths[&owner]).unwrap();
                    let owner_parsed = frontend.parse(&decls);
                    let lines = Rc::new(
                        im::hashmap! {owner_parsed.lines.file.clone()=>owner_parsed.lines.clone()},
                    );
                    for ty in owner_parsed.tree().unwrap().children.iter() {
                        if ty.connective == core::Connective::Disj
                            && ty.children.iter().all(|arm| arm.children.is_empty())
                        {
                            targets
                                .entry(owner.clone())
                                .or_default()
                                .insert(core::authored_name_at(lines.clone(), ty.clone()));
                        }
                    }
                }
                if let Some(name) =
                    infer::realization_wire_contract_row_target(item.clone(), si.clone())
                {
                    let key = infer::realization_record_field_value(
                        item.body.clone().unwrap(),
                        "coproduct".into(),
                        si.clone(),
                    )
                    .unwrap();
                    let owner = infer::realization_record_string_field(
                        key,
                        "module_path".into(),
                        si.clone(),
                    )
                    .unwrap();
                    rows.push(format!("{sidecar}.{}", item.name));
                    targets.entry(owner).or_default().insert(name);
                }
            }
            for (owner, names) in targets {
                let mut selection = names.iter().cloned().collect::<Vec<_>>();
                if sidecar != &format!("{owner}_contracts") {
                    selection.extend(rows.iter().cloned());
                }
                let r = match session.resolve_path(&paths[&owner], &selection) {
                    Ok(r) => r,
                    Err(e) => {
                        errors.push(format!("{sidecar}: {}", e.message()));
                        continue;
                    }
                };
                let modules = r.graph.modules.clone();
                let home = modules
                    .iter()
                    .find(|m| m.type_env.module_path == owner)
                    .unwrap();
                let si = r.source_indices;
                let ctx = crate::cli_run::make_eval_context(
                    &r.graph,
                    si.clone(),
                    ExecutionMode::Hermetic,
                );
                for m in modules
                    .iter()
                    .filter(|m| sidecars.contains(&m.type_env.module_path))
                {
                    if m.items.iter().any(|i| i.name.contains("wire_contract")) {
                        covered.insert(m.type_env.module_path.clone());
                    }
                }
                for name in names {
                    let Some(item) = home
                        .items
                        .iter()
                        .find(|i| i.name == name && i.connective == core::Connective::Disj)
                    else {
                        errors.push(format!("{owner}.{name} missing"));
                        continue;
                    };
                    let first = item.children.front().unwrap();
                    let arm = core::authored_name_at(si.clone(), first.clone());
                    let text = || vec![(ctx.sym("text"), str_value("sample"))];
                    let fields = match arm.as_str() {
                        "UserMessage" => {
                            vec![(ctx.sym("content"), Value::List(Rc::new(Default::default())))]
                        }
                        "OpenAiChatMessageSystem" => vec![(
                            ctx.sym("content"),
                            Value::Variant {
                                type_name: ctx.sym("OpenAiChatMessageContent"),
                                variant_name: ctx.sym("OpenAiChatMessageText"),
                                fields: Rc::new(text()),
                            },
                        )],
                        "ToolResultText" => vec![(ctx.sym("value"), str_value("sample"))],
                        "AssistantTextBlock"
                        | "MessagesTextBlock"
                        | "AnthropicTextBlock"
                        | "UserTextBlock"
                        | "OpenAiChatMessageText"
                        | "OpenAiChatMessageTextPart" => text(),
                        _ if first.children.is_empty() => vec![],
                        _ => panic!("missing wire probe for {owner}.{name}.{arm}"),
                    };
                    let value = Value::Variant {
                        type_name: ctx.sym(&name),
                        variant_name: ctx.sym(&arm),
                        fields: Rc::new(fields),
                    };
                    let mut baseline = serde_json::json!({"_variant":arm});
                    match arm.as_str() {
                        "UserMessage" => baseline["content"] = serde_json::json!([]),
                        "OpenAiChatMessageSystem" => {
                            baseline["content"] = serde_json::json!({"_variant":"OpenAiChatMessageText","text":"sample"})
                        }
                        "ToolResultText" => baseline["value"] = "sample".into(),
                        _ if !first.children.is_empty() => baseline["text"] = "sample".into(),
                        _ => {}
                    }
                    let actual = crate::cli_run::value_to_wire_json(&value, &ctx);
                    if actual.as_ref() != Ok(&baseline) {
                        errors.push(format!(
                            "{owner}.{name}: expected {baseline}, got {actual:?}"
                        ));
                    }
                    compared.insert(format!("{owner}.{name}"));
                }
            }
        }
        assert_eq!(sidecars.len(), 17);
        assert!(errors.is_empty(), "{errors:?}");
        assert_eq!(covered, sidecars);
        assert_eq!(compared.len(), 44);
    }

    #[test]
    #[ignore = "live-corpus: reads operation references and their service declarations"]
    fn constant_operation_paths_name_their_service_declarations() {
        use crate::v1_compiler_infer::{
            acquisition_operation_read, operation_reference_literals, AcquisitionRead,
        };
        use crate::v1_std_core::{authored_name_at, ParsedModuleItemKind::ModuleItemService};
        use std::collections::BTreeSet;
        let mut files = vec![];
        for root in governed_roots() {
            crate::cli_run::collect_dag_files_result(Path::new(&root), &mut files).unwrap();
        }
        let mut frontend = super::BatchFrontend::default();
        let mut missing = Vec::new();
        let mut computed = Vec::new();
        let mut paths = BTreeSet::new();
        let mut constants = 0;
        for file in files {
            if !file.read().unwrap().contains("OperationRef") {
                continue;
            }
            let (owner, source) = super::read_entry(file.path().to_str().unwrap()).unwrap();
            let parsed = frontend.parse(&source);
            let tree = parsed.tree().unwrap();
            let si = Rc::new(im::hashmap! {parsed.lines.file.clone()=>parsed.lines.clone()});
            let refs = parsed.references(&owner, &Default::default()).unwrap();
            let free: Rc<im::Vector<i64>> =
                Rc::new(refs.positions.free_variables.iter().copied().collect());
            for item in tree.children.iter() {
                let literals = operation_reference_literals(
                    tree.clone(),
                    item.clone(),
                    si.clone(),
                    Rc::default(),
                );
                for literal in literals.iter() {
                    let reader = format!("{owner}.{}", authored_name_at(si.clone(), item.clone()));
                    let reads = acquisition_operation_read(
                        literal.clone(),
                        tree.children.clone(),
                        free.clone(),
                        si.clone(),
                    );
                    let Some(AcquisitionRead::ReadServiceAt { file, service, .. }) =
                        reads.iter().next().map(Rc::as_ref)
                    else {
                        computed.push(reader);
                        continue;
                    };
                    let service = service
                        .as_ref()
                        .unwrap_or_else(|| panic!("computed service in {reader} at {file}"));
                    let module = super::super::source_layout_lookup::module_at_path(file)
                        .unwrap_or_else(|| panic!("{reader}: {file} is outside the source layout"));
                    let (declared, provider) = super::read_entry(file).unwrap();
                    assert_eq!(declared, module, "{reader}: {file}");
                    let provider = frontend.parse(&provider);
                    let lines =
                        Rc::new(im::hashmap! {provider.lines.file.clone()=>provider.lines.clone()});
                    let exists = provider.tree().unwrap().children.iter().any(|n| {
                        n.module_item_kind == ModuleItemService
                            && authored_name_at(lines.clone(), n.clone()) == *service
                    });
                    if !exists {
                        missing.push(format!("{reader} -> {file} {service}"));
                    }
                    paths.insert(file.clone());
                    constants += 1;
                }
            }
        }
        missing.sort();
        computed.sort();
        eprintln!(
            "{constants} constant references in {} service files, missing={missing:?}, computed={computed:?}",
            paths.len()
        );
        assert_eq!(missing, [
            "test.claim.operation_realization_witness.a_binding_to_an_undeclared_identity_refuses_before_the_subject_runs -> dag/extdeps/bmc/ipmi_chassis_control.dag diagnostic.ipmi.Tool",
            "test.fixture.demanded_scope.frame_operation_reference.a_reference_at_the_wrong_path_is_refused -> dag/extdeps/transports/shell.dag shell.Move",
            "test.fixture.demanded_scope.frame_operation_reference.a_reference_naming_no_service_is_refused -> dag/extdeps/shell.dag shell.NoSuchService",
        ]);
        assert_eq!(
            computed,
            [
                "test.claim.effect_plan_bash_materialize_real_execution_witness.wet_ref",
                "v2.test.claim.effect_plan_bash_materialize.operation_ref",
            ]
        );
        assert_eq!((constants, paths.len()), (62, 30));
        assert!(paths.contains("dag/extdeps/cloud/gcp/secret_manager.dag"));
    }

    fn assert_full_acquires_selection(session: &DemandAcquisition, entry: &str, names: &[&str]) {
        let (owner, source) = super::read_entry(entry).unwrap();
        let roots = super::DeclarationRoots::from([(
            owner.clone(),
            names.iter().map(|name| name.to_string()).collect(),
        )]);
        let selected = session
            .index_for_request(&owner, &source, &[], Some(&roots))
            .unwrap();
        let full = session
            .index_for_request(&owner, &source, &[], None)
            .unwrap();
        let files = super::super::entry_resolve::provider_closure_of(&full, &owner).unwrap();
        for (path, parsed) in selected.acquired_syntax.iter() {
            assert!(
                files.iter().any(|f| &f.path == path),
                "{names:?} alone compiled {path}"
            );
            let whole = full.acquired_syntax[path].tree().unwrap();
            for item in parsed.tree().unwrap().children.iter() {
                assert!(
                    whole
                        .children
                        .iter()
                        .any(|n| n.span == item.span && n.name == item.name),
                    "{names:?} alone acquired {path} {} at {}",
                    item.name,
                    item.span.start
                );
            }
        }
    }

    #[test]
    fn the_sidecar_policy_belongs_to_the_declaring_module() {
        use crate::cli_run::{
            enter_loaded_program, load_program, EntrySession, LoadRoute, ProgramEntry,
        };
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode};
        let mut differences = vec![];
        for (case, extra) in [
            ("plain", "fn other() -> Bool { true }"),
            (
                "shadow",
                concat!(
                "type CoproductWireContract { unrelated: Int }\n",
                "fn other() -> CoproductWireContract { CoproductWireContract { unrelated: 2 } }"
            ),
            ),
            ("conflict", "fn other() -> qp.z.Event { qp.z.Left }"),
            ("foreign", "fn other() -> Bool { true }"),
            ("foreign_present", "fn other() -> qp.z.Event { qp.z.Left }"),
        ] {
            let (dir, root, entry) = qualified_fixture(
            "a",
            &format!("type Event = Arrived {{ count: Int }} | Gone\nfn main() -> Event {{ Arrived {{ count: 1 }} }}\n{extra}\n"),
        );
            if matches!(case, "conflict" | "foreign_present") {
                fs::write(
                    dir.join("qp/z.dag"),
                    "module qp.z\ntype Event = Sent { count: Int } | Left\n",
                )
                .unwrap();
            }
            let foreign = matches!(case, "foreign" | "foreign_present");
            let target = if foreign { "qp.z" } else { "qp.a" };
            let sidecar = format!(
                r#"module qp.a_contracts
import std.serialization {{ CoproductWireContract, VariantEncoding, VariantNaming }}
data event_wire: CoproductWireContract = {{
  coproduct: std.decl_ref.DeclarationRef {{ module_path: "{target}", decl_name: "Event", field: std.decl_ref.WholeDeclaration }}
  encoding: InternallyTaggedObject {{ tag_field: "event", naming: SnakeCase }}
}}
"#
            );
            fs::write(dir.join("qp/a_contracts.dag"), sidecar).unwrap();
            let mut roots = governed_roots();
            roots.push(root);
            let acquisition =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            assert_full_acquires_selection(&acquisition, &entry, &["main"]);
            assert_full_acquires_selection(&acquisition, &entry, &["main", "other"]);
            let store = fixture_dir();
            let session = EntrySession::shared(&acquisition);
            for warm in [false, true] {
                for names in [&["main"][..], &["main", "other"][..], &[][..]] {
                    let r = load_program(
                        &session,
                        ProgramEntry::Path(&entry),
                        &names
                            .iter()
                            .map(|name| name.to_string())
                            .collect::<Vec<_>>(),
                        Some(&store),
                        &super::workspace_root(),
                    )
                    .unwrap_or_else(|e| panic!("{case} {names:?}: {e}"));
                    assert_eq!(
                        matches!(r.route, LoadRoute::Stored { .. }),
                        warm,
                        "{case} {names:?}"
                    );
                    let (_, ctx) = enter_loaded_program(r, &roots, ExecutionMode::Hermetic, None);
                    let value = evaluate_entry(&ctx, "qp.a.main", &[]).unwrap();
                    let wire = crate::cli_run::value_to_wire_json(&value, &ctx);
                    let matches = if case == "conflict" && names.len() != 1 {
                        wire.as_ref()
                            .is_err_and(|error| error.contains("a.dag") && error.contains("z.dag"))
                    } else if foreign {
                        wire.as_ref() == Ok(&serde_json::json!({"_variant":"Arrived","count":1}))
                    } else {
                        wire.as_ref() == Ok(&serde_json::json!({"event":"arrived","count":1}))
                    };
                    if !matches {
                        differences.push(format!("{case} warm={warm} {names:?}: {wire:?}"));
                    }
                }
            }
            fs::remove_dir_all(store).unwrap();
            fs::remove_dir_all(dir).unwrap();
        }
        assert!(differences.is_empty(), "{}", differences.join("\n"));
    }

    #[test]
    fn a_computed_operation_path_cannot_turn_an_unloaded_service_into_false() {
        use crate::v1_interpreter::{ExecutionMode, InterpError, Value};
        for (path, service, literal_service) in [
            ("\"dag/extdeps/shell.dag\"", "\"shell.Move\"", true),
            ("\"dag/extdeps/shell.dag\"", "computed_service", false),
            (
                "concat(\"dag/extdeps/\",\"shell.dag\")",
                "computed_service",
                false,
            ),
        ] {
            let (dir, root, entry) = qualified_fixture("consumer", &format!(
                "data computed_path: String = {path}\ndata computed_service: String = \"shell.Move\"\nfn main() -> Bool {{ test.fixture.demanded_scope.frame_operation_reference.admitted(bindings: [std.operation_argv.OperationRef {{ path: computed_path, service: {service}, operation: \"File\" }}]) }}\nfn sibling() -> Bool {{ test.fixture.demanded_scope.frame_operation_reference.a_literal_reference_is_admitted() }}\n"
            ));
            let mut roots = governed_roots();
            roots.push(root);
            let session =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            for names in [&["main"][..], &["main", "sibling"][..]] {
                let resolved = session
                    .resolve_path(&entry, names)
                    .unwrap_or_else(|e| panic!("{}", e.message()));
                let ctx = crate::cli_run::make_eval_context(
                    &resolved.graph,
                    resolved.source_indices,
                    ExecutionMode::Hermetic,
                );
                match crate::v1_interpreter::evaluate_entry(&ctx, "qp.consumer.main", &[]) {
                    Ok(Value::Bool(true)) => (),
                    Err(InterpError::NoSuchFunction { name })
                        if !literal_service && names.len() == 1 =>
                    {
                        assert!(
                            name.contains("shell.Move.File")
                                && name.contains("dag/extdeps/shell.dag"),
                            "{name}"
                        )
                    }
                    other => panic!("{path} {service} {names:?}: {other:?}"),
                }
            }
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn an_unrelated_case_type_cannot_create_a_mock_catalog() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "type PublishedMockCase { operation_key: String }\ndata catalog: List<PublishedMockCase> = [PublishedMockCase { operation_key: \"unrelated\" }]\nfn main() -> Bool { true }\n");
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        let resolved = session
            .resolve_path(&entry, &["main"])
            .unwrap_or_else(|e| panic!("{}", e.message()));
        assert!(!resolved
            .graph
            .modules
            .iter()
            .flat_map(|m| m.items.iter())
            .any(|n| n.name == "catalog"));
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_governed_service_reaches_its_catalog_without_a_sibling() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "fn main() -> Bool { test.fixture.m4_universal_governed_probe.GovernedUniversalProbe.Allowed().ok != \"\" }\nfn sibling() -> Bool { count(test.fixture.m4_universal_governed_corpus.m4_universal_governed_probe_corpus) == 1 }\n");
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main", "sibling"][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{functions:?}: {}", e.message()));
            assert!(
                resolved.graph.modules.iter().any(|m| m.type_env.module_path
                    == "test.fixture.m4_universal_governed_corpus"
                    && m.items
                        .iter()
                        .any(|i| i.name == "m4_universal_governed_probe_corpus")),
                "{functions:?}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn every_published_case_is_bound_by_its_service_owner() {
        use crate::v1_compiler_infer::{
            realization_record_field_value, realization_record_string_field,
        };
        use crate::v1_std_core::{authored_name_at, field_access_spine, ParsedModuleItemKind::*};
        use std::collections::{BTreeMap, BTreeSet};
        let mut files = vec![];
        for root in governed_roots() {
            crate::cli_run::collect_dag_files_result(Path::new(&root), &mut files).unwrap();
        }
        let member = crate::v1_compiler_infer::runtime_key_readers()
            .iter()
            .find_map(|reader| match reader.as_ref() {
                crate::v1_compiler_infer::RuntimeKeyReader::PublishedMockCatalog { member } => {
                    Some(member.clone())
                }
                _ => None,
            })
            .unwrap();
        let mut operations = BTreeMap::new();
        let mut cases = BTreeMap::new();
        let mut catalogs = BTreeMap::new();
        let mut bindings = BTreeSet::new();
        for file in files {
            let content = file.read().unwrap();
            if !(content.contains("PublishedMockCase")
                || content.contains("ServiceMockCatalog")
                || content
                    .lines()
                    .any(|line| line.trim_start().starts_with("service ")))
            {
                continue;
            }
            let (owner, source) = super::read_entry(file.path().to_str().unwrap()).unwrap();
            let parsed = super::BatchFrontend::default().parse(&source);
            let tree = parsed.tree().unwrap();
            let si = Rc::new(im::hashmap! {parsed.lines.file.clone()=>parsed.lines.clone()});
            let name = |n: &Rc<crate::v1_std_core::Node>| authored_name_at(si.clone(), n.clone());
            let reference = |n: &Rc<crate::v1_std_core::Node>| {
                let path = field_access_spine(n.clone(), si.clone())
                    .unwrap_or_else(|| panic!("{owner}: expected a declaration at {:?}", n.span))
                    .dotted
                    .clone();
                super::entry_function_identity(&owner, &path)
            };
            for item in tree.children.iter() {
                if item.module_item_kind == ModuleItemService {
                    for operation in item.children.iter() {
                        let key = format!("{}.{}", name(item), name(operation));
                        operations
                            .entry(key)
                            .or_insert_with(BTreeSet::new)
                            .insert(owner.clone());
                    }
                }
                if item.module_item_kind != ModuleItemDataValue {
                    continue;
                }
                let (Some(ty), Some(body)) = (&item.type_annotation, &item.body) else {
                    continue;
                };
                let identity = format!("{owner}.{}", name(item));
                if crate::v1_compiler_infer::acquisition_type_matches(
                    tree.clone(),
                    ty.clone(),
                    member.module_path.clone(),
                    member.decl_name.clone(),
                    si.clone(),
                ) {
                    let field = |key: &str| {
                        realization_record_string_field(body.clone(), key.to_string(), si.clone())
                            .unwrap_or_else(|| panic!("{identity}.{key}"))
                    };
                    cases.insert(
                        identity.clone(),
                        format!("{}.{}", field("service"), field("operation")),
                    );
                } else if crate::v1_compiler_infer::published_mock_catalog(
                    tree.clone(),
                    item.clone(),
                    member.clone(),
                    si.clone(),
                ) {
                    catalogs.insert(
                        identity,
                        body.children.iter().map(reference).collect::<BTreeSet<_>>(),
                    );
                } else if crate::v1_compiler_infer::service_mock_binding(
                    tree.clone(),
                    item.clone(),
                    si.clone(),
                ) {
                    let target = realization_record_field_value(
                        body.clone(),
                        "cases".to_string(),
                        si.clone(),
                    )
                    .unwrap();
                    bindings.insert((owner.clone(), reference(&target)));
                }
            }
        }
        assert!(
            !cases.is_empty() && !catalogs.is_empty(),
            "cases {cases:?}, catalogs {catalogs:?}"
        );
        let mut missing = vec![];
        for (case, key) in &cases {
            let owners = operations.get(key);
            let lists: Vec<_> = catalogs
                .iter()
                .filter(|(_, entries)| entries.contains(case))
                .map(|(name, _)| name)
                .collect();
            if !owners.is_some_and(|owners| {
                owners.len() == 1
                    && owners.iter().all(|owner| {
                        lists
                            .iter()
                            .any(|catalog| bindings.contains(&(owner.clone(), (*catalog).clone())))
                    })
            }) {
                missing.push(format!(
                    "{case} -> {key} owner {owners:?} lacks binding to {lists:?}"
                ));
            }
        }
        for (catalog, entries) in &catalogs {
            for case in entries {
                if !cases.contains_key(case) {
                    missing.push(format!("{catalog} references unknown case {case}"));
                }
            }
        }
        for (owner, target) in bindings {
            if !catalogs.contains_key(&target) {
                missing.push(format!("{owner} binds unknown catalog {target}"));
            }
        }
        assert!(missing.is_empty(), "{}", missing.join("\n"));
    }

    #[test]
    fn module_prefixes_preserve_data_followed_by_a_field() {
        let (dir, root, entry) =
            qualified_fixture("consumer", "fn main() -> Bool { qp.lib.config.enabled }\n");
        fs::write(
            dir.join("config.dag"),
            "module qp.lib.config\nfn unrelated() -> Bool { false }\n",
        )
        .unwrap();
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{functions:?}: {}", e.message()));
            assert_eq!(
                main_value(&resolved.graph, resolved.source_indices),
                "Bool(true)"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn qualified_requests_seed_their_own_modules() {
        use crate::cli_run::{
            load_entry_for_functions, run_named_function, EntrySession, ProgramEntry,
        };
        use crate::v1_interpreter::{ExecutionMode, Value};
        let (dir, root, entry) = qualified_fixture("a", "fn main() -> Bool { true }\n");
        fs::write(
            dir.join("z.dag"),
            "module qp.z\nfn main() -> Bool { false }\nfn skipped() -> Int { false }\n",
        )
        .unwrap();
        let roots = [root];
        let session = EntrySession::per_entry(&roots);
        for functions in [
            &["qp.z.main"][..],
            &["main", "qp.z.main"][..],
            &["qp.z.main", "qp.a.main"][..],
        ] {
            let (_, ctx, _) = load_entry_for_functions(
                &session,
                ProgramEntry::Path(&entry),
                functions,
                ExecutionMode::Hermetic,
                None,
                None,
            )
            .unwrap_or_else(|e| panic!("{functions:?}: {e}"));
            let foreign = run_named_function(&ctx, "qp.z.main", &[]);
            assert!(
                matches!(foreign, Ok(Value::Bool(false))),
                "{functions:?}: {foreign:?}"
            );
            if let Some(local) = functions.iter().find(|f| **f != "qp.z.main") {
                assert!(matches!(
                    run_named_function(&ctx, local, &[]),
                    Ok(Value::Bool(true))
                ));
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn local_operation_records_do_not_request_services() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "type OperationRef { path: String, service: String }\nfn main() -> Bool {\n  let r = OperationRef { path: \"notes.txt\", service: \"text\" }\n  r.service == \"text\"\n}\n");
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{functions:?}: {}", e.message()));
            assert_eq!(
                main_value(&resolved.graph, resolved.source_indices),
                "Bool(true)"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_builtin_read_needs_no_sibling_to_load_its_service() {
        for sibling in ["", "fn sibling() -> Bool { extdeps.filesystem.filesystem_io.filesystem_listing_names_entry(listing: \"a\", name: \"a\") }"] {
            let (dir, root, entry) = qualified_fixture("consumer",
                &format!("fn main() -> Bool {{ filesystem_read(path: \"dag/extdeps/shell.dag\").content != \"\" }}\n{sibling}\n"));
            let mut roots = governed_roots();
            roots.push(root);
            let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            for functions in [&[][..], &["main","sibling"][..], &["main"][..]] {
                if functions.len()>1 && sibling.is_empty(){continue;}
                let resolved = session.resolve_path(&entry, functions).unwrap_or_else(|e| panic!("{functions:?}: {}", e.message()));
                assert_eq!(main_value(&resolved.graph, resolved.source_indices), "Bool(true)", "{functions:?}");
            }
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn a_service_reaches_clock_and_its_auth_environment_without_a_sibling() {
        let roots = governed_roots();
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        let path = "dag/extdeps/google/sheets.dag";
        let resolved = session
            .resolve_path(path, &["extdeps.google.sheets.sheets.Spreadsheets"])
            .unwrap_or_else(|e| panic!("{}", e.message()));
        let missing: Vec<_> = [("extdeps.clock", "Clock"), ("extdeps.shell", "shell.Env")]
            .into_iter()
            .filter(|(owner, name)| {
                !resolved.graph.modules.iter().any(|m| {
                    m.type_env.module_path == *owner && m.items.iter().any(|i| i.name == *name)
                })
            })
            .collect();
        assert!(missing.is_empty(), "{path}: {missing:?}");
    }

    #[test]
    fn a_sibling_cannot_change_the_requested_answer_or_refusal() {
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode};
        let (dir, root, entry) = qualified_fixture(
            "a",
            r#"
type StatusEvent = Arrived { count: Int } | Gone
fn event() -> StatusEvent { Arrived { count: 1 } }
fn counted(e: StatusEvent) -> Bool { match e { Arrived { count: n } => n == 1  Gone => false } }
type OperationRef { path: String, service: String }
type PublishedMockCase { operation_key: String }
data catalog: List<PublishedMockCase> = [PublishedMockCase { operation_key: "unrelated" }]
data service_path: String = "dag/extdeps/shell.dag"
fn operation_ref() -> std.operation_argv.OperationRef {
  std.operation_argv.OperationRef { path: service_path, service: "shell.Move", operation: "File" }
}
fn expected() -> test.fixture.demanded_scope.wire_decode.Status { InReview }
fn main() -> Bool {
  let a = v2.std.node.host_text_type_node()
  let b = v2.std.node.host_text_type_node()
  let r = OperationRef { path: "notes.txt", service: "text" }
  counted(event()) && qp.keys.published_answer() && qp.lib.config.enabled && qp.lib.twice(x: 3) == 6 && r.service == "text" &&
    v2.std.diagnostic.node_locus(node: a) == v2.std.diagnostic.node_locus(node: b) &&
    v2.std.node.node_occurrence(node: a) == v2.std.node.node_occurrence(node: b) &&
    expected() == test.fixture.demanded_scope.wire_decode.selected() &&
    operation_ref().service == "shell.Move" &&
    test.fixture.m4_universal_governed_probe.GovernedUniversalProbe.Allowed().ok == "universal-published-realized" &&
    filesystem_read(path: "dag/extdeps/shell.dag").content != ""
}
fn refused() -> Bool {
  qp.keys.published_answer() && extdeps.clock.Clock.UnixSecs().unix_secs != ""
}
fn other() -> Bool { qp.z.main() }
fn published() -> Bool { count(test.fixture.m4_universal_governed_corpus.m4_universal_governed_probe_corpus) == 1 }
fn disk() -> Bool { extdeps.filesystem.filesystem_io.filesystem_listing_names_entry(listing: "a", name: "a") }
fn clock() -> extdeps.clock.CapturedInstant { extdeps.clock.captured_point(at: 1) }
fn environment() -> Bool { count(extdeps.shell.posix_command_v_check_argv(command: "a" as std.types.NonEmptyStr)) > 0 }
fn routed() -> Bool {
  let n = v2.std.node.host_text_type_node()
  let l = v2.std.diagnostic.node_locus(node: n)
  let o = v2.std.node.node_occurrence(node: n)
  v2.std.diagnostic.locus_eq(a: l, b: l) && v2.std.node.node_occurrence_eq(a: o, b: o)
}
fn wire() -> std.serialization.VariantEncoding { test.fixture.demanded_scope.wire_decode.wire_contract }
fn frame() -> std.operation_argv.OperationRef {
  std.operation_argv.OperationRef { path: "dag/extdeps/shell.dag", service: "shell.Move", operation: "File" }
}
fn unrelated() -> Bool { count(catalog) == 1 }
fn foreign_event() -> qp.tags.StatusEvent { qp.tags.Sent }
fn foreign_catalog() -> Bool { qp.other_keys.duplicate() }
fn foreign_filesystem() -> Bool { qp.disk.write() }
"#,
        );
        for (file, body) in [
            (
                "tags",
                r#"module qp.tags
import std.serialization { CoproductWireContract, VariantEncoding, VariantNaming }
type StatusEvent = Sent | Returned
data event_wire: CoproductWireContract = {
  coproduct: std.decl_ref.DeclarationRef { module_path: "qp.tags", decl_name: "StatusEvent", field: std.decl_ref.WholeDeclaration }
  encoding: InternallyTaggedObject { tag_field: "event", naming: SnakeCase }
}
"#,
            ),
            (
                "keys",
                r#"module qp.keys
import std.hermetic_replay { PublishedMockCase, ServiceMockCatalog }
service KeyOwner {
  operation Read {
    input {}
    output { text: String from "stdout" }
    readonly
    transport shell { argv: ["true"] }
    exit { 0 => Unit
      nonzero => String "failed" }
    mock_response { 0 => { text: "local" } "local read" }
  }
  operation Check {
    input {}
    output { text: String from "stdout" }
    readonly
    transport shell { argv: ["true"] }
    exit { 0 => Unit
      nonzero => String "failed" }
    mock_response { 0 => { text: "checked" } "local check" }
  }
}
data published_keys: List<PublishedMockCase> = [
  PublishedMockCase { service: "KeyOwner", operation: "Read", operation_key: "KeyOwner.Read", case_id: 0 },
  PublishedMockCase { service: "KeyOwner", operation: "Check", operation_key: "KeyOwner.Check", case_id: 1 }
]
data binding: ServiceMockCatalog = ServiceMockCatalog { cases: qp.keys.published_keys }
fn published_answer() -> Bool { KeyOwner.Check().text == "checked" }
"#,
            ),
            (
                "other_keys",
                r#"module qp.other_keys
service KeyOwner {
  operation Read {
    input {}
    output { text: String from "stdout" }
    readonly
    transport shell { argv: ["true"] }
    exit { 0 => Unit
      nonzero => String "failed" }
  }
}
fn duplicate() -> Bool { KeyOwner.Read().text == "" }
"#,
            ),
            (
                "disk",
                r#"module qp.disk
service Filesystem {
  operation Write {
    input {}
    output { text: String from "stdout" }
    readonly
    transport shell { argv: ["true"] }
    exit { 0 => Unit
      nonzero => String "failed" }
  }
}
fn write() -> Bool { Filesystem.Write().text == "" }
"#,
            ),
            ("z", "module qp.z\nfn main() -> Bool { false }\n"),
            (
                "config",
                "module qp.lib.config\nfn unused() -> Bool { false }\n",
            ),
            (
                "twice",
                "module qp.lib.twice\nfn unused() -> Bool { false }\n",
            ),
        ] {
            fs::write(dir.join(format!("{file}.dag")), body).unwrap();
        }
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        assert_full_acquires_selection(&session, &entry, &["main", "refused"]);
        for requested in ["main", "refused"] {
            let answer = |names: &[&str]| {
                let r = session
                    .resolve_path(&entry, names)
                    .unwrap_or_else(|e| panic!("{names:?}: {}", e.message()));
                let ctx = crate::cli_run::make_eval_context(
                    &r.graph,
                    r.source_indices,
                    ExecutionMode::Hermetic,
                );
                if requested == "main" {
                    assert!(
                        r.graph
                            .modules
                            .iter()
                            .any(|m| m.type_env.module_path == "extdeps.shell"
                                && m.items.iter().any(|i| i.name == "shell.Move")),
                        "{names:?}"
                    );
                }
                let result = evaluate_entry(&ctx, &format!("qp.a.{requested}"), &[]);
                let keys = crate::v1_interpreter::resolve_published_mock_keys(&ctx).unwrap();
                if requested == "main" {
                    assert!(
                        keys.contains("KeyOwner.Read") && keys.contains("KeyOwner.Check"),
                        "{names:?}: {keys:?}"
                    );
                    let event = evaluate_entry(&ctx, "qp.a.event", &[]).unwrap();
                    let wire = crate::cli_run::value_to_wire_json(&event, &ctx);
                    if names.is_empty() || names.contains(&"foreign_event") {
                        assert!(wire.unwrap_err().contains("StatusEvent"));
                    } else {
                        assert_eq!(
                            wire.unwrap(),
                            serde_json::json!({"_variant":"Arrived","count":1})
                        );
                    }
                }
                (format!("{result:?}"), keys)
            };
            let alone = answer(&[requested]);
            if requested == "main" {
                assert_eq!(alone.0, "Ok(Bool(true))");
            } else {
                assert!(
                    alone.0.contains("HostEffectRefused")
                        && alone.0.contains("UnixSecs")
                        && alone.0.contains("NoMockResponse"),
                    "{alone:?}"
                );
            }
            assert_eq!(answer(&[]), alone, "{requested} full");
            for sibling in [
                "main",
                "refused",
                "other",
                "qp.z.main",
                "published",
                "disk",
                "clock",
                "environment",
                "routed",
                "wire",
                "frame",
                "unrelated",
                "foreign_event",
                "foreign_catalog",
                "foreign_filesystem",
            ] {
                if requested != sibling {
                    assert_eq!(
                        answer(&[requested, sibling]),
                        alone,
                        "{requested} plus {sibling}"
                    );
                }
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn duplicate_service_operations_refuse_only_at_the_call() {
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode, InterpError, Value};
        let service = |answer: &str| {
            format!(
                r#"service Probe {{
  operation Get {{
    input {{}}
    output {{ ok: String from "stdout" }}
    readonly
    transport shell {{ argv: ["true"] }}
    exit {{
      0 => Unit
      nonzero => String "failed"
    }}
    mock_response {{
      0 => {{ ok: "{answer}" }} "probe"
    }}
  }}
}}
"#
            )
        };
        let (dir,root,path)=qualified_fixture("a",&format!("{}\nfn main() -> Bool {{ Probe.Get().ok == \"a\" }}\nfn sibling() -> Bool {{ qp.z.Probe.Get().ok == \"z\" }}\nfn independent() -> Bool {{ true }}\n",service("a")));
        fs::write(
            dir.join("qp/z.dag"),
            format!("module qp.z\n{}", service("z")),
        )
        .unwrap();
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        for names in [
            &["main"][..],
            &["main", "sibling", "independent"][..],
            &[][..],
        ] {
            let r = session
                .resolve_path(&path, names)
                .unwrap_or_else(|e| panic!("{names:?}: {}", e.message()));
            let ctx = crate::cli_run::make_eval_context(
                &r.graph,
                r.source_indices,
                ExecutionMode::Hermetic,
            );
            let result = evaluate_entry(&ctx, "qp.a.main", &[]);
            if names.len() == 1 {
                assert!(matches!(result, Ok(Value::Bool(true))), "{result:?}");
                continue;
            }
            let Err(InterpError::NoSuchFunction { name }) = result else {
                panic!("{names:?}: {result:?}")
            };
            for expected in ["Probe.Get", "qp.a.Probe", "qp.z.Probe", "a.dag:", "z.dag:"] {
                assert!(name.contains(expected), "{names:?}: {name}");
            }
            assert!(matches!(
                evaluate_entry(&ctx, "qp.a.independent", &[]),
                Ok(Value::Bool(true))
            ));
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_record_never_encodes_under_a_siblings_conflicting_field_name() {
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode};
        for (entry, foreign) in [("z", "a"), ("a", "z")] {
            for other in ["foreign", "local", "flag"] {
                let annotation = if other == "flag" {
                    String::new()
                } else {
                    format!(" from \"{other}\"")
                };
                let (dir, root, path) = qualified_fixture(
                    entry,
                    &format!(
                        r#"type Shared {{ flag: Bool from "local" }}
fn main() -> Shared {{ Shared {{ flag: true }} }}
fn sibling() -> qp.{foreign}.Shared {{ qp.{foreign}.Shared {{ flag: false }} }}
"#
                    ),
                );
                fs::write(
                    dir.join(format!("qp/{foreign}.dag")),
                    format!("module qp.{foreign}\ntype Shared {{ flag: Bool{annotation} }}\n"),
                )
                .unwrap();
                let session =
                    DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
                for names in [&["main"][..], &["main", "sibling"][..], &[][..]] {
                    let r = session
                        .resolve_path(&path, names)
                        .unwrap_or_else(|e| panic!("{names:?}: {}", e.message()));
                    let ctx = crate::cli_run::make_eval_context(
                        &r.graph,
                        r.source_indices,
                        ExecutionMode::Hermetic,
                    );
                    let record = evaluate_entry(&ctx, &format!("qp.{entry}.main"), &[]).unwrap();
                    let answer = crate::cli_run::value_to_wire_json(&record, &ctx);
                    if names.len() == 1 || other == "local" {
                        assert_eq!(answer.unwrap(), serde_json::json!({"local": true}));
                    } else {
                        let refusal = answer.unwrap_err();
                        for expected in [
                            "Shared.flag",
                            "qp.a",
                            "qp.z",
                            "a.dag",
                            "z.dag",
                            "local",
                            other,
                        ] {
                            assert!(refusal.contains(expected), "{names:?}: {refusal}");
                        }
                    }
                }
                fs::remove_dir_all(dir).unwrap();
            }
        }
    }

    #[test]
    fn the_default_enum_tag_competes_with_explicit_encodings() {
        use crate::v1_interpreter::{evaluate_entry, ExecutionMode};
        let (dir, root, entry) = qualified_fixture(
            "a",
            r#"type Event = Arrived { count: Int } | Gone
fn main() -> Event { Arrived { count: 1 } }
fn other() -> qp.z.Event { qp.z.Left }
"#,
        );
        fs::write(dir.join("qp/z.dag"),r#"module qp.z
import std.serialization { CoproductWireContract, VariantEncoding, VariantNaming }
type Event = Sent { count: Int } | Left
data event_wire: CoproductWireContract = {
  coproduct: std.decl_ref.DeclarationRef { module_path: "qp.z", decl_name: "Event", field: std.decl_ref.WholeDeclaration }
  encoding: InternallyTaggedObject { tag_field: "event", naming: SnakeCase }
}
"#).unwrap();
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for names in [&["main"][..], &["main", "other"][..], &[][..]] {
            let r = session
                .resolve_path(&entry, names)
                .unwrap_or_else(|e| panic!("{names:?}: {}", e.message()));
            let ctx = crate::cli_run::make_eval_context(
                &r.graph,
                r.source_indices,
                ExecutionMode::Hermetic,
            );
            let value = evaluate_entry(&ctx, "qp.a.main", &[]).unwrap();
            let answer = crate::cli_run::value_to_wire_json(&value, &ctx);
            if names.len() == 1 {
                assert_eq!(
                    answer.unwrap(),
                    serde_json::json!({"_variant":"Arrived","count":1})
                );
            } else {
                let reason = answer.unwrap_err();
                assert!(
                    ["Event", "a.dag", "z.dag"]
                        .iter()
                        .all(|s| reason.contains(s)),
                    "{reason}"
                );
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    #[ignore = "live-corpus: compares service owner bindings on selected and full entries"]
    fn the_interpreter_finds_each_declared_mock_binding_at_both_widths() {
        use crate::v1_std_core::{authored_name_at, ParsedModuleItemKind::ModuleItemService};
        let roots = governed_roots();
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        let mut files = vec![];
        for root in roots {
            crate::cli_run::collect_dag_files_result(Path::new(&root), &mut files).unwrap();
        }
        use std::collections::BTreeSet;
        let mut expected = BTreeSet::new();
        let mut actual = [BTreeSet::new(), BTreeSet::new()];
        for file in files {
            if !file.read().unwrap().contains("ServiceMockCatalog") {
                continue;
            }
            let path = file.path().to_str().unwrap();
            let (owner, source) = super::read_entry(path).unwrap();
            let parsed = super::BatchFrontend::default().parse(&source);
            let tree = parsed.tree().unwrap();
            let si = Rc::new(im::hashmap! {parsed.lines.file.clone()=>parsed.lines.clone()});
            let declared = tree
                .children
                .iter()
                .filter(|n| {
                    crate::v1_compiler_infer::service_mock_binding(
                        tree.clone(),
                        (*n).clone(),
                        si.clone(),
                    )
                })
                .map(|n| format!("{owner}.{}", authored_name_at(si.clone(), n.clone())))
                .collect::<BTreeSet<_>>();
            if declared.is_empty() {
                continue;
            }
            let service = tree
                .children
                .iter()
                .find(|item| item.module_item_kind == ModuleItemService)
                .unwrap_or_else(|| panic!("no service in {owner}"));
            let select = format!("{owner}.{}", authored_name_at(si, service.clone()));
            expected.extend(declared);
            use crate::v1_compiler_infer::DeclarationScope::{EveryDeclaration, ReachableFrom};
            let selected = ReachableFrom {
                requested: Rc::new(im::vector![select]),
            };
            for (set, scope) in actual.iter_mut().zip([selected, EveryDeclaration]) {
                let options =
                    crate::v1_compiler_compile::run_settle_compile_options(Rc::new(scope));
                let (sources, settled) = session
                    .settle(&owner, &source, options)
                    .unwrap_or_else(|e| panic!("{owner}: {e:?}"));
                let graph = settled
                    .graph
                    .as_ref()
                    .unwrap_or_else(|| panic!("no typed graph for {owner}"));
                let indices = Rc::new(
                    settled
                        .source_indices
                        .iter()
                        .map(|(k, v)| (k.clone(), v.clone()))
                        .collect(),
                );
                let ctx = crate::cli_run::make_eval_context(
                    graph,
                    indices,
                    crate::v1_interpreter::ExecutionMode::Hermetic,
                );
                let module = ctx.typed_module_for_authored_path(&owner).unwrap();
                for item in crate::v1_interpreter::service_mock_bindings(&ctx, &module) {
                    set.insert(format!("{owner}.{}", item.name));
                }
                match super::resolved_entry(sources, settled) {
                    Ok(_) => eprintln!(
                        "{owner} keys {:?}",
                        crate::v1_interpreter::resolve_published_mock_keys(&ctx).unwrap()
                    ),
                    Err(e) => eprintln!(
                        "{owner} binding identities only, entry refused {}",
                        e.message()
                    ),
                }
            }
        }
        assert!(!expected.is_empty());
        for found in actual {
            assert_eq!(found, expected);
        }
    }

    #[test]
    fn a_catalog_uses_its_provider_even_with_a_duplicate_operation() {
        let service = r#"service Probe {
  operation Get {
    input {}
    output { ok: String from "stdout" }
    readonly
    transport shell { argv: ["true"] }
    exit {
      0 => Unit
      nonzero => String "failure"
    }
    mock_response {
      0 => { ok: "a" } "available"
    }
  }
  operation Hidden {
    input {}
    output { ok: String from "stdout" }
    readonly
    transport shell { argv: ["true"] }
    exit {
      0 => Unit
      nonzero => String "failure"
    }
    mock_response {
      0 => { ok: "secret" } "unpublished"
    }
  }
}
"#;
        for duplicate in [false, true] {
            let other = if duplicate { "qp.z.hit()" } else { "true" };
            let (dir, root, entry) = qualified_fixture(
                "a",
                &format!(
                    r#"import std.hermetic_replay {{ PublishedMockCase }}
{service}
data published: List<PublishedMockCase> = [PublishedMockCase {{ service: "Probe", operation: "Get", operation_key: "Probe.Get", case_id: 1 }}]
data binding: std.hermetic_replay.ServiceMockCatalog = std.hermetic_replay.ServiceMockCatalog {{ cases: qp.a.published }}
fn main() -> Bool {{ Probe.Get().ok == "a" }}
fn hidden() -> Bool {{ Probe.Hidden().ok == "secret" }}
fn other() -> Bool {{ {other} }}
fn independent() -> Bool {{ true }}
"#
                ),
            );
            fs::write(
                dir.join("qp/z.dag"),
                format!("module qp.z\n{service}\nfn hit() -> Bool {{ Probe.Get().ok == \"a\" }}\n"),
            )
            .unwrap();
            let mut roots = governed_roots();
            roots.push(root);
            let session =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            for names in [
                &["main"][..],
                &["hidden"][..],
                &["main", "hidden", "independent"][..],
                &["main", "other"][..],
                &[][..],
            ] {
                let r = session
                    .resolve_path(&entry, names)
                    .unwrap_or_else(|e| panic!("{names:?}: {}", e.message()));
                let ctx = crate::cli_run::make_eval_context(
                    &r.graph,
                    r.source_indices,
                    crate::v1_interpreter::ExecutionMode::Hermetic,
                );
                let keys = crate::v1_interpreter::resolve_published_mock_keys(&ctx).unwrap();
                assert_eq!(
                    keys,
                    std::collections::HashSet::from(["Probe.Get".to_string()]),
                    "{names:?}"
                );
                if !duplicate || (!names.contains(&"other") && !names.is_empty()) {
                    if names.contains(&"main") || names.is_empty() {
                        let actual = crate::v1_interpreter::evaluate_entry(&ctx, "qp.a.main", &[]);
                        assert!(
                            matches!(actual, Ok(crate::v1_interpreter::Value::Bool(true))),
                            "{names:?} {actual:?}"
                        );
                    }
                    if names.contains(&"hidden") || names.is_empty() {
                        let refusal =
                            crate::v1_interpreter::evaluate_entry(&ctx, "qp.a.hidden", &[])
                                .unwrap_err();
                        assert!(
                            format!("{refusal:?}").contains("UnpublishedMockCase"),
                            "{names:?} {refusal:?}"
                        );
                    }
                }
            }
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn imported_operation_and_catalog_types_keep_their_edges() {
        let (dir, root, entry) = qualified_fixture(
            "a",
            r#"import std.operation_argv { OperationRef }
import std.hermetic_replay { PublishedMockCase }
data published: List<PublishedMockCase> = []
fn main() -> OperationRef { OperationRef { path: "dag/extdeps/shell.dag", service: "shell.Move", operation: "File" } }
"#,
        );
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        let r = session
            .resolve_path(&entry, &["main"])
            .unwrap_or_else(|e| panic!("{}", e.message()));
        for (owner, decl) in [("extdeps.shell", "shell.Move"), ("qp.a", "published")] {
            assert!(
                r.graph
                    .modules
                    .iter()
                    .any(|m| m.type_env.module_path == owner
                        && m.items.iter().any(|item| item.name == decl)),
                "{owner}.{decl}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_foreign_filesystem_cannot_supply_the_builtin() {
        let (dir, root, entry) = qualified_fixture(
            "a",
            r#"service Filesystem {
  operation Read {
    input { path: String }
    output { content: String from "stdout", success: Bool from "success" }
    readonly
    transport shell { argv: ["true"] }
    exit {
      0 => Unit
      nonzero => String "failed"
    }
    mock_response {
      0 => { content: "foreign", success: true } "wrong owner"
    }
  }
}
fn main() -> Bool { filesystem_read(path: "file").content == "foreign" }
fn other() -> Bool { Filesystem.Read(path: "file").content == "foreign" }
"#,
        );
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        for names in [&["main", "other"][..], &[][..], &["main"][..]] {
            let result = match session.resolve_path(&entry, names) {
                Ok(r) => main_value(&r.graph, r.source_indices),
                Err(e) => e.message().to_string(),
            };
            assert!(
                result.contains("extdeps.filesystem.filesystem_io"),
                "{names:?}: {result}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn bound_path_variables_do_not_read_module_constants() {
        for body in [
            "fn main(path: String) -> std.operation_argv.OperationRef { REF }",
            "fn main() -> std.operation_argv.OperationRef { let path = \"runtime\"\n REF }",
            "fn main() -> List<std.operation_argv.OperationRef> { map([\"runtime\"], path => REF) }",
            "type Source = File { name: String } | Nil\nfn main(source: Source) -> std.operation_argv.OperationRef { match source { File { name: path } => REF  Nil => std.operation_argv.OperationRef { path: \"dag/extdeps/shell.dag\", service: \"shell.Move\", operation: \"File\" } } }",
        ] {
            let body=body.replace("REF",r#"std.operation_argv.OperationRef { path: path, service: "shell.Move", operation: "File" }"#);
            let (dir,root,entry)=qualified_fixture("a",&format!("data path: String = \"notes.txt\"\n{body}\n"));
            let mut roots=governed_roots();roots.push(root);
            let session=DemandAcquisition::for_entry(&roots,CustomRootDuplicate::Refuse).unwrap();
            session.resolve_path(&entry,&["main"]).unwrap_or_else(|e|panic!("{body}: {}",e.message()));
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn different_tag_fields_cannot_default_to_an_unrelated_policy() {
        let contract = |module: &str, tag: &str| {
            format!(
                r#"import std.serialization {{ CoproductWireContract, VariantEncoding, VariantNaming }}
type Event = Arrived {{ count: Int }} | Left
data event_wire: CoproductWireContract = {{
  coproduct: std.decl_ref.DeclarationRef {{ module_path: "{module}", decl_name: "Event", field: std.decl_ref.WholeDeclaration }}
  encoding: InternallyTaggedObject {{ tag_field: "{tag}", naming: SnakeCase }}
}}
"#
            )
        };
        let (dir, root, entry) = qualified_fixture("a", &format!("{}\nfn main() -> Event {{ Arrived {{ count: 1 }} }}\nfn other() -> qp.z.Event {{ qp.z.Left }}\n",contract("qp.a","kind")));
        fs::write(
            dir.join("qp/z.dag"),
            format!("module qp.z\n{}", contract("qp.z", "event")),
        )
        .unwrap();
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for names in [&["main"][..], &["main", "other"][..], &[][..]] {
            let r = session
                .resolve_path(&entry, names)
                .unwrap_or_else(|e| panic!("{names:?}: {}", e.message()));
            let policy = crate::cli_run::resolve_coproduct_wire_policy(
                "Event",
                &r.graph.modules.iter().cloned().collect::<Vec<_>>(),
                r.source_indices.as_ref(),
            )
            .unwrap_or_else(|| panic!("no policy for {names:?}"));
            if names.len() == 1 {
                assert!(policy.error_message.is_none());
            } else {
                let error = policy.error_message.as_ref().unwrap();
                assert!(
                    ["Event", "a.dag", "z.dag"]
                        .iter()
                        .all(|part| error.contains(part)),
                    "{error}"
                );
            }
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_admitted_catalog_keeps_its_qualified_member_type() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "fn main() -> Bool { extdeps.filesystem.mock_corpus.filesystem_mock_case_write_committed.case_id == 0 }\n");
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{}", e.message()));
            let rows = resolved
                .graph
                .modules
                .iter()
                .find(|m| m.type_env.module_path == "extdeps.filesystem.mock_corpus")
                .unwrap();
            assert!(
                rows.items
                    .iter()
                    .any(|row| row.name == "filesystem_published_mock_corpus"),
                "{functions:?}"
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn admitted_clock_and_environment_keep_the_interpreter_operations() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "fn main() -> Bool {\n  let instant = extdeps.clock.captured_point(at: 1)\n  let args = extdeps.shell.posix_command_v_check_argv(command: \"a\" as std.types.NonEmptyStr)\n  count(args) > 0\n}\n");
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{}", e.message()));
            let missing: Vec<_> = [
                ("extdeps.clock", "Clock", "UnixSecs"),
                ("extdeps.shell", "shell.Env", "Get"),
            ]
            .into_iter()
            .filter(|(owner, service, op)| {
                !resolved.graph.modules.iter().any(|m| {
                    m.type_env.module_path == *owner
                        && m.items.iter().any(|item| {
                            item.name == *service
                                && item.children.iter().any(|child| {
                                    crate::v1_std_core::authored_name_at(
                                        resolved.source_indices.clone(),
                                        child.clone(),
                                    ) == *op
                                })
                        })
                })
            })
            .collect();
            assert!(missing.is_empty(), "{functions:?}: {missing:?}");
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_builtin_filesystem_read_keeps_its_admitted_service() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "fn main() -> Bool { extdeps.filesystem.filesystem_io.filesystem_listing_names_entry(listing: \"a\", name: \"a\") && filesystem_read(path: \"dag/extdeps/shell.dag\").content != \"\" }\n");
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{}", e.message()));
            let answer = main_value(&resolved.graph, resolved.source_indices);
            assert_eq!(answer, "Bool(true)", "{functions:?}");
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn a_loaded_mock_catalog_governs_the_same_keys_after_selection() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "type PublishedMockCase { operation_key: String, service: String, operation: String, case_id: Int }\ndata catalog: List<PublishedMockCase> = [PublishedMockCase { operation_key: \"Probe.Allowed\", service: \"Probe\", operation: \"Allowed\", case_id: 0 }]\nfn main() -> Bool { true }\n");
        let mut roots = governed_roots();
        roots.push(root);
        let session = DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
        for functions in [&[][..], &["main"][..]] {
            let resolved = session
                .resolve_path(&entry, functions)
                .unwrap_or_else(|e| panic!("{}", e.message()));
            let ctx = crate::cli_run::make_eval_context(
                &resolved.graph,
                resolved.source_indices,
                crate::v1_interpreter::ExecutionMode::Hermetic,
            );
            let keys = crate::v1_interpreter::resolve_published_mock_keys(&ctx).unwrap();
            assert!(keys.is_empty(), "{functions:?}: {keys:?}");
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn selected_and_full_entries_execute_routed_equality() {
        for comparison in [
            "v2.std.node.node_occurrence(node: a) == v2.std.node.node_occurrence(node: b)",
            "v2.std.diagnostic.node_locus(node: a) == v2.std.diagnostic.node_locus(node: b)",
        ] {
            let (dir, root, entry) = qualified_fixture("consumer",&format!(
                "fn main() -> Bool {{\n  let a = v2.std.node.host_text_type_node()\n  let b = v2.std.node.host_text_type_node()\n  {comparison}\n}}\n"
            ));
            let mut roots = governed_roots();
            roots.push(root);
            let session =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            for functions in [&[][..], &["main"][..]] {
                let resolved = session
                    .resolve_path(&entry, functions)
                    .unwrap_or_else(|e| panic!("{comparison} {functions:?}: {}", e.message()));
                assert_eq!(
                    main_value(&resolved.graph, resolved.source_indices),
                    "Bool(true)",
                    "{comparison} {functions:?}"
                );
            }
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn loading_one_foreign_owner_does_not_bind_a_bare_variant_or_function() {
        for (owner, other) in [("qp.lib", "qp.other"), ("qp.other", "qp.lib")] {
            for (ty, expression, bare) in [("Color", "Red", "Red"), ("Int", "twice(x: 3)", "twice")]
            {
                let result_type = |module: &str| match ty {
                    "Color" => format!("{module}.Color"),
                    _ => ty.to_owned(),
                };
                let (dir, root, entry) = qualified_fixture(
                    "consumer",
                    &format!(
                        "fn reached() -> {} {{ {owner}.{expression} }}\n\
                         fn unused() -> {} {{ {other}.{expression} }}\n\
                         fn main() -> Bool {{ reached() == {expression} }}\n",
                        result_type(owner),
                        result_type(other)
                    ),
                );
                fs::write(
                    dir.join("qp/other.dag"),
                    "module qp.other\ntype Color = Red | Blue\nfn twice(x: Int) -> Int { x }\n",
                )
                .unwrap();
                let roots = [root];
                for full in [false, true] {
                    let session =
                        DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
                    let result = if full {
                        let (module, source) = super::read_entry(&entry).unwrap();
                        let (sources, resolved) = session
                            .settle(
                                &module,
                                &source,
                                v1_compiler_compile::default_compile_pipeline_options(),
                            )
                            .unwrap();
                        super::resolved_entry(sources, resolved)
                    } else {
                        session.resolve_path(&entry, &["main"])
                    };
                    let admitted = session.layout_admitted.borrow();
                    assert!(admitted.contains_key(owner), "{admitted:?}");
                    assert_eq!(admitted.contains_key(other), full, "{admitted:?}");
                    let refusal = result
                        .err()
                        .unwrap_or_else(|| panic!("{owner} bound bare {bare} with full={full}"));
                    let message = refusal.message();
                    assert!(
                        message.lines().any(|line| line.contains("consumer.dag:5:")
                            && line.contains(&format!("'{bare}'"))),
                        "{message}"
                    );
                }
                fs::remove_dir_all(dir).unwrap();
            }
        }
    }

    #[test]
    fn a_wildcard_import_does_not_realize_a_foreign_homonym() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "import qp.sibling\nfn main() -> Bool { qp.sibling.needed() && qp.lib.twice(x: 3) == 6 }\n");
        fs::write(dir.join("qp/sibling.dag"), "module qp.sibling\nfn needed() -> Bool { true }\nfn twice(x: Int) -> Int { \"wrong\" }\n").unwrap();
        let session = DemandAcquisition::for_entry(&[root], CustomRootDuplicate::Refuse).unwrap();
        let selected = session
            .resolve_path(&entry, &["main"])
            .unwrap_or_else(|e| panic!("{}", e.message()));
        assert_eq!(
            main_value(&selected.graph, selected.source_indices),
            "Bool(true)"
        );
        let refused = session
            .resolve_path(&entry, &[] as &[&str])
            .err()
            .expect("full check reaches the other body");
        assert!(
            refused.message().contains("sibling.dag:3:"),
            "{}",
            refused.message()
        );
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn an_unmappable_operation_path_refuses_at_the_reader() {
        for service in ["\"shell.Move\"", "computed"] {
            let (dir, root, entry) = qualified_fixture("consumer", &format!(
                "data computed: String = \"shell.Move\"\nfn main() -> std.operation_argv.OperationRef {{ std.operation_argv.OperationRef {{ path: \"../shell.dag\", service: {service}, operation: \"File\" }} }}\n"
            ));
            let mut roots = governed_roots();
            roots.push(root);
            let session =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            let refused = session
                .resolve_path(&entry, &["main"])
                .err()
                .expect("path outside layout");
            assert!(
                refused.message().contains("consumer.dag:4:")
                    && refused.message().contains("../shell.dag"),
                "{}",
                refused.message()
            );
            fs::remove_dir_all(dir).unwrap();
        }
    }

    #[test]
    fn scoped_provider_refusals_keep_the_site_and_the_read_failure() {
        let (dir, root, entry) = qualified_fixture("consumer",
            "fn take(t: v2.std.text.String) -> Int { 0 }\nfn main(s: String) -> Int { take(t: s) }\n");
        let mut roots = governed_roots();
        roots.push(root);
        for (answer, expected) in [
            (
                Err("unreadable".to_string()),
                "its module could not be read",
            ),
            (Ok(None), "its module is not in the source pool"),
        ] {
            let session =
                DemandAcquisition::for_entry(&roots, CustomRootDuplicate::Refuse).unwrap();
            session
                .reads
                .borrow_mut()
                .insert("std.coercion".to_owned(), (answer, Default::default()));
            let refused = session
                .resolve_path(&entry, &["main"])
                .err()
                .expect("missing provider");
            assert!(
                refused.message().contains("consumer.dag:4:")
                    && refused.message().contains(expected),
                "{}",
                refused.message()
            );
        }
        fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn same_named_functions_are_selected_by_their_owner() {
        let (dir, root, entry) = qualified_fixture(
            "consumer",
            "fn main() -> Bool { qp.lib.twice(x: qp.lib.base) == 6 }\nfn twice(x: Int) -> Int { \"wrong\" }\n",
        );
        let roots = [root];
        let (selected, lines) =
            super::resolve_entry_graph_demand_acquired_scoped(&roots, &entry, &["main".into()])
                .unwrap();
        assert_eq!(main_value(&selected, lines), "Bool(true)");
        for functions in [vec!["qp.consumer.twice".into()], vec![]] {
            let refusal =
                super::resolve_entry_graph_demand_acquired_scoped(&roots, &entry, &functions)
                    .unwrap_err();
            assert!(refusal.contains("type mismatch"), "{refusal}");
        }
        fs::remove_dir_all(dir).unwrap();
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
            let (graph, lines) = super::resolve_entry_graph_demand_acquired_scoped(
                std::slice::from_ref(&root),
                &entry,
                &["main".into()],
            )
            .unwrap();
            assert_eq!(main_value(&graph, lines), "Bool(true)");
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
        let (graph, lines) = super::resolve_entry_graph_demand_acquired_scoped(
            std::slice::from_ref(&root),
            &entry,
            &["main".into()],
        )
        .unwrap();
        assert_eq!(main_value(&graph, lines), "Bool(true)");
        assert!(!acquired_module_names(&graph).iter().any(|n| n == "qp.lib"));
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
        let (graph, lines) = super::resolve_entry_graph_demand_acquired_scoped(
            std::slice::from_ref(&root),
            &entry,
            &["main".into()],
        )
        .unwrap();
        assert_eq!(main_value(&graph, lines), "Bool(true)");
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
        for functions in [vec![], vec!["main".to_string()]] {
            let outcome = super::resolve_entry_graph_demand_acquired_scoped(
                std::slice::from_ref(&root),
                &entry,
                &functions,
            );
            let (graph, _) =
                outcome.unwrap_or_else(|e| panic!("the phantom fixture resolves: {e}"));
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
                    .unwrap_or_else(|| {
                        panic!("{}.{} resolves to nothing", d.module_path, d.decl_name)
                    });
                assert_eq!(
                    back.span, selected.span,
                    "{}.{} resolves to a different declaration than the reference selected",
                    d.module_path, d.decl_name
                );
            }
        }
        fs::remove_dir_all(dir).unwrap();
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
