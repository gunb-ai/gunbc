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

#[cfg(test)]
fn floor_diff_context() -> Result<v1_interpreter::InterpContext, String> {
    let roots = default_source_roots();
    let entry = "src/v2/workflow/floor_diff_observe.dag";
    let (_graph, ctx, _subject) = load_entry_for_functions(
        &EntrySession::per_entry(&roots),
        ProgramEntry::Path(entry),
        &[
            "floor_observe_diff_comparison_readout_for_ci",
            "floor_observe_diff_baseline_readout_for_ci",
        ],
        v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    )
    .map_err(|e| format!("floor_diff_observe resolve: {e}"))?;
    Ok(ctx)
}

#[cfg(test)]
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

#[cfg(test)]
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

/// THE FLOOR'S PREPARED-SUBJECT EXCLUSIONS, READ FROM THEIR ONE AUTHORITY: `gunbc.ci.ci_layer_roots`
/// `floor_prepared_subject_exclusion_frontier`, through `floor_prepared_subject_exclusion_patterns`.
/// The hand list that stood here is gone and nothing stands beside it. A roster that cannot be
/// read is a REFUSAL rather than an empty exclusion set: an empty set would prepare the subject
/// with the designed must-not-resolve probes and the offline manual receipts in it, which is the
/// failure each row exists to prevent. The list shrinks only by rows deleting in the authority.
pub fn floor_prepared_subject_exclusions() -> Result<Vec<String>, String> {
    floor_prepared_subject_exclusions_at(ROSTER_ENTRY, ROSTER_FUNCTION)
}

const ROSTER_ENTRY: &str = "dag/gunbc/ci/ci_layer_roots.dag";
const ROSTER_FUNCTION: &str = "floor_prepared_subject_exclusion_patterns";

/// The read behind the route: resolve the authority's entry, evaluate its roster fold, and decode
/// the rows' `pattern` fields with the emitted `v1_interpreter::expect_str_list`. The route above
/// is the only production caller and passes the authority's own entry and fold; the tests in this
/// file pass something that cannot answer, which is how the refusal arms are kept honest without
/// assembling a five-thousand-module subject to read one list. `ExecutionMode::Wet` is the mode
/// every host read of a `.dag` authority here uses, including `floor_diff_context` in this file;
/// this read performs no host effect.
fn floor_prepared_subject_exclusions_at(
    entry: &str,
    function: &str,
) -> Result<Vec<String>, String> {
    let (_graph, ctx, _subject) = load_entry_for_functions(
        &EntrySession::per_entry(&default_source_roots()),
        ProgramEntry::Path(entry),
        &[function],
        v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    )
    .map_err(|e| format!("cause=FloorPreparedSubjectExclusionsUnevaluable entry={entry} — {e}"))?;
    let roster = v1_interpreter::evaluate_entry(&ctx, function, &[]).map_err(|e| {
        format!("cause=FloorPreparedSubjectExclusionsUnevaluable function={function} — {e}")
    })?;
    v1_interpreter::expect_str_list(Some(&roster), function)
        .map_err(|e| format!("cause=FloorPreparedSubjectExclusionsMalformed — {e}"))
}

#[cfg(test)]
mod prepared_subject_exclusion_roster_tests {
    // THE CONTRACT the floor's subject assembly rests on: the exclusions come from
    // `gunbc.ci.ci_layer_roots` `floor_prepared_subject_exclusion_frontier` and NOTHING ELSE, and
    // every way that read can fail ends in a refusal carrying the arm that failed -- never in the
    // empty list that would silently prepare the excluded subjects. What the roster CONTAINS is
    // claimed in `.dag` (`dag/test/claim/floor/prepared_subject_exclusion_roster_witness.dag`), so
    // nothing here restates a pattern, a count or a reason: these three runs pin the two refusal
    // arms and the one arm that must not refuse.

    use super::*;

    #[test]
    fn the_authority_answers_so_the_floor_has_a_subject_to_assemble() {
        let roster = floor_prepared_subject_exclusions()
            .expect("the roster authority must answer, or the floor has no subject at all");
        assert!(
            !roster.is_empty(),
            "an empty exclusion set would prepare the designed-must-not-resolve probes into the floor's subject"
        );
    }

    #[test]
    fn a_roster_that_cannot_be_resolved_refuses_instead_of_preparing_a_subject() {
        let refusal = floor_prepared_subject_exclusions_at(
            "dag/gunbc/ci/ci_layer_roots_roster_absent_for_control.dag",
            ROSTER_FUNCTION,
        )
        .expect_err("a roster that cannot be resolved must refuse, not answer with no exclusions");
        assert!(
            refusal.contains("cause=FloorPreparedSubjectExclusionsUnevaluable"),
            "the refusal must name the arm that failed, got: {refusal}"
        );
    }

    #[test]
    fn a_roster_that_is_not_a_list_of_patterns_refuses_as_malformed() {
        let refusal = floor_prepared_subject_exclusions_at(
            ROSTER_ENTRY,
            "floor_prepared_subject_exclusion_row_count",
        )
        .expect_err("a fold answering with a non-list is a malformed roster, not an empty one");
        assert!(
            refusal.contains("cause=FloorPreparedSubjectExclusionsMalformed"),
            "the decode arm must say so, got: {refusal}"
        );
    }
}
