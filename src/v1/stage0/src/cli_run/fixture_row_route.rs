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
    Census { predicate: CensusPredicate },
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
    CensusPair {
        source_b: String,
        relation: CensusPairRelation,
    },
}

/// THE CLOSED RELATION between two censuses. Exactly the three the deleted accessors spelled -- no
/// per-relation arm types, so adding a fourth relation is a new variant here plus a new runner branch,
/// never a silently accepted shape. Compared on the histogram key `(class, subject, blocking)` with the
/// SUMMED count at each key, over the UNION of the two sides' key sets, so a key present on one side
/// only is as visible as one present on both. `DifferByExactlyKey` is directional: `red` (the row's own
/// module, source_a) carries EXACTLY one more occurrence than `green` (source_b) at the named key, and
/// every other key agrees -- a comparator that also passed on two identical censuses would witness
/// nothing, so the target's `+1` is asserted separately from the all-other-keys walk.
#[derive(Clone, Debug, PartialEq)]
enum CensusPairRelation {
    HistogramsEqual,
    BlockingHistogramsEqual,
    DifferByExactlyKey {
        class: String,
        subject: String,
    },
    /// THE DELTA of a SELECTED population between two compiles, the shape `census_delta_verdict(red,
    /// control, holds)` spelled. `red` is the row's own module (source_a), `control` the baseline source
    /// (source_b); BOTH operands are the SAME `selector` summed via `census_count_sum`, and the relation
    /// holds when `sum(selector, red) - sum(selector, control)` satisfies `cmp` against `k`. A delta can be
    /// negative, so `cmp` is `Eq | AtLeast | AtMost` (the `<= 0` not-positive use is genuinely `AtMost`).
    /// `total_blocking_census`'s delta is the `AllBlocking` selector (constructor sugar). Subtracting the
    /// WRONG population inverts the sign (e.g. firmware_network_boot_standing_witness subtracts
    /// blocking-SoleConstructorViolation, not all blocking), so the selector is explicit, not fixed.
    CountDelta {
        selector: CensusSelector,
        cmp: CensusDeltaCmp,
        k: i64,
    },
}

/// THE COMPARATORS the red-minus-baseline delta actually uses in the corpus (`== 0`, `== 1`, `>= 1`,
/// `> 0`, `<= 0`). `AtMost` is present solely for the `<= 0` not-positive use; a delta may be negative,
/// so it is not reducible to `Eq`. No comparator the corpus does not use is added.
#[derive(Clone, Debug, PartialEq)]
enum CensusDeltaCmp {
    Eq,
    AtLeast,
    AtMost,
}

/// WHAT THE SINGLE-CENSUS ARM ASSERTS OVER THE OBSERVED HISTOGRAM. Exactly two closed forms: the
/// whole-histogram multiset pin `#17579`/`#17651` shipped, and one counted form `Count` whose selector
/// + comparator subsume every projection-and-predicate the `census_verdict` corpus used. A located
/// `== k` at one `(class, subject)` is `Count { Located, Eq, k }`, not a separate arm; a sum over a
/// class at any subject is `Count { Classes, .. }`; `total_blocking_census` is `Count { AllBlocking, .. }`.
#[derive(Clone, Debug, PartialEq)]
enum CensusPredicate {
    /// The whole blocking histogram equals exactly these `(class, subject, count)` triples.
    ExactBlocking { rows: Vec<(String, String, i64)> },
    /// Sum the counts the selector selects, then compare to `k` with `cmp`. `census_ran` is
    /// `Count { AllRows, AtLeast, 0 }` and asserts only that the census ran (the fold produced rows).
    Count {
        selector: CensusSelector,
        cmp: CensusCmp,
        k: i64,
    },
}

/// THE SEVERITY filter a `Count` selector applies, closed: blocking rows only, advisory rows only, or
/// either. `any_class_census` selects by class with NO severity filter -> `Either`.
#[derive(Clone, Debug, PartialEq)]
enum Severity {
    Blocking,
    Advisory,
    Either,
}

/// THE SELECTION over observed `(class, subject, blocking, count)` rows that `Count` sums.
#[derive(Clone, Debug, PartialEq)]
enum CensusSelector {
    /// Every blocking row, any class or subject (`total_blocking_census`).
    AllBlocking,
    /// Every row, blocking or not (`total_rows_census`).
    AllRows,
    /// Rows whose class is in `classes` at the given `severity`; an empty `classes` selects every class
    /// (`blocking_class_census` is `Classes { classes: [c], severity: Blocking }`; `any_class_census` is
    /// `Classes { classes: [c], severity: Either }`).
    Classes {
        classes: Vec<String>,
        severity: Severity,
    },
    /// A single `(class, subject)` key at the given severity.
    Located {
        class: String,
        subject: String,
        severity: Severity,
    },
}

/// THE COMPARATORS the single-census `Count` uses. Observed sums are non-negative, so the corpus's
/// `<= 0` bodies are `Eq { 0 }`; no `AtMost` is admitted because none is used.
#[derive(Clone, Debug, PartialEq)]
enum CensusCmp {
    Eq,
    AtLeast,
}

struct ParsedCheck {
    modules: Vec<ParsedModule>,
    entry: String,
    expectation: ParsedExpectation,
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

fn parse_census_pair_relation(
    ctx: &InterpContext,
    expectation_fields: &[(crate::v1_interpreter::Symbol, Value)],
) -> Result<CensusPairRelation, String> {
    let relation = ctx
        .field(expectation_fields, "relation")
        .ok_or_else(|| "`relation` is absent".to_string())?;
    match relation {
        Value::Variant {
            variant_name,
            fields: relation_fields,
            ..
        } => match ctx.resolve(*variant_name).as_str() {
            "HistogramsEqual" => Ok(CensusPairRelation::HistogramsEqual),
            "BlockingHistogramsEqual" => Ok(CensusPairRelation::BlockingHistogramsEqual),
            "DifferByExactlyKey" => {
                let key = ctx
                    .field(relation_fields, "key")
                    .ok_or_else(|| "`key` is absent".to_string())?;
                let key_fields = record_fields(ctx, key, "CensusRelationKey")?;
                Ok(CensusPairRelation::DifferByExactlyKey {
                    class: str_field(ctx, key_fields, "diagnostic_class")?,
                    subject: str_field(ctx, key_fields, "subject_name")?,
                })
            }
            "CountDelta" => {
                let selector_value = ctx
                    .field(relation_fields, "selector")
                    .ok_or_else(|| "`selector` is absent".to_string())?;
                let selector = parse_census_selector(ctx, selector_value)?;
                let cmp = parse_census_delta_cmp(ctx, relation_fields)?;
                let k = match ctx.field(relation_fields, "k") {
                    Some(Value::Int(n)) => *n,
                    Some(other) => {
                        return Err(format!(
                            "field `k` is `{}`, expected Int",
                            ctx.format_value(other)
                        ))
                    }
                    None => return Err("field `k` is absent".to_string()),
                };
                Ok(CensusPairRelation::CountDelta { selector, cmp, k })
            }
            other => Err(format!(
                "`CensusPairRelation` variant `{other}` is not one the runner realizes"
            )),
        },
        other => Err(format!(
            "`relation` is `{}`, expected a CensusPairRelation",
            ctx.format_value(other)
        )),
    }
}

fn bool_field(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
    name: &str,
) -> Result<bool, String> {
    match ctx.field(fields, name) {
        Some(Value::Bool(b)) => Ok(*b),
        Some(other) => Err(format!(
            "field `{name}` is `{}`, expected Bool",
            ctx.format_value(other)
        )),
        None => Err(format!("field `{name}` is absent")),
    }
}

/// THE SINGLE-CENSUS PREDICATE, a closed two-variant coproduct: the whole-histogram pin
/// `ExactBlocking { rows }`, or one counted form `Count { selector, cmp, k }`. Every `census_verdict`
/// projection-and-predicate the corpus used reduces to one of these two; nothing else parses.
fn parse_census_predicate(
    ctx: &InterpContext,
    expectation_fields: &[(crate::v1_interpreter::Symbol, Value)],
) -> Result<CensusPredicate, String> {
    let predicate = ctx
        .field(expectation_fields, "predicate")
        .ok_or_else(|| "`predicate` is absent".to_string())?;
    match predicate {
        Value::Variant {
            variant_name,
            fields,
            ..
        } => match ctx.resolve(*variant_name).as_str() {
            "ExactBlocking" => {
                let rows_value = ctx
                    .field(fields, "rows")
                    .ok_or_else(|| "`rows` is absent".to_string())?;
                let rows_list = match rows_value {
                    Value::List(items) => items.clone(),
                    other => {
                        return Err(format!(
                            "`rows` is `{}`, expected List<ExpectedCensusRow>",
                            ctx.format_value(other)
                        ))
                    }
                };
                let mut rows = Vec::with_capacity(rows_list.len());
                for row in rows_list.iter() {
                    let row_fields = record_fields(ctx, row, "ExpectedCensusRow")?;
                    let count = match ctx.field(row_fields, "count") {
                        Some(Value::Int(n)) => *n,
                        Some(other) => {
                            return Err(format!(
                                "field `count` is `{}`, expected Int",
                                ctx.format_value(other)
                            ))
                        }
                        None => return Err("field `count` is absent".to_string()),
                    };
                    rows.push((
                        str_field(ctx, row_fields, "diagnostic_class")?,
                        str_field(ctx, row_fields, "subject_name")?,
                        count,
                    ));
                }
                Ok(CensusPredicate::ExactBlocking { rows })
            }
            "Count" => {
                let selector_value = ctx
                    .field(fields, "selector")
                    .ok_or_else(|| "`selector` is absent".to_string())?;
                let selector = parse_census_selector(ctx, selector_value)?;
                let cmp = parse_census_cmp(ctx, fields)?;
                let k = match ctx.field(fields, "k") {
                    Some(Value::Int(n)) => *n,
                    Some(other) => {
                        return Err(format!(
                            "field `k` is `{}`, expected Int",
                            ctx.format_value(other)
                        ))
                    }
                    None => return Err("field `k` is absent".to_string()),
                };
                Ok(CensusPredicate::Count { selector, cmp, k })
            }
            other => Err(format!(
                "`CensusPredicate` variant `{other}` is not one the runner realizes"
            )),
        },
        other => Err(format!(
            "`predicate` is `{}`, expected a CensusPredicate",
            ctx.format_value(other)
        )),
    }
}

fn parse_census_selector(ctx: &InterpContext, selector: &Value) -> Result<CensusSelector, String> {
    match selector {
        Value::Variant {
            variant_name,
            fields,
            ..
        } => match ctx.resolve(*variant_name).as_str() {
            "AllBlocking" => Ok(CensusSelector::AllBlocking),
            "AllRows" => Ok(CensusSelector::AllRows),
            "Classes" => Ok(CensusSelector::Classes {
                classes: str_list_field(ctx, fields, "classes")?,
                severity: parse_census_severity(ctx, fields)?,
            }),
            "Located" => Ok(CensusSelector::Located {
                class: str_field(ctx, fields, "diagnostic_class")?,
                subject: str_field(ctx, fields, "subject_name")?,
                severity: parse_census_severity(ctx, fields)?,
            }),
            other => Err(format!(
                "`CensusSelector` variant `{other}` is not one the runner realizes"
            )),
        },
        other => Err(format!(
            "`selector` is `{}`, expected a CensusSelector",
            ctx.format_value(other)
        )),
    }
}

fn parse_census_severity(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
) -> Result<Severity, String> {
    match ctx.field(fields, "severity") {
        Some(Value::Variant { variant_name, .. }) => match ctx.resolve(*variant_name).as_str() {
            "SeverityBlocking" => Ok(Severity::Blocking),
            "SeverityAdvisory" => Ok(Severity::Advisory),
            "SeverityEither" => Ok(Severity::Either),
            other => Err(format!(
                "`Severity` variant `{other}` is not one the runner realizes"
            )),
        },
        Some(other) => Err(format!(
            "`severity` is `{}`, expected a Severity",
            ctx.format_value(other)
        )),
        None => Err("`severity` is absent".to_string()),
    }
}

fn parse_census_cmp(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
) -> Result<CensusCmp, String> {
    match ctx.field(fields, "cmp") {
        Some(Value::Variant { variant_name, .. }) => match ctx.resolve(*variant_name).as_str() {
            "CountEq" => Ok(CensusCmp::Eq),
            "CountAtLeast" => Ok(CensusCmp::AtLeast),
            other => Err(format!(
                "`CensusCmp` variant `{other}` is not one the runner realizes"
            )),
        },
        Some(other) => Err(format!(
            "`cmp` is `{}`, expected a CensusCmp",
            ctx.format_value(other)
        )),
        None => Err("`cmp` is absent".to_string()),
    }
}

fn parse_census_delta_cmp(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
) -> Result<CensusDeltaCmp, String> {
    match ctx.field(fields, "cmp") {
        Some(Value::Variant { variant_name, .. }) => match ctx.resolve(*variant_name).as_str() {
            "DeltaEq" => Ok(CensusDeltaCmp::Eq),
            "DeltaAtLeast" => Ok(CensusDeltaCmp::AtLeast),
            "DeltaAtMost" => Ok(CensusDeltaCmp::AtMost),
            other => Err(format!(
                "`CensusDeltaCmp` variant `{other}` is not one the runner realizes"
            )),
        },
        Some(other) => Err(format!(
            "`cmp` is `{}`, expected a CensusDeltaCmp",
            ctx.format_value(other)
        )),
        None => Err("`cmp` is absent".to_string()),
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
                "CensusExpected" => {
                    let predicate = parse_census_predicate(ctx, expectation_fields)?;
                    ParsedExpectation::Census { predicate }
                }
                "CensusPairExpected" => {
                    let source_b = str_field(ctx, expectation_fields, "source_b")?;
                    let relation = parse_census_pair_relation(ctx, expectation_fields)?;
                    ParsedExpectation::CensusPair { source_b, relation }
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
    // source; the source string is the census compile's whole identity, so it is memoized per claim in
    // `census_cache` and folded once per distinct source.
    let mut census_cache: std::collections::HashMap<String, super::CompileDiagnosticCensus> =
        std::collections::HashMap::new();
    let mut verdicts: Vec<CheckVerdict> = Vec::with_capacity(checks.len());
    for check in checks.iter() {
        let verdict = run_check(check, &mut census_cache);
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
fn run_check(
    check: &ParsedCheck,
    census_cache: &mut std::collections::HashMap<String, super::CompileDiagnosticCensus>,
) -> CheckVerdict {
    // LAYER 1 IS SINGLE-MODULE. A multi-module manifest is layer 2's subject
    // (diagnostic-census-fixtures-are-compiled-by-the-test-runner); the row family already carries
    // the list, so the shape is authored-ready, and here the runner says plainly what it cannot do
    // rather than compiling a prefix of it.
    if check.modules.len() != 1 {
        return CheckVerdict::Refused(FixtureCheckRefusal::ManifestNotSingleModule {
            module_count: check.modules.len(),
        });
    }
    let module = &check.modules[0];
    if module.path != FIXTURE_SOURCE_PATH || check.entry != FIXTURE_SOURCE_PATH {
        // The fixture module is identified to the render selection by the path its bytes entered
        // at (`emit_host::fixture_render_selection`), and the layer-1 surface has exactly one such
        // path. A row naming another one would compile a module the selection then cannot find,
        // which is the harness refusing -- so the route refuses it by name instead.
        return CheckVerdict::Refused(FixtureCheckRefusal::EntryPathNotTheFixturePath {
            entry: check.entry.clone(),
            module_path: module.path.clone(),
            fixture_path: FIXTURE_SOURCE_PATH.to_string(),
        });
    }
    let source = match &module.body {
        ParsedBody::Inline(content) => content.clone(),
        ParsedBody::TreeFile(read_from) => {
            let path = process_workspace_root().join(read_from);
            match std::fs::read_to_string(&path) {
                Ok(content) => content,
                Err(cause) => {
                    return CheckVerdict::Refused(FixtureCheckRefusal::FixtureFileUnreadable {
                        read_from: read_from.clone(),
                        cause: cause.to_string(),
                    })
                }
            }
        }
    };
    // EVERY expectation names the path the fixture is compiled to render, because the deleted
    // builtin passed its `file_path` into the compile itself: `compile_fixture_rendering_only_what_
    // is_read` renders only what is read, so the path is part of WHICH COMPILE ran, not only of
    // what gets read back out of it. Dropping it on the refused arms changed verdicts (see the
    // `CompileExpectation` note in gunbc.instruments.multi_module_compile_fixture).
    //
    // THE CENSUS ARM TAKES A DIFFERENT COMPILE, AND IT MUST. The census fold
    // (`emit_host::compile_dag_diagnostic_census`) arms `with_type_ref_hit_ne_bind_measure` and
    // renders nothing; the readout above runs the measure OFF and renders what is read. For masked,
    // pool-present, non-authority type refs the bracket changes WHICH diagnostics fire (the fold's
    // header says so), so a census row run through the readout would answer about a different compile
    // than the claim did before the move. The row therefore drives the SAME fold the deleted seed
    // call drove, so the verdict is equal to the claim's before the move by construction -- the host
    // fold, not a re-derivation. A census that cannot be taken is `CensusNotRunnable`: the runner's
    // typed refusal, never a histogram read as clean (the red control of this work item).
    if let ParsedExpectation::Census { predicate } = &check.expectation {
        return run_census_check(predicate, &source, census_cache);
    }
    // THE CENSUS-PAIR ARM ALSO TAKES THE CENSUS FOLD, TWICE, IN THE SAME PANIC BOUNDARY. Both
    // `source_a` (the row's module, already resolved above) and `source_b` (carried in the
    // expectation) go through `emit_host::compile_dag_diagnostic_census`, so the comparison is between
    // two compiles the reader could take itself -- a relation needs both operands measured, not one
    // measured and one asserted. A side that cannot be taken is `CensusPairNotRunnable { side }`, which
    // the fold's own `NotRunnable` carries -- never a verdict that one side answered clean. This whole
    // function runs inside `run_fixture_row_claim`'s `catch_unwind` (handoff note #1), so both compiles
    // are under the one panic boundary, as the pair arm's contract requires.
    if let ParsedExpectation::CensusPair { source_b, relation } = &check.expectation {
        return run_census_pair_check(&source, source_b, relation, census_cache);
    }
    let read_path = match &check.expectation {
        ParsedExpectation::Text { emitted_file, .. } => Some(emitted_file.as_str()),
        ParsedExpectation::Refusal { rendered_path, .. }
        | ParsedExpectation::UnnamedRefusal { rendered_path } => Some(rendered_path.as_str()),
        // UNREACHABLE: the census arm returned above via `run_census_check`, which takes the census
        // fold and reads no emitted file. Named only to keep this match total, so a future arm of
        // `ParsedExpectation` is a compile error here rather than a silently dropped path.
        ParsedExpectation::Census { .. } | ParsedExpectation::CensusPair { .. } => None,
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
    let readout = match compile_fixture_check_readout(&source, FIXTURE_SOURCE_PATH, read_path) {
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
        // UNREACHABLE: the census arm returned via `run_census_check` before the readout was taken (it
        // never calls `compile_fixture_check_readout`), so no `(Census, _)` pair reaches this match. Named
        // so a future arm of `ParsedExpectation` is a compile error here rather than a silently dropped
        // expectation -- the same reason the `read_path` match names the census arm.
        (ParsedExpectation::Census { .. }, _)
        | (ParsedExpectation::CensusPair { .. }, _) => {
            unreachable!("a census check takes the census fold, never the fixture readout")
        }
    }
}

/// THE CENSUS ARM'S DECISION. Take the census with the IDENTICAL fold the deleted seed call drove
/// (`emit_host::compile_dag_diagnostic_census` -- measure-armed, rendering nothing), then compare the
/// BLOCKING histogram: every `(class, subject)` and the `count` the compiler reported for it, against
/// the row's pinned rows. The comparison reads only the observed BLOCKING rows -- severity is the
/// compiler's (`compile_clean_diagnostic_is_hard`), not the author's, so an advisory row neither
/// satisfies nor defeats a blocking row the way the `ExpectedCensusRow` type refuses to carry
/// `blocking`. A census that could not be taken (`NotRunnable`) is the runner's `CensusNotRunnable`,
/// never a histogram read as clean -- the same rule that makes `FixtureCheckReadout` have two arms and
/// no third could-not-measure arm.
/// The census fold, MEMOIZED within one claim by source string. A claim may state several predicates
/// over the same source (the old builtin compiled the source once and read several projections off it);
/// the source string is the census compile's whole identity, so it is folded once per distinct source
/// in the claim and reused. This is FIX 6 (no duplicate compiles): the conformance wall, which compiled
/// its green source once before the move, must not compile it twice on the route.
fn fold_census_cached(
    cache: &mut std::collections::HashMap<String, super::CompileDiagnosticCensus>,
    source: &str,
) -> super::CompileDiagnosticCensus {
    if let Some(census) = cache.get(source) {
        return census.clone();
    }
    let census = super::emit_host::compile_dag_diagnostic_census(source);
    cache.insert(source.to_string(), census.clone());
    census
}

fn run_census_check(
    predicate: &CensusPredicate,
    source: &str,
    census_cache: &mut std::collections::HashMap<String, super::CompileDiagnosticCensus>,
) -> CheckVerdict {
    let observed_all = match fold_census_cached(census_cache, source) {
        super::CompileDiagnosticCensus::Observed(rows) => rows,
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable { cause });
        }
    };
    match predicate {
        CensusPredicate::ExactBlocking { rows } => {
            let observed: Vec<(String, String, i64)> = observed_all
                .iter()
                .filter(|r| r.blocking)
                .map(|r| (r.diagnostic_class.clone(), r.subject_name.clone(), r.count))
                .collect();
            if census_histograms_match(rows, &observed) {
                CheckVerdict::Held {
                    detail: format!("arm=census exact_blocking blocking_histogram={observed:?}"),
                }
            } else {
                // The census printed on both sides of the line, the way the refusal arm prints the
                // observed blocking set an author writes a located expectation FROM: a census row is
                // written off a run and read back off one, never guessed class by class.
                CheckVerdict::DidNotHold {
                    detail: format!(
                        "arm=census exact_blocking expected_blocking_histogram={rows:?} observed_blocking_histogram={observed:?}"
                    ),
                }
            }
        }
        CensusPredicate::Count { selector, cmp, k } => {
            let triples: Vec<CensusRowTriple> = observed_all
                .iter()
                .map(|r| {
                    (
                        r.diagnostic_class.clone(),
                        r.subject_name.clone(),
                        r.blocking,
                        r.count,
                    )
                })
                .collect();
            let sum = census_count_sum(selector, &triples);
            let detail =
                format!("arm=census count sum={sum} selector={selector:?} cmp={cmp:?} k={k}");
            if census_count_holds(sum, cmp, *k) {
                CheckVerdict::Held { detail }
            } else {
                CheckVerdict::DidNotHold { detail }
            }
        }
    }
}

/// THE SUM a `Count` selector takes over observed census rows, pure over already-extracted triples so
/// the selector is unit-testable without the compiler. An empty `classes` list selects every class (so
/// `total_blocking_census` is `Classes { classes: [], blocking: true }`), and the blocking flag on
/// `Classes`/`Located` decides whether non-blocking rows are counted.
fn census_count_sum(selector: &CensusSelector, rows: &[CensusRowTriple]) -> i64 {
    rows.iter()
        .filter(|(class, subject, blocking, _)| match selector {
            CensusSelector::AllBlocking => *blocking,
            CensusSelector::AllRows => true,
            CensusSelector::Classes { classes, severity } => {
                severity_matches(severity, *blocking)
                    && (classes.is_empty() || classes.iter().any(|c| c == class))
            }
            CensusSelector::Located {
                class: want_class,
                subject: want_subject,
                severity,
            } => {
                severity_matches(severity, *blocking)
                    && class == want_class
                    && subject == want_subject
            }
        })
        .map(|(_, _, _, count)| *count)
        .sum()
}

/// Whether an observed row's severity is inside a `Severity` selector: Blocking counts only blocking
/// rows, Advisory only advisory, Either counts both (the `any_class_census` severity-independent case).
fn severity_matches(severity: &Severity, blocking: bool) -> bool {
    match severity {
        Severity::Blocking => blocking,
        Severity::Advisory => !blocking,
        Severity::Either => blocking,
    }
}

/// THE COMPARATOR, pure so the "comparator weakened to equality" and "a class dropped from the sum"
/// probes have a named guard: `AtLeast` must accept a sum strictly greater than `k`, and a selector that
/// drops a class changes the sum a `Classes` predicate is decided on.
fn census_count_holds(sum: i64, cmp: &CensusCmp, k: i64) -> bool {
    match cmp {
        CensusCmp::Eq => sum == k,
        CensusCmp::AtLeast => sum >= k,
    }
}

/// MULTISET EQUALITY OVER `(class, subject, count)`, sorted by the whole triple and NOT deduplicated.
/// The host fold already groups a class occurring several times on one subject into a single row whose
/// `count` is the number of occurrences, so a count that moved is a count the subject changed and must
/// not normalize away -- the point `ExpectedCensusRow` exists for and `ExpectedBlockingDiagnostic`
/// (set equality over the pair alone) refuses to state. An extra pair is the fixture refusing for a
/// reason its author did not state; a missing one is a wall that stopped firing. Both are DID-NOT-HOLD
/// -- this is the red control of the work item made reachable.
fn census_histograms_match(
    expected: &[(String, String, i64)],
    observed: &[(String, String, i64)],
) -> bool {
    let normalized = |rows: &[(String, String, i64)]| {
        let mut rows: Vec<(String, String, i64)> = rows.to_vec();
        rows.sort();
        rows
    };
    normalized(expected) == normalized(observed)
}

/// THE CENSUS-PAIR ARM'S DECISION. Take BOTH censuses with the identical fold the deleted seed call
/// drove (`emit_host::compile_dag_diagnostic_census`, measure-armed, rendering nothing), then decide
/// the row's relation between them. A side that cannot be taken is the typed
/// `CensusPairNotRunnable { side }` carrying that side's `NotRunnable` cause verbatim -- never a clean
/// histogram, never an "equal" verdict computed against an operand that was never observed (the pair
/// arm's own red control). The relation is decided over the histogram key `(class, subject, blocking)`
/// with the SUMMED count at each key, so it reproduces the deleted accessors
/// (`census_histograms_equal`, `census_blocking_histograms_equal`,
/// `censuses_differ_by_exactly_the_target_key`) key-for-key rather than re-deriving a notion of equal.
fn run_census_pair_check(
    source_a: &str,
    source_b: &str,
    relation: &CensusPairRelation,
    census_cache: &mut std::collections::HashMap<String, super::CompileDiagnosticCensus>,
) -> CheckVerdict {
    let rows_a = match fold_census_cached(census_cache, source_a) {
        super::CompileDiagnosticCensus::Observed(rows) => rows,
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusPairNotRunnable {
                side: "a".to_string(),
                cause,
            });
        }
    };
    let rows_b = match fold_census_cached(census_cache, source_b) {
        super::CompileDiagnosticCensus::Observed(rows) => rows,
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusPairNotRunnable {
                side: "b".to_string(),
                cause,
            });
        }
    };
    let triples_a: Vec<(String, String, bool, i64)> = rows_a
        .iter()
        .map(|r| {
            (
                r.diagnostic_class.clone(),
                r.subject_name.clone(),
                r.blocking,
                r.count,
            )
        })
        .collect();
    let triples_b: Vec<(String, String, bool, i64)> = rows_b
        .iter()
        .map(|r| {
            (
                r.diagnostic_class.clone(),
                r.subject_name.clone(),
                r.blocking,
                r.count,
            )
        })
        .collect();
    let held = census_pair_relation_holds(&triples_a, &triples_b, relation);
    let relation_label = match relation {
        CensusPairRelation::HistogramsEqual => "histograms_equal".to_string(),
        CensusPairRelation::BlockingHistogramsEqual => "blocking_histograms_equal".to_string(),
        CensusPairRelation::DifferByExactlyKey { class, subject } => {
            format!("differ_by_exactly_key(class={class}, subject={subject})")
        }
        CensusPairRelation::CountDelta { selector, cmp, k } => {
            format!("count_delta(selector={selector:?}, cmp={cmp:?}, k={k})")
        }
    };
    if held {
        CheckVerdict::Held {
            detail: format!(
                "arm=census_pair relation={relation_label} source_a_hist={:?} source_b_hist={:?}",
                census_histogram_map(&triples_a),
                census_histogram_map(&triples_b)
            ),
        }
    } else {
        // Both histograms printed: a pair row is written and debugged by reading what the two compiles
        // actually reported against each other, not by guessing the differential.
        CheckVerdict::DidNotHold {
            detail: format!(
                "arm=census_pair relation={relation_label} source_a_hist={:?} source_b_hist={:?}",
                census_histogram_map(&triples_a),
                census_histogram_map(&triples_b)
            ),
        }
    }
}

type CensusRowTriple = (String, String, bool, i64);
type CensusKey = (String, String, bool);
type CensusHist = std::collections::HashMap<CensusKey, i64>;

fn census_histogram_map(rows: &[CensusRowTriple]) -> CensusHist {
    let mut hist: CensusHist = std::collections::HashMap::new();
    for (class, subject, blocking, count) in rows {
        *hist
            .entry((class.clone(), subject.clone(), *blocking))
            .or_insert(0) += count;
    }
    hist
}

fn census_key_count(hist: &CensusHist, key: &CensusKey) -> i64 {
    hist.get(key).copied().unwrap_or(0)
}

/// THE RELATION, decided over the histogram maps. Pure over already-extracted row triples so it is unit
/// testable without the compiler (the same reason `census_histograms_match` is pure). `HistogramsEqual`
/// and `BlockingHistogramsEqual` require every key of EITHER side to carry the same count on the other
/// (a key present on one side only has count 0 there, so it is visible); the blocking variant restricts
/// to blocking rows first, exactly as `census_blocking_histograms_equal = census_histograms_equal .
/// census_blocking_rows` did. `DifferByExactlyKey` is the directional red-minus-green-by-one of
/// `censuses_differ_by_exactly_the_target_key`: the named key (forced to `blocking == true`, the
/// accessor's target) carries EXACTLY one more occurrence on source_a than source_b, AND every other key
/// of either side agrees. The `+1` at the target is asserted separately from the all-other-keys walk, so
/// this still refuses on two identical censuses (the target would be a 0, not a 1).
fn census_pair_relation_holds(
    a: &[CensusRowTriple],
    b: &[CensusRowTriple],
    relation: &CensusPairRelation,
) -> bool {
    match relation {
        CensusPairRelation::HistogramsEqual => {
            census_histograms_equal_maps(&census_histogram_map(a), &census_histogram_map(b))
        }
        CensusPairRelation::BlockingHistogramsEqual => {
            let blocking_only = |rows: &[CensusRowTriple]| -> Vec<CensusRowTriple> {
                rows.iter().filter(|(_, _, blk, _)| *blk).cloned().collect()
            };
            census_histograms_equal_maps(
                &census_histogram_map(&blocking_only(a)),
                &census_histogram_map(&blocking_only(b)),
            )
        }
        CensusPairRelation::DifferByExactlyKey { class, subject } => {
            let ha = census_histogram_map(a);
            let hb = census_histogram_map(b);
            let target = (class.clone(), subject.clone(), true);
            // The target is asserted FIRST and separately: a comparator that passed on two identical
            // censuses (target count 0 on both) would witness nothing.
            if census_key_count(&ha, &target) - census_key_count(&hb, &target) != 1 {
                return false;
            }
            // Then every key of either side, over the UNION, at offset 0 except the target at +1.
            ha.keys().chain(hb.keys()).all(|key| {
                let da = census_key_count(&ha, key);
                let db = census_key_count(&hb, key);
                if *key == target {
                    da - db == 1
                } else {
                    da == db
                }
            })
        }
        CensusPairRelation::CountDelta { selector, cmp, k } => {
            // THE SAME selected population summed on BOTH operands, then subtracted -- reusing the one
            // `census_count_sum` so the delta cannot diverge from `Count`. Selecting the wrong population
            // inverts the sign (the firmware SoleConstructorViolation case), so the selector is explicit.
            let delta = census_count_sum(selector, a) - census_count_sum(selector, b);
            match cmp {
                CensusDeltaCmp::Eq => delta == *k,
                CensusDeltaCmp::AtLeast => delta >= *k,
                CensusDeltaCmp::AtMost => delta <= *k,
            }
        }
    }
}

fn census_histograms_equal_maps(a: &CensusHist, b: &CensusHist) -> bool {
    // Union of keys, both directions, missing == 0: an offsetting pair (one diagnostic gone, another
    // arrived) cannot hide, because ranging over both supports makes the union the domain.
    a.keys()
        .chain(b.keys())
        .all(|key| census_key_count(a, key) == census_key_count(b, key))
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
        let fixture = Value::Record {
            type_name: ctx.sym("RunnerFixtureManifest"),
            fields: fields(vec![
                ("modules", list_value(vec![module])),
                ("entry", str("test.dag")),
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

    /// THE RED CONTROL OF THE CENSUS ARM, MEASURED ON THE COMPARISON ITSELF. Where the refusal arm is
    /// set equality over `(class, subject)`, the census arm is MULTISET equality over `(class, subject,
    /// count)`: a count the compiler reported is a fact about the subject, so a count that moved is a
    /// did-not-hold, not noise. The four cases are the same partition the refusal arm gets right, with
    /// the count axis added: agreement, the wall absent, the wall replaced (class or subject), the wall
    /// at a DIFFERENT COUNT, and the wall plus a stranger.
    #[test]
    fn a_census_expectation_holds_only_on_the_exact_blocking_multiset() {
        let triple = |c: &str, s: &str, n: i64| -> (String, String, i64) {
            (c.to_string(), s.to_string(), n)
        };
        let expected = vec![triple("TypeMismatch", "text_len", 1)];
        // Agreement, order-independent.
        assert!(census_histograms_match(&expected, &expected));
        assert!(census_histograms_match(
            &expected,
            &vec![triple("TypeMismatch", "text_len", 1)]
        ));
        // THE WALL DID NOT FIRE: the empty census is not a stated blocking row. This is the arm the
        // two `s_` claims rely on -- an empty expected histogram matches only an empty observed one.
        assert!(census_histograms_match(&[], &[]));
        assert!(!census_histograms_match(&expected, &[]));
        // THE WALL FIRED FOR A DIFFERENT REASON -- the class moved, or the subject moved.
        assert!(!census_histograms_match(
            &expected,
            &vec![triple("FieldNotFound", "text_len", 1)]
        ));
        assert!(!census_histograms_match(
            &expected,
            &vec![triple("TypeMismatch", "other", 1)]
        ));
        // THE WALL AT A DIFFERENT COUNT: this axis is the census arm's whole reason to exist beside the
        // refusal arm, so a count that silently normalized away (set equality) would be the bug.
        assert!(!census_histograms_match(
            &expected,
            &vec![triple("TypeMismatch", "text_len", 2)]
        ));
        // ...and it holds at the count the compiler actually reported, not merely at ">0".
        assert!(census_histograms_match(
            &vec![triple("TypeMismatch", "text_len", 3)],
            &vec![triple("TypeMismatch", "text_len", 3)]
        ));
        // THE WALL FIRED ALONGSIDE A STRANGER: two distinct keys, so the multiset differs even though
        // the first triple matches.
        assert!(!census_histograms_match(
            &expected,
            &vec![
                triple("TypeMismatch", "text_len", 1),
                triple("UnresolvedType", "std.gone", 1)
            ]
        ));
    }

    /// THE RED CONTROL OF THE CENSUS-PAIR ARM. A relation between two compiles must be decided by
    /// MEASURING BOTH sides, never by pinning two snapshots -- so each of the three relations is checked
    /// against the failure the manager named. `HistogramsEqual` / `BlockingHistogramsEqual` must refuse
    /// when a count moved (an equal verdict against a moved count would be the change-detector
    /// `gunbc.design_argument::fail_closed` rejects); `DifferByExactlyKey` must refuse on two identical
    /// censuses (the target's `+1` is asserted separately) AND when a SECOND key differs (a comparator
    /// that let a second key slide would read a real regression as "differ by exactly the target"); and a
    /// key present on only one side must count as differing, since the union is the domain.
    #[test]
    fn a_census_pair_relation_holds_only_on_the_measured_relation() {
        let row = |c: &str, s: &str, blk: bool, n: i64| -> (String, String, bool, i64) {
            (c.to_string(), s.to_string(), blk, n)
        };

        // ---- HistogramsEqual ----
        let eq_rel = CensusPairRelation::HistogramsEqual;
        let a = vec![row("TypeMismatch", "text_len", true, 1)];
        assert!(census_pair_relation_holds(&a, &a.clone(), &eq_rel));
        // A count that moved is NOT equal -- a relation needs an independent referent, not a snapshot.
        assert!(!census_pair_relation_holds(
            &a,
            &vec![row("TypeMismatch", "text_len", true, 2)],
            &eq_rel
        ));
        // A key present on one side only is visible; an offsetting pair cannot hide.
        assert!(!census_pair_relation_holds(
            &a,
            &vec![
                row("TypeMismatch", "text_len", true, 1),
                row("UnresolvedType", "x", true, 1)
            ],
            &eq_rel
        ));
        // `blocking` is part of the key, so a class/subject that differs only on severity is NOT equal.
        assert!(!census_pair_relation_holds(
            &vec![row("T", "s", true, 1)],
            &vec![row("T", "s", false, 1)],
            &eq_rel
        ));

        // ---- BlockingHistogramsEqual: advisory rows are outside the relation ----
        let beq = CensusPairRelation::BlockingHistogramsEqual;
        let a2 = vec![
            row("TypeMismatch", "text_len", true, 1),
            row("Deprecation", "note", false, 5),
        ];
        let b2 = vec![
            row("TypeMismatch", "text_len", true, 1),
            row("Deprecation", "note", false, 9),
        ];
        // The advisory count differs but the blocking histogram is equal -> holds.
        assert!(census_pair_relation_holds(&a2, &b2, &beq));
        // A blocking difference is caught even though the advisory rows would have matched.
        assert!(!census_pair_relation_holds(
            &a2,
            &vec![row("TypeMismatch", "text_len", true, 2)],
            &beq
        ));

        // ---- DifferByExactlyKey: red(a) - green(b) == +1 at target, every other key equal ----
        let diff = CensusPairRelation::DifferByExactlyKey {
            class: "TypeMismatch".to_string(),
            subject: "text_len".to_string(),
        };
        let red = vec![
            row("TypeMismatch", "text_len", true, 2),
            row("UnresolvedType", "x", true, 1),
        ];
        let green = vec![
            row("TypeMismatch", "text_len", true, 1),
            row("UnresolvedType", "x", true, 1),
        ];
        assert!(census_pair_relation_holds(&red, &green, &diff));
        // TWO IDENTICAL CENSUSES do not witness a differential.
        assert!(!census_pair_relation_holds(&green, &green.clone(), &diff));
        // A SECOND differing key turns it red (a weakened relation must fail, not pass).
        let red_two = vec![
            row("TypeMismatch", "text_len", true, 2),
            row("UnresolvedType", "x", true, 2),
        ];
        let green_two = vec![
            row("TypeMismatch", "text_len", true, 1),
            row("UnresolvedType", "x", true, 1),
        ];
        assert!(!census_pair_relation_holds(&red_two, &green_two, &diff));
        // The target is forced to `blocking == true`: an ADVISORY movement at that class/subject is not
        // the blocking differential, so it must not read held.
        assert!(!census_pair_relation_holds(
            &vec![
                row("TypeMismatch", "text_len", true, 1),
                row("TypeMismatch", "text_len", false, 2),
            ],
            &vec![
                row("TypeMismatch", "text_len", true, 1),
                row("TypeMismatch", "text_len", false, 1),
            ],
            &diff
        ));
        // A key present on only the red side is a differential at that key (the union is the domain).
        let diff_newwall = CensusPairRelation::DifferByExactlyKey {
            class: "NewWall".to_string(),
            subject: "y".to_string(),
        };
        assert!(census_pair_relation_holds(
            &vec![
                row("TypeMismatch", "text_len", true, 1),
                row("NewWall", "y", true, 1),
            ],
            &vec![row("TypeMismatch", "text_len", true, 1)],
            &diff_newwall
        ));
    }

    #[test]
    fn a_census_count_predicate_holds_only_on_the_measured_sum_and_comparator() {
        let row = |c: &str, s: &str, blk: bool, n: i64| -> (String, String, bool, i64) {
            (c.to_string(), s.to_string(), blk, n)
        };
        let rows = vec![
            row("TypeMismatch", "a", true, 2),
            row("UnresolvedType", "b", true, 3),
            row("Deprecation", "c", false, 7),
        ];
        // AllBlocking sums only the blocking rows (2 + 3), never the advisory 7.
        assert_eq!(census_count_sum(&CensusSelector::AllBlocking, &rows), 5);
        // AllRows sums everything (2 + 3 + 7).
        assert_eq!(census_count_sum(&CensusSelector::AllRows, &rows), 12);
        // Classes { classes: [] } with Blocking == AllBlocking; a single class narrows it.
        assert_eq!(
            census_count_sum(
                &CensusSelector::Classes {
                    classes: vec![],
                    severity: Severity::Blocking
                },
                &rows
            ),
            5
        );
        assert_eq!(
            census_count_sum(
                &CensusSelector::Classes {
                    classes: vec!["TypeMismatch".to_string()],
                    severity: Severity::Blocking
                },
                &rows
            ),
            2
        );
        // THE "a class dropped from Classes" RED: a selector that silently stopped counting a class would
        // report the same sum as the full blocking set and let a Count predicate hold on a smaller
        // population than the claim asserts. The two sums must differ.
        assert_ne!(
            census_count_sum(&CensusSelector::AllBlocking, &rows),
            census_count_sum(
                &CensusSelector::Classes {
                    classes: vec!["TypeMismatch".to_string()],
                    severity: Severity::Blocking
                },
                &rows
            )
        );
        // SEVERITY Either counts blocking AND advisory; Advisory counts only advisory. `any_class_census`
        // (class filter, no severity filter) is Either -> all rows here.
        assert_eq!(
            census_count_sum(
                &CensusSelector::Classes {
                    classes: vec![],
                    severity: Severity::Either
                },
                &rows
            ),
            12
        );
        assert_eq!(
            census_count_sum(
                &CensusSelector::Classes {
                    classes: vec![],
                    severity: Severity::Advisory
                },
                &rows
            ),
            7
        );
        // Located pins one (class, subject) key at the given severity.
        assert_eq!(
            census_count_sum(
                &CensusSelector::Located {
                    class: "UnresolvedType".to_string(),
                    subject: "b".to_string(),
                    severity: Severity::Blocking
                },
                &rows
            ),
            3
        );
        // THE COMPARATOR RED: `AtLeast` must accept a strictly-greater sum. If the comparator were
        // weakened to equality, the first assertion below would fail.
        assert!(census_count_holds(3, &CensusCmp::AtLeast, 1));
        assert!(census_count_holds(1, &CensusCmp::AtLeast, 1));
        assert!(!census_count_holds(0, &CensusCmp::AtLeast, 1));
        assert!(census_count_holds(1, &CensusCmp::Eq, 1));
        assert!(!census_count_holds(2, &CensusCmp::Eq, 1));
    }

    #[test]
    fn a_count_delta_holds_only_on_the_measured_selector_and_comparator() {
        let row = |c: &str, s: &str, blk: bool, n: i64| -> (String, String, bool, i64) {
            (c.to_string(), s.to_string(), blk, n)
        };
        let delta = |selector: CensusSelector, cmp: CensusDeltaCmp, k: i64| {
            CensusPairRelation::CountDelta { selector, cmp, k }
        };
        let all_blocking = CensusSelector::AllBlocking;
        let baseline = vec![row("TypeMismatch", "a", true, 2)];
        let red_plus1 = vec![
            row("TypeMismatch", "a", true, 2),
            row("NewWall", "b", true, 1),
        ];
        let red_plus2 = vec![
            row("TypeMismatch", "a", true, 2),
            row("X", "b", true, 1),
            row("Y", "c", true, 1),
        ];
        // AtLeast with an EXACTLY-equal delta (1) and with a STRICTLY GREATER delta (2) both hold; equality
        // under AtLeast would break the strictly-greater assertion below.
        assert!(census_pair_relation_holds(
            &red_plus1,
            &baseline,
            &delta(all_blocking.clone(), CensusDeltaCmp::AtLeast, 1)
        ));
        assert!(census_pair_relation_holds(
            &red_plus2,
            &baseline,
            &delta(all_blocking.clone(), CensusDeltaCmp::AtLeast, 1)
        ));
        // EQ is a distinct comparator: a delta of exactly 1 holds, a delta of 2 does not.
        assert!(census_pair_relation_holds(
            &red_plus1,
            &baseline,
            &delta(all_blocking.clone(), CensusDeltaCmp::Eq, 1)
        ));
        assert!(!census_pair_relation_holds(
            &red_plus2,
            &baseline,
            &delta(all_blocking.clone(), CensusDeltaCmp::Eq, 1)
        ));
        // equal censuses: AtLeast { 1 } does not hold.
        assert!(!census_pair_relation_holds(
            &baseline,
            &baseline.clone(),
            &delta(all_blocking.clone(), CensusDeltaCmp::AtLeast, 1)
        ));
        // THE not-positive (`AtMost { 0 }`) COMPARATOR. A delta may be NEGATIVE, so AtMost is not equality.
        let red_fewer = vec![row("TypeMismatch", "a", true, 1)];
        assert!(census_pair_relation_holds(
            &red_fewer,
            &baseline,
            &delta(all_blocking.clone(), CensusDeltaCmp::AtMost, 0)
        ));
        assert!(!census_pair_relation_holds(
            &red_plus1,
            &baseline,
            &delta(all_blocking.clone(), CensusDeltaCmp::AtMost, 0)
        ));

        // THE SELECTOR CASE (firmware_network_boot_standing_witness): subtract a SELECTED population, not
        // all blocking. `red` carries +1 SoleConstructorViolation AND +2 unrelated blocking over `control`.
        // Under the SCV selector the delta is +1; under AllBlocking it is +3 -- so the selector, not total
        // blocking, is what is subtracted (TotalBlockingDelta would have inverted this claim).
        let scv = CensusSelector::Classes {
            classes: vec!["SoleConstructorViolation".to_string()],
            severity: Severity::Blocking,
        };
        let control = vec![row("SoleConstructorViolation", "f", true, 1)];
        let scv_red = vec![
            row("SoleConstructorViolation", "f", true, 2),
            row("OtherWall", "g", true, 1),
            row("OtherWall", "h", true, 1),
        ];
        assert!(census_pair_relation_holds(
            &scv_red,
            &control,
            &delta(scv.clone(), CensusDeltaCmp::AtLeast, 1)
        ));
        // AllBlocking on the SAME two censuses is +3, so AtLeast { 4 } is FALSE while the SCV AtLeast { 1 }
        // is TRUE -- the only way these two differ is the selector.
        assert!(!census_pair_relation_holds(
            &scv_red,
            &control,
            &delta(all_blocking.clone(), CensusDeltaCmp::AtLeast, 4)
        ));
        assert!(census_pair_relation_holds(
            &scv_red,
            &control,
            &delta(all_blocking.clone(), CensusDeltaCmp::AtLeast, 1)
        ));

        // THE EITHER-SEVERITY CASE: an ADVISORY-only difference is invisible to a Blocking selector and
        // visible to an Either one. Blocking selector -> delta 0 -> AtLeast { 1 } false; Either -> delta 3.
        let adv_control = vec![row("TypeMismatch", "a", true, 1)];
        let adv_red = vec![
            row("TypeMismatch", "a", true, 1),
            row("Deprecation", "note", false, 3),
        ];
        let dep_blocking = CensusSelector::Classes {
            classes: vec!["Deprecation".to_string()],
            severity: Severity::Blocking,
        };
        let dep_either = CensusSelector::Classes {
            classes: vec!["Deprecation".to_string()],
            severity: Severity::Either,
        };
        assert!(!census_pair_relation_holds(
            &adv_red,
            &adv_control,
            &delta(dep_blocking, CensusDeltaCmp::AtLeast, 1)
        ));
        assert!(census_pair_relation_holds(
            &adv_red,
            &adv_control,
            &delta(dep_either, CensusDeltaCmp::AtLeast, 1)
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
}
