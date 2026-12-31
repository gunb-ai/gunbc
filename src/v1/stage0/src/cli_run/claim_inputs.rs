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

pub fn floor_prepared_subject_exclusions() -> Result<Vec<String>, String> {
    /// THE FLOOR'S PREPARED-SUBJECT EXCLUSIONS, READ FROM THEIR ONE AUTHORITY: `gunbc.ci.ci_layer_roots`
    /// `floor_prepared_subject_exclusion_frontier`, through `floor_prepared_subject_exclusion_patterns`.
    /// The hand list that stood here is gone and nothing stands beside it. A roster that cannot be
    /// read is a REFUSAL rather than an empty exclusion set: an empty set would prepare the subject
    /// with the designed must-not-resolve probes and the offline manual receipts in it, which is the
    /// failure each row exists to prevent. The list shrinks only by rows deleting in the authority.
    /// The projection itself performs no host effect.
    const ENTRY: &str = "dag/gunbc/ci/ci_layer_roots.dag";
    const FUNCTION: &str = "floor_prepared_subject_exclusion_patterns";
    let (_graph, ctx, _subject) = load_entry_for_functions(
        &EntrySession::per_entry(&default_source_roots()),
        ProgramEntry::Path(ENTRY),
        &[FUNCTION],
        v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    )
    .map_err(|e| format!("cause=FloorPreparedSubjectExclusionsUnevaluable entry={ENTRY} — {e}"))?;
    let roster = v1_interpreter::evaluate_entry(&ctx, FUNCTION, &[]).map_err(|e| {
        format!("cause=FloorPreparedSubjectExclusionsUnevaluable function={FUNCTION} — {e}")
    })?;
    v1_interpreter::expect_str_list(Some(&roster), "floor_prepared_subject_exclusion_patterns")
        .map_err(|e| format!("cause=FloorPreparedSubjectExclusionsMalformed — {e}"))
}
