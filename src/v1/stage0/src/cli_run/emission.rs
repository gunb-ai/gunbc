//! One resolved compilation supplies both its ordered source snapshots and its render targets.

use super::{
    absolute_argument_outside_workspace, admit_source_root, demand_acquire, pre_entry_phase,
    primary_root_subject_closure, process_workspace_root, render_target_name, repo_relative_path,
    try_process_shared_index_for_pool, CompileDisposition, CompileRequest, CompileRun,
    CompileSubject, TargetEmission,
};
use crate::v1_compiler_compile::{self, ResolvedPipelineResult, SourceFile};
use std::rc::Rc;
use std::time::Instant;

/// The snapshots used by this resolution, including providers acquired during inference.
/// Consuming the preparation renders the same resolution, even if a file has since changed.
pub(super) struct PreparedEmission<'a> {
    request: &'a CompileRequest,
    pub(super) sources: Vec<Rc<SourceFile>>,
    pub(super) resolved: Rc<ResolvedPipelineResult>,
    started: Instant,
}

pub(super) struct PreparationFailure {
    pub(super) phase: &'static str,
    pub(super) cause: String,
}

pub(super) fn prepare(
    request: &CompileRequest,
) -> Result<PreparedEmission<'_>, PreparationFailure> {
    let source_roots: &[String] = &request.source_roots;
    let primary_precedence = request.primary_precedence;
    let started = Instant::now();
    let stopped = |phase, cause| {
        pre_entry_phase::print_compile_transaction_receipt(&request.subject.label(), started);
        Err(PreparationFailure { phase, cause })
    };
    if let Err(cause) = request.names_at_least_one_target() {
        return stopped("target-admission", cause);
    }
    if let Err(cause) = request.names_each_target_at_most_once() {
        return stopped("target-admission", cause);
    }
    if let Err(cause) = request.primary_root_agrees_with_precedence() {
        return stopped("subject-admission", cause);
    }
    // ADMISSION FOR A WHOLE-ROOT SUBJECT, ASKED BEFORE ANYTHING IS INDEXED. The host budget
    // was readable here and joined to nothing: a whole-tree run started a resolve it could not
    // hold and was SIGKILLed -- exit 137, no diagnostic, and a harness grepping the captured
    // output reads a fabricated zero rather than a failure. Nothing about the corpus is an
    // input to the decision, so the cheapest correct place is the earliest one. Deliberately
    // NOT asked of `Entry`: see `CompileSubject`. Authority: gunbc.whole_corpus_compile_admission.
    if let CompileSubject::PrimaryRoot(root) = &request.subject {
        // The demand is a fact of THE ROOT COMPILED: its identity is the declared repository, the
        // primary root and the ordered dependency pools, joined against the repository's own
        // projection. An undeclared repository cannot be joined, so it refuses here rather than
        // borrowing any identity.
        let Some(repository) = &request.root_demand.repository else {
            return stopped(
                "admission",
                format!(
                    "WholeCorpusCompileRepositoryUndeclared: a whole-root compile of {root} is \
                     admitted on its repository's measured demand, and no --repository was \
                     declared, so the root has no identity to join. Remedy: pass \
                     --repository <id> with --measured-root-demands <projection>."
                ),
            );
        };
        let identity = crate::memory_governor::WholeCorpusCompileRootIdentity {
            repository: repository.clone(),
            primary_root: root.clone(),
            dependency_pools: source_roots.iter().skip(1).cloned().collect(),
        };
        let read = crate::memory_governor::read_whole_corpus_compile_demands(
            request.root_demand.measured_root_demands.as_deref(),
        );
        let budget = crate::memory_governor::read_host_budget_resolution();
        let admission =
            crate::memory_governor::whole_corpus_compile_admission(&budget, &identity, &read);
        if let Some(diagnostic) =
            crate::memory_governor::whole_corpus_compile_refusal_diagnostic(&admission)
        {
            return stopped("admission", diagnostic);
        }
    }
    // A PRIMARY ROOT OUTSIDE THE WORKSPACE REFUSES HERE, for the same reason and by the same
    // predicate as the entry arm below. Measured while exercising the new subject:
    // `--source-root /tmp/emptyroot` reached `repo_relative_path_normalized` four frames down
    // and PANICKED -- `rc=101`, no phase, no located cause. The entry arm had carried this
    // guard since review 55344 and the root arm inherited the panic instead, which is what a
    // second open-coded pipeline costs: one arm's repair does not reach its twin. Now that both
    // subjects are arms of one transaction, they share the guard rather than agreeing by
    // inspection. A root under the workspace that simply holds no module is a DIFFERENT state
    // and refuses at `subject-discovery` below -- outside-the-repository and empty-of-modules
    // have different remedies and are not collapsed.
    if let Some(root) = request.subject.population_root() {
        let root_abs = if std::path::Path::new(root).is_absolute() {
            std::path::PathBuf::from(root)
        } else {
            process_workspace_root().join(root)
        };
        if repo_relative_path(&root_abs).is_err() {
            return stopped(
                "root-admission",
                format!(
                    "primary source root is outside the workspace root: {} is not under {} \
                     (--source-root names a path inside the repository; a tree written \
                     elsewhere cannot be keyed into the module graph)",
                    root_abs.display(),
                    process_workspace_root().display()
                ),
            );
        }
    }
    // A DEPENDENCY ROOT OUTSIDE THE WORKSPACE REFUSES HERE TOO. The guard above reads only the
    // primary root, so the same out-of-tree path given as a SECOND `--source-root` passed it and
    // panicked in `repo_relative_path_normalized` while keying the module graph: one path, a
    // refusal in one position and a panic in the other (gunbc.recurring_failure_mode
    // `absent_reads_identically_to_never_looked`). The containment rule is the one every run
    // route asks, `absolute_argument_outside_workspace`; a relative dependency root is keyed
    // against the root it is joined to and is not judged by it.
    if let Some(cause) = source_roots.iter().find_map(|root| {
        absolute_argument_outside_workspace(&process_workspace_root(), "--source-root", root)
    }) {
        return stopped("root-admission", cause);
    }
    // THE COMPILER HANDS IN THE RUNNING-PROGRAM SOURCE CLOSURE (node
    // gunbc.plans.interpreter_back_doors::running-program-closure-is-compiler-generated,
    // manager P1-1 ruling): the entry subject's compile goes through the demand
    // acquisition, and `settle_with` hands the admitted layout closure to every
    // round -- this route never derives it beside the loader. The PrimaryRoot
    // subject compiles outside an acquisition and keeps the default []; the
    // subject row then refuses, leaving no carrier -- an honest refusal, never
    // a fabricated closure.
    let options = v1_compiler_compile::default_compile_pipeline_options();
    let (sources, resolved) = match &request.subject {
        CompileSubject::Entry(entry_path) => {
            // The entry is a FILE, so it is anchored against the workspace root directly rather
            // than through `anchor_source_root`, which asserts a directory and panics on a path.
            let entry_abs = process_workspace_root().join(entry_path);
            if !entry_abs.is_file() {
                return stopped("entry-read",
            format!(
                "entry file does not exist: {entry_path} (--entry names a repo path, not a module path)"
            ),
        );
            }
            // AN ENTRY OUTSIDE THE WORKSPACE ROOT REFUSES HERE, WHERE THE PATH IS STILL A CLI
            // ARGUMENT, instead of panicking four frames down in module-graph keying.
            //
            // THE PREDICATE IS `repo_relative_path`, NOT `try_repo_relative_path_normalized`, and the
            // difference is load-bearing (review 55344). The `try_` helper has a third arm that strips
            // the COMPILE-TIME `workspace_root()`, which exists so sccache-embedded absolute spellings
            // from another runner checkout still key correctly -- an internal concern about paths the
            // compiler produced. Reused for a USER-SUPPLIED path it becomes a widening fallback: on a
            // host where the build checkout still exists, `--entry /that/other/checkout/x.dag` would be
            // admitted and keyed as though it belonged to THIS tree, silently mixing two trees. That is
            // the gunbc.design_argument::fail_closed failure arm that widens instead of refusing, inside the guard added to stop a
            // different gunbc.design_argument::fail_closed failure. `repo_relative_path` anchors against the PROCESS root only and is
            // already fail-closed by its own contract.
            //
            // HAND-RUST RECEIPT: this adds NO new path predicate. It consumes the existing gate, whose
            // authority is `gunbc.cli_run_repo_grant` `cli_run_repo_path_admissible` and whose
            // Rust/authority equivalence is pinned by
            // `dag/test/claim/cli_run_repo_grant_hand_rust_equivalence_witness.dag` together with
            // this file's `cli_run_repo_grant_equivalence_tests`. Its dissolve-on is that module's:
            // cli_run.rs Chunk F (docs/plans/cli-run-reconcile-defork.md), when the refusal becomes the
            // located `std.access.AccessDecision::Deny` from the single grant policy. Routing a second
            // hand-rolled containment check beside it would have been the gunbc.design_argument::single_authority fork this receipt exists
            // to prevent.
            //
            // `repo_relative_path_normalized` panics for a path it cannot anchor, and that is the
            // right shape THERE: by the time a path reaches module-index keying, being unanchorable
            // is a broken invariant and not an input. But `--entry` is an INPUT, and an existing
            // file outside the repository is an ordinary thing to hand it -- a scratch fixture in
            // `/tmp` is what anyone probing this compiler writes first. The existence check above
            // passes for such a file, so it used to reach the keying panic: `rc=101`, no phase, no
            // located cause, and a caller reading only stdout sees an empty result indistinguishable
            // from a clean compile (measured 2026-08-24 while validating an annotation-grain probe).
            //
            // A panic is loud and fabricates nothing, so this is not silent wrongness -- it is an
            // untyped, unlocated failure where gunbc.design_argument::fail_closed asks for a typed located diagnostic. The refusal
            // names both the path and the root, because "not under the workspace root" is unactionable
            // without saying which root the process resolved.
            if repo_relative_path(&entry_abs).is_err() {
                return stopped(
                    "entry-admission",
                    format!(
                        "entry file is outside the workspace root: {} is not under {} \
                 (--entry names a path inside the repository; a fixture written elsewhere, \
                 such as /tmp, cannot be keyed into the module graph -- write it under a \
                 source root and delete it afterwards)",
                        entry_abs.display(),
                        process_workspace_root().display()
                    ),
                );
            }
            if let Some(cause) = source_roots
                .iter()
                .find_map(|root| admit_source_root(root).err())
            {
                return stopped("source-discovery", cause);
            }
            let duplicates = if primary_precedence {
                demand_acquire::CustomRootDuplicate::FirstRootWins
            } else {
                demand_acquire::CustomRootDuplicate::Refuse
            };
            match demand_acquire::demand_acquired_entry_resolved(
                source_roots,
                &entry_abs.to_string_lossy(),
                duplicates,
                options,
            ) {
                Ok(settled) => settled,
                Err(cause) => return stopped("demand-acquire", cause),
            }
        }
        CompileSubject::PrimaryRoot(root) => {
            let index = match try_process_shared_index_for_pool(source_roots, primary_precedence) {
                Ok(index) => index,
                Err(cause) => return stopped("source-discovery", cause),
            };
            let sources = match primary_root_subject_closure(&index, root) {
                Ok(sources) => sources,
                Err(refusal) => return stopped(refusal.phase, refusal.cause),
            };
            let resolved = v1_compiler_compile::compile_to_resolved_with_options(
                Rc::new(sources.clone().into()),
                options,
            );
            (sources, resolved)
        }
    };
    Ok(PreparedEmission {
        request,
        sources,
        resolved,
        started,
    })
}

impl PreparedEmission<'_> {
    pub(super) fn emit(self) -> CompileRun {
        let Self {
            request,
            sources: closure,
            resolved,
            started,
        } = self;
        let subject_label = request.subject.label();
        let emissions: Vec<TargetEmission> = request
            .render_targets
            .iter()
            .map(|target| TargetEmission {
                target_name: render_target_name(target),
                // The output form is the request's STATED one. The two native entries ask for
                // WorkspaceFinalFiles (realized as a Cargo workspace); every other caller of this
                // transaction asks for StandaloneAssembly. The form selects only which final bodies
                // the Rust emitter renders; non-Rust targets ignore it.
                result: v1_compiler_compile::emit_resolved_for_target_in_output_form(
                    resolved.clone(),
                    target.clone(),
                    request.output_form.clone(),
                ),
            })
            .collect();

        let refusal = emissions.iter().find_map(|emission| {
            v1_compiler_compile::stage0_self_compile_refusal_message(
                format!("compile of {subject_label} [{}]", emission.target_name),
                emission.result.clone(),
            )
        });

        let disposition = match refusal {
            Some(cause) => CompileDisposition::Refused {
                phase: "emit".to_string(),
                cause,
            },
            None => CompileDisposition::Completed {
                emitted_count: emissions
                    .iter()
                    .map(|emission| emission.result.files.len())
                    .sum(),
            },
        };

        let run = CompileRun {
            subject: request.subject.clone(),
            closure_modules: closure.len(),
            disposition,
            emissions,
        };
        pre_entry_phase::print_compile_transaction_receipt(&subject_label, started);
        run
    }
}
