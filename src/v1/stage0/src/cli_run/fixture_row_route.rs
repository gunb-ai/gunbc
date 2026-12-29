//! THE FIXTURE-ROW CLAIM ROUTE (gunbc.plans.interpreter_back_doors, layer 1:
//! emit-check-fixtures-are-compiled-by-the-test-runner; disposition D2 of
//! gunbc.design_ruling::interpreter_back_doors_dispositions_2026_12_03).
//!
//! WHAT A CLAIM BECAME. A family of claims used to call one host builtin --
//! `f(source, path, includes, excludes) -> Bool` -- declared in `gunbc.compile_diagnostic_census`.
//! That declaration's body was a self-call the INTERPRETER answered from Rust: its `free_call.*` arm
//! ran the seed compiler synchronously and returned a Bool. The `.dag` text therefore named a host function as the claim's subject -- a call the
//! program could neither see nor refuse -- and the plan's ruling
//! `gunbc.design_ruling::a_function_has_a_body_or_a_native_segment_never_both` forbids that shape.
//!
//! WHAT IT IS NOW. One claim is one `test data <name>: CompileFixtureRow` declaration
//! (`gunbc.instruments.multi_module_compile_fixture`): the fixture's source, where its bytes enter
//! the compile, and what the compile is expected to decide -- accepted text, or a set of LOCATED
//! refusals. Discovery already enrolls a `test`-marked declaration whatever its form, so the row
//! reaches this route under the same `<module>::<name>` identity the `test fn` carried, and the
//! comparison above is by claim identity, unchanged.
//!
//! WHO COMPILES. THE RUNNER. This module is the only caller of
//! [`emit_host::compile_fixture_check_readout`]; `.dag` names no compile any more, and the deleted
//! builtin had an interpreter arm and a generated dispatch entry precisely because the program was
//! the one asking. The compile runs inside the claim's measured evaluation, so the cost is billed
//! to the claim that caused it -- which it was not before, when the whole compile sat inside one
//! opaque host call the budget poll could not see (gunbc.plans.interpreter_back_doors section 2, layer 0's
//! known cost; the measurement is in `cli_run/emit_host.rs`'s header).
//!
//! WHAT A FIXTURE THE RUNNER CANNOT COMPILE IS. A TYPED REFUSAL, and never a held claim:
//! `ClaimOutcome::FixtureCheckRefused`. A row states only what the compile must decide; there is no
//! authorable arm meaning "the runner could not compile this", because a fixture nobody compiled
//! would then read green -- which is exactly the red control of this work item. The arms below are
//! the runner's own failures: an unsupported manifest shape, an unreadable fixture file, a malformed
//! row, and the fixture compile's harness refusals.

use super::*;
use crate::gunbc_instruments_multi_module_compile_fixture::{
    self as fixture, CensusCmp, CensusMeasure, CensusPairRelation, CensusPredicate, CensusSample,
    CompileExpectation, CompileFixtureCheck, CompileFixtureRow, ExpectedBlockingDiagnostic,
    ExpectedCensusRow, FixtureAcquisition, RunnerFixtureBody, RunnerFixtureManifest,
    RunnerFixtureModule,
};
use crate::v1_interpreter::{InterpContext, Value};

fn check_expectation(check: &CompileFixtureCheck) -> &CompileExpectation {
    &check.expectation
}

fn decode_fixture_row(ctx: &InterpContext, value: &Value) -> Result<CompileFixtureRow, String> {
    let wire = super::value_to_wire_json(value, ctx)
        .map_err(|cause| format!("the row could not be encoded to wire JSON: {}", cause))?;
    if let Some(place) = wire_departure(ctx, value, &wire, "row") {
        return Err(format!(
            "`{place}` does not reach the wire as the row writes it, so the decoder would read another value in its place"
        ));
    }
    let row = serde_json::from_value::<CompileFixtureRow>(wire).map_err(|cause| {
        format!("the row does not match CompileFixtureRow as the .dag declares it: {cause}")
    })?;
    match fixture::fixture_checks_refusal(row.checks.clone()) {
        Some(detail) => Err(detail),
        None => Ok(row),
    }
}

fn wire_departure(
    ctx: &InterpContext,
    value: &Value,
    wire: &serde_json::Value,
    place: &str,
) -> Option<String> {
    crate::v1_interpreter::value_depth_guarded(|| {
        let in_fields =
            |fields: &[(_, Value)], sent: &serde_json::Map<String, serde_json::Value>| {
                fields.iter().find_map(|(name, item)| {
                    let name = ctx.resolve(*name);
                    let at = format!("{place}.{name}");
                    match sent.get(&name) {
                        Some(sent) => wire_departure(ctx, item, sent, &at),
                        None => Some(at),
                    }
                })
            };
        match (value, wire) {
            (Value::Str(text), serde_json::Value::String(sent)) if **text == **sent => None,
            (Value::Int(number), serde_json::Value::Number(sent))
                if sent.as_i64() == Some(*number) =>
            {
                None
            }
            (Value::Bool(flag), serde_json::Value::Bool(sent)) if flag == sent => None,
            (Value::List(items), serde_json::Value::Array(sent)) if items.len() == sent.len() => {
                items
                    .iter()
                    .zip(sent)
                    .enumerate()
                    .find_map(|(index, (item, sent))| {
                        wire_departure(ctx, item, sent, &format!("{place}[{index}]"))
                    })
            }
            (Value::Record { fields, .. }, serde_json::Value::Object(sent))
                if fields.len() == sent.len() && !sent.contains_key("_variant") =>
            {
                in_fields(fields, sent)
            }
            (
                Value::Variant {
                    variant_name,
                    fields,
                    ..
                },
                serde_json::Value::Object(sent),
            ) if fields.len() + 1 == sent.len()
                && sent.get("_variant").and_then(|tag| tag.as_str())
                    == Some(ctx.resolve(*variant_name).as_str()) =>
            {
                in_fields(fields, sent)
            }
            _ => Some(place.to_string()),
        }
    })
}

/// THE ONE ARM NAME THIS ROUTE RECOGNIZES. A `test data` declaration of this coproduct is a
/// fixture row and the route owns its verdict; any other value is left to the ordinary
/// claim path untouched. The check is on the evaluated value's OWN type name, so a claim that
/// returns such a row from a function is routed the same way as a data declaration of it: the row
/// is the subject either way.
const COMPILE_FIXTURE_ROW_TYPE: &str = "CompileFixtureRow";

/// Whether this evaluated claim value is a runner-compiled fixture row.
pub(crate) fn is_compile_fixture_row(ctx: &InterpContext, value: &Value) -> bool {
    match value {
        Value::Record { type_name, .. } => ctx.sym_eq(*type_name, COMPILE_FIXTURE_ROW_TYPE),
        _ => false,
    }
}

/// THE VERDICT FOR ONE FIXTURE-ROW CLAIM. Every check must hold; the first failure names itself, so
/// a claim with several checks says which one did not hold rather than only that one did not.
///
/// A refusal is located in the reason the way the claim route's schema asks for: the arm says which
/// class of thing stopped the runner, the detail says where.
pub(crate) fn run_fixture_row_claim(
    ctx: &InterpContext,
    function: &str,
    value: &Value,
) -> ClaimOutcome {
    // THE UNWIND BOUNDARY COVERS THE FIXTURE COMPILE (mgr/operator review of #17579, defect 3).
    //
    // Before this route existed the whole compile sat inside the deleted builtin, which the
    // EVALUATOR called -- so it ran inside `cli_run/claim_execution.rs::run_claim_evaluation`, the
    // seam that turns a host unwind into `ClaimOutcome::Panicked`. Moving the compile out of the
    // program and into the runner moved it out of that catch as well: the row arm of `run_claim`
    // runs AFTER that catch has returned, and there is no catch above `run_claims`, so a panic in
    // the compiler under test unwound out of the whole run -- exit 101, no verdict line for the
    // identity, and nothing downstream of it (terminal ledger, expected-red roster join,
    // disposition TSV) written at all. A row route that reports what the compiler decided must not
    // be able to lose the compiler's own failure, or the run's own record of it.
    //
    // WHAT THIS BOUNDARY SECURES, exactly. (a) CLASSIFICATION: the payload goes to
    // [`super::classify_claim_panic`], the runner's own classifier, so `Panicked` keeps ONE producer
    // -- what the boundary note in `claim_execution.rs` forbids is a site inventing its own
    // could-not-run verdict, and extending the existing classification over work the runner took on
    // is the other side of that rule. (b) A RECEIPT: the identity gets the runner's own
    // `ClaimOutcome::Panicked` and its measured verdict line, instead of the run ending without one.
    // (c) THE PANICKING ROW STOPS: the catch wraps the whole of `run_row_checks`, so no later check
    // of that row is reported as if its compile had happened. It does NOT stop the outer fold --
    // `run_claims` takes the verdict for this identity and continues with the remaining claims, the
    // same as for any other non-verdict outcome. (The census sibling catches its own nested compile
    // and answers `CompileDiagnosticCensus::NotRunnable` -- it is not producing a claim verdict, so
    // it has no reason to touch this classifier.)
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_row_checks(ctx, function, value)
    })) {
        Ok(outcome) => outcome,
        Err(payload) => {
            let (payload, payload_kind) = super::classify_claim_panic(payload);
            ClaimOutcome::Panicked {
                payload,
                payload_kind,
            }
        }
    }
}

/// THE ROW'S CHECKS, RUN. Split out only so the catch above sits around the whole of it: the row is
/// read, every check is compiled with the compiler under test, and the first failure answers.
fn run_row_checks(ctx: &InterpContext, function: &str, value: &Value) -> ClaimOutcome {
    let checks = match decode_fixture_row(ctx, value) {
        Ok(row) => row.checks,
        Err(detail) => {
            return ClaimOutcome::FixtureCheckRefused {
                cause: FixtureCheckRefusal::RowMalformed {
                    decl: function.to_string(),
                    detail,
                },
            }
        }
    };
    // FIX 5 (conjunction ranking): the deleted builtin's `census_verdict_all` ranked a definite
    // disagreement (a census that answered and did not match) ABOVE an unrunnable/unobserved file. The
    // old loop here returned on the FIRST non-held check, so a refusal that came before a disagreement
    // turned a DID-NOT-HOLD claim into UNOBSERVED. Collect every check (stop only once a disagreement is
    // seen -- nothing outranks it) and let a PURE rank decide, so the ranking is unit-testable without
    // the compiler. FIX 6 (no duplicate compiles): a claim may state several predicates over the SAME
    // source; each DISTINCT operand source is folded EXACTLY ONCE into `observations` below, and every
    // predicate reads its operand by SLOT -- reuse is a structural fact (the same slot), not a keyed
    // memo that re-derives a fold from a key. See `CheckPlan` for the doctrine: a census is a function
    // of the source AND the live corpus files it imports, so gunbc.census_memo_seed_growth deleted the
    // lifetime memo precisely because its key omitted the corpus content digest its guard no longer held.
    let mut operands: Vec<FixtureOperand> = Vec::new();
    let plans: Vec<CheckPlan> = checks
        .iter()
        .map(|check| plan_check(check, &mut operands))
        .collect();
    // THE FOLD BRANCHES ON THE OPERAND KIND, but both branches drive the SAME compile the deleted
    // seed calls drove. A single source runs the measure-armed census fold
    // (`emit_host::compile_dag_diagnostic_census`); a caller-authored multi-module manifest runs the
    // tested host realization (`emit_host::compile_dag_multi_module_fixture`) and projects its
    // diagnostic set into the SAME `CompileDiagnosticCensus` a single-source fold yields -- both arms
    // of that outcome already carry `Vec<CompileDiagnosticCensusRow>`, so the census comparison reads
    // one representation, and an instrument refusal (ragged/empty/dup-path manifest) becomes the typed
    // `NotRunnable`, never a histogram read as clean. Reusing the host realization is required: a
    // second multi-module compile would be the fork (the layer-1 refusal named this item as its owner).
    let observations: Vec<Observation> = operands.iter().map(observe).collect();
    let mut verdicts: Vec<CheckVerdict> = Vec::with_capacity(checks.len());
    for (index, check) in checks.iter().enumerate() {
        let verdict = run_check(check, &plans[index], &observations);
        let disagreement = matches!(verdict, CheckVerdict::DidNotHold { .. });
        verdicts.push(verdict);
        if disagreement {
            break;
        }
    }
    for (index, verdict) in verdicts.iter().enumerate() {
        match verdict {
            CheckVerdict::Held { detail } => {
                if !detail.is_empty() {
                    eprintln!("[fixture-row] claim={function} check={index} verdict=held {detail}");
                }
            }
            CheckVerdict::DidNotHold { detail } => {
                // THE MISMATCH, PRINTED. A DID-NOT-HOLD line at this seam carries no payload --
                // `ClaimOutcome::Fail` is a Bool's verdict and the route's schema puts free text in
                // `detail`, which it has no arm for -- so the one fact that makes a fixture row
                // debuggable (WHAT the compile decided against what the row stated) is printed on
                // its own line beside the claim identity, the way `[floor-shared-fill]` prints the
                // cost a fold cannot carry. This is also where an author reads the observed blocking
                // set to write a refusal expectation from, rather than guessing a diagnostic class.
                eprintln!(
                    "[fixture-row] claim={function} check={index} verdict=did-not-hold {detail}"
                );
            }
            CheckVerdict::Refused(cause) => {
                eprintln!(
                    "[fixture-row] claim={function} check={index} verdict=refused cause={} {}",
                    cause.token(),
                    cause
                );
            }
        }
    }
    match rank_fixture_check_verdicts(&verdicts) {
        RankedChecks::Pass => ClaimOutcome::Pass,
        RankedChecks::Disagreed => ClaimOutcome::Fail,
        RankedChecks::Unobserved { cause } => ClaimOutcome::FixtureCheckRefused { cause },
    }
}

/// THE CONJUNCTION over a row's checks, PURE. A `DidNotHold` (a definite disagreement) outranks a
/// `Refused` (the runner having no answer) because a refusal is UNOBSERVED, not a disagreement: the old
/// census fold ranked a disagreement above an unrunnable file, and a refusal seen before a disagreement
/// must not mask it. With no disagreement, the FIRST refusal is reported as unobserved; with neither,
/// the row holds. Kept pure so the ranking is guarded without driving a real compile.
#[derive(Debug)]
enum RankedChecks {
    Pass,
    Disagreed,
    Unobserved { cause: FixtureCheckRefusal },
}

fn rank_fixture_check_verdicts(verdicts: &[CheckVerdict]) -> RankedChecks {
    let mut first_refused: Option<FixtureCheckRefusal> = None;
    for verdict in verdicts {
        match verdict {
            CheckVerdict::Held { .. } => {}
            CheckVerdict::DidNotHold { .. } => return RankedChecks::Disagreed,
            CheckVerdict::Refused(cause) => {
                if first_refused.is_none() {
                    first_refused = Some(cause.clone());
                }
            }
        }
    }
    match first_refused {
        Some(cause) => RankedChecks::Unobserved { cause },
        None => RankedChecks::Pass,
    }
}

/// WHAT ONE CHECK DECIDED. Three states, because the two ways a check does not hold are different
/// facts with different remedies: `DidNotHold` is the compile answering and the row being wrong
/// about it (fix the row, or the emitter); `Refused` is the runner having no answer at all (fix the
/// harness, the fixture file, or the row's shape).
#[derive(Clone, Debug)]
enum CheckVerdict {
    /// A held check, plus the one line that says WHAT it was held against. Empty for an emitted-text
    /// check, whose subject is the emitted file and whose held state needs no witness line; filled
    /// for the two refusal arms, because the located expectation is WRITTEN FROM the observed set and
    /// an author has to be able to read it off a run rather than guess a diagnostic class.
    Held {
        detail: String,
    },
    DidNotHold {
        detail: String,
    },
    Refused(FixtureCheckRefusal),
}

/// ONE CHECK: read the fixture's bytes, compile, compare. `Ok(false)` is a claim that reached its
/// subject and did not hold; `Err` is the runner's own refusal, which is never a verdict about the
/// subject.
/// What the route will DO for one check, decided ONCE per claim so the census fold runs exactly once
/// per DISTINCT operand source. A census check names its operand by a SLOT into the claim-local
/// `observations`; reuse across predicates that read the same source is then a structural fact (the
/// same slot), not a lookup that would re-derive a fold from a key. This is the FIX 6 (no duplicate
/// compiles) shape and the doctrine of gunbc.census_memo_seed_growth: a census is a function of the
/// source AND the live corpus files it imports, so a memo keyed on source text ALONE across a lifetime
/// is unsound without the corpus content digest the deleted memo's guard no longer held. A per-claim
/// acquire-once (one fold per distinct operand, held as an immutable observation the claim reads)
/// replaces it: two predicates with byte-identical operands share ONE acquired observation, two
/// operands that differ in bytes get independent observations even under the same module name, and a
/// `NotRunnable` observation is never read as an empty census by any predicate that shares it.
#[derive(Debug)]
enum CheckPlan {
    /// The harness refused the check (malformed manifest, wrong entry path, or an unreadable fixture
    /// file) before any compile ran.
    Refused { refusal: FixtureCheckRefusal },
    /// Census arm: the blocking histogram is `observations[slot]`, acquired once for this operand.
    Census { slot: usize },
    /// Positive emission-control arm: the hermetic host fold's completed/emitted/module facts are
    /// `observations[slot].emission`, acquired by the SAME fold the census reads. Only ever planned for
    /// a `Manifest` (hermetic) operand.
    CompletedEmission { slot: usize },
    /// Module-count arm: the hermetic host fold's `module_count` (`observations[slot].emission`) is
    /// compared with the row's `k` by `cmp`. Planned only for a `Manifest` (hermetic) operand; a
    /// byte-identical manifest shares its acquired observation with a `CompletedEmission` slot.
    ModuleCount { slot: usize },
    /// Census-pair arm: both histograms are `observations[slot_a]` and `observations[slot_b]`; if the
    /// two operands are byte-identical they are the SAME slot -- one acquired observation, deliberately
    /// shared (an operand is its bytes, not its textual position).
    CensusPair { slot_a: usize, slot_b: usize },
    /// Text/refusal arm: the readout compiles these fixture bytes itself (the layer-1 readout is not
    /// the census fold and is not memoized).
    Readout { source: String },
    /// HERMETIC TEXT arm: the `(path, content)` list is `observations[slot].emission.emitted`, the
    /// SAME host outcome the census and positive control read — the fold rendered every module, so no
    /// second compile. Planned only for a `Manifest` operand whose text names a path the fold emitted.
    ReadoutHermetic { slot: usize },
    /// PROJECTION arm: the resolved-registry signatures are `observations[slot].emission
    /// .resolved_rust_functions`, read from the SAME hermetic host outcome. Planned only for a
    /// `Manifest` operand; the measure-armed fold builds no projection.
    Projection { slot: usize },
}

/// Intern a census operand by its exact bytes: byte-identical operands get the same slot (one fold),
/// differing bytes get different slots (independent folds). Grouping is by content, so a pair whose two
/// sides are the same source reads ONE observation for both. A single source keys on its bytes; a
/// multi-module manifest keys on a canonical serialization of (entry, [(path, content)]) so two
/// byte-identical manifests share ONE acquired fold (acquisition-once holds across the module list,
/// not just a lone source).
enum FixtureOperand {
    Single {
        source: String,
    },
    Manifest {
        paths: Vec<String>,
        contents: Vec<String>,
        entry: String,
    },
}

fn intern_single(operands: &mut Vec<FixtureOperand>, bytes: &str) -> usize {
    if let Some(index) = operands.iter().position(|existing| match existing {
        FixtureOperand::Single { source } => source == bytes,
        FixtureOperand::Manifest { .. } => false,
    }) {
        return index;
    }
    operands.push(FixtureOperand::Single {
        source: bytes.to_string(),
    });
    operands.len() - 1
}

/// Intern a manifest operand by STRUCTURAL EQUALITY over its `entry` and its ORDERED
/// `[(path, content)]` pairs. There is deliberately no serialization, no hash and no new identity
/// scheme: fixture contents may legitimately carry ANY bytes (malformed programs are exactly what a
/// fixture is for), so any delimiter-based key is non-injective and would let two distinct manifests
/// share one acquired fold. Vec equality is content-exact and ORDER-SENSITIVE, so two manifests that
/// differ in entry, in any path, in any content, or in the ORDER of their modules get separate operands
/// (separate folds) — which is what acquisition-once requires: identical inputs only. Order is not
/// claimed immaterial to the host compile, so it is part of the subject.
fn intern_manifest(
    operands: &mut Vec<FixtureOperand>,
    paths: &[String],
    contents: &[String],
    entry: &str,
) -> usize {
    if let Some(index) = operands.iter().position(|existing| match existing {
        FixtureOperand::Manifest {
            paths: p,
            contents: c,
            entry: e,
        } => p == paths && c == contents && e == entry,
        FixtureOperand::Single { .. } => false,
    }) {
        return index;
    }
    operands.push(FixtureOperand::Manifest {
        paths: paths.to_vec(),
        contents: contents.to_vec(),
        entry: entry.to_string(),
    });
    operands.len() - 1
}

/// THE FOLD, one function so the runner and its unit controls share the exact projection. A single
/// source runs the measure-armed census fold (`emit_host::compile_dag_diagnostic_census`); a
/// caller-authored multi-module manifest runs the tested host realization
/// (`emit_host::compile_dag_multi_module_fixture`) and projects its diagnostic set into the SAME
/// `CompileDiagnosticCensus` a single-source fold yields -- both arms of that outcome already carry
/// `Vec<CompileDiagnosticCensusRow>`, so the census comparison reads one representation, and an
/// instrument refusal (ragged/empty/duplicate-path/missing-entry manifest) becomes the typed
/// `NotRunnable`, never a histogram read as clean. Reusing the host realization is required: a second
/// multi-module compile would be the fork (the layer-1 refusal named this item as its owner). Note the
/// two folds SHARE A REPRESENTATION, NOT SEMANTICS: the host fold is hermetic and renders every module,
/// while the single-source census is measure-armed and renders nothing — a verdict must never be assumed
/// to transfer between them.
/// THE EMISSION FACTS the hermetic host fold reports on a completed compile, retained from the SAME
/// host outcome the census is read from (never a second compile). The original arity/omission/collision
/// positive controls required these on top of "zero diagnostics"; the multi-module census arm had been
/// projecting `CompileCompleted` down to its diagnostic set and discarding them, so a port that kept
/// only the diagnostics could green on a compile that emitted nothing or produced no module.
/// `source_digest`/`compiler_digest` are NOT here: they are plain `String` in the host outcome
/// (`MultiModuleCompileFixtureOutcome` in `cli_run.rs`), and their nonemptiness is guaranteed by their
/// PRODUCERS, not a field type — `source_digest` is `multi_module_fixture_source_digest`
/// (`atom_identity_hash`/`hash_combine`) and `compiler_digest` is `transform_content_digest`
/// (`bytes_identity_hash`), each a fixed-width hex, so a completed arm exists only over digests the
/// producer already made nonempty; re-checking a value the producer guarantees is a decoy.
#[derive(Clone, Debug)]
struct EmissionFacts {
    /// The host reported `CompileCompleted` (as opposed to `CompileRefused`).
    completed: bool,
    /// The number of modules the host fold reported.
    module_count: i64,
    /// How many files the host fold emitted.
    emitted_files: usize,
    /// The emitted files as `(path, content)` pairs, in emit order — the SAME bytes the fold rendered
    /// (`result.files`), retained so a hermetic text check reads them from THIS outcome (no second
    /// compile). Empty for a refused compile (it emitted nothing).
    emitted: Vec<(String, String)>,
    /// The resolved-registry projection the fold built BEFORE emit, for the structured projection
    /// check (ordered parameter names are inexpressible as emitted text). Empty for a refused compile.
    resolved_rust_functions: Vec<super::ResolvedRustFnSignature>,
}

/// ONE OPERAND'S ACQUIRED OBSERVATION: the census (the representation both folds share) plus, for a
/// hermetic manifest only, the emission facts the host fold reported alongside it. `emission` is
/// `None` for a measure-armed single source, which renders nothing and therefore has no emission to
/// report — a positive-control check over such an operand is refused by name, never read as zero.
#[derive(Clone, Debug)]
struct Observation {
    census: super::CompileDiagnosticCensus,
    emission: Option<EmissionFacts>,
}

/// THE FOLD, ONE COMPILE PER DISTINCT OPERAND. Both branches drive the SAME compile the deleted seed
/// calls drove: a single source runs the measure-armed census fold
/// (`emit_host::compile_dag_diagnostic_census`); a caller-authored hermetic manifest runs the tested
/// host realization (`emit_host::compile_dag_multi_module_fixture`). The host fold's
/// `CompileCompleted`/`CompileRefused` arms carry BOTH the diagnostic vector (projected into the SAME
/// `CompileDiagnosticCensus` a single-source fold yields, so the census comparison reads one
/// representation) AND the emission facts, which are retained here rather than discarded — the census
/// and the positive control read ONE compile, never two. An instrument refusal
/// (ragged/empty/duplicate-path/missing-entry manifest) becomes the typed `NotRunnable` with no
/// emission, never a histogram read as clean. Reusing the host realization is required: a second
/// multi-module compile would be the fork (the layer-1 refusal named this item as its owner). The two
/// folds SHARE A REPRESENTATION, NOT SEMANTICS: the host fold is hermetic and renders every module,
/// while the single-source census is measure-armed and renders nothing — a verdict must never be
/// assumed to transfer between them, which is why acquisition (not module count) picks the fold.
fn observe(operand: &FixtureOperand) -> Observation {
    match operand {
        FixtureOperand::Single { source } => Observation {
            census: super::emit_host::compile_dag_diagnostic_census(source),
            emission: None,
        },
        FixtureOperand::Manifest {
            paths,
            contents,
            entry,
        } => match super::emit_host::compile_dag_multi_module_fixture(paths, contents, entry) {
            super::MultiModuleCompileFixtureOutcome::CompileCompleted {
                module_count,
                emitted_files,
                emitted_file_contents,
                resolved_rust_functions,
                diagnostics,
                ..
            } => Observation {
                census: super::CompileDiagnosticCensus::Observed(diagnostics),
                emission: Some(EmissionFacts {
                    completed: true,
                    module_count,
                    emitted_files: emitted_files.len(),
                    emitted: emitted_file_contents,
                    resolved_rust_functions,
                }),
            },
            super::MultiModuleCompileFixtureOutcome::CompileRefused {
                module_count,
                diagnostics,
                ..
            } => Observation {
                census: super::CompileDiagnosticCensus::Observed(diagnostics),
                emission: Some(EmissionFacts {
                    completed: false,
                    module_count,
                    emitted_files: 0,
                    emitted: Vec::new(),
                    resolved_rust_functions: Vec::new(),
                }),
            },
            super::MultiModuleCompileFixtureOutcome::InstrumentRefused { cause } => Observation {
                census: super::CompileDiagnosticCensus::NotRunnable(format!(
                    "compile_dag_multi_module_fixture: {cause}"
                )),
                emission: None,
            },
        },
    }
}

#[cfg(test)]
/// THE CENSUS PROJECTION, kept so the unit controls and the readout share the exact diagnostic
/// projection the runner uses. It folds through the same `observe`; the emission facts it drops are
/// read by the positive-control arm via `observe` directly, never from here.
fn fold_operand(operand: &FixtureOperand) -> super::CompileDiagnosticCensus {
    observe(operand).census
}

/// Decide one check's plan: validate it, read its fixture bytes, and register its census operand(s)
/// so each distinct operand is folded exactly once by the caller. A harness refusal is recorded in the
/// plan (never a compile); a readout carries its own source.
fn plan_check(check: &CompileFixtureCheck, operands: &mut Vec<FixtureOperand>) -> CheckPlan {
    // AN EMPTY MANIFEST NAMES NO SUBJECT. Refuse it before any `modules[0]` access (which would panic)
    // and before the multi-module branch (whose guard is `len > 1`, so an empty list fell through it).
    // This is the same typed refusal the wider-than-single case carries, with `module_count: 0` — no
    // new variant; the runner says plainly it got no subject rather than compiling nothing and reporting
    // a verdict.
    if check.fixture.modules.is_empty() {
        return CheckPlan::Refused {
            refusal: FixtureCheckRefusal::ManifestNotSingleModule { module_count: 0 },
        };
    }
    // THE MANIFEST KIND, DECIDED BY THE DECLARED ACQUISITION CONTRACT — never by module count.
    // A hermetic manifest (however many modules) runs the tested host realization, which renders every
    // module and can therefore evidence both the blocking census AND emission; its realized arms are the
    // census and the completed-emission control, and the readout/pair arms — which need a render
    // selection or emitted-file contents the single path owns — refuse by name so a partial compile is
    // never a decision about the wider subject. A measure-armed single source runs the render-nothing
    // census fold, exactly the layer-1 path its 810 census claims were written against. A one-module
    // manifest reaches its fold through its CONSTRUCTOR, which is the whole point: routing by count would
    // send a one-module hermetic fixture to the render-nothing fold and silently drop its emission
    // controls (#17713 review), and would arm the measure bracket for a hermetic subject that never had it.
    match check.fixture.acquisition {
        FixtureAcquisition::HermeticRenderedManifest => {
            let mut paths = Vec::with_capacity(check.fixture.modules.len());
            let mut contents = Vec::with_capacity(check.fixture.modules.len());
            for module in check.fixture.modules.iter() {
                match &*module.body {
                    RunnerFixtureBody::InlineFixtureContent { content } => {
                        paths.push(module.path.clone());
                        contents.push(content.clone());
                    }
                    RunnerFixtureBody::TreeFileFixtureContent { read_from } => {
                        return CheckPlan::Refused {
                            refusal: FixtureCheckRefusal::MultiModuleTreeFileUnsupported {
                                read_from: read_from.clone(),
                            },
                        }
                    }
                }
            }
            match check_expectation(check) {
                CompileExpectation::CensusExpected { .. } => CheckPlan::Census {
                    slot: intern_manifest(operands, &paths, &contents, &check.fixture.entry),
                },
                CompileExpectation::CompletedEmissionExpected => CheckPlan::CompletedEmission {
                    slot: intern_manifest(operands, &paths, &contents, &check.fixture.entry),
                },
                // HERMETIC MODULE COUNT: the host's module_count read from the SAME hermetic host
                // outcome as CompletedEmission — no second compile.
                CompileExpectation::ModuleCountExpected { .. } => CheckPlan::ModuleCount {
                    slot: intern_manifest(operands, &paths, &contents, &check.fixture.entry),
                },
                // HERMETIC TEXT: read the emitted (path, content) from the SAME host outcome the census
                // and positive control read — the fold rendered every module, so this is the layer-1
                // `Text` arm's comparison applied to the manifest's already-rendered bytes. A byte-
                // identical manifest shares its interned operand with the census/emission arms.
                CompileExpectation::EmittedTextExpected { .. } => CheckPlan::ReadoutHermetic {
                    slot: intern_manifest(operands, &paths, &contents, &check.fixture.entry),
                },
                // HERMETIC PROJECTION: read resolved_rust_functions from the SAME host outcome. Ordered
                // parameter names are inexpressible as emitted text, which is why this arm exists.
                CompileExpectation::ResolvedRustFnsExpected { .. }
                | CompileExpectation::ResolvedRustFnContainsExpected { .. }
                | CompileExpectation::ResolvedRustFnLacksExpected { .. } => CheckPlan::Projection {
                    slot: intern_manifest(operands, &paths, &contents, &check.fixture.entry),
                },
                CompileExpectation::RefusalExpected { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: check.fixture.modules.len(),
                        arm: "refusal".to_string(),
                    },
                },
                CompileExpectation::UnnamedRefusalExpected { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: check.fixture.modules.len(),
                        arm: "unnamed_refusal".to_string(),
                    },
                },
                CompileExpectation::CensusPairExpected { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: check.fixture.modules.len(),
                        arm: "census_pair".to_string(),
                    },
                },
                // THE PRESENCE ARM is authorable on the measure-armed route (the route-compiled
                // single-module fixture), not on the hermetic manifest fold. The hermetic fold reads
                // its emission through the projection/completed-emission arms, each of which names
                // its own obligation; presence is the measure-armed `Text` arm's sibling and is
                // refused here by name rather than silently rerouted.
                CompileExpectation::EmittedPathsPresentExpected { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: check.fixture.modules.len(),
                        arm: "paths".to_string(),
                    },
                },
            }
        }
        FixtureAcquisition::MeasureArmedSingleSource => {
            // THE MEASURE-ARMED SINGLE FOLD takes exactly one module pinned to the emit-check entry
            // path — the shape `single_module_fixture` builds structurally. A wider list under this
            // acquisition is a hand-built manifest the constructor forbids; refuse by name, do not fold.
            if check.fixture.modules.len() != 1 {
                return CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestNotSingleModule {
                        module_count: check.fixture.modules.len(),
                    },
                };
            }
            let module = &check.fixture.modules[0];
            if module.path != FIXTURE_SOURCE_PATH || check.fixture.entry != FIXTURE_SOURCE_PATH {
                return CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::EntryPathNotTheFixturePath {
                        entry: check.fixture.entry.clone(),
                        module_path: module.path.clone(),
                        fixture_path: FIXTURE_SOURCE_PATH.to_string(),
                    },
                };
            }
            let source = match &*module.body {
                RunnerFixtureBody::InlineFixtureContent { content } => content.clone(),
                RunnerFixtureBody::TreeFileFixtureContent { read_from } => {
                    let path = process_workspace_root().join(read_from);
                    match std::fs::read_to_string(&path) {
                        Ok(content) => content,
                        Err(cause) => {
                            return CheckPlan::Refused {
                                refusal: FixtureCheckRefusal::FixtureFileUnreadable {
                                    read_from: read_from.clone(),
                                    cause: cause.to_string(),
                                },
                            }
                        }
                    }
                }
            };
            match check_expectation(check) {
                CompileExpectation::CensusExpected { .. } => CheckPlan::Census {
                    slot: intern_single(operands, &source),
                },
                CompileExpectation::CensusPairExpected { source_b, .. } => CheckPlan::CensusPair {
                    slot_a: intern_single(operands, &source),
                    slot_b: intern_single(operands, source_b),
                },
                // The measure-armed fold renders nothing; a completed/emitted/module-count control has
                // no subject there. Refused by name, never answered from the empty render. The
                // resolved-registry projection is built by the SAME rendering fold, so a projection over
                // the non-rendering fold has no subject either — the same hermetic-only reason, named by
                // the same refusal rather than a near-duplicate variant.
                CompileExpectation::CompletedEmissionExpected => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::PositiveControlNotHermetic,
                },
                CompileExpectation::ResolvedRustFnsExpected { .. }
                | CompileExpectation::ResolvedRustFnContainsExpected { .. }
                | CompileExpectation::ResolvedRustFnLacksExpected { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::PositiveControlNotHermetic,
                },
                CompileExpectation::ModuleCountExpected { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::PositiveControlNotHermetic,
                },
                _ => CheckPlan::Readout { source },
            }
        }
    }
}

fn run_check(
    check: &CompileFixtureCheck,
    plan: &CheckPlan,
    observations: &[Observation],
) -> CheckVerdict {
    // THE PLAN WAS DECIDED ONCE PER CLAIM (see `plan_check`): each distinct census operand was folded
    // EXACTLY ONCE into `observations` by `run_row_checks`, and this check names its operand by SLOT.
    // THE CENSUS ARMS TAKE THE CENSUS FOLD, NOT THE READOUT BELOW. Both drive the SAME fold the deleted
    // seed call drove -- `emit_host::compile_dag_diagnostic_census` (measure-armed, rendering nothing) --
    // never the measure-OFF readout, because for masked/pool-present/non-authority type refs the armed
    // bracket changes WHICH diagnostics fire; so the verdict equals the claim's before the move by
    // construction. A census that cannot be taken is the runner's typed `CensusNotRunnable` /
    // `CensusPairNotRunnable`, NEVER a histogram read as clean (the red control of this work item). Both
    // folds ran inside `run_fixture_row_claim`'s single `catch_unwind` (handoff note #1).
    match plan {
        CheckPlan::Refused { refusal } => CheckVerdict::Refused(refusal.clone()),
        CheckPlan::Census { slot } => match check_expectation(check) {
            CompileExpectation::CensusExpected { predicate } => {
                run_census_check(predicate, &observations[*slot].census)
            }
            _ => unreachable!("a census plan pairs with a census expectation"),
        },
        CheckPlan::CompletedEmission { slot } => match check_expectation(check) {
            CompileExpectation::CompletedEmissionExpected => {
                run_completed_emission_check(&observations[*slot])
            }
            _ => unreachable!(
                "a completed-emission plan pairs with a completed-emission expectation"
            ),
        },
        CheckPlan::ReadoutHermetic { slot } => match check_expectation(check) {
            CompileExpectation::EmittedTextExpected {
                emitted_file,
                includes,
                excludes,
            } => run_readout_hermetic_check(
                emitted_file,
                &includes.iter().cloned().collect::<Vec<String>>(),
                &excludes.iter().cloned().collect::<Vec<String>>(),
                &observations[*slot],
            ),
            _ => unreachable!("a hermetic-readout plan pairs with a text expectation"),
        },
        CheckPlan::Projection { slot } => {
            run_projection_check(check_expectation(check), &observations[*slot])
        }
        CheckPlan::ModuleCount { slot } => match check_expectation(check) {
            CompileExpectation::ModuleCountExpected { cmp, k } => {
                run_module_count_check(cmp, *k, &observations[*slot])
            }
            _ => unreachable!("a module-count plan pairs with a module-count expectation"),
        },
        CheckPlan::CensusPair { slot_a, slot_b } => match check_expectation(check) {
            CompileExpectation::CensusPairExpected { relation, .. } => run_census_pair_check(
                &observations[*slot_a].census,
                &observations[*slot_b].census,
                relation,
            ),
            _ => unreachable!("a census-pair plan pairs with a census-pair expectation"),
        },
        CheckPlan::Readout { source } => {
            let read_path = match check_expectation(check) {
                CompileExpectation::EmittedTextExpected { emitted_file, .. } => {
                    Some(emitted_file.as_str())
                }
                CompileExpectation::RefusalExpected { rendered_path, .. }
                | CompileExpectation::UnnamedRefusalExpected { rendered_path } => {
                    Some(rendered_path.as_str())
                }
                // UNREACHABLE: the census arm returned above via `run_census_check`, which takes the census
                // fold and reads no emitted file. Named only to keep this match total, so a future arm of
                // `CompileExpectation` is a compile error here rather than a silently dropped path.
                CompileExpectation::CensusExpected { .. }
                | CompileExpectation::CensusPairExpected { .. }
                | CompileExpectation::CompletedEmissionExpected
                | CompileExpectation::ModuleCountExpected { .. }
                | CompileExpectation::ResolvedRustFnsExpected { .. }
                | CompileExpectation::ResolvedRustFnContainsExpected { .. }
                | CompileExpectation::ResolvedRustFnLacksExpected { .. }
                | CompileExpectation::EmittedPathsPresentExpected { .. } => None,
            };
            // THE TEST-ONLY PANIC SEAM. The boundary above is worth nothing if nothing can make this
            // compile unwind, and there is no honest way to manufacture a compiler panic from a fixture -- a
            // committed fixture that happens to panic today pins an unfixed defect and goes green when
            // someone fixes it. So the panic is produced here, at the seam, under `#[cfg(test)]` only: it is
            // not in any built binary, no claim can arm it, and the control below is the only caller.
            #[cfg(test)]
            if fixture_compile_panic_probe_armed() {
                panic!("fixture compile panic probe");
            }
            let readout =
                match compile_fixture_check_readout(&source, FIXTURE_SOURCE_PATH, read_path) {
                    Ok(readout) => readout,
                    Err(refusal) => {
                        return CheckVerdict::Refused(FixtureCheckRefusal::CompileRefused {
                            cause: refusal.to_string(),
                        })
                    }
                };
            match (check_expectation(check), readout) {
        (
            CompileExpectation::EmittedTextExpected {
                emitted_file,
                includes,
                excludes,
            },
            FixtureCheckReadout::Compiled { files },
        ) => {
            check_emitted_text(
                "emitted_text",
                &files,
                emitted_file,
                &includes.iter().cloned().collect::<Vec<String>>(),
                &excludes.iter().cloned().collect::<Vec<String>>(),
            )
        }
        (CompileExpectation::RefusalExpected { diagnostics, .. }, FixtureCheckReadout::Refused { rows: observed }) => {
            let observed_full = observed.clone();
            let observed: Vec<(String, String)> = observed
                .iter()
                .map(|r| (r.diagnostic_class.clone(), r.subject_name.clone()))
                .collect();
            let located = located_rows(&observed_full);
            let expected_pairs: Vec<(String, String)> = diagnostics
                .iter()
                .map(|d| (d.diagnostic_class.clone(), d.subject_name.clone()))
                .collect();
            if blocking_sets_match(&expected_pairs, &observed) {
                CheckVerdict::Held {
                    detail: format!("arm=refusal expected={expected_pairs:?} observed={located:?}"),
                }
            } else {
                CheckVerdict::DidNotHold {
                    detail: format!("arm=refusal expected={expected_pairs:?} observed={located:?}"),
                }
            }
        }
        // The compile decided the opposite of what the row states: a refusal that did not fire, or
        // text expected from a compile that refused. Both are observations, and both did not hold.
        (CompileExpectation::EmittedTextExpected { emitted_file, .. }, FixtureCheckReadout::Refused { rows }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=emitted_text expected=accepted refused={:?} emitted_file={emitted_file}",                     located_rows(&rows)
                ),
            }
        }
        (CompileExpectation::UnnamedRefusalExpected { .. }, FixtureCheckReadout::Refused { rows }) => {
            // The row asserted only that the compile is refused, and it was. The rows that refused
            // it are printed, because they are what the author of the located expectation reads.
            CheckVerdict::Held {
                detail: format!("arm=unnamed_refusal observed={:?}", located_rows(&rows)),
            }
        }
        (CompileExpectation::UnnamedRefusalExpected { .. }, FixtureCheckReadout::Compiled { files }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=unnamed_refusal expected=refused observed=clean_compile emitted={} file(s)",
                    files.len()
                ),
            }
        }
        (CompileExpectation::RefusalExpected { diagnostics, .. }, FixtureCheckReadout::Compiled { files }) => {
            let expected_blocking: Vec<(String, String)> = diagnostics
                .iter()
                .map(|d| (d.diagnostic_class.clone(), d.subject_name.clone()))
                .collect();
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=refusal expected=refused observed=clean_compile emitted={} file(s) \
                     expected_blocking={expected_blocking:?}",
                    files.len()
                ),
            }
        }
        // THE PRESENCE ARM: read the emitted-file list WHOLE from the SAME route compile, and ask
        // only whether every named path was emitted. A clean compile that omitted one is a
        // `DidNotHold` -- the compile answered and the row is wrong -- never the `ReadPathNotEmitted`
        // refusal the text arm raises for a name that may simply be misspelled. A compile that
        // refused is also `DidNotHold`: it rendered no body, so the obligation "the route renders
        // this body" is not met; failing closed toward red is correct for a claim whose subject IS the
        // render, and keeps an unobserved leg from counting on neither side.
        (CompileExpectation::EmittedPathsPresentExpected { paths }, FixtureCheckReadout::Compiled { files }) => {
            let missing: Vec<&String> = paths
                .iter()
                .filter(|wanted| !files.iter().any(|(path, _)| path == *wanted))
                .collect();
            if missing.is_empty() {
                CheckVerdict::Held {
                    detail: format!(
                        "arm=paths_present expected={paths:?} emitted={} file(s)",
                        files.len()
                    ),
                }
            } else {
                CheckVerdict::DidNotHold {
                    detail: format!(
                        "arm=paths_present missing={missing:?} emitted={} file(s) observed={:?}",
                        files.len(),
                        files.iter().map(|(path, _)| path.clone()).collect::<Vec<String>>()
                    ),
                }
            }
        }
        (CompileExpectation::EmittedPathsPresentExpected { paths }, FixtureCheckReadout::Refused { rows }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=paths_present expected=clean_compile_emitting={paths:?} refused={:?}",
                    located_rows(&rows)
                ),
            }
        }
        // UNREACHABLE: the census and completed-emission arms returned via `run_census_check` /
        // `run_completed_emission_check` before the readout was taken (neither calls
        // `compile_fixture_check_readout`), so no `(Census|CensusPair|CompletedEmission, _)` pair reaches
        // this match. Named so a future arm of `CompileExpectation` is a compile error here rather than a
        // silently dropped expectation -- the same reason the `read_path` match names the census arm.
        (CompileExpectation::CensusExpected { .. }, _)
        | (CompileExpectation::CensusPairExpected { .. }, _)
        | (CompileExpectation::CompletedEmissionExpected, _)
        | (CompileExpectation::ModuleCountExpected { .. }, _)
        | (CompileExpectation::ResolvedRustFnsExpected { .. }, _)
        | (CompileExpectation::ResolvedRustFnContainsExpected { .. }, _)
        | (CompileExpectation::ResolvedRustFnLacksExpected { .. }, _) => {
            unreachable!("a census or completed-emission check takes its fold, never the fixture readout")
        }
    }
        }
    }
}

fn run_census_check(
    predicate: &CensusPredicate,
    observed: &super::CompileDiagnosticCensus,
) -> CheckVerdict {
    let rows = match observed {
        super::CompileDiagnosticCensus::Observed(rows) => rows,
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable {
                cause: cause.clone(),
            });
        }
    };
    match predicate {
        CensusPredicate::ExactBlocking { rows: expected } => {
            let actual = fixture::blocking_rows(census_samples(rows));
            fn triples(rows: &im::Vector<Rc<ExpectedCensusRow>>) -> Vec<(&str, &str, i64)> {
                rows.iter()
                    .map(|r| {
                        (
                            r.diagnostic_class.as_str(),
                            r.subject_name.as_str(),
                            r.count,
                        )
                    })
                    .collect()
            }
            if fixture::exact_blocking_holds(expected.clone(), actual.clone()) {
                CheckVerdict::Held {
                    detail: format!(
                        "arm=census exact_blocking blocking_histogram={:?}",
                        triples(&actual)
                    ),
                }
            } else {
                CheckVerdict::DidNotHold {
                    detail: format!(
                        "arm=census exact_blocking expected_blocking_histogram={:?} observed_blocking_histogram={:?}",
                        triples(expected), triples(&actual)
                    ),
                }
            }
        }
        CensusPredicate::Count {
            selector,
            cmp,
            k,
            measure,
        } => {
            let sum = fixture::census_count(census_samples(rows), selector.clone(), *measure);
            let detail = format!(
                "arm=census count measure={measure:?} sum={sum} selector={selector:?} cmp={cmp:?} k={k}"
            );
            observed_verdict(fixture::census_count_holds(sum, *cmp, *k), detail)
        }
        CensusPredicate::SelectorCountsEq {
            selector_a,
            cmp,
            selector_b,
        } => {
            let samples = census_samples(rows);
            let sum_a = fixture::census_count(
                samples.clone(),
                selector_a.clone(),
                CensusMeasure::MeasureOccurrences,
            );
            let sum_b = fixture::census_count(
                samples,
                selector_b.clone(),
                CensusMeasure::MeasureOccurrences,
            );
            let detail = format!(
                "arm=census selector_counts_eq sum_a={sum_a} selector_a={selector_a:?} cmp={cmp:?} sum_b={sum_b} selector_b={selector_b:?}"
            );
            observed_verdict(fixture::census_count_holds(sum_a, *cmp, sum_b), detail)
        }
        CensusPredicate::PrimaryBlockingClass { expected_class } => {
            match rows.iter().find(|r| r.blocking) {
                None => CheckVerdict::DidNotHold {
                    detail: format!(
                        "arm=census primary_blocking_class expected={expected_class} observed=no_blocking_rows"
                    ),
                },
                Some(first) => observed_verdict(
                    first.diagnostic_class == *expected_class,
                    format!(
                        "arm=census primary_blocking_class expected={expected_class} first_blocking_class={} subject={}",
                        first.diagnostic_class, first.subject_name
                    )
                ),
            }
        }
    }
}

/// THE POSITIVE EMISSION CONTROL, read from the SAME hermetic host fold the census reads. It asserts
/// the subject COMPILED AND EMITTED: the host reported `CompileCompleted`, zero blocking diagnostics
/// fired, at least one file was emitted, and a positive module count. This is the fact the multi-module
/// census arm had been discarding (it projected `CompileCompleted` down to its diagnostics), so without
/// it a witness whose positive control was "the subject compiled and emitted" could green on a compile
/// that emitted nothing. A compile that could not run is the typed `CensusNotRunnable` — NOT an empty
/// emission read as a failure to emit; a compile that ran and decided otherwise is `DidNotHold` (the
/// subject is not what the control claims), never a refusal hiding an empty emission as UNOBSERVED. The
/// digests are not re-checked here: they are plain `String` in the host outcome and are nonempty by their
/// fixed-width-hex producers (`multi_module_fixture_source_digest`, `transform_content_digest`), so a
/// `CompileCompleted` exists only over producer-built digests — discharged by the producer, not a decoy check.
fn run_completed_emission_check(observed: &Observation) -> CheckVerdict {
    let rows = match &observed.census {
        super::CompileDiagnosticCensus::Observed(rows) => rows.as_slice(),
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable {
                cause: cause.clone(),
            });
        }
    };
    let Some(facts) = &observed.emission else {
        // A hermetic manifest operand always carries emission for its two compile arms; `None` reaches
        // here only if the non-rendering fold was planned under a positive control, which `plan_check`
        // refuses by name. Named defensively so an absent emission is never read as a zero emission.
        return CheckVerdict::Refused(FixtureCheckRefusal::PositiveControlNotHermetic);
    };
    let blocking: i64 = rows.iter().filter(|r| r.blocking).map(|r| r.count).sum();
    let detail = format!(
        "arm=completed_emission completed={} module_count={} emitted_files={} blocking={blocking}",
        facts.completed, facts.module_count, facts.emitted_files
    );
    observed_verdict(
        facts.completed && blocking == 0 && facts.emitted_files > 0 && facts.module_count > 0,
        detail,
    )
}

fn hermetic_facts_or_refusal(observed: &Observation) -> Result<&EmissionFacts, CheckVerdict> {
    let rows = match &observed.census {
        super::CompileDiagnosticCensus::Observed(rows) => rows.as_slice(),
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return Err(CheckVerdict::Refused(
                FixtureCheckRefusal::CensusNotRunnable {
                    cause: cause.clone(),
                },
            ));
        }
    };
    let Some(facts) = &observed.emission else {
        return Err(CheckVerdict::Refused(
            FixtureCheckRefusal::PositiveControlNotHermetic,
        ));
    };
    if !facts.completed {
        let blocking: Vec<(String, String, i64)> = rows
            .iter()
            .filter(|r| r.blocking)
            .map(|r| (r.diagnostic_class.clone(), r.subject_name.clone(), r.count))
            .collect();
        return Err(CheckVerdict::Refused(FixtureCheckRefusal::CompileRefused {
            cause: format!(
                "the fixture compile was refused and emitted nothing, so this check cannot read \
                 its result; its blocking diagnostics: {blocking:?}"
            ),
        }));
    }
    Ok(facts)
}

/// THE HERMETIC TEXT ARM: the emitted `(path, content)` read from the SAME hermetic host outcome the
/// census and positive control read (the fold rendered every module), compared with the row's
/// `includes`/`excludes` exactly as the single-source `Text` arm does — the SAME comparison, different
/// acquisition. A clean compile whose emitted set lacks the named path is the typed `ReadPathNotEmitted`
/// (a misspelled path must not pass as a discriminating red), and a measure-armed operand reaching here
/// (which `plan_check` refuses by name) is the typed `PositiveControlNotHermetic`, never an empty render
/// read as "the file emitted nothing."
fn run_readout_hermetic_check(
    emitted_file: &str,
    includes: &[String],
    excludes: &[String],
    observed: &Observation,
) -> CheckVerdict {
    let facts = match hermetic_facts_or_refusal(observed) {
        Ok(facts) => facts,
        Err(verdict) => return verdict,
    };
    check_emitted_text(
        "hermetic_text",
        &facts.emitted,
        emitted_file,
        includes,
        excludes,
    )
}

// A missing path is a harness refusal. A misspelling must never count as a discriminating red.
fn check_emitted_text(
    arm: &str,
    files: &[(String, String)],
    emitted_file: &str,
    includes: &[String],
    excludes: &[String],
) -> CheckVerdict {
    let Some((_, content)) = files.iter().find(|(path, _)| path == emitted_file) else {
        return CheckVerdict::Refused(FixtureCheckRefusal::ReadPathNotEmitted {
            read_path: emitted_file.to_string(),
            emitted: files.iter().map(|(p, _)| p.clone()).collect(),
        });
    };
    if emitted_text_matches(content, includes, excludes) {
        CheckVerdict::Held {
            detail: String::new(),
        }
    } else {
        let missing: Vec<&String> = includes
            .iter()
            .filter(|needle| !content.contains(needle.as_str()))
            .collect();
        let present: Vec<&String> = excludes
            .iter()
            .filter(|needle| content.contains(needle.as_str()))
            .collect();
        CheckVerdict::DidNotHold {
            detail: format!(
                "arm={arm} emitted_file={emitted_file} missing_include={missing:?} \
                 present_exclude={present:?}"
            ),
        }
    }
}

/// THE STRUCTURED PROJECTION ARM: the resolved-registry signature for `(owner_module,
/// declaration_name)` read from the SAME hermetic host outcome, its `ordered_parameter_names` compared
/// for EXACT ORDERED EQUALITY against the row. Ordered parameter names are inexpressible as emitted
/// text (the Rust emit folds params through `emit_ident`/resource transforms), which is why this arm
/// reads the registry projection instead of the emitted bytes. An absent `(owner, declaration)` is the
/// harness's error — the typed `ProjectionDeclarationAbsent` (a mistyped name must not pass as a
/// discriminating red, the same rule as `ReadPathNotEmitted`); a present signature with different
/// parameter names is `DidNotHold` (the subject differs from the claim). A measure-armed operand
/// reaching here (`plan_check` refuses it by name) is `PositiveControlNotHermetic`.
fn run_projection_check(expectation: &CompileExpectation, observed: &Observation) -> CheckVerdict {
    let (arm, owner_module, declaration_name) = match expectation {
        CompileExpectation::ResolvedRustFnsExpected {
            owner_module,
            declaration_name,
            ordered_parameter_names: _,
        } => (
            "resolved_rust_fn_fns_expected",
            owner_module,
            declaration_name,
        ),
        CompileExpectation::ResolvedRustFnContainsExpected {
            owner_module,
            declaration_name,
            parameter_name: _,
        } => (
            "resolved_rust_fn_contains_expected",
            owner_module,
            declaration_name,
        ),
        CompileExpectation::ResolvedRustFnLacksExpected {
            owner_module,
            declaration_name,
            parameter_name: _,
        } => (
            "resolved_rust_fn_lacks_expected",
            owner_module,
            declaration_name,
        ),
        _ => unreachable!("a projection plan pairs with a resolved-rust-fn expectation"),
    };
    let facts = match hermetic_facts_or_refusal(observed) {
        Ok(facts) => facts,
        Err(verdict) => return verdict,
    };
    let signatures = Rc::new(
        facts
            .resolved_rust_functions
            .iter()
            .map(|observed| {
                Rc::new(fixture::ResolvedRustFnSignature {
                    owner_module: observed.owner_module.clone(),
                    declaration_name: observed.declaration_name.clone(),
                    ordered_parameter_names: Rc::new(
                        observed.ordered_parameter_names.iter().cloned().collect(),
                    ),
                })
            })
            .collect(),
    );
    let signature = match fixture::resolved_rust_fn_lookup(
        signatures,
        owner_module.clone(),
        declaration_name.clone(),
    )
    .as_ref()
    {
        fixture::ResolvedRustFnLookup::ResolvedRustFnFound { signature } => signature.clone(),
        fixture::ResolvedRustFnLookup::ResolvedRustFnAbsent => {
            return CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent {
                owner_module: owner_module.to_string(),
                declaration_name: declaration_name.to_string(),
            });
        }
    };
    // Fail-closed for ALL three forms is already discharged above: an absent (owner, declaration) is
    // the typed ProjectionDeclarationAbsent, so the lacks form never greens on a missing row. Only a
    // PRESENT signature proceeds to the comparison, where the exact form demands the whole ordered
    // list and the containment forms ask the emitted membership fold for the one named parameter.
    let (detail, holds) = match expectation {
        CompileExpectation::ResolvedRustFnsExpected {
            ordered_parameter_names,
            ..
        } => (
            format!(
                "arm={arm} owner={owner_module} declaration={declaration_name} \
                 observed_params={:?} expected_params={:?}",
                signature.ordered_parameter_names, ordered_parameter_names
            ),
            signature.ordered_parameter_names == *ordered_parameter_names,
        ),
        CompileExpectation::ResolvedRustFnContainsExpected { parameter_name, .. } => {
            let contains =
                fixture::resolved_rust_fn_has_parameter(signature.clone(), parameter_name.clone());
            (
                format!(
                    "arm={arm} owner={owner_module} declaration={declaration_name} \
                     parameter={parameter_name:?} observed_params={:?} observed_contains={contains}",
                    signature.ordered_parameter_names
                ),
                contains,
            )
        }
        CompileExpectation::ResolvedRustFnLacksExpected { parameter_name, .. } => {
            let contains =
                fixture::resolved_rust_fn_has_parameter(signature.clone(), parameter_name.clone());
            (
                format!(
                    "arm={arm} owner={owner_module} declaration={declaration_name} \
                     parameter={parameter_name:?} observed_params={:?} observed_contains={contains}",
                    signature.ordered_parameter_names
                ),
                !contains,
            )
        }
        _ => unreachable!("a projection plan pairs with a resolved-rust-fn expectation"),
    };
    observed_verdict(holds, detail)
}

/// THE MODULE COUNT, PINNED, read from the SAME hermetic host fold. It asserts the compile processed
/// exactly (or at least) `k` modules — the fact the arity/collision/undeclared witnesses' original
/// oracle carried (`compiled && module_count == N`) that a plain zero-diagnostics census would drop.
/// A compile that could not run is the typed `CensusNotRunnable` (never a count read as zero); a compile
/// that ran with the wrong module count is `DidNotHold` (the subject is not what the claim states), not
/// a refusal. Reuses the census `CensusCmp` algebra: `Eq` is "== k", `AtLeast` is ">= k".
fn run_module_count_check(cmp: &CensusCmp, k: i64, observed: &Observation) -> CheckVerdict {
    match &observed.census {
        super::CompileDiagnosticCensus::Observed(_) => {}
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable {
                cause: cause.clone(),
            });
        }
    }
    let Some(facts) = &observed.emission else {
        // The module count lives in the hermetic host outcome; a measure-armed operand has none, and
        // `plan_check` already refuses that pairing by name. Named defensively so an absent count is
        // never read as zero modules.
        return CheckVerdict::Refused(FixtureCheckRefusal::PositiveControlNotHermetic);
    };
    let detail = format!(
        "arm=module_count module_count={} cmp={cmp:?} k={k}",
        facts.module_count
    );
    observed_verdict(
        fixture::census_count_holds(facts.module_count, *cmp, k),
        detail,
    )
}

type CensusSamples = Rc<im::Vector<Rc<CensusSample>>>;
type CensusKey = Rc<(String, String, bool)>;
type CensusHist = Rc<im::HashMap<CensusKey, i64>>;

fn census_samples(rows: &[super::CompileDiagnosticCensusRow]) -> CensusSamples {
    Rc::new(
        rows.iter()
            .map(|row| {
                Rc::new(CensusSample {
                    diagnostic_class: row.diagnostic_class.clone(),
                    subject_name: row.subject_name.clone(),
                    blocking: row.blocking,
                    count: row.count,
                })
            })
            .collect(),
    )
}

fn census_histogram_map(rows: &CensusSamples) -> CensusHist {
    fixture::histogram_of(
        rows.clone(),
        |r| {
            Rc::new((
                r.diagnostic_class.clone(),
                r.subject_name.clone(),
                r.blocking,
            ))
        },
        |r| r.count,
    )
}

fn run_census_pair_check(
    observed_a: &super::CompileDiagnosticCensus,
    observed_b: &super::CompileDiagnosticCensus,
    relation: &CensusPairRelation,
) -> CheckVerdict {
    // BOTH HISTOGRAMS ARE ACQUIRED OBSERVATIONS, folded once per distinct operand by `run_row_checks`;
    // if the two operands were byte-identical they are the same observation (the same slot). A side that
    // could not be taken is the runner's typed `CensusPairNotRunnable { side }`, never a verdict that one
    // side answered clean.
    use super::CompileDiagnosticCensus::{NotRunnable, Observed};
    let refused = |side: &str, cause: &str| {
        CheckVerdict::Refused(FixtureCheckRefusal::CensusPairNotRunnable {
            side: side.into(),
            cause: cause.to_owned(),
        })
    };
    let (a, b) = match (observed_a, observed_b) {
        (NotRunnable(cause), _) => return refused("a", cause),
        (_, NotRunnable(cause)) => return refused("b", cause),
        (Observed(a), Observed(b)) => (census_samples(a), census_samples(b)),
    };
    let ha = census_histogram_map(&a);
    let hb = census_histogram_map(&b);
    let mut target = None;
    let mut selected_part = String::new();
    let (held, relation_label) = match relation {
        CensusPairRelation::HistogramsEqual => (
            fixture::histograms_equal(ha.clone(), hb.clone(), |_| true),
            "histograms_equal".to_owned(),
        ),
        CensusPairRelation::BlockingHistogramsEqual => (
            fixture::histograms_equal(ha.clone(), hb.clone(), |key| key.2),
            "blocking_histograms_equal".to_owned(),
        ),
        CensusPairRelation::DifferByExactlyKey { key } => {
            let named = Rc::new((key.diagnostic_class.clone(), key.subject_name.clone(), true));
            let held = fixture::histograms_differ_by_one(ha.clone(), hb.clone(), named.clone());
            target = Some(named);
            (
                held,
                format!(
                    "differ_by_exactly_key(class={}, subject={})",
                    key.diagnostic_class, key.subject_name
                ),
            )
        }
        CensusPairRelation::CountDelta {
            selector,
            cmp,
            k,
            measure,
        } => {
            let sa = fixture::census_count(a.clone(), selector.clone(), *measure);
            let sb = fixture::census_count(b.clone(), selector.clone(), *measure);
            let delta = sa - sb;
            selected_part = format!(" selected_a={sa} selected_b={sb} delta={delta}");
            (
                fixture::census_delta_holds(delta, *cmp, *k),
                format!(
                    "count_delta(selector={selector:?}, cmp={cmp:?}, k={k}, measure={measure:?})"
                ),
            )
        }
    };
    let side_totals = |rows: CensusSamples| {
        let all = fixture::census_count(
            rows.clone(),
            fixture::selector_all_rows(),
            CensusMeasure::MeasureOccurrences,
        );
        let blocking = fixture::census_count(
            rows,
            fixture::selector_all_blocking(),
            CensusMeasure::MeasureOccurrences,
        );
        (blocking, all - blocking)
    };
    let (a_blocking, a_advisory) = side_totals(a);
    let (b_blocking, b_advisory) = side_totals(b);
    let (listed, equal_keys_left_out) =
        census_pair_key_list_text(&ha, &hb, target.as_ref(), CENSUS_PAIR_KEY_LIST_BUDGET_BYTES);
    let detail = format!(
        "arm=census_pair relation={relation_label} a_total={a_blocking}/{a_advisory} b_total={b_blocking}/{b_advisory}{selected_part} differing={listed} equal_keys_left_out={equal_keys_left_out}"
    );
    observed_verdict(held, detail)
}

fn observed_verdict(held: bool, detail: String) -> CheckVerdict {
    if held {
        CheckVerdict::Held { detail }
    } else {
        CheckVerdict::DidNotHold { detail }
    }
}

/// BYTE BUDGET for one line's differing-key list; inside the 262144 refusal allowance, bound untouched.
/// It bounds the LISTED KEYS only: the ` and <M> more` tail is added on top of it, so one line's
/// `differing=` segment reaches 2048 bytes of keys PLUS the tail.
const CENSUS_PAIR_KEY_LIST_BUDGET_BYTES: usize = 2048;

/// THE DIFFERING-KEY LIST: over the union (missing==0), differing keys target-first then blocking-before-
/// advisory sorted, first entry always then while they fit, rest counted as ` and <M> more`.
fn census_pair_key_list_text(
    ha: &CensusHist,
    hb: &CensusHist,
    target: Option<&CensusKey>,
    budget_bytes: usize,
) -> (String, usize) {
    let keys: std::collections::BTreeSet<&CensusKey> = ha.keys().chain(hb.keys()).collect();
    let counts = |k: &CensusKey| {
        (
            fixture::histogram_count(ha.clone(), k.clone()),
            fixture::histogram_count(hb.clone(), k.clone()),
        )
    };
    let mut rest = Vec::new();
    let mut equal = 0;
    for k in keys {
        if Some(k) == target {
            continue;
        }
        let (a, b) = counts(k);
        if a == b {
            equal += 1;
        } else {
            rest.push((k, a, b));
        }
    }
    rest.sort_by_key(|(k, _, _)| !k.2);
    let mut more = rest.len();
    let mut text = String::new();
    let first = target.map(|k| {
        let (a, b) = counts(k);
        (k, a, b)
    });
    for (k, ca, cb) in first.into_iter().chain(rest) {
        let entry = format!("({},{},{}):a={ca} b={cb}", k.0, k.1, k.2);
        if text.is_empty() || text.len() + 1 + entry.len() <= budget_bytes {
            if !text.is_empty() {
                text.push(',');
            }
            text.push_str(&entry);
            if Some(k) != target {
                more -= 1;
            }
        } else {
            break;
        }
    }
    if more > 0 {
        text.push_str(&format!(" and {more} more"));
    }
    (text, equal)
}

/// SET EQUALITY, NOT MEMBERSHIP: an extra blocking row is the fixture refusing for a reason its
/// author did not state, and a missing one is the wall not firing. Both are DID-NOT-HOLD, which is
/// the red control of this work item -- a refusal that "fires a different refusal" must not read
/// held, and membership would read held for it. Repeats of one pair are one fact: the host's
/// histogram key groups a diagnostic class occurring several times on one subject under a row per
/// occurrence, and the author states WHICH refusals fired, not how many times.
/// THE OBSERVED BLOCKING ROWS RENDERED FOR A VERDICT LINE: each as the pair an expectation names,
/// followed by where the compiler located it and what it said. The pair is what comparison uses;
/// the rest is what an author reads to tell a fixture's own refusal from one its imports carry.
fn located_rows(rows: &[super::emit_host::FixtureBlockingRow]) -> Vec<String> {
    rows.iter()
        .map(super::emit_host::FixtureBlockingRow::located)
        .collect()
}

fn blocking_sets_match(expected: &[(String, String)], observed: &[(String, String)]) -> bool {
    let normalized = |rows: &[(String, String)]| {
        let mut normalized_rows: Vec<(String, String)> = rows.to_vec();
        normalized_rows.sort();
        normalized_rows.dedup();
        normalized_rows
    };
    normalized(expected) == normalized(observed)
}

fn emitted_text_matches(content: &str, includes: &[String], excludes: &[String]) -> bool {
    includes
        .iter()
        .all(|needle| content.contains(needle.as_str()))
        && excludes
            .iter()
            .all(|needle| !content.contains(needle.as_str()))
}

// THE SEAM THE UNWIND-BOUNDARY CONTROL ARMS. Test-only: `#[cfg(test)]` means it is not in a built
// binary, there is no `.dag` spelling of it, and no claim can turn it on.
#[cfg(test)]
thread_local! {
    static FIXTURE_COMPILE_PANIC_PROBE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn fixture_compile_panic_probe_armed() -> bool {
    FIXTURE_COMPILE_PANIC_PROBE.with(|probe| probe.get())
}

#[cfg(test)]
fn set_fixture_compile_panic_probe(armed: bool) {
    FIXTURE_COMPILE_PANIC_PROBE.with(|probe| probe.set(armed));
}

#[cfg(test)]
mod unwind_boundary_tests {
    use super::{
        is_compile_fixture_row, run_fixture_row_claim, run_row_checks,
        set_fixture_compile_panic_probe,
    };
    use crate::v1_compiler_compile::SourceFile;
    use crate::v1_interpreter::{list_value, ExecutionMode, InterpContext, Value};
    use crate::v1_rt::RcStr;
    use std::rc::Rc;

    /// A context over the smallest program that declares the sum types the row names, because the
    /// route encodes each variant by its loaded declaration. The row itself is handed in as data;
    /// the boundary is about the compile the route runs, not about how the row was authored.
    fn probe_ctx() -> InterpContext {
        let result =
            crate::v1_compiler_compile::compile_to_resolved(Rc::new(im::vector![Rc::new(
                SourceFile {
                    path: "fixture/row_boundary.dag".to_string(),
                    content: "module fixture.row_boundary\n\n\
                              type RunnerFixtureBody = InlineFixtureContent { content: String }\n\n\
                              type FixtureAcquisition = MeasureArmedSingleSource | HermeticRenderedManifest\n\n\
                              type CompileExpectation = UnnamedRefusalExpected { rendered_path: String }\n\n\
                              fn probe() -> Int { 1 }\n"
                        .to_string(),
                }
            )]));
        let graph = result.graph.as_ref().expect("fixture graph");
        InterpContext::new(
            graph,
            result.source_indices.clone(),
            ExecutionMode::Hermetic,
        )
    }

    /// ONE UNNAMED-REFUSAL CHECK, built as the evaluator would build it: one module entering the
    /// compile at `test.dag`, expected to be refused, rendering `src/probe.rs`.
    fn probe_row(ctx: &InterpContext) -> Value {
        let str = |s: &str| Value::Str(RcStr::from(s));
        let fields = |pairs: Vec<(&str, Value)>| {
            Rc::new(
                pairs
                    .into_iter()
                    .map(|(name, value)| (ctx.sym(name), value))
                    .collect::<Vec<_>>(),
            )
        };
        let body = Value::Variant {
            type_name: ctx.sym("RunnerFixtureBody"),
            variant_name: ctx.sym("InlineFixtureContent"),
            fields: fields(vec![(
                "content",
                str("module probe.boundary\n\nfn f() -> Int { 1 }\n"),
            )]),
        };
        let module = Value::Record {
            type_name: ctx.sym("RunnerFixtureModule"),
            fields: fields(vec![("path", str("test.dag")), ("body", body)]),
        };
        // A single module at `test.dag` read out through the Readout seam is the measure-armed fold's
        // subject; the panic seam lives there. Declare that acquisition the way the constructor does.
        let acquisition = Value::Variant {
            type_name: ctx.sym("FixtureAcquisition"),
            variant_name: ctx.sym("MeasureArmedSingleSource"),
            fields: fields(vec![]),
        };
        let fixture = Value::Record {
            type_name: ctx.sym("RunnerFixtureManifest"),
            fields: fields(vec![
                ("modules", list_value(vec![module])),
                ("entry", str("test.dag")),
                ("acquisition", acquisition),
            ]),
        };
        let expectation = Value::Variant {
            type_name: ctx.sym("CompileExpectation"),
            variant_name: ctx.sym("UnnamedRefusalExpected"),
            fields: fields(vec![("rendered_path", str("src/probe.rs"))]),
        };
        let check = Value::Record {
            type_name: ctx.sym("CompileFixtureCheck"),
            fields: fields(vec![("fixture", fixture), ("expectation", expectation)]),
        };
        Value::Record {
            type_name: ctx.sym("CompileFixtureRow"),
            fields: fields(vec![("checks", list_value(vec![check]))]),
        }
    }

    /// THE CONTROL. The route runs the compile; when the compile unwinds, the claim reaches the
    /// runner as the runner's OWN classified panic -- not as an unwind out of the claim route, and
    /// not as a verdict about the fixture. Delete the `catch_unwind` in `run_fixture_row_claim` and
    /// this test does not fail an assertion, it unwinds the test: which is the regression, measured.
    #[test]
    fn a_panicking_fixture_compile_reaches_the_runner_as_a_classified_panic() {
        let ctx = probe_ctx();
        let row = probe_row(&ctx);
        assert!(
            is_compile_fixture_row(&ctx, &row),
            "the probe row must be the shape the route claims to own, or this controls nothing"
        );
        set_fixture_compile_panic_probe(true);
        let outcome = run_fixture_row_claim(&ctx, "w_probe_boundary", &row);
        let classified = match &outcome {
            super::ClaimOutcome::Panicked {
                payload,
                payload_kind,
            } => Ok((payload.clone(), payload_kind.token())),
            other => Err(format!("{other:?}")),
        };
        set_fixture_compile_panic_probe(false);
        let (payload, token) =
            classified.expect("the panicking compile must reach a Panicked outcome");
        assert_eq!(token, "string_payload", "a &str payload is the string arm");
        assert!(
            payload.contains("fixture compile panic probe"),
            "the payload text survives the classification: {payload}"
        );
    }

    /// THE MIRROR, SO THE CONTROL ABOVE IS NOT CATCHING ITS OWN TEST HARNESS. The same call WITHOUT
    /// the boundary's catch unwinds for real: the panic is in the route's compile seam, not in the
    /// test's construction of the row.
    #[test]
    fn the_same_unwind_reaches_the_runner_only_because_the_boundary_catches_it() {
        let ctx = probe_ctx();
        let row = probe_row(&ctx);
        set_fixture_compile_panic_probe(true);
        let escaped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_row_checks(&ctx, "w_probe_boundary", &row)
        }));
        set_fixture_compile_panic_probe(false);
        assert!(
            escaped.is_err(),
            "without the boundary the row execution unwinds; if this reads Ok the panic seam never \
             fired and the control above proves nothing"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::CompileDiagnosticCensus::Observed;
    use super::*;
    use fixture::{CensusDeltaCmp, CensusRelationKey, CensusSelector, Severity};

    fn pair(class: &str, subject: &str) -> (String, String) {
        (class.to_string(), subject.to_string())
    }

    /// THE RED CONTROL OF THE REFUSAL ARM, MEASURED ON THE COMPARISON ITSELF. A fixture whose
    /// expected refusal does not fire, or fires a DIFFERENT refusal, must not read held -- and the
    /// state that makes that authorable is membership ("is my expected row among them?"), which
    /// reads held for both. So the comparison is set equality, and these four cases are the whole
    /// partition it has to get right: agreement, the wall absent, the wall replaced, the wall plus a
    /// stranger.
    #[test]
    fn a_refusal_expectation_holds_only_on_the_exact_blocking_set() {
        let expected = vec![pair("MethodNotFound", "probe")];
        // Agreement.
        assert!(blocking_sets_match(&expected, &expected));
        // A repeat of one located refusal is the same fact stated twice.
        assert!(blocking_sets_match(
            &expected,
            &[
                pair("MethodNotFound", "probe"),
                pair("MethodNotFound", "probe")
            ]
        ));
        // THE WALL DID NOT FIRE: a clean compile is not a refusal, and here the caller has already
        // separated that arm (it never reaches this function with an empty observed set from a
        // Compiled readout), but an empty blocking population must not match a stated refusal.
        assert!(!blocking_sets_match(&expected, &[]));
        // THE WALL FIRED FOR A DIFFERENT REASON -- the class moved.
        assert!(!blocking_sets_match(
            &expected,
            &[pair("FieldNotFound", "probe")]
        ));
        // ...or the subject moved, which the old Bool could not tell apart from agreement.
        assert!(!blocking_sets_match(
            &expected,
            &[pair("MethodNotFound", "other")]
        ));
        // THE WALL FIRED ALONGSIDE A STRANGER: a closure that started refusing is a change in what
        // the fixture proves, not noise to ignore.
        assert!(!blocking_sets_match(
            &expected,
            &[
                pair("MethodNotFound", "probe"),
                pair("UnresolvedType", "std.gone")
            ]
        ));
    }

    /// WHY `UnnamedRefusalExpected` IS AN ARM AND NOT `RefusalExpected { diagnostics: [] }`. The
    /// located arm compares SETS, so an expected set of zero rows matches nothing a refused compile
    /// can report -- it is unsatisfiable, and a claim that meant "this compile is refused" would sit
    /// red forever. The unnamed arm is the one that means it, and a clean compile goes red on it
    /// (the `arm=unnamed_refusal` line of `run_check`). This test pins the unsatisfiability, because
    /// replacing the arm with an empty located list is otherwise a silent one-line edit.
    #[test]
    fn a_located_refusal_expectation_with_no_rows_can_never_hold() {
        assert!(!blocking_sets_match(
            &[],
            &[pair("DeclaredTypeNotInhabited", "probe")]
        ));
        assert!(!blocking_sets_match(
            &[],
            &[pair("UnresolvedType", "std.gone")]
        ));
        // And the only set the empty expectation matches is a compile that reported no blocking row
        // at all -- which the caller routes to `Compiled`, never here.
        assert!(blocking_sets_match(&[], &[]));
    }

    /// THE POSITIVE AND NEGATIVE TEXT ARMS, including the pair that the deleted builtin's single
    /// `Bool` conflated with both: an assertion set that is empty on both sides is satisfied by ANY
    /// emitted text, so an accepted row with nothing to say reads held. That is the row author's
    /// choice on an accepted arm (the compile already had to be clean to reach here), and these
    /// lines record it rather than pretend the instrument catches it.
    #[test]
    fn an_emitted_text_expectation_reads_includes_and_excludes_over_the_one_file() {
        let content = "fn probe() { v1_rt::string_length(&s) }";
        let includes =
            |needles: &[&str]| -> Vec<String> { needles.iter().map(|s| s.to_string()).collect() };
        assert!(emitted_text_matches(
            content,
            &includes(&["v1_rt::string_length(&"]),
            &includes(&["v2_std_algebra::length("])
        ));
        // The include missing: did not hold.
        assert!(!emitted_text_matches(
            content,
            &includes(&["v2_std_algebra::length("]),
            &[]
        ));
        // The exclude present: did not hold, even with everything else true -- this is the arm that
        // makes an emission regression visible rather than a compile that merely still runs.
        assert!(!emitted_text_matches(
            content,
            &includes(&["fn probe"]),
            &includes(&["string_length"])
        ));
    }

    /// A FIXTURE THE RUNNER CANNOT COMPILE IS THE RUNNER'S REFUSAL, NOT A VERDICT ABOUT THE
    /// SUBJECT. The distinction the red control turns on: `Pass` and `Fail` are both observations of
    /// the compile's decision, and every arm below is the runner saying it never got one. Folding a
    /// refusal into either -- `Fail` most of all, since an expected-red enrollment AGREES with a
    /// `Fail` -- is what would let a fixture nobody compiled read as evidence.
    #[test]
    fn a_runner_refusal_is_never_reported_as_a_verdict() {
        for cause in [
            FixtureCheckRefusal::RowMalformed {
                decl: "a_claim".to_string(),
                detail: "the row declares no check".to_string(),
            },
            FixtureCheckRefusal::ManifestNotSingleModule { module_count: 2 },
            FixtureCheckRefusal::EntryPathNotTheFixturePath {
                entry: "src/elsewhere.dag".to_string(),
                module_path: "src/elsewhere.dag".to_string(),
                fixture_path: FIXTURE_SOURCE_PATH.to_string(),
            },
            FixtureCheckRefusal::FixtureFileUnreadable {
                read_from: "fixtures/absent.dag".to_string(),
                cause: "No such file or directory".to_string(),
            },
            FixtureCheckRefusal::ReadPathNotEmitted {
                read_path: "src/typo.rs".to_string(),
                emitted: vec!["src/real.rs".to_string()],
            },
            FixtureCheckRefusal::CompileRefused {
                cause: "fixture closure refused by the closure authority: unreadable".to_string(),
            },
            // THE CENSUS THAT COULD NOT BE TAKEN is the runner's refusal too, not a histogram read
            // as clean. A `CensusNotRunnable` folded into `Pass` would be the absorbing fallback this
            // whole route refuses: could-not-measure wearing the subject's zero-blocking verdict.
            FixtureCheckRefusal::CensusNotRunnable {
                cause: "compile_dag_diagnostic_census: the compile panicked".to_string(),
            },
            // THE PAIR WHOSE SECOND SIDE (or first) NEVER ANSWERED is a refusal too, never a verdict.
            // An "equal" or "differs by one key" verdict read against an operand that was never
            // observed is the same could-not-measure fallback as the single census's, one layer out.
            FixtureCheckRefusal::CensusPairNotRunnable {
                side: "b".to_string(),
                cause: "compile_dag_diagnostic_census: the second source's compile panicked"
                    .to_string(),
            },
            // A MULTI-MODULE MANIFEST WITH AN UNREAD MEMBER is a refusal, not a verdict: compiling the
            // members it could read and reporting their census would decide a subject it never saw.
            FixtureCheckRefusal::MultiModuleTreeFileUnsupported {
                read_from: "fixtures/absent.dag".to_string(),
            },
        ] {
            let outcome = ClaimOutcome::FixtureCheckRefused { cause };
            assert!(
                !matches!(outcome, ClaimOutcome::Pass | ClaimOutcome::Fail),
                "a runner refusal must not carry a verdict about the subject"
            );
            // And it reads as the route's own kind, which the fold reports as UNOBSERVED.
            assert_eq!(claim_outcome_kind(&outcome), "FixtureCheckRefused");
        }
    }

    fn held(verdict: CheckVerdict) -> bool {
        match verdict {
            CheckVerdict::Held { .. } => true,
            CheckVerdict::DidNotHold { .. } => false,
            other => panic!("expected an observed verdict, got {other:?}"),
        }
    }

    #[test]
    fn a_census_expectation_holds_only_on_the_exact_blocking_multiset() {
        let one = fixture::expected_census_row("TypeMismatch".into(), "text_len".into(), 1);
        let check = |expected, rows| {
            held(run_census_check(
                &fixture::exact_blocking(rc_vec(expected)),
                &Observed(rows),
            ))
        };
        let row = pp_row("TypeMismatch", "text_len", true, 1);
        let double = pp_row("TypeMismatch", "text_len", true, 2);
        let advisory = pp_row("Other", "note", false, 4);
        assert!(check(vec![], vec![]));
        assert!(check(vec![one.clone()], vec![advisory, row.clone()]));
        for wrong in [
            vec![],
            vec![pp_row("FieldNotFound", "text_len", true, 1)],
            vec![pp_row("TypeMismatch", "other", true, 1)],
            vec![double.clone()],
            vec![row.clone(), pp_row("UnresolvedType", "x", true, 1)],
            vec![row.clone(), row.clone()],
        ] {
            assert!(!check(vec![one.clone()], wrong));
        }
        let two = fixture::expected_census_row("TypeMismatch".into(), "text_len".into(), 2);
        assert!(!check(vec![one.clone(), one.clone()], vec![double.clone()]));
        assert!(check(vec![one, two], vec![double, row]));
    }

    #[test]
    fn census_pair_refuses_the_first_unavailable_side() {
        use crate::cli_run::CompileDiagnosticCensus::NotRunnable;
        let a = NotRunnable("left".into());
        let b = NotRunnable("right".into());
        let empty = Observed(vec![]);
        for (left, right, expected, reason) in [
            (&a, &empty, "a", "left"),
            (&empty, &b, "b", "right"),
            (&a, &b, "a", "left"),
        ] {
            assert!(matches!(
                run_census_pair_check(left, right, &CensusPairRelation::HistogramsEqual),
                CheckVerdict::Refused(FixtureCheckRefusal::CensusPairNotRunnable { side, cause })
                    if side == expected && cause == reason
            ));
        }
    }

    fn pair_holds(
        a: &[CompileDiagnosticCensusRow],
        b: &[CompileDiagnosticCensusRow],
        relation: &CensusPairRelation,
    ) -> bool {
        held(run_census_pair_check(
            &Observed(a.to_vec()),
            &Observed(b.to_vec()),
            relation,
        ))
    }

    #[test]
    fn a_census_pair_relation_holds_only_on_the_measured_relation() {
        let eq = CensusPairRelation::HistogramsEqual;
        let blocking = CensusPairRelation::BlockingHistogramsEqual;
        let x = pp_row("T", "x", true, 1);
        let y = pp_row("Other", "y", true, 1);
        let xx = pp_row("T", "x", true, 2);
        let note = pp_row("T", "x", false, 1);
        let base = [x.clone(), y.clone()];
        let more = [xx.clone(), y.clone()];
        let split = [y.clone(), x.clone(), x.clone()];
        assert!(pair_holds(&more, &split, &eq));
        assert!(!pair_holds(&base, &more, &eq));
        assert!(!pair_holds(&base, &base[..1], &eq));
        assert!(!pair_holds(&base[..1], &base, &eq));
        assert!(!pair_holds(&base[..1], std::slice::from_ref(&note), &eq));
        let annotated = [x.clone(), y.clone(), note.clone()];
        assert!(pair_holds(&base, &annotated, &blocking));
        assert!(!pair_holds(&more, &annotated, &blocking));
        assert!(!pair_holds(&base, &annotated, &eq));

        let diff = fixture::census_relation_differ_by_exactly_key("T".into(), "x".into());
        assert!(pair_holds(&more, &base, &diff));
        assert!(pair_holds(&base, &base[1..], &diff));
        assert!(!pair_holds(&base, &base, &diff));
        assert!(!pair_holds(&base, &more, &diff));
        assert!(!pair_holds(&more, &annotated, &diff));
        assert!(!pair_holds(&[xx, y.clone(), y], &base, &diff));
        assert!(!pair_holds(&[x, note], &base[..1], &diff));
    }

    fn pp_row(c: &str, s: &str, blk: bool, n: i64) -> CompileDiagnosticCensusRow {
        CompileDiagnosticCensusRow {
            diagnostic_class: c.to_string(),
            subject_name: s.to_string(),
            blocking: blk,
            count: n,
            rendered_pair: None,
        }
    }

    #[test]
    fn the_census_pair_held_line_lists_no_key() {
        let a: Vec<_> = (0..400)
            .map(|i| pp_row("Cls", &format!("s{i}"), false, 1))
            .collect();
        let b = a.clone();
        let verdict = run_census_pair_check(
            &Observed(a),
            &Observed(b),
            &CensusPairRelation::HistogramsEqual,
        );
        let detail = match &verdict {
            CheckVerdict::Held { detail } => detail.clone(),
            other => panic!("expected held, got {other:?}"),
        };
        assert!(
            detail.contains("differing= equal_keys_left_out=400"),
            "{detail}"
        );
        assert!(
            !detail.contains("):a="),
            "a held histograms_equal line lists no key: {detail}"
        );
        assert!(
            detail.len() <= CENSUS_PAIR_KEY_LIST_BUDGET_BYTES,
            "{detail}"
        );
    }

    #[test]
    fn the_census_pair_failed_line_names_the_one_differing_key() {
        let a: Vec<_> = (0..400)
            .map(|i| pp_row("Cls", &format!("s{i}"), false, 1))
            .collect();
        let mut b = a.clone();
        b.push(pp_row("A", "k", true, 1));
        let verdict = run_census_pair_check(
            &Observed(a),
            &Observed(b),
            &CensusPairRelation::HistogramsEqual,
        );
        let detail = match &verdict {
            CheckVerdict::DidNotHold { detail } => detail.clone(),
            other => panic!("expected did-not-hold, got {other:?}"),
        };
        assert!(detail.contains("(A,k,true):a=0 b=1"), "{detail}");
        assert!(detail.contains("equal_keys_left_out=400"), "{detail}");
    }

    #[test]
    fn the_census_pair_caps_the_list_and_says_how_many_more() {
        // The budget is the helper's PARAMETER (production passes the constant); a tiny budget keeps the
        // first keys and appends the exact cut count.
        let a: Vec<_> = (0..20)
            .map(|i| pp_row("Cls", &format!("s{i}"), false, 2))
            .collect();
        let b: Vec<_> = (0..20)
            .map(|i| pp_row("Cls", &format!("s{i}"), false, 1))
            .collect();
        let (listed, equal_left) = census_pair_key_list_text(
            &census_histogram_map(&census_samples(&a)),
            &census_histogram_map(&census_samples(&b)),
            None,
            46,
        );
        assert!(listed.starts_with("(Cls,s0,false):a=2 b=1,"), "{listed}");
        assert!(listed.ends_with(" and 18 more"), "{listed}");
        assert_eq!(equal_left, 0);
    }

    #[test]
    fn the_census_pair_always_shows_the_differ_target_key_even_when_equal() {
        // Two IDENTICAL censuses under differ_by_exactly_key: the target is 0==0 (equal), but the
        // target-always rule keeps it in the text as `a=0 b=0`. Drop that branch and this test fails.
        let rows = vec![pp_row("Noise", "n", true, 1)];
        let target = Rc::new(("T".to_string(), "k".to_string(), true));
        let (listed, equal_left) = census_pair_key_list_text(
            &census_histogram_map(&census_samples(&rows)),
            &census_histogram_map(&census_samples(&rows)),
            Some(&target),
            CENSUS_PAIR_KEY_LIST_BUDGET_BYTES,
        );
        assert!(listed.starts_with("(T,k,true):a=0 b=0"), "{listed}");
        assert_eq!(
            equal_left, 1,
            "the one equal Noise key is counted, not listed"
        );
    }

    #[test]
    fn the_census_pair_count_delta_prints_the_deciding_counts() {
        let rel = CensusPairRelation::CountDelta {
            selector: Rc::new(CensusSelector::AllBlocking),
            cmp: CensusDeltaCmp::DeltaAtMost,
            k: 0,
            measure: CensusMeasure::MeasureOccurrences,
        };
        let a = vec![pp_row("A", "x", true, 1), pp_row("B", "y", true, 1)];
        let b = a.clone();
        let detail = match run_census_pair_check(&Observed(a.clone()), &Observed(b.clone()), &rel) {
            CheckVerdict::Held { detail } => detail,
            other => panic!("expected held, got {other:?}"),
        };
        assert!(
            detail.contains("selected_a=2 selected_b=2 delta=0"),
            "{detail}"
        );
        let mut a3 = a.clone();
        a3.push(pp_row("C", "z", true, 1));
        let detail = match run_census_pair_check(&Observed(a3), &Observed(b), &rel) {
            CheckVerdict::DidNotHold { detail } => detail,
            other => panic!("expected did-not-hold, got {other:?}"),
        };
        assert!(
            detail.contains("selected_a=3 selected_b=2 delta=1"),
            "{detail}"
        );
    }

    #[test]
    fn the_census_pair_verdict_ignores_the_print_budget() {
        // The verdict comes from the full histograms; the list is separately budgeted. A tiny budget
        // cuts the deciding key out of the text, yet the verdict is still did-not-hold.
        let mut a = vec![pp_row("T", "k", true, 2)];
        let b = vec![pp_row("T", "k", true, 1)];
        for i in 0..3 {
            a.push(pp_row("Filler", &format!("f{i}"), true, 1));
        }
        let rel = CensusPairRelation::DifferByExactlyKey {
            key: Rc::new(CensusRelationKey {
                diagnostic_class: "T".to_string(),
                subject_name: "k".to_string(),
            }),
        };
        assert!(!pair_holds(&a, &b, &rel));
        let target = Rc::new(("T".to_string(), "k".to_string(), true));
        let (listed, _) = census_pair_key_list_text(
            &census_histogram_map(&census_samples(&a)),
            &census_histogram_map(&census_samples(&b)),
            Some(&target),
            30,
        );
        assert!(listed.starts_with("(T,k,true):a=2 b=1"), "{listed}");
        assert!(listed.ends_with(" and 3 more"), "{listed}");
    }

    /// THE BUDGET IS PRODUCTION'S, NOT THE HELPER'S PARAMETER. `run_census_pair_check` passes
    /// CENSUS_PAIR_KEY_LIST_BUDGET_BYTES itself, so a test that only ever passes its own budget never
    /// sees that constant: with the constant raised to `usize::MAX` every one of those stays green. This
    /// route drives the real constant -- 200 differing blocking keys plus the target plus three equal
    /// keys -- and pins the printed shape: the target first and BLOCKING (a target printed as advisory
    /// reads as no differential), the listed keys inside the written-out 2048, the cut summarised by its
    /// exact count, and the equal keys counted separately.
    #[test]
    fn the_census_pair_line_applies_the_production_budget_through_the_route() {
        let mut a = vec![pp_row("T", "k", true, 2)];
        let mut b = vec![pp_row("T", "k", true, 1)];
        for i in 0..200 {
            a.push(pp_row("Cls", &format!("s{i}"), true, 2));
            b.push(pp_row("Cls", &format!("s{i}"), true, 1));
        }
        for i in 0..3 {
            a.push(pp_row("Eq", &format!("e{i}"), true, 1));
            b.push(pp_row("Eq", &format!("e{i}"), true, 1));
        }
        let rel = CensusPairRelation::DifferByExactlyKey {
            key: Rc::new(CensusRelationKey {
                diagnostic_class: "T".to_string(),
                subject_name: "k".to_string(),
            }),
        };
        let detail = match run_census_pair_check(&Observed(a), &Observed(b), &rel) {
            CheckVerdict::DidNotHold { detail } => detail,
            other => panic!("expected did-not-hold, got {other:?}"),
        };
        assert!(
            detail.contains("differing=(T,k,true):a=2 b=1,"),
            "the target stands first, as blocking: {detail}"
        );
        let listed = detail
            .split_once("differing=")
            .expect("a differing= segment")
            .1
            .split_once(" equal_keys_left_out=")
            .expect("the equal-key count follows the list")
            .0;
        let (keys, tail) = listed
            .split_once(" and ")
            .expect("the cut is summarised, never silent");
        assert_eq!(tail, "115 more", "the exact count cut off: {listed}");
        assert!(
            keys.len() <= 2048,
            "the listed keys are bounded by 2048 bytes, got {}",
            keys.len()
        );
        assert!(detail.contains("equal_keys_left_out=3"), "{detail}");
    }

    /// THE PRINTED DELTA IS THE RELATION'S OWN MEASURE, SIGN AND ALL. Under `Rows` the selected
    /// population is counted as rows, under `Occurrences` its `count` fields are summed; with every row
    /// carrying 1 the two agree, so only rows of other counts separate them. Here `Rows` gives 2 - 3 and
    /// `Occurrences` would give 5 - 9, and the difference is NEGATIVE: a print that took the other
    /// measure, or the absolute value, prints different numbers.
    #[test]
    fn the_census_pair_count_delta_prints_the_rows_measure_with_its_sign() {
        let a = vec![pp_row("A", "x", true, 3), pp_row("B", "y", true, 2)];
        let b = vec![
            pp_row("A", "x", true, 4),
            pp_row("B", "y", true, 4),
            pp_row("C", "z", true, 1),
        ];
        let delta_eq = CensusPairRelation::CountDelta {
            selector: Rc::new(CensusSelector::AllBlocking),
            cmp: CensusDeltaCmp::DeltaEq,
            k: -1,
            measure: CensusMeasure::MeasureRows,
        };
        let detail =
            match run_census_pair_check(&Observed(a.clone()), &Observed(b.clone()), &delta_eq) {
                CheckVerdict::Held { detail } => detail,
                other => panic!("expected held, got {other:?}"),
            };
        assert!(
            detail.contains("selected_a=2 selected_b=3 delta=-1"),
            "{detail}"
        );
        let delta_floor = CensusPairRelation::CountDelta {
            selector: Rc::new(CensusSelector::AllBlocking),
            cmp: CensusDeltaCmp::DeltaAtLeast,
            k: 0,
            measure: CensusMeasure::MeasureRows,
        };
        let detail = match run_census_pair_check(&Observed(a), &Observed(b), &delta_floor) {
            CheckVerdict::DidNotHold { detail } => detail,
            other => panic!("expected did-not-hold, got {other:?}"),
        };
        assert!(
            detail.contains("selected_a=2 selected_b=3 delta=-1"),
            "a negative delta does not reach AtLeast 0: {detail}"
        );
    }

    fn assert_occurrences(
        rows: &[CompileDiagnosticCensusRow],
        selector: Rc<CensusSelector>,
        expected: i64,
    ) {
        let census = Observed(rows.to_vec());
        for (k, matches) in [(expected, true), (expected + 1, false)] {
            let predicate = fixture::count_predicate(
                selector.clone(),
                fixture::cmp_eq(),
                k,
                fixture::measure_occurrences(),
            );
            assert_eq!(
                held(run_census_check(&predicate, &census)),
                matches,
                "{predicate:?}"
            );
        }
    }

    #[test]
    fn the_complement_selector_counts_only_blocking_rows_outside_the_pinned_key() {
        let rows = [
            pp_row("A", "key", true, 1),
            pp_row("A", "elsewhere", true, 1),
            pp_row("B", "key", true, 1),
            pp_row("B", "elsewhere", false, 1),
        ];
        let b = fixture::severity_blocking();
        assert_occurrences(
            &rows,
            fixture::selector_located("A".into(), "key".into(), b),
            1,
        );
        assert_occurrences(
            &rows,
            fixture::selector_not_located("A".into(), "key".into(), b),
            2,
        );
        assert_occurrences(&rows, fixture::selector_all_blocking(), 3);
    }

    #[test]
    fn the_filtered_selector_applies_the_class_and_subject_axes_independently() {
        let rows = [
            pp_row("A", "Broken", true, 1),
            pp_row("A", "Other", true, 1),
            pp_row("B", "Broken", true, 1),
            pp_row("B", "Other", false, 1),
        ];
        let b = fixture::severity_blocking();
        let either = fixture::severity_either();
        let class = |name: &str| fixture::class_is(name.into());
        let contains = |text: &str| fixture::subject_contains(text.into());
        let outside = fixture::subject_is_not("Broken".into());
        let filtered = |cf, sf, severity, n| {
            assert_occurrences(&rows, fixture::selector_filtered(cf, sf, severity), n);
        };
        filtered(class("A"), outside.clone(), b, 1);
        filtered(
            fixture::class_any(),
            fixture::subject_is("Broken".into()),
            b,
            2,
        );
        filtered(class("B"), fixture::subject_any(), b, 1);
        filtered(class("B"), fixture::subject_any(), either, 2);
        filtered(fixture::class_any(), contains("Broken"), b, 2);
        filtered(class("B"), contains("Broken"), b, 1);
        filtered(class("A"), contains("ther"), b, 1);
        filtered(fixture::class_any(), contains("missing"), b, 0);
        filtered(fixture::class_any(), fixture::subject_any(), either, 4);
        filtered(fixture::class_any(), fixture::subject_any(), b, 3);
        assert_occurrences(
            &rows[..1],
            fixture::selector_filtered(class("A"), outside, b),
            0,
        );
    }

    #[test]
    fn a_census_count_predicate_holds_only_on_the_measured_sum_and_comparator() {
        let rows = [
            pp_row("TypeMismatch", "a", true, 2),
            pp_row("UnresolvedType", "b", true, 3),
            pp_row("Deprecation", "c", false, 7),
        ];
        let b = fixture::severity_blocking();
        let classes = |names, severity| fixture::selector_classes(rc_vec(names), severity);
        let mismatch = classes(vec!["TypeMismatch".into()], b);
        assert_occurrences(&rows, fixture::selector_all_blocking(), 5);
        assert_occurrences(&rows, fixture::selector_all_rows(), 12);
        assert_occurrences(&rows, classes(vec![], b), 5);
        assert_occurrences(&rows, classes(vec![], fixture::severity_either()), 12);
        assert_occurrences(&rows, classes(vec![], fixture::severity_advisory()), 7);
        assert_occurrences(&rows, mismatch.clone(), 2);
        assert_occurrences(
            &rows,
            fixture::selector_located("UnresolvedType".into(), "b".into(), b),
            3,
        );
        let census = Observed(rows.to_vec());
        let all = fixture::selector_all_blocking();
        let ge = fixture::cmp_at_least();
        for (left, cmp, right, expected) in [
            (all.clone(), ge, mismatch.clone(), true),
            (all.clone(), fixture::cmp_eq(), mismatch.clone(), false),
            (mismatch.clone(), ge, all, false),
            (mismatch.clone(), ge, mismatch, true),
        ] {
            let predicate = fixture::selector_counts_eq_predicate(left, cmp, right);
            assert_eq!(held(run_census_check(&predicate, &census)), expected);
        }
    }

    #[test]
    fn rows_and_occurrences_diverge_exactly_where_the_measures_differ() {
        let one = pp_row("T", "x", true, 1);
        for (rows, n, sum) in [
            (vec![pp_row("T", "x", true, 2)], 1, 2),
            (vec![one.clone(), one], 2, 2),
            (vec![], 0, 0),
        ] {
            let observed = Observed(rows);
            for (measure, k) in [
                (fixture::measure_occurrences(), sum),
                (fixture::measure_rows(), n),
            ] {
                let predicate = fixture::count_predicate(
                    fixture::selector_all_blocking(),
                    fixture::cmp_eq(),
                    k,
                    measure,
                );
                assert!(held(run_census_check(&predicate, &observed)));
            }
            let any_row = fixture::count_predicate(
                fixture::selector_all_blocking(),
                fixture::cmp_at_least(),
                1,
                fixture::measure_rows(),
            );
            assert_eq!(held(run_census_check(&any_row, &observed)), n > 0);
        }
    }

    #[test]
    fn a_count_delta_holds_only_on_the_measured_selector_and_comparator() {
        let all = fixture::selector_all_blocking();
        let eq = fixture::delta_cmp_eq();
        let ge = fixture::delta_cmp_at_least();
        let le = fixture::delta_cmp_at_most();
        let x = pp_row("Wall", "x", true, 1);
        let xx = pp_row("Wall", "x", true, 2);
        let base = [x.clone()];
        let more = [xx.clone()];
        let two_more = [xx.clone(), pp_row("Other", "a", true, 1)];
        let delta = |a: &[CompileDiagnosticCensusRow],
                     b: &[CompileDiagnosticCensusRow],
                     selector,
                     cmp,
                     k| {
            let relation = fixture::census_relation_count_delta(
                selector,
                cmp,
                k,
                fixture::measure_occurrences(),
            );
            pair_holds(a, b, &relation)
        };
        assert!(delta(&more, &base, all.clone(), ge, 1));
        assert!(delta(&two_more, &base, all.clone(), ge, 1));
        assert!(delta(&more, &base, all.clone(), eq, 1));
        assert!(!delta(&two_more, &base, all.clone(), eq, 1));
        assert!(!delta(&base, &base, all.clone(), ge, 1));
        assert!(delta(&base, &more, all.clone(), le, 0));
        assert!(!delta(&more, &base, all.clone(), le, 0));

        let noisy = [
            x.clone(),
            pp_row("Other", "a", true, 1),
            pp_row("Other", "b", true, 1),
        ];
        let wall =
            fixture::selector_classes(rc_vec(vec!["Wall".into()]), fixture::severity_blocking());
        assert!(delta(&more, &noisy, wall, ge, 1));
        assert!(!delta(&more, &noisy, all, ge, 1));
        let annotated = [x, pp_row("Note", "n", false, 3)];
        let notes = |s| fixture::selector_classes(rc_vec(vec!["Note".into()]), s);
        assert!(!delta(
            &annotated,
            &base,
            notes(fixture::severity_blocking()),
            ge,
            1
        ));
        assert!(delta(
            &annotated,
            &base,
            notes(fixture::severity_either()),
            ge,
            1
        ));
    }

    #[test]
    fn a_refusal_never_masks_a_later_disagreement_in_the_conjunction() {
        // FIX 5: the runner's conjunction must rank a definite disagreement (DidNotHold) ABOVE an
        // unobserved refusal (Refused), the way the deleted builtin's `census_verdict_all` did. A refusal
        // seen BEFORE a disagreement must not turn a DID-NOT-HOLD claim into UNOBSERVED.
        let refused = CheckVerdict::Refused(FixtureCheckRefusal::RowMalformed {
            decl: "x".to_string(),
            detail: "runner had no answer".to_string(),
        });
        let refused_second = CheckVerdict::Refused(FixtureCheckRefusal::RowMalformed {
            decl: "y".to_string(),
            detail: "second refusal".to_string(),
        });
        let disagreed = CheckVerdict::DidNotHold {
            detail: "sum != k".to_string(),
        };
        let held = CheckVerdict::Held {
            detail: String::new(),
        };
        // A refusal BEFORE a disagreement still ranks as a disagreement.
        assert!(matches!(
            rank_fixture_check_verdicts(&[refused.clone(), disagreed.clone()]),
            RankedChecks::Disagreed
        ));
        // The disagreement is the top rank wherever it sits.
        assert!(matches!(
            rank_fixture_check_verdicts(&[held.clone(), disagreed.clone(), refused.clone()]),
            RankedChecks::Disagreed
        ));
        // Refusals only -> the FIRST is reported as unobserved (not the second).
        match rank_fixture_check_verdicts(&[refused.clone(), refused_second]) {
            RankedChecks::Unobserved { cause } => {
                assert!(cause.to_string().contains("runner had no answer"));
            }
            other => panic!("expected unobserved, got {other:?}"),
        }
        // All held -> pass.
        assert!(matches!(
            rank_fixture_check_verdicts(&[held.clone(), held]),
            RankedChecks::Pass
        ));
    }

    /// THE ACQUIRE-ONCE STRUCTURE (fixes the census cache). The previous route memoized the census fold
    /// on the fixture TEXT across the claim; but a census is a function of the source AND the live
    /// corpus files it imports (gunbc.census_memo_seed_growth), so a lifetime text key could not fix
    /// WHICH files a compile read. The route now acquires one observation per DISTINCT operand, once per
    /// claim, and predicates read their operand by slot. This guard pins the structure that guarantees
    /// it (dedup by content in `plan_check`/`intern_single`), without compiling.
    #[test]
    fn a_census_operand_is_acquired_once_per_distinct_source() {
        let census_check = |src: &str| {
            fixture_check(
                vec![RunnerFixtureModule {
                    path: FIXTURE_SOURCE_PATH.to_string(),
                    body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                        content: src.to_string(),
                    }),
                }],
                FIXTURE_SOURCE_PATH,
                FixtureAcquisition::MeasureArmedSingleSource,
                CompileExpectation::CensusExpected {
                    predicate: Rc::new(CensusPredicate::ExactBlocking {
                        rows: rc_rows(Vec::new()),
                    }),
                },
            )
        };
        // CONTROL (1): two predicates over BYTE-IDENTICAL operands plan to the SAME slot, so the caller
        // folds that operand exactly once and both read the same acquired observation.
        let mut operands: Vec<FixtureOperand> = Vec::new();
        let first = plan_check(&census_check("module std.x; let a = 1;"), &mut operands);
        let second = plan_check(&census_check("module std.x; let a = 1;"), &mut operands);
        assert_eq!(
            operands.len(),
            1,
            "byte-identical operands must yield one operand, hence one fold"
        );
        match (first, second) {
            (CheckPlan::Census { slot: a }, CheckPlan::Census { slot: b }) => assert_eq!(a, b),
            other => panic!("expected two census plans, got {other:?}"),
        }
        // CONTROL (2): two operands that DIFFER IN BYTES under the SAME module path get independent
        // slots (independent folds) -- grouping is by content, not by the module name.
        let mut operands: Vec<FixtureOperand> = Vec::new();
        let a = plan_check(&census_check("module std.x; let a = 1;"), &mut operands);
        let b = plan_check(&census_check("module std.x; let a = 2;"), &mut operands);
        assert_eq!(
            operands.len(),
            2,
            "differing bytes under one module name are independent observations"
        );
        match (a, b) {
            (CheckPlan::Census { slot: sa }, CheckPlan::Census { slot: sb }) => assert_ne!(sa, sb),
            other => panic!("expected two census plans, got {other:?}"),
        }
        // A readout check carries its own source and registers NO census operand (it drives the readout,
        // not the fold), so it is never mistaken for a duplicate census compile.
        let mut operands: Vec<FixtureOperand> = Vec::new();
        let readout = fixture_check(
            vec![RunnerFixtureModule {
                path: FIXTURE_SOURCE_PATH.to_string(),
                body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                    content: "module std.x;".to_string(),
                }),
            }],
            FIXTURE_SOURCE_PATH,
            FixtureAcquisition::MeasureArmedSingleSource,
            CompileExpectation::UnnamedRefusalExpected {
                rendered_path: "src/x.rs".to_string(),
            },
        );
        assert!(matches!(
            plan_check(&readout, &mut operands),
            CheckPlan::Readout { .. }
        ));
        assert!(operands.is_empty(), "a readout registers no census operand");

        // MULTI-MODULE (layer 2): acquisition-once holds ACROSS THE MODULE LIST, keyed on the canonical
        // (entry, [(path, content)]) form. Two byte-identical manifests intern to ONE operand (one host
        // fold); two that differ in ANY module's bytes get independent operands -- the manifest is its
        // bytes, not its module names, exactly as for a single source.
        let paths = vec!["m/peer.dag".to_string(), "m/entry.dag".to_string()];
        let mut manifest_operands: Vec<FixtureOperand> = Vec::new();
        let c1 = intern_manifest(
            &mut manifest_operands,
            &paths,
            &["peer".to_string(), "entry".to_string()],
            "m/entry.dag",
        );
        let c2 = intern_manifest(
            &mut manifest_operands,
            &paths,
            &["peer".to_string(), "entry".to_string()],
            "m/entry.dag",
        );
        assert_eq!(c1, c2, "byte-identical manifests share one acquired fold");
        assert_eq!(manifest_operands.len(), 1, "one manifest, one operand");
        let c3 = intern_manifest(
            &mut manifest_operands,
            &paths,
            &["peer".to_string(), "entry CHANGED".to_string()],
            "m/entry.dag",
        );
        assert_ne!(
            c1, c3,
            "a differing module byte is a different subject, so an independent fold"
        );
        assert_eq!(
            manifest_operands.len(),
            2,
            "the differing manifest is a second operand"
        );
    }

    /// THE INTERNING IS STRUCTURALLY INJECTIVE AND ORDER-SENSITIVE (P1 fix, executing the real
    /// interner). There is no serialization and no delimiter, so the counterexample that a delimiter key
    /// admits — a path/content split landing on the same bytes as a different split — gets SEPARATE
    /// operands, and reordering the modules gets its own operand because order is not claimed immaterial
    /// to the host compile. Acquisition-once means identical inputs only.
    #[test]
    fn the_manifest_operand_interning_is_structurally_injective() {
        let m = |paths: &[&str],
                 contents: &[&str],
                 entry: &str|
         -> (Vec<String>, Vec<String>, String) {
            (
                paths.iter().map(|s| s.to_string()).collect(),
                contents.iter().map(|s| s.to_string()).collect(),
                entry.to_string(),
            )
        };
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let base = m(&["p0", "p1"], &["c0", "c1"], "p1");
        let base_slot = intern_manifest(&mut ops, &base.0, &base.1, &base.2);
        assert_eq!(
            intern_manifest(&mut ops, &base.0, &base.1, &base.2),
            base_slot,
            "identical"
        );
        assert_eq!(ops.len(), 1, "one manifest, one operand");

        // Differing ENTRY.
        let d_entry = m(&["p0", "p1"], &["c0", "c1"], "p0");
        assert_ne!(
            intern_manifest(&mut ops, &d_entry.0, &d_entry.1, &d_entry.2),
            base_slot,
            "entry"
        );
        // Differing PATH.
        let d_path = m(&["p0", "pXX"], &["c0", "c1"], "p1");
        assert_ne!(
            intern_manifest(&mut ops, &d_path.0, &d_path.1, &d_path.2),
            base_slot,
            "path"
        );
        // Differing CONTENT.
        let d_content = m(&["p0", "p1"], &["c0", "cXX"], "p1");
        assert_ne!(
            intern_manifest(&mut ops, &d_content.0, &d_content.1, &d_content.2),
            base_slot,
            "content"
        );
        // Differing ORDER: same (path, content) pairs, swapped -> a separate operand.
        let reordered = m(&["p1", "p0"], &["c1", "c0"], "p1");
        assert_ne!(
            intern_manifest(&mut ops, &reordered.0, &reordered.1, &reordered.2),
            base_slot,
            "order is part of the subject"
        );
        // THE DELIMITER COUNTEREXAMPLE (would collide under a control-character-joined key): a split
        // of 'a' + 'b\u{2}c' versus 'a\u{2}b' + 'c' is two distinct subjects, not one.
        let delim_a = m(&["a"], &["b\u{2}c"], "e");
        let delim_b = m(&["a\u{2}b"], &["c"], "e");
        let slot_a = intern_manifest(&mut ops, &delim_a.0, &delim_a.1, &delim_a.2);
        let slot_b = intern_manifest(&mut ops, &delim_b.0, &delim_b.1, &delim_b.2);
        assert_ne!(
            slot_a, slot_b,
            "the delimiter counterexample must not share an operand"
        );

        // Every distinct subject above got its own operand: base + entry + path + content + order + two
        // delimiter halves = 7.
        assert_eq!(ops.len(), 7, "one operand per distinct structured subject");
    }

    /// AN EMPTY MANIFEST IS A TYPED REFUSAL, NOT A PANIC (P1 fix, executing the real planner). The
    /// multi-module branch only guards `len > 1`, and the single-module branch reads `modules[0]`, so an
    /// empty list would have unwrapped. plan_check now refuses it before either.
    #[test]
    fn an_empty_manifest_gets_a_typed_refusal_not_a_panic() {
        let empty = fixture_check(
            Vec::new(),
            "m/entry.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            CompileExpectation::CensusExpected {
                predicate: Rc::new(CensusPredicate::ExactBlocking {
                    rows: rc_rows(Vec::new()),
                }),
            },
        );
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let plan = plan_check(&empty, &mut ops);
        assert!(
            matches!(
                plan,
                CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestNotSingleModule { module_count: 0 }
                }
            ),
            "an empty manifest must be the typed module_count: 0 refusal, got {plan:?}"
        );
        assert!(ops.is_empty(), "a refused manifest registers no operand");
    }

    /// THE HERMETIC READOUT/PROJECTION ARMS ARE REALIZED AND THE UNSUPPORTED ARMS STILL REFUSE WITHOUT
    /// REGISTERING A PARTIAL OPERAND (executing the real planner). After the readout route change a
    /// hermetic `Text` (readout) and `Projection` arm fold through the host realization — they plan a
    /// `ReadoutHermetic`/`Projection` over the interned manifest and register exactly the one complete
    /// operand they read. The arms the host realization cannot answer — a `Refusal`/`UnnamedRefusal`
    /// (needs the single-module render selection), a census-pair, or a tree-file member — are still
    /// refused by name with the operand list left empty, so a half-built subject is never folded.
    #[test]
    fn unsupported_multi_module_arms_refuse_without_registering_a_partial_operand() {
        let two_inline = || -> Vec<RunnerFixtureModule> {
            vec![
                RunnerFixtureModule {
                    path: "m/peer.dag".to_string(),
                    body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                        content: "module m.peer\n".to_string(),
                    }),
                },
                RunnerFixtureModule {
                    path: "m/entry.dag".to_string(),
                    body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                        content: "module m.entry\n".to_string(),
                    }),
                },
            ]
        };
        // HERMETIC TEXT arm over a manifest is REALIZED (this is the readout route change): it plans a
        // ReadoutHermetic over the interned manifest operand and registers EXACTLY that one operand (the
        // fold the emission/census/projection arms share) — never a refused arm and never a partial
        // half-built subject. The emitted bytes come from the same host outcome, no second compile.
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let text = fixture_check(
            two_inline(),
            "m/entry.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            CompileExpectation::EmittedTextExpected {
                emitted_file: "src/m_entry.rs".to_string(),
                includes: rc_vec(Vec::new()),
                excludes: rc_vec(Vec::new()),
            },
        );
        assert!(
            matches!(
                plan_check(&text, &mut ops),
                CheckPlan::ReadoutHermetic { slot: 0 }
            ),
            "a hermetic readout arm must be realized (ReadoutHermetic), not refused"
        );
        assert!(
            ops.len() == 1,
            "a realized hermetic text check registers exactly one (complete) operand, got {}",
            ops.len()
        );

        // HERMETIC PROJECTION arm over a manifest is REALIZED: it plans a Projection over the interned
        // operand and registers exactly one operand.
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let proj = fixture_check(
            two_inline(),
            "m/entry.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            projection_fns("m.peer", "f", Vec::new()),
        );
        assert!(
            matches!(
                plan_check(&proj, &mut ops),
                CheckPlan::Projection { slot: 0 }
            ),
            "a hermetic projection arm must be realized (Projection), not refused"
        );
        assert!(
            ops.len() == 1,
            "a realized hermetic projection check registers exactly one operand, got {}",
            ops.len()
        );

        // REFUSAL arm over a manifest is STILL refused by name (it needs the single-module render
        // selection the host fold does not provide).
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let refusal = fixture_check(
            two_inline(),
            "m/entry.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            CompileExpectation::UnnamedRefusalExpected {
                rendered_path: "m/entry.dag".to_string(),
            },
        );
        assert!(
            matches!(
                plan_check(&refusal, &mut ops),
                CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: 2,
                        ..
                    }
                }
            ),
            "a hermetic unnamed-refusal arm must be refused by name, not folded"
        );
        assert!(
            ops.is_empty(),
            "a refused refusal arm registers no partial operand"
        );

        // Census-pair arm over a manifest.
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let pair = fixture_check(
            two_inline(),
            "m/entry.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            CompileExpectation::CensusPairExpected {
                source_b: "module other\n".to_string(),
                relation: Rc::new(CensusPairRelation::BlockingHistogramsEqual),
            },
        );
        assert!(
            matches!(
                plan_check(&pair, &mut ops),
                CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported { .. }
                }
            ),
            "a hermetic census-pair arm must be refused by name, not folded"
        );
        assert!(
            ops.is_empty(),
            "a refused pair registers no partial operand"
        );

        // Tree-file member of a census manifest.
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let tree = fixture_check(
            vec![
                RunnerFixtureModule {
                    path: "m/peer.dag".to_string(),
                    body: Rc::new(RunnerFixtureBody::TreeFileFixtureContent {
                        read_from: "fixtures/peer.dag".to_string(),
                    }),
                },
                RunnerFixtureModule {
                    path: "m/entry.dag".to_string(),
                    body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                        content: "module m.entry\n".to_string(),
                    }),
                },
            ],
            "m/entry.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            CompileExpectation::CensusExpected {
                predicate: Rc::new(CensusPredicate::ExactBlocking {
                    rows: rc_rows(Vec::new()),
                }),
            },
        );
        assert!(
            matches!(
                plan_check(&tree, &mut ops),
                CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::MultiModuleTreeFileUnsupported { .. }
                }
            ),
            "a tree-file member must be refused by name"
        );
        assert!(
            ops.is_empty(),
            "a refused tree-file manifest registers no partial operand"
        );
    }

    /// A MANIFEST THE HOST REFUSES projects to the typed `NotRunnable` (executing the real planner AND
    /// the shared fold, not a variant-classification stub). A duplicate-path manifest plans to a Census
    /// operand, and folding it through the SAME `fold_operand` the runner uses yields `NotRunnable` — the
    /// same observation the existing "never read as an empty census" control then refuses, so an
    /// `AllRows Eq 0` over it is never held. Missing-entry is the same projection.
    #[test]
    fn a_manifest_the_host_refuses_projects_to_not_runnable() {
        let dup = fixture_check(
            vec![
                RunnerFixtureModule {
                    path: "m/dup.dag".to_string(),
                    body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                        content: "module m.a\n".to_string(),
                    }),
                },
                RunnerFixtureModule {
                    path: "m/dup.dag".to_string(),
                    body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                        content: "module m.b\n".to_string(),
                    }),
                },
            ],
            "m/dup.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            CompileExpectation::CensusExpected {
                predicate: Rc::new(CensusPredicate::ExactBlocking {
                    rows: rc_rows(Vec::new()),
                }),
            },
        );
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let plan = plan_check(&dup, &mut ops);
        let slot = match plan {
            CheckPlan::Census { slot } => slot,
            other => panic!("a duplicate-path census plans to a Census operand, got {other:?}"),
        };
        assert!(
            matches!(
                fold_operand(&ops[slot]),
                super::CompileDiagnosticCensus::NotRunnable(_)
            ),
            "a duplicate-path manifest must fold to the typed NotRunnable, not an observed histogram"
        );

        // Missing entry: the entry names no supplied source.
        let missing = fixture_check(
            vec![
                RunnerFixtureModule {
                    path: "m/a.dag".to_string(),
                    body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                        content: "module m.a\n".to_string(),
                    }),
                },
                RunnerFixtureModule {
                    path: "m/b.dag".to_string(),
                    body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                        content: "module m.b\n".to_string(),
                    }),
                },
            ],
            "m/absent.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            CompileExpectation::CensusExpected {
                predicate: Rc::new(CensusPredicate::ExactBlocking {
                    rows: rc_rows(Vec::new()),
                }),
            },
        );
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let slot = match plan_check(&missing, &mut ops) {
            CheckPlan::Census { slot } => slot,
            other => panic!("a missing-entry census plans to a Census operand, got {other:?}"),
        };
        assert!(
            matches!(
                fold_operand(&ops[slot]),
                super::CompileDiagnosticCensus::NotRunnable(_)
            ),
            "a missing-entry manifest must fold to the typed NotRunnable"
        );
    }

    /// A CENSUS THAT COULD NOT BE TAKEN IS NEVER READ AS AN EMPTY CENSUS, not even by a predicate that
    /// SHARES a `NotRunnable` operand. This is the control the manager named: the acquire-once makes the
    /// same `NotRunnable` observation visible to every predicate over that operand, and each must refuse
    /// rather than answer "zero blocking" / "sum == 0" for a compile that never produced a histogram.
    #[test]
    fn a_not_runnable_observation_is_never_read_as_an_empty_census() {
        let not_runnable = super::CompileDiagnosticCensus::NotRunnable(
            "compile_dag_diagnostic_census: the compile panicked".to_string(),
        );
        let pin = CensusPredicate::ExactBlocking {
            rows: rc_rows(Vec::new()),
        };
        let sum = CensusPredicate::Count {
            selector: Rc::new(CensusSelector::AllBlocking),
            cmp: CensusCmp::CountAtLeast,
            k: 0,
            measure: CensusMeasure::MeasureOccurrences,
        };
        // The two order-agnostic new predicates must obey the SAME gate: a compile that never produced
        // a histogram is the typed refusal, never a SelectorCountsEq read as `0 == 0` (Held) and never a
        // PrimaryBlockingClass read as "no blocking rows" (DidNotHold) -- both must REFUSE.
        let counts_eq = CensusPredicate::SelectorCountsEq {
            selector_a: Rc::new(CensusSelector::AllBlocking),
            cmp: CensusCmp::CountEq,
            selector_b: Rc::new(CensusSelector::Classes {
                classes: rc_vec(vec!["MissingField".to_string()]),
                severity: Severity::SeverityBlocking,
            }),
        };
        let primary = CensusPredicate::PrimaryBlockingClass {
            expected_class: "MissingField".to_string(),
        };
        // Predicates over the SAME shared observation all refuse -- including the 0==0 trap arm.
        for predicate in [&pin, &sum, &counts_eq, &primary] {
            match run_census_check(predicate, &not_runnable) {
                CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable { .. }) => {}
                other => {
                    panic!("a NotRunnable census must be the runner's typed refusal, got {other:?}")
                }
            }
        }
        // A census that RAN with no blocking rows is NOT the same as one that could not run: the empty
        // histogram is an observation and `Count { AllBlocking, AtLeast, 0 }` over it holds.
        let empty = super::CompileDiagnosticCensus::Observed(Vec::new());
        assert!(matches!(
            run_census_check(&sum, &empty),
            CheckVerdict::Held { .. }
        ));
    }

    /// AN EMPTY EMISSION MUST NOT PASS A POSITIVE CONTROL (P1(2) discriminator, executing the real
    /// comparator). The multi-module census arm had discarded the emitted-file list and module count, so
    /// a positive control reduced to "zero diagnostics" would green on a compile that emitted nothing or
    /// produced no module. Here the SAME host outcome the census reads is inspected for the three facts
    /// the original arity/omission/collision controls required: completed, at least one emitted file, a
    /// positive module count — each failure is DID-NOT-HOLD (the compile answered; the subject is not what
    /// the control claims), never a refusal. And a compile that could not run (`NotRunnable`) is the typed
    /// `CensusNotRunnable`, so "did not run" is never read as "emitted nothing".
    #[test]
    fn an_empty_or_incomplete_emission_does_not_pass_a_positive_control() {
        let no_blocking: Vec<super::CompileDiagnosticCensusRow> = Vec::new();
        let obs = |completed: bool, module_count: i64, emitted_files: usize| Observation {
            census: super::CompileDiagnosticCensus::Observed(no_blocking.clone()),
            emission: Some(EmissionFacts {
                completed,
                module_count,
                emitted_files,
                emitted: Vec::new(),
                resolved_rust_functions: Vec::new(),
            }),
        };
        // The genuine positive control: completed, one emitted file, one module -> HELD.
        assert!(matches!(
            run_completed_emission_check(&obs(true, 1, 1)),
            CheckVerdict::Held { .. }
        ));
        // EMPTY EMISSION: completed, one module, ZERO emitted files -> DID-NOT-HOLD, not held.
        match run_completed_emission_check(&obs(true, 1, 0)) {
            CheckVerdict::DidNotHold { detail } => assert!(
                detail.contains("emitted_files=0"),
                "the did-not-hold must print the empty emission it rejected: {detail}"
            ),
            other => panic!("an empty emission must be did-not-hold, got {other:?}"),
        }
        // ZERO MODULES: completed, one file, ZERO modules -> DID-NOT-HOLD.
        assert!(matches!(
            run_completed_emission_check(&obs(true, 0, 1)),
            CheckVerdict::DidNotHold { .. }
        ));
        // REFUSED COMPILE: not completed -> DID-NOT-HOLD (the compile answered; it refused).
        assert!(matches!(
            run_completed_emission_check(&obs(false, 1, 0)),
            CheckVerdict::DidNotHold { .. }
        ));
        // A COMPILE THAT COULD NOT RUN is the typed CensusNotRunnable, never an empty emission read as a
        // failure to emit.
        let could_not_run = Observation {
            census: super::CompileDiagnosticCensus::NotRunnable("the compile panicked".to_string()),
            emission: None,
        };
        match run_completed_emission_check(&could_not_run) {
            CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable { .. }) => {}
            other => panic!("a not-runnable compile must be the typed refusal, got {other:?}"),
        }
    }

    /// HERMETIC TEXT READS THE RENDERED BYTES FROM THE SAME OUTCOME (P1 discriminator, executing the
    /// real comparator). A hermetic text check must compare against the emitted `(path, content)` the
    /// fold ALREADY rendered (retained in `emission.emitted`), never a second compile and never the
    /// measure-armed render-nothing fold. A present needle HELD; an absent required needle is
    /// DID-NOT-HOLD (the subject differs); a clean compile that did not emit the named path is the
    /// TYPED `ReadPathNotEmitted` refusal — a misspelled path must not pass as a discriminating red,
    /// the same rule the single-source `Text` arm records.
    #[test]
    fn hermetic_text_reads_the_rendered_bytes_from_the_same_outcome() {
        let obs = |emitted: Vec<(String, String)>| Observation {
            census: super::CompileDiagnosticCensus::Observed(Vec::new()),
            emission: Some(EmissionFacts {
                completed: true,
                module_count: 1,
                emitted_files: emitted.len(),
                emitted,
                resolved_rust_functions: Vec::new(),
            }),
        };
        let o = obs(vec![(
            "m/a.rs".to_string(),
            "fn answer() -> i64 { 42 }".to_string(),
        )]);
        assert!(matches!(
            run_readout_hermetic_check("m/a.rs", &["answer".to_string()], &[], &o),
            CheckVerdict::Held { .. }
        ));
        match run_readout_hermetic_check("m/a.rs", &["missing".to_string()], &[], &o) {
            CheckVerdict::DidNotHold { detail } => {
                assert!(
                    detail.contains("missing_include"),
                    "the did-not-hold must name the missing include: {detail}"
                );
            }
            other => panic!("an absent needle must be did-not-hold, got {other:?}"),
        }
        match run_readout_hermetic_check("m/absent.rs", &["x".to_string()], &[], &o) {
            CheckVerdict::Refused(FixtureCheckRefusal::ReadPathNotEmitted { .. }) => {}
            other => panic!(
                "a clean compile that did not emit the read path must be the typed refusal, got {other:?}"
            ),
        }
    }

    #[test]
    fn a_refused_hermetic_compile_reports_compile_refused_with_the_blocking_diagnostics() {
        let refused_obs = || Observation {
            census: super::CompileDiagnosticCensus::Observed(vec![
                super::CompileDiagnosticCensusRow {
                    diagnostic_class: "SomeBlockingClass".to_string(),
                    subject_name: "some/blocking_subject".to_string(),
                    blocking: true,
                    count: 2,
                    rendered_pair: None,
                },
                super::CompileDiagnosticCensusRow {
                    diagnostic_class: "LoudNonBlocking".to_string(),
                    subject_name: "non/blocking_subject".to_string(),
                    blocking: false,
                    count: 9,
                    rendered_pair: None,
                },
            ]),
            emission: Some(EmissionFacts {
                completed: false,
                module_count: 1,
                emitted_files: 0,
                emitted: Vec::new(),
                resolved_rust_functions: Vec::new(),
            }),
        };
        match run_readout_hermetic_check("m/a.rs", &["x".to_string()], &[], &refused_obs()) {
            CheckVerdict::Refused(refusal @ FixtureCheckRefusal::CompileRefused { .. }) => {
                let text = refusal.to_string();
                assert!(
                    text.contains("(\"SomeBlockingClass\", \"some/blocking_subject\", 2)"),
                    "the refusal must name the blocking row with its class, subject and count: {text}"
                );
                assert!(
                    !text.contains("LoudNonBlocking") && !text.contains("non/blocking_subject"),
                    "the refusal must omit the non-blocking row: {text}"
                );
                assert!(
                    !text.contains("clean"),
                    "a refused compile must never be reported as clean: {text}"
                );
            }
            other => panic!("a refused hermetic compile must be CompileRefused, got {other:?}"),
        }
        match run_projection_check(&projection_contains("m", "f", "x"), &refused_obs()) {
            CheckVerdict::Refused(refusal @ FixtureCheckRefusal::CompileRefused { .. }) => {
                let text = refusal.to_string();
                assert!(
                    text.contains("(\"SomeBlockingClass\", \"some/blocking_subject\", 2)"),
                    "the projection arm must name the blocking row with its class, subject and count: {text}"
                );
                assert!(
                    !text.contains("LoudNonBlocking") && !text.contains("non/blocking_subject"),
                    "the projection arm must omit the non-blocking row: {text}"
                );
                assert!(
                    !text.contains("clean"),
                    "a refused compile must never be reported as clean: {text}"
                );
            }
            other => panic!(
                "a refused compile must be CompileRefused on the projection arm, got {other:?}"
            ),
        }
    }

    #[test]
    fn a_completed_hermetic_compile_still_reports_its_own_harness_error() {
        let completed_obs = Observation {
            census: super::CompileDiagnosticCensus::Observed(Vec::new()),
            emission: Some(EmissionFacts {
                completed: true,
                module_count: 1,
                emitted_files: 1,
                emitted: vec![(
                    "m/a.rs".to_string(),
                    "fn answer() -> i64 { 42 }".to_string(),
                )],
                resolved_rust_functions: Vec::new(),
            }),
        };
        match run_readout_hermetic_check("m/absent.rs", &["x".to_string()], &[], &completed_obs) {
            CheckVerdict::Refused(FixtureCheckRefusal::ReadPathNotEmitted { .. }) => {}
            other => panic!(
                "a clean compile with an unemitted read path must stay ReadPathNotEmitted, got {other:?}"
            ),
        }
        match run_projection_check(
            &projection_contains("m", "missing_fn", "x"),
            &completed_obs,
        ) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => panic!(
                "a clean compile with an absent declaration must stay ProjectionDeclarationAbsent, got {other:?}"
            ),
        }
    }

    /// THE PROJECTION PINS ORDERED PARAMETER NAMES AND REFUSES AN ABSENT DECLARATION (P1 discriminator,
    /// executing the real comparator). This is the check inexpressible as emitted text: ordered
    /// EXACTITY of the registry-grain parameter names. An exact ordered match HELD; a WRONG ORDER is
    /// DID-NOT-HOLD (ordered equality is real, not set membership); a named `(owner, declaration)` the
    /// projection never produced is the TYPED `ProjectionDeclarationAbsent` refusal — a mistyped name
    /// must not pass as a discriminating red, the same rule as an unemitted read path.
    /// THE CHECK BUILDER FOR TESTS. The emitted `CompileFixtureCheck` pairs a manifest with one
    /// expectation, each behind the shared `Rc` the emitter renders; this states the four facts a
    /// claim carries flat, in the order the `.dag` declares them, and does the nesting. It builds only
    /// the emitted records - it decides nothing the route decides.
    fn fixture_check(
        modules: Vec<RunnerFixtureModule>,
        entry: &str,
        acquisition: FixtureAcquisition,
        expectation: CompileExpectation,
    ) -> CompileFixtureCheck {
        CompileFixtureCheck {
            fixture: Rc::new(RunnerFixtureManifest {
                modules: Rc::new(im::Vector::from(
                    modules.into_iter().map(Rc::new).collect::<Vec<_>>(),
                )),
                entry: entry.to_string(),
                acquisition,
            }),
            expectation: Rc::new(expectation),
        }
    }

    /// THE SHARED-VECTOR WRAPPERS for the emitted records' `Rc<Vec<..>>` fields: the emitter renders a
    /// `.dag` `List` that way, so a test states a plain `Vec` and hands it over.
    fn rc_vec<T: Clone>(xs: Vec<T>) -> Rc<im::Vector<T>> {
        Rc::new(im::Vector::from(xs))
    }

    fn rc_rows(xs: Vec<ExpectedCensusRow>) -> Rc<im::Vector<Rc<ExpectedCensusRow>>> {
        Rc::new(im::Vector::from(
            xs.into_iter()
                .map(Rc::new)
                .collect::<Vec<Rc<ExpectedCensusRow>>>(),
        ))
    }

    /// THE ROW CONSTRUCTORS for the three resolved-rust-fn arms: each builds ONE arm of the emitted
    /// `CompileExpectation` coproduct directly (`gunbc.instruments.multi_module_compile_fixture`), so a
    /// test states the claim in the `.dag`'s own vocabulary and the route's checker is the only reader.
    fn projection_fns(owner: &str, declaration: &str, params: Vec<String>) -> CompileExpectation {
        CompileExpectation::ResolvedRustFnsExpected {
            owner_module: owner.to_string(),
            declaration_name: declaration.to_string(),
            ordered_parameter_names: Rc::new(im::Vector::from(params)),
        }
    }

    fn projection_contains(owner: &str, declaration: &str, parameter: &str) -> CompileExpectation {
        CompileExpectation::ResolvedRustFnContainsExpected {
            owner_module: owner.to_string(),
            declaration_name: declaration.to_string(),
            parameter_name: parameter.to_string(),
        }
    }

    fn projection_lacks(owner: &str, declaration: &str, parameter: &str) -> CompileExpectation {
        CompileExpectation::ResolvedRustFnLacksExpected {
            owner_module: owner.to_string(),
            declaration_name: declaration.to_string(),
            parameter_name: parameter.to_string(),
        }
    }

    #[test]
    fn projection_pins_ordered_parameter_names_and_refuses_an_absent_declaration() {
        let sig = super::ResolvedRustFnSignature {
            owner_module: "m".to_string(),
            declaration_name: "f".to_string(),
            ordered_parameter_names: vec!["x".to_string(), "y".to_string()],
        };
        let obs = Observation {
            census: super::CompileDiagnosticCensus::Observed(Vec::new()),
            emission: Some(EmissionFacts {
                completed: true,
                module_count: 1,
                emitted_files: 1,
                emitted: Vec::new(),
                resolved_rust_functions: vec![sig],
            }),
        };
        assert!(matches!(
            run_projection_check(
                &projection_fns("m", "f", vec!["x".to_string(), "y".to_string()]),
                &obs
            ),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check(
            &projection_fns("m", "f", vec!["y".to_string(), "x".to_string()]),
            &obs,
        ) {
            CheckVerdict::DidNotHold { detail } => {
                assert!(
                    detail.contains("observed_params"),
                    "the did-not-hold must print the observed vs expected order: {detail}"
                );
            }
            other => panic!("a wrong parameter ORDER must be did-not-hold, got {other:?}"),
        }
        match run_projection_check(&projection_fns("m", "absent", Vec::new()), &obs) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => {
                panic!("an absent (owner, declaration) must be the typed refusal, got {other:?}")
            }
        }
        // THE OWNER IS LOAD-BEARING: a right declaration NAME under the WRONG OWNER must be the typed
        // refusal, not a held match. The lookup keys on BOTH `owner_module` and `declaration_name`; a
        // projection keyed only on the name would green this, letting a name collision across modules
        // pass as the signature of the named owner. Only `(m, f)` exists, so `(not_m, f)` is absent.
        match run_projection_check(
            &projection_fns("not_m", "f", vec!["x".to_string(), "y".to_string()]),
            &obs,
        ) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => {
                panic!("a right name under a wrong owner must be the typed refusal, got {other:?}")
            }
        }
        // CONTAINMENT is membership of the ONE named parameter, independent of the rest of the list:
        // `Contains("x")` HELD (x is present) while `Contains("z")` is DID-NOT-HOLD (z is absent), and
        // an incidental extra parameter would not flip `Contains("x")`. The `Lacks` form is its dual.
        assert!(matches!(
            run_projection_check(&projection_contains("m", "f", "x"), &obs),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check(&projection_contains("m", "f", "z"), &obs) {
            CheckVerdict::DidNotHold { detail } => {
                assert!(
                    detail.contains("observed_contains=false"),
                    "the did-not-hold must record that the named parameter is absent: {detail}"
                );
            }
            other => panic!("a contained-absent parameter must be did-not-hold, got {other:?}"),
        }
        assert!(matches!(
            run_projection_check(&projection_lacks("m", "f", "z"), &obs),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check(&projection_lacks("m", "f", "x"), &obs) {
            CheckVerdict::DidNotHold { .. } => {}
            other => {
                panic!("a parameter that is present must make lacks did-not-hold, got {other:?}")
            }
        }
        // FAIL-CLOSED: the `Lacks` form on an ABSENT row is the typed refusal, never a did-not-hold and
        // never held — a missing row must not green a "lacks parameter" red (the collision fail-open).
        match run_projection_check(&projection_lacks("m", "absent", "anything"), &obs) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => panic!("lacks on an absent row must be the typed refusal, got {other:?}"),
        }
        match run_projection_check(&projection_contains("m", "absent", "anything"), &obs) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => panic!("contains on an absent row must be the typed refusal, got {other:?}"),
        }
    }

    /// A DROPPED MODULE MUST NOT PASS A MODULE-COUNT PIN (the manager's discriminator, executing the
    /// real comparator). A pin of `== 3` is an obligation that EVERY module of a 3-module manifest was
    /// compiled; a compiler that silently dropped one (reporting 2) must be DID-NOT-HOLD, not held — a
    /// bare `> 0` / `AtLeast 0` would green on it, which is exactly why the count is pinned with `Eq`.
    /// The comparison is the SAME `CensusCmp` algebra `row_count` uses: `Eq` is exact, `AtLeast` is a
    /// lower bound. A compile that could not run is the typed `CensusNotRunnable`, never a zero count.
    #[test]
    fn a_dropped_module_fails_an_exact_module_count_pin() {
        let no_blocking: Vec<super::CompileDiagnosticCensusRow> = Vec::new();
        let obs = |module_count: i64| Observation {
            census: super::CompileDiagnosticCensus::Observed(no_blocking.clone()),
            emission: Some(EmissionFacts {
                completed: true,
                module_count,
                emitted_files: 1,
                // The module-count check reads only `module_count`; the emitted bytes and the registry
                // projection are irrelevant to it, so both are empty here.
                emitted: Vec::new(),
                resolved_rust_functions: Vec::new(),
            }),
        };
        // The honest pin: 3 modules compiled, expected 3 -> HELD.
        assert!(matches!(
            run_module_count_check(&CensusCmp::CountEq, 3, &obs(3)),
            CheckVerdict::Held { .. }
        ));
        // A DROPPED MODULE: 2 compiled, expected 3 -> DID-NOT-HOLD (the compile answered; it dropped one).
        match run_module_count_check(&CensusCmp::CountEq, 3, &obs(2)) {
            CheckVerdict::DidNotHold { detail } => {
                assert!(
                    detail.contains("module_count=2") && detail.contains("k=3"),
                    "the did-not-hold must print the count it rejected: {detail}"
                );
            }
            other => {
                panic!("a dropped module under an exact pin must be did-not-hold, got {other:?}")
            }
        }
        // The SAME dropped count SATISFIES a lower bound (a `> 0`-style pin would green here — which is
        // why an exact obligation pins `Eq`, not `AtLeast`).
        assert!(matches!(
            run_module_count_check(&CensusCmp::CountAtLeast, 1, &obs(2)),
            CheckVerdict::Held { .. }
        ));
        // A compile that could not run is the typed refusal, never a zero count read as did-not-hold.
        let could_not_run = Observation {
            census: super::CompileDiagnosticCensus::NotRunnable("the compile panicked".to_string()),
            emission: None,
        };
        match run_module_count_check(&CensusCmp::CountEq, 3, &could_not_run) {
            CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable { .. }) => {}
            other => panic!("a not-runnable compile must be the typed refusal, got {other:?}"),
        }
    }

    /// ACQUISITION, NOT MODULE COUNT, DECIDES THE FOLD (P1(1) discriminator, executing the real planner).
    /// Two checks with the IDENTICAL module count (one) and the identical completed-emission expectation,
    /// differing only in their DECLARED acquisition, get DIFFERENT plans: the hermetic manifest folds
    /// through the host realization to a CompletedEmission plan; the measure-armed single source — which
    /// renders nothing and reports no emitted file or module count — is refused by name. A dispatch keyed
    /// on `modules.len()` could not tell these two one-module checks apart; this proves it does not.
    #[test]
    fn acquisition_not_module_count_decides_the_positive_control_fold() {
        // One-module HERMETIC manifest with a positive control: folds through the host realization.
        let hermetic = fixture_check(
            vec![RunnerFixtureModule {
                path: "e/single.dag".to_string(),
                body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                    content: "module e.single\n".to_string(),
                }),
            }],
            "e/single.dag",
            FixtureAcquisition::HermeticRenderedManifest,
            CompileExpectation::CompletedEmissionExpected,
        );
        let mut ops: Vec<FixtureOperand> = Vec::new();
        match plan_check(&hermetic, &mut ops) {
            CheckPlan::CompletedEmission { slot } => assert_eq!(slot, 0),
            other => panic!(
                "a one-module hermetic positive control must plan to CompletedEmission, got {other:?}"
            ),
        }

        // One-module MEASURE-ARMED single source with the SAME positive control: the render-nothing fold
        // has no emission to report, so the check is refused by name, never answered from the empty render.
        let measure_armed = fixture_check(
            vec![RunnerFixtureModule {
                path: FIXTURE_SOURCE_PATH.to_string(),
                body: Rc::new(RunnerFixtureBody::InlineFixtureContent {
                    content: "module e.single\n".to_string(),
                }),
            }],
            FIXTURE_SOURCE_PATH,
            FixtureAcquisition::MeasureArmedSingleSource,
            CompileExpectation::CompletedEmissionExpected,
        );
        let mut ops: Vec<FixtureOperand> = Vec::new();
        match plan_check(&measure_armed, &mut ops) {
            CheckPlan::Refused {
                refusal: FixtureCheckRefusal::PositiveControlNotHermetic,
            } => {}
            other => panic!(
                "a positive control over the measure-armed fold must refuse by name, got {other:?}"
            ),
        }
    }
}
