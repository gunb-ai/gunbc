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
use crate::v1_interpreter::{InterpContext, Value};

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

/// A parsed row. Kept local and closed: every field the comparison reads is here, and a field that
/// is not here is not read (a decoy field on the `.dag` row would otherwise look like a fact).
struct ParsedModule {
    /// Where the module's bytes enter the compile.
    path: String,
    /// Where they come from.
    body: ParsedBody,
}

enum ParsedBody {
    Inline(String),
    /// A tree file, relative to the workspace root; the runner reads it, so the file stays the
    /// authority and the row keeps only the path.
    TreeFile(String),
}

enum ParsedExpectation {
    /// Zero blocking diagnostics, and the named emitted file carries every `includes` and none of
    /// `excludes`.
    Text {
        emitted_file: String,
        includes: Vec<String>,
        excludes: Vec<String>,
    },
    /// THE PRESENCE CONTROL. A clean compile that did NOT emit every named path is a `DidNotHold`
    /// (the compile answered and the row is wrong), NOT the harness's `ReadPathNotEmitted` refusal
    /// that `Text` raises on the same absence. This is the arm a claim whose WHOLE obligation is
    /// "the route renders this body" writes: an unobserved leg counts on neither side and so can
    /// never be the discriminating red, whereas a dropped render must be a disagreement. The
    /// emitted-file list is read from the SAME single route compile `Text` uses (no second compile).
    Paths { paths: Vec<String> },
    /// The compile's blocking diagnostic set is EXACTLY these `(class, subject)` pairs, over the
    /// compile that renders `rendered_path`.
    Refusal {
        rendered_path: String,
        rows: Vec<(String, String)>,
    },
    /// The compile must be refused and the row names no diagnostic -- the shape
    /// the deleted untyped compile check had when a claim negated it, which could only answer "was it
    /// refused". Not a wildcard: a clean compile is a DID-NOT-HOLD here. `rendered_path` is the
    /// path the deleted builtin passed into the compile, which decides what the compile renders and
    /// therefore which diagnostics it raises; dropping it is a different compile.
    UnnamedRefusal { rendered_path: String },
    /// THE WHOLE BLOCKING HISTOGRAM, pinned. The moved `compile_dag_diagnostic_census` corpus: each
    /// `(class, subject)` and how many times the compiler reported it. The compile is the CENSUS
    /// fold (`emit_host::compile_dag_diagnostic_census`), measure-armed and rendering nothing -- the
    /// same fold the deleted seed call drove -- so the row's verdict is equal to the claim's before
    /// the move BY CONSTRUCTION, not by an author re-pinning a count. The comparison is a multiset
    /// over `(class, subject, count)`: severity is not authorable (the compiler owns the partition),
    /// and an observed census that cannot be taken is the runner's `CensusNotRunnable`, reported as a
    /// typed refusal -- never a held histogram (the red control of this work item).
    ///
    /// THE ARM CARRIES THE DECLARED `.dag` VALUE, unread. The route's only job here is to acquire the
    /// census and hand the row's own `CensusPredicate` to
    /// `gunbc.instruments.multi_module_compile_fixture.census_predicate_holds`, which owns every axis
    /// of it: severity, class, subject, the two measures, the comparator, the multiset rule. A Rust
    /// mirror of that shape was the second authority this arm refuses to be -- its red control is
    /// `test.claim.census_predicates_decide_in_dag_witness`, which decides the same arms over the
    /// same types. A predicate the typechecker admits but the `.dag` entry cannot answer is the
    /// runner's `CensusJudgmentUnavailable`, never a held claim.
    Census { predicate: Value },
    /// TWO COMPILES COMPARED, one claim = one row. The `compile_dag_diagnostic_census` corpus that
    /// did not assert one histogram but a RELATION between two compiles (the deleted accessors
    /// `census_histograms_equal`, `census_blocking_histograms_equal`,
    /// `censuses_differ_by_exactly_the_target_key`). `source_a` is the row's single module (compiled by
    /// the census fold, as `Census`); `source_b` is the second source carried in the expectation.
    /// Both compiles reuse the SAME fold inside the SAME panic boundary; if either is not runnable the
    /// result is the typed `CensusPairNotRunnable` naming which side -- never a clean or equal verdict
    /// (the pair arm's own red control). It is deliberately NOT two `Census` rows with pinned
    /// histograms: pinning both sides' counts freezes today's numbers and turns a relation into a
    /// change detector, and a relation needs an independent referent, not two snapshots
    /// (gunbc.design_argument::fail_closed).
    CensusPair { source_b: String, relation: Value },
    /// THE POSITIVE EMISSION CONTROL over the hermetic host fold: compile completed, zero blocking
    /// diagnostics, at least one emitted file, positive module count. Realized only on a
    /// `HermeticRenderedManifest` operand, whose fold the runner already reads once in `observe`; the
    /// facts come from that SAME host outcome (no second compile, no re-derived digest — the digests
    /// are plain `String` in the outcome and nonempty by their fixed-width-hex producers). A `Single`
    /// (measure-armed, render-nothing) operand asked for this is refused by name: rendering nothing
    /// cannot evidence an emission.
    CompletedEmission,
    /// THE MODULE COUNT, PINNED, over the hermetic host fold: the host's `module_count` compared with
    /// `k` by the row's own declared `CensusCmp`, which the route passes unread to
    /// `gunbc.instruments.multi_module_compile_fixture.census_cmp_holds` (`CountEq` pins "== k" — that
    /// the compile processed exactly k modules; `CountAtLeast` pins ">= k"). Read from the SAME
    /// hermetic host outcome `CompletedEmission` reads, never a second
    /// compile. A `Single` (measure-armed) operand reports no module count and is refused by name.
    ModuleCount { cmp: Value, k: i64 },
    /// THE STRUCTURED REGISTRY PROJECTION over the hermetic host fold: the resolved-registry
    /// signature for `(owner_module, declaration_name)`, compared by `compare`. The exact form pins
    /// `ordered_parameter_names` for ORDERED EQUALITY; the containment forms pin only whether one
    /// named parameter is a MEMBER (present / absent) of that list — the faithful port of a witness
    /// that asserted `resolved_rust_fn_has_parameter` / its negation, which tests membership of one
    /// parameter and must NOT flip on an incidental parameter added or reordered by an unrelated
    /// emitter change. This is the one check inexpressible as emitted text: the emitted Rust folds
    /// params into a rendering (emit_ident/resource transforms), so a text `includes` on the emitted
    /// file cannot pin the ORDER and MEMBERSHIP of the authored parameter names at registry grain —
    /// only the registry projection can. It reads `resolved_rust_functions` from the SAME hermetic
    /// host outcome `CompletedEmission` reads (no second compile). A `Single` (measure-armed) operand
    /// builds no such projection and is refused by name. When the named `(owner, declaration)` is
    /// absent that is the harness's, not the subject's: a typed refusal (`ProjectionDeclarationAbsent`),
    /// never a did-not-hold that would let a mistyped name pass as discriminating — including for the
    /// `Lacks` form, where an absent row must not green a "lacks parameter" red. A present signature
    /// whose comparison fails is `DidNotHold` (the subject differs).
    Projection {
        owner_module: String,
        declaration_name: String,
        compare: ProjectionCompare,
    },
}

/// HOW the resolved-registry signature's ordered parameter names are compared, as a CLOSED set: the
/// exact whole list, or containment of one named parameter (present / absent). Exact is the whole-list
/// obligation; Contains/Lacks are the faithful `has_parameter` / `!has_parameter` oracles, which pin
/// only membership of the named parameter so an incidental parameter change cannot flip them.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ProjectionCompare {
    Exact(Vec<String>),
    Contains(String),
    Lacks(String),
}

struct ParsedCheck {
    modules: Vec<ParsedModule>,
    entry: String,
    acquisition: Acquisition,
    expectation: ParsedExpectation,
}

/// HOW THE FIXTURE'S BYTES REACH A COMPILER, declared by the manifest's constructor (the `.dag`
/// `FixtureAcquisition`). Dispatching on this rather than on `modules.len()` is what keeps a
/// one-module HERMETIC fixture on the render-everything host fold (so its emission controls survive)
/// and a one-module MEASURE-ARMED census fixture on the render-nothing fold (so its pinned histogram
/// is the one the compiler actually raises under the armed bracket). The two folds share the
/// diagnostic representation but not their semantics; module count does not decide between them.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Acquisition {
    Single,
    Manifest,
}

fn str_field(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
    name: &str,
) -> Result<String, String> {
    match ctx.field(fields, name) {
        Some(Value::Str(s)) => Ok(s.to_string()),
        Some(other) => Err(format!(
            "field `{name}` is `{}`, expected String",
            ctx.format_value(other)
        )),
        None => Err(format!("field `{name}` is absent")),
    }
}

fn str_list_field(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
    name: &str,
) -> Result<Vec<String>, String> {
    match ctx.field(fields, name) {
        Some(Value::List(items)) => {
            let mut out = Vec::with_capacity(items.len());
            for item in items.iter() {
                match item {
                    Value::Str(s) => out.push(s.to_string()),
                    other => {
                        return Err(format!(
                            "list field `{name}` carries `{}`, expected String",
                            ctx.format_value(other)
                        ))
                    }
                }
            }
            Ok(out)
        }
        Some(other) => Err(format!(
            "field `{name}` is `{}`, expected List<String>",
            ctx.format_value(other)
        )),
        None => Err(format!("field `{name}` is absent")),
    }
}

/// A FIELD THE ROUTE CARRIES WITHOUT READING IT: the declared `.dag` value a census arm hands to the
/// `.dag` entry that owns its semantics. Absent is the runner's refusal naming the field (a row that
/// declares no predicate declares no subject); the value itself is never inspected here, because the
/// one authority for what it means is the `.dag` declaration it is passed to. A shape the `.dag`
/// cannot answer for is refused there as `CensusJudgmentUnavailable`, and an authored shape the
/// typechecker rejects never reaches this route at all.
fn declared_field(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
    name: &str,
) -> Result<Value, String> {
    ctx.field(fields, name)
        .cloned()
        .ok_or_else(|| format!("field `{name}` is absent"))
}

fn record_fields<'a>(
    ctx: &InterpContext,
    value: &'a Value,
    expected_type: &str,
) -> Result<&'a [(crate::v1_interpreter::Symbol, Value)], String> {
    match value {
        Value::Record { type_name, fields } if ctx.sym_eq(*type_name, expected_type) => {
            Ok(fields.as_slice())
        }
        other => Err(format!(
            "expected a `{expected_type}` record, got `{}`",
            ctx.format_value(other)
        )),
    }
}

fn parse_row(ctx: &InterpContext, value: &Value) -> Result<Vec<ParsedCheck>, String> {
    let fields = record_fields(ctx, value, COMPILE_FIXTURE_ROW_TYPE)?;
    let checks = match ctx.field(fields, "checks") {
        Some(Value::List(items)) => items.clone(),
        Some(other) => {
            return Err(format!(
                "`checks` is `{}`, expected List<CompileFixtureCheck>",
                ctx.format_value(other)
            ))
        }
        None => return Err("`checks` is absent".to_string()),
    };
    let mut parsed = Vec::with_capacity(checks.len());
    for check in checks.iter() {
        let check_fields = record_fields(ctx, check, "CompileFixtureCheck")?;
        let fixture = ctx
            .field(check_fields, "fixture")
            .ok_or_else(|| "`fixture` is absent".to_string())?;
        let fixture_fields = record_fields(ctx, fixture, "RunnerFixtureManifest")?;
        let entry = str_field(ctx, fixture_fields, "entry")?;
        // THE DECLARED ACQUISITION CONTRACT, read from the manifest the constructor built. Not derived
        // from the module count.
        let acquisition_value = ctx
            .field(fixture_fields, "acquisition")
            .ok_or_else(|| "`acquisition` is absent".to_string())?;
        let acquisition = match acquisition_value {
            Value::Variant { variant_name, .. } => match ctx.resolve(*variant_name).as_str() {
                "MeasureArmedSingleSource" => Acquisition::Single,
                "HermeticRenderedManifest" => Acquisition::Manifest,
                other => {
                    return Err(format!(
                        "`FixtureAcquisition` variant `{other}` is not one the runner realizes"
                    ))
                }
            },
            other => {
                return Err(format!(
                    "`acquisition` is `{}`, expected a FixtureAcquisition",
                    ctx.format_value(other)
                ))
            }
        };
        let modules_value = ctx
            .field(fixture_fields, "modules")
            .ok_or_else(|| "`modules` is absent".to_string())?;
        let modules_list = match modules_value {
            Value::List(items) => items.clone(),
            other => {
                return Err(format!(
                    "`modules` is `{}`, expected List<RunnerFixtureModule>",
                    ctx.format_value(other)
                ))
            }
        };
        let mut modules = Vec::with_capacity(modules_list.len());
        for module in modules_list.iter() {
            let module_fields = record_fields(ctx, module, "RunnerFixtureModule")?;
            let path = str_field(ctx, module_fields, "path")?;
            let body = ctx
                .field(module_fields, "body")
                .ok_or_else(|| "`body` is absent".to_string())?;
            let parsed_body = match body {
                Value::Variant {
                    variant_name,
                    fields: body_fields,
                    ..
                } => match ctx.resolve(*variant_name).as_str() {
                    "InlineFixtureContent" => {
                        ParsedBody::Inline(str_field(ctx, body_fields, "content")?)
                    }
                    "TreeFileFixtureContent" => {
                        ParsedBody::TreeFile(str_field(ctx, body_fields, "read_from")?)
                    }
                    other => {
                        return Err(format!(
                            "`RunnerFixtureBody` variant `{other}` is not one the runner realizes"
                        ))
                    }
                },
                other => {
                    return Err(format!(
                        "`body` is `{}`, expected a RunnerFixtureBody",
                        ctx.format_value(other)
                    ))
                }
            };
            modules.push(ParsedModule {
                path,
                body: parsed_body,
            });
        }
        let expectation_value = ctx
            .field(check_fields, "expectation")
            .ok_or_else(|| "`expectation` is absent".to_string())?;
        let expectation = match expectation_value {
            Value::Variant {
                variant_name,
                fields: expectation_fields,
                ..
            } => match ctx.resolve(*variant_name).as_str() {
                "EmittedTextExpected" => ParsedExpectation::Text {
                    emitted_file: str_field(ctx, expectation_fields, "emitted_file")?,
                    includes: str_list_field(ctx, expectation_fields, "includes")?,
                    excludes: str_list_field(ctx, expectation_fields, "excludes")?,
                },
                "EmittedPathsPresentExpected" => {
                    let paths = str_list_field(ctx, expectation_fields, "paths")?;
                    // AN EMPTY PRESENCE SET REFUSES AT PARSE, IT DOES NOT HOLD. `EmittedPathsPresentExpected
                    // { paths: [] }` asserts "every one of nothing was emitted": it is vacuously `Held` on
                    // ANY clean compile, so a fixture author who drops the last path (or leaves the list
                    // empty) gets a green row that observes nothing -- the empty-observation narrow (the
                    // same reason `run_required_v2_emission` refuses an empty roster). A presence obligation
                    // must name at least one body, or there is no subject for the row.
                    if paths.is_empty() {
                        return Err(
                            "`EmittedPathsPresentExpected.paths` is empty: a presence obligation that \
                             names no path holds on any clean compile and observes nothing; name at least \
                             one emitted path"
                                .to_string(),
                        );
                    }
                    ParsedExpectation::Paths { paths }
                }
                "RefusalExpected" => {
                    let rendered_path = str_field(ctx, expectation_fields, "rendered_path")?;
                    let rows_value = ctx
                        .field(expectation_fields, "diagnostics")
                        .ok_or_else(|| "`diagnostics` is absent".to_string())?;
                    let rows_list = match rows_value {
                        Value::List(items) => items.clone(),
                        other => {
                            return Err(format!(
                                "`diagnostics` is `{}`, expected List<ExpectedBlockingDiagnostic>",
                                ctx.format_value(other)
                            ))
                        }
                    };
                    let mut rows = Vec::with_capacity(rows_list.len());
                    for row in rows_list.iter() {
                        let row_fields = record_fields(ctx, row, "ExpectedBlockingDiagnostic")?;
                        rows.push((
                            str_field(ctx, row_fields, "diagnostic_class")?,
                            str_field(ctx, row_fields, "subject_name")?,
                        ));
                    }
                    ParsedExpectation::Refusal {
                        rendered_path,
                        rows,
                    }
                }
                "UnnamedRefusalExpected" => ParsedExpectation::UnnamedRefusal {
                    rendered_path: str_field(ctx, expectation_fields, "rendered_path")?,
                },
                "CensusExpected" => ParsedExpectation::Census {
                    predicate: declared_field(ctx, expectation_fields, "predicate")?,
                },
                "CensusPairExpected" => ParsedExpectation::CensusPair {
                    source_b: str_field(ctx, expectation_fields, "source_b")?,
                    relation: declared_field(ctx, expectation_fields, "relation")?,
                },
                "CompletedEmissionExpected" => ParsedExpectation::CompletedEmission,
                "ResolvedRustFnsExpected" => ParsedExpectation::Projection {
                    owner_module: str_field(ctx, expectation_fields, "owner_module")?,
                    declaration_name: str_field(ctx, expectation_fields, "declaration_name")?,
                    compare: ProjectionCompare::Exact(str_list_field(
                        ctx,
                        expectation_fields,
                        "ordered_parameter_names",
                    )?),
                },
                "ResolvedRustFnContainsExpected" => ParsedExpectation::Projection {
                    owner_module: str_field(ctx, expectation_fields, "owner_module")?,
                    declaration_name: str_field(ctx, expectation_fields, "declaration_name")?,
                    compare: ProjectionCompare::Contains(str_field(
                        ctx,
                        expectation_fields,
                        "parameter_name",
                    )?),
                },
                "ResolvedRustFnLacksExpected" => ParsedExpectation::Projection {
                    owner_module: str_field(ctx, expectation_fields, "owner_module")?,
                    declaration_name: str_field(ctx, expectation_fields, "declaration_name")?,
                    compare: ProjectionCompare::Lacks(str_field(
                        ctx,
                        expectation_fields,
                        "parameter_name",
                    )?),
                },
                "ModuleCountExpected" => {
                    let cmp = declared_field(ctx, expectation_fields, "cmp")?;
                    let k = match ctx.field(expectation_fields, "k") {
                        Some(Value::Int(n)) => *n,
                        Some(other) => {
                            return Err(format!(
                                "field `k` is `{}`, expected Int",
                                ctx.format_value(other)
                            ))
                        }
                        None => return Err("field `k` is absent".to_string()),
                    };
                    ParsedExpectation::ModuleCount { cmp, k }
                }
                other => {
                    return Err(format!(
                        "`CompileExpectation` variant `{other}` is not one the runner realizes"
                    ))
                }
            },
            other => {
                return Err(format!(
                    "`expectation` is `{}`, expected a CompileExpectation",
                    ctx.format_value(other)
                ))
            }
        };
        parsed.push(ParsedCheck {
            modules,
            entry,
            acquisition,
            expectation,
        });
    }
    Ok(parsed)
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
    let checks = match parse_row(ctx, value) {
        Ok(checks) => checks,
        Err(cause) => {
            return ClaimOutcome::FixtureCheckRefused {
                cause: FixtureCheckRefusal::RowMalformed {
                    decl: function.to_string(),
                    detail: cause,
                },
            }
        }
    };
    if checks.is_empty() {
        // A row with no check is a claim with no subject. Reporting it as held would be the
        // vacuous green this corpus has already been burned by; reporting it as refused says the
        // row is empty, which is what is wrong with it.
        return ClaimOutcome::FixtureCheckRefused {
            cause: FixtureCheckRefusal::RowMalformed {
                decl: function.to_string(),
                detail: "the row declares no check".to_string(),
            },
        };
    }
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
        let verdict = run_check(ctx, check, &plans[index], &observations);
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

/// THE CENSUS PROJECTION, kept so the unit controls and the readout share the exact diagnostic
/// projection the runner uses. It folds through the same `observe`; the emission facts it drops are
/// read by the positive-control arm via `observe` directly, never from here.
fn fold_operand(operand: &FixtureOperand) -> super::CompileDiagnosticCensus {
    observe(operand).census
}

/// Decide one check's plan: validate it, read its fixture bytes, and register its census operand(s)
/// so each distinct operand is folded exactly once by the caller. A harness refusal is recorded in the
/// plan (never a compile); a readout carries its own source.
fn plan_check(check: &ParsedCheck, operands: &mut Vec<FixtureOperand>) -> CheckPlan {
    // AN EMPTY MANIFEST NAMES NO SUBJECT. Refuse it before any `modules[0]` access (which would panic)
    // and before the multi-module branch (whose guard is `len > 1`, so an empty list fell through it).
    // This is the same typed refusal the wider-than-single case carries, with `module_count: 0` — no
    // new variant; the runner says plainly it got no subject rather than compiling nothing and reporting
    // a verdict.
    if check.modules.is_empty() {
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
    match check.acquisition {
        Acquisition::Manifest => {
            let mut paths = Vec::with_capacity(check.modules.len());
            let mut contents = Vec::with_capacity(check.modules.len());
            for module in &check.modules {
                match &module.body {
                    ParsedBody::Inline(content) => {
                        paths.push(module.path.clone());
                        contents.push(content.clone());
                    }
                    ParsedBody::TreeFile(read_from) => {
                        return CheckPlan::Refused {
                            refusal: FixtureCheckRefusal::MultiModuleTreeFileUnsupported {
                                read_from: read_from.clone(),
                            },
                        }
                    }
                }
            }
            match &check.expectation {
                ParsedExpectation::Census { .. } => CheckPlan::Census {
                    slot: intern_manifest(operands, &paths, &contents, &check.entry),
                },
                ParsedExpectation::CompletedEmission => CheckPlan::CompletedEmission {
                    slot: intern_manifest(operands, &paths, &contents, &check.entry),
                },
                // HERMETIC MODULE COUNT: the host's module_count read from the SAME hermetic host
                // outcome as CompletedEmission — no second compile.
                ParsedExpectation::ModuleCount { .. } => CheckPlan::ModuleCount {
                    slot: intern_manifest(operands, &paths, &contents, &check.entry),
                },
                // HERMETIC TEXT: read the emitted (path, content) from the SAME host outcome the census
                // and positive control read — the fold rendered every module, so this is the layer-1
                // `Text` arm's comparison applied to the manifest's already-rendered bytes. A byte-
                // identical manifest shares its interned operand with the census/emission arms.
                ParsedExpectation::Text { .. } => CheckPlan::ReadoutHermetic {
                    slot: intern_manifest(operands, &paths, &contents, &check.entry),
                },
                // HERMETIC PROJECTION: read resolved_rust_functions from the SAME host outcome. Ordered
                // parameter names are inexpressible as emitted text, which is why this arm exists.
                ParsedExpectation::Projection { .. } => CheckPlan::Projection {
                    slot: intern_manifest(operands, &paths, &contents, &check.entry),
                },
                ParsedExpectation::Refusal { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: check.modules.len(),
                        arm: "refusal".to_string(),
                    },
                },
                ParsedExpectation::UnnamedRefusal { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: check.modules.len(),
                        arm: "unnamed_refusal".to_string(),
                    },
                },
                ParsedExpectation::CensusPair { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: check.modules.len(),
                        arm: "census_pair".to_string(),
                    },
                },
                // THE PRESENCE ARM is authorable on the measure-armed route (the route-compiled
                // single-module fixture), not on the hermetic manifest fold. The hermetic fold reads
                // its emission through the projection/completed-emission arms, each of which names
                // its own obligation; presence is the measure-armed `Text` arm's sibling and is
                // refused here by name rather than silently rerouted.
                ParsedExpectation::Paths { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestArmUnsupported {
                        module_count: check.modules.len(),
                        arm: "paths".to_string(),
                    },
                },
            }
        }
        Acquisition::Single => {
            // THE MEASURE-ARMED SINGLE FOLD takes exactly one module pinned to the emit-check entry
            // path — the shape `single_module_fixture` builds structurally. A wider list under this
            // acquisition is a hand-built manifest the constructor forbids; refuse by name, do not fold.
            if check.modules.len() != 1 {
                return CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::ManifestNotSingleModule {
                        module_count: check.modules.len(),
                    },
                };
            }
            let module = &check.modules[0];
            if module.path != FIXTURE_SOURCE_PATH || check.entry != FIXTURE_SOURCE_PATH {
                return CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::EntryPathNotTheFixturePath {
                        entry: check.entry.clone(),
                        module_path: module.path.clone(),
                        fixture_path: FIXTURE_SOURCE_PATH.to_string(),
                    },
                };
            }
            let source = match &module.body {
                ParsedBody::Inline(content) => content.clone(),
                ParsedBody::TreeFile(read_from) => {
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
            match &check.expectation {
                ParsedExpectation::Census { .. } => CheckPlan::Census {
                    slot: intern_single(operands, &source),
                },
                ParsedExpectation::CensusPair { source_b, .. } => CheckPlan::CensusPair {
                    slot_a: intern_single(operands, &source),
                    slot_b: intern_single(operands, source_b),
                },
                // The measure-armed fold renders nothing; a completed/emitted/module-count control has
                // no subject there. Refused by name, never answered from the empty render. The
                // resolved-registry projection is built by the SAME rendering fold, so a projection over
                // the non-rendering fold has no subject either — the same hermetic-only reason, named by
                // the same refusal rather than a near-duplicate variant.
                ParsedExpectation::CompletedEmission => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::PositiveControlNotHermetic,
                },
                ParsedExpectation::Projection { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::PositiveControlNotHermetic,
                },
                ParsedExpectation::ModuleCount { .. } => CheckPlan::Refused {
                    refusal: FixtureCheckRefusal::PositiveControlNotHermetic,
                },
                _ => CheckPlan::Readout { source },
            }
        }
    }
}

fn run_check(
    ctx: &InterpContext,
    check: &ParsedCheck,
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
        CheckPlan::Census { slot } => match &check.expectation {
            ParsedExpectation::Census { predicate } => {
                run_census_check(ctx, predicate, &observations[*slot].census)
            }
            _ => unreachable!("a census plan pairs with a census expectation"),
        },
        CheckPlan::CompletedEmission { slot } => match &check.expectation {
            ParsedExpectation::CompletedEmission => {
                run_completed_emission_check(&observations[*slot])
            }
            _ => unreachable!(
                "a completed-emission plan pairs with a completed-emission expectation"
            ),
        },
        CheckPlan::ReadoutHermetic { slot } => match &check.expectation {
            ParsedExpectation::Text {
                emitted_file,
                includes,
                excludes,
            } => run_readout_hermetic_check(emitted_file, includes, excludes, &observations[*slot]),
            _ => unreachable!("a hermetic-readout plan pairs with a text expectation"),
        },
        CheckPlan::Projection { slot } => match &check.expectation {
            ParsedExpectation::Projection {
                owner_module,
                declaration_name,
                compare,
            } => run_projection_check(
                owner_module,
                declaration_name,
                compare,
                &observations[*slot],
            ),
            _ => unreachable!("a projection plan pairs with a projection expectation"),
        },
        CheckPlan::ModuleCount { slot } => match &check.expectation {
            ParsedExpectation::ModuleCount { cmp, k } => {
                run_module_count_check(ctx, cmp, *k, &observations[*slot])
            }
            _ => unreachable!("a module-count plan pairs with a module-count expectation"),
        },
        CheckPlan::CensusPair { slot_a, slot_b } => match &check.expectation {
            ParsedExpectation::CensusPair { relation, .. } => run_census_pair_check(
                ctx,
                &observations[*slot_a].census,
                &observations[*slot_b].census,
                relation,
            ),
            _ => unreachable!("a census-pair plan pairs with a census-pair expectation"),
        },
        CheckPlan::Readout { source } => {
            let read_path = match &check.expectation {
                ParsedExpectation::Text { emitted_file, .. } => Some(emitted_file.as_str()),
                ParsedExpectation::Refusal { rendered_path, .. }
                | ParsedExpectation::UnnamedRefusal { rendered_path } => {
                    Some(rendered_path.as_str())
                }
                // UNREACHABLE: the census arm returned above via `run_census_check`, which takes the census
                // fold and reads no emitted file. Named only to keep this match total, so a future arm of
                // `ParsedExpectation` is a compile error here rather than a silently dropped path.
                ParsedExpectation::Census { .. }
                | ParsedExpectation::CensusPair { .. }
                | ParsedExpectation::CompletedEmission
                | ParsedExpectation::ModuleCount { .. }
                | ParsedExpectation::Projection { .. }
                | ParsedExpectation::Paths { .. } => None,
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
            match (&check.expectation, readout) {
        (
            ParsedExpectation::Text {
                emitted_file,
                includes,
                excludes,
            },
            FixtureCheckReadout::Compiled { files },
        ) => {
            let Some((_, content)) = files.iter().find(|(path, _)| path == emitted_file) else {
                // A CLEAN COMPILE THAT DID NOT EMIT THE READ PATH is the harness's, not the
                // subject's: the path named no module of the closure. Answering `false` here would
                // let a misspelled path pass as a discriminating red (the same reasoning the
                // deleted builtin's `ReadPathNotEmitted` arm recorded).
                return CheckVerdict::Refused(FixtureCheckRefusal::ReadPathNotEmitted {
                    read_path: emitted_file.clone(),
                    emitted: files.iter().map(|(path, _)| path.clone()).collect(),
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
                        "arm=emitted_text emitted_file={emitted_file} missing_include={missing:?} \
                         present_exclude={present:?}"
                    ),
                }
            }
        }
        (ParsedExpectation::Refusal { rows, .. }, FixtureCheckReadout::Refused { rows: observed }) => {
            let observed_full = observed.clone();
            let observed: Vec<(String, String)> = observed
                .iter()
                .map(|r| (r.diagnostic_class.clone(), r.subject_name.clone()))
                .collect();
            let located = located_rows(&observed_full);
            if blocking_sets_match(rows, &observed) {
                CheckVerdict::Held {
                    detail: format!("arm=refusal expected={rows:?} observed={located:?}"),
                }
            } else {
                CheckVerdict::DidNotHold {
                    detail: format!("arm=refusal expected={rows:?} observed={located:?}"),
                }
            }
        }
        // The compile decided the opposite of what the row states: a refusal that did not fire, or
        // text expected from a compile that refused. Both are observations, and both did not hold.
        (ParsedExpectation::Text { emitted_file, .. }, FixtureCheckReadout::Refused { rows }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=emitted_text expected=accepted refused={:?} emitted_file={emitted_file}",                     located_rows(&rows)
                ),
            }
        }
        (ParsedExpectation::UnnamedRefusal { .. }, FixtureCheckReadout::Refused { rows }) => {
            // The row asserted only that the compile is refused, and it was. The rows that refused
            // it are printed, because they are what the author of the located expectation reads.
            CheckVerdict::Held {
                detail: format!("arm=unnamed_refusal observed={:?}", located_rows(&rows)),
            }
        }
        (ParsedExpectation::UnnamedRefusal { .. }, FixtureCheckReadout::Compiled { files }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=unnamed_refusal expected=refused observed=clean_compile emitted={} file(s)",
                    files.len()
                ),
            }
        }
        (ParsedExpectation::Refusal { rows, .. }, FixtureCheckReadout::Compiled { files }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=refusal expected=refused observed=clean_compile emitted={} file(s) \
                     expected_blocking={rows:?}",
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
        (ParsedExpectation::Paths { paths }, FixtureCheckReadout::Compiled { files }) => {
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
        (ParsedExpectation::Paths { paths }, FixtureCheckReadout::Refused { rows }) => {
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
        // this match. Named so a future arm of `ParsedExpectation` is a compile error here rather than a
        // silently dropped expectation -- the same reason the `read_path` match names the census arm.
        (ParsedExpectation::Census { .. }, _)
        | (ParsedExpectation::CensusPair { .. }, _)
        | (ParsedExpectation::CompletedEmission, _)
        | (ParsedExpectation::ModuleCount { .. }, _)
        | (ParsedExpectation::Projection { .. }, _) => {
            unreachable!("a census or completed-emission check takes its fold, never the fixture readout")
        }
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
    if facts.completed && blocking == 0 && facts.emitted_files > 0 && facts.module_count > 0 {
        CheckVerdict::Held { detail }
    } else {
        CheckVerdict::DidNotHold { detail }
    }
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
    match &observed.census {
        super::CompileDiagnosticCensus::Observed(_) => {}
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable {
                cause: cause.clone(),
            });
        }
    }
    let Some(facts) = &observed.emission else {
        return CheckVerdict::Refused(FixtureCheckRefusal::PositiveControlNotHermetic);
    };
    let Some((_, content)) = facts.emitted.iter().find(|(path, _)| path == emitted_file) else {
        return CheckVerdict::Refused(FixtureCheckRefusal::ReadPathNotEmitted {
            read_path: emitted_file.to_string(),
            emitted: facts.emitted.iter().map(|(p, _)| p.clone()).collect(),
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
                "arm=hermetic_text emitted_file={emitted_file} missing_include={missing:?} \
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
fn run_projection_check(
    owner_module: &str,
    declaration_name: &str,
    compare: &ProjectionCompare,
    observed: &Observation,
) -> CheckVerdict {
    match &observed.census {
        super::CompileDiagnosticCensus::Observed(_) => {}
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable {
                cause: cause.clone(),
            });
        }
    }
    let Some(facts) = &observed.emission else {
        return CheckVerdict::Refused(FixtureCheckRefusal::PositiveControlNotHermetic);
    };
    let Some(sig) = facts
        .resolved_rust_functions
        .iter()
        .find(|s| s.owner_module == owner_module && s.declaration_name == declaration_name)
    else {
        return CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent {
            owner_module: owner_module.to_string(),
            declaration_name: declaration_name.to_string(),
        });
    };
    // Fail-closed for ALL three forms is already discharged above: an absent (owner, declaration) is
    // the typed ProjectionDeclarationAbsent, so `Lacks` never greens on a missing row. Only a PRESENT
    // signature proceeds to the comparison, where the exact form demands the whole ordered list and
    // the containment forms demand only membership of the one named parameter.
    let (detail, holds) = match compare {
        ProjectionCompare::Exact(expected) => (
            format!(
                "arm=projection exact owner={owner_module} declaration={declaration_name} \
                 observed_params={:?} expected_params={:?}",
                sig.ordered_parameter_names, expected
            ),
            &sig.ordered_parameter_names == expected,
        ),
        ProjectionCompare::Contains(parameter) => (
            format!(
                "arm=projection contains owner={owner_module} declaration={declaration_name} \
                 parameter={parameter:?} observed_params={:?} observed_contains={}",
                sig.ordered_parameter_names,
                sig.ordered_parameter_names.contains(parameter)
            ),
            sig.ordered_parameter_names.contains(parameter),
        ),
        ProjectionCompare::Lacks(parameter) => (
            format!(
                "arm=projection lacks owner={owner_module} declaration={declaration_name} \
                 parameter={parameter:?} observed_params={:?} observed_contains={}",
                sig.ordered_parameter_names,
                sig.ordered_parameter_names.contains(parameter)
            ),
            !sig.ordered_parameter_names.contains(parameter),
        ),
    };
    if holds {
        CheckVerdict::Held { detail }
    } else {
        CheckVerdict::DidNotHold { detail }
    }
}

/// SET EQUALITY, NOT MEMBERSHIP: an extra blocking row is the fixture refusing for a reason its
/// author did not state, and a missing one is the wall not firing. Both are DID-NOT-HOLD, which is
/// the red control of this work item -- a refusal that "fires a different refusal" must not read
/// held, and membership would read held for it. Repeats of one pair are one fact: the host's
/// histogram key groups a diagnostic class occurring several times on one subject under a row per
/// occurrence, and the author states WHICH refusals fired, not how many times.
/// THE CENSUS JUDGMENT'S `.dag` AUTHORITY. Three declarations of
/// `gunbc.instruments.multi_module_compile_fixture` decide every census question this route asks; the
/// route itself decides none. Qualified keys, so the lookup answers for THESE declarations and not for
/// whatever bare slot a same-spelled name occupies (`gunbc.recurring_failure_mode`
/// surface_shorthand_preempts_resolved_identity).
const CENSUS_JUDGMENT_MODULE: &str = "gunbc.instruments.multi_module_compile_fixture";

/// THE ONE OBSERVATION PROJECTION: the host's census rows onto
/// `gunbc.compile_diagnostic_census` `CompileDiagnosticCensusRow`, the value form the judgment entries
/// take. Faithful, not minimal: `rendered_pair` is carried as the row's own `Optional<RenderedPair>`,
/// because a projection that dropped a field to suit the reader would be the route deciding what the
/// census contains. This is the only place the census crosses from host representation into `.dag`
/// value; nothing here compares, selects, sums or classifies -- that is the `.dag` entry's whole job.
fn census_row_value(ctx: &InterpContext, row: &super::CompileDiagnosticCensusRow) -> Value {
    let rendered_pair = match &row.rendered_pair {
        None => Value::Variant {
            type_name: ctx.sym("Optional"),
            variant_name: ctx.sym("Absent"),
            fields: std::rc::Rc::new(Vec::new()),
        },
        Some(super::RenderedPair::Uniform { expected, got }) => Value::Variant {
            type_name: ctx.sym("Optional"),
            variant_name: ctx.sym("Present"),
            fields: std::rc::Rc::new(vec![(ctx.sym("value"), {
                Value::Variant {
                    type_name: ctx.sym("RenderedPair"),
                    variant_name: ctx.sym("Uniform"),
                    fields: std::rc::Rc::new(vec![
                        (ctx.sym("expected"), Value::Str(expected.as_str().into())),
                        (ctx.sym("got"), Value::Str(got.as_str().into())),
                    ]),
                }
            })]),
        },
        Some(super::RenderedPair::Varied {
            distinct_pair_count,
        }) => Value::Variant {
            type_name: ctx.sym("Optional"),
            variant_name: ctx.sym("Present"),
            fields: std::rc::Rc::new(vec![(
                ctx.sym("value"),
                Value::Variant {
                    type_name: ctx.sym("RenderedPair"),
                    variant_name: ctx.sym("Varied"),
                    fields: std::rc::Rc::new(vec![(
                        ctx.sym("distinct_pair_count"),
                        Value::Int(*distinct_pair_count),
                    )]),
                },
            )]),
        },
    };
    Value::Record {
        type_name: ctx.sym("CompileDiagnosticCensusRow"),
        fields: std::rc::Rc::new(vec![
            (
                ctx.sym("diagnostic_class"),
                Value::Str(row.diagnostic_class.as_str().into()),
            ),
            (
                ctx.sym("subject_name"),
                Value::Str(row.subject_name.as_str().into()),
            ),
            (ctx.sym("blocking"), Value::Bool(row.blocking)),
            (ctx.sym("count"), Value::Int(row.count)),
            (ctx.sym("rendered_pair"), rendered_pair),
        ]),
    }
}

/// THE OBSERVED CENSUS AS ONE `.dag` `List<CompileDiagnosticCensusRow>`.
fn census_rows_value(ctx: &InterpContext, rows: &[super::CompileDiagnosticCensusRow]) -> Value {
    crate::v1_interpreter::list_value(
        rows.iter()
            .map(|row| census_row_value(ctx, row))
            .collect::<Vec<Value>>(),
    )
}

/// ONE CALL TO ONE CENSUS JUDGMENT ENTRY, over the claim's own loaded closure. Both failure shapes are
/// the runner's typed `CensusJudgmentUnavailable`, never a verdict: an entry that refused to evaluate
/// and an entry that answered with something other than a `Bool` are equally cases where the authority
/// that owns the semantics had no answer, and an absent answer read either way would be the
/// could-not-measure arm wearing the subject's verdict.
fn census_judgment(
    ctx: &InterpContext,
    decl_name: &str,
    args: &[(Option<String>, Value)],
) -> Result<bool, String> {
    let entry = format!("{CENSUS_JUDGMENT_MODULE}.{decl_name}");
    let answered = crate::v1_interpreter::evaluate_entry(ctx, &entry, args)
        .map_err(|cause| format!("`{entry}` refused to evaluate: {cause}"))?;
    match answered {
        Value::Bool(held) => Ok(held),
        other => Err(format!(
            "`{entry}` answered `{}`, expected a Bool",
            ctx.format_value(&other)
        )),
    }
}

/// THE VERDICT LINE'S OBSERVED SIDE: the rows the judgment was given, in the `(class, subject,
/// blocking, count)` shape an author writes a pinned expectation FROM. Presentation only -- the
/// comparison happened in `.dag`; this exists so a did-not-hold names what the compiler actually
/// reported, the way the refusal arms print the located blocking set.
fn census_rows_brief(rows: &[super::CompileDiagnosticCensusRow]) -> String {
    let rendered = rows
        .iter()
        .map(|row| {
            format!(
                "({}, {}, blocking={}, count={})",
                row.diagnostic_class, row.subject_name, row.blocking, row.count
            )
        })
        .collect::<Vec<String>>()
        .join(", ");
    format!("[{rendered}]")
}

/// THE CENSUS ARM'S DECISION, TAKEN IN `.dag`. The census itself is the acquired observation (folded
/// once per distinct operand by `run_row_checks`); a census that could not be taken is the runner's
/// `CensusNotRunnable` BEFORE any judgment is asked, so an unobserved census is never offered to the
/// `.dag` entry as an empty list. Everything after that -- which arm the predicate is, what its
/// selector selects, which measure sums what, whether the comparator is satisfied, whether the pinned
/// blocking multiset matches -- is answered by `census_predicate_holds` over the row's own declared
/// predicate value, which this route never reads.
fn run_census_check(
    ctx: &InterpContext,
    predicate: &Value,
    observed: &super::CompileDiagnosticCensus,
) -> CheckVerdict {
    let rows = match observed {
        super::CompileDiagnosticCensus::Observed(rows) => rows.as_slice(),
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable {
                cause: cause.clone(),
            });
        }
    };
    let detail = format!(
        "arm=census predicate={} observed={}",
        ctx.format_value(predicate),
        census_rows_brief(rows)
    );
    match census_judgment(
        ctx,
        "census_predicate_holds",
        &[
            (Some("predicate".to_string()), predicate.clone()),
            (Some("rows".to_string()), census_rows_value(ctx, rows)),
        ],
    ) {
        Ok(true) => CheckVerdict::Held { detail },
        Ok(false) => CheckVerdict::DidNotHold { detail },
        Err(cause) => {
            CheckVerdict::Refused(FixtureCheckRefusal::CensusJudgmentUnavailable { cause })
        }
    }
}

/// THE CENSUS-PAIR ARM'S DECISION, TAKEN IN `.dag`. Both censuses are acquired observations folded by
/// the identical measure-armed fold the deleted seed call drove; a side that could not be taken is the
/// typed `CensusPairNotRunnable { side }` naming which, so no relation is ever decided against an
/// operand that never answered -- the pair arm's own red control, unchanged by moving the decision.
/// The relation itself (`HistogramsEqual`, `BlockingHistogramsEqual`, the directional
/// `DifferByExactlyKey` `+1`, and the selected-population `CountDelta`) is the row's own declared value
/// and is read only by `census_pair_relation_holds`, which delegates the histogram comparisons to
/// `gunbc.compile_diagnostic_census`.
fn run_census_pair_check(
    ctx: &InterpContext,
    observed_a: &super::CompileDiagnosticCensus,
    observed_b: &super::CompileDiagnosticCensus,
    relation: &Value,
) -> CheckVerdict {
    let rows_a = match observed_a {
        super::CompileDiagnosticCensus::Observed(rows) => rows.as_slice(),
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusPairNotRunnable {
                side: "a".to_string(),
                cause: cause.clone(),
            });
        }
    };
    let rows_b = match observed_b {
        super::CompileDiagnosticCensus::Observed(rows) => rows.as_slice(),
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusPairNotRunnable {
                side: "b".to_string(),
                cause: cause.clone(),
            });
        }
    };
    let detail = format!(
        "arm=census_pair relation={} source_a={} source_b={}",
        ctx.format_value(relation),
        census_rows_brief(rows_a),
        census_rows_brief(rows_b)
    );
    match census_judgment(
        ctx,
        "census_pair_relation_holds",
        &[
            (Some("relation".to_string()), relation.clone()),
            (Some("source_a".to_string()), census_rows_value(ctx, rows_a)),
            (Some("source_b".to_string()), census_rows_value(ctx, rows_b)),
        ],
    ) {
        Ok(true) => CheckVerdict::Held { detail },
        Ok(false) => CheckVerdict::DidNotHold { detail },
        Err(cause) => {
            CheckVerdict::Refused(FixtureCheckRefusal::CensusJudgmentUnavailable { cause })
        }
    }
}

/// THE MODULE-COUNT PIN, COMPARED IN `.dag`. The count is the hermetic host fold's own fact; the
/// comparison with the row's `k` is the declared `CensusCmp` handed unread to `census_cmp_holds`, the
/// same comparator the census `Count` predicate is decided by -- so a module-count pin and a census
/// count pin cannot mean two different things by `CountEq`, which two Rust `match`es could.
fn run_module_count_check(
    ctx: &InterpContext,
    cmp: &Value,
    k: i64,
    observed: &Observation,
) -> CheckVerdict {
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
        "arm=module_count module_count={} cmp={} k={k}",
        facts.module_count,
        ctx.format_value(cmp)
    );
    match census_judgment(
        ctx,
        "census_cmp_holds",
        &[
            (Some("cmp".to_string()), cmp.clone()),
            (Some("observed".to_string()), Value::Int(facts.module_count)),
            (Some("k".to_string()), Value::Int(k)),
        ],
    ) {
        Ok(true) => CheckVerdict::Held { detail },
        Ok(false) => CheckVerdict::DidNotHold { detail },
        Err(cause) => {
            CheckVerdict::Refused(FixtureCheckRefusal::CensusJudgmentUnavailable { cause })
        }
    }
}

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
        let mut rows: Vec<(String, String)> = rows.to_vec();
        rows.sort();
        rows.dedup();
        rows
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

    /// A context over the smallest program that normalizes, so the route has the interner it needs
    /// to read a row. The row itself is handed in as data; the boundary is about the compile the
    /// route runs, not about how the row was authored.
    fn probe_ctx() -> InterpContext {
        let result =
            crate::v1_compiler_compile::compile_to_resolved(Rc::new(im::vector![Rc::new(
                SourceFile {
                    path: "fixture/row_boundary.dag".to_string(),
                    content: "module fixture.row_boundary\n\nfn probe() -> Int { 1 }\n".to_string(),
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
    use super::*;
    use crate::v1_compiler_compile::SourceFile;
    use crate::v1_interpreter::ExecutionMode;
    use std::rc::Rc;

    /// A CONTEXT OVER A PROGRAM THAT DECLARES NO CENSUS AUTHORITY. These controls are about what the
    /// ROUTE does with an observation and with a judgment it cannot get, so the honest state is a
    /// closure where `gunbc.instruments.multi_module_compile_fixture.census_predicate_holds` is simply
    /// not there: the judgment comes back `NoSuchFunction`, and the only verdicts available to the route
    /// are the ones it is entitled to produce by itself. The real authority's OWN answers are claimed in
    /// `.dag` (`test.claim.census_predicates_decide_in_dag_witness`) and exercised end-to-end by the
    /// census claims in `dag/test/claim`, never by a Rust stand-in beside the real one.
    fn route_ctx() -> InterpContext {
        let result =
            crate::v1_compiler_compile::compile_to_resolved(Rc::new(im::vector![Rc::new(
                SourceFile {
                    path: "fixture/route_ctx.dag".to_string(),
                    content: "module fixture.route_ctx\n\nfn probe() -> Int { 1 }\n".to_string(),
                }
            )]));
        let graph = result.graph.as_ref().expect("route ctx graph");
        InterpContext::new(
            graph,
            result.source_indices.clone(),
            ExecutionMode::Hermetic,
        )
    }

    /// A CENSUS EXPECTATION FIELD THE ROUTE IS FORBIDDEN TO READ, in four deliberately different value
    /// shapes (no value, a number, a Bool, a string shaped like an arm name). A route that interpreted
    /// its census arm would have to branch on at least one of these; carrying all four to the same
    /// outcome is the witness that it carries the declared value unread. `Bool(true)` is the sharpest:
    /// if anything in the route ever consulted the predicate directly, that one is what would leak a
    /// held verdict.
    fn an_unread_declared_predicate(arm: usize) -> Value {
        match arm {
            0 => Value::Null,
            1 => Value::Int(0),
            2 => Value::Bool(true),
            _ => Value::Str("ExactBlocking".into()),
        }
    }

    /// THE SAME for a census-pair relation: the route's pair arm is about which TWO operands are
    /// acquired and which refusal a manifest earns, never about which relation the row declares.
    fn an_unread_declared_relation(arm: usize) -> Value {
        match arm {
            0 => Value::Null,
            1 => Value::Bool(true),
            _ => Value::Str("HistogramsEqual".into()),
        }
    }

    fn pair(class: &str, subject: &str) -> (String, String) {
        (class.to_string(), subject.to_string())
    }

    /// ONE OBSERVED CENSUS ROW, in the host's own representation. The route never interprets it: it
    /// projects it to `.dag` value and hands it over, so these tests can put a KNOWN population in front
    /// of the authority and see whose answer comes back.
    fn census_row(
        class: &str,
        subject: &str,
        blocking: bool,
        count: i64,
    ) -> super::CompileDiagnosticCensusRow {
        super::CompileDiagnosticCensusRow {
            diagnostic_class: class.to_string(),
            subject_name: subject.to_string(),
            blocking,
            count,
            rendered_pair: None,
        }
    }

    /// A CLOSURE IN WHICH THE CENSUS AUTHORITY ANSWERS ON PURPOSE, at the exact qualified keys the route
    /// asks (`gunbc.instruments.multi_module_compile_fixture.<entry>`). What the route is forbidden to do
    /// is decide a census question, so the only honest control over what it does WITH an answer is to hand
    /// it a known one. `CENSUS_AUTHORITY_TRUTH` holds every question and its comparator answers the
    /// OPPOSITE of `CountEq`; `CENSUS_AUTHORITY_FALSITY` refuses every question and its comparator answers
    /// the opposite of what a Rust `CountEq` would. Identical observations given to the two closures must
    /// therefore come back OPPOSITE -- a verdict that followed the observation instead of the authority
    /// would agree with both, which is exactly the fork these controls exist to catch.
    const CENSUS_AUTHORITY_TRUTH: &str = "module gunbc.instruments.multi_module_compile_fixture\n\nfn census_predicate_holds(predicate: Bool, rows: List<Int>) -> Bool { true }\n\nfn census_pair_relation_holds(relation: Bool, source_a: List<Int>, source_b: List<Int>) -> Bool { true }\n\nfn census_cmp_holds(cmp: Bool, observed: Int, k: Int) -> Bool { observed != k }\n";

    const CENSUS_AUTHORITY_FALSITY: &str = "module gunbc.instruments.multi_module_compile_fixture\n\nfn census_predicate_holds(predicate: Bool, rows: List<Int>) -> Bool { false }\n\nfn census_pair_relation_holds(relation: Bool, source_a: List<Int>, source_b: List<Int>) -> Bool { false }\n\nfn census_cmp_holds(cmp: Bool, observed: Int, k: Int) -> Bool { observed == k }\n";

    fn census_authority_ctx(authority: &str) -> InterpContext {
        let result =
            crate::v1_compiler_compile::compile_to_resolved(Rc::new(im::vector![Rc::new(
                SourceFile {
                    path: "fixture/census_authority.dag".to_string(),
                    content: authority.to_string(),
                }
            )]));
        let graph = result.graph.as_ref().expect("census authority closure");
        InterpContext::new(
            graph,
            result.source_indices.clone(),
            ExecutionMode::Hermetic,
        )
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
        let census_check = |src: &str| ParsedCheck {
            modules: vec![ParsedModule {
                path: FIXTURE_SOURCE_PATH.to_string(),
                body: ParsedBody::Inline(src.to_string()),
            }],
            entry: FIXTURE_SOURCE_PATH.to_string(),
            acquisition: Acquisition::Single,
            expectation: ParsedExpectation::Census {
                predicate: an_unread_declared_predicate(0),
            },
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
        let readout = ParsedCheck {
            modules: vec![ParsedModule {
                path: FIXTURE_SOURCE_PATH.to_string(),
                body: ParsedBody::Inline("module std.x;".to_string()),
            }],
            entry: FIXTURE_SOURCE_PATH.to_string(),
            acquisition: Acquisition::Single,
            expectation: ParsedExpectation::UnnamedRefusal {
                rendered_path: "src/x.rs".to_string(),
            },
        };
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
        let empty = ParsedCheck {
            modules: Vec::new(),
            entry: "m/entry.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::Census {
                predicate: an_unread_declared_predicate(0),
            },
        };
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
        let two_inline = || -> Vec<ParsedModule> {
            vec![
                ParsedModule {
                    path: "m/peer.dag".to_string(),
                    body: ParsedBody::Inline("module m.peer\n".to_string()),
                },
                ParsedModule {
                    path: "m/entry.dag".to_string(),
                    body: ParsedBody::Inline("module m.entry\n".to_string()),
                },
            ]
        };
        // HERMETIC TEXT arm over a manifest is REALIZED (this is the readout route change): it plans a
        // ReadoutHermetic over the interned manifest operand and registers EXACTLY that one operand (the
        // fold the emission/census/projection arms share) — never a refused arm and never a partial
        // half-built subject. The emitted bytes come from the same host outcome, no second compile.
        let mut ops: Vec<FixtureOperand> = Vec::new();
        let text = ParsedCheck {
            modules: two_inline(),
            entry: "m/entry.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::Text {
                emitted_file: "src/m_entry.rs".to_string(),
                includes: Vec::new(),
                excludes: Vec::new(),
            },
        };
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
        let proj = ParsedCheck {
            modules: two_inline(),
            entry: "m/entry.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::Projection {
                owner_module: "m.peer".to_string(),
                declaration_name: "f".to_string(),
                compare: ProjectionCompare::Exact(Vec::new()),
            },
        };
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
        let refusal = ParsedCheck {
            modules: two_inline(),
            entry: "m/entry.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::UnnamedRefusal {
                rendered_path: "m/entry.dag".to_string(),
            },
        };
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
        let pair = ParsedCheck {
            modules: two_inline(),
            entry: "m/entry.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::CensusPair {
                source_b: "module other\n".to_string(),
                relation: an_unread_declared_relation(0),
            },
        };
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
        let tree = ParsedCheck {
            modules: vec![
                ParsedModule {
                    path: "m/peer.dag".to_string(),
                    body: ParsedBody::TreeFile("fixtures/peer.dag".to_string()),
                },
                ParsedModule {
                    path: "m/entry.dag".to_string(),
                    body: ParsedBody::Inline("module m.entry\n".to_string()),
                },
            ],
            entry: "m/entry.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::Census {
                predicate: an_unread_declared_predicate(0),
            },
        };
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
        let dup = ParsedCheck {
            modules: vec![
                ParsedModule {
                    path: "m/dup.dag".to_string(),
                    body: ParsedBody::Inline("module m.a\n".to_string()),
                },
                ParsedModule {
                    path: "m/dup.dag".to_string(),
                    body: ParsedBody::Inline("module m.b\n".to_string()),
                },
            ],
            entry: "m/dup.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::Census {
                predicate: an_unread_declared_predicate(0),
            },
        };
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
        let missing = ParsedCheck {
            modules: vec![
                ParsedModule {
                    path: "m/a.dag".to_string(),
                    body: ParsedBody::Inline("module m.a\n".to_string()),
                },
                ParsedModule {
                    path: "m/b.dag".to_string(),
                    body: ParsedBody::Inline("module m.b\n".to_string()),
                },
            ],
            entry: "m/absent.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::Census {
                predicate: an_unread_declared_predicate(0),
            },
        };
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

    /// A CENSUS THAT COULD NOT BE TAKEN IS NEVER READ AS AN EMPTY CENSUS, and the observation gate runs
    /// BEFORE the `.dag` judgment is asked. This is the control the manager named, and the move to `.dag`
    /// made it sharper rather than weaker: every predicate here is `Value::Null`, a value the judgment
    /// entry could never answer with a `Bool`, so a `Held` is unreachable by construction and the only
    /// way this test can pass is by the refusal the OBSERVATION forces. Were the order reversed -- the
    /// judgment asked first, the observation checked after -- the verdict would be
    /// `CensusJudgmentUnavailable` and this test would go red, which is what pins the order.
    ///
    /// The predicates' MEANINGS (whether `Count { AllBlocking, AtLeast, 0 }` holds over an empty
    /// histogram, whether `SelectorCountsEq` may read `0 == 0`, whether a census with no blocking rows
    /// answers `PrimaryBlockingClass`) are claimed in `.dag` by
    /// `test.claim.census_predicates_decide_in_dag_witness`, which decides them over the same declared
    /// types the route hands over unread.
    #[test]
    fn a_not_runnable_observation_is_never_read_as_an_empty_census() {
        let ctx = route_ctx();
        let not_runnable = super::CompileDiagnosticCensus::NotRunnable(
            "compile_dag_diagnostic_census: the compile panicked".to_string(),
        );
        for arm in 0..4 {
            let predicate = an_unread_declared_predicate(arm);
            match run_census_check(&ctx, &predicate, &not_runnable) {
                CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable { .. }) => {}
                other => {
                    panic!("a NotRunnable census must be the runner's typed refusal, got {other:?}")
                }
            }
        }
        // A census that RAN is a different state from one that could not run, even when it is empty: the
        // route must not answer `CensusNotRunnable` for it. What the empty histogram MEANS is the `.dag`
        // entry's answer, not this route's; the refusal this route must never invent for an observed
        // census is the observation's own.
        let empty = super::CompileDiagnosticCensus::Observed(Vec::new());
        match run_census_check(&ctx, &an_unread_declared_predicate(1), &empty) {
            CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable { .. }) => {
                panic!("an observed (even empty) census is not a census that could not be taken")
            }
            _ => {}
        }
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

    /// THE PROJECTION PINS ORDERED PARAMETER NAMES AND REFUSES AN ABSENT DECLARATION (P1 discriminator,
    /// executing the real comparator). This is the check inexpressible as emitted text: ordered
    /// EXACTITY of the registry-grain parameter names. An exact ordered match HELD; a WRONG ORDER is
    /// DID-NOT-HOLD (ordered equality is real, not set membership); a named `(owner, declaration)` the
    /// projection never produced is the TYPED `ProjectionDeclarationAbsent` refusal — a mistyped name
    /// must not pass as a discriminating red, the same rule as an unemitted read path.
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
                "m",
                "f",
                &ProjectionCompare::Exact(vec!["x".to_string(), "y".to_string()]),
                &obs
            ),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check(
            "m",
            "f",
            &ProjectionCompare::Exact(vec!["y".to_string(), "x".to_string()]),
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
        match run_projection_check("m", "absent", &ProjectionCompare::Exact(Vec::new()), &obs) {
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
            "not_m",
            "f",
            &ProjectionCompare::Exact(vec!["x".to_string(), "y".to_string()]),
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
            run_projection_check(
                "m",
                "f",
                &ProjectionCompare::Contains("x".to_string()),
                &obs
            ),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check(
            "m",
            "f",
            &ProjectionCompare::Contains("z".to_string()),
            &obs,
        ) {
            CheckVerdict::DidNotHold { detail } => {
                assert!(
                    detail.contains("observed_contains=false"),
                    "the did-not-hold must record that the named parameter is absent: {detail}"
                );
            }
            other => panic!("a contained-absent parameter must be did-not-hold, got {other:?}"),
        }
        assert!(matches!(
            run_projection_check("m", "f", &ProjectionCompare::Lacks("z".to_string()), &obs),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check("m", "f", &ProjectionCompare::Lacks("x".to_string()), &obs) {
            CheckVerdict::DidNotHold { .. } => {}
            other => {
                panic!("a parameter that is present must make lacks did-not-hold, got {other:?}")
            }
        }
        // FAIL-CLOSED: the `Lacks` form on an ABSENT row is the typed refusal, never a did-not-hold and
        // never held — a missing row must not green a "lacks parameter" red (the collision fail-open).
        match run_projection_check(
            "m",
            "absent",
            &ProjectionCompare::Lacks("anything".to_string()),
            &obs,
        ) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => panic!("lacks on an absent row must be the typed refusal, got {other:?}"),
        }
        match run_projection_check(
            "m",
            "absent",
            &ProjectionCompare::Contains("anything".to_string()),
            &obs,
        ) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => panic!("contains on an absent row must be the typed refusal, got {other:?}"),
        }
    }

    /// THE MODULE-COUNT ARM'S ROUTE OWNINGS, kept red-able after the comparator moved to `.dag`. What
    /// this route is entitled to decide, and what this test pins: (a) a compile that could not run is
    /// the typed `CensusNotRunnable` BEFORE the comparator is asked, so "did not run" is never a zero
    /// count read as did-not-hold; (b) when the comparator cannot answer, the verdict is the runner's
    /// `CensusJudgmentUnavailable` and NEVER a `Held` manufactured from the absence -- the fail-closed
    /// half of the move; (c) the line the runner prints still names the count it took and the `k` the
    /// row pinned, so an author can read the disagreement off a run.
    ///
    /// WHAT MOVED: `Eq` being exact and `AtLeast` being a lower bound -- the fact that a dropped module
    /// must fail a `== 3` pin -- is claimed in `.dag` by
    /// `test.claim.census_predicates_decide_in_dag_witness`
    /// (`the_comparator_is_not_weakened_to_equality`), and end to end by the corpus's
    /// `row_module_count` claims, which run the real compiler over a real manifest. A Rust comparator
    /// beside that claim would be the second authority this arm refuses to be.
    #[test]
    fn a_module_count_pin_refuses_rather_than_inventing_a_verdict() {
        let ctx = route_ctx();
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
        // (a) The observation gate runs first: a compile that could not run is the typed refusal, never
        // a zero count and never a judgment asked of an operand that produced none.
        let could_not_run = Observation {
            census: super::CompileDiagnosticCensus::NotRunnable("the compile panicked".to_string()),
            emission: None,
        };
        match run_module_count_check(&ctx, &an_unread_declared_predicate(0), 3, &could_not_run) {
            CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable { .. }) => {}
            other => panic!("a not-runnable compile must be the typed refusal, got {other:?}"),
        }
        // (b) and (c) `route_ctx()` loads no census authority, so the comparator has no answer. The
        // route must refuse, not answer: a held pin here would be a verdict manufactured from an
        // absence, and a did-not-hold would be the same absence worn as the subject's disagreement.
        match run_module_count_check(&ctx, &an_unread_declared_predicate(2), 3, &obs(2)) {
            CheckVerdict::Refused(FixtureCheckRefusal::CensusJudgmentUnavailable { cause }) => {
                assert!(
                    cause.contains("census_cmp_holds"),
                    "the refusal names the authority that did not answer: {cause}"
                );
            }
            other => panic!("an unanswered comparator must be the typed refusal, got {other:?}"),
        }
        // A hermetic operand with NO emission facts at all is refused by name too, so an absent count is
        // never read as zero modules (the same fail-closed rule one layer up).
        let no_emission = Observation {
            census: super::CompileDiagnosticCensus::Observed(no_blocking.clone()),
            emission: None,
        };
        match run_module_count_check(&ctx, &an_unread_declared_predicate(0), 3, &no_emission) {
            CheckVerdict::Refused(FixtureCheckRefusal::PositiveControlNotHermetic) => {}
            other => panic!("a measure-armed operand has no module count, got {other:?}"),
        }
    }

    /// THE CENSUS VERDICT IS THE AUTHORITY'S ANSWER, NOT THE ROUTE'S. Same predicate, same observed
    /// population, two closures: the one that holds answers `Held`, the one that refuses answers
    /// `DidNotHold`. Nothing in the route can tell those two apart except the answer it was given, so
    /// this is the control that says the census arm decides nothing -- and the `Held`/`DidNotHold`
    /// mapping itself is pinned here, which no other control of this arm can reach (the `.dag` witness
    /// claims the predicate's MEANING; only these two lines claim what the route does with the answer).
    #[test]
    fn the_census_verdict_is_the_authority_s_answer_and_not_the_route_s_own() {
        let rows = vec![
            census_row("MissingExport", "alpha", true, 2),
            census_row("TypeMismatch", "beta", false, 1),
        ];
        let observed = super::CompileDiagnosticCensus::Observed(rows);
        let predicate = an_unread_declared_predicate(2);
        match run_census_check(
            &census_authority_ctx(CENSUS_AUTHORITY_TRUTH),
            &predicate,
            &observed,
        ) {
            CheckVerdict::Held { detail } => assert!(
                detail.contains("MissingExport") && detail.contains("count=2"),
                "the held line still prints the rows the authority was given: {detail}"
            ),
            other => panic!("an authority that holds must be read held, got {other:?}"),
        }
        match run_census_check(
            &census_authority_ctx(CENSUS_AUTHORITY_FALSITY),
            &predicate,
            &observed,
        ) {
            CheckVerdict::DidNotHold { .. } => {}
            other => panic!(
                "an authority that refuses the predicate must be read did-not-hold, got {other:?}"
            ),
        }
    }

    /// THE MODULE-COUNT PIN OBEYS THE COMPARATOR THAT ANSWERS. The truth closure's comparator is
    /// deliberately the OPPOSITE of `CountEq`: a route still carrying its own Rust comparator would read
    /// `Held` for `module_count == k`, and this says `DidNotHold`. The other direction (unequal counts
    /// held) pins that the route is not simply answering did-not-hold for everything.
    #[test]
    fn the_module_count_pin_obeys_the_comparator_that_answers() {
        let no_rows: Vec<super::CompileDiagnosticCensusRow> = Vec::new();
        let obs = |module_count: i64| Observation {
            census: super::CompileDiagnosticCensus::Observed(no_rows.clone()),
            emission: Some(EmissionFacts {
                completed: true,
                module_count,
                emitted_files: 1,
                emitted: Vec::new(),
                resolved_rust_functions: Vec::new(),
            }),
        };
        let ctx = census_authority_ctx(CENSUS_AUTHORITY_TRUTH);
        match run_module_count_check(&ctx, &an_unread_declared_predicate(2), 2, &obs(2)) {
            CheckVerdict::DidNotHold { detail } => assert!(
                detail.contains("module_count=2") && detail.contains("k=2"),
                "the did-not-hold names the count and the pin it compared: {detail}"
            ),
            other => panic!(
                "the comparator in `.dag` answered false for equal counts, so the route must not: got {other:?}"
            ),
        }
        assert!(
            matches!(
                run_module_count_check(&ctx, &an_unread_declared_predicate(2), 3, &obs(2)),
                CheckVerdict::Held { .. }
            ),
            "the same authority holds the pin when its own comparator is satisfied"
        );
    }

    /// TWO IDENTICAL OPERANDS, DECIDED BY THE AUTHORITY ALONE. Histogram equality over two identical
    /// censuses is the one pair case a hand-written Rust comparison could not get wrong -- which is
    /// precisely why it is the control: with the falsity closure the same inputs must come back
    /// `DidNotHold`, so a route that compared the sides itself would be caught holding.
    #[test]
    fn the_census_pair_arm_reports_the_authority_rather_than_comparing_sides() {
        let rows = vec![census_row("MissingExport", "alpha", true, 1)];
        let same = super::CompileDiagnosticCensus::Observed(rows.clone());
        let relation = an_unread_declared_relation(1);
        assert!(
            matches!(
                run_census_pair_check(
                    &census_authority_ctx(CENSUS_AUTHORITY_TRUTH),
                    &same,
                    &same,
                    &relation
                ),
                CheckVerdict::Held { .. }
            ),
            "the pair arm must report the authority's held"
        );
        match run_census_pair_check(
            &census_authority_ctx(CENSUS_AUTHORITY_FALSITY),
            &same,
            &same,
            &relation,
        ) {
            CheckVerdict::DidNotHold { detail } => assert!(
                detail.contains("arm=census_pair"),
                "the pair arm's line names its arm and both sides: {detail}"
            ),
            other => panic!(
                "identical operands are exactly where a route-side comparison would leak a held: got {other:?}"
            ),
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
        let hermetic = ParsedCheck {
            modules: vec![ParsedModule {
                path: "e/single.dag".to_string(),
                body: ParsedBody::Inline("module e.single\n".to_string()),
            }],
            entry: "e/single.dag".to_string(),
            acquisition: Acquisition::Manifest,
            expectation: ParsedExpectation::CompletedEmission,
        };
        let mut ops: Vec<FixtureOperand> = Vec::new();
        match plan_check(&hermetic, &mut ops) {
            CheckPlan::CompletedEmission { slot } => assert_eq!(slot, 0),
            other => panic!(
                "a one-module hermetic positive control must plan to CompletedEmission, got {other:?}"
            ),
        }

        // One-module MEASURE-ARMED single source with the SAME positive control: the render-nothing fold
        // has no emission to report, so the check is refused by name, never answered from the empty render.
        let measure_armed = ParsedCheck {
            modules: vec![ParsedModule {
                path: FIXTURE_SOURCE_PATH.to_string(),
                body: ParsedBody::Inline("module e.single\n".to_string()),
            }],
            entry: FIXTURE_SOURCE_PATH.to_string(),
            acquisition: Acquisition::Single,
            expectation: ParsedExpectation::CompletedEmission,
        };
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
