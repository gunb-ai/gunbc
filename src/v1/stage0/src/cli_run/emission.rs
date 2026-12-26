//! One resolved compilation supplies both its ordered source snapshots and its render targets.

use super::{
    absolute_argument_outside_workspace, admit_source_root, anchored_entry_path,
    compile_not_executed, demand_acquire, new_multi_entry_index_shell, pre_entry_phase,
    primary_root_subject_closure, process_workspace_root, render_target_name, repo_relative_path,
    try_build_module_index, try_build_module_index_primary_precedence, try_process_shared_index,
    try_process_shared_index_for_pool, AnchoredEntryRefusal, CompileDisposition, CompileRequest,
    CompileRun, CompileSubject, IndexResidency, TargetEmission,
};
use crate::v1_compiler_compile::{self, ResolvedPipelineResult, SourceFile};
use crate::v1_std_core::NewlineIndex;
use im::HashMap;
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

pub(super) struct PreparationFailure<'a> {
    subject: &'a CompileSubject,
    started: Instant,
    pub(super) phase: &'static str,
    pub(super) cause: String,
}

impl PreparationFailure<'_> {
    pub(super) fn into_run(self) -> CompileRun {
        compile_not_executed(self.subject, self.started, self.phase, self.cause)
    }
}

pub(super) fn prepare(
    request: &CompileRequest,
    residency: IndexResidency,
) -> Result<PreparedEmission<'_>, PreparationFailure<'_>> {
    let source_roots: &[String] = &request.source_roots;
    let primary_precedence = request.primary_precedence;
    let started = Instant::now();
    let stopped = |phase, cause| {
        pre_entry_phase::print_compile_transaction_receipt(&request.subject.label(), started);
        Err(PreparationFailure {
            subject: &request.subject,
            started,
            phase,
            cause,
        })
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
            // THE SAME ONE PATH THE RUN USES: the anchored file is the one compiled, and a working
            // folder that holds another file of the same spelling refuses instead of choosing one.
            let entry_abs = match anchored_entry_path(entry_path, &process_workspace_root()) {
                Ok(anchored) => anchored.read,
                // The missing entry keeps this route's own words, naming the path as it was given.
                Err(AnchoredEntryRefusal::Missing { .. }) => {
                    return stopped(
                        "entry-read",
                        format!(
                            "entry file does not exist: {entry_path} (--entry names a repo path, not a module path)"
                        ),
                    )
                }
                Err(refusal) => return stopped("entry-read", refusal.to_string()),
            };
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
            let index = match (residency, primary_precedence) {
                (IndexResidency::OwnedByThisCompile, precedence) => {
                    let files = if precedence {
                        try_build_module_index_primary_precedence(source_roots)
                    } else {
                        try_build_module_index(source_roots)
                    };
                    files.map(|files| Rc::new(new_multi_entry_index_shell(files, source_roots)))
                }
                (IndexResidency::SharedProcessPool, true) => {
                    try_process_shared_index_for_pool(source_roots, true)
                }
                (IndexResidency::SharedProcessPool, false) => {
                    try_process_shared_index(source_roots)
                }
            };
            let index = match index {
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

        // THE REFUSAL IS OVER EVERY TARGET, NOT THE FIRST. Emission is per target, so a target
        // that emits nothing or emits a blocking diagnostic must stop the line even when an
        // earlier target completed -- citing target 1 while target 2 is silent is the
        // strongest-path inflation gunbc.design_argument::guarantee_ladder (rung honesty) forbids. The FIRST refusing target is reported,
        // named, so the message says which one.
        let target_refusal = emissions.iter().find_map(|emission| {
            v1_compiler_compile::stage0_self_compile_refusal_message(
                format!("compile of {subject_label} [{}]", emission.target_name),
                emission.result.clone(),
            )
        });

        // ONE REFUSAL AUTHORITY, NOT A SECOND ONE SPELLED HERE. `stage0_self_compile_refusal_message`
        // is what `gunbc compile` itself stops on; restating "blocking, or zero files" would be
        // a second representation of one rule (gunbc.design_argument::minimize_redundancy, gunbc.design_argument::single_authority), free to drift.
        let refusal = target_refusal;
        // COUNTED OVER EVERY TARGET's diagnostics, deduplicated by nothing: a diagnostic produced
        // by the shared resolution appears once per target, which is what a per-target ledger
        // means. A single-target run -- every required caller -- is unaffected.
        let blocking: usize = emissions
            .iter()
            .map(|emission| {
                // THE 1-ARG NAME IS GONE, so this counted caller uses the located renderer too. It only
                // takes `.len()` -- the count is identical either way, since the located renderer emits
                // one line per blocking diagnostic -- but it must still pass an index rather than a
                // fabricated one, and `PipelineResult` carries the indices the compile actually built.
                // Each `NewlineIndex` names its OWN file, so the keys are read from the index itself.
                let mut source_indices: HashMap<String, Rc<NewlineIndex>> = HashMap::new();
                for index in emission.result.newline_indices.iter() {
                    source_indices.insert(index.file.clone(), index.clone());
                }
                v1_compiler_compile::interpreter_blocking_diagnostic_messages_with_source_indices(
                    emission.result.diagnostics.clone(),
                    Rc::new(source_indices),
                )
                .len()
            })
            .sum();
        let total_diagnostics: usize = emissions
            .iter()
            .map(|emission| emission.result.diagnostics.len())
            .sum();
        // THE SILENT-PICK GATE THAT STOOD HERE IS DELETED, AND ITS REMOVAL IS A CORRECTION RATHER
        // THAN A RUNG DROP. It refused when `fn_parent_first_hits` was non-empty, and that vector
        // cannot be non-empty on this path: its only producer is `v1.compiler.infer_sigs`
        // `lookup_resolved_sig_with_telemetry`, called solely from the `else` of
        // `name_resolution_policy_is_namespace_only()` in `lookup_resolved_sig` -- the legacy
        // ImportScoped arm. That policy is a thread-local defaulting to TRUE whose only setters are
        // two Rust tests, so no production compile takes the arm and the gate was structurally
        // unable to fire. The same holds for `global_bare_lcp_picks`/`_ties`, whose producer
        // `v1.compiler.infer_env` `record_global_bare_ambiguous_silent_pick` sits in the matching
        // `else` of `global_bare_lookup` -- which is why REPAIRING the gate to read those vectors
        // instead would have been a decoration rather than a wider wall.
        //
        // SO NOTHING IS LOST AND NO `gunbc.rung_drop` ROW IS OWED: a permanently-green gate held no
        // rung to drop. What ends is a FALSE CLAIM OF COVERAGE -- a fail-closed `Refused` arm a
        // reader finds and concludes the class is walled, which gunbc.design_argument::guarantee_ladder rates worse than an absent
        // check. The class it appeared to cover is
        // `gunbc.recurring_failure_mode` `binding_chosen_by_pool_membership_rather_than_by_the_declared_rule`,
        // and THAT CLASS HAS NO EXECUTING INSTRUMENT IN THIS TREE, which is what its row says and
        // is why the sentence is written this way rather than pointing somewhere reassuring. Its
        // evidence today is a manual reproduction over `fixtures/if_join_pool_binding`, which is
        // committed but which nothing runs. A required-floor witness over those same four modules is
        // enrolled in gunbc#10740 and had not landed when this was written; citing it here as though
        // it resolved would have replaced one false claim of coverage with another, in the paragraph
        // that deletes the first.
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
            closure_source_bytes: closure
                .iter()
                .map(|source| source.content.len() as u64)
                .sum(),
            blocking_diagnostics: blocking,
            // Derived from one population rather than scanned twice, so the two counts cannot
            // disagree with the total.
            advisory_diagnostics: total_diagnostics.saturating_sub(blocking),
            wall_ms: started.elapsed().as_millis(),
            disposition,
            emissions,
        };
        pre_entry_phase::print_compile_transaction_receipt(&request.subject.label(), started);
        run
    }
}
