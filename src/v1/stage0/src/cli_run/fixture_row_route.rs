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
    /// THE POSITIVE EMISSION CONTROL over the hermetic host fold: compile completed, zero blocking
    /// diagnostics, at least one emitted file, positive module count. Realized only on a
    /// `HermeticRenderedManifest` operand, whose fold the runner already reads once in `observe`; the
    /// facts come from that SAME host outcome (no second compile, no re-derived digest — the digests
    /// are plain `String` in the outcome and nonempty by their fixed-width-hex producers). A `Single`
    /// (measure-armed, render-nothing) operand asked for this is refused by name: rendering nothing
    /// cannot evidence an emission.
    CompletedEmission,
    /// THE MODULE COUNT, PINNED, over the hermetic host fold: the host's `module_count` compared with
    /// `k` by `cmp` (`Eq` pins "== k" — that the compile processed exactly k modules; `AtLeast` pins
    /// ">= k"). Read from the SAME hermetic host outcome `CompletedEmission` reads, never a second
    /// compile. A `Single` (measure-armed) operand reports no module count and is refused by name.
    ModuleCount { cmp: CensusCmp, k: i64 },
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
        measure: CensusMeasure,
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
        measure: CensusMeasure,
    },
    /// `count(sel_a)` compared to `count(sel_b)` over ONE fixture, both selectors summed over the SAME
    /// observed rows (never a second compile, unlike `row_census_pair`'s double fold). Reuses
    /// `census_count_sum` and the existing `CensusCmp` (`Eq | AtLeast`); no new comparator. A census
    /// that could not be taken is the runner's typed `CensusNotRunnable` (gated at the top of
    /// `run_census_check`), so the row is never satisfied at `0 == 0` when the compile was unrunnable.
    SelectorCountsEq {
        sel_a: CensusSelector,
        cmp: CensusCmp,
        sel_b: CensusSelector,
    },
    /// THE PRIMARY-BLOCKING-CLASS test. The runner's selectors only SUM counts and have no notion of
    /// row ORDER, so this is the one predicate that reads the census's FIRST blocking row: it holds iff
    /// the first blocking row (in census order) has `diagnostic_class == expected_class`. It mirrors
    /// `guarantee_probe_corpus::observation_is_blocking_refusal`, which is `census_primary_observation`
    /// (first blocking row -> `RefusedTyped`) compared by class -- count is ignored and any number of
    /// other classes may follow the primary. No blocking row at all -> `DidNotHold` (the seed reads that
    /// as `AcceptedClean`, which is not a blocking refusal); an unrunnable census is the typed
    /// `CensusNotRunnable` refused at the top of `run_census_check`.
    PrimaryBlockingClass { expected_class: String },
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
    /// COMPLEMENT of `Located`: every row at `severity` whose `(class, subject)` is NOT the given key.
    /// Combined with `Located { class, subject, severity } >= 1` this expresses "exactly the blocking
    /// rows are at this key", which needs no cross-selector equality and no literal count.
    NotLocated {
        class: String,
        subject: String,
        severity: Severity,
    },
    /// THE ONE GENERALIZED SELECTION: an independent class filter x an independent subject filter, at a
    /// severity. Every "count rows by class and/or subject" question the corpus asks is one setting of
    /// these two axes, so they are not separate variants: `Located` is `Is(c) x Is(s)`, the class-scoped
    /// complement is `Is(c) x IsNot(s)`, a subject-only blocking wall is `Any x Is(s)`, and a class
    /// counted anywhere is `Is(c) x Any`. `NotLocated` stays its own variant because it excludes a
    /// `(class, subject)` PAIR, which is not a conjunction of per-axis filters.
    Filtered {
        class_filter: ClassFilter,
        subject_filter: SubjectFilter,
        severity: Severity,
    },
}

/// THE CLASS AXIS of `CensusSelector::Filtered`: no class filter, or rows of one class.
#[derive(Clone, Debug, PartialEq)]
enum ClassFilter {
    Any,
    Is(String),
}

/// THE SUBJECT AXIS of `CensusSelector::Filtered`: no subject filter, rows at one subject, rows at
/// any subject OTHER than one (the complement form, which is what makes "a row of this class sits
/// somewhere else" expressible without a second selector or a literal count), or rows whose subject
/// CONTAINS a phrase. `Contains` matches the census row's SUBJECT field only and never cause text —
/// the row type carries no cause field, so a phrase cannot leak from a diagnostic message here.
#[derive(Clone, Debug, PartialEq)]
enum SubjectFilter {
    Any,
    Is(String),
    IsNot(String),
    Contains(String),
}

/// THE COMPARATORS the single-census `Count` uses. Observed sums are non-negative, so the corpus's
/// `<= 0` bodies are `Eq { 0 }`; no `AtMost` is admitted because none is used.
#[derive(Clone, Debug, PartialEq)]
enum CensusCmp {
    Eq,
    AtLeast,
}

/// WHAT A COUNT IS TAKEN OVER: the sum of the selected rows' OCCURRENCE counts (`Occurrences`, the
/// census fold's `count` field, which groups occurrences per `(class, subject)` row), or the NUMBER OF
/// SELECTED ROWS (`Rows`). The seed route counted both: a fold summing row counts and a filtered-row
/// cardinality `count(census_blocking_rows(...))`. The two measures agree at `Eq 0` and `AtLeast 1` but
/// diverge at `Eq k` (k >= 1), at deltas and at cross-fixture row equality, so the axis is spelled
/// explicitly at every `row_count`/`CountDelta` call site in the corpus -- there is no silent default,
/// and a missing measure is a parse refusal, never a widening.
#[derive(Clone, Copy, Debug, PartialEq)]
enum CensusMeasure {
    Occurrences,
    Rows,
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
                Ok(CensusPairRelation::CountDelta {
                    selector,
                    cmp,
                    k,
                    measure: parse_census_measure(ctx, relation_fields)?,
                })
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
                Ok(CensusPredicate::Count {
                    selector,
                    cmp,
                    k,
                    measure: parse_census_measure(ctx, fields)?,
                })
            }
            "SelectorCountsEq" => {
                let sel_a_value = ctx
                    .field(fields, "selector_a")
                    .ok_or_else(|| "`selector_a` is absent".to_string())?;
                let sel_a = parse_census_selector(ctx, sel_a_value)?;
                let cmp = parse_census_cmp(ctx, fields)?;
                let sel_b_value = ctx
                    .field(fields, "selector_b")
                    .ok_or_else(|| "`selector_b` is absent".to_string())?;
                let sel_b = parse_census_selector(ctx, sel_b_value)?;
                Ok(CensusPredicate::SelectorCountsEq { sel_a, cmp, sel_b })
            }
            "PrimaryBlockingClass" => {
                let expected_class = str_field(ctx, fields, "expected_class")?;
                Ok(CensusPredicate::PrimaryBlockingClass { expected_class })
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
            "NotLocated" => Ok(CensusSelector::NotLocated {
                class: str_field(ctx, fields, "diagnostic_class")?,
                subject: str_field(ctx, fields, "subject_name")?,
                severity: parse_census_severity(ctx, fields)?,
            }),
            "Filtered" => Ok(CensusSelector::Filtered {
                class_filter: parse_class_filter(ctx, fields)?,
                subject_filter: parse_subject_filter(ctx, fields)?,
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

/// THE CLASS AXIS of `CensusSelector::Filtered`, read from a `ClassFilter` value: `ClassAny`, or
/// `ClassIs { diagnostic_class }`. An axis that cannot be parsed is a REFUSAL naming the axis -- never
/// a silent `Any`, because a filter that quietly vanished would report a WIDER census than the claim
/// asked for and could turn a did-not-hold into a held.
fn parse_class_filter(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
) -> Result<ClassFilter, String> {
    match ctx.field(fields, "class_filter") {
        Some(Value::Variant {
            variant_name,
            fields: inner,
            ..
        }) => match ctx.resolve(*variant_name).as_str() {
            "ClassAny" => Ok(ClassFilter::Any),
            "ClassIs" => Ok(ClassFilter::Is(str_field(ctx, inner, "diagnostic_class")?)),
            other => Err(format!(
                "`ClassFilter` variant `{other}` is not one the runner realizes"
            )),
        },
        Some(other) => Err(format!(
            "`class_filter` is `{}`, expected a ClassFilter",
            ctx.format_value(other)
        )),
        None => Err("`class_filter` is absent".to_string()),
    }
}

/// THE SUBJECT AXIS of `CensusSelector::Filtered`, read from a `SubjectFilter` value: `SubjectAny`,
/// `SubjectContains { subject_substring }`, `SubjectIs { subject_name }`, or
/// `SubjectIsNot { subject_name }`. Refuses rather than defaulting,
/// for the same reason as the class axis.
fn parse_subject_filter(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
) -> Result<SubjectFilter, String> {
    match ctx.field(fields, "subject_filter") {
        Some(Value::Variant {
            variant_name,
            fields: inner,
            ..
        }) => match ctx.resolve(*variant_name).as_str() {
            "SubjectAny" => Ok(SubjectFilter::Any),
            "SubjectContains" => {
                let needle = str_field(ctx, inner, "subject_substring")?;
                if needle.is_empty() {
                    return Err(
                        "`SubjectContains` requires a non-empty `subject_substring`: an empty needle matches every subject and silently behaves like `SubjectAny`"
                            .to_string(),
                    );
                }
                Ok(SubjectFilter::Contains(needle))
            }
            "SubjectIs" => Ok(SubjectFilter::Is(str_field(ctx, inner, "subject_name")?)),
            "SubjectIsNot" => Ok(SubjectFilter::IsNot(str_field(ctx, inner, "subject_name")?)),
            other => Err(format!(
                "`SubjectFilter` variant `{other}` is not one the runner realizes"
            )),
        },
        Some(other) => Err(format!(
            "`subject_filter` is `{}`, expected a SubjectFilter",
            ctx.format_value(other)
        )),
        None => Err("`subject_filter` is absent".to_string()),
    }
}

/// THE MEASURE AXIS, required at every `Count`/`CountDelta` parse. There is no default: a row that
/// omits the measure is refused at the parse boundary, because silently choosing `Occurrences` would
/// let a rows-counting original port as an occurrence sum and read HELD on a fixture where the two
/// measures differ.
fn parse_census_measure(
    ctx: &InterpContext,
    fields: &[(crate::v1_interpreter::Symbol, Value)],
) -> Result<CensusMeasure, String> {
    match ctx.field(fields, "measure") {
        Some(Value::Variant { variant_name, .. }) => match ctx.resolve(*variant_name).as_str() {
            "MeasureOccurrences" => Ok(CensusMeasure::Occurrences),
            "MeasureRows" => Ok(CensusMeasure::Rows),
            other => Err(format!(
                "`CensusMeasure` variant `{other}` is not one the runner realizes"
            )),
        },
        Some(other) => Err(format!(
            "`measure` is `{}`, expected a CensusMeasure",
            ctx.format_value(other)
        )),
        None => Err("`measure` is absent: the measure is spelled at every call (MeasureOccurrences or MeasureRows), never defaulted".to_string()),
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
                    // empty) gets a green row that observes nothing.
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
                "CensusExpected" => {
                    let predicate = parse_census_predicate(ctx, expectation_fields)?;
                    ParsedExpectation::Census { predicate }
                }
                "CensusPairExpected" => {
                    let source_b = str_field(ctx, expectation_fields, "source_b")?;
                    let relation = parse_census_pair_relation(ctx, expectation_fields)?;
                    ParsedExpectation::CensusPair { source_b, relation }
                }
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
                    let cmp = parse_census_cmp(ctx, expectation_fields)?;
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

fn run_check(check: &ParsedCheck, plan: &CheckPlan, observations: &[Observation]) -> CheckVerdict {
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
                run_census_check(predicate, &observations[*slot].census)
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
                run_module_count_check(cmp, *k, &observations[*slot])
            }
            _ => unreachable!("a module-count plan pairs with a module-count expectation"),
        },
        CheckPlan::CensusPair { slot_a, slot_b } => match &check.expectation {
            ParsedExpectation::CensusPair { relation, .. } => run_census_pair_check(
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
            check_emitted_text("emitted_text", &files, emitted_file, includes, excludes)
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

/// THE CENSUS ARM'S DECISION. Take the census with the IDENTICAL fold the deleted seed call drove
/// (`emit_host::compile_dag_diagnostic_census` -- measure-armed, rendering nothing), then compare the
/// BLOCKING histogram: every `(class, subject)` and the `count` the compiler reported for it, against
/// the row's pinned rows. The comparison reads only the observed BLOCKING rows -- severity is the
/// compiler's (`compile_clean_diagnostic_is_hard`), not the author's, so an advisory row neither
/// satisfies nor defeats a blocking row the way the `ExpectedCensusRow` type refuses to carry
/// `blocking`. A census that could not be taken (`NotRunnable`) is the runner's `CensusNotRunnable`,
/// never a histogram read as clean -- the same rule that makes `FixtureCheckReadout` have two arms and
/// no third could-not-measure arm.
fn run_census_check(
    predicate: &CensusPredicate,
    observed: &super::CompileDiagnosticCensus,
) -> CheckVerdict {
    // THE HISTOGRAM IS THE ACQUIRED OBSERVATION, not a fresh fold. `observed` was folded once per
    // distinct operand by `run_row_checks`; a census that could not be taken (`NotRunnable`) is the
    // runner's typed refusal, never an empty histogram -- a predicate sharing a NotRunnable operand is
    // refused, it never reads it as "zero blocking".
    let observed_all = match observed {
        super::CompileDiagnosticCensus::Observed(rows) => rows.as_slice(),
        super::CompileDiagnosticCensus::NotRunnable(cause) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CensusNotRunnable {
                cause: cause.clone(),
            });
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
        CensusPredicate::Count {
            selector,
            cmp,
            k,
            measure,
        } => {
            let triples = census_triples(observed_all);
            let sum = census_count(selector, &triples, *measure);
            let detail = format!(
                "arm=census count measure={measure:?} sum={sum} selector={selector:?} cmp={cmp:?} k={k}"
            );
            observed_verdict(census_count_holds(sum, cmp, *k), detail)
        }
        CensusPredicate::SelectorCountsEq { sel_a, cmp, sel_b } => {
            // Both sums come off the SAME observed rows: one fold, one fixture, two selectors. The
            // comparator is the existing CensusCmp applied to (sum_a, sum_b) -- Eq means the two
            // selector counts are equal, AtLeast means sel_a is at least sel_b. A NotRunnable census
            // was already refused at the top of this fn, so this arm never sees an empty histogram.
            let triples = census_triples(observed_all);
            let sum_a = census_count_sum(sel_a, &triples);
            let sum_b = census_count_sum(sel_b, &triples);
            let detail = format!(
                "arm=census selector_counts_eq sum_a={sum_a} sel_a={sel_a:?} cmp={cmp:?} sum_b={sum_b} sel_b={sel_b:?}"
            );
            observed_verdict(census_count_holds(sum_a, cmp, sum_b), detail)
        }
        CensusPredicate::PrimaryBlockingClass { expected_class } => {
            // The census is read in fold order; the primary is the first row that is blocking. This is
            // the ONLY census predicate that depends on row order (the selectors only sum). A missing
            // blocking row is the seed's AcceptedClean -> not a refusal -> DidNotHold; an unrunnable
            // census was refused at the top of this fn, so we never reach here with no rows to trust.
            match observed_all.iter().find(|r| r.blocking) {
                None => CheckVerdict::DidNotHold {
                    detail: format!(
                        "arm=census primary_blocking_class expected={expected_class} observed=no_blocking_rows"
                    ),
                },
                Some(first) => {
                    let held = first.diagnostic_class == *expected_class;
                    let detail = format!(
                        "arm=census primary_blocking_class expected={expected_class} first_blocking_class={} subject={}",
                        first.diagnostic_class, first.subject_name
                    );
                    observed_verdict(held, detail)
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
fn run_projection_check(
    owner_module: &str,
    declaration_name: &str,
    compare: &ProjectionCompare,
    observed: &Observation,
) -> CheckVerdict {
    let facts = match hermetic_facts_or_refusal(observed) {
        Ok(facts) => facts,
        Err(verdict) => return verdict,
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
    observed_verdict(census_count_holds(facts.module_count, cmp, k), detail)
}

/// THE SUM a `Count` selector takes over observed census rows, pure over already-extracted triples so
/// the selector is unit-testable without the compiler. An empty `classes` list selects every class (so
/// `total_blocking_census` is `Classes { classes: [], blocking: true }`), and the blocking flag on
/// `Classes`/`Located` decides whether non-blocking rows are counted.
fn census_count_sum(selector: &CensusSelector, rows: &[CensusRowTriple]) -> i64 {
    rows.iter()
        .filter(|row| census_row_selected(selector, row))
        .map(|(_, _, _, count)| *count)
        .sum()
}

/// THE MEASURE ARM of `Count`/`CountDelta`: `Occurrences` sums the selected rows' `count` field (one
/// rule with `census_count_sum`, so the two measures can never disagree on the selected population);
/// `Rows` counts the selected rows themselves -- the shape the seed route's
/// `count(census_blocking_rows(...))` filtered-row cardinality spelled.
fn census_count(
    selector: &CensusSelector,
    rows: &[CensusRowTriple],
    measure: CensusMeasure,
) -> i64 {
    match measure {
        CensusMeasure::Occurrences => census_count_sum(selector, rows),
        CensusMeasure::Rows => rows
            .iter()
            .filter(|row| census_row_selected(selector, row))
            .count() as i64,
    }
}

/// THE ONE SELECTION RULE shared by both measures: a row is selected when its `(class, subject,
/// blocking)` satisfy the selector's axes. Extracted so the `Rows` measure cannot drift from the
/// `Occurrences` sum on which population is counted.
fn census_row_selected(selector: &CensusSelector, row: &CensusRowTriple) -> bool {
    let (class, subject, blocking, _) = row;
    match selector {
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
            severity_matches(severity, *blocking) && class == want_class && subject == want_subject
        }
        CensusSelector::NotLocated {
            class: want_class,
            subject: want_subject,
            severity,
        } => {
            severity_matches(severity, *blocking)
                && !(class == want_class && subject == want_subject)
        }
        CensusSelector::Filtered {
            class_filter,
            subject_filter,
            severity,
        } => {
            let class_ok = match class_filter {
                ClassFilter::Any => true,
                ClassFilter::Is(want_class) => class == want_class,
            };
            let subject_ok = match subject_filter {
                SubjectFilter::Any => true,
                SubjectFilter::Contains(needle) => subject.contains(needle.as_str()),
                SubjectFilter::Is(want_subject) => subject == want_subject,
                SubjectFilter::IsNot(want_subject) => subject != want_subject,
            };
            severity_matches(severity, *blocking) && class_ok && subject_ok
        }
    }
}

/// Whether an observed row's severity is inside a `Severity` selector: Blocking counts only blocking
/// rows, Advisory only advisory, Either counts both (the `any_class_census` severity-independent case).
fn severity_matches(severity: &Severity, blocking: bool) -> bool {
    match severity {
        Severity::Blocking => blocking,
        Severity::Advisory => !blocking,
        Severity::Either => true,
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
    let (triples_a, triples_b) = match (observed_a, observed_b) {
        (NotRunnable(cause), _) => return refused("a", cause),
        (_, NotRunnable(cause)) => return refused("b", cause),
        (Observed(a), Observed(b)) => (census_triples(a), census_triples(b)),
    };
    // The verdict folds the FULL histograms and the text is built AFTER it, so shortening text cannot move
    // the verdict; CountDelta's numbers come from `census_selected_counts`, the rule the verdict also uses.
    let held = census_pair_relation_holds(&triples_a, &triples_b, relation);
    let relation_label = match relation {
        CensusPairRelation::HistogramsEqual => "histograms_equal".to_string(),
        CensusPairRelation::BlockingHistogramsEqual => "blocking_histograms_equal".to_string(),
        CensusPairRelation::DifferByExactlyKey { class, subject } => {
            format!("differ_by_exactly_key(class={class}, subject={subject})")
        }
        CensusPairRelation::CountDelta {
            selector,
            cmp,
            k,
            measure,
        } => {
            format!("count_delta(selector={selector:?}, cmp={cmp:?}, k={k}, measure={measure:?})")
        }
    };
    let ha = census_histogram_map(&triples_a);
    let hb = census_histogram_map(&triples_b);
    // blocking / advisory per side, from the same `census_count` rule (all minus blocking is advisory).
    let side_totals = |rows: &[CensusRowTriple]| -> (i64, i64) {
        let all = census_count(&CensusSelector::AllRows, rows, CensusMeasure::Occurrences);
        let blocking = census_count(
            &CensusSelector::AllBlocking,
            rows,
            CensusMeasure::Occurrences,
        );
        (blocking, all - blocking)
    };
    let (a_blocking, a_advisory) = side_totals(&triples_a);
    let (b_blocking, b_advisory) = side_totals(&triples_b);
    let selected_part = match relation {
        CensusPairRelation::CountDelta {
            selector, measure, ..
        } => {
            let (sa, sb) = census_selected_counts(selector, *measure, &triples_a, &triples_b);
            format!(" selected_a={sa} selected_b={sb} delta={}", sa - sb)
        }
        _ => String::new(),
    };
    // differ_by_exactly_key's target (forced blocking) is ALWAYS printed, equal or not, so a red shows a=0 b=0.
    let target: Option<CensusKey> = match relation {
        CensusPairRelation::DifferByExactlyKey { class, subject } => {
            Some((class.clone(), subject.clone(), true))
        }
        _ => None,
    };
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

fn census_triples(rows: &[super::CompileDiagnosticCensusRow]) -> Vec<CensusRowTriple> {
    rows.iter()
        .map(|r| {
            (
                r.diagnostic_class.clone(),
                r.subject_name.clone(),
                r.blocking,
                r.count,
            )
        })
        .collect()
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

/// BYTE BUDGET for one line's differing-key list; inside the 262144 refusal allowance, bound untouched.
/// It bounds the LISTED KEYS only: the ` and <M> more` tail is added on top of it, so one line's
/// `differing=` segment reaches 2048 bytes of keys PLUS the tail.
const CENSUS_PAIR_KEY_LIST_BUDGET_BYTES: usize = 2048;

/// THE ONE SELECTION RULE: the two counts a CountDelta delta is subtracted from; verdict and print share it.
fn census_selected_counts(
    selector: &CensusSelector,
    measure: CensusMeasure,
    a: &[CensusRowTriple],
    b: &[CensusRowTriple],
) -> (i64, i64) {
    (
        census_count(selector, a, measure),
        census_count(selector, b, measure),
    )
}

/// THE DIFFERING-KEY LIST: over the union (missing==0), differing keys target-first then blocking-before-
/// advisory sorted, first entry always then while they fit, rest counted as ` and <M> more`.
fn census_pair_key_list_text(
    ha: &CensusHist,
    hb: &CensusHist,
    target: Option<&CensusKey>,
    budget_bytes: usize,
) -> (String, usize) {
    let keys: std::collections::BTreeSet<&CensusKey> = ha.keys().chain(hb.keys()).collect();
    let differs = |k: &&CensusKey| census_key_count(ha, *k) != census_key_count(hb, *k);
    let mut rest: Vec<&CensusKey> = keys
        .iter()
        .filter(|k| target != Some(**k) && differs(k))
        .copied()
        .collect();
    rest.sort_by_key(|k| !k.2);
    let equal = keys
        .iter()
        .filter(|k| target != Some(**k) && !differs(k))
        .count();
    let mut text = String::new();
    let mut shown_rest = 0usize;
    for k in target.into_iter().chain(rest.iter().copied()) {
        let (ca, cb) = (census_key_count(ha, k), census_key_count(hb, k));
        let entry = format!("({},{},{}):a={ca} b={cb}", k.0, k.1, k.2);
        if text.is_empty() || text.len() + 1 + entry.len() <= budget_bytes {
            if !text.is_empty() {
                text.push(',');
            }
            text.push_str(&entry);
            if Some(k) != target {
                shown_rest += 1;
            }
        } else {
            break;
        }
    }
    let more = rest.len() - shown_rest;
    if more > 0 {
        text.push_str(&format!(" and {more} more"));
    }
    (text, equal)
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
        CensusPairRelation::CountDelta {
            selector,
            cmp,
            k,
            measure,
        } => {
            // THE SAME selected population on BOTH operands, from `census_selected_counts` (the one rule
            // the print shares), then subtracted on the relation's measure. Selecting the wrong population
            // inverts the sign (the firmware SoleConstructorViolation case), so the selector is explicit.
            let (selected_a, selected_b) = census_selected_counts(selector, *measure, a, b);
            let delta = selected_a - selected_b;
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
            assert_eq!(
                claim_outcome_kind(&outcome),
                crate::instrument_registry_generated::CLAIM_ROUTE_OUTCOME_KIND_FIXTURE_CHECK_REFUSED
            );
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

    #[test]
    fn census_pair_refuses_the_first_unavailable_side() {
        use crate::cli_run::CompileDiagnosticCensus::{NotRunnable, Observed};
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

    // Shared builders for the census-pair print tests.
    fn pp_row(c: &str, s: &str, blk: bool, n: i64) -> CompileDiagnosticCensusRow {
        CompileDiagnosticCensusRow {
            diagnostic_class: c.to_string(),
            subject_name: s.to_string(),
            blocking: blk,
            count: n,
            rendered_pair: None,
        }
    }
    fn pp_triple(c: &str, s: &str, blk: bool, n: i64) -> (String, String, bool, i64) {
        (c.to_string(), s.to_string(), blk, n)
    }

    #[test]
    fn the_census_pair_held_line_lists_no_key() {
        use super::CompileDiagnosticCensus::Observed;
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
        use super::CompileDiagnosticCensus::Observed;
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
            .map(|i| pp_triple("Cls", &format!("s{i}"), false, 2))
            .collect();
        let b: Vec<_> = (0..20)
            .map(|i| pp_triple("Cls", &format!("s{i}"), false, 1))
            .collect();
        let (listed, equal_left) = census_pair_key_list_text(
            &census_histogram_map(&a),
            &census_histogram_map(&b),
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
        let rows = vec![pp_triple("Noise", "n", true, 1)];
        let target = ("T".to_string(), "k".to_string(), true);
        let (listed, equal_left) = census_pair_key_list_text(
            &census_histogram_map(&rows),
            &census_histogram_map(&rows),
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
        use super::CompileDiagnosticCensus::Observed;
        let rel = CensusPairRelation::CountDelta {
            selector: CensusSelector::AllBlocking,
            cmp: CensusDeltaCmp::AtMost,
            k: 0,
            measure: CensusMeasure::Occurrences,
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
        let mut a = vec![pp_triple("T", "k", true, 2)];
        let b = vec![pp_triple("T", "k", true, 1)];
        for i in 0..3 {
            a.push(pp_triple("Filler", &format!("f{i}"), true, 1));
        }
        let rel = CensusPairRelation::DifferByExactlyKey {
            class: "T".to_string(),
            subject: "k".to_string(),
        };
        assert!(!census_pair_relation_holds(&a, &b, &rel));
        let target = ("T".to_string(), "k".to_string(), true);
        let (listed, _) = census_pair_key_list_text(
            &census_histogram_map(&a),
            &census_histogram_map(&b),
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
        use super::CompileDiagnosticCensus::Observed;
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
            class: "T".to_string(),
            subject: "k".to_string(),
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
        use super::CompileDiagnosticCensus::Observed;
        let a = vec![pp_row("A", "x", true, 3), pp_row("B", "y", true, 2)];
        let b = vec![
            pp_row("A", "x", true, 4),
            pp_row("B", "y", true, 4),
            pp_row("C", "z", true, 1),
        ];
        let delta_eq = CensusPairRelation::CountDelta {
            selector: CensusSelector::AllBlocking,
            cmp: CensusDeltaCmp::Eq,
            k: -1,
            measure: CensusMeasure::Rows,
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
            selector: CensusSelector::AllBlocking,
            cmp: CensusDeltaCmp::AtLeast,
            k: 0,
            measure: CensusMeasure::Rows,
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

    #[test]
    fn the_complement_selector_counts_only_blocking_rows_outside_the_pinned_key() {
        // Discriminator for the NotLocated COMPLEMENT through the real comparator. A complement
        // selector that wrongly returned 0 always (an off-by-always-zero impl) must FAIL this test,
        // because here the population has two blocking rows OUTSIDE the pinned key.
        //   (EqOnFnMember, Broken,  blocking)  -> EXCLUDED (this IS the pinned key)
        //   (EqOnFnMember, Other,   blocking)  -> INCLUDED (blocking, subject != Broken)
        //   (OtherClass,   Broken,  blocking)  -> INCLUDED (blocking, class != EqOnFnMember)
        //   (OtherClass,   Other,   advisory)  -> EXCLUDED (not blocking)
        let row = |c: &str, s: &str, blk: bool, n: i64| -> (String, String, bool, i64) {
            (c.to_string(), s.to_string(), blk, n)
        };
        let rows = vec![
            row("EqualityOnFunctionMember", "Broken", true, 1),
            row("EqualityOnFunctionMember", "Other", true, 1),
            row("OtherClass", "Broken", true, 1),
            row("OtherClass", "Other", false, 1),
        ];
        // Located counts exactly the pinned key row.
        assert_eq!(
            census_count_sum(
                &CensusSelector::Located {
                    class: "EqualityOnFunctionMember".to_string(),
                    subject: "Broken".to_string(),
                    severity: Severity::Blocking,
                },
                &rows
            ),
            1
        );
        // NotLocated counts the two blocking rows OUTSIDE the key (not the key row, not the advisory).
        // An always-zero complement would report 0 here and this assert would fail.
        assert_eq!(
            census_count_sum(
                &CensusSelector::NotLocated {
                    class: "EqualityOnFunctionMember".to_string(),
                    subject: "Broken".to_string(),
                    severity: Severity::Blocking,
                },
                &rows
            ),
            2
        );
        // The complement is NOT the whole blocking set: it excludes the pinned key, so it is strictly
        // less than AllBlocking (3 blocking rows total).
        assert_ne!(
            census_count_sum(
                &CensusSelector::NotLocated {
                    class: "EqualityOnFunctionMember".to_string(),
                    subject: "Broken".to_string(),
                    severity: Severity::Blocking,
                },
                &rows
            ),
            census_count_sum(&CensusSelector::AllBlocking, &rows)
        );
    }

    #[test]
    fn the_filtered_selector_applies_the_class_and_subject_axes_independently() {
        // ONE population, four settings of the two axes. Every assert is a number, so dropping either
        // conjunct in the eval arm changes a sum and fails a line, rather than drifting silently.
        //   (EqualityOnFunctionMember, Broken, blocking)
        //   (EqualityOnFunctionMember, Other,  blocking)
        //   (OtherClass,               Broken, blocking)
        //   (OtherClass,               Other,  advisory)
        let row = |c: &str, t: &str, blk: bool, n: i64| -> (String, String, bool, i64) {
            (c.to_string(), t.to_string(), blk, n)
        };
        let rows = vec![
            row("EqualityOnFunctionMember", "Broken", true, 1),
            row("EqualityOnFunctionMember", "Other", true, 1),
            row("OtherClass", "Broken", true, 1),
            row("OtherClass", "Other", false, 1),
        ];
        let filtered = |cf: ClassFilter, sf: SubjectFilter, sev: Severity| -> i64 {
            census_count_sum(
                &CensusSelector::Filtered {
                    class_filter: cf,
                    subject_filter: sf,
                    severity: sev,
                },
                &rows,
            )
        };

        // SHAPE 1 -- Is(class) x IsNot(subject), the class-scoped complement. Only the wanted class,
        // only outside the key => 1. Drop the class conjunct and this reports 2 (the OtherClass@Other
        // row joins); drop the subject conjunct and it reports 2 as well.
        assert_eq!(
            filtered(
                ClassFilter::Is("EqualityOnFunctionMember".to_string()),
                SubjectFilter::IsNot("Broken".to_string()),
                Severity::Blocking,
            ),
            1
        );
        // And strictly less than the BROAD pair-complement, which also counts OtherClass@Broken.
        assert_eq!(
            census_count_sum(
                &CensusSelector::NotLocated {
                    class: "EqualityOnFunctionMember".to_string(),
                    subject: "Broken".to_string(),
                    severity: Severity::Blocking,
                },
                &rows
            ),
            2
        );

        // SHAPE 2 -- Any(class) x Is(subject): a SUBJECT-ONLY blocking wall, which no existing leaf
        // expresses. TWO DIFFERENT classes sit at `Broken`, so the sum is 2; `Located` at the same
        // subject could only ever report 1, and if the class conjunct were dropped from the eval arm
        // this line would be the one that stayed green while shape 1 went wrong -- the pair is the guard.
        assert_eq!(
            filtered(
                ClassFilter::Any,
                SubjectFilter::Is("Broken".to_string()),
                Severity::Blocking,
            ),
            2
        );
        assert_eq!(
            census_count_sum(
                &CensusSelector::Located {
                    class: "EqualityOnFunctionMember".to_string(),
                    subject: "Broken".to_string(),
                    severity: Severity::Blocking,
                },
                &rows
            ),
            1
        );

        // SHAPE 3 -- Is(class) x Any(subject): a class counted anywhere agrees with the existing
        // Classes leaf at both severities (blocking 1, either 2). Swap Is/IsNot on the subject axis and
        // this reports 3 instead of 1.
        assert_eq!(
            filtered(
                ClassFilter::Is("OtherClass".to_string()),
                SubjectFilter::Any,
                Severity::Blocking,
            ),
            1
        );
        assert_eq!(
            filtered(
                ClassFilter::Is("OtherClass".to_string()),
                SubjectFilter::Any,
                Severity::Either,
            ),
            2
        );

        // SHAPE 4 -- Contains on the subject axis: a phrase matched against the row's SUBJECT FIELD
        // only. Two different classes at `Broken` both join the phrase "Broken" (2), and narrowing the
        // class axis narrows the phrase count (1); a phrase no subject carries counts 0. Drop the
        // contains test in the eval arm (treat it as always-true) and the absent-phrase line reports
        // 3 instead of 0 -- the witness guard row flips the same way in the executed control.
        assert_eq!(
            filtered(
                ClassFilter::Any,
                SubjectFilter::Contains("Broken".to_string()),
                Severity::Blocking,
            ),
            2
        );
        assert_eq!(
            filtered(
                ClassFilter::Is("OtherClass".to_string()),
                SubjectFilter::Contains("Broken".to_string()),
                Severity::Blocking,
            ),
            1
        );
        assert_eq!(
            filtered(
                ClassFilter::Is("EqualityOnFunctionMember".to_string()),
                SubjectFilter::Contains("ther".to_string()),
                Severity::Blocking,
            ),
            1
        );
        assert_eq!(
            filtered(
                ClassFilter::Any,
                SubjectFilter::Contains("zz_absent_phrase".to_string()),
                Severity::Blocking,
            ),
            0
        );

        // BOTH axes open is the whole census at that severity: Any x Any == AllRows.
        assert_eq!(
            filtered(ClassFilter::Any, SubjectFilter::Any, Severity::Either),
            census_count_sum(&CensusSelector::AllRows, &rows)
        );
        assert_eq!(
            filtered(ClassFilter::Any, SubjectFilter::Any, Severity::Blocking),
            census_count_sum(&CensusSelector::AllBlocking, &rows)
        );

        // A wanted class that exists ONLY at the key contributes nothing to the complement: this is the
        // list-element-only census that must read 0, not 1.
        let only_at_key = vec![
            row("EqualityOnFunctionMember", "Broken", true, 3),
            row("OtherClass", "Other", true, 1),
        ];
        assert_eq!(
            census_count_sum(
                &CensusSelector::Filtered {
                    class_filter: ClassFilter::Is("EqualityOnFunctionMember".to_string()),
                    subject_filter: SubjectFilter::IsNot("Broken".to_string()),
                    severity: Severity::Blocking,
                },
                &only_at_key
            ),
            0
        );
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
    fn rows_and_occurrences_diverge_exactly_where_the_measures_differ() {
        let row = |c: &str, s: &str, blk: bool, n: i64| -> (String, String, bool, i64) {
            (c.to_string(), s.to_string(), blk, n)
        };
        // ONE row carrying TWO occurrences vs TWO rows carrying one each. On occurrences the two
        // fixtures are indistinguishable (2 == 2); on rows they are not (1 vs 2). This is exactly where
        // the seed route's `count(census_blocking_rows(..))` originals and its row-count sums parted
        // ways, so the axis must decide differently on the same selected population.
        let one_row_count_two = vec![row("Wall", "subject", true, 2)];
        let two_rows_count_one = vec![
            row("Wall", "subject", true, 1),
            row("Wall", "other", true, 1),
        ];
        let sel = CensusSelector::AllBlocking;
        assert_eq!(
            census_count(&sel, &one_row_count_two, CensusMeasure::Occurrences),
            2
        );
        assert_eq!(
            census_count(&sel, &two_rows_count_one, CensusMeasure::Occurrences),
            2
        );
        assert_eq!(
            census_count(&sel, &one_row_count_two, CensusMeasure::Rows),
            1
        );
        assert_eq!(
            census_count(&sel, &two_rows_count_one, CensusMeasure::Rows),
            2
        );
        // The measures agree where the corpus agreed before the axis: Eq 0 and AtLeast 1 see the same
        // population either way.
        let none = Vec::new();
        assert_eq!(census_count(&sel, &none, CensusMeasure::Occurrences), 0);
        assert_eq!(census_count(&sel, &none, CensusMeasure::Rows), 0);
        assert!(census_count_holds(
            census_count(&sel, &one_row_count_two, CensusMeasure::Rows),
            &CensusCmp::AtLeast,
            1
        ));
    }

    #[test]
    fn a_count_delta_holds_only_on_the_measured_selector_and_comparator() {
        let row = |c: &str, s: &str, blk: bool, n: i64| -> (String, String, bool, i64) {
            (c.to_string(), s.to_string(), blk, n)
        };
        let delta = |selector: CensusSelector, cmp: CensusDeltaCmp, k: i64| {
            CensusPairRelation::CountDelta {
                selector,
                cmp,
                k,
                measure: CensusMeasure::Occurrences,
            }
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

        // OPPOSITE SIGN -- the sharp isolation: the SELECTED population RISES (+1 at SoleConstructorViolation)
        // while TOTAL blocking FALLS (-1, because the two unrelated walls in the control are gone in red).
        // The SAME comparator (`AtLeast { 1 }`) is TRUE under the SCV selector and FALSE under AllBlocking,
        // so the selector is the only thing that can distinguish them -- a fixed-population delta cannot
        // produce two opposite signs from one pair.
        let opp_control = vec![
            row("SoleConstructorViolation", "f", true, 1),
            row("OtherWall", "g", true, 1),
            row("OtherWall", "h", true, 1),
        ];
        let opp_red = vec![row("SoleConstructorViolation", "f", true, 2)];
        assert!(census_pair_relation_holds(
            &opp_red,
            &opp_control,
            &delta(scv.clone(), CensusDeltaCmp::AtLeast, 1)
        ));
        assert!(!census_pair_relation_holds(
            &opp_red,
            &opp_control,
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
                predicate: CensusPredicate::ExactBlocking { rows: Vec::new() },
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
                predicate: CensusPredicate::ExactBlocking { rows: Vec::new() },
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
                relation: CensusPairRelation::BlockingHistogramsEqual,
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
                predicate: CensusPredicate::ExactBlocking { rows: Vec::new() },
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
                predicate: CensusPredicate::ExactBlocking { rows: Vec::new() },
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
                predicate: CensusPredicate::ExactBlocking { rows: Vec::new() },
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

    /// A CENSUS THAT COULD NOT BE TAKEN IS NEVER READ AS AN EMPTY CENSUS, not even by a predicate that
    /// SHARES a `NotRunnable` operand. This is the control the manager named: the acquire-once makes the
    /// same `NotRunnable` observation visible to every predicate over that operand, and each must refuse
    /// rather than answer "zero blocking" / "sum == 0" for a compile that never produced a histogram.
    #[test]
    fn a_not_runnable_observation_is_never_read_as_an_empty_census() {
        let not_runnable = super::CompileDiagnosticCensus::NotRunnable(
            "compile_dag_diagnostic_census: the compile panicked".to_string(),
        );
        let pin = CensusPredicate::ExactBlocking { rows: Vec::new() };
        let sum = CensusPredicate::Count {
            selector: CensusSelector::AllBlocking,
            cmp: CensusCmp::AtLeast,
            k: 0,
            measure: CensusMeasure::Occurrences,
        };
        // The two order-agnostic new predicates must obey the SAME gate: a compile that never produced
        // a histogram is the typed refusal, never a SelectorCountsEq read as `0 == 0` (Held) and never a
        // PrimaryBlockingClass read as "no blocking rows" (DidNotHold) -- both must REFUSE.
        let counts_eq = CensusPredicate::SelectorCountsEq {
            sel_a: CensusSelector::AllBlocking,
            cmp: CensusCmp::Eq,
            sel_b: CensusSelector::Classes {
                classes: vec!["MissingField".to_string()],
                severity: Severity::Blocking,
            },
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
        match run_projection_check(
            "m",
            "f",
            &ProjectionCompare::Contains("x".to_string()),
            &refused_obs(),
        ) {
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
            "m",
            "missing_fn",
            &ProjectionCompare::Contains("x".to_string()),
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
            run_module_count_check(&CensusCmp::Eq, 3, &obs(3)),
            CheckVerdict::Held { .. }
        ));
        // A DROPPED MODULE: 2 compiled, expected 3 -> DID-NOT-HOLD (the compile answered; it dropped one).
        match run_module_count_check(&CensusCmp::Eq, 3, &obs(2)) {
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
            run_module_count_check(&CensusCmp::AtLeast, 1, &obs(2)),
            CheckVerdict::Held { .. }
        ));
        // A compile that could not run is the typed refusal, never a zero count read as did-not-hold.
        let could_not_run = Observation {
            census: super::CompileDiagnosticCensus::NotRunnable("the compile panicked".to_string()),
            emission: None,
        };
        match run_module_count_check(&CensusCmp::Eq, 3, &could_not_run) {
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
