//! Produce the formatted emission and rosters consumed by `gunbc.heal_check`.

#![allow(clippy::disallowed_macros)]

use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

use crate::extdeps_linux_cgroup_v2_memory::cgroup_memory_diagnostic_render;

use super::emitted_closure_compile_host::{create_private_probe_root, PrivateProbeRoot};
use super::workspace_root;
use crate::gunbc_stage0_stage0_emitted_population_manifest::{
    emitted_population_manifest_basename, emitted_population_paths_from_manifest,
};
use crate::v1_compiler_artifact::{RenderTarget, RustModuleRenderSelection};
use crate::v1_compiler_compile::{
    compile_sources_selected, stage0_self_compile_refusal_message, PipelineResult, SourceFile,
};

/// THE SEED'S ONE EMISSION ENTRY for the `.dag` fixed-point check (`gunbc.heal_check`;
/// gunbc.design_ruling::heal_is_a_fixed_point_check_written_in_dag_2026_12_03). It emits the
/// whole stage0 population with THIS binary, writes every emitted file under `<output_dir>/src`
/// in the admitted normal form (the bounded rustfmt fixed point, `write_emitted_tree`), and
/// writes two rosters beside it: `generated.txt`, the emitted generated basenames as the emitted
/// population manifest declares them (the checker excludes hand-maintained names), and `partition.txt`, the
/// modules the partition this run resolved declares (the authority for admitting a mirror a
/// change introduces). It judges nothing: the population join, the byte comparison and the
/// hand-maintained rules belong to the checker. An unreadable partition writes
/// `partition-unavailable.txt` with its reason instead, so the checker refuses rather than
/// admitting from nothing.
pub fn run_emit_generated(output_dir: &Path) -> Result<usize, String> {
    claim_fresh_output_dir(output_dir)?;
    let workspace = workspace_root();
    let formatter = ResolvedFormatter::admit()?;
    let sources = super::regen_input_sources(&workspace)?;
    let packages = emitted_tree_packages(&workspace)?;
    let partition = declared_partition_module_names(&packages);
    let (result, emitted_basenames) = compile_stage0(sources, packages)?;
    let files = Rc::clone(&result.files);
    drop(result);
    let emitted = files
        .iter()
        .map(|file| (file.path.as_str(), file.content.as_str()))
        .collect();
    write_emitted_tree(&formatter, &output_dir.join("src"), &emitted)?;
    let roster = |name: &str, lines: &[String]| -> Result<(), String> {
        let path = output_dir.join(name);
        let mut body = lines.join("\n");
        body.push('\n');
        fs::write(&path, body).map_err(|e| format!("write {}: {e}", path.display()))
    };
    roster("generated.txt", &emitted_basenames)?;
    if partition.is_empty() {
        roster(
            "partition-unavailable.txt",
            &["the partition this run resolved declares no module at all".into()],
        )?;
    } else {
        roster("partition.txt", &partition)?;
    }
    Ok(emitted_basenames.len())
}

/// THE OUTPUT DIRECTORY IS CLAIMED, NEVER CLEARED. It must not exist: it is created here (its
/// parent with it), and an existing path refuses before anything is emitted, so a caller's
/// directory and whatever it holds are never removed or overwritten.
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

/// The partition in this checkout governs both emission and edge admission.
/// The admission and the checker roster read one emitted population manifest.
fn compile_stage0(
    sources: Vec<(String, String)>,
    packages: Rc<crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedTreePackages>,
) -> Result<(Rc<PipelineResult>, Vec<String>), String> {
    let source_files = sources
        .into_iter()
        .map(|(path, content)| Rc::new(SourceFile { path, content }))
        .collect();
    let result = compile_sources_selected(
        Rc::new(source_files),
        RenderTarget::Rust,
        Rc::new(RustModuleRenderSelection::RenderEveryModule),
        packages.rows.clone(),
    );
    if let Some(message) =
        stage0_self_compile_refusal_message("v2 self-compile".to_string(), result.clone())
    {
        return Err(message);
    }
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
    let emitted_population = Rc::new(
        declared
            .iter()
            .map(|path| emit_path_basename(path).trim_end_matches(".rs").to_string())
            .collect(),
    );
    let admission =
        crate::gunbc_stage0_stage0_emitted_edge_admission::stage0_emitted_edge_admission(
            result.emitted_edges.clone(),
            emitted_population,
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
            "refusal: {manifest_key} carries no declared path line -- the emitted population cannot be read"
        ));
    }
    let names: BTreeSet<_> = declared
        .iter()
        .map(|path| emit_path_basename(path))
        .filter(|name| name.ends_with(".rs"))
        .map(str::to_owned)
        .collect();
    Ok((result, names.into_iter().collect()))
}

/// THE PACKAGE GRAPH THE EMITTED TREE WILL BE BUILT UNDER, READ FROM THAT TREE: its partition rows
/// and the host shell node (`gunbc.stage0.stage0_executable_assembly_generated`) above them.
///
/// The admission above maps each emitted edge through partition rows. The rows it must use are the
/// ones this emission's own corpus DECLARES -- `v2.workflow.rust_crate_partition`
/// `stage0_partition_crate_rows`, folded into the generated shape by
/// `gunbc.stage0.stage0_crate_partition_emit` `generated_partition_crate_rows_as_declared`, read
/// from the same source roots `regen_input_sources` walks -- because those are the rows the
/// candidate mirror is rendered from and the crate layout it will be built under. Two predecessors
/// were wrong the same way one step apart. The rows COMPILED INTO THIS BINARY are the
/// predecessor's, and so is the committed `data` of
/// `gunbc.stage0.stage0_crate_partition_generated`: that carrier is a SNAPSHOT, refreshed by
/// `gunbc stage0 emit-partition-crates --wet` in the install step of the very run whose
/// admission has already refused. #12185 moved this reader off the compiled copy and left it on the
/// snapshot, which is right exactly when the change needs no new row -- and is the whole of DEFECT 4
/// of gunbc.recurring_failure_mode.adding_a_seed_module_refuses_convergence_on_an_unowned_lib_rs
/// when it does. An unreadable or ill-shaped fold refuses; it never falls back to the carrier, and
/// never to the compiled rows.
/// THE CORPUS THE DECLARED PACKAGE GRAPH IS INDEXED OVER: the two roots the `.dag` authority
/// `gunbc.ci.ci_layer_roots::witness_layer_roots` declares, joined to the round's workspace.
///
/// WHY THIS IS NOT `regen_source_roots()`. The package graph answers "which stage0 crate owns this
/// emitted module", and the authority for that is the FOLD of the authored partition --
/// `v2.workflow.rust_crate_partition::stage0_partition_crate_rows`, which lives under `src/v2`. The
/// seed's regen corpus is `src/v1` plus `dag`, and a test of `regen_source_roots` pins `src/v2` out
/// of it: the seed must not COMPILE v2 modules, and `src/v1` and `src/v2` collide on twelve last
/// segments, so pooling them re-binds bare cross-module references (that collision is why
/// `DAG_PARSE_SWEEP_ROOTS` parses the two trees separately). So the widening here is a REPLACE, not
/// a union: the read asks the corpus, it does not compile it, and the pair is the one the corpus
/// declares for reads of this kind -- `gunbc.cli_dispatch_surface` gives the build command exactly
/// that `source_roots`, and the stage0 binary already indexes a model over it in production
/// (`gunbc_cli_dispatch_generated::run_bootstrap_dag_operation`, the `Commands::Build` route). The
/// entry this read resolves is under `dag`, and nothing in its closure is under `src/v1`, so no
/// binding is lost by leaving `src/v1` out.
///
/// Read the same layer roots as the claim runner. Failure to read the
/// candidate's declaration is fatal on both routes.
fn declared_partition_corpus_roots(workspace: &Path) -> Vec<String> {
    super::witness_layer_roots()
        .iter()
        .map(|root| workspace.join(root).to_string_lossy().into_owned())
        .collect()
}

fn emitted_tree_packages(
    workspace: &Path,
) -> Result<Rc<crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedTreePackages>, String>
{
    use crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedTreePackages;
    use crate::v1_interpreter::{self, str_value, ExecutionMode};
    const SHELL_NAME: &str =
        "gunbc.stage0.stage0_executable_assembly_generated.generated_host_shell_package_name";
    const SHELL_DEPS: &str = "gunbc.stage0.stage0_executable_assembly_generated.generated_host_shell_partition_dependencies";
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
    // ONE ROUTE, THE CHEAP ONE. This read resolves ONE entry, and it used to build the whole
    // regen tree's index to do it -- `build_multi_entry_index`, the route this file measures at
    // 169 s and 10.13 GB for a 26-module closure (see `resolve_orchestrator_model`), paid inside
    // the orchestrator between generations. That is what `GenerationStateRetainedByOrchestrator`
    // caught: the peak is the orchestrator's own, so the ~8 GB stayed resident after the read
    // ended and the next generation was refused. Every other orchestrator-side model load goes
    // through `resolve_orchestrator_model` and pays ~150 MB; this was the one site that forked to
    // the whole-tree route (gunbc.design_argument::earliest_unjustified_boundary: a cost's costliest route avoided by one caller and
    // paid by another is a fork, and the rule is one route at the owed cost). The child that
    // answers the partition-move question took the same route and exited -- "process exit frees
    // the index" -- which is why the round peaked in a child while the orchestrator alone was
    // charged for the memory.
    report_cgroup_memory_diagnostic("parent.emitted_tree.resolve.begin");
    let (graph, indices) = resolve_orchestrator_model(
        &roots,
        &entry.to_string_lossy(),
        &[SHELL_NAME, SHELL_DEPS, DECLARED_PACKAGES],
    )
    .map_err(|e| format!("refusal: the emitted tree's package graph did not resolve: {e}"))?;
    report_cgroup_memory_diagnostic("parent.emitted_tree.resolve.end");
    let ctx = super::make_eval_context(&graph, indices, ExecutionMode::Hermetic);
    // The wire encoder's tag policy and the mirror's `#[serde(...)]` attributes come from the same
    // emitter, so the row shape and the kind variants are not restated here, and a row or kind this
    // binary's mirror cannot represent refuses as undecodable rather than being guessed.
    fn decode_with_args<T: serde::de::DeserializeOwned>(
        ctx: &v1_interpreter::InterpContext,
        name: &str,
        args: &[(Option<String>, ModelValue)],
    ) -> Result<T, String> {
        let value = v1_interpreter::with_active_context(ctx, || {
            v1_interpreter::evaluate_entry(ctx, name, args)
        })
        .map_err(|e| format!("refusal: {name} did not evaluate: {e}"))?;
        let wire = super::value_to_wire_json(&value, ctx)
            .map_err(|e| format!("refusal: {name} did not wire-encode: {e}"))?;
        serde_json::from_value(wire).map_err(|e| format!("refusal: {name} did not decode: {e}"))
    }
    fn decode<T: serde::de::DeserializeOwned>(
        ctx: &v1_interpreter::InterpContext,
        name: &str,
    ) -> Result<T, String> {
        decode_with_args(ctx, name, &[])
    }
    let host_shell_package_name: String = decode(&ctx, SHELL_NAME)?;
    let host_shell_dependencies: im::Vector<String> = decode(&ctx, SHELL_DEPS)?;
    report_cgroup_memory_diagnostic("parent.emitted_tree.decode.shell");
    // THE PACKAGE GRAPH IS THE CHANGE'S OWN, NOT THE CARRIER'S SNAPSHOT.
    //
    // This call site used to decode `generated_partition_crate_rows` -- the committed `data` of
    // `gunbc.stage0.stage0_crate_partition_generated`. #12185 had already moved it off the rows
    // compiled into this binary, which broke #12171's deadlock for changes that needed no new row,
    // but the carrier is a SNAPSHOT that `gunbc stage0 emit-partition-crates --wet` refreshes
    // in the install step of the same run. So the one change class that needs a new row was still
    // adjudicated against its predecessor: `ppy-16358` refused a generation-0 seed rebuild with
    // `Stage0EmittedEdgesNotCovered` naming `v1_compiler_rest_cause_text` on five endpoints while
    // that module's row sat authored in `src/v2/workflow/rust_crate_partition.dag` and
    // unsnapshotted, and nothing was installed.
    //
    // The rows now come from `stage0_emitted_tree_packages_as_declared`, which folds them out of
    // the authored partition in the module that RENDERS the carrier from that same fold -- so the
    // reader and the writer cannot disagree, and the carrier is left being what its own note calls
    // it: a generated rendering. An unreadable or ill-shaped fold refuses here exactly as an
    // unreadable row set did; there is no fallback to the carrier or to compiled rows. The host
    // shell identity is still read from its own carrier and passed in as an argument: that carrier
    // is a different projection (`v2.compiler.self_host.stage0_executable_assembly`), a module
    //-adding change never moves the shell, and the sibling is named in the ledger row rather than
    // silently widened to cover it.
    let declared_dependencies: Vec<String> = host_shell_dependencies.iter().cloned().collect();
    let packages: Stage0EmittedTreePackages = decode_with_args(
        &ctx,
        DECLARED_PACKAGES,
        &[
            (
                Some("host_shell_package_name".to_string()),
                str_value(&host_shell_package_name),
            ),
            (
                Some("host_shell_dependencies".to_string()),
                model_string_list(&declared_dependencies),
            ),
        ],
    )?;
    report_cgroup_memory_diagnostic("parent.emitted_tree.decode.end");
    Ok(Rc::new(packages))
}

fn emit_path_basename(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
}

/// EVERY module declared by the partition this run resolved, in row order, deduplicated. Read off
/// the SAME `emitted_tree_packages` resolve that admits the emission -- no second resolve, no second
/// reader of the partition.
fn declared_partition_module_names(
    packages: &crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedTreePackages,
) -> Vec<String> {
    let mut seen = BTreeSet::new();
    packages
        .rows
        .iter()
        .flat_map(|row| row.modules.iter())
        .filter(|name| seen.insert(name.as_str()))
        .cloned()
        .collect()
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
    dest_src: &Path,
    emitted: &HashMap<&str, &str>,
) -> Result<(), String> {
    // The caller claimed a fresh output directory. Never clear a tree here.
    fs::create_dir(dest_src).map_err(|e| format!("create {}: {e}", dest_src.display()))?;
    let batch = emitted
        .iter()
        .filter_map(|(path, raw)| path.ends_with(".rs").then_some(*raw))
        .collect();
    let normalized = normalize_population(formatter, dest_src, batch)?;
    for (&path, &content) in emitted {
        let out_path = dest_src.join(candidate_relative_emit_path(path)?);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create emitted parent {}: {e}", parent.display()))?;
        }
        let bytes = if path.ends_with(".rs") {
            normalized
                .get(content)
                .ok_or_else(|| format!("no normalized Rust output for {path}"))?
                .as_str()
        } else {
            content
        };
        fs::write(&out_path, bytes).map_err(|e| format!("write {}: {e}", out_path.display()))?;
    }
    Ok(())
}

// One pass can still leave a source that cargo fmt will change. Require
// consecutive passes to agree, even when the first matches the raw input.
const NORMALIZE_FIXED_POINT_MAX_PASSES: usize = 8;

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

/// One rustfmt process per pass. Identical source bytes share one file for
/// this emission only. Each result must survive a second pass unchanged.
fn normalize_population<'a>(
    formatter: &ResolvedFormatter,
    dest_src: &Path,
    distinct: BTreeSet<&'a str>,
) -> Result<HashMap<&'a str, String>, String> {
    let mut fixed = HashMap::with_capacity(distinct.len());
    if distinct.is_empty() {
        return Ok(fixed);
    }
    let scratch = normalize_batch_dir(dest_src)?;
    let mut pending = Vec::with_capacity(distinct.len());
    for (i, raw) in distinct.into_iter().enumerate() {
        let path = scratch.join(format!("m{i}.rs"));
        fs::write(&path, raw).map_err(|e| format!("write {}: {e}", path.display()))?;
        pending.push((raw, path, None));
    }
    for _ in 0..NORMALIZE_FIXED_POINT_MAX_PASSES {
        let output = formatter
            .command()
            .args(["--edition", "2021", "--config", "skip_children=true"])
            .args(pending.iter().map(|(_, path, _)| path))
            .output()
            .map_err(|e| formatter.spawn_refusal(e))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).into_owned());
        }
        let mut moving = Vec::new();
        for (raw, path, previous) in pending {
            let next = fs::read_to_string(&path)
                .map_err(|e| format!("read normalized {}: {e}", path.display()))?;
            if previous.as_ref() == Some(&next) {
                fixed.insert(raw, next);
            } else {
                moving.push((raw, path, Some(next)));
            }
        }
        if moving.is_empty() {
            return Ok(fixed);
        }
        pending = moving;
    }
    Err(format!(
        "rustfmt did not reach a fixed point in {NORMALIZE_FIXED_POINT_MAX_PASSES} passes for {} batched member(s)",
        pending.len()
    ))
}

/// Resolve and probe the formatter before compilation. Keep the path for
/// diagnostics if that executable disappears before the first formatting pass.
struct ResolvedFormatter {
    program: PathBuf,
    searched: String,
}

// Keep rustfmt in the same configuration tree as the emitted workspace.
// The private directory guard also cleans up on refusal.
fn normalize_batch_dir(anchor: &Path) -> Result<PrivateProbeRoot, String> {
    let workspace = anchor
        .ancestors()
        .find(|a| a.join("Cargo.toml").is_file() && a.join("target").is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(workspace_root);
    create_private_probe_root(&workspace.join("target"))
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
    let owned = content.to_string();
    let writer = std::thread::spawn(move || stdin.write_all(owned.as_bytes()));
    let out = child
        .wait_with_output()
        .map_err(|e| format!("wait rustfmt: {e}"))?;
    writer
        .join()
        .map_err(|_| "rustfmt stdin writer panicked".to_string())?
        .map_err(|e| format!("write rustfmt stdin: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).to_string())
    } else {
        Err(String::from_utf8_lossy(&out.stderr).to_string())
    }
}

/// THE ORCHESTRATOR'S ONE WAY TO LOAD AN INTERPRETED MODEL: the entry's own import closure, acquired
/// through the source layout (`resolve_entry_graph_demand_acquired`, the route `gunbc run` takes), never
/// the process-wide whole-tree index. Measured on main c0a1ba43, release, in the order the re-exec'd
/// orchestrator runs: `RegenConvergenceModel::load` through `process_shared_index_or_refuse` took
/// 169 s and left 10.13 GB resident to resolve a 26-module closure that the demand-acquired route
/// resolves in 2.9 s at 150 MB -- the orchestrator's whole pre-generation footprint (heal runs read
/// 10.69-10.70 GB at generation 0). A whole-tree index serving a handful of small entries is the
/// duplication gunbc.design_argument::demand_before_materialization orders removed before any cache is considered; every orchestrator-side
/// model load goes through here so none of them rebuilds it later, between generations.
/// `demanded` is the set of model functions this consumer will actually evaluate. Empty means the
/// whole-closure typecheck (`DeclarationScope::EveryDeclaration`), which is what a consumer that
/// discovers its function names AFTER the resolve owes. Non-empty means the demanded typecheck
/// `gunbc run` already runs: bodies are inferred only for those functions and what they reach, and
/// every signature, import and name still resolves, so a missing name refuses exactly as before.
/// `crate::cli_run::demanded_typecheck_equivalence` is the recorded equivalence: a demanded
/// declaration gets the typed item and signature a full typecheck gives it, and nothing refuses that
/// the full typecheck would not.
#[allow(clippy::type_complexity)]
fn resolve_orchestrator_model(
    source_roots: &[String],
    entry: &str,
    demanded: &[&str],
) -> Result<
    (
        Rc<crate::v1_compiler_compile::ResolvedGraph>,
        Rc<im::HashMap<String, Rc<crate::v1_compiler_compile::NewlineIndex>>>,
    ),
    String,
> {
    // EVERY ORCHESTRATOR-SIDE MODEL LOAD PAYS ITS OWN CLOSURE, AND THIS NAMES WHICH. The bound at
    // `regen_admit_generation_begin` charges the orchestrator's growth between generation begins; a
    // round whose generations need an install pays this read several times (every
    // `rebuild_scope_decision_*`, `partition_rebuild_actuation`, `render_round_cost_receipt`), and the
    // refusal does not say which read grew the process. These two lines make each read's entry,
    // closure size and resident cost a fact at the phase where it happens (the same instrument
    // `parent.emitted_tree.resolve.*` already carries), so the derivation of a refusal can be
    // falsified against measurements instead of inferred from a total.
    report_cgroup_memory_diagnostic(&format!(
        "parent.model_resolve.begin entry={entry} demanded={}",
        if demanded.is_empty() {
            "every-declaration".to_string()
        } else {
            demanded.join(",")
        }
    ));
    let resolved = super::resolve_entry_graph_demand_acquired_scoped(
        source_roots,
        entry,
        &demanded
            .iter()
            .map(|name| name.to_string())
            .collect::<Vec<String>>(),
    );
    match resolved.as_ref() {
        Ok((graph, _)) => report_cgroup_memory_diagnostic(&format!(
            "parent.model_resolve.end entry={entry} modules={} items={}",
            graph.modules.len(),
            graph.item_registry.len()
        )),
        Err(_) => {
            report_cgroup_memory_diagnostic(&format!("parent.model_resolve.error entry={entry}"))
        }
    }
    resolved
}

type ModelValue = crate::v1_interpreter::Value;

fn model_string_list(xs: &[String]) -> ModelValue {
    use crate::v1_interpreter::str_value;
    ModelValue::List(Rc::new(
        xs.iter().map(str_value).collect::<Vec<ModelValue>>().into(),
    ))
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
    fn the_batch_writes_each_path_and_cleans_up_on_success_and_refusal() {
        let root = create_private_probe_root(&std::env::temp_dir()).unwrap();
        let target = root.join("target");
        fs::create_dir(&target).unwrap();
        fs::write(root.join("Cargo.toml"), "").unwrap();
        let formatter = ResolvedFormatter::admit().unwrap();
        let raw = "fn one()->usize{1}";
        let files = HashMap::from([
            ("src/a.rs", raw),
            ("src/nested/b.rs", raw),
            ("src/roster.txt", raw),
            ("src/other.rs", "fn two()->usize{2}"),
        ]);
        let out = root.join("out");
        write_emitted_tree(&formatter, &out, &files).unwrap();
        for (path, source) in files {
            let expected = if path.ends_with(".rs") {
                normalize_generated_source(&formatter, source).unwrap()
            } else {
                source.to_owned()
            };
            assert_eq!(
                fs::read_to_string(out.join(candidate_relative_emit_path(path).unwrap())).unwrap(),
                expected
            );
        }
        assert_eq!(fs::read_dir(&target).unwrap().count(), 0);
        let bad = HashMap::from([("bad.rs", "fn {")]);
        assert!(write_emitted_tree(&formatter, &out, &bad).is_err());
        assert_eq!(fs::read_to_string(out.join("roster.txt")).unwrap(), raw);
        let refused = root.join("refused");
        assert!(write_emitted_tree(&formatter, &refused, &bad).is_err());
        assert_eq!(fs::read_dir(refused).unwrap().count(), 0);
        assert_eq!(fs::read_dir(target).unwrap().count(), 0);
    }

    #[test]
    fn the_reference_emitter_acquires_imports_and_the_declared_rust_inputs() {
        use super::super::module_index_path_key;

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
            sources.unwrap(),
            [
                (module_index_path_key(&host), host_text.to_owned()),
                (module_index_path_key(&leaf), leaf_text.to_owned()),
                (module_index_path_key(&provider), provider_text.to_owned()),
                (module_index_path_key(&seed), seed_text.to_owned()),
            ]
        );
        assert_eq!(builds, 0, "the reference emitter built a whole-pool index");
    }

    /// An occupied output directory refuses before anything is emitted, and what it held survives;
    /// an absent one is created.
    #[test]
    fn an_occupied_output_directory_refuses_and_keeps_its_contents() {
        let root = create_private_probe_root(&std::env::temp_dir()).unwrap();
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
    }
}
