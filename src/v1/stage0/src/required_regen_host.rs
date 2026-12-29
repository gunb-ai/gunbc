//! Stage0 emission and rustfmt for gunbc.heal_check.

#![allow(clippy::disallowed_macros)]

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

use crate::extdeps_linux_cgroup_v2_memory::cgroup_memory_diagnostic_render;

use super::workspace_root;
use crate::gunbc_stage0_stage0_emitted_edge_admission::{
    stage0_declared_partition_module_names, Stage0EmittedTreePackages,
};
use crate::gunbc_stage0_stage0_emitted_population_manifest::{
    emitted_population_manifest_basename, emitted_population_paths_from_manifest,
};
use crate::v1_compiler_artifact::{RenderTarget, RustModuleRenderSelection};
use crate::v1_compiler_compile::{
    compile_sources_selected, stage0_self_compile_refusal_message, SourceFile,
};
use crate::v1_rt::VecJoin;
use crate::v1_std_core::TextFile;

struct GeneratedSurfaceEmit {
    files: Rc<im::Vector<Rc<TextFile>>>,
    basenames: Vec<String>,
}

/// Emit the complete tree and the two rosters read by gunbc.heal_compare.
/// An empty partition supplies no evidence to admit a new mirror.
pub fn run_emit_generated(output_dir: &Path) -> Result<usize, String> {
    claim_fresh_output_dir(output_dir)?;
    let workspace = workspace_root();
    let formatter = ResolvedFormatter::admit()?;
    // Keep rustfmt config discovery in the checkout, even for a destination elsewhere.
    let batch =
        super::emitted_closure_compile_host::create_private_probe_root(&workspace.join("target"))?;
    let sources = super::regen_input_sources(&workspace)?;
    let packages = emitted_tree_packages(&workspace)?;
    let names = stage0_declared_partition_module_names(packages.clone());
    let emitted = compile_stage0(sources, packages)?;
    write_emitted_tree(&formatter, &batch, &output_dir.join("src"), &emitted.files)?;
    let roster = |name: &str, mut body: String| -> Result<(), String> {
        let path = output_dir.join(name);
        body.push('\n');
        fs::write(&path, body).map_err(|e| format!("write {}: {e}", path.display()))
    };
    roster("generated.txt", emitted.basenames.join("\n"))?;
    if names.is_empty() {
        roster(
            "partition-unavailable.txt",
            "the partition this run resolved declares no module at all".into(),
        )?;
    } else {
        roster("partition.txt", names.join("\n"))?;
    }
    Ok(emitted.basenames.len())
}

/// Never remove a caller's directory to make room for an emission.
fn claim_fresh_output_dir(output_dir: &Path) -> Result<(), String> {
    if let Some(parent) = output_dir.parent() {
        if !parent.as_os_str().is_empty() {
            fs::create_dir_all(parent).map_err(|e| format!("create {}: {e}", parent.display()))?;
        }
    }
    fs::create_dir(output_dir).map_err(|e| {
        if e.kind() == std::io::ErrorKind::AlreadyExists {
            format!(
                "{} already exists; emit-generated writes only into a directory it creates",
                output_dir.display()
            )
        } else {
            format!("create {}: {e}", output_dir.display())
        }
    })
}

/// Normalize one Rust file to the admitted normal form (the bounded rustfmt fixed point), for
/// the checker's hand-maintained comparison, where the committed side is authored rather than
/// emitted and so is not already in that form.
pub fn run_normalize_rust(input: &Path, output: &Path) -> Result<(), String> {
    let formatter = ResolvedFormatter::admit()?;
    let content =
        fs::read_to_string(input).map_err(|e| format!("read {}: {e}", input.display()))?;
    let normalized = normalize_generated_source(&formatter, &content)?;
    fs::write(output, normalized).map_err(|e| format!("write {}: {e}", output.display()))
}

/// Compile the acquired files under this checkout's declared partition. The
/// rows linked into this executable can predate a newly added module.
fn compile_stage0(
    sources: Vec<Rc<SourceFile>>,
    packages: Rc<Stage0EmittedTreePackages>,
) -> Result<GeneratedSurfaceEmit, String> {
    let result = compile_sources_selected(
        Rc::new(sources.into()),
        RenderTarget::Rust,
        Rc::new(RustModuleRenderSelection::RenderEveryModule),
        packages.rows.clone(),
    );
    if let Some(message) =
        stage0_self_compile_refusal_message("v2 self-compile".to_string(), result.clone())
    {
        return Err(message);
    }
    // Admission needs module names. The mirror comparison needs filenames.
    // Both come from the declaration, never from the rendered file keys.
    let manifest_key = format!("src/{}", emitted_population_manifest_basename());
    let manifest = result
        .files
        .iter()
        .find(|file| file.path == manifest_key)
        .map(|file| file.content.clone())
        .ok_or_else(|| {
            format!(
                "refusal: {manifest_key} is absent from this emission, so the emitted population the \
                 emitted-edge admission must answer from does not exist"
            )
        })?;
    let declared = emitted_population_paths_from_manifest(manifest);
    let mut basenames = BTreeSet::new();
    let mut modules = im::Vector::new();
    for path in declared.iter() {
        let name = emit_path_basename(path);
        modules.push_back(name.trim_end_matches(".rs").to_string());
        if name.ends_with(".rs") {
            basenames.insert(name.to_string());
        }
    }
    let admission =
        crate::gunbc_stage0_stage0_emitted_edge_admission::stage0_emitted_edge_admission(
            result.emitted_edges.clone(),
            Rc::new(modules),
            packages,
        );
    if let crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedEdgeAdmission::Stage0EmittedEdgesAdmitted {
        edge_count,
    } = &*admission
    {
        eprintln!("required-regen: emitted-edge admission admitted edges={edge_count}");
    }
    if let Some(message) =
        crate::gunbc_stage0_stage0_emitted_edge_admission::stage0_emitted_edge_admission_refusal(
            admission,
        )
    {
        return Err(message);
    }
    if declared.is_empty() {
        return Err(format!(
            "refusal: {manifest_key} carries no declared path line -- the emitted population cannot be read from it"
        ));
    }
    Ok(GeneratedSurfaceEmit {
        files: result.files.clone(),
        basenames: basenames.into_iter().collect(),
    })
}

/// Read the same root declaration as the other interpreted entries.
fn declared_partition_corpus_roots(workspace: &Path) -> Vec<String> {
    super::witness_layer_roots()
        .iter()
        .map(|root| workspace.join(root).to_string_lossy().into_owned())
        .collect()
}

fn emitted_tree_packages(workspace: &Path) -> Result<Rc<Stage0EmittedTreePackages>, String> {
    use crate::v1_interpreter::{self, ExecutionMode};
    const DECLARED_PACKAGES: &str =
        "gunbc.stage0.stage0_crate_partition_emit.stage0_emitted_tree_packages_as_declared";
    let roots: Vec<String> = declared_partition_corpus_roots(workspace);
    let entry = roots
        .iter()
        .map(|root| Path::new(root).join("gunbc/stage0/stage0_crate_partition_emit.dag"))
        .find(|path| path.is_file())
        .ok_or_else(|| {
            format!(
                "refusal: gunbc.stage0.stage0_crate_partition_emit is under no corpus source root \
                 {roots:?}, so the emitted tree's package graph cannot be read"
            )
        })?;
    report_cgroup_memory_diagnostic("parent.emitted_tree.resolve.begin");
    let (graph, indices) = super::resolve_entry_graph_demand_acquired_scoped(
        &roots,
        &entry.to_string_lossy(),
        &[DECLARED_PACKAGES.to_string()],
    )
    .map_err(|e| {
        report_cgroup_memory_diagnostic("parent.emitted_tree.resolve.error");
        format!("refusal: the emitted tree's package graph did not resolve: {e}")
    })?;
    report_cgroup_memory_diagnostic("parent.emitted_tree.resolve.end");
    let ctx = super::make_eval_context(&graph, indices, ExecutionMode::Hermetic);
    let value = v1_interpreter::evaluate_entry(&ctx, DECLARED_PACKAGES, &[])
        .map_err(|e| format!("refusal: {DECLARED_PACKAGES} did not evaluate: {e}"))?;
    let wire = super::value_to_wire_json(&value, &ctx)
        .map_err(|e| format!("refusal: {DECLARED_PACKAGES} did not wire-encode: {e}"))?;
    let packages = serde_json::from_value(wire)
        .map_err(|e| format!("refusal: {DECLARED_PACKAGES} did not decode: {e}"))?;
    report_cgroup_memory_diagnostic("parent.emitted_tree.decode.end");
    Ok(Rc::new(packages))
}

fn emit_path_basename(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
}

fn candidate_relative_emit_path(emitted_path: &str) -> Result<&Path, String> {
    let path = Path::new(emitted_path);
    let relative = path.strip_prefix("src").unwrap_or(path);
    if relative.as_os_str().is_empty()
        || relative.is_absolute()
        || relative
            .components()
            .any(|component| matches!(component, std::path::Component::ParentDir))
    {
        return Err(format!(
            "refusal: emitted artifact path {emitted_path} has no safe candidate-root-relative projection"
        ));
    }
    Ok(relative)
}

fn write_emitted_tree(
    formatter: &ResolvedFormatter,
    work_dir: &Path,
    dest_src: &Path,
    files: &im::Vector<Rc<TextFile>>,
) -> Result<(), String> {
    fs::create_dir(dest_src).map_err(|e| format!("create {}: {e}", dest_src.display()))?;
    // Keep the emitter's last value per path. Validate destinations before formatting.
    let mut emitted = HashMap::with_capacity(files.len());
    for file in files {
        emitted.insert(candidate_relative_emit_path(&file.path)?, file.as_ref());
    }
    let rust = emitted
        .values()
        .filter(|f| f.path.ends_with(".rs"))
        .map(|f| f.content.as_str());
    let normalized = normalize_population(formatter, work_dir, rust)?;
    for (relative, file) in emitted {
        let out = dest_src.join(relative);
        if let Some(parent) = out.parent().filter(|p| *p != dest_src) {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create emitted parent {}: {e}", parent.display()))?;
        }
        if file.path.ends_with(".rs") {
            let source = normalized
                .get(file.content.as_str())
                .ok_or_else(|| format!("no normalized output for {}", file.path))?;
            fs::copy(source, &out)
                .map_err(|e| format!("copy {} to {}: {e}", source.display(), out.display()))?;
        } else {
            fs::write(&out, &file.content).map_err(|e| format!("write {}: {e}", out.display()))?;
        }
    }
    Ok(())
}

const NORMALIZE_FIXED_POINT_MAX_PASSES: usize = 8;

/// One working file per distinct input. Retain previous bytes only while a
/// file is moving. The first pass has no predecessor, so even unchanged
/// input needs a second observation.
fn normalize_population<'a>(
    formatter: &ResolvedFormatter,
    work_dir: &Path,
    contents: impl Iterator<Item = &'a str>,
) -> Result<HashMap<&'a str, PathBuf>, String> {
    let mut paths = HashMap::new();
    for raw in contents {
        let i = paths.len();
        if let std::collections::hash_map::Entry::Vacant(slot) = paths.entry(raw) {
            let path = work_dir.join(format!("m{i}.rs"));
            fs::write(&path, raw).map_err(|e| format!("write {}: {e}", path.display()))?;
            slot.insert(path);
        }
    }
    let mut moving: Vec<_> = paths.values().map(|path| (path, String::new())).collect();
    for pass in 0..NORMALIZE_FIXED_POINT_MAX_PASSES {
        if moving.is_empty() {
            break;
        }
        // `skip_children=true`: given a FILE, rustfmt follows its `mod` declarations to sibling
        // files, which stdin mode never does, so a mirror declaring a module refused the batch
        // with `failed to resolve mod` (seen on a remote round). Each member is formatted alone,
        // exactly as the single stdin seek formats it.
        let output = formatter
            .command()
            .arg("--edition")
            .arg("2021")
            .arg("--config")
            .arg("skip_children=true")
            .args(moving.iter().map(|(path, _)| path))
            .output()
            .map_err(|e| formatter.spawn_refusal(e))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).to_string());
        }
        let mut still = Vec::new();
        for (path, current) in moving {
            let next = fs::read_to_string(path)
                .map_err(|e| format!("read normalized {}: {e}", path.display()))?;
            if pass == 0 || next != current {
                still.push((path, next));
            }
        }
        moving = still;
    }
    if !moving.is_empty() {
        return Err(format!(
            "rustfmt did not reach a fixed point in {NORMALIZE_FIXED_POINT_MAX_PASSES} passes \
             for {} batched member(s)",
            moving.len()
        ));
    }
    Ok(paths)
}

fn normalize_generated_source(
    formatter: &ResolvedFormatter,
    content: &str,
) -> Result<String, String> {
    let mut current = normalize_generated_source_attempt(formatter, content)?;
    for _ in 1..NORMALIZE_FIXED_POINT_MAX_PASSES {
        let next = normalize_generated_source_attempt(formatter, &current)?;
        if next == current {
            return Ok(current);
        }
        current = next;
    }
    Err(format!(
        "rustfmt did not reach a fixed point in {NORMALIZE_FIXED_POINT_MAX_PASSES} passes"
    ))
}

/// THE FORMATTER, RESOLVED ONCE AT ADMISSION INSTEAD OF LOOKED UP AT EVERY SPAWN.
///
/// Both normalize paths used to spawn a BARE `rustfmt`, resolved from ambient PATH at the moment
/// of use -- 45-50 minutes into a required run. On 2026-08-24 (run 32693719649, srv2-05) that
/// failed with `spawn rustfmt: No such file or directory` after the job's own toolchain probe had
/// printed `/home/ghrunner/.cargo/bin/rustfmt` 48 minutes earlier in the same shell environment.
/// The cost is WHERE it lands: a PATH question became a fifty-minute-deep failure in a phase
/// unrelated to PATH.
///
/// WHAT THIS FIXES AND WHAT IT DOES NOT. It fixes the formatter ABSENT AT ADMISSION: that refuses
/// immediately, naming the PATH searched. It does NOT prevent a formatter present at admission and
/// gone at spawn -- resolving a path is not holding a file open, and nothing here stops a
/// concurrent process replacing a shim. For that case it makes the failure ATTRIBUTABLE: the spawn
/// error names the program resolved at admission and states it existed then, turning an ambiguous
/// ENOENT into evidence that the environment mutated under the run -- the question the workflow's
/// toolchain probe is collecting baselines for, which no run has yet answered.
///
/// AUTHORITY, AND THE RUNG. The refusal is named by the carrier as `v2.workflow.required_regen`
/// `RequiredRegenRefusal`'s `FormatterUnavailable`, added in the same change, because this host is
/// a MIRROR of that carrier -- DESIGN.md records `run_required_regen`'s hand-written ordering at
/// *mitigatable*, with derivation from the carrier as its next-rung trigger -- and a refusal the
/// host can produce that the carrier cannot name is the divergence that trigger closes. WHAT IS
/// NOT CLAIMED: this host reports refusals as `String` like every other refusal on this path, so
/// the correspondence is held by review and this citation, NOT the type system; a typed carrier
/// for this one refusal would be a second representation of a vocabulary the carrier owns. The
/// class stays at *mitigatable* and inherits the host's existing next-rung trigger.
///
/// NO FALLBACK ARM EXISTS AND NONE MAY BE ADDED: no retry, no tolerated absence, no "skip
/// normalization and compare raw". The emitted artifact must be a fixed point of the formatter or
/// the comparison is meaningless (see `normalize_generated_source`), so a run without one must
/// stop -- at admission rather than at minute fifty.
struct ResolvedFormatter {
    program: PathBuf,
    /// The PATH the program was found on, kept so a later failure can say what was searched
    /// rather than making the reader reconstruct it from the environment they are not in.
    searched: String,
}

impl ResolvedFormatter {
    /// Resolve `rustfmt` against a supplied PATH string. Separate from the environment read so
    /// the refusal is testable without mutating a process-global that every other test shares.
    fn from_path_var(path_var: &str) -> Result<Self, String> {
        let entries: Vec<&str> = path_var.split(':').filter(|e| !e.is_empty()).collect();
        for dir in &entries {
            let candidate = Path::new(dir).join("rustfmt");
            if !Self::is_executable_file(&candidate) {
                continue;
            }
            let resolved = ResolvedFormatter {
                program: candidate,
                searched: path_var.to_string(),
            };
            resolved.probe()?;
            return Ok(resolved);
        }
        Err(format!(
            concat!(
                "rustfmt is not on PATH: searched {} entr(ies) [{}]. ",
                "The required regen phase normalizes every emitted source through rustfmt to a ",
                "fixed point, so it cannot run without one -- install the component ",
                "(`rustup component add rustfmt`) or repair PATH. Refused at admission rather ",
                "than at the first normalize, which is ~50 minutes into the run."
            ),
            entries.len(),
            entries.join(", ")
        ))
    }

    /// PATH RESOLUTION REQUIRES THE EXECUTE BIT, not merely a file. The OS skips a non-executable
    /// entry and keeps searching, so an `is_file` resolver would ADMIT a file the kernel steps
    /// over -- shadowing a real formatter further down PATH and failing where a bare
    /// `Command::new("rustfmt")` succeeds. Matching the kernel's predicate keeps this a faithful
    /// model of the lookup it replaces, not a more permissive one.
    #[cfg(unix)]
    fn is_executable_file(candidate: &Path) -> bool {
        use std::os::unix::fs::PermissionsExt;
        match fs::metadata(candidate) {
            Ok(meta) => meta.is_file() && meta.permissions().mode() & 0o111 != 0,
            Err(_) => false,
        }
    }

    /// The non-unix arm is a PLATFORM REALIZATION, not a failure arm: there is no mode bit to
    /// read, so existence is the strongest available predicate. The probe below still runs, so
    /// an unusable program is refused at admission on every platform.
    #[cfg(not(unix))]
    fn is_executable_file(candidate: &Path) -> bool {
        candidate.is_file()
    }

    /// EXECUTING THE PROGRAM ONCE IS THE ADMISSION; the metadata above is a proxy. A broken shim,
    /// a wrong-architecture binary, or a dangling interpreter line all carry the mode bit and die
    /// at the first real normalize -- the ~50-minute failure this row moves. `--version` is
    /// total, cheap and reads nothing from the tree.
    fn probe(&self) -> Result<(), String> {
        let observed = Command::new(&self.program).arg("--version").output();
        match observed {
            Ok(out) if out.status.success() => Ok(()),
            Ok(out) => Err(format!(
                concat!(
                    "rustfmt at {} is not usable: `--version` exited {}. It was found on PATH ",
                    "[{}] and is executable, so this is a broken or mis-targeted installation ",
                    "rather than a missing one -- repair it or remove it from PATH so a later ",
                    "entry can serve. Refused at admission rather than at the first normalize."
                ),
                self.program.display(),
                out.status
                    .code()
                    .map(|c| c.to_string())
                    .unwrap_or_else(|| "by signal".to_string()),
                self.searched
            )),
            Err(cause) => Err(format!(
                concat!(
                    "rustfmt at {} could not be executed: {}. It was found on PATH [{}] with ",
                    "the execute bit set, so this is a broken installation rather than a ",
                    "missing one. Refused at admission rather than at the first normalize."
                ),
                self.program.display(),
                cause,
                self.searched
            )),
        }
    }

    fn admit() -> Result<Self, String> {
        Self::from_path_var(&std::env::var("PATH").unwrap_or_default())
    }

    fn command(&self) -> Command {
        Command::new(&self.program)
    }

    /// The spawn-failure message, the attributable half described on the type: it says the program
    /// EXISTED at admission -- the fact a reader cannot recover later, discriminating "never
    /// installed" from "replaced under the run".
    fn spawn_refusal(&self, cause: std::io::Error) -> String {
        format!(
            concat!(
                "spawn rustfmt: {} -- program {} was resolved at admission from PATH [{}], ",
                "and ran there: `--version` was executed successfully before this phase began. ",
                "So it has been removed, replaced or made unusable while this run was ",
                "executing; this is not a missing or broken installation"
            ),
            cause,
            self.program.display(),
            self.searched
        )
    }
}

fn normalize_generated_source_attempt(
    formatter: &ResolvedFormatter,
    content: &str,
) -> Result<String, String> {
    let mut child = formatter
        .command()
        .arg("--edition")
        .arg("2021")
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()
        .map_err(|e| formatter.spawn_refusal(e))?;
    let mut stdin = child
        .stdin
        .take()
        .ok_or_else(|| "rustfmt stdin unavailable".to_string())?;
    let out = std::thread::scope(|scope| {
        let writer = scope.spawn(move || stdin.write_all(content.as_bytes()));
        let out = child
            .wait_with_output()
            .map_err(|e| format!("wait rustfmt: {e}"))?;
        writer
            .join()
            .map_err(|_| "rustfmt stdin writer panicked".to_string())?
            .map_err(|e| format!("write rustfmt stdin: {e}"))?;
        Ok::<_, String>(out)
    })?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

/// THE ONE WAY a boundary outcome is rendered from the partition a change AUTHORS: fold the rows
/// the change declared (through the host bridge, `emitted_tree_packages`, which asks the model over
/// the corpus `declared_partition_corpus_roots` projects) and hand them to the renderer that takes
/// rows as input. EVERY surface that must write or adjudicate a partition crate's `lib.rs` or
/// `Cargo.toml` goes through here — the partition-generation move above, and the built seed's own
/// `--emit-partition-crates` producer in `partition_crate_boundary_host`.
///
/// WHY NOT THE COMPILED-IN ROWS. `stage0_crate_boundary_emit_outcome()` renders from the snapshot
/// `gunbc.stage0.stage0_crate_partition_generated` that the RUNNING binary was built with, which on
/// a change that authors a row is the PREDECESSOR's partition: the new module is invisible to it, so
/// it reports no divergence for the crate root that has to gain that module, the round installs
/// nothing there, and the stage build then fails with E0432 on `crate::<new_module>`. srv1's
/// `ppe-16373` observed exactly that (`boundary=0` at `stage_scope_decided`, then
/// `round.rebuild_from_installed` refusing). A reader that must answer "what does THIS change's
/// partition need the tree to hold" can never be answered from a snapshot of the last one.
pub(crate) fn boundary_outcome_from_declared_partition(
    workspace: &Path,
) -> Result<crate::v1_compiler_stage0_crates::Stage0CrateBoundaryEmitOutcome, String> {
    let packages = emitted_tree_packages(workspace)?;
    Ok(
        (*crate::v1_compiler_stage0_crates::partition_crate_boundary_emit_outcome_over(
            packages.rows.clone(),
            crate::v1_compiler_stage0_crates::stage0_foundation_runtime_dependencies(),
        ))
        .clone(),
    )
}

/// The diagnostic line for the cgroup at `dir`, under `mount_root`.
///
/// NOTHING ABOUT THE LINE IS DECIDED HERE. Which files it prints, in what order, what a missing or
/// unreadable file is marked as, which directories the limit chain covers and where that chain stops
/// -- the first ancestor above `dir` that can bind or throttle, or the mount root -- is
/// `extdeps.linux.cgroup_v2_memory` `cgroup_memory_diagnostic_render`'s rule, and the one host read
/// is `memory_governor::cgroup_file_read`. This function supplies those two things and the identity
/// of the walked leaf; the executed control on the rendered text is
/// `test.claim.cgroup_v2_memory_events_files`, which drives the rule over a fixture read.
fn cgroup_memory_diagnostic_line(dir: &Path, mount_root: &Path, phase: &str, pid: u32) -> String {
    let read_at = |directory: String, name: String| {
        Rc::new(crate::memory_governor::cgroup_file_read(
            Path::new(&directory),
            &name,
        ))
    };
    cgroup_memory_diagnostic_render(
        phase.to_string(),
        pid as i64,
        dir.to_string_lossy().to_string(),
        mount_root.to_string_lossy().to_string(),
        read_at,
    )
}

/// This process's own `/proc/self/status` memory lines, in the same field shape the residency
/// gate reads.
///
/// THE TWO HALVES OF ONE QUESTION, PRINTED TOGETHER. `admit_generation_begin` reports the
/// ORCHESTRATOR (`VmRSS`); `cgroup_memory_diagnostic_line` reports the SLOT (`memory.current`).
/// They were printed by separate lines that never appeared at the same instant, so a reader
/// comparing a generation-begin `VmRSS` against the last slot reading two steps earlier saw a
/// contradiction that was only a gap in the log. Every diag line now carries both, and the
/// high-water mark beside the current value, so a peak the allocator did not return is
/// distinguishable from state the process still holds.
fn status_memory_fields_from(status: &str) -> String {
    let mut fields = Vec::new();
    for name in ["VmRSS", "VmHWM", "VmSize"] {
        // THE KEY AND THE VALUE ARE ONE WHITESPACE-FREE TOKEN APART: a status line is
        // "VmRSS:\t  216968 kB", so the key arrives WITH its colon and the number is the second
        // field. Stripping the bare name and taking the next token yields ":" and every number on
        // the line reads as `VmRSS=:kB` -- an instrumentation bug that reports itself as a real
        // reading, which is the one thing a measurement line must not do. `admit_generation_begin`'s
        // own probe reads the same line by field position; this parses it the same way.
        let key = format!("{name}:");
        let value = status
            .lines()
            .find(|line| line.split_whitespace().next() == Some(key.as_str()))
            .and_then(|line| line.split_whitespace().nth(1))
            .filter(|value| !value.is_empty() && value.chars().all(|c| c.is_ascii_digit()));
        if let Some(value) = value {
            fields.push(format!("{name}={value}kB"));
        }
    }
    fields.join(" ")
}

fn self_status_memory_fields() -> String {
    status_memory_fields_from(&std::fs::read_to_string("/proc/self/status").unwrap_or_default())
}

/// OBSERVATION ONLY: prints the cgroup this process runs in, at a named point of the round, beside
/// this process's own memory lines. The parent and the rebuilt-seed child call it with their own
/// `phase` labels; a child spawned without a cgroup move shares its parent's cgroup, so the two
/// share a `cgroup=` value and the `pid=` field says which process read it. Nothing reads the line
/// back, no cap moves, nothing refuses.
///
/// IT NAMES THE BINARY THAT PRINTED IT, because a round that cannot say which executable ran it is
/// not evidence. A srv1 pair of rounds was run at two heads and refused identically to the unpatched
/// reproduction, with none of the phases that had just been added to the source firing -- including a
/// diag line sitting four lines above one that did fire, in the same straight-line function. That is
/// only possible if the image that ran was not the tree that was checked out, and nothing in the log
/// could say so: the `pid` and `cgroup` fields identify the process, never the file it was launched
/// from. So every diag line now carries the resolved `exe=` path and that file's modification time.
/// Render the executing image's identity for a diagnostic line.
///
/// The path is always printed; the modification time is printed only when it
/// was actually read. An unreadable timestamp must not appear as `0`, because
/// this field exists to tell two builds of the same-named file apart, and a
/// placeholder that looks like a reading is how a stale binary gets credited
/// as the one under test. Absent is rendered as absent, matching the
/// `/proc/self/status` parser, which omits an unreadable field rather than
/// printing it as zero.
fn self_exe_field() -> String {
    let mtime = std::env::current_exe()
        .ok()
        .and_then(|p| std::fs::metadata(p).ok())
        .and_then(|m| m.modified().ok())
        .and_then(|t| t.duration_since(std::time::UNIX_EPOCH).ok())
        .map(|d| d.as_secs());
    let path = std::env::current_exe()
        .ok()
        .map(|p| p.to_string_lossy().into_owned())
        .unwrap_or_else(|| "unresolved".to_string());
    self_exe_field_with(path, mtime)
}

fn self_exe_field_with(path: String, mtime: Option<u64>) -> String {
    match mtime {
        Some(secs) => format!("exe={path} exe_mtime={secs}"),
        None => format!("exe={path}"),
    }
}

fn report_cgroup_memory_diagnostic(phase: &str) {
    let process = self_status_memory_fields();
    let exe = self_exe_field();
    let line = match crate::memory_governor::leaf_cgroup_dir() {
        Some(dir) => format!(
            "{} {process} {exe}",
            cgroup_memory_diagnostic_line(
                &dir,
                Path::new("/sys/fs/cgroup"),
                phase,
                std::process::id()
            )
        ),
        None => format!(
            "required-regen: cgroup-diag phase={phase} pid={} cgroup=absent {process} {exe}",
            std::process::id()
        ),
    };
    eprintln!("{line}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_reference_emitter_acquires_imports_and_the_declared_rust_inputs() {
        let root =
            workspace_root().join(format!("target/emit-generated-seed-{}", std::process::id()));
        let seed = root.join("src/v1/fixture.dag");
        let provider = root.join("dag/provider/used.dag");
        fs::create_dir_all(seed.parent().unwrap()).unwrap();
        fs::create_dir_all(provider.parent().unwrap()).unwrap();
        let seed_text = r#"module v1.compiler.seed_host_policy
import provider.used { answer }

data seed_rust_module_inputs: List<String> = ["provider.host"]
data result: Int = answer
"#;
        let host = root.join("dag/provider/host.dag");
        let host_text = "module provider.host\nfn from_rust() -> Int { provider.leaf.base }\n";
        let leaf = root.join("dag/provider/leaf.dag");
        let leaf_text = "module provider.leaf\ndata base: Int = 42\n";
        fs::write(&host, host_text).unwrap();
        fs::write(&leaf, leaf_text).unwrap();
        let provider_text = "module provider.used\n\ndata answer: Int = 41\n";
        fs::write(&seed, seed_text).unwrap();
        fs::write(&provider, provider_text).unwrap();
        fs::write(
            root.join("dag/provider/other.dag"),
            "module provider.other\n\ndata unused: Int = 0\n",
        )
        .unwrap();

        let before = super::super::entry_resolve::whole_pool_index_builds_on_this_thread();
        let sources = super::super::regen_input_sources(&root);
        let builds = super::super::entry_resolve::whole_pool_index_builds_on_this_thread() - before;
        fs::write(
            &seed,
            seed_text.replace("provider.host", "provider.missing"),
        )
        .unwrap();
        let missing = super::super::regen_input_sources(&root);
        fs::write(&seed, seed_text.replace(r#"["provider.host"]"#, "[]")).unwrap();
        let empty = super::super::regen_input_sources(&root);
        fs::remove_dir_all(root).unwrap();
        assert!(missing.unwrap_err().contains("provider.missing"));
        assert!(empty.unwrap_err().contains("seed_rust_module_inputs"));
        assert_eq!(
            sources
                .unwrap()
                .iter()
                .map(|s| (s.path.clone(), s.content.clone()))
                .collect::<Vec<_>>(),
            [
                (super::super::repo_rel(&host), host_text.to_owned()),
                (super::super::repo_rel(&leaf), leaf_text.to_owned()),
                (super::super::repo_rel(&provider), provider_text.to_owned()),
                (super::super::repo_rel(&seed), seed_text.to_owned()),
            ]
        );
        assert_eq!(builds, 0, "the reference emitter built a whole-pool index");
    }

    /// An occupied output directory refuses before anything is emitted, and what it held survives;
    /// an absent one is created.
    #[test]
    fn an_occupied_output_directory_refuses_and_keeps_its_contents() {
        let root = std::env::temp_dir().join(format!("gunbc-emit-claim-{}", std::process::id()));
        let occupied = root.join("occupied");
        fs::create_dir_all(&occupied).unwrap();
        let sentinel = occupied.join("sentinel.txt");
        fs::write(&sentinel, "keep").unwrap();
        let refused = claim_fresh_output_dir(&occupied).unwrap_err();
        assert!(refused.contains("already exists"), "{refused}");
        assert_eq!(fs::read_to_string(&sentinel).unwrap(), "keep");
        let refused_whole = run_emit_generated(&occupied).unwrap_err();
        assert!(refused_whole.contains("already exists"), "{refused_whole}");
        assert_eq!(fs::read_to_string(&sentinel).unwrap(), "keep");
        let fresh = root.join("fresh").join("emitted");
        claim_fresh_output_dir(&fresh).unwrap();
        assert!(fresh.is_dir());
        fs::remove_dir_all(root).unwrap();
    }
}
