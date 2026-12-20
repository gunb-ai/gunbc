// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 97 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::disallowed_macros,  // 75
    clippy::needless_borrow,  // 7
    clippy::needless_return,  // 1
    clippy::nonminimal_bool,  // 1
    clippy::type_complexity,  // 1
)]
// cli_run.rs is this module's PARENT, and an `#![allow]` there reaches every module
// under it -- the same cascade this commit removed at the crate root, one level down.
// These are the names its roster carries that this module does not trip, restored to
// warn so `-D warnings` still judges them here. A name moves from this list to the
// allow list above only with a counted site, never silently.
#![warn(
    unused_imports,
    clippy::assertions_on_constants,
    clippy::clone_on_copy,
    clippy::cloned_ref_to_slice_refs,
    clippy::collapsible_str_replace,
    clippy::doc_lazy_continuation,
    clippy::empty_line_after_doc_comments,
    clippy::enum_variant_names,
    clippy::iter_kv_map,
    clippy::manual_is_multiple_of,
    clippy::manual_strip,
    clippy::map_identity,
    clippy::missing_const_for_thread_local,
    clippy::needless_lifetimes,
    clippy::only_used_in_recursion,
    clippy::ptr_arg,
    clippy::redundant_closure,
    clippy::single_char_add_str,
    clippy::too_many_arguments,
    clippy::unnecessary_to_owned,
    clippy::unneeded_struct_pattern,
    clippy::useless_vec,
    unused_mut
)]

use super::*;
use std::rc::Rc;

use crate::v1_compiler_compile;
/// The two grounds on which the floor removes an enrolled identity from a roster BEFORE the
/// fold. The authority is `v1.compiler.expected_red_roster_join`; this alias only shortens the
/// path at the suppression site, which is the one place both grounds are decided.
use crate::v1_interpreter;
use crate::v1_interpreter::str_value;

/// Why the discovery authority's per-file fold produced no roster. Three causes, three repairs: a
/// source's test-marked declarations could not be READ (it does not parse, so which of its
/// declarations are tests is undeterminable), the authority could not be EVALUATED (a frame or
/// interpreter defect, located at the source when one was being folded), or it evaluated and
/// REFUSED the corpus (a placement or live_tree_disposition violation, carried as the producer's
/// own reason).
pub(crate) enum FloorDiscoveryFoldRefusal {
    Unparseable {
        source: String,
        cause: String,
    },
    Unevaluable {
        source: Option<String>,
        function: &'static str,
        error: String,
    },
    Refused {
        reason: String,
    },
}

impl FloorDiscoveryFoldRefusal {
    pub(crate) fn rendered(&self) -> String {
        match self {
            FloorDiscoveryFoldRefusal::Unparseable { source, cause } => {
                format!("cause=FloorDiscoveryTestMarkersUnreadable source={source} — {cause}")
            }
            FloorDiscoveryFoldRefusal::Unevaluable {
                source: Some(source),
                function,
                error,
            } => format!(
                "cause=FloorDiscoveryAuthorityUnevaluable source={source} — {function}: {error}"
            ),
            FloorDiscoveryFoldRefusal::Unevaluable {
                source: None,
                function,
                error,
            } => format!("cause=FloorDiscoveryAuthorityUnevaluable — {function}: {error}"),
            FloorDiscoveryFoldRefusal::Refused { reason } => {
                format!("cause=FloorDiscoveryRefused — {reason}")
            }
        }
    }
}

const DISCOVER_SOURCE: &str =
    "v2.workflow.floor_discovery_source_authority.discover_floor_rows_for_source";
const FINALIZE_DISCOVERY: &str =
    "v2.workflow.floor_discovery_source_authority.floor_discovery_finalize_source_outcomes";
pub(super) const FLOOR_DISCOVERY_FUNCTIONS: [&str; 2] = [DISCOVER_SOURCE, FINALIZE_DISCOVERY];

/// THE FLOOR'S DISCOVERY, AS ONE FOLD OVER WHATEVER SOURCES THE CALLER HOLDS.
///
/// `v2.workflow.floor_discovery_source_authority` `discover_floor_rows_for_source` per source, then
/// `floor_discovery_finalize_source_outcomes` over the outcomes -- the one authority for which
/// `test` declarations a source enrolls. The required floor folds it over its full inventory;
/// `gunbc test`'s claim route folds it over the modules its operand names. Same authority, same
/// calls, narrower subject: the subject narrows, the decision does not move (review 44641's rule).
/// `frame` must have that module in scope by its qualified name.
///
/// THE MARKER FACT IS SUPPLIED, NOT SCANNED FOR. The authority neither parses nor resolves the
/// files it enumerates, so each source's `marked` argument is the names of the declarations
/// carrying the authored `test` marker. The claim route shares its parse with entry resolution.
pub(crate) fn floor_discovery_rows_over_sources<'a>(
    frame: &v1_interpreter::InterpContext,
    acquisition: &DemandAcquisition,
    sources: impl IntoIterator<Item = &'a Rc<v1_compiler_compile::SourceFile>>,
) -> Result<Vec<DiscoveryRow>, FloorDiscoveryFoldRefusal> {
    let mut outcomes: Vec<v1_interpreter::Value> = Vec::new();
    for source in sources {
        let repo_path = source.path.replace('\\', "/");
        let marked = acquisition
            .marked_decls(source, &repo_path)
            .map_err(|cause| FloorDiscoveryFoldRefusal::Unparseable {
                source: repo_path.clone(),
                cause,
            })?;
        let args = [
            (Some("repo_path".to_string()), str_value(repo_path.clone())),
            (
                Some("marked".to_string()),
                list_value_from_vec(
                    marked
                        .into_iter()
                        .map(|decl| str_value(decl.name))
                        .collect(),
                ),
            ),
            (
                Some("content".to_string()),
                str_value(source.content.clone()),
            ),
        ];
        let outcome =
            v1_interpreter::evaluate_entry(frame, DISCOVER_SOURCE, &args).map_err(|e| {
                FloorDiscoveryFoldRefusal::Unevaluable {
                    source: Some(repo_path),
                    function: "discover_floor_rows_for_source",
                    error: e.to_string(),
                }
            })?;
        outcomes.push(outcome);
    }
    let finalized = v1_interpreter::evaluate_entry(
        frame,
        FINALIZE_DISCOVERY,
        &[(Some("outcomes".to_string()), list_value_from_vec(outcomes))],
    )
    .map_err(|e| FloorDiscoveryFoldRefusal::Unevaluable {
        source: None,
        function: "floor_discovery_finalize_source_outcomes",
        error: e.to_string(),
    })?;
    parse_floor_discovery_producer_result(frame, &finalized)
        .map_err(|reason| FloorDiscoveryFoldRefusal::Refused { reason })
}

fn floor_diff_context() -> Result<v1_interpreter::InterpContext, String> {
    let entry = "src/v2/workflow/floor_diff_observe.dag";
    let (graph, indices) = resolve_required_lane_graph(&default_source_roots(), entry)
        .map_err(|e| format!("floor_diff_observe resolve: {e}"))?;
    Ok(make_eval_context(
        &graph,
        indices,
        v1_interpreter::ExecutionMode::Wet,
    ))
}

/// Read the base, head and relation from the authored comparison-window observer.
pub(crate) fn floor_diff_comparison_readout() -> Result<FreezeBaselineComparison, String> {
    use v1_interpreter::Value;
    let ctx = floor_diff_context()?;
    let result =
        v1_interpreter::evaluate_entry(&ctx, "floor_observe_diff_comparison_readout_for_ci", &[])
            .map_err(|e| format!("floor_observe_diff_comparison_readout_for_ci: {e}"))?;
    let str_field = |fields: &_, name: &str| -> Result<String, String> {
        match ctx.field(fields, name) {
            Some(Value::Str(s)) => Ok(s.to_string()),
            _ => Err(format!("comparison readout missing `{name}`")),
        }
    };
    // The baseline KIND is a closed coproduct in `gunbc.diff_baseline`, so an unrecognized arm is an
    // unmodeled state rather than a formatting question: it refuses instead of rendering a guess.
    let kind_name = |fields: &_| -> Result<String, String> {
        match ctx.field(fields, "kind") {
            Some(Value::Variant { variant_name, .. }) => {
                for name in [
                    "MergeTargetBaseline",
                    "ExactReplayBaseline",
                    "PushBeforeBaseline",
                    "PushParentBaseline",
                    "MergeGroupBaseBaseline",
                    "OperatorOverrideBaseline",
                ] {
                    if ctx.sym_eq(*variant_name, name) {
                        return Ok(name.to_string());
                    }
                }
                Err("comparison readout carries an unmodeled DiffBaselineKind arm".to_string())
            }
            _ => Err("comparison readout missing `kind`".to_string()),
        }
    };
    match &result {
        Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "DirectComparison") => {
            Ok(FreezeBaselineComparison::Direct {
                base: str_field(fields, "base")?,
                head: str_field(fields, "head")?,
                kind: kind_name(fields)?,
            })
        }
        Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "MergeBaseComparison") => {
            Ok(FreezeBaselineComparison::MergeBase {
                base: str_field(fields, "base")?,
                head: str_field(fields, "head")?,
                kind: kind_name(fields)?,
            })
        }
        Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "ComparisonReadoutRefused") => {
            match ctx.field(fields, "reason") {
                Some(Value::Str(r)) => Err(r.to_string()),
                _ => Err("comparison readout refused (no reason)".to_string()),
            }
        }
        other => Err(format!(
            "floor_observe_diff_comparison_readout_for_ci returned `{}`, expected \
             FloorDiffComparisonReadout",
            ctx.format_value(other)
        )),
    }
}

#[cfg(test)]
pub(crate) fn floor_diff_baseline_readout() -> Result<(String, String), String> {
    use v1_interpreter::Value;
    let ctx = floor_diff_context()?;
    let result =
        v1_interpreter::evaluate_entry(&ctx, "floor_observe_diff_baseline_readout_for_ci", &[])
            .map_err(|e| format!("floor_observe_diff_baseline_readout_for_ci: {e}"))?;
    match &result {
        Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "BaselineReadout") => {
            let base = match ctx.field(fields, "ref") {
                Some(Value::Str(s)) => s.to_string(),
                _ => return Err("BaselineReadout missing `ref`".to_string()),
            };
            let event = match ctx.field(fields, "event_name") {
                Some(Value::Str(s)) => s.to_string(),
                _ => return Err("BaselineReadout missing `event_name`".to_string()),
            };
            Ok((base, event))
        }
        Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "BaselineReadoutRefused") => match ctx.field(fields, "reason")
        {
            Some(Value::Str(r)) => Err(r.to_string()),
            _ => Err("baseline readout refused (no reason)".to_string()),
        },
        other => Err(format!(
            "floor_observe_diff_baseline_readout_for_ci returned `{}`, expected FloorDiffBaselineReadout",
            ctx.format_value(other)
        )),
    }
}

/// Enable detailed floor selection and binding diagnostics.
pub(crate) fn floor_verbose() -> bool {
    std::env::var("GUNBC_FLOOR_VERBOSE")
        .map(|v| v == "1" || v == "true")
        .unwrap_or(false)
}

/// Wall-clock stamp `HH:MM:SS.mmm` (UTC) prefixed on the live floor lines so the stream reads as
/// a timeline and correlates with CI's wall-clock log — dependency-free (no chrono): seconds
/// since the epoch reduced to a 24h clock, plus millis.
pub(crate) fn floor_ts() -> String {
    use std::time::{SystemTime, UNIX_EPOCH};
    let now = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default();
    let secs = now.as_secs();
    let millis = now.subsec_millis();
    let h = (secs / 3600) % 24;
    let m = (secs / 60) % 60;
    let s = secs % 60;
    format!("{h:02}:{m:02}:{s:02}.{millis:03}")
}

pub fn floor_prepared_subject_exclusions() -> Vec<String> {
    vec![
        // MUST-NOT-RESOLVE PROBES. Every module under dag/test/probe/ declares in its header that
        // it must not resolve: each is a designed refusal, consumed BY CLASS AND SUBJECT through
        // `gunbc.compile_diagnostic_census` `census_of(source: probe_source(name))` -- the source
        // text handed to the compiler by a fixture (gunbc.design_argument::guarantee_ladder), never a module in a closure.
        // They stayed out of the prepared subject before gunbc#11256 only by accident: no
        // importer, no gate prefix. The touched-entry seed (`module_seeds_from_touched_entry_files`)
        // seeds the authored module of every edited non-data, non-test-fn declaration, so a PR
        // that edits a probe (gunbc#11343 at 76923b733, run 34874099243:
        // `[floor-phase] phase=touched-entry-compile-subject seeds=6 modules=[...,
        // "test.probe.bare_string_from_boundary_probe"]` while
        // `phase=interface-changed-consumers ... consumers_added=0`) pulled its designed refusal
        // into Strict preparation as a blocker. This row is applied AFTER the seed walk, so the
        // seed still prints (as `TouchedEntryExcludedFromPreparation`, a typed row rather than a
        // vanished seed), and `ExclusionOrphansImporter` refuses the day anything imports one.
        "test/probe/".to_string(),
        // THE FLEET HEALTH FORBIDDEN PROGRAM. test.fixture.health_read_only.mutation_probe is the
        // program the no-mutation witness derives its findings from, consumed PARSE-ONLY: its
        // callees are undeclared spellings by design, so it must never resolve. Nothing imports it,
        // so it stayed out of preparation by that accident alone until gunbc#12761's widened
        // subject prepared it and it refused. Its designed refusal is asserted by class and subject
        // in test.claim.fleet.health_read_only_fixture_refusal_witness.
        "test/fixture/health_read_only/".to_string(),
        "test/manual/ownership_movable.dag".to_string(),
        // WET RECEIPT, AND IT HAS NO CI CONSUMER TODAY — stated plainly rather than dressed up
        // as an enrollment. case4_expansion_carrier_splices dispatches a real jq through
        // jq.Process.RunWithStdin, which carries no mock_response, so the hermetic floor refuses
        // it and one refusing member fails the run. Mocking is not the repair: the witness exists
        // to prove that a REAL jq exits 0 only on two argv words rather than one concatenated
        // one, and a mocked dispatch passes it without any process running.
        //
        // The first attempt at this fix added rows to gunbc.ci.ci_layer_roots
        // (witness_exclusion_frontier + bin_witness_wet_entries) and asserted they would take
        // effect. They did not: run_required_floor consults THIS list and nothing else, the CI
        // receipt was an unchanged modules_excluded=2, and the wet batches those rosters feed
        // were deleted with the old floor. Adding a row to a roster with no live consumer is
        // specification-without-execution, so both rows were reverted rather than left standing.
        //
        // What this exclusion buys is a green floor; what it does NOT buy is coverage. The claim
        // sits at UNEXECUTED-IN-CI with a local recipe recorded in the design note (§15), and
        // re-enrolls when a wet lane exists again — which required_floor.dag deliberately defers
        // until it can be "asked against a live consumer".
        "test/manual/process_argv_expansion_receipt.dag".to_string(),
        // Wet receipt for command_runner's transport-agnostic run site (the LocalExec/SshExec
        // match collapsed onto command_over_transport). Excluded for the same reason as the line
        // above and not a new class: hermetic evaluation replays an operation's declared
        // mock_response and never constructs an argv, so "the words reached the process unsplit"
        // is not observable hermetically. Enrolling it would assert the mock rather than the
        // behaviour -- specification without execution.
        "test/manual/command_runner_local_argv_receipt.dag".to_string(),
        // A ROW HERE MAY NOT NAME A MODULE ANYTHING IMPORTS. An exclusion is not "skip this
        // witness": prepare_repository_closure drops the path from the prepared graph, so an
        // importer cannot resolve and the whole subject refuses. That constraint is enforced --
        // `assemble_prepared_subject_closure` refuses with cause=ExclusionOrphansImporter, naming
        // the row beside each importer -- rather than asked for here.
        //
        // A row may also not be the way a CHANGED witness gets out of running. The floor admits a
        // changed witness regardless of any exclusion (cause=ChangedWitnessOutsidePreparedSubject),
        // which is what stops this list being an escape hatch a witness can opt into on the commit
        // that introduces it. A corpus-priced assertion therefore is not authored as a witness at
        // all; v2.lens.complexity_accumulator_copy.corpus_census was the worked example (it was
        // retired on 2026-11-10 with the census machinery).
    ]
}

// THE CONSTRUCTOR A DECODE ACTUALLY OBSERVED, for refusals whose cause is a shape mismatch.
//
// A decode arm that reports only "not the expected shape" identifies its seam and nothing else:
// an absent field, a variant, a record and a scalar all render the same, and they have different
// remedies. This names the constructor and, where the constructor is a container, its arity --
// enough to discriminate "the field is missing" from "the field holds an empty list" from "the
// producer answered a variant" without dumping a value whose size is the reason the run is slow.
//
// It deliberately does NOT recurse or print contents. A shape reporter that renders values
// becomes a second serializer, and on this path the values in question are the ones large enough
// to have made the phase expensive in the first place.
pub(crate) fn floor_value_shape(v: Option<&v1_interpreter::Value>) -> String {
    match v {
        None => "<field absent>".to_string(),
        Some(v1_interpreter::Value::List(xs)) => format!("List(len={})", xs.len()),
        Some(v1_interpreter::Value::Record { fields, .. }) => {
            format!("Record(fields={})", fields.len())
        }
        Some(v1_interpreter::Value::Variant { variant_name, .. }) => {
            format!("Variant({variant_name:?})")
        }
        Some(other) => floor_value_constructor(other).to_string(),
    }
}

pub(crate) fn floor_value_constructor(v: &v1_interpreter::Value) -> &'static str {
    match v {
        v1_interpreter::Value::Int(_) => "Int",
        v1_interpreter::Value::Str(_) => "Str",
        v1_interpreter::Value::Bool(_) => "Bool",
        v1_interpreter::Value::Null => "Null",
        _ => "<other constructor>",
    }
}
