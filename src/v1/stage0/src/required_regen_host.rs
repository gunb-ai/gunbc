//! Host realization for `v2.workflow.required_regen` — committed seed vs fresh emit.

// CLIPPY ROSTER -- 16 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::disallowed_macros,  // 3
    clippy::enum_variant_names,  // 1
    clippy::only_used_in_recursion,  // 1
    clippy::redundant_closure,  // 2
    clippy::too_many_arguments,  // 3
    clippy::type_complexity,  // 3
)]

use crate::v1_interpreter::bounded_shell_host_drain::{
    default_shell_stderr_capture_policy, drain_stream, StreamCapturePolicy,
};
use serde::Serialize;
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::fs;
use std::io::Write;
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};
use std::rc::Rc;

use crate::extdeps_linux_cgroup_v2_memory::{
    cgroup_memory_limits_group, cgroup_memory_stat_field, cgroup_memory_stat_keys,
};
use std::time::Instant;

use super::workspace_root;
use crate::gunbc_stage0_stage0_emitted_population_manifest::{
    emitted_population_manifest_basename, emitted_population_paths_from_manifest,
};
use crate::v1_compiler_artifact::{RenderTarget, RustModuleRenderSelection};
use crate::v1_compiler_compile::{
    compile_sources_selected, compile_to_resolved, emittable_graph,
    stage0_self_compile_refusal_message, SourceFile,
};
use crate::v1_compiler_emit_rust::rust_module_emit_path;
use crate::v1_rt;

/// What the emitter PRODUCED, before anything has been compared to it.
///
/// Exists on its own because one caller must act between the halves: `run_required_regen` writes
/// the candidate tree here, so a later adjudication refusal leaves the author holding the mirror
/// it tells them to commit.
enum GeneratedSurfaceEmit {
    Emitted {
        emitted: HashMap<String, String>,
        emitted_basenames: Vec<String>,
        /// THE AUTHORITY FOR A MISSING MIRROR, resolved from the partition this run admitted. It
        /// travels with the emit because that is where the partition is resolved; a reader wanting
        /// it later would need a resolve of its own, with a staleness of its own.
        authority: MissingMirrorAuthority,
    },
    /// Emit itself produced nothing. Distinct from a comparison that could not be taken: there is
    /// no candidate to have an opinion about, rather than an opinion that could not be formed.
    EmitRefused { reason: String },
}

/// `selection` bounds which modules are RENDERED, and nothing else. The emitted-population
/// roster below is read from the manifest, which the emitter derives from paths, so it stays
/// whole under every selection -- see `generated_basenames_from_emit`.
fn emit_generated_surface(
    sources: &[(String, String)],
    selection: &Rc<RustModuleRenderSelection>,
    packages: &Rc<crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedTreePackages>,
) -> Result<GeneratedSurfaceEmit, String> {
    let (emitted, authority) = compile_stage0(sources, selection, packages)?;
    if emitted.is_empty() {
        return Ok(GeneratedSurfaceEmit::EmitRefused {
            reason: "refusal: emit produced zero files".to_string(),
        });
    }
    let emitted_basenames = generated_basenames_from_emit(&emitted)?;
    Ok(GeneratedSurfaceEmit::Emitted {
        emitted,
        emitted_basenames,
        authority,
    })
}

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
    // NO PERSISTENT NORMALIZATION CACHE on the reference path: its key is the raw source and the
    // rustfmt version, not every formatter input, so a hit could serve bytes formatted under other
    // settings. The checker reuses nothing yet.
    let formatter = ResolvedFormatter::admit()?;
    let sources = super::regen_input_sources(&workspace)?;
    let packages = emitted_tree_packages(&workspace)?;
    let (emitted, emitted_basenames, authority) = match emit_generated_surface(
        &sources,
        &Rc::new(RustModuleRenderSelection::RenderEveryModule),
        &packages,
    )? {
        GeneratedSurfaceEmit::EmitRefused { reason } => return Err(reason),
        GeneratedSurfaceEmit::Emitted {
            emitted,
            emitted_basenames,
            authority,
        } => (emitted, emitted_basenames, authority),
    };
    write_emitted_tree(&formatter, &output_dir.join("src"), &emitted, None)?;
    let roster = |name: &str, lines: &[String]| -> Result<(), String> {
        let path = output_dir.join(name);
        let mut body = lines.join("\n");
        body.push('\n');
        fs::write(&path, body).map_err(|e| format!("write {}: {e}", path.display()))
    };
    roster("generated.txt", &emitted_basenames)?;
    match authority {
        MissingMirrorAuthority::DeclaredPartitionModules { names } => {
            roster("partition.txt", &names)?
        }
        MissingMirrorAuthority::DeclaredPartitionUnavailable { reason } => {
            roster("partition-unavailable.txt", &[reason])?
        }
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

/// ONE READ OF THE CLOSURE, SUPPLIED BY THE CALLER. This used to call `regen_input_sources`
/// itself, so every regen read the corpus twice -- authority digest and here -- and the receipt
/// priced the second walk at a quarter of the first phase (`regen.corpus_reload`, measured
/// 2026-08-30: 24 s on srv1, 17 s on BuildBuddy). The caller reads once; both consumers share it.
fn compile_stage0(
    sources: &[(String, String)],
    selection: &Rc<RustModuleRenderSelection>,
    packages: &Rc<crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedTreePackages>,
) -> Result<(HashMap<String, String>, MissingMirrorAuthority), String> {
    // RESOLVED ONCE, AND THE ONLY READER OF THE PARTITION IN THIS ROUND. The same resolved packages
    // that admit the emission are the authority for which module owns which mirror name; the module
    // names are read off them here so no later stage resolves the corpus again to ask. An empty
    // declaration is `DeclaredPartitionUnavailable` -- a partition that declares no module is not an
    // authority for anything, and there is no fallback to the copy compiled into this binary.
    let names = declared_partition_module_names(packages);
    let authority = if names.is_empty() {
        MissingMirrorAuthority::DeclaredPartitionUnavailable {
            reason: "the partition this run resolved declares no module at all".to_string(),
        }
    } else {
        MissingMirrorAuthority::DeclaredPartitionModules { names }
    };
    let emitted = compile_stage0_admitted(sources, selection, Rc::clone(packages))?;
    Ok((emitted, authority))
}

/// THE EMISSION AND ITS EDGE ADMISSION, OVER A SUPPLIED PACKAGE GRAPH. The caller supplies the
/// partition rows the population is built under; which of the round's emitted modules the host
/// executable shell compiles is answered by `gunbc.stage0.stage0_host_shell_modules` over the
/// population the emitter produced and those rows, so no caller hands over a module roster of its
/// own (gunbc.design_argument::single_authority). The admission itself is not relaxed for anyone.
fn compile_stage0_admitted(
    sources: &[(String, String)],
    selection: &Rc<RustModuleRenderSelection>,
    packages: Rc<crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedTreePackages>,
) -> Result<HashMap<String, String>, String> {
    let source_files: Vec<Rc<SourceFile>> = sources
        .iter()
        .map(|(path, content)| {
            Rc::new(SourceFile {
                path: path.clone(),
                content: content.clone(),
            })
        })
        .collect();
    // THE POPULATION THIS ROUND IS CONVERGING, from the same read that gates the emitted edges
    // above. The emitted crate roots and the mirrors of this one emission must agree about which
    // crate owns a module; the rows compiled into this binary are the predecessor's and are missing,
    // by construction, any module the change adds to a partition crate.
    let result = compile_sources_selected(
        Rc::new(source_files.into()),
        RenderTarget::Rust,
        selection.clone(),
        packages.rows.clone(),
    );
    if let Some(message) =
        stage0_self_compile_refusal_message("v2 self-compile".to_string(), result.clone())
    {
        return Err(message);
    }
    // EVERY EDGE THE EMITTER WROTE MUST RESOLVE IN THE CRATE ITS MODULE LANDS IN. The emitter
    // returns its use-line and prelude edges beside the text (`gunbc.rust_emitted_edge`), and
    // `gunbc.stage0.stage0_emitted_edge_admission` maps both ends through the supplied partition rows
    // and package graph; a module in neither the rows nor the shell refuses as not covered rather
    // than passing.
    // THE POPULATION THE ADMISSION ANSWERS FROM is what the emit DECLARED, not what it rendered:
    // `emitted_population_paths_from_manifest` over this round's population manifest, the same
    // authority `generated_basenames_from_emit` reads on the committed side. The rendered keys would
    // be the same set only while the selection is whole; under `RenderSelectedMirrors` the keys ARE
    // the selection, and an edge whose module was simply not selected would read as uncovered -- the
    // population would be scoped by an unrelated choice, which is the widening this round's own
    // comment on `generated_basenames_from_emit` refuses. Module names are the declared basenames
    // without the `.rs` the emitter writes, which is how
    // `gunbc.stage0.stage0_crate_partition_generated` spells the modules a partition row claims.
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
    let emitted_population: Rc<im::Vector<String>> = Rc::new(
        emitted_population_paths_from_manifest(manifest)
            .iter()
            .map(|path| emit_path_basename(path).trim_end_matches(".rs").to_string())
            .collect::<im::Vector<String>>(),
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
    let mut out = HashMap::new();
    for file in result.files.iter() {
        out.insert(file.path.clone(), file.content.clone());
    }
    Ok(out)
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
/// WHY THE PAIR IS READ AND NOT WRITTEN. `super::witness_layer_roots` projects the list out of
/// `dag/gunbc/ci/ci_layer_roots.dag` at runtime, and its own note in `cli_run/witness_gates.rs`
/// rules out the alternative: spelling `["dag", "src/v2"]` here "forks a live authority that is READ
/// FROM `.dag` at runtime into a hand-written constant that cannot track it" -- a second place that
/// independently decides it is a fork (gunbc.design_argument::single_authority). The reader is the
/// one the claim executor already uses, so the two cannot disagree, and it is fail-closed: an
/// authority it cannot read is a loud failure, not a fallback.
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
    const SHELL_NAME: &str = "generated_host_shell_package_name";
    const SHELL_DEPS: &str = "generated_host_shell_partition_dependencies";
    const DECLARED_PACKAGES: &str = "stage0_emitted_tree_packages_as_declared";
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
    // DECODE IS NOT HAND-WRITTEN: `Value` -> `value_to_wire_json` -> `serde_json::from_value` into
    // the mirror types, the decode authority `namespace_baseline` `decode_environment_value` uses.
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

// ONE AUTHORITY FOR "WHAT THE REGEN COMPARES", read from both sides.
//
// `generated_basenames_from_emit` and `committed_generated_basenames` answer the same question
// about two populations -- the emit and the committed tree -- and each carried its own copy of the
// membership rule: two readers of one fact, inside the very file whose job is to detect that
// class. They now share this predicate, so a file cannot be compared on one side and skipped on
// the other.
//
// THE EMITTED-POPULATION MANIFEST NEEDS NO EXCEPTION HERE, BY CONSTRUCTION. `emitted_population.rs`
// (v1.compiler.emit_rust, `emit_emitted_population_manifest`) is the emitter's declaration of what
// it produced, emitted as a `.rs` of comment lines precisely so this rule admits it: it enters the
// compared population, drift comparison, tree digest and candidate verification with nothing
// added. An earlier revision made it a `.txt` named here as an exception; execution refused it --
// every compared member is rustfmt-normalized before its digest, so the `.txt` failed to parse as
// Rust ("expected one of `!` or `::`, found `.`"). Rightly: the compared population is Rust-shaped
// end to end, and an artifact wanting its gating has to be Rust.
fn is_compared_generated_basename(basename: &str) -> bool {
    basename.ends_with(".rs")
}

/// THE EMITTED ROSTER IS READ FROM THE EMITTER'S DECLARATION, NOT FROM WHAT IT HANDED BACK.
///
/// This used to walk the keys of the returned map -- the files this emit RENDERED. That was the
/// same population under the only emission that existed, and it stops being so the moment an
/// emission is denominated in a change: under `RenderSelectedMirrors` the keys ARE the selection,
/// so every unselected mirror would read as `committed_not_emitted` and the population identity
/// join would be scoped by accident. That join is the one thing `v2.workflow.required_regen`
/// says may never be scoped, because it reads no bytes and so has nothing to save and everything
/// to hide.
///
/// `emit_emitted_population_manifest` (`v1.compiler.emit_rust`) declares every path the emit
/// produced, derived from PATHS rather than from rendered content, so it is total under every
/// selection and identical to the rendered set when there is none. Reading it here is the
/// structural inverse of that write, taking both literals from the one authority the writer reads
/// (`gunbc.stage0.stage0_emitted_population_manifest`), and now its fold as well: the split on the
/// separator and the strip of the line prefix are `emitted_population_paths_from_manifest`, not
/// hand-written here, so a grammar change moves the writer and both readers together or neither
/// does; the same inverse is spelled in the model at
/// `gunbc.stage0.stage0_rust_host_observation` `emitted_population_paths_from_manifest`, over the
/// committed artifact rather than an in-memory emission, and in `cssl_seed_linked_closure_assembly`
/// `declared_emitted_paths`, over a file on disk. Neither is reachable from here: the first is not
/// in the seed closure and the second lives in a separate binary's private module.
///
/// A manifest the emit did not produce, or one carrying no declared line, REFUSES. It cannot be
/// silently replaced by the rendered keys: that fallback is exactly the widening this function
/// exists to remove, and it would be invisible because the two agree whenever the selection is
/// whole.
fn generated_basenames_from_emit(emitted: &HashMap<String, String>) -> Result<Vec<String>, String> {
    let manifest_key = format!("src/{}", emitted_population_manifest_basename());
    let manifest = emitted.get(&manifest_key).ok_or_else(|| {
        format!(
            "refusal: emit declared no population -- {manifest_key} is absent from the emitted              files, so the roster the population identity join needs does not exist"
        )
    })?;
    let declared = emitted_population_paths_from_manifest(manifest.clone());
    let mut names: BTreeSet<String> = BTreeSet::new();
    for path in declared.iter() {
        // Basename, not the declared path: `committed_generated_basenames` keys on
        // `file_name()`, and declared paths carry a `src/` prefix. Comparing the two
        // key spaces made every file mismatch in both directions.
        if is_compared_generated_basename(emit_path_basename(path)) {
            names.insert(emit_path_basename(path).to_string());
        }
    }
    if declared.is_empty() {
        return Err(format!(
            "refusal: {manifest_key} carries no declared path line -- the emitted population              cannot be read from it"
        ));
    }
    Ok(names.into_iter().collect())
}

// Emit keys are the target-relative artifact path (e.g. "src/cli_run.rs" for
// every Rust module — see rust_source_root()); committed-tree comparisons key
// on the bare basename. This is the single place that bridges the two, so
// every consumer below compares/looks up on equal footing instead of each
// re-deriving its own normalization (or, as before, silently comparing
// "src/x.rs" against "x.rs" as unequal strings for the whole corpus).
fn emit_path_basename(path: &str) -> &str {
    Path::new(path)
        .file_name()
        .and_then(|n| n.to_str())
        .unwrap_or(path)
}

/// THE AUTHORED DISCRIMINANT THE POPULATION JOIN COULD NOT FORM ON ITS OWN.
///
/// Authority: `v2.workflow.required_regen` `MissingMirrorAuthority`, `MissingMirrorAdmission` and
/// `missing_mirror_admission`, whose note records why the two populations alone cannot decide this:
/// "an author introduced a module" and "the emitter invented a surface nobody authored" have the
/// SAME population signature. This is the realization half of that carrier, in the standing
/// arrangement where the host realizes a modelled decision and the witness fleet checks the
/// realization.
///
/// Two rules the carrier owns and this file does not contradict:
///   * THE SPELLING IS THE EMITTER'S OWN FILE RULE. The basename a module owns is asked of the
///     EMITTED MIRROR of `gunbc.rust_emitted_edge::rust_module_emit_filename`
///     (`src/v1/stage0/src/gunbc_rust_emitted_edge.rs:60`) -- one call, one spelling source. A
///     second file re-deriving `.` -> `_` would be a second authority over one fact, which is what
///     made `lib.rs` membership a coin flip before #16310. THIS IS THE SIBLING, NOT THE PURE
///     PROJECTION, and an earlier revision of this file had it the other way round on the argument
///     that a seed mirror is never a crate entry file so the `main` to `main_mod` case cannot arise.
///     That was wrong: a mirror IS the emitted module's own file. The compared population is
///     denominated by `v1_compiler_emit_rust.rs` `rust_module_emit_path`, documented as THE emitted
///     path of a module and spelled with this same function, with
///     `rust_module_render_selection_renders` comparing basenames the same way, so recognizing an
///     emitted surface by name means asking what the emitter asks. The pure projection would refuse
///     the file the emitter really writes for a module projecting to `main` and admit one it never
///     writes. Zero exposure on today's corpus either way, and the model witness is what caught it.
///   * THE DECLARATION IS THE CHANGE'S OWN PARTITION. The names come from the rows this run resolved
///     from the workspace (`emitted_tree_packages`), never from the copy compiled into this binary:
///     the compiled copy belongs to the previous build and CANNOT contain the module the change is
///     introducing. That is DEFECT 1 of
///     `gunbc.recurring_failure_mode.adding_a_seed_module_refuses_convergence_on_an_unowned_lib_rs`,
///     read at the last surface that still consulted it.
///
/// THERE IS NO FALLBACK ARM. A partition that declares nothing arrives as
/// `DeclaredPartitionUnavailable`, which admits nothing; falling back to the compiled copy would be
/// the widening this file refuses everywhere else.
enum MissingMirrorAuthority {
    DeclaredPartitionModules { names: Vec<String> },
    DeclaredPartitionUnavailable { reason: String },
}

/// EVERY module declared by the partition this run resolved, in row order, deduplicated. Read off
/// the SAME `emitted_tree_packages` resolve that admits the emission -- no second resolve, no second
/// reader of the partition.
fn declared_partition_module_names(
    packages: &crate::gunbc_stage0_stage0_emitted_edge_admission::Stage0EmittedTreePackages,
) -> Vec<String> {
    let mut names: Vec<String> = Vec::new();
    for row in packages.rows.iter() {
        for module in row.modules.iter() {
            if !names.contains(module) {
                names.push(module.clone());
            }
        }
    }
    names
}

/// `restrict` is the scoped round's selection: `None` writes the whole emitted population (the
/// unscoped round, byte for byte what it always wrote), `Some(set)` writes only those basenames.
///
/// A SCOPED CANDIDATE TREE IS A PARTIAL TREE, AND THAT IS WHAT IT IS FOR. The unscoped tree is a
/// usable crate — every emitted surface plus the copied hand-maintained support — and an author
/// can build it. A scoped tree holds only the mirrors the bound selected, because the one thing
/// the round does with it is install the drifted ones, and the drifted set is a subset of the
/// selection by construction (`compare_generated_surfaces` is run over exactly this set). It is
/// not a crate and is not offered as one.
fn candidate_relative_emit_path(emitted_path: &str) -> Result<String, String> {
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
    Ok(relative.to_string_lossy().into_owned())
}

fn write_emitted_tree(
    formatter: &ResolvedFormatter,
    dest_src: &Path,
    emitted: &HashMap<String, String>,
    restrict: Option<&BTreeSet<String>>,
) -> Result<(), String> {
    if dest_src.exists() {
        fs::remove_dir_all(dest_src).map_err(|e| format!("remove {}: {e}", dest_src.display()))?;
    }
    fs::create_dir_all(dest_src).map_err(|e| format!("create {}: {e}", dest_src.display()))?;
    let batch: Vec<&str> = emitted
        .iter()
        .filter(|(path, _)| path.ends_with(".rs"))
        .filter(|(path, _)| restrict.is_none_or(|s| s.contains(emit_path_basename(path))))
        .map(|(_, content)| content.as_str())
        .collect();
    normalize_population(formatter, &normalize_batch_dir(dest_src), &batch)?;
    for (path, content) in emitted {
        if let Some(selected) = restrict {
            if !selected.contains(emit_path_basename(path)) {
                continue;
            }
        }
        let relative_path = candidate_relative_emit_path(path)?;
        let out_path = dest_src.join(&relative_path);
        if let Some(parent) = out_path.parent() {
            fs::create_dir_all(parent)
                .map_err(|e| format!("create emitted parent {}: {e}", parent.display()))?;
        }
        // Only `.rs` surfaces are the generated-Rust population this comparator reasons
        // about (see committed_generated_basenames / generated_basenames_from_emit); a
        // non-Rust emitted artifact (e.g. Cargo.toml from the crate-layout emit) is not
        // rustfmt-normalizable and is written through verbatim.
        let normalized = if relative_path.ends_with(".rs") {
            normalize_generated_source(formatter, content)
                .map_err(|e| format!("normalize emitted {path}: {e}"))?
        } else {
            content.clone()
        };
        fs::write(&out_path, normalized)
            .map_err(|e| format!("write {}: {e}", out_path.display()))?;
    }
    Ok(())
}

/// Maximum rustfmt passes taken while seeking the formatter's fixed point. Exceeding it is a
/// typed refusal, never a silent "good enough" -- a widened failure arm here would be exactly the
/// absorbing fallback gunbc.design_argument::fail_closed forbids, and it would restore the unclosable state below.
const NORMALIZE_FIXED_POINT_MAX_PASSES: usize = 8;

/// Run rustfmt to a FIXED POINT, not once.
///
/// rustfmt is not idempotent. Measured 2026-08-20 on `v1_compiler_infer.rs`: a
/// `let x = if (long.receiver.chain)` re-splits on a second pass. A single pass therefore puts the
/// repository's two gates in contradiction on such a file, since they consume different passes:
///
///   * `cargo fmt --all --check` (pre-commit, and the fmt gate) demands pass N+1 of whatever is
///     committed -- it re-formats the file in place;
///   * `write_emitted_tree` wrote pass 1 of the emitted bytes, and `compare_generated_surfaces`
///     compares against exactly those bytes.
///
/// Satisfying either broke the other, with no exit: install the candidate and fmt rewrites it; run
/// fmt and regen reports drift. The only state satisfying both is a FIXED POINT of rustfmt, so the
/// emitted artifact must be one -- then `cargo fmt` is a no-op on it by definition and the byte
/// comparison is exact.
///
/// Construction, not validation (gunbc.design_argument::fail_closed): the disagreement is made unrepresentable by writing the
/// artifact in the one form both consumers agree on. Iterating here rather than teaching the
/// comparator to tolerate a second pass is deliberate -- the fmt gate would need the tolerance
/// too, and a tolerance shared by two gates is a hole in both.
fn normalize_generated_source(
    formatter: &ResolvedFormatter,
    content: &str,
) -> Result<String, String> {
    if let Some(hit) = formatter.memo.borrow().get(content) {
        return Ok(hit.clone());
    }
    let normalized = normalize_generated_source_uncached(formatter, content)?;
    memo_normalized(formatter, content, &normalized);
    Ok(normalized)
}

/// Record one normalization AND its fixed point.
///
/// `normalized` is returned only once rustfmt maps it to itself (the uncached seek stops on
/// `next == current`; the batched seek on an unchanged file), so `normalized -> normalized` is an
/// observed fact, not an assumption. Recording it is what lets the COMMITTED side of a round --
/// whose bytes are exactly a previous round's normalized output -- cost no spawn: before this,
/// every committed mirror paid its own two-spawn seek to rediscover a fixed point the emitted
/// side had just established (measured: 654 spawns for 163 mirrors, `regen-round-cost`, run
/// 37293307189).
fn memo_normalized(formatter: &ResolvedFormatter, raw: &str, normalized: &str) {
    let mut memo = formatter.memo.borrow_mut();
    memo.insert(raw.to_string(), normalized.to_string());
    memo.insert(normalized.to_string(), normalized.to_string());
}

/// NORMALIZE A POPULATION WITH ONE rustfmt SPAWN PER PASS, not two per member.
///
/// Every member not already memoized or on the disk cache is written to its own file under one
/// work directory, and each pass formats all still-moving files in a single invocation. A member
/// is settled when a pass leaves its bytes unchanged -- the same fixed-point definition
/// `normalize_generated_source_uncached` uses for one input, so the answer per member is the same
/// and only the spawn count changes. It fills the memo and the disk cache; the per-member callers
/// that follow then answer from the memo. A member still moving after
/// `NORMALIZE_FIXED_POINT_MAX_PASSES` refuses the whole population, as the single seek refuses.
fn normalize_population(
    formatter: &ResolvedFormatter,
    work_dir: &Path,
    contents: &[&str],
) -> Result<(), String> {
    let mut pending: Vec<String> = Vec::new();
    let mut seen: BTreeSet<&str> = BTreeSet::new();
    for content in contents {
        if !seen.insert(content) || formatter.memo.borrow().contains_key(*content) {
            continue;
        }
        pending.push(content.to_string());
    }
    if pending.is_empty() {
        return Ok(());
    }
    if work_dir.exists() {
        fs::remove_dir_all(work_dir).map_err(|e| format!("remove {}: {e}", work_dir.display()))?;
    }
    fs::create_dir_all(work_dir).map_err(|e| format!("create {}: {e}", work_dir.display()))?;
    let paths: Vec<PathBuf> = (0..pending.len())
        .map(|i| work_dir.join(format!("m{i}.rs")))
        .collect();
    let mut current: Vec<String> = pending.clone();
    for (path, content) in paths.iter().zip(&current) {
        fs::write(path, content).map_err(|e| format!("write {}: {e}", path.display()))?;
    }
    // `moving[i]`: member i has not yet been observed unchanged by a pass AFTER its first. The
    // first pass maps raw -> pass 1 and settles nothing, exactly as the single seek's first
    // attempt does.
    let mut moving: Vec<usize> = (0..pending.len()).collect();
    let mut first = true;
    for _ in 0..NORMALIZE_FIXED_POINT_MAX_PASSES {
        if moving.is_empty() {
            break;
        }
        RUSTFMT_SPAWNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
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
            .args(moving.iter().map(|i| paths[*i].as_os_str()))
            .output()
            .map_err(|e| formatter.spawn_refusal(e))?;
        if !output.status.success() {
            return Err(String::from_utf8_lossy(&output.stderr).to_string());
        }
        let mut still = Vec::new();
        for i in moving {
            let next = fs::read_to_string(&paths[i])
                .map_err(|e| format!("read normalized {}: {e}", paths[i].display()))?;
            if first || next != current[i] {
                still.push(i);
            }
            current[i] = next;
        }
        moving = still;
        first = false;
    }
    if !moving.is_empty() {
        return Err(format!(
            "rustfmt did not reach a fixed point in {NORMALIZE_FIXED_POINT_MAX_PASSES} passes \
             for {} batched member(s)",
            moving.len()
        ));
    }
    for (raw, normalized) in pending.iter().zip(&current) {
        memo_normalized(formatter, raw, normalized);
    }
    let _ = fs::remove_dir_all(work_dir);
    Ok(())
}

fn normalize_generated_source_uncached(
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
#[derive(Debug, Clone)]
pub struct ResolvedFormatter {
    program: PathBuf,
    /// The PATH the program was found on, kept so a later failure can say what was searched
    /// rather than making the reader reconstruct it from the environment they are not in.
    searched: String,
    /// NORMALIZE ONCE PER DISTINCT INPUT. Every regen pass normalized the whole emitted
    /// population THREE times -- `write_emitted_tree`, `compare_generated_surfaces`,
    /// `tree_digest_from_map` each called `normalize_generated_source` on the same bytes -- at
    /// two or more rustfmt spawns each (the fixed-point seek). Measured 2026-08-30 by
    /// `--regen-round-cost`: mirror_write + adjudicate + digest = 67 s on the BuildBuddy runner,
    /// 97 s on srv1, for one population. Keyed by the RAW input bytes, so a hit is exact by
    /// construction; clones share it so the three consumers see one table.
    memo: Rc<std::cell::RefCell<HashMap<String, String>>>,
}

/// Every NORMALIZE spawn this process has made -- the `--version` probe is not counted, since
/// the fixed-point claim is about normalizations. Read by `--regen-round-cost` before and after
/// the round so the receipt carries the count -- the fixed-point control's claim is that it
/// is ~0, and a claim about a count is checked against the count.
static RUSTFMT_SPAWNS: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Where a batched normalization writes its members: beside the workspace's `target/`, never
/// inside the tree being normalized, so a batch over the committed mirrors cannot touch them.
fn normalize_batch_dir(anchor: &Path) -> PathBuf {
    let workspace = anchor
        .ancestors()
        .find(|a| a.join("Cargo.toml").is_file() && a.join("target").is_dir())
        .map(Path::to_path_buf)
        .unwrap_or_else(workspace_root);
    // Per process: a batch clears its directory before writing, so two rounds in one workspace
    // sharing a path would delete each other's members mid-format (review 77080).
    workspace.join(format!(
        "target/stage0-regen-rustfmt-batch-{}",
        std::process::id()
    ))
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
                memo: Rc::new(std::cell::RefCell::new(HashMap::new())),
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
    RUSTFMT_SPAWNS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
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

use crate::gunbc_stage0_stage0_partition_package_graph::stage0_next_pass_executable_bin_name;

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

/// `memory.stat` keys the diagnostic prints: the anonymous/file split and the swap-relevant lines.
/// A key the kernel does not report is printed `absent`, never defaulted.
/// The effective limits of one cgroup directory, as one bracketed group. Which files the group
/// names, their order and the `absent` / `unreadable(kind)` markers are
/// `extdeps.linux.cgroup_v2_memory` `cgroup_memory_limits_group`'s rule; this function only points
/// it at the directory and supplies the one host read.
fn cgroup_limits_group(dir: &Path) -> String {
    let read_one = |name: String| Rc::new(crate::memory_governor::cgroup_file_read(dir, &name));
    cgroup_memory_limits_group(dir.to_string_lossy().to_string(), read_one)
}

/// The diagnostic line for the cgroup at `dir`, under `mount_root`. Pure over the filesystem it is
/// pointed at, so the fixture test drives it over a temporary tree. Limits are printed for `dir`
/// and then for each ancestor up to and including the first one whose `memory.max` or `memory.high`
/// is not `max` (the first level that can bind or throttle), or the mount root.
fn cgroup_memory_diagnostic_line(dir: &Path, mount_root: &Path, phase: &str, pid: u32) -> String {
    let stat_body = crate::memory_governor::cgroup_file_or_absent(dir, "memory.stat");
    let stat = cgroup_memory_stat_keys()
        .iter()
        .map(|key| {
            format!(
                "{key}={}",
                cgroup_memory_stat_field(stat_body.clone(), key.clone())
            )
        })
        .collect::<Vec<_>>()
        .join(" ");
    let events = crate::memory_governor::cgroup_file_or_absent(dir, "memory.events")
        .lines()
        .collect::<Vec<_>>()
        .join(" ");
    let mut limits = vec![cgroup_limits_group(dir)];
    let mut level = dir.parent();
    while let Some(ancestor) = level {
        if !ancestor.starts_with(mount_root) {
            break;
        }
        limits.push(cgroup_limits_group(ancestor));
        let binds = |file: &str| {
            let value = crate::memory_governor::cgroup_file_or_absent(ancestor, file);
            value != "max" && value != "absent"
        };
        if binds("memory.max") || binds("memory.high") || ancestor == mount_root {
            break;
        }
        level = ancestor.parent();
    }
    format!(
        "required-regen: cgroup-diag phase={phase} pid={pid} cgroup={} memory.current={} memory.peak={} memory.swap.current={} memory.events={events} memory.stat[{stat}] limits={}",
        dir.display(),
        crate::memory_governor::cgroup_file_or_absent(dir, "memory.current"),
        crate::memory_governor::cgroup_file_or_absent(dir, "memory.peak"),
        crate::memory_governor::cgroup_file_or_absent(dir, "memory.swap.current"),
        limits.join(" > "),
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
    fn the_reference_emitter_acquires_its_seed_and_imported_provider() {
        let root =
            workspace_root().join(format!("target/emit-generated-seed-{}", std::process::id()));
        let seed = root.join("src/v1/fixture.dag");
        let provider = root.join("dag/provider/used.dag");
        fs::create_dir_all(seed.parent().unwrap()).unwrap();
        fs::create_dir_all(provider.parent().unwrap()).unwrap();
        let seed_text =
            "module probe.fixture\nimport provider.used { answer }\n\ndata result: Int = answer\n";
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
        fs::remove_dir_all(root).unwrap();
        assert_eq!(
            sources.unwrap(),
            [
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
