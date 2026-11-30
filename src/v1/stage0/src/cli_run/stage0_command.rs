#![allow(clippy::disallowed_macros)]

use std::process::ExitCode;
use v1_compiler::cli_run::PhaseProfile;

// THE REQUIRED-CI MEASUREMENT RECEIPT AND ITS ADMISSION RELATION NOW LIVE IN THE LIBRARY,
// `v1_compiler::cli_run::required_ci_measurement`, which carries the hand-Rust deferral note
// this block used to. They moved for one reason: the relation that decides a required lane's
// exit status was wrong on at least two landed runs and nothing executed it. A library module
// has a documented execution route (`cargo test --release -p v1-compiler --lib`); a module
// beside this binary has none. What stays here is what only a process can do -- print the
// located lines and set the status.

/// Verify each declared release artifact exists, is executable, and is non-empty — failing CLOSED
/// (exit 1) with the GitHub-Actions `::error::` annotation on the first violation. This is the
/// in-binary home of what was previously inline `[ -x ]` / `[ -s ]` shell in the generated ci.yml
/// (gunbc.design_argument::fail_closed fail-open guard: an sccache-served truncated/empty cached artifact after a
/// `successful` build). The artifact paths are authored by the .dag spec and passed positionally.
fn verify_build_artifacts(paths: &[String]) -> Result<ExitCode, ExitCode> {
    use std::os::unix::fs::PermissionsExt;
    if paths.is_empty() {
        eprintln!("gunbc stage0: --verify-build-artifacts requires at least one artifact path");
        return Err(ExitCode::from(2));
    }
    for path in paths {
        let name = std::path::Path::new(path)
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or(path.as_str());
        match std::fs::metadata(path) {
            Ok(meta) => {
                let executable = meta.permissions().mode() & 0o111 != 0;
                if !meta.is_file() || !executable {
                    eprintln!(
                        "::error::build verification: declared artifact '{name}' absent or not \
                         executable after a 'successful' build (sccache/cache corruption — DESIGN \
                         gunbc.design_argument::fail_closed fail-open); failing closed: {path}"
                    );
                    return Err(ExitCode::from(1));
                }
                if meta.len() == 0 {
                    eprintln!(
                        "::error::build verification: declared artifact '{name}' is zero-byte after \
                         a 'successful' build (sccache served a truncated/empty cached artifact — \
                         gunbc.design_argument::fail_closed fail-open); failing closed: {path}"
                    );
                    return Err(ExitCode::from(1));
                }
            }
            Err(_) => {
                eprintln!(
                    "::error::build verification: declared artifact '{name}' absent or not \
                     executable after a 'successful' build (sccache/cache corruption — gunbc.design_argument::fail_closed \
                     fail-open); failing closed: {path}"
                );
                return Err(ExitCode::from(1));
            }
        }
    }
    eprintln!(
        "gunbc stage0: build-artifact verification passed ({} declared release binar{} present \
         + non-empty)",
        paths.len(),
        if paths.len() == 1 { "y" } else { "ies" }
    );
    Ok(ExitCode::SUCCESS)
}

const DEFAULT_CANDIDATE: &str = "target/stage0-regen-candidate";
const DEFAULT_RECEIPT: &str = "target/stage0-regen-receipt.json";

type Status = Result<ExitCode, ExitCode>;

pub(super) fn finish(result: Status) -> ! {
    let code = result.unwrap_or_else(|code| code);
    v1_compiler::cli_run::release_process_caches_at_exit();
    std::process::exit(if code == ExitCode::SUCCESS {
        0
    } else if code == ExitCode::from(2) {
        2
    } else {
        1
    })
}

fn usage(message: &str) -> Status {
    eprintln!("gunbc: {message}");
    Err(ExitCode::from(2))
}

fn begin() -> Result<(), ExitCode> {
    if std::env::var_os("GUNBC_RECOMPUTE_TRACE").is_none() {
        std::env::set_var("GUNBC_RECOMPUTE_TRACE", "1");
    }
    let bind = v1_compiler::memory_governor::apply_memory_cgroup_bind();
    eprintln!("{}", v1_compiler::memory_governor::cgroup_bind_note(&bind));
    if v1_compiler::memory_governor::cgroup_bind_refusal_diagnostic(&bind).is_some() {
        return Err(ExitCode::FAILURE);
    }

    Ok(())
}

fn resolve_roots(roots: Vec<String>) -> Result<Vec<String>, ExitCode> {
    let roots = if roots.is_empty() {
        v1_compiler::cli_run::witness_layer_roots()
    } else {
        roots
    };
    roots
        .into_iter()
        .map(|root| {
            v1_compiler::cli_run::resolve_cli_path_arg("gunbc", "--source-root", &root).map_err(
                |error| {
                    eprintln!("{error}");
                    ExitCode::from(2)
                },
            )
        })
        .collect()
}

pub(super) fn heal(
    dry_run: bool,
    wet: bool,
    affected_scope: bool,
    base_mirror: bool,
    source_roots: Vec<String>,
) -> Status {
    if dry_run && wet {
        return usage("--dry-run and --wet are mutually exclusive");
    }
    if base_mirror && !wet {
        return usage("--base-mirror requires --wet");
    }
    begin()?;
    let roots = resolve_roots(source_roots)?;
    let _profile = PhaseProfile::install_from_env();
    if wet {
        repair(
            DEFAULT_CANDIDATE,
            DEFAULT_RECEIPT,
            &roots,
            affected_scope,
            base_mirror,
        )
    } else {
        check(
            DEFAULT_CANDIDATE,
            DEFAULT_RECEIPT,
            &roots,
            affected_scope,
            false,
        )
    }
}

pub(super) struct Stage0Request {
    pub operation_and_paths: Vec<String>,
    pub source_roots: Vec<String>,
    pub wet: bool,
    pub candidate_dir: Option<String>,
    pub receipt: Option<String>,
    pub lane: Option<String>,
    pub carried_scope: bool,
}

pub(super) fn stage0(dry_run: bool, request: Stage0Request) -> Status {
    let Some((operation, paths)) = request.operation_and_paths.split_first() else {
        return usage("stage0 requires an operation");
    };
    let op = operation.as_str();
    if dry_run
        && (request.wet || matches!(op, "write-checker-inputs" | "measurement-unreached-receipt"))
    {
        return usage("stage0 write operations cannot run with --dry-run");
    }
    if request.wet && op != "emit-partition-crates" {
        return usage("--wet is only valid for stage0 emit-partition-crates");
    }
    if !paths.is_empty()
        && !matches!(
            op,
            "verify-build-artifacts"
                | "write-checker-inputs"
                | "measurement-unreached-receipt"
                | "adjudicate-measurement-receipt"
        )
    {
        return usage("unexpected path operands for stage0 operation");
    }
    if request.lane.is_some()
        && (op != "required-ci" || !matches!(request.lane.as_deref(), Some("build" | "witnesses")))
    {
        return usage("--required-lane must name build or witnesses for required-ci");
    }
    if (request.carried_scope || request.candidate_dir.is_some()) && op != "check-generation" {
        return usage("the candidate directory and carried scope require check-generation");
    }
    if request.receipt.is_some()
        && !matches!(
            op,
            "check-generation"
                | "regen-checkpoint-subject"
                | "regen-partition-move-explanation"
                | "regen-emission-scope"
        )
    {
        return usage("--regen-receipt requires a receipt-producing operation");
    }
    begin()?;
    let _profile = PhaseProfile::install_from_env();
    let receipt = request.receipt.as_deref().unwrap_or(DEFAULT_RECEIPT);
    match op {
        "measurement-unreached-receipt" => {
            use v1_compiler::cli_run::required_ci_measurement::{
                write_required_ci_measurement_receipt, RequiredCiMeasurementReceipt,
            };
            let [path, cause] = paths else {
                return usage("measurement-unreached-receipt requires the receipt path and cause");
            };
            if cause.trim().is_empty() {
                return usage("measurement cause is empty");
            }
            return write_required_ci_measurement_receipt(
                path,
                RequiredCiMeasurementReceipt::MeasurementUnreached {
                    cause: cause.clone(),
                },
            )
            .map(|()| ExitCode::SUCCESS)
            .map_err(|error| {
                eprintln!("{error}");
                ExitCode::FAILURE
            });
        }
        "adjudicate-measurement-receipt" => {
            let [path] = paths else {
                return usage("adjudicate-measurement-receipt requires the receipt path");
            };
            let verdict = v1_compiler::cli_run::required_ci_measurement::adjudicate_required_ci_measurement_receipt_file(path);
            for diagnostic in verdict.diagnostics() {
                eprintln!("{diagnostic}");
            }
            return Ok(if verdict.is_admitted() {
                ExitCode::SUCCESS
            } else {
                ExitCode::FAILURE
            });
        }
        "verify-build-artifacts" => return verify_build_artifacts(paths),
        "write-checker-inputs" => {
            let [path] = paths else {
                return usage("write-checker-inputs requires one output path");
            };
            return write_inputs(path);
        }
        "emit-partition-crates" => return partition_boundary(request.wet),
        "regen-checkpoint-subject" => return checkpoint_subject(receipt),
        _ => {}
    }
    let roots = resolve_roots(request.source_roots)?;
    match op {
        "required-ci" => admitted_set(&roots),
        "required-emit-compile" => emit_compile(&roots),
        "v2-native-route" => native_route(&roots),
        "required-v2-emission" => v2_emission(&roots),
        "regen-emission-scope" => emission_scope(receipt, &roots),
        "regen-partition-move-explanation" => partition_move(receipt, &roots),
        "regen-affected-set" => affected_set(&roots),
        "check-generation" => check(
            request
                .candidate_dir
                .as_deref()
                .unwrap_or(DEFAULT_CANDIDATE),
            receipt,
            &roots,
            false,
            request.carried_scope,
        ),
        _ => usage(&format!("unknown stage0 operation {op}")),
    }
}

fn write_inputs(path: &str) -> Status {
    match v1_compiler::cli_run::write_checker_inputs_record(std::path::Path::new(path)) {
        Ok(n) => {
            eprintln!("gunbc stage0: wrote {n} checker inputs to {path}");
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            eprintln!("::error::write-checker-inputs refused: {e}");
            Err(ExitCode::from(1))
        }
    }
}

fn partition_boundary(emit_partition_crates_write: bool) -> Status {
    let outcome = v1_compiler::cli_run::run_partition_crate_boundary(emit_partition_crates_write);
    match &outcome {
        v1_compiler::cli_run::PartitionCrateBoundaryOutcome::CarrierRefused { cause } => {
            eprintln!("emit-partition-crates: CarrierRefused cause={cause}");
            return Err(ExitCode::from(1));
        }
        v1_compiler::cli_run::PartitionCrateBoundaryOutcome::Rendered { files, written } => {
            for file in files {
                eprintln!(
                    "emit-partition-crates: {} {}",
                    file.disposition().name(),
                    file.path
                );
            }
            eprintln!(
                "emit-partition-crates: rendered={} written={} mode={}",
                files.len(),
                written.len(),
                if emit_partition_crates_write {
                    "write"
                } else {
                    "read-only"
                }
            );
            // A READ-ONLY RUN THAT FOUND DRIFT EXITS NONZERO; the write form is what closes
            // it. Exiting zero here would make the producer's own entry point disagree with
            // the phase that names it as the remedy.
            let unresolved = outcome.divergent().len();
            // THE TYPED REPORT, on stdout: callers read the drifted population from here and
            // never from the diagnostic lines above.
            println!(
                "{}",
                serde_json::json!({
                    "schema": "gunbc.partition_boundary_report.v1",
                    "divergent": outcome
                        .divergent()
                        .iter()
                        .map(|f| f.path.clone())
                        .collect::<Vec<_>>(),
                })
            );
            return if emit_partition_crates_write || unresolved == 0 {
                Ok(ExitCode::SUCCESS)
            } else {
                Err(ExitCode::from(1))
            };
        }
    }
}

fn checkpoint_subject(regen_receipt_path: &str) -> Status {
    match v1_compiler::cli_run::run_checkpoint_subject(regen_receipt_path) {
        Ok(answer) => {
            eprintln!("regen-checkpoint-subject: {answer:?}");
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            eprintln!("regen-checkpoint-subject: refused: {e}");
            Err(ExitCode::from(1))
        }
    }
}

fn admitted_set(source_roots: &[String]) -> Status {
    match v1_compiler::cli_run::source_root_ingest_module_identities_for_ci(source_roots) {
        Ok(identities) => {
            for identity in &identities {
                println!("admitted-module-identities: {identity}");
            }
            eprintln!(
                "gunbc stage0 required-ci: admitted {} module identities",
                identities.len()
            );
            Ok(ExitCode::SUCCESS)
        }
        Err(cause) => {
            eprintln!("gunbc stage0 required-ci: ingestion refused: {cause}");
            Err(ExitCode::FAILURE)
        }
    }
}

fn emit_compile(source_roots: &[String]) -> Status {
    let roots = source_roots;
    let probe_root = match v1_compiler::cli_run::local_emit_compile_probe_root() {
        Ok(root) => root,
        Err(e) => {
            eprintln!("required-emit-compile: probe root not created: {e}");
            return Err(ExitCode::from(1));
        }
    };
    match v1_compiler::cli_run::run_required_emit_compile(roots, &probe_root) {
        Ok(outcomes) => {
            let mut not_passed = 0usize;
            for outcome in &outcomes {
                eprintln!(
                    "required-emit-compile: {}",
                    v1_compiler::cli_run::emit_compile_outcome_summary(outcome)
                );
                if !v1_compiler::cli_run::emit_compile_outcome_passed(outcome) {
                    not_passed += 1;
                    if let v1_compiler::cli_run::EmitCompileOutcome::Measured { baseline, .. } =
                        outcome
                    {
                        for line in
                            v1_compiler::cli_run::cargo_verdict_stderr_tail(baseline).lines()
                        {
                            eprintln!("required-emit-compile: cargo| {line}");
                        }
                    }
                }
            }
            let (report, retention_error) = v1_compiler::cli_run::emit_compile_report(
                &outcomes,
                roots,
                &probe_root,
                "required-emit-compile:",
            );
            for line in report {
                eprintln!("{line}");
            }
            // The report printed this root and the retention file inside it, so it is kept
            // for the reader rather than removed with the value.
            let _ = probe_root.retain();
            if not_passed == 0 && retention_error.is_none() {
                Ok(ExitCode::SUCCESS)
            } else {
                Err(ExitCode::from(1))
            }
        }
        Err(e) => {
            eprintln!("required-emit-compile: roster refused: {e}");
            return Err(ExitCode::from(1));
        }
    }
}

fn native_route(source_roots: &[String]) -> Status {
    let roots = source_roots;
    eprintln!(
            "v2-native-route: emitted-native compiler executes the derived native-lane universe (operator-invoked; not a required lane)"
        );
    // THE LANE ADJUDICATES ITS WHOLE UNIVERSE, so it passes no pattern: the emitted binary
    // adjudicates by `gunbc.native_route_universe` `native_route_default_pattern`, read inside
    // the compiler where it is declared, and this caller holds no spelling of it. A narrower
    // pattern reaches the same runner through `gunbc test <operand>`.
    match v1_compiler::cli_run::run_required_v2_native(roots, None) {
        v1_compiler::cli_run::NativeRouteOutcome::LaneQualificationHeld { .. } => {
            Ok(ExitCode::SUCCESS)
        }
        v1_compiler::cli_run::NativeRouteOutcome::LaneQualificationRefused { summary, .. } => {
            eprintln!("v2-native-route: refused: LaneQualificationRefused — {summary}");
            Err(ExitCode::from(1))
        }
        v1_compiler::cli_run::NativeRouteOutcome::Unreached { cause } => {
            eprintln!("v2-native-route: refused: {cause}");
            Err(ExitCode::from(1))
        }
    }
}

fn v2_emission(source_roots: &[String]) -> Status {
    let roots = source_roots;
    match v1_compiler::cli_run::run_required_v2_emission(roots) {
        Ok(runs) => {
            let mut not_completed = 0usize;
            for run in &runs {
                // ONE SELF-DESCRIBING LINE. The disposition is ON the line, so a run
                // that never reached the compiler cannot be read as a clean emission
                // of nothing by anything that reads one line at a time.
                eprintln!("{}", run.measurement_line("required-v2-emission"));
                match &run.disposition {
                    v1_compiler::cli_run::CompileDisposition::Completed { .. } => {}
                    v1_compiler::cli_run::CompileDisposition::Refused { phase, cause } => {
                        not_completed += 1;
                        eprintln!(
                            "required-v2-emission: EmissionRefused {} phase={phase} cause={cause}",
                            run.subject.receipt()
                        );
                    }
                    v1_compiler::cli_run::CompileDisposition::NotExecuted {
                        earlier_phase,
                        cause,
                    } => {
                        not_completed += 1;
                        eprintln!(
                                "required-v2-emission: EmissionNotExecuted {} earlier_phase={earlier_phase} cause={cause}",
                                run.subject.receipt()
                            );
                    }
                }
            }
            eprintln!(
                "required-v2-emission: entries={} not_completed={}",
                runs.len(),
                not_completed
            );
            if not_completed == 0 {
                Ok(ExitCode::SUCCESS)
            } else {
                Err(ExitCode::from(1))
            }
        }
        // The roster itself being unreadable is reported as itself: no entry ran, so
        // there is no per-entry disposition to render.
        Err(e) => {
            eprintln!("required-v2-emission: EmissionNotExecuted earlier_phase=roster cause={e}");
            Err(ExitCode::from(1))
        }
    }
}

fn emission_scope(regen_receipt_path: &str, source_roots: &[String]) -> Status {
    match v1_compiler::cli_run::run_emission_scope_answer(regen_receipt_path, source_roots) {
        Ok(answer) => {
            eprintln!("regen-emission-scope: {answer:?}");
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            eprintln!("regen-emission-scope: refused: {e}");
            Err(ExitCode::from(1))
        }
    }
}

fn partition_move(regen_receipt_path: &str, source_roots: &[String]) -> Status {
    match v1_compiler::cli_run::run_partition_move_explanation(regen_receipt_path, source_roots) {
        Ok(answer) => {
            eprintln!("regen-partition-move-explanation: {answer:?}");
            Ok(ExitCode::SUCCESS)
        }
        Err(e) => {
            eprintln!("regen-partition-move-explanation: refused: {e}");
            Err(ExitCode::from(1))
        }
    }
}

fn affected_set(source_roots: &[String]) -> Status {
    match v1_compiler::cli_run::run_regen_affected_set(source_roots) {
        Ok(outcome) => {
            eprint!("{}", outcome.rendered);
            if outcome.arm == "EditedSetUnlocatable" {
                Err(ExitCode::from(1))
            } else {
                Ok(ExitCode::SUCCESS)
            }
        }
        Err(e) => {
            eprintln!("regen-affected-set: refused: {e}");
            Err(ExitCode::from(1))
        }
    }
}

fn repair(
    regen_candidate_dir: &str,
    regen_receipt_path: &str,
    source_roots: &[String],
    regen_affected_scope: bool,
    base_mirror_mode: bool,
) -> Status {
    match v1_compiler::cli_run::run_regen_round_cost(
        regen_candidate_dir,
        regen_receipt_path,
        source_roots,
        regen_affected_scope,
        base_mirror_mode,
    ) {
        Ok(outcome) => {
            eprint!("{}", outcome.rendered);
            eprintln!(
                "regen-round-cost: receipt={}",
                outcome.receipt_path.display()
            );
            for failure in &outcome.round_failures {
                eprintln!("regen-round-cost: FAIL {failure}");
            }
            if outcome.round_failures.is_empty() {
                Ok(ExitCode::SUCCESS)
            } else {
                Err(ExitCode::from(1))
            }
        }
        Err(e) => {
            eprintln!("regen-round-cost: refused: {e}");
            Err(ExitCode::from(1))
        }
    }
}

fn check(
    regen_candidate_dir: &str,
    regen_receipt_path: &str,
    source_roots: &[String],
    regen_affected_scope: bool,
    regen_emission_scope_carried: bool,
) -> Status {
    let regen = if regen_emission_scope_carried {
        v1_compiler::cli_run::run_required_regen_carried_scope(
            regen_candidate_dir,
            regen_receipt_path,
        )
    } else if regen_affected_scope {
        v1_compiler::cli_run::run_required_regen_scoped(
            regen_candidate_dir,
            regen_receipt_path,
            source_roots,
        )
    } else {
        v1_compiler::cli_run::run_required_regen(regen_candidate_dir, regen_receipt_path)
    };
    match regen {
        Ok(outcome) => {
            // Both values here ARE measured by this pass, so they print unqualified. Read
            // through accessors rather than by matching the variant: the
            // `required_regen_host` module is private to `cli_run`, so the type is usable here
            // but not nameable. The accessors return Option because the sibling variant does
            // not measure these fields; a `None` on this path would mean the first pass built
            // the wrong variant, so it prints `unmeasured` rather than defaulting to a
            // plausible-looking value.
            let fge = outcome
                .receipt
                .first_generation_equal()
                .map(|v| v.to_string())
                .unwrap_or_else(|| "unmeasured".to_string());
            let candidate = outcome
                .receipt
                .candidate_artifact()
                .unwrap_or("unmeasured")
                .to_string();
            eprintln!("required-regen: first_generation_equal={fge} candidate={candidate}");
            for failure in &outcome.failures {
                eprintln!("required-regen: FAIL {failure}");
            }
            if outcome.failures.is_empty() {
                Ok(ExitCode::SUCCESS)
            } else {
                Err(ExitCode::from(1))
            }
        }
        Err(e) => {
            eprintln!("required-regen: refused: {e}");
            Err(ExitCode::from(1))
        }
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;

    #[test]
    fn conflicting_heal_modes_refuse_before_touching_the_tree() {
        assert_eq!(
            heal(true, true, false, false, Vec::new()),
            Err(ExitCode::from(2))
        );
        assert_eq!(
            heal(false, false, false, true, Vec::new()),
            Err(ExitCode::from(2))
        );
    }

    fn repo_root_from_manifest() -> PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../../..")
            .canonicalize()
            .expect("repo root from CARGO_MANIFEST_DIR")
    }

    fn dag_source_from_repo(rel: &str) -> String {
        let path = repo_root_from_manifest().join(rel);
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("read {}: {e}", path.display()))
    }

    fn dag_record_string_field(source: &str, data_name: &str, field: &str) -> String {
        let marker = format!("data {data_name}:");
        let start = source
            .find(&marker)
            .unwrap_or_else(|| panic!("data row {data_name} not found in authority source"));
        let slice = &source[start..];
        let field_marker = format!("{field}: \"");
        let fstart = slice
            .find(&field_marker)
            .unwrap_or_else(|| panic!("field {field} not found on data row {data_name}"))
            + field_marker.len();
        let rest = &slice[fstart..];
        let end = rest
            .find('"')
            .expect("unterminated string field in authority source");
        rest[..end].to_string()
    }

    // Test-only mirror of gunbc.ci.ci_materialization obligation subject rows. Production
    // parses transported obligations from WalkPlan.finalization; this module is the
    // checkable drift receipt (review 48261 / 48570).
    const TEST_COMPILE_ANCHOR_OBLIGATION_ENTRY: &str =
        "dag/gunbc/instruments/floor_effect_gate_witness.dag";
    const TEST_COMPILE_ANCHOR_OBLIGATION_FUNCTION: &str = "dag_compile_clean_gate_passes";
    const TEST_NATIVE_BUNDLE_OBLIGATION_ENTRY: &str =
        "src/v2/test/claim/execution/native_selected_witness_bundle_production.dag";
    const TEST_NATIVE_BUNDLE_OBLIGATION_FUNCTION: &str = "native_selected_logic_production_spec";

    /// Test-only obligation-subject literals must track gunbc.ci.ci_materialization authority rows.
    #[test]
    fn floor_resolve_obligation_seed_constants_match_dag_authority() {
        let ci_materialization = dag_source_from_repo("dag/gunbc/ci/ci_materialization.dag");
        assert_eq!(
            dag_record_string_field(
                &ci_materialization,
                "compile_anchor_obligation_subject",
                "entry"
            ),
            TEST_COMPILE_ANCHOR_OBLIGATION_ENTRY,
        );
        assert_eq!(
            dag_record_string_field(
                &ci_materialization,
                "compile_anchor_obligation_subject",
                "function"
            ),
            TEST_COMPILE_ANCHOR_OBLIGATION_FUNCTION,
        );
        assert_eq!(
            dag_record_string_field(
                &ci_materialization,
                "native_bundle_obligation_subject",
                "entry"
            ),
            TEST_NATIVE_BUNDLE_OBLIGATION_ENTRY,
        );
        assert_eq!(
            dag_record_string_field(
                &ci_materialization,
                "native_bundle_obligation_subject",
                "function"
            ),
            TEST_NATIVE_BUNDLE_OBLIGATION_FUNCTION,
        );
    }

    // --- floor-finalization DISPOSITION visibility (the fix this PR ships) -----------
    //
    // Three previously-silent cases, each with its own discriminating control so the
    // three cannot collapse back into one indistinguishable "nothing printed" bucket:
    //   A — finalization absent by construction (scoped floor worker)
    //   B — finalization absent incidentally (walk never reached the call)
    //   C — finalization HELD on an otherwise-failed floor (verdict must not vanish)

    // ENROLLMENT MAY ONLY HOLD A CLAIM THAT WAS DECIDED. Found on gunbc#8642 by the side
    // thread: the first version of `from_outcome` matched `_ if enrolled => KnownRed` above
    // every failing arm, so an enrolled row that was INTERRUPTED at a budget, or whose host
    // tool could not be resolved, printed KNOWN-RED — owned semantic debt, for two states that
    // carry no semantic verdict at all.
    //
    // RED: restoring the blanket `_ if enrolled` arm turns the two interruption cases into
    // KnownRed and fails this test. The `Fail` case is the positive control — without it, a
    // `from_outcome` that never returned KnownRed at all would also pass.
    #[test]
    fn enrollment_holds_only_semantic_failures_not_undecided_claims() {
        use v1_compiler::cli_run::{BudgetKind, CiWitnessVerdict, ClaimOutcome};

        let interrupted = ClaimOutcome::BudgetInterrupted {
            elapsed_at_least_ms: 5_000,
            budget_ms: 5_000,
            kind: BudgetKind::Cpu,
        };
        let missing_tool = ClaimOutcome::HostToolUnresolved {
            name: "git".to_string(),
            probed: vec!["/usr/bin/git".to_string()],
        };

        assert_eq!(
            CiWitnessVerdict::from_outcome(&ClaimOutcome::Fail, true),
            CiWitnessVerdict::KnownRed,
            "positive control: an enrolled SEMANTIC failure is the one thing enrollment holds"
        );
        assert_eq!(
            CiWitnessVerdict::from_outcome(&interrupted, true),
            CiWitnessVerdict::BudgetRefused,
            "an interruption is a lower bound on cost, not a verdict enrollment can hold"
        );
        assert_eq!(
            CiWitnessVerdict::from_outcome(&missing_tool, true),
            CiWitnessVerdict::HostToolUnresolved,
            "an unresolved host tool is an infra gap, not owned semantic debt"
        );
        assert_eq!(
            CiWitnessVerdict::from_outcome(&interrupted, false),
            CiWitnessVerdict::from_outcome(&interrupted, true),
            "enrollment must not change the token for an undecided claim, either direction"
        );
        assert_eq!(
            CiWitnessVerdict::from_outcome(&ClaimOutcome::Pass, true),
            CiWitnessVerdict::Passed,
            "an enrolled row that passes still prints PASSED; the roster staleness is the \
             ledger's to report, not a token the console invents"
        );
    }

    // --- build-artifact verification teeth (gunbc.design_argument::fail_closed fail-open guard) ---

    fn write_exec(dir: &std::path::Path, name: &str, bytes: &[u8]) -> String {
        use std::os::unix::fs::PermissionsExt;
        let p = dir.join(name);
        std::fs::write(&p, bytes).expect("write artifact");
        let mut perms = std::fs::metadata(&p).unwrap().permissions();
        perms.set_mode(0o755);
        std::fs::set_permissions(&p, perms).expect("chmod");
        p.to_string_lossy().into_owned()
    }

    #[test]
    fn verify_build_artifacts_accepts_nonempty_executables() {
        let dir = std::env::temp_dir().join(format!("cev-ok-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = write_exec(&dir, "claim_executor", b"\x7fELF-not-really-but-nonempty");
        let b = write_exec(&dir, "gunbc", b"binary");
        let r = verify_build_artifacts(&[a, b]);
        std::fs::remove_dir_all(&dir).ok();
        assert!(
            matches!(r, Ok(c) if c == ExitCode::SUCCESS),
            "real bins pass"
        );
    }

    #[test]
    fn verify_build_artifacts_reds_on_zero_byte() {
        let dir = std::env::temp_dir().join(format!("cev-zero-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let a = write_exec(&dir, "claim_executor", b"ok");
        let b = write_exec(&dir, "gunbc", b""); // sccache served a truncated/empty cached artifact
        let r = verify_build_artifacts(&[a, b]);
        std::fs::remove_dir_all(&dir).ok();
        assert!(
            matches!(r, Err(c) if c == ExitCode::from(1)),
            "zero-byte artifact fails closed"
        );
    }

    #[test]
    fn verify_build_artifacts_reds_on_missing() {
        let missing = std::env::temp_dir()
            .join(format!("cev-missing-{}/gunbc", std::process::id()))
            .to_string_lossy()
            .into_owned();
        let r = verify_build_artifacts(&[missing]);
        assert!(
            matches!(r, Err(c) if c == ExitCode::from(1)),
            "absent artifact fails closed"
        );
    }

    #[test]
    fn verify_build_artifacts_reds_on_empty_arglist() {
        let r = verify_build_artifacts(&[]);
        assert!(
            matches!(r, Err(c) if c == ExitCode::from(2)),
            "no declared artifacts is a usage error, fail closed"
        );
    }

    // ---- walk-attempt identity ----
    //
    // The refusals below are the point of the feature, so each is asserted as a REFUSAL,
    // not merely as "not equal to the good value". The positive controls exist so the
    // negatives are discriminating: a `compose_walk_attempt_id` that refused everything
    // would pass every Err assertion and fail these.
}
