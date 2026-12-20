// THE HOST REALIZATION OF `gunbc test <target-pattern>`, AND IT IS A HAND MIRROR OF A `.dag`
// AUTHORITY.
//
// The model is `gunbc.target_invocation` (operand admission, generic exact-label route,
// termination vocabulary), `gunbc.instrument_targets` (live target and binding rows, the
// differential's classifier and rendering), `extdeps.bazel.label` (the label grammar mirrored
// here) and `extdeps.bazel.target_pattern` (the pattern grammar mirrored here). The SET forms
// (`//pkg:all`, `//pkg:*`, `//pkg/...`) execute only inside a route's universe: the native test
// route (`//v2/...`) or the claim route (`//test/claim/...`, the discovered witness claims,
// evaluated by the floor's own discovery authority and claim evaluation). A set form outside both
// is refused with status 2 (`test_operand_set_form_refusal_rendered`, mirroring
// `gunbc.target_invocation`) and is never widened into another route. None of the
// modeled modules is in the v1 seed's emitted closure — `src/gunbc_cli_dispatch_surface.rs` is
// the only `gunbc.*` mirror the emitter produces — so this file is hand-written beside the
// carrier, as `required_regen_host.rs` mirrors `v2.workflow.required_regen`. The seam is
// therefore MITIGATABLE, not structurally guaranteed: the two can drift until the seam is
// emitted rather than authored. The obligation is enrolled in
// `gunbc.target_invocation_seed_growth`.
//
// WHAT IS AND IS NOT GENERIC HERE. One route: argv operand -> admit pattern -> the operand's
// CONTAINMENT in a route's universe decides the executor. Inside the native one, the native test
// route adjudicates that pattern through the emitted compiler; inside the claim one, the claim
// route evaluates the discovered claims the pattern selects. Outside both, a single target builds
// the registry, exact lookup, invoke the bound producer, render its native standing; a set form
// has no executor and is refused with status 2. No per-instrument arm on that route, and none
// may be added; a second instrument is a row in `instrument_registry` plus one `Producer` arm in
// `run_producer` — the peripheral realization dispatch gunbc.design_argument::single_authority keeps out of the
// interface. Deliberately NOT here: any consultation of `//:required` aggregate policy or the
// Blaze status export — both refuse instrument producers by design — and any re-implementation
// of witness selection, which is `gunbc.compute.test_selection`'s to own.

use crate::cli_run;
use crate::instrument_registry_generated::{
    claim_route_universe, emitted_crate_workspace_source_roots,
    heads_reading_differential_source_roots, self_host_source_roots, v2_native_cli_source_roots,
    ClaimRouteVerdict, TargetProducer, CLAIM_ROUTE_EVAL_STEP_BUDGET_KEY,
    CLAIM_ROUTE_EVAL_STEP_STANDING_KEY, CLAIM_ROUTE_EVAL_STEP_STANDING_WORD_ADMITS,
    CLAIM_ROUTE_EVAL_STEP_STANDING_WORD_BLOCKS, CLAIM_ROUTE_EVAL_STEP_STANDING_WORD_UNJUDGED,
    CLAIM_ROUTE_OUTCOME_KIND_OPERAND_SELECTED_NOTHING, CLAIM_ROUTE_VERDICT_WORD_DID_NOT_HOLD,
    CLAIM_ROUTE_VERDICT_WORD_HELD, CLAIM_ROUTE_VERDICT_WORD_UNOBSERVED,
};

/// The label subset `extdeps.bazel.label` admits, and its refusal vocabulary, mirrored.
/// Every family that authority excludes is excluded here with the SAME named cause, because the
/// remedies differ: a pattern means "name one target", a relative label "make it absolute". Main
/// repository only, so no field can name another repository.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LabelRefusal {
    RepositoryQualifiedLabel(String),
    MissingRepositoryRootPrefix(String),
    MultipleColonSeparators(String),
    EmptyTargetName(String),
    EmptyPackageSegment(String),
    DotSegment(String),
    TargetPattern(String),
    TargetNameContainsSlash(String),
}

/// A label in the main repository: a package (the root package is its own state, the empty
/// segment list) and a target name.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Label {
    pub package_segments: Vec<String>,
    pub target: String,
}

/// The structural inverse of `parse_label`, always the explicit colon form. This is the registry
/// key, DERIVED on every call rather than stored, so a target cannot acquire a second identity.
pub fn render_label(l: &Label) -> String {
    format!("//{}:{}", l.package_segments.join("/"), l.target)
}

fn is_pattern_target_name(s: &str) -> bool {
    matches!(s, "all" | "*" | "..." | "all-targets")
}

fn parse_target_name(text: &str) -> Result<String, LabelRefusal> {
    if text.is_empty() {
        Err(LabelRefusal::EmptyTargetName(text.to_string()))
    } else if is_pattern_target_name(text) {
        Err(LabelRefusal::TargetPattern(text.to_string()))
    } else if text.contains('/') {
        Err(LabelRefusal::TargetNameContainsSlash(text.to_string()))
    } else {
        Ok(text.to_string())
    }
}

fn parse_package_segments(package_text: &str) -> Result<Vec<String>, LabelRefusal> {
    let raw: Vec<String> = package_text.split('/').map(|s| s.to_string()).collect();
    // Leading `/`, trailing `/` and embedded `//` all yield an empty segment: one arm, three
    // malformed shapes.
    if raw.iter().any(|s| s.is_empty()) {
        return Err(LabelRefusal::EmptyPackageSegment(package_text.to_string()));
    }
    if let Some(dotted) = raw.iter().find(|s| s.as_str() == "." || s.as_str() == "..") {
        return Err(LabelRefusal::DotSegment(dotted.clone()));
    }
    if let Some(patterned) = raw.iter().find(|s| s.as_str() == "...") {
        return Err(LabelRefusal::TargetPattern(patterned.clone()));
    }
    Ok(raw)
}

/// `//my/app/lib` IS `//my/app/lib:lib`: the shorthand is folded at parse time.
pub fn parse_label(text: &str) -> Result<Label, LabelRefusal> {
    if text.starts_with('@') {
        return Err(LabelRefusal::RepositoryQualifiedLabel(text.to_string()));
    }
    let Some(body) = text.strip_prefix("//") else {
        return Err(LabelRefusal::MissingRepositoryRootPrefix(text.to_string()));
    };
    let parts: Vec<&str> = body.split(':').collect();
    if parts.len() > 2 {
        return Err(LabelRefusal::MultipleColonSeparators(text.to_string()));
    }
    let package_text = parts.first().copied().unwrap_or("");
    if package_text.is_empty() {
        let target_text = if parts.len() == 2 { parts[1] } else { "" };
        return Ok(Label {
            package_segments: Vec::new(),
            target: parse_target_name(target_text)?,
        });
    }
    let segments = parse_package_segments(package_text)?;
    let target_text = if parts.len() == 2 {
        parts[1].to_string()
    } else {
        segments.last().cloned().unwrap_or_default()
    };
    Ok(Label {
        package_segments: segments,
        target: parse_target_name(&target_text)?,
    })
}

/// `extdeps.bazel.target_pattern` `TargetPattern`, mirrored: a pattern denotes a SET, a label one
/// target. The single-target arm delegates to the label grammar above so a target name is spelled
/// and refused in exactly one place on this side of the seam as well.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetPattern {
    SingleTarget(Label),
    PackageTargets(Vec<String>),
    SubtreeTargets(Vec<String>),
}

/// `extdeps.bazel.target_pattern` `TargetPatternRefusal`, mirrored arm for arm: the remedies
/// differ (make it absolute; fix the package the label grammar refuses; fix the single target the
/// label grammar refuses; `:all-targets` has no meaning over a corpus of test modules), so the
/// causes are not collapsible into one malformed-operand bit.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TargetPatternRefusal {
    PatternNotAbsolute(String),
    PatternPackageRefused(LabelRefusal),
    PatternLabelRefused(LabelRefusal),
    PatternAllTargetsUnsupported(String),
}

/// `target_pattern_refusal_text`, mirrored.
/// Mirrors `extdeps.bazel.label` `label_refusal_text`: each refusal renders its located cause.
fn label_refusal_text(cause: &LabelRefusal) -> String {
    match cause {
        LabelRefusal::RepositoryQualifiedLabel(t) => {
            format!("repository-qualified labels are outside the admitted subset: {t}")
        }
        LabelRefusal::MissingRepositoryRootPrefix(t) => {
            format!("label is not absolute (expected a leading `//`): {t}")
        }
        LabelRefusal::MultipleColonSeparators(t) => {
            format!("label carries more than one `:` separator: {t}")
        }
        LabelRefusal::EmptyTargetName(t) => format!("label names no target: {t}"),
        LabelRefusal::EmptyPackageSegment(t) => {
            format!("label carries an empty package segment: {t}")
        }
        LabelRefusal::DotSegment(s) => format!("label carries a dot package segment: {s}"),
        LabelRefusal::TargetPattern(p) => {
            format!("`{p}` is a target PATTERN where a single target was expected")
        }
        LabelRefusal::TargetNameContainsSlash(n) => {
            format!("target name contains `/`, which this subset does not admit: {n}")
        }
    }
}

fn target_pattern_refusal_text(cause: &TargetPatternRefusal) -> String {
    match cause {
        TargetPatternRefusal::PatternNotAbsolute(t) => {
            format!("target pattern is not absolute (must start with //): {t}")
        }
        TargetPatternRefusal::PatternPackageRefused(c) => format!(
            "target pattern names a package the label grammar refuses: {}",
            label_refusal_text(c)
        ),
        TargetPatternRefusal::PatternLabelRefused(c) => format!(
            "target pattern names a single target the label grammar refuses: {}",
            label_refusal_text(c)
        ),
        TargetPatternRefusal::PatternAllTargetsUnsupported(t) => {
            format!(":all-targets has no meaning over a corpus of test modules: {t}")
        }
    }
}

fn parse_pattern_package(package_text: &str) -> Result<Vec<String>, TargetPatternRefusal> {
    if package_text.is_empty() {
        Ok(Vec::new())
    } else {
        parse_package_segments(package_text).map_err(TargetPatternRefusal::PatternPackageRefused)
    }
}

/// `parse_target_pattern`, mirrored. The branch order is the authority's: absolute prefix, the
/// `:all-targets` exclusion, the subtree suffixes, the package-wide suffixes, and only then the
/// single-target delegation — a different order would admit or refuse different texts.
pub fn parse_target_pattern(text: &str) -> Result<TargetPattern, TargetPatternRefusal> {
    if !text.starts_with("//") {
        return Err(TargetPatternRefusal::PatternNotAbsolute(text.to_string()));
    }
    if text.ends_with(":all-targets") {
        return Err(TargetPatternRefusal::PatternAllTargetsUnsupported(
            text.to_string(),
        ));
    }
    let body = &text[2..];
    let subtree_body = if body.ends_with("/...:all") {
        Some(&body[..body.len() - ":all".len()])
    } else if body.ends_with("/...:*") {
        Some(&body[..body.len() - ":*".len()])
    } else if body.ends_with("/...") || body == "..." {
        Some(body)
    } else if body == "...:all" || body == "...:*" {
        Some("...")
    } else {
        None
    };
    if let Some(stripped) = subtree_body {
        let package_text = if stripped == "..." {
            ""
        } else {
            &stripped[..stripped.len() - "/...".len()]
        };
        return parse_pattern_package(package_text).map(TargetPattern::SubtreeTargets);
    }
    if let Some(stripped) = body
        .strip_suffix(":all")
        .or_else(|| body.strip_suffix(":*"))
    {
        return parse_pattern_package(stripped).map(TargetPattern::PackageTargets);
    }
    parse_label(text)
        .map(TargetPattern::SingleTarget)
        .map_err(TargetPatternRefusal::PatternLabelRefused)
}

/// Modules this producer evaluates by name at spawn. Listing here is what makes that by-name
/// evaluation legitimate rather than an undeclared reach.
const NATIVE_CLAIM_RUNTIME_AUTHORITY_MODULES: [&str; 1] = ["gunbc.instrument_targets"];
/// THE INSTRUMENT TABLE THE DISPATCH READS, RENDERED FROM THE MODEL'S BINDING ROWS.
/// This function used to author its own rows: each spelled an instrument's subject -- the entry path
/// the host evaluates, the wire function it calls, the census verb it runs -- beside the label, while
/// `gunbc.instrument_targets` `instrument_bindings()` declared the same subject once. Two owners for
/// one subject, with the dispatch reading the copy no authority owns, is gunbc.design_argument::single_authority's fork: a row here
/// could go stale and nothing consulted the model, which is the class PR 15298 is the specimen of.
/// The rows are now rendered from the roster by `gunbc.instruments.instrument_registry_emit` into
/// `instrument_registry_generated.rs`, a seed-build artifact
/// (`gunbc.seed_build_artifact_emit` `seed_build_artifacts`). What that closes, and what it does not,
/// is stated at the rung the ledger records --
/// `gunbc.recurring_failure_mode.instrument_subject_bound_twice_the_registry_reads_the_unbound_copy`,
/// `Mitigatable` with ceiling `StructurallyGuaranteed`. Closes: the dispatch reads ONE copy, so the
/// hand-written second copy is gone, and a committed table naming a subject this checkout lacks is
/// refused at dispatch, with a located cause at the instrument contract's exit 2. Does not close: a
/// table merely BEHIND its roster still compiles and still dispatches the old subject, and NOTHING on
/// the required path compares the two. The required context is the single `v2-bootstrap` job of
/// `.github/workflows/witnesses.yml`: it builds the compiler, compiles the v1 unit-test harness with
/// `cargo test --release -p v1-compiler --lib --no-run` -- a step whose own name says no assertion runs
/// there, so `registry_matches_rows` is compiled and never executed -- and emits and builds the
/// self-host and v2-native-cli instruments. The comparison claim this change files,
/// `test.claim.instrument_registry_artifact_rendering_witness`, is selected by no floor either; it runs
/// under bounded, operator-authorized runs. That non-execution is not a new gap: it is a member of
/// `gunbc.rung_drop.v1_required_lanes_withdrawn`, and that row's restoration trigger is the trigger
/// here. heal is not a reader of staleness either: it judges whether a generated file belongs to the
/// population, refuses no merge, and is not a required context. Staleness here is mitigated, not
/// refused.
fn instrument_registry() -> Vec<(Label, TargetProducer)> {
    crate::instrument_registry_generated::instrument_registry_rows()
}

fn instrument_label(target: &str) -> Label {
    Label {
        package_segments: vec!["gunbc".to_string(), "instruments".to_string()],
        target: target.to_string(),
    }
}

/// `gunbc.target_invocation` refusal vocabulary AT THIS SEAM, narrowed twice, deliberately.
/// The model separates a known target with no bound producer from an unknown target because
/// `gunbc.target_binding` keeps two lists. Here the registry is a list of PAIRS, so a producer-less
/// target is unwritable (gunbc.design_argument::guarantee_ladder, structural impossibility) and an unconstructible arm
/// would be decoration read as coverage. If the host ever takes the two populations separately,
/// the arm returns with the state that makes it reachable.
///
/// `OperandNotALabel` is likewise ABSENT since the operand became a target PATTERN: every label
/// refusal now arrives inside `parse_target_pattern`'s `PatternLabelRefused`, rendered by
/// `target_pattern_refusal_text`, so the arm has no constructor left. The modeled
/// `TargetInvocationRefusal` keeps it — `route_target_invocation` remains the exact-label route
/// the witness-selection half delegates around.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum InvocationRefusal {
    TargetIsUnknown {
        target: String,
    },
    /// A generated row names a subject -- the entry path the host would evaluate -- that this
    /// checkout does not carry. The table and the corpus disagree; running the row would report on a
    /// subject that is gone, so the dispatch refuses instead (gunbc.design_argument::fail_closed: a refusal, not a plausible
    /// line). `Termination::Refused` is the instrument contract's exit 2.
    InstrumentSubjectAbsent {
        label: String,
        field: String,
        path: String,
    },
}

/// THE REFUSAL NAMES WHAT WOULD HAVE WORKED, AND IT IS DERIVED RATHER THAN WRITTEN DOWN.
///
/// A reader who has forgotten the label is exactly the reader holding this refusal, so the roster
/// belongs here and not only in a document. It is read from `instrument_registry` -- the same rows
/// the lookup just failed against -- so a listing cannot disagree with what is invocable: adding an
/// instrument updates this text by construction, and a prose page listing them would be the second
/// representation gunbc.design_argument::minimize_redundancy, gunbc.design_argument::single_authority price, drifting the first time someone adds a row and
/// does not think to edit prose.
fn rostered_targets_rendered() -> String {
    let mut lines = vec!["  available targets:".to_string()];
    for (label, _) in instrument_registry() {
        lines.push(format!("    {}", render_label(&label)));
    }
    lines.join("\n")
}

fn invocation_refusal_rendered(refusal: &InvocationRefusal) -> String {
    {
        match refusal {
            InvocationRefusal::TargetIsUnknown { target } => {
                format!(
                    "gunbc test: no such target: {target}\n{}",
                    rostered_targets_rendered()
                )
            }
            InvocationRefusal::InstrumentSubjectAbsent { label, field, path } => {
                format!(
                    "gunbc test: instrument {label} names {field} \"{path}\" which is absent from this checkout; the instrument table is stale against the corpus -- regenerate src/v1/stage0/src/instrument_registry_generated.rs from gunbc.instrument_targets instrument_bindings() rather than run a subject that is gone"
                )
            }
        }
    }
}

/// `gunbc.target_invocation` `InvocationTermination`. `SubjectUnreached` is NOT
/// `ObservationDidNotHold`: a nonexistent root observed nothing, and that is not a defect finding.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Termination {
    ObservationHeld,
    ObservationDidNotHold,
    SubjectUnreached,
    Refused,
}

/// Three statuses, not two: 1 is an observation that did not hold, 2 is no observation — conflating
/// them is the absorbing answer gunbc.design_argument::fail_closed forbids. Wildcard-free: a fifth termination must
/// fail to compile rather than inherit a `_` status.
pub fn invocation_exit_status(t: Termination) -> i32 {
    match t {
        Termination::ObservationHeld => 0,
        Termination::ObservationDidNotHold => 1,
        Termination::SubjectUnreached => 2,
        Termination::Refused => 2,
    }
}

/// AN OUTCOME, DELIBERATELY NOT A RECEIPT, AND THE NAME IS THE WHOLE OF WHAT IS CLAIMED.
///
/// The producer executes against an UNPINNED LIVE WORKING TREE: the corpus may change mid-walk,
/// so the reported population is bound to no source state a later run could reconstruct. A
/// receipt would assert that binding.
///
/// NO HASH FIELD CLOSES THIS AND ONE MUST NOT BE ADDED. Hashing before, after, or both proves
/// nothing — the tree can go A -> B -> A while the producer reads a MIXED population and both
/// hashes agree. The bytes producing the manifest must BE the bytes the producer consumes, which
/// observing a mutable namespace and executing afterwards cannot arrange. A digest would look
/// like evidence and carry none.
///
/// NOT CLAIMED: target-result caching, cross-run comparison, remote execution, replay, or "this
/// standing was about source X". Each needs source binding first.
pub struct InvocationOutcome {
    pub termination: Termination,
    pub message: String,
}

/// The differential's own standing, rendered in its own vocabulary.
///
/// It must not say PASSED or FAILED: those are the `//:required` aggregate's words. `narrowed` is
/// reported but excluded from the verdict — declared, bounded scope narrowing, counted rather
/// than absorbed — so only `divergent` and `regressed` decide whether the reading held.
fn run_heads_reading_differential(source_roots: &[String]) -> InvocationOutcome {
    let missing: Vec<&String> = source_roots
        .iter()
        .filter(|r| !std::path::Path::new(r.as_str()).exists())
        .collect();
    if !missing.is_empty() {
        let named: Vec<String> = missing.into_iter().cloned().collect();
        return InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: format!(
                "heads-reading-differential: subject unreached (source root absent): {}",
                named.join(", ")
            ),
        };
    }
    let d = cli_run::heads_reading_differential(source_roots);
    if d.modules_compared == 0 {
        return InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: format!(
                "heads-reading-differential: subject unreached (source population index refused): {}",
                source_roots.join(", ")
            ),
        };
    }
    let mut message = format!(
        "heads-reading-differential: compared={} divergent={} occurrence_identity_only={} narrowed={} regressed={} both_refused={}",
        d.modules_compared,
        d.divergent.len(),
        d.occurrence_identity_only.len(),
        d.narrowed.len(),
        d.regressed.len(),
        d.both_refused.len(),
    );
    for path in d.divergent.iter() {
        message.push_str(&format!("\nheads-reading-differential: DIVERGENT {path}"));
    }
    for path in d.regressed.iter() {
        message.push_str(&format!("\nheads-reading-differential: REGRESSED {path}"));
    }
    // DECLARATION-NAME AGREEMENT, printed as host output beside the parse figures rather than
    // folded into the verdict: `HeadsReadingDifferentialObservation` carries four populations and
    // this is a fifth, so it has no home in the modeled standing yet. It is the population a pool
    // name census consumes, which the whole-node `divergent` row cannot isolate. FOLD-IN TRIGGER:
    // the first consumer that decides on this population (a gate, or step 1's reference-edge name
    // index claiming its exactness) lands it as a field of `HeadsReadingDifferentialObservation`
    // with `holds()` requiring it empty; until then it is a reading, not a verdict.
    message.push_str(&format!(
        "\nheads-reading-differential: declaration_names_divergent={}",
        d.declaration_names_divergent.len()
    ));
    for row in d.declaration_names_divergent.iter() {
        message.push_str(&format!("\nheads-reading-differential: NAMES {row}"));
    }
    // THE PARSE-WALL FIGURES ARE CARRIED OVER FROM THE DELETED `--heads-reading-differential`
    // MODE, AND THEY ARE HOST OUTPUT RATHER THAN PART OF THE MODELED OBSERVATION.
    //
    // `HeadsReadingDifferentialObservation` carries four populations and no timing, so these two
    // numbers have no home in the standing. Printed rather than dropped because a replacement that
    // silently loses a capability is not a replacement; printed BELOW the populations and outside
    // the verdict, per the split `gunbc.build_target` states: cost has its own authority. Next rung
    // is a cost carrier on the observation; until then this is a named unmodeled host line.
    //
    // It measures the PARSE only — tokenize, newline indexing and per-file setup sit outside both
    // timers — so it is not the whole `pool_parse` saving and must never be quoted as one.
    message.push_str(&format!(
        "\nheads-reading-differential: full_reading_parse_ms={} heads_reading_parse_ms={}",
        d.full_reading_nanos / 1_000_000,
        d.heads_reading_nanos / 1_000_000,
    ));
    InvocationOutcome {
        termination: if d.holds() {
            Termination::ObservationHeld
        } else {
            Termination::ObservationDidNotHold
        },
        message,
    }
}

/// IS THE SUBJECT IN THIS CHECKOUT? Resolved against the host's ONE checkout root:
/// `cli_run::workspace_root` -- the nearest ancestor of the process working directory that carries a
/// `.git`, refused loudly when the process runs outside any checkout. A dispatch runs from the
/// repository root, which is where a subject is named from; a `cargo test` process starts in the
/// package directory, and the host's root derivation answers that too. The root is derived once and
/// never guessed by searching, so a subject cannot be satisfied by a file in an unrelated ancestor or
/// in an outer checkout: gunbc.design_argument::fail_closed refuses an unavailable precise answer instead of widening it.
fn instrument_subject_is_present(path: &str) -> bool {
    cli_run::workspace_root().join(path).exists()
}

/// THE SUBJECT A GENERATED ROW NAMES MUST BE IN THE CHECKOUT BEFORE IT RUNS.
///
/// The table is rendered from `gunbc.instrument_targets`, so a row whose entry path the checkout does
/// not carry can only mean the committed table is stale against the corpus -- the shape of the defect
/// this change removes, where the host read its own copy and a gone subject kept being reported on as
/// though it were present. The dispatch therefore refuses, located and typed, at the instrument
/// contract's exit 2 (`Termination::Refused`), rather than run what is no longer there.
fn instrument_subject_absence_refusal(
    producer: &TargetProducer,
    label: &str,
) -> Option<InvocationRefusal> {
    let (field, path) = match producer {
        TargetProducer::NativeClaimProgram { entry, .. } => ("entry", entry),
        TargetProducer::NativeServeProgram { entry, .. } => ("entry", entry),
        TargetProducer::InterpretedServeProgram { entry, .. } => ("entry", entry),
        TargetProducer::InterpretedServeParityWitness { entry, .. } => ("entry", entry),
        TargetProducer::CliWireProgram { entry, .. } => ("entry", entry),
        _ => return None,
    };
    if instrument_subject_is_present(path) {
        None
    } else {
        Some(InvocationRefusal::InstrumentSubjectAbsent {
            label: label.to_string(),
            field: field.to_string(),
            path: path.to_string(),
        })
    }
}

/// THE REALIZATION DISPATCH, AND IT IS THE ONLY PLACE A PRODUCER IS NAMED. Selecting a realization
/// is itself realization (gunbc.design_argument::single_authority): periphery, never the route above or the CLI surface.
///
/// Its first act is the subject gate: a generated row whose subject the checkout does not carry
/// refuses, located, before any producer is selected (see `instrument_subject_absence_refusal`).
fn run_producer(producer: TargetProducer, label: &str) -> InvocationOutcome {
    if let Some(refusal) = instrument_subject_absence_refusal(&producer, label) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: invocation_refusal_rendered(&refusal),
        };
    }
    match producer {
        TargetProducer::HeadsReadingDifferential => {
            run_heads_reading_differential(&heads_reading_differential_source_roots())
        }
        TargetProducer::SelfHost => run_self_host(&self_host_source_roots()),
        TargetProducer::V2NativeCli => run_v2_native_cli(&v2_native_cli_source_roots()),
        TargetProducer::V2NativeFrontier => run_v2_native_frontier(&self_host_source_roots()),
        TargetProducer::NativeClaimProgram { entry } => run_native_claim_program(entry),
        TargetProducer::NativeServeProgram { entry } => run_native_serve_program(entry),
        TargetProducer::InterpretedServeProgram { entry, case } => {
            run_interpreted_serve_program(entry, case)
        }
        TargetProducer::InterpretedServeParityWitness {
            entry,
            fixture,
            case,
        } => run_interpreted_serve_parity_witness(entry, fixture, case),
        TargetProducer::CliWireProgram { entry, function } => run_cli_wire_program(entry, function),
        TargetProducer::EmittedCrateWorkspace => {
            run_emitted_crate_workspace(&emitted_crate_workspace_source_roots())
        }
        TargetProducer::TypedGraphExclusiveBytes => run_typed_graph_exclusive_bytes(),
        TargetProducer::SelfHostFrontier => run_self_host_frontier(
            &self_host_source_roots(),
            &crate::gunbc_stage0_stage0_cargo_manifest::stage0_package_root(),
        ),
        TargetProducer::CardinalityRealization => run_cardinality_realization(),
        TargetProducer::SelfHostBehavioralEquivalence => run_cli_wire_census(
            "self-host-behavioral-equivalence",
            "dag/gunbc/instruments/self_host_behavioral_equivalence_take.dag",
            "take_self_host_behavioral_equivalence_receipt",
        ),
    }
}

/// Generic CliWireProgramProducer realization: entry and function are the binding's, never a
/// string-match inside NativeClaimProgram.
fn run_cli_wire_program(entry: &'static str, function: &'static str) -> InvocationOutcome {
    run_cli_wire_census(function, entry, function)
}

/// ONE RUNNER FOR EVERY INSTRUMENT WHOSE `.dag` ENTRY ANSWERS A `CliWireResponse`: resolve the
/// entry, evaluate the named function, print the wire bytes on every termination, and map the
/// wire exit to a Termination through the one classifier in `cli_run`. A new instrument of that
/// shape is a label row plus one arm naming its entry and function, never a second runner.
fn run_cli_wire_census(
    label: &'static str,
    entry: &'static str,
    function: &'static str,
) -> InvocationOutcome {
    let label_name = label;
    let function_name = function;
    if let Err(e) = std::env::set_current_dir(cli_run::workspace_root()) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: refused: could not anchor at the workspace root: {e}"),
        };
    }
    let roots = cli_run::default_source_roots();
    let (_, ctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(entry),
        &[function],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(loaded) => loaded,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: resolve failed for {entry}: {cause}"),
            };
        }
    };
    let value = match cli_run::run_named_function(&ctx, function, &[]) {
        Ok(value) => value,
        Err(refusal) => {
            let cause = match refusal {
                cli_run::NamedFunctionRefusal::FunctionAbsent => {
                    format!("function `{function}` is absent")
                }
                cli_run::NamedFunctionRefusal::ArgumentRefused(cause) => cause,
                cli_run::NamedFunctionRefusal::EvaluationFailed(error) => error.to_string(),
            };
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: eval failed: {cause}"),
            };
        }
    };
    match cli_run::classify_cli_wire(&value, &ctx) {
        cli_run::CliWireClass::Printable { bytes, exit } => {
            let termination = match &exit {
                cli_run::ExitClass::Success => Termination::ObservationHeld,
                cli_run::ExitClass::Failure { code: 1, .. } => Termination::ObservationDidNotHold,
                cli_run::ExitClass::Failure { .. } => Termination::Refused,
                cli_run::ExitClass::NotProcessExit { .. } => Termination::Refused,
            };
            let reason = match exit {
                cli_run::ExitClass::Success => format!("{label_name}: held"),
                cli_run::ExitClass::Failure { reason, .. } => {
                    reason.unwrap_or_else(|| format!("{label_name}: failed"))
                }
                cli_run::ExitClass::NotProcessExit { type_name } => {
                    format!("{label_name}: wire exit is `{type_name}`, not a ProcessExit")
                }
            };
            InvocationOutcome {
                termination,
                message: format!("{bytes}{reason}"),
            }
        }
        cli_run::CliWireClass::Unprintable { cause } => InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: renderer refused: {cause}"),
        },
        cli_run::CliWireClass::NotCliWire { type_name } => InvocationOutcome {
            termination: Termination::Refused,
            message: format!(
                "{label_name}: {function_name} returned `{type_name}`, not a CliWireResponse"
            ),
        },
        cli_run::CliWireClass::MalformedCliWire { detail } => InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: malformed CliWireResponse: {detail}"),
        },
    }
}

/// THE SELF-HOST PRODUCER: the generation this repository can perform, asked as one question.
///
/// It calls the SAME producer `--v2-native-route` calls, so the two cannot disagree about whether
/// the seed can build v2 -- only one of them decides it. That route then spends roughly nine
/// further minutes executing the marked `v2` declarations through the emitted binary, which is a
/// different claim (what the emitted compiler ANSWERS), and bundling it here would price the
/// self-host question at the cost of a question nobody asked.
///
/// THE THREE TERMINATIONS ARE NOT TWO. A refusal from `prepare_emitted_compiler` is the subject
/// failing to be reached -- the emit refused, the crate would not write, cargo could not run --
/// which is `SubjectUnreached` rather than an observation that the seed cannot build v2. Only a
/// completed build whose own counters are non-zero is `ObservationDidNotHold`. Collapsing those is
/// the absorbing answer gunbc.design_argument::fail_closed forbids, and here it would report a broken bench as a
/// broken compiler.
fn run_self_host(source_roots: &[String]) -> InvocationOutcome {
    match cli_run::run_self_host(source_roots) {
        Ok(held) => {
            // THE TERMINATION IS DERIVED FROM THE CAUSE, so a did-not-hold cannot exit 1 without
            // printing why: the cause IS the discriminator (gunbc.design_argument::fail_closed).
            let not_clean = cli_run::emitted_build_not_clean_cause(
                "SELF-HOST",
                held.exit_status,
                held.warning_count,
                &held.warning_headers,
            );
            let termination = if not_clean.is_none() {
                Termination::ObservationHeld
            } else {
                Termination::ObservationDidNotHold
            };
            let counters = format!(
                "self-host v1->v2: closure={} binary={} seed={} exit_status={} warning_count={} \
                 door_refusal_reason=\"{}\"",
                held.closure_identity,
                held.binary_identity,
                held.seed_identity,
                held.exit_status,
                held.warning_count,
                held.door_refusal_reason,
            );
            InvocationOutcome {
                termination,
                message: match not_clean {
                    Some(cause) => format!("{cause}\n{counters}"),
                    None => counters,
                },
            }
        }
        Err(cause) => InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: cause,
        },
    }
}

/// THE NATIVE FRONTIER PRODUCER: did one complete native run keep the debt
/// `v2.workflow.native_frontier_roster` records. The verdict is `v2.workflow.native_frontier_ratchet`'s, decided
/// inside the emitted binary; this arm only maps its word to a termination, and that map is closed:
/// an unknown word is a harness defect, never a pass.
///
/// `held` and `advanced` are the observation holding: every planned identity reached a terminal
/// verdict and every honest failure is rostered debt. An advance also prints a proposed smaller
/// roster, which a reviewed pull request may carry (the required native-route lane publishes it). An owned
/// correctness flip (`grew-by-owned-correctness-flip`) holds for the same reason: every added
/// identity is owed debt under a declared, owned cause, and it too prints a proposed roster.
/// (v1 PURPOSE admission, `gunbc.v1.v1_maintenance_standing`: this arm only maps a v2 frontier
/// verdict word to its termination; the verdict itself is decided in `.dag`, so no seed growth.)
/// `lost` and `unminted` are the observation
/// not holding. `unminted` is a complete run with nothing to hold it to, and an empty roster read as
/// no debt would be a vacuous pass. `not-a-measurement` means the receipt failed an integrity
/// clause or the pattern was narrower than the universe, so the subject was not reached.
fn run_v2_native_frontier(source_roots: &[String]) -> InvocationOutcome {
    match cli_run::run_v2_native_frontier(source_roots) {
        Ok(run) => {
            let termination = match run.frontier.as_str() {
                "held" | "advanced" | "grew-by-owned-correctness-flip" => Termination::ObservationHeld,
                "lost" | "unminted" => Termination::ObservationDidNotHold,
                "not-a-measurement" => Termination::SubjectUnreached,
                other => {
                    return InvocationOutcome {
                        termination: Termination::SubjectUnreached,
                        message: format!(
                            "v2-native-frontier: the emitted binary reported an unknown frontier word {other:?}; \
                             v2.workflow.native_frontier_ratchet native_frontier_verdict_word and this match must agree"
                        ),
                    }
                }
            };
            InvocationOutcome {
                termination,
                message: format!(
                    "v2-native-frontier: frontier={} (lane qualification: {}); findings and any proposed \
                     roster are the [native-frontier] and [native-frontier-roster] lines above",
                    run.frontier, run.admission_summary
                ),
            }
        }
        Err(cause) => InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: cause,
        },
    }
}

/// THE V2-NATIVE CLI PRODUCER: does the v2-exclusive front door compile.
///
/// The three terminations are the same partition its sibling makes and for the same reason. A
/// refusal from the preparation is the subject never having been reached -- the emit refused, the
/// crate would not write, cargo could not run -- and only a completed build with non-zero counters
/// is an observation that did not hold. Collapsing them would report a broken bench as a broken
/// door.
///
/// IT SHARES `prepare_emitted_compiler_for_entry` WITH THE SELF-HOST STEP, parameterised by the
/// entry, so the two instruments cannot disagree about what "emitted and built clean" means — and
/// since that preparation now establishes its own discriminating red by mutation, neither subject
/// can report a green cargo verdict that is not a function of the emitted bytes. What they do not
/// share is the closure: this one compiles `v2.cli.compile_cli`, which declares `NativeCliDriver`
/// and reaches no part of `v2.compiler.compile`.
///
/// WHAT IT ADDS THAT ITS SIBLING DOES NOT: the built artifact's ENTRYPOINT IS EXECUTED. The
/// self-host step's binary is the SourceRootEvalDriver, whose entrypoint the operator-invoked
/// `--required-v2-native` route already spawns in both its modes; this one's was spawned by
/// nothing until `walk_cli_door` ran it, so the instrument admitted a door that compiled and was
/// never opened.
fn run_v2_native_cli(source_roots: &[String]) -> InvocationOutcome {
    match cli_run::run_v2_native_cli(source_roots) {
        Ok(held) => {
            // THE TERMINATION IS DERIVED FROM THE CAUSE, so a did-not-hold cannot exit 1 without
            // printing why: the cause IS the discriminator (gunbc.design_argument::fail_closed).
            let not_clean = cli_run::emitted_build_not_clean_cause(
                "V2-NATIVE-CLI",
                held.exit_status,
                held.warning_count,
                &held.warning_headers,
            );
            let termination = if not_clean.is_none() {
                Termination::ObservationHeld
            } else {
                Termination::ObservationDidNotHold
            };
            let counters = format!(
                "v2-native-cli: closure={} binary={} seed={} exit_status={} warning_count={} \
                 door_exit_status={} door_emitted_bytes={} door_refusal_exit_status={} \
                 generation_one_executable={}",
                held.closure_identity,
                held.binary_identity,
                held.seed_identity,
                held.exit_status,
                held.warning_count,
                held.door_exit_status,
                held.door_emitted_bytes,
                held.door_refusal_exit_status,
                held.generation_one_executable,
            );
            InvocationOutcome {
                termination,
                message: match not_clean {
                    Some(cause) => format!("{cause}\n{counters}"),
                    None => counters,
                },
            }
        }
        Err(cause) => InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: cause,
        },
    }
}

/// THE EMITTED-WORKSPACE PRODUCER (Pkg7e). SubjectUnreached when the emission, the plan, the render
/// or either cargo run could not be reached or the red could not be attributed; the observation
/// holds only when the derived partition built clean AND the dropped-dependency red refused with an
/// error naming the dropped target module. Every refusal carries its typed cause from the runner.
fn run_emitted_crate_workspace(source_roots: &[String]) -> InvocationOutcome {
    match cli_run::run_emitted_crate_workspace(source_roots) {
        Ok(held) => InvocationOutcome {
            termination: if held.green_exit_status == 0 && held.green_warning_count == 0 {
                Termination::ObservationHeld
            } else {
                Termination::ObservationDidNotHold
            },
            message: format!(
                "emitted-crate-workspace: head={} closure_modules={} crates={}                  facade_is_whole_closure={} rustc={} green_exit_status={} green_warning_count={}                  red=drop {} from {} ({} -> {}) red_refused=\"{}\"",
                held.head,
                held.closure_modules,
                held.crate_count,
                held.facade_is_whole_closure,
                held.rustc_identity,
                held.green_exit_status,
                held.green_warning_count,
                held.red_dropped_package,
                held.red_package,
                held.red_from_module,
                held.red_to_module,
                held.red_diagnostic,
            ),
        },
        Err(cause) => InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: cause,
        },
    }
}

/// THE NATIVE CLAIM PROGRAM PRODUCER: emit, build and run a `NativeClaimDriver` entry, then let the
/// `.dag` reader decide what the run established. The host decides nothing about the cases -- it
/// hands the program's stdout and status to `gunbc.native_claim_program`
/// `native_claim_program_standing` and maps that fold's `ProcessExit` through the one classifier
/// (`cli_run::classify_exit`): success is held, code 1 is an observation that did not hold, and code
/// 2 -- a roster/row join that breaks, a status the rows do not support, a signal -- is no
/// observation. The source roots are the instrument's own fact, as for every sibling here.
fn native_claim_child_deadline_from_binding(
    entry: &str,
    label_name: &str,
) -> Result<std::time::Duration, InvocationOutcome> {
    const READER: &str = "dag/gunbc/instrument_targets.dag";
    let authority = NATIVE_CLAIM_RUNTIME_AUTHORITY_MODULES[0];
    let ungrounded = |detail: String| -> InvocationOutcome {
        InvocationOutcome {
            termination: Termination::Refused,
            message: format!(
                "{label_name}: NATIVE-CLAIM REFUSAL cause=NativeClaimDeadlineUngrounded \
                 module={authority} entry={entry} — {detail}"
            ),
        }
    };
    const DEADLINE: &str = "native_claim_child_deadline_count";
    let roots = cli_run::default_source_roots();
    let (_, ctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(READER),
        &[DEADLINE],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(resolved) => resolved,
        Err(cause) => {
            return Err(ungrounded(format!("resolve failed for {READER}: {cause}")));
        }
    };
    let value = match crate::v1_interpreter::run_in_context_with_args(
        &ctx,
        DEADLINE,
        &[(
            Some("entry".to_string()),
            crate::v1_interpreter::str_value(entry),
        )],
    ) {
        Ok(value) => value,
        Err(cause) => {
            return Err(ungrounded(format!(
                "native_claim_child_deadline_count failed: {cause}"
            )));
        }
    };
    let crate::v1_interpreter::Value::Variant {
        variant_name,
        fields,
        ..
    } = &value
    else {
        return Err(ungrounded(
            "native_claim_child_deadline_count is not an Optional".to_string(),
        ));
    };
    if ctx.sym_eq(*variant_name, "Absent") {
        return Err(ungrounded(
            "no NativeClaimProgramProducer binding for this entry".to_string(),
        ));
    }
    if !ctx.sym_eq(*variant_name, "Present") {
        return Err(ungrounded(
            "native_claim_child_deadline_count is not Present or Absent".to_string(),
        ));
    }
    match ctx.field(fields, "value") {
        Some(crate::v1_interpreter::Value::Int(n)) if *n > 0 => {
            Ok(std::time::Duration::from_millis(*n as u64))
        }
        Some(crate::v1_interpreter::Value::Int(n)) => Err(ungrounded(format!(
            "native_claim_child_deadline_count returned {n}ms — a child deadline must be strictly positive"
        ))),
        other => Err(ungrounded(format!(
            "native_claim_child_deadline_count expected a positive Int, got {other:?}"
        ))),
    }
}

/// THE CARDINALITY REALIZATION INSTRUMENT (`gunbc.cardinality_realization_seed_growth`). The plan,
/// the join to the coverage rows and the exit are `v2.test.claim.cardinality_realization_coverage`
/// (`instrument_plan`, `cardinality_realization_standing`); this host only runs what the plan names
/// and reports each outcome as a typed `ObservationKind` record: `ObservedRealized` (the program printed `tag=<n>`), `ObservedRefused`
/// (the seed emit or the native entry module refused, with its cause), `ObservedRed` (the emitted program
/// failed to build or run), `ObservedUnreached` (no observation could be taken). Emission is never read as
/// execution: a native module that emitted is `ObservedEmitted`.
fn run_cardinality_realization() -> InvocationOutcome {
    use crate::v1_interpreter::{list_value, str_value, Value};
    let label_name = "cardinality-realization";
    const READER: &str = "src/v2/test/claim/cardinality_realization_coverage.dag";
    let unreached = |message: String| InvocationOutcome {
        termination: Termination::SubjectUnreached,
        message: format!("{label_name}: {message}"),
    };
    if let Err(e) = std::env::set_current_dir(cli_run::workspace_root()) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: refused: could not anchor at the workspace root: {e}"),
        };
    }
    const PLAN: &str = "instrument_plan";
    const STANDING: &str = "cardinality_realization_standing";
    let roots = v2_native_cli_source_roots();
    let (_, ctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(READER),
        &[PLAN, STANDING],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(resolved) => resolved,
        Err(cause) => return unreached(format!("resolve failed for {READER}: {cause}")),
    };
    let plan_value = match crate::v1_interpreter::run_in_context_with_args(&ctx, PLAN, &[]) {
        Ok(value) => value,
        Err(cause) => return unreached(format!("instrument_plan failed: {cause}")),
    };
    let Value::List(plan) = &plan_value else {
        return unreached(format!(
            "instrument_plan returned {plan_value:?}, not a list"
        ));
    };
    // One planned pair: the route (read from the typed variant), and the target and specimen
    // references, kept as the plan's own values so the outcome echoes them back unchanged.
    struct Planned {
        seed_entry: Option<String>,
        native_module: Option<String>,
        target: Value,
        specimen: Value,
    }
    let field = |fields: &[(crate::v1_interpreter::Symbol, Value)], name: &str| {
        let want = ctx.sym(name);
        fields
            .iter()
            .find(|(k, _)| *k == want)
            .map(|(_, v)| v.clone())
    };
    let mut planned: Vec<Planned> = Vec::new();
    for item in plan.iter() {
        let Value::Record { fields, .. } = item else {
            return unreached(format!(
                "instrument_plan row {item:?} is not a PlannedObservation"
            ));
        };
        let (Some(route), Some(target), Some(specimen)) = (
            field(fields, "route"),
            field(fields, "target"),
            field(fields, "specimen"),
        ) else {
            return unreached(format!(
                "instrument_plan row {item:?} lacks route, target or specimen"
            ));
        };
        let Value::Variant {
            variant_name,
            fields: route_fields,
            ..
        } = &route
        else {
            return unreached(format!(
                "instrument_plan route {route:?} is not a PlannedRoute"
            ));
        };
        let text = |name: &str| {
            let found = field(route_fields, name);
            match &found {
                Some(Value::Str(s)) => Some(s.to_string()),
                _ => None,
            }
        };
        let (seed_entry, native_module) = if *variant_name == ctx.sym("SeedRoute") {
            (text("entry"), None)
        } else if *variant_name == ctx.sym("NativeRoute") {
            (None, text("module"))
        } else {
            return unreached(format!(
                "instrument_plan route {route:?} is neither SeedRoute nor NativeRoute"
            ));
        };
        if seed_entry.is_none() && native_module.is_none() {
            return unreached(format!(
                "instrument_plan route {route:?} names no entry or module"
            ));
        }
        planned.push(Planned {
            seed_entry,
            native_module,
            target,
            specimen,
        });
    }
    let deadline = std::time::Duration::from_secs(1800);
    // (planned index, ObservationKind variant name, its one field name, its text)
    let mut outcomes: Vec<(usize, &'static str, &'static str, String)> = Vec::new();
    for (i, p) in planned.iter().enumerate() {
        let Some(entry) = &p.seed_entry else { continue };
        let outcome = match cli_run::run_native_claim_program(&roots, entry, deadline) {
            Ok(cli_run::NativeClaimProgramAttempt::Completed(run)) => {
                let tag = run
                    .stdout
                    .lines()
                    .find_map(|l| l.strip_prefix("tag="))
                    .map(str::to_string);
                match (run.status, tag) {
                    (Some(0), Some(tag)) => ("ObservedRealized", "tag", tag),
                    (status, _) => (
                        "ObservedRed",
                        "detail",
                        format!("exit {status:?}: {}", run.stderr.trim_end()),
                    ),
                }
            }
            Ok(cli_run::NativeClaimProgramAttempt::DeadlineExceeded { .. }) => (
                "ObservedUnreached",
                "detail",
                format!("{entry} exceeded its deadline"),
            ),
            Err(refusal) => match refusal.cause {
                cli_run::PreparationCause::EmissionRefused => {
                    ("ObservedRefused", "cause", "EmissionRefused".to_string())
                }
                cli_run::PreparationCause::EmittedCompilerBuildFailed => {
                    ("ObservedRed", "detail", refusal.message)
                }
                cli_run::PreparationCause::Other => {
                    ("ObservedUnreached", "detail", refusal.message)
                }
            },
        };
        outcomes.push((i, outcome.0, outcome.1, outcome.2));
    }
    let mut modules: Vec<String> = planned
        .iter()
        .filter_map(|p| p.native_module.clone())
        .collect();
    modules.sort();
    modules.dedup();
    let emitted = if modules.is_empty() {
        Ok(Vec::new())
    } else {
        cli_run::run_v2_native_cli_emit(&roots, &modules)
    };
    for (i, p) in planned.iter().enumerate() {
        let Some(entry) = &p.native_module else {
            continue;
        };
        let outcome = match &emitted {
            Err(cause) => ("ObservedUnreached", "detail", cause.clone()),
            Ok(runs) => match runs.iter().find(|r| &r.0 == entry) {
                None => (
                    "ObservedUnreached",
                    "detail",
                    format!("no native emit run for {entry}"),
                ),
                Some((_, status, stdout, stderr)) => {
                    let own = serde_json::from_str::<serde_json::Value>(stdout)
                        .ok()
                        .and_then(|doc| {
                            doc.get("modules")?.as_array()?.iter().find_map(|m| {
                                (m.get("module")?.as_str()? == entry.as_str()).then(|| {
                                    m.get("refused")
                                        .and_then(|r| r.as_str())
                                        .map(str::to_string)
                                })
                            })
                        });
                    match (own, status) {
                        (Some(Some(cause)), _) => ("ObservedRefused", "cause", cause),
                        (Some(None), Some(0)) => ("ObservedEmitted", "", String::new()),
                        _ => (
                            "ObservedUnreached",
                            "detail",
                            format!(
                                "native emit of {entry}: status {status:?} {}",
                                stderr.lines().next().unwrap_or("")
                            ),
                        ),
                    }
                }
            },
        };
        outcomes.push((i, outcome.0, outcome.1, outcome.2));
    }
    let rendered: Vec<String> = outcomes
        .iter()
        .map(|(i, variant, _, text)| {
            let p = &planned[*i];
            let entry = p.seed_entry.as_ref().or(p.native_module.as_ref());
            format!(
                "{} | {variant} | {}",
                entry.map(String::as_str).unwrap_or(""),
                text.lines().next().unwrap_or("")
            )
        })
        .collect();
    let observations = list_value(
        outcomes
            .iter()
            .map(|(i, variant, field_name, text)| {
                let p = &planned[*i];
                let outcome_fields = if field_name.is_empty() {
                    Vec::new()
                } else {
                    vec![(ctx.sym(field_name), str_value(text))]
                };
                Value::Record {
                    type_name: ctx.sym("ObservationRecord"),
                    fields: std::rc::Rc::new(vec![
                        (ctx.sym("target"), p.target.clone()),
                        (ctx.sym("specimen"), p.specimen.clone()),
                        (
                            ctx.sym("outcome"),
                            Value::Variant {
                                type_name: ctx.sym("ObservationKind"),
                                variant_name: ctx.sym(variant),
                                fields: std::rc::Rc::new(outcome_fields),
                            },
                        ),
                    ]),
                }
            })
            .collect::<Vec<_>>(),
    );
    let standing = match crate::v1_interpreter::run_in_context_with_args(
        &ctx,
        STANDING,
        &[(Some("observations".to_string()), observations)],
    ) {
        Ok(value) => cli_run::classify_exit(&value, &ctx),
        Err(cause) => return unreached(format!("the standing failed: {cause}")),
    };
    let (termination, verdict) = match standing {
        cli_run::ExitClass::Success => (Termination::ObservationHeld, "held".to_string()),
        cli_run::ExitClass::Failure { code: 1, reason } => (
            Termination::ObservationDidNotHold,
            reason.unwrap_or_else(|| "not held".to_string()),
        ),
        cli_run::ExitClass::Failure { reason, .. } => (
            Termination::SubjectUnreached,
            reason.unwrap_or_else(|| "no observation".to_string()),
        ),
        cli_run::ExitClass::NotProcessExit { type_name } => (
            Termination::Refused,
            format!("the standing returned `{type_name}`, not a ProcessExit"),
        ),
    };
    InvocationOutcome {
        termination,
        message: format!("{}\n{label_name}: {verdict}", rendered.join("\n")),
    }
}

fn run_native_claim_program(entry: &'static str) -> InvocationOutcome {
    let label_name = "native-claim";
    if let Err(e) = std::env::set_current_dir(cli_run::workspace_root()) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: refused: could not anchor at the workspace root: {e}"),
        };
    }
    let deadline = match native_claim_child_deadline_from_binding(entry, label_name) {
        Ok(deadline) => deadline,
        Err(outcome) => return outcome,
    };
    let run = match cli_run::run_native_claim_program(
        &v2_native_cli_source_roots(),
        entry,
        deadline,
    ) {
        Ok(cli_run::NativeClaimProgramAttempt::Completed(run)) => run,
        Ok(cli_run::NativeClaimProgramAttempt::DeadlineExceeded {
            entry,
            budget,
            elapsed,
            closure_identity,
            binary_identity,
            seed_identity,
            warning_count,
        }) => {
            return InvocationOutcome {
                termination: Termination::ObservationDidNotHold,
                message: format!(
                    "{label_name}: deadline exceeded entry={entry} budget_ms={} elapsed_ms={} closure={closure_identity} binary={binary_identity} seed={seed_identity} warning_count={warning_count}",
                    budget.as_millis(),
                    elapsed.as_millis()
                ),
            };
        }
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: cause.message,
            }
        }
    };
    const READER: &str = "dag/gunbc/native_claim_program.dag";
    const STANDING: &str = "native_claim_program_standing";
    let roots = cli_run::default_source_roots();
    let (_, ctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(READER),
        &[STANDING],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(resolved) => resolved,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: resolve failed for {READER}: {cause}"),
            };
        }
    };
    let status = i64::from(run.status.unwrap_or(-1));
    let args = [
        (
            Some("stdout".to_string()),
            crate::v1_interpreter::Value::Str(run.stdout.clone().into()),
        ),
        (
            Some("status".to_string()),
            crate::v1_interpreter::Value::Int(status),
        ),
    ];
    let standing = match crate::v1_interpreter::run_in_context_with_args(&ctx, STANDING, &args) {
        Ok(value) => cli_run::classify_exit(&value, &ctx),
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: the report reader failed: {cause}"),
            }
        }
    };
    let (termination, verdict) = match standing {
        cli_run::ExitClass::Success => (Termination::ObservationHeld, "held".to_string()),
        cli_run::ExitClass::Failure { code: 1, reason } => (
            Termination::ObservationDidNotHold,
            reason.unwrap_or_else(|| "not held".to_string()),
        ),
        cli_run::ExitClass::Failure { reason, .. } => (
            Termination::SubjectUnreached,
            reason.unwrap_or_else(|| "no observation".to_string()),
        ),
        cli_run::ExitClass::NotProcessExit { type_name } => (
            Termination::Refused,
            format!("the report reader returned `{type_name}`, not a ProcessExit"),
        ),
    };
    InvocationOutcome {
        termination,
        message: format!(
            "{}{label_name}: entry={entry} closure={} binary={} seed={} warning_count={} status={status} child_wall_ms={} deadline_ms={} -- {verdict}\n{}",
            run.stdout,
            run.closure_identity,
            run.binary_identity,
            run.seed_identity,
            run.warning_count,
            run.child_wall.as_millis(),
            run.deadline.as_millis(),
            run.stderr.trim_end(),
        ),
    }
}

/// THE NATIVE SERVE PROGRAM BINDING READ: the reader module, the phases the row declares and the
/// reader's own judgment of them, all `.dag` facts the host only carries. The row is
/// `gunbc.target_binding` `NativeServeProgramProducer { entry, probe }` read through
/// `gunbc.instrument_targets` (`native_serve_probe_reader_for_entry` and the per-phase answers); the
/// join of declared to judged phases is `gunbc.native_serve_probe_plan` `native_serve_phase_refusals`,
/// exposed by the reader as `native_serve_probe_phases_refused`. A non-empty join refuses before
/// anything is built or spawned.
struct NativeServeBindingRead {
    reader: String,
    phases: cli_run::NativeServePhases,
    declared: Vec<String>,
}

/// The unix-socket phase's directory, removed when the run ends by any path, including an early
/// refusal between its creation and the run.
struct NativeServeSocketDir(std::path::PathBuf);

impl Drop for NativeServeSocketDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn read_native_serve_binding(entry: &str) -> Result<NativeServeBindingRead, String> {
    const BINDINGS: &str = "dag/gunbc/instrument_targets.dag";
    const READER: &str = "native_serve_probe_reader_for_entry";
    const DECLARED: &str = "native_serve_probe_declared_names_for_entry";
    const PEER: &str = "native_serve_probe_runs_peer";
    const REFUSED_LAUNCH: &str = "native_serve_probe_runs_refused_launch";
    const DEADLINE: &str = "native_serve_probe_runs_deadline_exit";
    const UNIX_SOCKET: &str = "native_serve_probe_runs_unix_socket";
    let roots = cli_run::default_source_roots();
    let (_, ctx, _) = cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(BINDINGS),
        &[
            READER,
            DECLARED,
            PEER,
            REFUSED_LAUNCH,
            DEADLINE,
            UNIX_SOCKET,
        ],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    )
    .map_err(|cause| format!("resolve failed for {BINDINGS}: {cause}"))?;
    let ask = |function: &str| -> Result<crate::v1_interpreter::Value, String> {
        crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            function,
            &[(
                Some("entry".to_string()),
                crate::v1_interpreter::str_value(entry),
            )],
        )
        .map_err(|cause| format!("{BINDINGS} {function} failed: {cause}"))
    };
    let flag = |function: &str| -> Result<bool, String> {
        match ask(function)? {
            crate::v1_interpreter::Value::Bool(b) => Ok(b),
            other => Err(format!("{function} is not a Bool: {other:?}")),
        }
    };
    let reader_value = ask(READER)?;
    let reader = match &reader_value {
        crate::v1_interpreter::Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "Present") => match ctx.field(fields, "value") {
            Some(crate::v1_interpreter::Value::Str(s)) => s.to_string(),
            other => return Err(format!("the probe reader is not a String: {other:?}")),
        },
        _ => {
            return Err(format!(
                "no NativeServeProgramProducer binding names the entry {entry}"
            ))
        }
    };
    let declared_value = ask(DECLARED)?;
    let declared = match &declared_value {
        crate::v1_interpreter::Value::List(items) => items
            .iter()
            .map(|item| match item {
                crate::v1_interpreter::Value::Str(s) => Ok(s.to_string()),
                other => Err(format!("a declared phase is not a String: {other:?}")),
            })
            .collect::<Result<Vec<String>, String>>()?,
        other => return Err(format!("the declared phases are not a List: {other:?}")),
    };
    Ok(NativeServeBindingRead {
        reader,
        phases: cli_run::NativeServePhases {
            peer_instance: flag(PEER)?,
            refused_launch: flag(REFUSED_LAUNCH)?,
            deadline_exit: flag(DEADLINE)?,
            unix_socket: flag(UNIX_SOCKET)?,
        },
        declared,
    })
}

struct InterpretedServeBoot {
    announcement: String,
    statuses: Vec<i64>,
    bodies: Vec<String>,
    /// THE RECORD-VERSION HEADER OF EACH ANSWER, in request order: the value of
    /// `x-gunbc-snapshot-identity` as the framing route read it off the head block, `""` where the answer
    /// carried none. The host reads this field the way it reads content-length -- as a fact off the wire --
    /// and compares nothing with it: whether two answers' versions agree, and what that agreement or
    /// disagreement means for the run, is the reader's judgment alone.
    identities: Vec<String>,
    receipt: String,
    measurements: Vec<String>,
    /// THE SECOND PASS, present only where the reader's ruling calls for a re-read: the same requests
    /// answered again, back to back on both arms, once. A boot that re-read nothing carries empty lists;
    /// a boot that re-read carries one entry per request either way -- a per-request re-read that skipped
    /// a request would hand the reader a list whose positions no longer name the requests they answer.
    /// The canned arms replay their first pass here when the fixture states no second pass, so both kinds
    /// reach the reader in the same shape and the reader branches on no kind.
    reread_statuses: Vec<i64>,
    reread_bodies: Vec<String>,
    reread_identities: Vec<String>,
}

/// ONE /proc/<pid>/status READER, asked for the field the caller names. The child's live footprint
/// asks for `VmRSS`; the reader's frame rows ask for `VmHWM`, the peak this process has reached,
/// because the question this instrument must answer about its own report is not what it holds at a
/// boundary but what it held in the middle of a frame.
fn interpreted_serve_status_kib(pid: u32, field: &str) -> Result<u64, String> {
    let path = format!("/proc/{pid}/status");
    let status = std::fs::read_to_string(&path)
        .map_err(|cause| format!("{path} could not be read: {cause}"))?;
    let row = format!("{field}:");
    let line = status
        .lines()
        .find(|line| line.starts_with(&row))
        .ok_or_else(|| format!("{path} carries no {field} row"))?;
    let kib: u64 = line
        .split_whitespace()
        .nth(1)
        .ok_or_else(|| format!("{path}'s {field} row carries no number: {line}"))?
        .parse()
        .map_err(|cause| format!("{path}'s {field} row is not a count of KiB: {line}: {cause}"))?;
    Ok(kib)
}

fn interpreted_serve_binary_sha256(path: &std::path::Path) -> Result<String, String> {
    use sha2::{Digest, Sha256};
    let bytes = std::fs::read(path)
        .map_err(|cause| format!("{} could not be read: {cause}", path.display()))?;
    let mut hasher = Sha256::new();
    hasher.update(&bytes);
    Ok(hasher
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect::<String>())
}

/// THE `Optional` A READER PROJECTION ANSWERS: the value a `Present` carries, or nothing. One
/// shape-checked read, so a projection that answers `Absent` is indistinguishable from a projection
/// that answers the wrong type -- both are the refusal the caller already spells.
fn present_value<'a>(
    ctx: &crate::v1_interpreter::InterpContext,
    value: &'a crate::v1_interpreter::Value,
) -> Option<&'a crate::v1_interpreter::Value> {
    match value {
        crate::v1_interpreter::Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "Present") => ctx.field(fields, "value"),
        _ => None,
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum InterpretedServeProbeKind {
    Parity,
    RestartCost,
}

struct InterpretedServeBindingRead {
    reader: String,
    admit_deadline_ms: u64,
    judge: String,
    report: String,
    kind: InterpretedServeProbeKind,
}

/// THE READER'S INPUTS, MATERIALISED ONCE FOR BOTH OF ITS CALLS.
///
/// The reader is one function asked twice: first to judge the boots, then to report what it
/// accepted. Both calls receive the SAME facts, so the facts are built once. `Value` is Rc-shared
/// throughout (`Str(RcStr)`, `List(Rc<RrbVector<Value>>)`, v1_interpreter.rs:1283-1310), so the
/// second call receives the same bytes rather than a second copy -- and `str_value` deep-copies a
/// body's bytes into a fresh `RcStr` (:1316-1318), which is what made the difference: stringifying
/// the boots again for the report put a SECOND resident copy of every response body beside the
/// first, and the report frame was the copy that crossed the memory scope this instrument runs in.
/// The reader's facts do not change between its judgment and its report, so building them twice was
/// never a second observation; it was the same observation billed twice.
struct InterpretedServeBootReadings {
    statuses: crate::v1_interpreter::Value,
    bodies: crate::v1_interpreter::Value,
    identities: crate::v1_interpreter::Value,
    reread_statuses: crate::v1_interpreter::Value,
    reread_bodies: crate::v1_interpreter::Value,
    reread_identities: crate::v1_interpreter::Value,
    receipt: crate::v1_interpreter::Value,
    measurements: Option<crate::v1_interpreter::Value>,
}

struct InterpretedServeReaderCorpus {
    requests: crate::v1_interpreter::Value,
    fresh_lines: crate::v1_interpreter::Value,
    reuse_lines: crate::v1_interpreter::Value,
    arms: crate::v1_interpreter::Value,
    boot1: InterpretedServeBootReadings,
    boot2: InterpretedServeBootReadings,
    /// Octets of everything the reader holds, measured on the host side before any of it becomes a
    /// `Value`. The frame rows print it beside the memo's peak and the process peak, so an arm that
    /// says what it cost also says what it carried.
    kib: u64,
}

fn interpreted_serve_boot_readings(
    boot: &InterpretedServeBoot,
    cost: bool,
) -> InterpretedServeBootReadings {
    let ints = |rows: &[i64]| {
        crate::v1_interpreter::list_value(
            rows.iter()
                .map(|n| crate::v1_interpreter::Value::Int(*n))
                .collect::<Vec<crate::v1_interpreter::Value>>(),
        )
    };
    InterpretedServeBootReadings {
        statuses: ints(&boot.statuses),
        bodies: interpreted_serve_string_list(&boot.bodies),
        identities: interpreted_serve_string_list(&boot.identities),
        reread_statuses: ints(&boot.reread_statuses),
        reread_bodies: interpreted_serve_string_list(&boot.reread_bodies),
        reread_identities: interpreted_serve_string_list(&boot.reread_identities),
        receipt: crate::v1_interpreter::str_value(&boot.receipt),
        measurements: cost.then(|| interpreted_serve_string_list(&boot.measurements)),
    }
}

fn interpreted_serve_string_list(items: &[String]) -> crate::v1_interpreter::Value {
    crate::v1_interpreter::list_value(
        items
            .iter()
            .map(|s| crate::v1_interpreter::str_value(s))
            .collect::<Vec<crate::v1_interpreter::Value>>(),
    )
}

fn interpreted_serve_reader_corpus(
    kind: InterpretedServeProbeKind,
    requests: &[String],
    boot1: &InterpretedServeBoot,
    boot2: &InterpretedServeBoot,
    fresh_lines: &[String],
    reuse_lines: &[String],
    arms: &str,
) -> InterpretedServeReaderCorpus {
    let cost = kind == InterpretedServeProbeKind::RestartCost;
    let sum = |items: &[String]| -> u64 { items.iter().map(|s| s.len() as u64).sum() };
    let carried = sum(requests)
        + sum(fresh_lines)
        + sum(reuse_lines)
        + arms.len() as u64
        + sum(&boot1.bodies)
        + sum(&boot1.identities)
        + sum(&boot1.reread_bodies)
        + sum(&boot1.reread_identities)
        + boot1.receipt.len() as u64
        + sum(&boot1.measurements)
        + sum(&boot2.bodies)
        + sum(&boot2.identities)
        + sum(&boot2.reread_bodies)
        + sum(&boot2.reread_identities)
        + boot2.receipt.len() as u64
        + sum(&boot2.measurements);
    InterpretedServeReaderCorpus {
        requests: interpreted_serve_string_list(requests),
        fresh_lines: interpreted_serve_string_list(fresh_lines),
        reuse_lines: interpreted_serve_string_list(reuse_lines),
        arms: crate::v1_interpreter::str_value(arms),
        boot1: interpreted_serve_boot_readings(boot1, cost),
        boot2: interpreted_serve_boot_readings(boot2, cost),
        kib: carried / 1024,
    }
}

#[allow(clippy::too_many_arguments)]
fn interpreted_serve_judge_args(
    kind: InterpretedServeProbeKind,
    entry: &str,
    case: &str,
    corpus: &InterpretedServeReaderCorpus,
    memo_retained: i64,
) -> Vec<(Option<String>, crate::v1_interpreter::Value)> {
    let cost = kind == InterpretedServeProbeKind::RestartCost;
    let mut args: Vec<(Option<String>, crate::v1_interpreter::Value)> = Vec::new();
    for (name, value) in [
        ("entry", crate::v1_interpreter::str_value(entry)),
        ("requests", corpus.requests.clone()),
        ("boot1_statuses", corpus.boot1.statuses.clone()),
        ("boot1_bodies", corpus.boot1.bodies.clone()),
        ("boot1_identities", corpus.boot1.identities.clone()),
        (
            "boot1_reread_statuses",
            corpus.boot1.reread_statuses.clone(),
        ),
        ("boot1_reread_bodies", corpus.boot1.reread_bodies.clone()),
        (
            "boot1_reread_identities",
            corpus.boot1.reread_identities.clone(),
        ),
        ("boot1_receipt", corpus.boot1.receipt.clone()),
    ] {
        args.push((Some(name.to_string()), value));
    }
    if cost {
        args.push((
            Some("boot1_measurements".to_string()),
            corpus
                .boot1
                .measurements
                .clone()
                .unwrap_or_else(|| crate::v1_interpreter::list_value(Vec::new())),
        ));
    }
    for (name, value) in [
        ("boot2_statuses", corpus.boot2.statuses.clone()),
        ("boot2_bodies", corpus.boot2.bodies.clone()),
        ("boot2_identities", corpus.boot2.identities.clone()),
        (
            "boot2_reread_statuses",
            corpus.boot2.reread_statuses.clone(),
        ),
        ("boot2_reread_bodies", corpus.boot2.reread_bodies.clone()),
        (
            "boot2_reread_identities",
            corpus.boot2.reread_identities.clone(),
        ),
        ("boot2_receipt", corpus.boot2.receipt.clone()),
    ] {
        args.push((Some(name.to_string()), value));
    }
    if cost {
        args.push((
            Some("boot2_measurements".to_string()),
            corpus
                .boot2
                .measurements
                .clone()
                .unwrap_or_else(|| crate::v1_interpreter::list_value(Vec::new())),
        ));
        args.push((
            Some("case".to_string()),
            crate::v1_interpreter::str_value(case),
        ));
    }
    for (name, value) in [
        ("fresh_lines", corpus.fresh_lines.clone()),
        ("reuse_lines", corpus.reuse_lines.clone()),
        ("arms", corpus.arms.clone()),
    ] {
        args.push((Some(name.to_string()), value));
    }
    args.push((
        Some("interp_memo_retained".to_string()),
        crate::v1_interpreter::Value::Int(memo_retained),
    ));
    args
}

fn interpreted_serve_report_args(
    kind: InterpretedServeProbeKind,
    corpus: &InterpretedServeReaderCorpus,
) -> Vec<(Option<String>, crate::v1_interpreter::Value)> {
    let cost = kind == InterpretedServeProbeKind::RestartCost;
    let mut args: Vec<(Option<String>, crate::v1_interpreter::Value)> = Vec::new();
    for (name, value) in [
        ("requests", corpus.requests.clone()),
        ("boot1_statuses", corpus.boot1.statuses.clone()),
        ("boot1_bodies", corpus.boot1.bodies.clone()),
        ("boot1_identities", corpus.boot1.identities.clone()),
        (
            "boot1_reread_statuses",
            corpus.boot1.reread_statuses.clone(),
        ),
        ("boot1_reread_bodies", corpus.boot1.reread_bodies.clone()),
        (
            "boot1_reread_identities",
            corpus.boot1.reread_identities.clone(),
        ),
        ("boot2_statuses", corpus.boot2.statuses.clone()),
        ("boot2_bodies", corpus.boot2.bodies.clone()),
        ("boot2_identities", corpus.boot2.identities.clone()),
        (
            "boot2_reread_statuses",
            corpus.boot2.reread_statuses.clone(),
        ),
        ("boot2_reread_bodies", corpus.boot2.reread_bodies.clone()),
        (
            "boot2_reread_identities",
            corpus.boot2.reread_identities.clone(),
        ),
    ] {
        args.push((Some(name.to_string()), value));
    }
    if cost {
        for (name, value) in [
            (
                "boot1_measurements",
                corpus
                    .boot1
                    .measurements
                    .clone()
                    .unwrap_or_else(|| crate::v1_interpreter::list_value(Vec::new())),
            ),
            (
                "boot2_measurements",
                corpus
                    .boot2
                    .measurements
                    .clone()
                    .unwrap_or_else(|| crate::v1_interpreter::list_value(Vec::new())),
            ),
            ("boot1_receipt", corpus.boot1.receipt.clone()),
            ("boot2_receipt", corpus.boot2.receipt.clone()),
            ("arms", corpus.arms.clone()),
        ] {
            args.push((Some(name.to_string()), value));
        }
    }
    args
}

fn read_interpreted_serve_binding(
    entry: &str,
    case: &str,
) -> Result<InterpretedServeBindingRead, String> {
    const BINDINGS: &str = "dag/gunbc/instrument_targets.dag";
    const READER: &str = "interpreted_serve_probe_reader_for_entry";
    const DEADLINE: &str = "interpreted_serve_probe_admit_deadline_ms_for_entry";
    const JUDGE: &str = "interpreted_serve_probe_judge_for_entry";
    const REPORT: &str = "interpreted_serve_probe_report_for_entry";
    const KIND: &str = "interpreted_serve_probe_kind_for_entry";
    let roots = cli_run::default_source_roots();
    let (_, ctx, _) = cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(BINDINGS),
        &[READER, DEADLINE, JUDGE, REPORT, KIND],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    )
    .map_err(|cause| format!("resolve failed for {BINDINGS}: {cause}"))?;
    let ask = |function: &str| -> Result<crate::v1_interpreter::Value, String> {
        crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            function,
            &[
                (
                    Some("entry".to_string()),
                    crate::v1_interpreter::str_value(entry),
                ),
                (
                    Some("case".to_string()),
                    crate::v1_interpreter::str_value(case),
                ),
            ],
        )
        .map_err(|cause| format!("{BINDINGS} {function} failed: {cause}"))
    };

    let reader_value = ask(READER)?;
    let reader = match present_value(&ctx, &reader_value) {
        Some(crate::v1_interpreter::Value::Str(s)) => s.to_string(),
        _ => {
            return Err(format!(
                "no InterpretedServeProgramProducer binding names the entry {entry} for the case {case}"
            ))
        }
    };
    let deadline_value = ask(DEADLINE)?;
    let admit_deadline_ms = match present_value(&ctx, &deadline_value) {
        Some(crate::v1_interpreter::Value::Int(ms)) => *ms,
        _ => return Err(format!("the binding names no boot budget for {entry}")),
    };
    if admit_deadline_ms <= 0 {
        return Err(format!(
            "the binding's boot budget for {entry} is not positive"
        ));
    }
    let named = |function: &str, what: &str| -> Result<String, String> {
        match present_value(&ctx, &ask(function)?) {
            Some(crate::v1_interpreter::Value::Str(s)) if !s.is_empty() => Ok(s.to_string()),
            _ => Err(format!(
                "the binding for {entry} under the case {case} names no {what} (asked {function})"
            )),
        }
    };
    let judge = named(JUDGE, "judge function")?;
    let report = named(REPORT, "report function")?;
    let kind = match named(KIND, "probe kind")?.as_str() {
        "interpreted-serve-parity" => InterpretedServeProbeKind::Parity,
        "interpreted-serve-restart-cost" => InterpretedServeProbeKind::RestartCost,
        other => {
            return Err(format!(
                "the binding for {entry} under the case {case} names the probe kind `{other}`, which is not one of the kinds the host builds an argument set for"
            ))
        }
    };
    Ok(InterpretedServeBindingRead {
        reader,
        admit_deadline_ms: admit_deadline_ms as u64,
        judge,
        report,
        kind,
    })
}

/// THE INTERPRETED SERVE PROGRAM PRODUCER: start the entry's OWN door -- `gunbc run` of its admit
/// function, the handler and budgets the reader names, an OS-chosen loopback listener -- over one
/// staged store directory, twice, and hand the bytes to that reader's judgment (the model is
/// gunbc.interpreted_serve_parity_probe_plan; the reader is the binding row's). The host decides
/// nothing: the reader module, budgets, roots, handler, requests, receipt lines and the announcement
/// contract all come from the reader, and the answer-or-refusal is its `ProcessExit`, classified
/// through the same classifier the claim and native producers use.
///
/// THE ARMS. The staged directory holds a copy of THIS binary and the modeled store beside it
/// (`cli_run::resolved_program_store::store_root_beside`, no flag and no environment fact involved).
/// The first boot finds the store empty, resolves, commits an entry, and answers; the second boots
/// the same copy from the same store and must answer the same bytes while its receipt says it reused
/// and paid neither resolve nor typing. Only the reader decides whether that is so; the host carries.
///
/// WHY A COPY AND A FRESH DIRECTORY. The store is keyed by closure content, seed build and scope, and
/// located beside the binary -- so an instrument that reused the running binary's own neighbourhood
/// would race every other run of this image, and an arm that accidentally inherited a committed entry
/// would be judged on a store it never filled. A fresh directory per run is the only honest starting
/// state for "the first start commits, the restart reuses".
fn run_interpreted_serve_program(entry: &'static str, case: &'static str) -> InvocationOutcome {
    let label_name = "interpreted-serve";
    // A READER PROJECTION THAT WILL NOT ANSWER IS A REFUSAL OF THIS RUN, located by the projection's
    // own name: the host holds no default and guesses at no name, budget or request.
    macro_rules! need {
        ($result:expr) => {
            match $result {
                Ok(value) => value,
                Err(cause) => {
                    return InvocationOutcome {
                        termination: Termination::Refused,
                        message: format!("{label_name}: {cause}"),
                    }
                }
            }
        };
    }
    if let Err(e) = std::env::set_current_dir(cli_run::workspace_root()) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: refused: could not anchor at the workspace root: {e}"),
        };
    }
    let InterpretedServeBindingRead {
        reader,
        admit_deadline_ms,
        judge,
        report,
        kind,
    } = match read_interpreted_serve_binding(entry, case) {
        Ok(read) => read,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!("{label_name}: the binding row is unreadable: {cause}"),
            }
        }
    };
    #[allow(non_snake_case)]
    let READER: &str = reader.as_str();
    let judge_name = judge.as_str();
    let report_name = report.as_str();
    const ADMIT: &str = "interpreted_serve_probe_admit_fn_for_entry";
    const HANDLER: &str = "interpreted_serve_probe_handler_for_entry";
    const HANDLER_MODULE: &str = "interpreted_serve_probe_handler_module_for_entry";
    const ROOTS: &str = "interpreted_serve_probe_source_roots_for_entry";
    const CPU: &str = "interpreted_serve_probe_cpu_limit_ms_for_entry";
    const WALL: &str = "interpreted_serve_probe_wall_limit_ms_for_entry";
    const REVISION: &str = "interpreted_serve_probe_release_revision";
    const REQUESTS: &str = "interpreted_serve_probe_requests_for_entry";
    const FRESH: &str = "interpreted_serve_probe_fresh_receipt_lines";
    const REUSE: &str = "interpreted_serve_probe_reuse_receipt_lines";
    const ANN_PREFIX: &str = "interpreted_serve_probe_announcement_prefix";
    const ANN_SUFFIX: &str = "interpreted_serve_probe_announcement_suffix";
    // WHAT THE READER OWES THE COVERAGE OF THE MOUNTED TABLE: the parameterised templates whose subject it
    // binds, the source document each subject is read from, the bound path itself, the line that explains a
    // subject that could not be read, one disposition row per mounted row, the summary sentence, and the
    // sentence saying which door an arm's receipt came from.
    const SUBJECT_TEMPLATES: &str = "interpreted_serve_probe_subject_templates_for_entry";
    const SUBJECT_SOURCE: &str = "interpreted_serve_probe_subject_source_for_template";
    const SUBJECT_OF: &str = "interpreted_serve_probe_subject_of";
    const SUBJECT_REFUSAL: &str = "interpreted_serve_probe_subject_refusal";
    const DISPOSITION_ROWS: &str = "interpreted_serve_probe_disposition_rows";
    const COVERAGE: &str = "interpreted_serve_probe_coverage_summary";
    const ARM_ATTRIBUTION: &str = "interpreted_serve_probe_receipt_attribution";
    // WHAT THE INSTRUMENT SAYS ABOUT ONE CASE IT SENT, statuses and all: composed by the reader, because
    // what a status means (a matched unauthenticated refusal is refusal-case coverage, not the ledger's
    // answer) is the instrument's judgment and not the host's.
    const CASE_ROW: &str = "interpreted_serve_probe_case_row";
    const READY_ROUTE: &str = "interpreted_serve_probe_ready_route_for_entry";
    const IDLE_WAIT: &str = "interpreted_serve_probe_idle_wait_ms";
    const SAMPLING_METHOD: &str = "interpreted_serve_probe_sampling_method";
    // THE READER'S OWN ACCOUNT, loaded beside its judgment. The host prints what the reader accepted; a
    let roots = cli_run::default_source_roots();
    let (_, ctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(READER),
        &[
            ADMIT,
            HANDLER,
            HANDLER_MODULE,
            ROOTS,
            CPU,
            WALL,
            REVISION,
            REQUESTS,
            FRESH,
            REUSE,
            ANN_PREFIX,
            ANN_SUFFIX,
            judge_name,
            report_name,
            SUBJECT_TEMPLATES,
            SUBJECT_SOURCE,
            SUBJECT_OF,
            SUBJECT_REFUSAL,
            DISPOSITION_ROWS,
            COVERAGE,
            ARM_ATTRIBUTION,
            CASE_ROW,
            READY_ROUTE,
            IDLE_WAIT,
            SAMPLING_METHOD,
        ],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(resolved) => resolved,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: resolve failed for {READER}: {cause}"),
            };
        }
    };
    let text = |value: &crate::v1_interpreter::Value| -> Option<String> {
        match value {
            crate::v1_interpreter::Value::Str(s) => Some(s.to_string()),
            _ => None,
        }
    };
    let ask_entry = |function: &str| -> Result<crate::v1_interpreter::Value, String> {
        crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            function,
            &[(
                Some("entry".to_string()),
                crate::v1_interpreter::str_value(entry),
            )],
        )
        .map_err(|cause| format!("{label_name}: {READER} {function} failed: {cause}"))
    };
    let ask_plain = |function: &str| -> Result<crate::v1_interpreter::Value, String> {
        crate::v1_interpreter::run_in_context_with_args(&ctx, function, &[])
            .map_err(|cause| format!("{label_name}: {READER} {function} failed: {cause}"))
    };
    // A READER FUNCTION THAT TAKES ONE ARGUMENT, then three: the template a subject is bound for, and the
    // door and store an arm's receipt came from. The argument NAMES are the reader's own -- the host passes
    // bytes by the name the reader declares them under, as it does for every other reader call.
    let ask_one_arg =
        |function: &str, argument: &str| -> Result<crate::v1_interpreter::Value, String> {
            crate::v1_interpreter::run_in_context_with_args(
                &ctx,
                function,
                &[(
                    Some("template".to_string()),
                    crate::v1_interpreter::str_value(argument),
                )],
            )
            .map_err(|cause| format!("{label_name}: {READER} {function} failed: {cause}"))
        };
    let ask_case_row = |request: &str, status1: i64, status2: i64| -> Result<String, String> {
        match crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            CASE_ROW,
            &[
                (
                    Some("request".to_string()),
                    crate::v1_interpreter::str_value(request),
                ),
                (
                    Some("status1".to_string()),
                    crate::v1_interpreter::Value::Int(status1),
                ),
                (
                    Some("status2".to_string()),
                    crate::v1_interpreter::Value::Int(status2),
                ),
            ],
        ) {
            Ok(value) => match text(&value) {
                Some(line) => Ok(line),
                None => Err(format!(
                    "{label_name}: {READER} {CASE_ROW} answered a non-String for {request}: {value:?}"
                )),
            },
            Err(cause) => Err(format!(
                "{label_name}: {READER} {CASE_ROW} failed for {request}: {cause}"
            )),
        }
    };
    let ask_two = |function: &str,
                   arm: &str,
                   door: &str,
                   store: &str|
     -> Result<crate::v1_interpreter::Value, String> {
        crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            function,
            &[
                (
                    Some("arm".to_string()),
                    crate::v1_interpreter::str_value(arm),
                ),
                (
                    Some("door".to_string()),
                    crate::v1_interpreter::str_value(door),
                ),
                (
                    Some("store".to_string()),
                    crate::v1_interpreter::str_value(store),
                ),
            ],
        )
        .map_err(|cause| format!("{label_name}: {READER} {function} failed: {cause}"))
    };
    let one_string = |value: crate::v1_interpreter::Value, what: &str| -> Result<String, String> {
        text(&value).ok_or(format!("{what} is not a String: {value:?}"))
    };
    let a_string_list =
        |value: crate::v1_interpreter::Value, what: &str| -> Result<Vec<String>, String> {
            match &value {
                crate::v1_interpreter::Value::List(items) => items
                    .iter()
                    .map(|item| text(item).ok_or(format!("{what} carries a non-String: {item:?}")))
                    .collect(),
                other => Err(format!("{what} is not a List: {other:?}")),
            }
        };
    let admit = need!(one_string(need!(ask_entry(ADMIT)), "the admit function"));
    let handler = need!(one_string(need!(ask_entry(HANDLER)), "the handler"));
    let handler_module = need!(one_string(
        need!(ask_entry(HANDLER_MODULE)),
        "the handler module"
    ));
    let serve_roots = need!(a_string_list(need!(ask_entry(ROOTS)), "the source roots"));
    if serve_roots.is_empty() {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: {READER} names no source root for {entry}"),
        };
    }
    let cpu_limit_ms = match need!(ask_entry(CPU)) {
        crate::v1_interpreter::Value::Int(n) => n,
        other => {
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!("{label_name}: the cpu budget is not an Int: {other:?}"),
            }
        }
    };
    let wall_limit_ms = match need!(ask_entry(WALL)) {
        crate::v1_interpreter::Value::Int(n) => n,
        other => {
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!("{label_name}: the wall budget is not an Int: {other:?}"),
            }
        }
    };
    let release_revision = need!(one_string(
        need!(ask_plain(REVISION)),
        "the release revision"
    ));
    let requests = need!(a_string_list(need!(ask_entry(REQUESTS)), "the requests"));
    if requests.is_empty() {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: {READER} names no request for {entry}: a boot that answers nothing is not evidence of anything, and an equality between two silences least of all"),
        };
    }
    let ready_route = need!(one_string(
        need!(ask_entry(READY_ROUTE)),
        "the readiness route"
    ));
    if !requests.iter().any(|p| p == &ready_route) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: {READER} names {ready_route} as the readiness route for {entry}, and that route is not among the requests this instrument compares: the reading would be taken somewhere no verdict reaches"),
        };
    }
    let idle_wait_ms = match need!(ask_plain(IDLE_WAIT)) {
        crate::v1_interpreter::Value::Int(n) if n > 0 => n as u64,
        other => {
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!("{label_name}: {READER} names no positive idle wait for the resting sample: a resident set is read after a stated pause or not at all, and the pause is {other:?}"),
            }
        }
    };
    let sampling_method = need!(one_string(
        need!(ask_plain(SAMPLING_METHOD)),
        "the sampling method"
    ));
    let fresh_lines = need!(a_string_list(
        need!(ask_plain(FRESH)),
        "the fresh receipt lines"
    ));
    let reuse_lines = need!(a_string_list(
        need!(ask_plain(REUSE)),
        "the reuse receipt lines"
    ));
    let announce_prefix = need!(one_string(
        need!(ask_plain(ANN_PREFIX)),
        "the announcement prefix"
    ));
    let announce_suffix = match crate::v1_interpreter::run_in_context_with_args(
        &ctx,
        ANN_SUFFIX,
        &[
            (
                Some("handler_module".to_string()),
                crate::v1_interpreter::str_value(&handler_module),
            ),
            (
                Some("handler".to_string()),
                crate::v1_interpreter::str_value(&handler),
            ),
            (
                Some("release_revision".to_string()),
                crate::v1_interpreter::str_value(&release_revision),
            ),
            (
                Some("cpu_limit_ms".to_string()),
                crate::v1_interpreter::Value::Int(cpu_limit_ms),
            ),
            (
                Some("wall_limit_ms".to_string()),
                crate::v1_interpreter::Value::Int(wall_limit_ms),
            ),
        ],
    ) {
        Ok(value) => match one_string(value, "the announcement suffix") {
            Ok(suffix) => suffix,
            Err(cause) => {
                return InvocationOutcome {
                    termination: Termination::SubjectUnreached,
                    message: format!("{label_name}: {READER} {ANN_SUFFIX} failed: {cause}"),
                }
            }
        },
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: {READER} {ANN_SUFFIX} failed: {cause}"),
            }
        }
    };

    // THE STAGED ARM: this image's own bytes, copied, with the modeled store beside it. A copy, not
    // the running binary itself: the store lives beside the binary, and the arms must not touch any
    // store this image's neighbourhood happens to already hold.
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let stage_dir = std::path::PathBuf::from(format!(
        "/tmp/gunbc-interpreted-serve-parity-{}-{nanos}",
        std::process::id()
    ));
    let refuse_stage = |cause: std::io::Error| InvocationOutcome {
        termination: Termination::Refused,
        message: format!(
            "{label_name}: refused: could not stage the door at {}: {cause}",
            stage_dir.display()
        ),
    };
    // THE GUARD IS TAKEN BY AN EXCLUSIVE CREATE, so ownership is a fact and not a name: a refusal hands
    // back no guard, and nothing from here on can reach a directory this invocation never acquired.
    let stage = match InterpretedServeStage::take(stage_dir.clone()) {
        Ok(stage) => stage,
        Err(cause) => return refuse_stage(cause),
    };
    let staged_exe = match stage.stage_binary() {
        Ok(staged) => staged,
        Err(cause) => return refuse_stage(cause),
    };

    let mut argv: Vec<String> = vec!["run".to_string()];
    for root in &serve_roots {
        argv.push("--source-root".to_string());
        argv.push(root.clone());
    }
    argv.extend(
        [
            "--entry".to_string(),
            entry.to_string(),
            "--function".to_string(),
            admit.clone(),
            "--arg".to_string(),
            format!("handler={handler}"),
            "--arg".to_string(),
            "listener=tcp:127.0.0.1:0".to_string(),
            "--arg".to_string(),
            format!("release_revision={release_revision}"),
            "--arg".to_string(),
            format!("cpu_limit_ms={cpu_limit_ms}"),
            "--arg".to_string(),
            format!("wall_limit_ms={wall_limit_ms}"),
        ]
        .into_iter(),
    );

    // THE SUBJECTS, BOUND ONCE. The plain cases are asked of both arms as the mounted table orders them;
    // then the FIRST arm's own answer to a subject's source document is handed to the reader, which decides
    // what an existing subject is and what the bound path is. That one bound path -- never a per-boot choice
    // -- goes to both arms. When the reader cannot read a subject from what the door served, nothing is
    // invented: the template stays unrun, and the reader's own refusal line says which document it read, for
    // which member, who owes it and what releases it.
    let store_note = match cli_run::resolved_program_store::store_root_beside(&staged_exe) {
        Some(store) => store.display().to_string(),
        None => "(no parent directory beside the staged door)".to_string(),
    };
    let door_store = match cli_run::resolved_program_store::store_root_beside(&staged_exe) {
        Some(store) => store.display().to_string(),
        None => {
            let _ = std::fs::remove_dir_all(&stage_dir);
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!(
                    "{label_name}: refused: the staged door at {} has no store directory beside it, so its \
                     readings could not be attributed to one store",
                    staged_exe.display()
                ),
            };
        }
    };
    let door_note = staged_exe.display().to_string();
    let templates = need!(a_string_list(
        need!(ask_entry(SUBJECT_TEMPLATES)),
        "the parameterised templates"
    ));
    let attribution1 = need!(one_string(
        need!(ask_two(
            ARM_ATTRIBUTION,
            "the fresh start",
            &door_note,
            &store_note
        )),
        "the first arm's receipt attribution"
    ));
    let mut door1 = match interpreted_serve_door_start(
        &staged_exe,
        &argv,
        admit_deadline_ms,
        &announce_prefix,
        &announce_suffix,
    ) {
        Ok(door) => door,
        Err(outcome) => {
            return outcome;
        }
    };
    if let Err(outcome) = door1.measure(
        &ready_route,
        admit_deadline_ms,
        idle_wait_ms,
        &staged_exe,
        &door_store,
        &release_revision,
        &sampling_method,
    ) {
        let _ = std::fs::remove_dir_all(&stage_dir);
        return outcome;
    }
    if let Err(outcome) = door1.send(&requests, false) {
        return outcome;
    }
    let mut bound: Vec<String> = Vec::new();
    // ONE ROW PER TEMPLATE, handed to the reader with the disposition request: `{template}|{path}` when the
    // subject was read from a document this arm fetched, `{template}|` when the served state carried no
    // subject of the right kind. The reader's disposition row for a compared-subject case is written from
    // THIS and nothing else, so the report cannot say a case was compared and also that it could not be
    // bound -- which is what the two independent derivations did on srv1 on 2026-12-13.
    let mut binding_rows: Vec<String> = Vec::new();
    for template in &templates {
        let source = match one_string(
            need!(ask_one_arg(SUBJECT_SOURCE, template)),
            "the subject's source route",
        ) {
            Ok(source) => source,
            Err(cause) => {
                return InvocationOutcome {
                    termination: Termination::Refused,
                    message: format!("{label_name}: {cause}"),
                };
            }
        };
        let body_at = requests.iter().position(|p| *p == source);
        let answer = match body_at {
            Some(index) => door1.bodies.get(index).cloned(),
            None => None,
        };
        match answer {
            None => binding_rows.push(format!("{template}|")),
            Some(body) => {
                let binding = crate::v1_interpreter::run_in_context_with_args(
                    &ctx,
                    SUBJECT_OF,
                    &[
                        (
                            Some("template".to_string()),
                            crate::v1_interpreter::str_value(template),
                        ),
                        (
                            Some("body".to_string()),
                            crate::v1_interpreter::str_value(&body),
                        ),
                    ],
                );
                match binding {
                    Err(cause) => {
                        return InvocationOutcome {
                            termination: Termination::Refused,
                            message: format!(
                                "{label_name}: {READER} {SUBJECT_OF} failed for {template}: {cause}"
                            ),
                        };
                    }
                    Ok(value) => match present_value(&ctx, &value).and_then(|v| text(v)) {
                        Some(path) => {
                            bound.push(path.clone());
                            binding_rows.push(format!("{template}|{path}"));
                        }
                        None => binding_rows.push(format!("{template}|")),
                    },
                }
            }
        }
    }
    if let Err(outcome) = door1.send(&bound, false) {
        return outcome;
    }
    let requests: Vec<String> = requests
        .iter()
        .cloned()
        .chain(bound.iter().cloned())
        .collect();
    let attribution2 = need!(one_string(
        need!(ask_two(
            ARM_ATTRIBUTION,
            "the stored product",
            &door_note,
            &store_note
        )),
        "the second arm's receipt attribution"
    ));
    // THE SECOND DOOR IS STARTED WHILE THE FIRST IS STILL ANSWERING, and neither is closed before the
    // reader's ruling has had its second pass. This replaces a one-breath boot -- start, ask every route,
    // kill -- that forced the close through the door's ordering law (the announcement is read from a pipe
    // drained as it fills, so `finish` still kills before it joins and `Drop` still reaps every early
    // way out; none of that moved). The overlap exists because a record surface can be rewritten between
    // the arms by a writer this instrument does not own -- the lab's own belt tick -- and a case whose
    // record version moved must be asked again, back to back, on BOTH doors. A door the run has already
    // killed cannot be asked again. The bound is door 1's resident set at rest plus door 2's peak across
    // its boot plus the orchestrator, and no high-water mark of a door is measured, so it is an estimate;
    // a machine under the scope OOM-kills the line (rc 137), which is loud, reaps through the same Drops,
    // and writes nothing. The requests are still exchanged one arm at a time and every answer is compared
    // only after both boots are finished: which arm answered when changes what was asked, not what the
    // reader sees.
    let mut door2 = match interpreted_serve_door_start(
        &staged_exe,
        &argv,
        admit_deadline_ms,
        &announce_prefix,
        &announce_suffix,
    ) {
        Ok(door) => door,
        Err(outcome) => {
            return outcome;
        }
    };
    if let Err(outcome) = door2.measure(
        &ready_route,
        admit_deadline_ms,
        idle_wait_ms,
        &staged_exe,
        &door_store,
        &release_revision,
        &sampling_method,
    ) {
        return outcome;
    }
    if let Err(outcome) = door2.send(&requests, false) {
        return outcome;
    }
    // THE RE-READ, WHICH THE HOST RUNS BLIND. One pass over the requests: where the two arms' recorded
    // version headers for the same case disagree, that one case is asked again, back to back, on both
    // doors, once. The host never compares bodies, never decides what a disagreement means and never
    // skips the pass on a hunch: it re-reads exactly the cases whose WIRES said different things, and
    // hands both passes to the reader untouched. A transport failure mid-re-read is the same
    // SUBJECT-UNREACHED as one mid-exchange -- an answer that never completed cannot be evidence.
    if let Err(outcome) = interpreted_serve_reread_pass(&mut door1, &mut door2, &requests) {
        return outcome;
    }
    let boot2 = door2.finish();
    let boot1 = door1.finish();
    // THE DISPOSITION ROWS, AND NOTHING ELSE, SAY WHAT EACH CASE WAS. The reader writes a compared-subject
    // row from the host's own binding result (one `{template}|{path}` row per template, `{template}|` when no
    // subject of the right kind was served), so a case is reported as compared exactly when a path was bound
    // and sent to both arms, and as NOT RUN exactly when it was not -- the two independent derivations that
    // contradicted each other on srv1 (2026-12-13) are gone with this argument.
    let disposition_rows = need!(a_string_list(
        need!(crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            DISPOSITION_ROWS,
            &[
                (
                    Some("entry".to_string()),
                    crate::v1_interpreter::str_value(entry),
                ),
                (
                    Some("bound".to_string()),
                    crate::v1_interpreter::list_value(
                        binding_rows
                            .iter()
                            .map(|r| crate::v1_interpreter::str_value(r))
                            .collect::<Vec<_>>(),
                    ),
                ),
            ],
        )
        .map_err(|cause| format!("{READER} {DISPOSITION_ROWS} failed: {cause}"))),
        "the disposition rows"
    ));
    let coverage = need!(one_string(
        need!(ask_entry(COVERAGE)),
        "the coverage summary"
    ));

    // HAND THE BYTES TO THE READER. The host compares nothing: the reader's ProcessExit, classified
    // through the same classifier as every other instrument, is the verdict.
    // WHAT EACH ARM RAN ON, in the host's own words: the one staged door both arms started and the
    // one resolved-program store they share. These are the only files this instrument put in place, so
    // anything else a route reads while answering -- an instance's receipts dir, an event-log snapshot
    // -- is the model's state, shared by the two arms and not staged by this instrument. The reader
    // carries the string into a disagreement's verdict and never compares it.
    let arms = match cli_run::resolved_program_store::store_root_beside(&staged_exe) {
        Some(store) => format!(
            "both arms ran the staged door {} with the resolved-program store {} (the only state this instrument staged)",
            staged_exe.display(),
            store.display()
        ),
        None => format!(
            "both arms ran the staged door {} (its store has no parent directory)",
            staged_exe.display()
        ),
    };
    let corpus = interpreted_serve_reader_corpus(
        kind,
        &requests,
        &boot1,
        &boot2,
        &fresh_lines,
        &reuse_lines,
        &arms,
    );
    let interp_memo_retained = interpreted_serve_reader_frame_exit(&ctx, "judge-entry", &corpus);
    let judgment = crate::v1_interpreter::run_in_context_with_args(
        &ctx,
        judge_name,
        &interpreted_serve_judge_args(kind, entry, case, &corpus, interp_memo_retained),
    );
    let standing = match judgment {
        Ok(value) => cli_run::classify_exit(&value, &ctx),
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: the probe reader failed: {cause}"),
            }
        }
    };
    let (termination, verdict) = match standing {
        cli_run::ExitClass::Success => (Termination::ObservationHeld, "held".to_string()),
        cli_run::ExitClass::Failure { code: 1, reason } => (
            Termination::ObservationDidNotHold,
            reason.unwrap_or_else(|| "not held".to_string()),
        ),
        cli_run::ExitClass::Failure { reason, .. } => (
            Termination::SubjectUnreached,
            reason.unwrap_or_else(|| "no observation".to_string()),
        ),
        cli_run::ExitClass::NotProcessExit { type_name } => (
            Termination::Refused,
            format!("the probe reader returned `{type_name}`, not a ProcessExit"),
        ),
    };
    let _ = interpreted_serve_reader_frame_exit(&ctx, "after-judgment", &corpus);
    // THE REPORT FRAME BORROWS THE PROVIDER, IT DOES NOT TAKE IT. The reader's report fold is
    // entered ONCE, and every step of it is entered with arguments no earlier step used -- its own
    // index, its own note list, its own arm -- so an entry it admits can never be served: the
    // memo's own test for serving is "have I seen these arguments", and on this fold it never has.
    // Retention with no possible consumer is not a share, so this frame runs with the eval-frame
    // provider off through the modelled realisation switch (v1_interpreter.rs
    // set_eval_call_memo_enabled: "Values are identical either way"), and restores what it found
    // instead of forcing the provider on for a suite that had pinned it off.
    let memo_was_enabled = crate::v1_interpreter::eval_call_memo_enabled(&ctx);
    crate::v1_interpreter::set_eval_call_memo_enabled(&ctx, false);
    let report = interpreted_serve_accepted_report(&ctx, report_name, kind, &corpus);
    crate::v1_interpreter::set_eval_call_memo_enabled(&ctx, memo_was_enabled);
    let report_note = if report.is_empty() {
        String::new()
    } else {
        format!("\n  accepted by the reader: {report}")
    };
    let _ = interpreted_serve_reader_frame_exit(&ctx, "after-report", &corpus);
    // WHAT THE INSTRUMENT SAYS ABOUT ITS OWN COVERAGE, in the reader's words: the arm each receipt came from,
    // one disposition row per row of the mounted table, the subjects that could not be bound and why, and the
    // summary that says coverage is partial and where the deferred cases are named. These are printed whether
    // the verdict held or not: a green that does not say what it did not ask is not evidence of coverage.
    let mut coverage_lines: Vec<String> = Vec::new();
    let mut row_refusals: Vec<String> = Vec::new();
    let mut rows_asked: usize = 0;
    // ONE LINE PER CASE THE ARM SENT, with the status each arm answered: a green that only says "the arms
    // agreed" does not show WHAT it asked, and a matched 401 would otherwise read as coverage of a route
    // the arm never had a principal for.
    for (index, path) in requests.iter().enumerate() {
        if let (Some(status1), Some(status2)) = (
            boot1.statuses.get(index).copied(),
            boot2.statuses.get(index).copied(),
        ) {
            rows_asked += 1;
            match ask_case_row(path, status1, status2) {
                Ok(line) => coverage_lines.push(line),
                Err(cause) => row_refusals.push(cause),
            }
        }
    }
    let _ = interpreted_serve_reader_frame_exit(&ctx, "after-case-rows", &corpus);
    if !row_refusals.is_empty() {
        return InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: format!(
                "{label_name}: {READER} {CASE_ROW} gave no line for {} of {} cases -- {verdict}{report_note}\n  {}",
                row_refusals.len(),
                rows_asked,
                row_refusals.join("\n  "),
            ),
        };
    }
    coverage_lines.push(attribution1);
    coverage_lines.push(attribution2);
    coverage_lines.extend(disposition_rows.iter().cloned());
    coverage_lines.push(coverage);
    let coverage_note = coverage_lines
        .iter()
        .map(|line| format!("\n  {line}"))
        .collect::<Vec<_>>()
        .join("");
    InvocationOutcome {
        termination,
        message: format!(
            "{label_name}: entry={entry} reader={READER} arms=2 requests={} boot1=\"{}\" boot2=\"{}\" -- {verdict}{report_note}{coverage_note}",
            requests.len(),
            boot1.announcement,
            boot2.announcement,
        ),
    }
}

/// THE READER'S OWN WORDS ON ANY EXCEPTION IT ACCEPTED. A verdict is a `ProcessExit`, and a held verdict
/// carries no text -- only a failure does -- so the instrument asks the reader (the same module, the same
/// predicate) what it accepted and prints the answer verbatim. The host decides nothing here: an empty
/// string means the reader accepted nothing, and a failure to ask is printed as a failure rather than passed
/// off as silence, because a missing sentence about an accepted exception is how a route difference would
/// come to look like ordinary parity.
/// CLOSE A READER FRAME. The map is drained because the memo's scope is this frame, not the ctx
/// (gunbc.design_argument::demand_before_materialization: the memo is the provider and the frame is
/// its scope). The row prints the map's length BEFORE the drain as well as after it: after the drain
/// it is always 0 and can only certify that the frame closed, while before the drain it is the number
/// of entries the frame itself filled -- the mid-frame peak, which is what an arm that died inside one
/// frame could not otherwise say. `peak_rss_kib` is the process high-water mark, read by the same
/// /proc reader the door's footprint uses, so the row says what the frame cost to hold and not only
/// what it called.
fn interpreted_serve_reader_frame_exit(
    ctx: &crate::v1_interpreter::InterpContext,
    frame: &str,
    corpus: &InterpretedServeReaderCorpus,
) -> i64 {
    let (hits, misses, overflow) = crate::v1_interpreter::eval_call_memo_counters(ctx);
    let entries_reached = crate::v1_interpreter::eval_call_memo_entries(ctx) as i64;
    // EVERY STORE THAT CAN OUTLIVE A FRAME, READ AT THE BOUNDARY. Three providers keep values alive
    // past the call that produced them, and only the first is drained by this frame: the eval-frame
    // memo, the allocation-keyed memo -- which carries its own byte accounting and refuses at its
    // budget -- and the thread-local cross-claim tier. A frame that grows while the eval-frame memo
    // reads zero is naming one of the other two, and this row says which, so the attribution comes
    // from the instrument's own counters instead of a sampler guessing from outside the process.
    let (
        ak_entries,
        _ak_hits,
        _ak_misses,
        _ak_stale_refusals,
        ak_stores,
        _ak_entry_cap_refusals,
        ak_byte_budget_refusals,
        _ak_non_portable_stores,
        ak_bytes,
    ) = ctx.allocation_keyed_memo_counts();
    let (cross_claim_stores, cross_claim_overflow) =
        crate::v1_interpreter::cross_claim_pure_memo_counts();
    crate::v1_interpreter::eval_call_memo_frame_exit(ctx);
    let retained = crate::v1_interpreter::eval_call_memo_entries(ctx) as i64;
    let peak_rss_kib = interpreted_serve_status_kib(std::process::id(), "VmHWM").unwrap_or(0);
    eprintln!(
        "interp_memo frame={frame} hits={hits} misses={misses} overflow={overflow} interp_memo_entries_reached={entries_reached} interp_memo_retained={retained} peak_rss_kib={peak_rss_kib} corpus_kib={} ak_memo_entries={ak_entries} ak_memo_bytes={ak_bytes} ak_memo_stores={ak_stores} ak_refused_byte_budget={ak_byte_budget_refusals} cross_claim_stores={cross_claim_stores} cross_claim_overflow={cross_claim_overflow}",
        corpus.kib
    );
    retained
}

fn interpreted_serve_accepted_report(
    ctx: &crate::v1_interpreter::InterpContext,
    report_name: &str,
    kind: InterpretedServeProbeKind,
    corpus: &InterpretedServeReaderCorpus,
) -> String {
    match crate::v1_interpreter::run_in_context_with_args(
        ctx,
        report_name,
        &interpreted_serve_report_args(kind, corpus),
    ) {
        Ok(crate::v1_interpreter::Value::Str(ref text)) => text.to_string(),
        Ok(_) => "<the reader's report answered something other than a String>".to_string(),
        Err(cause) => format!("<the reader's report failed: {cause}>"),
    }
}

/// THE CANNED-BYTE WITNESS FOR THE PARITY INSTRUMENT. The instrument's judgment is one reader
/// function; a working instrument cannot show that its answer discriminates, so this host feeds THAT
/// HOW A READER FUNCTION ANSWERS THE CANNED ARM, in words: a text as written, a list joined by ` | `, a
/// `Present` by the value it carries and an `Absent` as "(absent)". The canned arm prints what the reader
/// computed rather than merely proving it ran, so the canned message carries the same coverage rows, subject
/// templates and case row the real arm prints -- and a reader function that cannot be evaluated is caught by
/// a canned label, not only by the real route that used to be the only one to enter it.
fn render_interpreted_serve_surface_value(
    ctx: &crate::v1_interpreter::InterpContext,
    value: &crate::v1_interpreter::Value,
) -> String {
    // GUARDED AT EVERY LEVEL: this walks a Value's own nesting, and an unguarded walker over value depth is
    // the standing recurring failure mode (gunbc.recurring_failure_mode
    // recursion_over_value_depth_uncounted_by_the_call_limit) -- the build gate refuses one that does not run
    // under the depth guard, so the walk is entered through it exactly as the interpreter's own walkers are.
    crate::v1_interpreter::value_depth_guarded(|| match value {
        crate::v1_interpreter::Value::Str(text) => text.to_string(),
        crate::v1_interpreter::Value::Int(n) => n.to_string(),
        crate::v1_interpreter::Value::List(items) => items
            .iter()
            .map(|item| render_interpreted_serve_surface_value(ctx, item))
            .collect::<Vec<_>>()
            .join(" | "),
        crate::v1_interpreter::Value::Variant { .. } => match present_value(ctx, value) {
            Some(inner) => render_interpreted_serve_surface_value(ctx, inner),
            None => "(absent)".to_string(),
        },
        other => format!("{other:?}"),
    })
}

/// function canned bytes of the two boots -- the same shapes the real boots carry -- and reports held
/// exactly when the judgment answers what the stem expects (`canned_arm_expectation`: 0 held, 1
/// did-not-hold, 2 subject-unreached). No door, no socket, no store: only bytes and the model's rule.
/// The names live in the witness module; the comparison lives only in the reader's judge.
fn run_interpreted_serve_parity_witness(
    entry: &'static str,
    fixture: &'static str,
    case: &'static str,
) -> InvocationOutcome {
    const LABEL_NAME: &str = "interpreted-serve-parity-witness";
    const WITNESS: &str =
        "dag/test/claim/serving/demand_serve_program_image_parity_wet_witness.dag";
    const CANNED: &str = "canned_arm_lines";
    const MEASURED: &str = "canned_arm_measurements";
    const EXPECT: &str = "canned_arm_expectation";
    const NOTE: &str = "canned_arm_note";
    // WHAT THE READER OWES THE COVERAGE OF THE MOUNTED TABLE: the parameterised templates whose subject it
    // binds, the source document each subject is read from, the bound path itself, the line that explains a
    // subject that could not be read, one disposition row per mounted row, the summary sentence, and the
    // sentence saying which door an arm's receipt came from.
    const SUBJECT_TEMPLATES: &str = "interpreted_serve_probe_subject_templates_for_entry";
    const SUBJECT_SOURCE: &str = "interpreted_serve_probe_subject_source_for_template";
    const SUBJECT_OF: &str = "interpreted_serve_probe_subject_of";
    const SUBJECT_REFUSAL: &str = "interpreted_serve_probe_subject_refusal";
    const DISPOSITION_ROWS: &str = "interpreted_serve_probe_disposition_rows";
    const COVERAGE: &str = "interpreted_serve_probe_coverage_summary";
    const ARM_ATTRIBUTION: &str = "interpreted_serve_probe_receipt_attribution";
    // WHAT THE INSTRUMENT SAYS ABOUT ONE CASE IT SENT, statuses and all: composed by the reader, because
    // what a status means (a matched unauthenticated refusal is refusal-case coverage, not the ledger's
    // answer) is the instrument's judgment and not the host's.
    const CASE_ROW: &str = "interpreted_serve_probe_case_row";
    const READY_ROUTE: &str = "interpreted_serve_probe_ready_route_for_entry";
    const IDLE_WAIT: &str = "interpreted_serve_probe_idle_wait_ms";
    const SAMPLING_METHOD: &str = "interpreted_serve_probe_sampling_method";
    let refuse = |cause: String| InvocationOutcome {
        termination: Termination::Refused,
        message: format!("{LABEL_NAME}: refused: {cause}"),
    };
    let unreached = |cause: String| InvocationOutcome {
        termination: Termination::SubjectUnreached,
        message: format!("{LABEL_NAME}: {cause}"),
    };
    let InterpretedServeBindingRead {
        reader,
        judge,
        report,
        kind,
        ..
    } = match read_interpreted_serve_binding(entry, case) {
        Ok(read) => read,
        Err(cause) => return refuse(cause),
    };
    #[allow(non_snake_case)]
    let READER: &str = reader.as_str();
    let judge_name = judge.as_str();
    let report_name = report.as_str();
    let roots = cli_run::default_source_roots();
    let (_, wctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(WITNESS),
        &[CANNED, MEASURED, EXPECT, NOTE],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(resolved) => resolved,
        Err(cause) => return unreached(format!("resolve failed for {WITNESS}: {cause}")),
    };
    let (_, ctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(READER),
        &[
            "interpreted_serve_probe_requests_for_entry",
            "interpreted_serve_probe_fresh_receipt_lines",
            "interpreted_serve_probe_reuse_receipt_lines",
            READY_ROUTE,
            IDLE_WAIT,
            SAMPLING_METHOD,
            judge_name,
            report_name,
            // THE SURFACE THE REAL ARM ENTERS, loaded here too. Resolve type-checks the closures the
            // requested functions reach, so a canned label used to compile five reader functions while the
            // roadmap arm compiles thirteen -- and srv1 found the difference: every canned label HELD at
            // 3258ff52f9f while the roadmap arm died with "method 'case_subject_templates' not found",
            // because that derivation is reached only through the subject templates. A reader branch that
            // only the real route compiles is a hole in the canned coverage, so the canned arm compiles and
            // calls the whole surface now, and a branch that does not compile refuses the canned labels too.
            SUBJECT_TEMPLATES,
            SUBJECT_SOURCE,
            SUBJECT_OF,
            SUBJECT_REFUSAL,
            DISPOSITION_ROWS,
            COVERAGE,
            ARM_ATTRIBUTION,
            CASE_ROW,
        ],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(resolved) => resolved,
        Err(cause) => return unreached(format!("resolve failed for {READER}: {cause}")),
    };
    let ask_witness = |function: &str, extra: Vec<(&str, crate::v1_interpreter::Value)>| {
        let mut args = vec![
            (
                Some("entry".to_string()),
                crate::v1_interpreter::str_value(entry),
            ),
            (
                Some("fixture".to_string()),
                crate::v1_interpreter::str_value(fixture),
            ),
        ];
        args.extend(
            extra
                .into_iter()
                .map(|(name, value)| (Some(name.to_string()), value)),
        );
        crate::v1_interpreter::run_in_context_with_args(&wctx, function, &args)
    };
    let expectation = match ask_witness(EXPECT, vec![]) {
        Ok(crate::v1_interpreter::Value::Int(n)) => n,
        Ok(other) => return refuse(format!("the stem's expectation is not an Int: {other:?}")),
        Err(cause) => return unreached(format!("{WITNESS} {EXPECT} failed: {cause}")),
    };
    // A stem that expects the arms to agree outright names the sentence its reader must have
    // printed; a stem that expects a disagreement names nothing, because which layer refuses
    // first is not its point -- a canned 5xx is caught by the boot's own no-5xx rule before
    // the parity reader sees it, and that is the same instrument refusing.
    let required_note = match ask_witness(NOTE, vec![]) {
        Ok(crate::v1_interpreter::Value::Str(ref text)) => text.trim().to_string(),
        Ok(other) => {
            return refuse(format!(
                "the stem's required sentence is not a String: {other:?}"
            ))
        }
        Err(cause) => return unreached(format!("{WITNESS} {NOTE} failed: {cause}")),
    };
    let required_note = if expectation == 0 {
        required_note
    } else {
        String::new()
    };
    // WHAT THE ARM'S TRANSPORT REFUSED, if it refused: the one sentence the held message has to carry so a
    // run that expected the truncation says WHY it refused and not merely that it did.
    let transport: std::cell::RefCell<Option<String>> = std::cell::RefCell::new(None);
    let sampling_method =
        match crate::v1_interpreter::run_in_context_with_args(&ctx, SAMPLING_METHOD, &[]) {
            Ok(crate::v1_interpreter::Value::Str(ref text)) if !text.trim().is_empty() => {
                text.to_string()
            }
            Ok(other) => {
                return refuse(format!(
                    "the reader's sampling method is not a sentence: {other:?}"
                ))
            }
            Err(cause) => return unreached(format!("{READER} {SAMPLING_METHOD} failed: {cause}")),
        };
    let canned_boot = |arm: &str| -> Result<Option<InterpretedServeBoot>, InvocationOutcome> {
        let canned = match ask_witness(CANNED, vec![("arm", crate::v1_interpreter::str_value(arm))])
        {
            Ok(value) => value,
            Err(cause) => {
                return Err(unreached(format!("{WITNESS} {CANNED} failed: {cause}")));
            }
        };
        let items = match &canned {
            crate::v1_interpreter::Value::List(items) => items.clone(),
            other => return Err(refuse(format!("the canned arm is not a List: {other:?}"))),
        };
        let lines = items
            .iter()
            .map(|item| match item {
                crate::v1_interpreter::Value::Str(line) => Ok(line.to_string()),
                other => Err(refuse(format!("a canned line is not a String: {other:?}"))),
            })
            .collect::<Result<Vec<_>, _>>()?;
        if lines.iter().any(|l| l == "X") {
            return Ok(None);
        }
        // THE TWO PASSES OF AN ARM'S FIXTURE. A fixture states its first pass; where the stem exercises
        // the re-read, a second pass follows a `P` line. A fixture that states no second pass REPLAYS the
        // first -- the mechanical default, so a canned arm reaches the reader in the same shape as a real
        // one whether or not anything was re-read. `H <value>` sets the record-version header the NEXT
        // `S` response carries; that header is written into the raw answer and read back by the ONE
        // framing route, so a canned arm answers under a version exactly as a door does -- no canned
        // side door into the corpus.
        let split = lines
            .iter()
            .position(|line| line == "P")
            .unwrap_or(lines.len());
        let (pass1, pass2) = lines.split_at(split);
        let ask_pass = |pass: &[String],
                        second: bool|
         -> Result<
            Option<(Vec<i64>, Vec<String>, Vec<String>, Vec<String>)>,
            InvocationOutcome,
        > {
            let mut statuses = Vec::new();
            let mut bodies = Vec::new();
            let mut identities = Vec::new();
            let mut receipts = Vec::new();
            let mut pending_identity = String::new();
            for line in pass {
                if let Some(rest) = line.strip_prefix("S ") {
                    match interpreted_serve_canned_answer(rest, &pending_identity) {
                        Ok((status, framed, identity)) => {
                            statuses.push(status);
                            bodies.push(framed);
                            identities.push(identity);
                        }
                        Err(cause) => {
                            // THE EXCHANGE NEVER COMPLETED, which is an OBSERVATION the stem can expect: the
                            // instrument must refuse rather than compare, and a stem that expects exactly that
                            // (red-transport-truncated) is judged like every other stem, not refused before its
                            // expectation is read. The cause is kept so the held message says what the transport
                            // refused, and the same disposition -- no boot -- is what the caller judges.
                            *transport.borrow_mut() = Some(format!(
                                "the canned arm's exchange did not complete: {cause}"
                            ));
                            return Ok(None);
                        }
                    }
                    pending_identity = String::new();
                } else if let Some(rest) = line.strip_prefix("H ") {
                    if !pending_identity.is_empty() {
                        return Err(refuse(format!(
                            "a canned identity header is set twice before one response: {line}"
                        )));
                    }
                    pending_identity = rest.to_string();
                } else if let Some(rest) = line.strip_prefix("R ") {
                    if second {
                        return Err(refuse(format!(
                            "a canned second pass carries a receipt line: the receipt belongs to the boot, \
                             and the second pass answers requests only: {line}"
                        )));
                    }
                    receipts.push(rest.to_string());
                } else {
                    return Err(refuse(format!(
                        "a canned line carries no shape tag: {line}"
                    )));
                }
            }
            if !pending_identity.is_empty() {
                return Err(refuse(
                    "a canned identity header carries no response after it".to_string(),
                ));
            }
            Ok(Some((statuses, bodies, identities, receipts)))
        };
        let (statuses, bodies, identities, receipt_lines) = match ask_pass(pass1, false) {
            Err(outcome) => return Err(outcome),
            Ok(None) => return Ok(None),
            Ok(Some(rows)) => rows,
        };
        let (reread_statuses, reread_bodies, reread_identities) = if split == lines.len() {
            (statuses.clone(), bodies.clone(), identities.clone())
        } else {
            match ask_pass(pass2, true) {
                Err(outcome) => return Err(outcome),
                Ok(None) => return Ok(None),
                Ok(Some((rs, rb, ri, _))) => {
                    if rs.len() != statuses.len() || ri.len() != identities.len() {
                        return Err(refuse(format!(
                            "the canned second pass answered {} responses against the first pass's {}: a \
                             re-read answers the same requests back to back, and a pass that does not line \
                             up with the requests is not a re-read",
                            rs.len(),
                            statuses.len()
                        )));
                    }
                    (rs, rb, ri)
                }
            }
        };
        let measured = match ask_witness(
            MEASURED,
            vec![("arm", crate::v1_interpreter::str_value(arm))],
        ) {
            Ok(crate::v1_interpreter::Value::List(ref items)) => items
                .iter()
                .map(|item| match item {
                    crate::v1_interpreter::Value::Str(line) => Ok(line.to_string()),
                    other => Err(refuse(format!(
                        "a canned reading is not a String: {other:?}"
                    ))),
                })
                .collect::<Result<Vec<_>, _>>()?,
            Ok(other) => {
                return Err(refuse(format!(
                    "the canned readings are not a List: {other:?}"
                )))
            }
            Err(cause) => {
                return Err(unreached(format!("{WITNESS} {MEASURED} failed: {cause}")));
            }
        };
        Ok(Some(InterpretedServeBoot {
            announcement: String::new(),
            statuses,
            bodies,
            identities,
            receipt: receipt_lines.join("\n"),
            reread_statuses,
            reread_bodies,
            reread_identities,
            measurements: {
                let mut rows = measured;
                rows.push(format!("sampling_method={sampling_method}"));
                rows
            },
        }))
    };
    let boot1 = match canned_boot("1") {
        Err(outcome) => return outcome,
        Ok(Some(boot)) => boot,
        Ok(None) => {
            let why = transport
                .borrow()
                .clone()
                .unwrap_or_else(|| "the door died before exchanging".to_string());
            return if expectation == 2 {
                InvocationOutcome {
                    termination: Termination::ObservationHeld,
                    message: format!("{LABEL_NAME}: entry={entry} fixture={fixture} -- held: {why}, and the instrument is required to refuse rather than compare"),
                }
            } else {
                unreached(format!(
                    "the canned arm produced no exchange ({why}), which the stem {fixture} does not expect"
                ))
            };
        }
    };
    let boot2 = match canned_boot("2") {
        Err(outcome) => return outcome,
        Ok(Some(boot)) => boot,
        Ok(None) => {
            let why = transport
                .borrow()
                .clone()
                .unwrap_or_else(|| "the door died before exchanging".to_string());
            return if expectation == 2 {
                InvocationOutcome {
                    termination: Termination::ObservationHeld,
                    message: format!("{LABEL_NAME}: entry={entry} fixture={fixture} -- held: {why}, and the instrument is required to refuse rather than compare"),
                }
            } else {
                unreached(format!(
                    "the canned arm produced no exchange ({why}), which the stem {fixture} does not expect"
                ))
            };
        }
    };
    let ask_reader = |function: &str, entry_arg: bool| {
        let args: Vec<(Option<String>, crate::v1_interpreter::Value)> = if entry_arg {
            vec![(
                Some("entry".to_string()),
                crate::v1_interpreter::str_value(entry),
            )]
        } else {
            vec![]
        };
        crate::v1_interpreter::run_in_context_with_args(&ctx, function, &args)
    };
    let as_strings = |value: &crate::v1_interpreter::Value| -> Vec<String> {
        match value {
            crate::v1_interpreter::Value::List(items) => items
                .iter()
                .filter_map(|item| match item {
                    crate::v1_interpreter::Value::Str(s) => Some(s.to_string()),
                    _ => None,
                })
                .collect(),
            _ => Vec::new(),
        }
    };
    let requests = match ask_reader("interpreted_serve_probe_requests_for_entry", true) {
        Ok(value) => as_strings(&value),
        Err(cause) => return unreached(format!("{READER} requests failed: {cause}")),
    };
    let fresh_lines = match ask_reader("interpreted_serve_probe_fresh_receipt_lines", false) {
        Ok(value) => as_strings(&value),
        Err(cause) => return unreached(format!("{READER} fresh lines failed: {cause}")),
    };
    let reuse_lines = match ask_reader("interpreted_serve_probe_reuse_receipt_lines", false) {
        Ok(value) => as_strings(&value),
        Err(cause) => return unreached(format!("{READER} reuse lines failed: {cause}")),
    };
    // WHAT EACH ARM RAN ON, for a canned arm: nothing at all. This witness starts no door and stages
    // no store -- the reader judged bytes the host supplied -- and the string says so, so a verdict
    // that quotes its arms' state can never be mistaken for the real arm's account of a staged door.
    let arms = String::from(
        "canned arms: no door was started and no store was staged; the reader judged bytes the host \
         supplied, and the bound-subject cases are exercised only by the real arm, which reads a subject \
         from a document a live arm fetched",
    );
    let corpus = interpreted_serve_reader_corpus(
        kind,
        &requests,
        &boot1,
        &boot2,
        &fresh_lines,
        &reuse_lines,
        &arms,
    );
    let interp_memo_retained = interpreted_serve_reader_frame_exit(&ctx, "judge-entry", &corpus);
    let judgment = crate::v1_interpreter::run_in_context_with_args(
        &ctx,
        judge_name,
        &interpreted_serve_judge_args(kind, entry, case, &corpus, interp_memo_retained),
    );
    let standing = match judgment {
        Ok(value) => cli_run::classify_exit(&value, &ctx),
        Err(cause) => return unreached(format!("the probe reader failed: {cause}")),
    };
    let actual: i64 = match standing {
        cli_run::ExitClass::Success => 0,
        cli_run::ExitClass::Failure { code: 1, .. } => 1,
        cli_run::ExitClass::Failure { .. } => 2,
        cli_run::ExitClass::NotProcessExit { type_name } => {
            return refuse(format!(
                "the probe reader returned `{type_name}`, not a ProcessExit"
            ));
        }
    };
    let reason = match &standing {
        cli_run::ExitClass::Failure {
            reason: Some(reason),
            ..
        } => reason.clone(),
        _ => String::new(),
    };
    // The reader's accepted exceptions travel with the canned verdict too: a stem that passes BY ACCEPTING
    // something must show what it accepted, or a green canned arm would be indistinguishable from one that
    // silently ignored a status difference.
    let _ = interpreted_serve_reader_frame_exit(&ctx, "after-judgment", &corpus);
    // THE REPORT FRAME BORROWS THE PROVIDER, IT DOES NOT TAKE IT. The reader's report fold is
    // entered ONCE, and every step of it is entered with arguments no earlier step used -- its own
    // index, its own note list, its own arm -- so an entry it admits can never be served: the
    // memo's own test for serving is "have I seen these arguments", and on this fold it never has.
    // Retention with no possible consumer is not a share, so this frame runs with the eval-frame
    // provider off through the modelled realisation switch (v1_interpreter.rs
    // set_eval_call_memo_enabled: "Values are identical either way"), and restores what it found
    // instead of forcing the provider on for a suite that had pinned it off.
    let memo_was_enabled = crate::v1_interpreter::eval_call_memo_enabled(&ctx);
    crate::v1_interpreter::set_eval_call_memo_enabled(&ctx, false);
    let report = interpreted_serve_accepted_report(&ctx, report_name, kind, &corpus);
    crate::v1_interpreter::set_eval_call_memo_enabled(&ctx, memo_was_enabled);
    let report_note = if report.is_empty() {
        String::new()
    } else {
        format!("; accepted by the reader: {report}")
    };
    let _ = interpreted_serve_reader_frame_exit(&ctx, "after-report", &corpus);
    // WHAT THE STEM OWES THE READER IN WORDS, not only in a verdict. A stem that passes by ACCEPTING
    // something is discriminating only if the instrument states what it accepted: without the sentence,
    // a green arm that judged the difference and a green arm that never saw it are the same output, and
    // the exception could widen in silence. A stem that expects outright agreement is held only when the
    // reader says it accepted nothing. The sentence required is a phrase from the one the reader owns for
    // that exception, so the check is on its content; the reader's words are checked, never written here.
    // THE SURFACE CALLED, not only loaded. Every function the real arm asks the reader for is asked here as
    // well, with the canned arm's own inputs, and its answer travels in the message -- so a canned green
    // shows the coverage machinery ran over the same mounted table the real arm walks, and a reader function
    // that fails to evaluate fails the canned labels as well. The bound subjects are the one thing a canned
    // arm cannot do: a subject is read from a document a live arm fetched, and the arms' own sentence below
    // says that no door was started and no store was staged.
    let ask_surface = |function: &str,
                       args: Vec<(&str, crate::v1_interpreter::Value)>|
     -> Result<String, InvocationOutcome> {
        let spelled: Vec<(Option<String>, crate::v1_interpreter::Value)> = args
            .into_iter()
            .map(|(name, value)| (Some(name.to_string()), value))
            .collect();
        match crate::v1_interpreter::run_in_context_with_args(&ctx, function, &spelled) {
            Ok(value) => Ok(render_interpreted_serve_surface_value(&ctx, &value)),
            Err(cause) => Err(unreached(format!(
                "{READER} {function} failed on the canned arm: {cause}"
            ))),
        }
    };
    // THE SUBJECT TEMPLATES FIRST, because the binder, the source and the refusal line are all asked ABOUT
    // one of them: the same derivation the real arm binds its subjects from, so a canned arm that could not
    // compute them cannot reach the verdict either.
    let templates = match ask_surface(
        SUBJECT_TEMPLATES,
        vec![("entry", crate::v1_interpreter::str_value(entry))],
    ) {
        Ok(text) => text,
        Err(outcome) => return outcome,
    };
    let template = templates
        .split(" | ")
        .next()
        .unwrap_or("")
        .trim()
        .to_string();
    // WHAT THE CANNED ARMS SAY ABOUT THE SUBJECT CASES. A canned arm starts no door, so it reads no subject
    // from a served document: the row for every template carries the reader's own `canned_binding_marker`
    // (gunbc.instruments.interpreted_serve_parity_probe, `canned_binding_marker`), and the reader's
    // disposition row says so in its own words. A canned green therefore shows the subject cases reported as
    // belonging to the real arm -- never as bound, and never as a fact about the served state.
    let canned_binding_rows: Vec<crate::v1_interpreter::Value> = templates
        .split(" | ")
        .map(|t| t.trim())
        .filter(|t| !t.is_empty())
        .map(|t| crate::v1_interpreter::str_value(format!("{t}|canned")))
        .collect();
    let mut surface: Vec<String> = vec![
        format!("{SUBJECT_TEMPLATES} = {templates}"),
        match ask_surface(
            SUBJECT_SOURCE,
            vec![("template", crate::v1_interpreter::str_value(&template))],
        ) {
            Ok(text) => format!("{SUBJECT_SOURCE}({template}) = {text}"),
            Err(outcome) => return outcome,
        },
        // THE BINDER OVER A CANNED BODY, which carries no subject: the honest answer is Absent and the
        // refusal line is what the report says then. An invented subject would be the failure the side chat
        // named -- two 404s on a made-up id standing in for evidence.
        match ask_surface(
            SUBJECT_OF,
            vec![
                ("template", crate::v1_interpreter::str_value(&template)),
                (
                    "body",
                    crate::v1_interpreter::str_value(
                        boot1.bodies.first().map(|b| b.as_str()).unwrap_or(""),
                    ),
                ),
            ],
        ) {
            Ok(text) => format!("{SUBJECT_OF}({template}) = {text}"),
            Err(outcome) => return outcome,
        },
        match ask_surface(
            SUBJECT_REFUSAL,
            vec![("template", crate::v1_interpreter::str_value(&template))],
        ) {
            Ok(text) => format!("{SUBJECT_REFUSAL}({template}) = {text}"),
            Err(outcome) => return outcome,
        },
        match ask_surface(
            DISPOSITION_ROWS,
            vec![
                ("entry", crate::v1_interpreter::str_value(entry)),
                (
                    "bound",
                    crate::v1_interpreter::list_value(canned_binding_rows.clone()),
                ),
            ],
        ) {
            Ok(text) => format!("{DISPOSITION_ROWS} = {text}"),
            Err(outcome) => return outcome,
        },
        match ask_surface(
            COVERAGE,
            vec![("entry", crate::v1_interpreter::str_value(entry))],
        ) {
            Ok(text) => format!("{COVERAGE} = {text}"),
            Err(outcome) => return outcome,
        },
        match ask_surface(
            ARM_ATTRIBUTION,
            vec![
                ("arm", crate::v1_interpreter::str_value("the fresh start")),
                (
                    "door",
                    crate::v1_interpreter::str_value("(no door: a canned arm)"),
                ),
                (
                    "store",
                    crate::v1_interpreter::str_value("(no store: a canned arm)"),
                ),
            ],
        ) {
            Ok(text) => format!("{ARM_ATTRIBUTION} = {text}"),
            Err(outcome) => return outcome,
        },
        match ask_surface(
            CASE_ROW,
            vec![
                (
                    "request",
                    crate::v1_interpreter::str_value(
                        requests.first().map(|r| r.as_str()).unwrap_or(""),
                    ),
                ),
                ("status1", crate::v1_interpreter::Value::Int(200)),
                ("status2", crate::v1_interpreter::Value::Int(200)),
            ],
        ) {
            Ok(text) => format!("{CASE_ROW} = {text}"),
            Err(outcome) => return outcome,
        },
        match ask_surface(
            READY_ROUTE,
            vec![("entry", crate::v1_interpreter::str_value(entry))],
        ) {
            Ok(text) => format!("{READY_ROUTE} = {text}"),
            Err(outcome) => return outcome,
        },
        match ask_surface(IDLE_WAIT, vec![]) {
            Ok(text) => format!("{IDLE_WAIT} = {text}"),
            Err(outcome) => return outcome,
        },
    ];
    let _ = interpreted_serve_reader_frame_exit(&ctx, "after-surface", &corpus);
    let surface_note = format!(
        "; the canned arm resolved and called the reader surface the real arm enters: {}",
        surface.join(" ;; ")
    );
    const ACCEPTS_NOTHING: &str = "accepted no exception";
    // The phrase is a fragment of the sentence the reader owns for that case (the probe's
    let missing_sentence = if expectation != 0 {
        None
    } else if required_note.is_empty() {
        if report.contains(ACCEPTS_NOTHING) {
            None
        } else {
            Some(format!(
                "the stem expects the two arms to agree outright, yet the reader did not say it {ACCEPTS_NOTHING}: {report}"
            ))
        }
    } else if report.contains(required_note.as_str()) {
        None
    } else {
        Some(format!(
            "the reader never said what it accepted: the stem requires its report to contain `{required_note}` -- {report}"
        ))
    };
    if actual == expectation {
        match missing_sentence {
            None => InvocationOutcome {
                termination: Termination::ObservationHeld,
                message: format!(
                    "{LABEL_NAME}: entry={entry} fixture={fixture} -- held: the judgment answered {actual}, which is what the stem expects, and the reader said what it accepted ({reason}){report_note}{surface_note}"
                ),
            },
            Some(cause) => InvocationOutcome {
                termination: Termination::ObservationDidNotHold,
                message: format!(
                    "{LABEL_NAME}: entry={entry} fixture={fixture} -- DID-NOT-HOLD: {cause}"
                ),
            },
        }
    } else {
        InvocationOutcome {
            termination: Termination::ObservationDidNotHold,
            message: format!(
                "{LABEL_NAME}: entry={entry} fixture={fixture} -- DID-NOT-HOLD: the judgment answered {actual}, the stem {fixture} expects {expectation} ({reason}){report_note}{surface_note}"
            ),
        }
    }
}

/// ONE ARM: start the staged door, wait for its OWN announcement (the pinned line, port the only
/// free part -- a listener armed differently is not this run's door), exchange every request over
/// real TCP in order, and stop it. A door that exits or stalls before announcing, or that fails an
/// exchange, answers `Err` with the located outcome: it is never a pair of equal failures compared
/// as parity.
/// ONE REQUEST, ONE RESPONSE, ONE CONNECTION, and the response is taken through the one framing route this
/// instrument has (`interpreted_serve_framed_response`, which is also what a canned arm goes through, so
/// there is no second transport rule to drift). The door's ingress caps what it reads from us
/// (head_limit_bytes=16384, body_limit_bytes=1048576 on every arm); this sends no body, so those caps bound
/// the door's read, not ours.
/// THE CANNED ANSWER, composed as a door's head block and handed to `interpreted_serve_framed_response`.
/// The line states what the canned door's head block declared -- its status and its content-length -- and
/// the body that followed it, plus, when an `H` line set one, the record-version header the answer carries.
/// THE CANNED RESPONSE GOES THROUGH THE SAME FRAMING ROUTE AS A REAL ONE: a declared count that is not the
/// body's own octet count is the truncated-response case, reported as an exchange that never completed --
/// no boot, nothing to compare -- rather than handed to the reader as a body that might happen to compare
/// equal, and a version header is read off the wire the same way, by the same route, as a real one's.
fn interpreted_serve_canned_answer(
    rest: &str,
    identity: &str,
) -> Result<(i64, String, String), String> {
    let (head, body) = match rest.split_once('|') {
        Some((head, body)) => (head, body),
        None => {
            return Err(format!("a canned response carries no body: {rest}"));
        }
    };
    let (code, declared) = match head.split_once(' ') {
        Some((code, declared)) => (code, declared),
        None => {
            return Err(format!(
                "a canned response declares no status and octet count: {rest}"
            ));
        }
    };
    if declared.parse::<usize>().is_err() {
        return Err(format!(
            "a canned response declares an octet count that is not a count: {rest}"
        ));
    }
    let head_block = if identity.is_empty() {
        format!("HTTP/1.1 {code} OK\r\ncontent-length: {declared}\r\n")
    } else {
        format!(
            "HTTP/1.1 {code} OK\r\ncontent-length: {declared}\r\nx-gunbc-snapshot-identity: {identity}\r\n"
        )
    };
    let raw = format!("{head_block}\r\n{body}");
    interpreted_serve_framed_response(raw.as_bytes(), "the canned arm's route")
}

fn interpreted_serve_http_exchange(port: u16, path: &str) -> Result<(i64, String, String), String> {
    use std::io::{Read, Write};
    let mut stream = std::net::TcpStream::connect(("127.0.0.1", port))
        .map_err(|cause| format!("connecting to the door for {path}: {cause}"))?;
    stream
        .set_read_timeout(Some(std::time::Duration::from_secs(60)))
        .map_err(|cause| format!("read timeout: {cause}"))?;
    // THE REQUEST, with the host the door's own dispatch reads and `Connection: close` so the response's
    // end is an EOF and not a timeout. The path is sent as the reader named it -- no percent-encoding, no
    // query, no rewriting -- because the parity asked is of THAT path.
    let request = format!(
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nUser-Agent: gunbc-interpreted-serve-parity\r\nAccept: */*\r\nConnection: close\r\n\r\n"
    );
    stream
        .write_all(request.as_bytes())
        .map_err(|cause| format!("write: {cause}"))?;
    stream.flush().map_err(|cause| format!("flush: {cause}"))?;
    let mut raw = Vec::new();
    stream
        .read_to_end(&mut raw)
        .map_err(|cause| format!("read: {cause}"))?;
    interpreted_serve_framed_response(&raw, path)
}

/// THE ONE FRAMING ROUTE THIS INSTRUMENT HAS, shared by the door it starts and by a canned arm.
///
/// A side review (2026-12-12) found that the first form of this reader took everything after the head block
/// as the body whatever the response said, and decoded it with `String::from_utf8_lossy`. Both were wrong in
/// the same direction: they let an exchange that never completed be COMPARED. A door cut short mid-body, or
/// a door whose bytes are not UTF-8, would have produced a body -- a truncated one, or one with U+FFFD where
/// two different documents disagreed -- and the reader would have reported a parity difference, or worse a
/// parity, where the transport had already failed. Framing is not presentation here: the leaf's evidence is
/// that two boots answered THE SAME bytes, and "the same bytes" means nothing until the instrument knows
/// where each response's bytes end. So this accepts one framing and nothing looser, and refuses everything
/// else -- a refusal the caller reports as SUBJECT-UNREACHED, because it is a fact about the transport and no
/// judgment about the program can be read from an exchange that never happened:
///   * the head block must be completed (`\r\n\r\n`) before the connection closes;
///   * `transfer-encoding:` is refused: this instrument reads a declared octet count, not chunked encoding;
///   * exactly one `content-length:`, case-insensitive (the field the model's own emitter writes --
///     gunbc.roadmap.roadmap_serve served_response_header_lines), a plain non-negative decimal;
///   * the octets after the head must number EXACTLY that count: fewer is a premature EOF, more is a door
///     that framed its own answer wrongly. Neither is trimmed or padded into agreement;
///   * the body must be valid UTF-8. The comparison is of the octets the door wrote, and a lossy decode
///     would have replaced undecodable bytes -- a normalisation of the answer that nobody asked for and the
///     reader would never have been told about.
fn interpreted_serve_framed_response(
    raw: &[u8],
    path: &str,
) -> Result<(i64, String, String), String> {
    let head_end = raw
        .windows(4)
        .position(|w| w == b"\r\n\r\n")
        .ok_or(format!(
            "the response to {path} carried no completed head/body separator"
        ))?;
    let head = String::from_utf8_lossy(&raw[..head_end]).to_string();
    let status_line = head
        .lines()
        .next()
        .ok_or(format!("the response to {path} carried no status line"))?;
    let status = status_line
        .split_whitespace()
        .nth(1)
        .and_then(|code| code.parse::<i64>().ok())
        .ok_or(format!("unparsable status line: {status_line}"))?;
    let declared = interpreted_serve_response_declared_octets(&head, path)?;
    let written = &raw[head_end + 4..];
    if written.len() != declared {
        return Err(format!(
            "the response to {path} declared {declared} octets and wrote {}: the exchange did not complete, \
             so no parity between answers can be read from it",
            written.len()
        ));
    }
    let body = String::from_utf8(written.to_vec()).map_err(|_| {
        format!(
            "the body of the response to {path} is not UTF-8: this instrument compares the octets the door \
             wrote, and a body it cannot decode is not a body it may judge equal to anything"
        )
    })?;
    let identity = interpreted_serve_snapshot_identity(&head, path)?;
    Ok((status, body, identity))
}

/// THE RECORD-VERSION HEADER, read off the head block by the ONE framing route, case-insensitively, as
/// the model's own emitter writes it (gunbc.roadmap.roadmap_served_observation served_provenance_fields
/// puts `X-Gunbc-Snapshot-Identity` on every answer served from a record). The rule is the content-length
/// rule in a second shape: two copies that disagree about the version are a framing refusal, not a value
/// to pick one of; an absent header is `""` and not a refusal, because routes that answer from the model
/// -- healthz, plan-derived surfaces -- carry no record version at all, and `"" == ""` is exactly the
/// fact that neither arm read a record the other did not. The host attaches the value to the answer and
/// compares nothing with it: what a disagreement means is the reader's judgment.
fn interpreted_serve_snapshot_identity(head: &str, path: &str) -> Result<String, String> {
    let mut seen: Option<String> = None;
    for line in head.lines().skip(1) {
        if line.is_empty() {
            continue;
        }
        let (name, value) = line.split_once(':').ok_or(format!(
            "the response to {path} carries a head line with no colon: {line}"
        ))?;
        if name
            .trim()
            .eq_ignore_ascii_case("x-gunbc-snapshot-identity")
        {
            if seen.is_some() {
                return Err(format!(
                    "the response to {path} carries x-gunbc-snapshot-identity more than once: the two \
                     disagree about which record version answered, and this instrument will not pick one"
                ));
            }
            seen = Some(value.trim().to_string());
        }
    }
    Ok(seen.unwrap_or_default())
}

/// THE FRAMING THIS INSTRUMENT ACCEPTS, read off the head block: one `content-length`, no
/// `transfer-encoding`. Every refusal names the field it looked at, so a door that starts answering chunked
/// reads as a framing refusal and never as an empty body.
fn interpreted_serve_response_declared_octets(head: &str, path: &str) -> Result<usize, String> {
    let mut declared: Option<usize> = None;
    for line in head.lines().skip(1) {
        if line.is_empty() {
            continue;
        }
        let (name, value) = line.split_once(':').ok_or(format!(
            "the response to {path} carries a head line with no colon: {line}"
        ))?;
        let field = name.trim().to_ascii_lowercase();
        let value = value.trim();
        if field == "transfer-encoding" {
            return Err(format!(
                "the response to {path} is framed by transfer-encoding ({value}): this instrument reads a \
                 declared octet count or nothing, and a body it cannot frame is not a body it may compare"
            ));
        }
        if field == "content-length" {
            if declared.is_some() {
                return Err(format!(
                    "the response to {path} carries content-length more than once: the two disagree about how \
                     many octets follow, and this instrument will not pick one"
                ));
            }
            let parsed = value.parse::<usize>().map_err(|_| {
                format!(
                    "the response to {path} declares a content-length that is not a count of octets: {value}"
                )
            })?;
            declared = Some(parsed);
        }
    }
    declared.ok_or(format!(
        "the response to {path} declares no content-length: everything after the head block is only a body \
         when something says how long it is, and this instrument reads a declared count or nothing"
    ))
}

/// THE STAGING TREE THIS INVOCATION CREATED, and nothing else.
///
/// The instrument stages one executable under a temporary name and starts both doors from it, so the tree
/// belongs to this run and this run must remove it -- and it may remove ONLY what it made. The instrument
/// used to create the directory inside one fallible block whose common error handler then removed the
/// directory unconditionally: when the create refused because a directory of that name was already there,
/// this invocation had never acquired the tree, and still deleted it. A pid-and-time name makes that
/// collision unlikely, not impossible, and unlikelihood is not ownership.
///
/// So ownership is established by the only thing that can establish it -- an exclusive create that SUCCEEDED.
/// `take` returns a guard, or it returns the refusal and hands back no guard, which is what makes the
/// boundary structural: no path out of a failed creation can reach the directory at all. And cleanup is not a
/// step to remember -- the tree goes when the guard goes, so a run that refuses part-way through binding its
/// subjects leaves no staged executable behind without every early return having to carry a call. The doors
/// are declared after this guard, so they are dropped (killed and reaped) before its files go.
struct InterpretedServeStage {
    dir: std::path::PathBuf,
}

impl InterpretedServeStage {
    /// TAKE THE DIRECTORY BY CREATING IT EXCLUSIVELY. A name already in use is a refusal from a call that
    /// acquired nothing, so the caller holds no claim on whatever that other directory contains.
    fn take(dir: std::path::PathBuf) -> Result<Self, std::io::Error> {
        std::fs::DirBuilder::new().create(&dir)?;
        Ok(Self { dir })
    }

    /// COPY IN THE EXECUTABLE BOTH BOOTS RUN, and hand back the staged copy the doors are started from: the
    /// same bytes for both arms, and the modelled store created beside it, so the reuse the instrument
    /// measures happens beside the binary that is actually running.
    fn stage_binary(&self) -> Result<std::path::PathBuf, std::io::Error> {
        let exe = std::env::current_exe().map_err(std::io::Error::other)?;
        let staged = self.dir.join("gunbc");
        std::fs::copy(&exe, &staged)?;
        #[cfg(unix)]
        {
            use std::os::unix::fs::PermissionsExt;
            std::fs::set_permissions(&staged, std::fs::Permissions::from_mode(0o755))?;
        }
        let store = cli_run::resolved_program_store::store_root_beside(&staged)
            .ok_or_else(|| std::io::Error::other("the staged binary has no parent directory"))?;
        let mut dirs = std::fs::DirBuilder::new();
        {
            use std::os::unix::fs::DirBuilderExt;
            dirs.mode(0o700);
        }
        dirs.create(&store)?;
        Ok(staged)
    }
}

impl Drop for InterpretedServeStage {
    /// DISPOSE OF WHAT THIS INVOCATION CREATED, by whatever way out the run took.
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.dir);
    }
}

/// A DOOR THIS INSTRUMENT HAS STARTED AND NOT YET CLOSED.
///
/// The instrument used to spawn a door, ask it every route and kill it in one breath. It cannot do that any
/// more: a parameterised case has to be bound from a document the door has already served (the subject comes
/// from the served state, never from an id this run made up), and the SAME bound path must then go to BOTH
/// arms. So the door's life is in three parts, and the caller -- not the door -- decides when each batch of
/// requests goes out:
///   * `interpreted_serve_door_start` spawns the staged door and waits for the announcement that says it
///     bound under the contract this run armed it with;
///   * `send` puts one request per connection to the door and keeps the answers, in order, appending to what
///     the arm has already answered -- so a second batch extends the same exchange rather than replacing it;
///   * `finish` closes the door and takes its whole stderr as its receipt.
/// The pipes are drained as they fill, not to end-of-stream: a door that has bound stays alive serving, so a
/// reader that waited for EOF would see nothing until the door was killed, and the announcement -- the fact
/// that the door bound under the contract this run armed -- arrives long before any close.
struct InterpretedServeDoor {
    /// THE CHILD THIS RUN STARTED AND STILL OWNS, until it has been killed and reaped -- by `finish`, or by
    /// the `Drop` below when a refusal skips that. The option is what lets both be true at once: the door can
    /// be dropped without being consumed (so an early return reaps what it started), and `finish` can still
    /// take the answers out of it. `None` says the child is gone and there is nothing left to close.
    child: Option<std::process::Child>,
    pid: u32,
    /// THE TWO PIPE DRAINERS, while the door is alive. They end when the pipes close, which is after the
    /// child is gone; `finish` takes them to join once it has reaped the child.
    out_reader: Option<std::thread::JoinHandle<()>>,
    err_reader: Option<std::thread::JoinHandle<()>>,
    err: std::sync::Arc<std::sync::Mutex<String>>,
    err_capture_failed: std::sync::Arc<std::sync::atomic::AtomicBool>,
    port: u16,
    announce_prefix: String,
    announce_suffix: String,
    statuses: Vec<i64>,
    bodies: Vec<String>,
    identities: Vec<String>,
    reread_statuses: Vec<i64>,
    reread_bodies: Vec<String>,
    reread_identities: Vec<String>,
    launched: std::time::Instant,
    measurements: Vec<String>,
}

impl Drop for InterpretedServeDoor {
    /// A DOOR THIS INSTRUMENT STARTED AND DID NOT CLOSE STILL HAS TO BE CLOSED. The instrument's early
    /// refusals between the first boot and the second -- a subject source that refused, a served document that
    /// carried no subject -- used to return straight out of the run, dropping the child handle and leaving
    /// the door listening on its port: the refusal the report carried was paid for by an orphan process this
    /// run had started. Killing and reaping is therefore what DROPPING a door does, so it happens on every
    /// way out, and no refusal path has to remember it. `finish` is still how a run closes a door it means to
    /// read the receipt of; it kills the child first so the readers it joins reach their end.
    fn drop(&mut self) {
        self.reap();
    }
}

impl InterpretedServeDoor {
    /// ONE REQUEST PER CONNECTION, appended to what this arm has already answered. A transport failure is
    /// SUBJECT-UNREACHED with the door killed: an exchange that did not complete is not a difference between
    /// two answers, and nothing may be compared after it.
    fn send(&mut self, paths: &[String], reread: bool) -> Result<(), InvocationOutcome> {
        for path in paths {
            match interpreted_serve_http_exchange(self.port, path) {
                Ok((status, body, identity)) => {
                    if reread {
                        self.reread_statuses.push(status);
                        self.reread_bodies.push(body);
                        self.reread_identities.push(identity);
                    } else {
                        self.statuses.push(status);
                        self.bodies.push(body);
                        self.identities.push(identity);
                    }
                }
                Err(cause) => {
                    // The door is dropped as this refusal unwinds, and dropping a door it started is what
                    // kills and reaps it: a transport failure cannot leave a listener answering on the port.
                    return Err(InvocationOutcome {
                        termination: Termination::SubjectUnreached,
                        message: format!(
                            "interpreted-serve-parity: the request {path} failed: {cause}"
                        ),
                    });
                }
            }
        }
        Ok(())
    }

    /// KILL AND REAP THE CHILD THIS DOOR OWNS, and give the ownership up so nothing reaches it twice. Every
    /// way out of a started door comes through here: `finish` asks for it, and a run that returns without
    /// asking gets it from `Drop`.
    fn reap(&mut self) {
        if let Some(mut child) = self.child.take() {
            let _ = child.kill();
            let _ = child.wait();
        }
    }

    fn stderr_text(&self) -> String {
        self.err.lock().unwrap_or_else(|p| p.into_inner()).clone()
    }

    fn measure(
        &mut self,
        ready_route: &str,
        ready_deadline_ms: u64,
        idle_wait_ms: u64,
        door_binary: &std::path::Path,
        door_store: &str,
        revision: &str,
        sampling_method: &str,
    ) -> Result<(), InvocationOutcome> {
        macro_rules! refuse {
            ($cause:expr) => {{
                self.reap();
                InvocationOutcome {
                    termination: Termination::SubjectUnreached,
                    message: format!("interpreted-serve-parity: {}", $cause),
                }
            }};
        }
        let deadline =
            std::time::Instant::now() + std::time::Duration::from_millis(ready_deadline_ms);
        let mut unanswered: String;
        let (ready_ms, ready_status) = loop {
            let exited = match self.child.as_mut() {
                Some(child) => child.try_wait(),
                None => {
                    return Err(refuse!(format!(
                        "the door this run started was already gone before the readiness route {ready_route} answered"
                    )));
                }
            };
            match exited {
                Ok(Some(status)) => {
                    return Err(refuse!(format!(
                        "the door exited ({status}) before the readiness route {ready_route} answered: {}",
                        self.stderr_text().trim_end()
                    )));
                }
                Ok(None) => {}
                Err(cause) => {
                    return Err(refuse!(format!(
                        "could not observe the door while waiting for {ready_route}: {cause}"
                    )));
                }
            }
            match interpreted_serve_http_exchange(self.port, ready_route) {
                Ok((status, _, _)) => {
                    break (self.launched.elapsed().as_millis() as u64, status);
                }
                Err(cause) => unanswered = cause,
            }
            if std::time::Instant::now() >= deadline {
                return Err(refuse!(format!(
                    "the readiness route {ready_route} answered no complete response within \
                     {ready_deadline_ms} ms (the last exchange failed: {unanswered}); a door that cannot \
                     answer the route whose body the program's own fold renders is not a door that can serve"
                )));
            }
            std::thread::sleep(std::time::Duration::from_millis(100));
        };
        std::thread::sleep(std::time::Duration::from_millis(idle_wait_ms));
        let vm_rss_kib = match interpreted_serve_status_kib(self.pid, "VmRSS") {
            Ok(kib) => kib,
            Err(cause) => {
                return Err(refuse!(format!(
                    "the door's resting resident set could not be sampled: {cause}"
                )))
            }
        };
        let door_binary_sha256 = match interpreted_serve_binary_sha256(door_binary) {
            Ok(digest) => digest,
            Err(cause) => {
                return Err(refuse!(format!(
                    "the staged door's bytes could not be hashed: {cause}"
                )))
            }
        };
        self.measurements = vec![
            format!("revision={revision}"),
            format!("door_binary_sha256={door_binary_sha256}"),
            format!("door_store={door_store}"),
            format!("ready_route={ready_route}"),
            format!("ready_status={ready_status}"),
            format!("ready_ms={ready_ms}"),
            format!("idle_wait_ms={idle_wait_ms}"),
            format!("vm_rss_kib={vm_rss_kib}"),
            format!("sampling_method={sampling_method}"),
        ];
        Ok(())
    }

    /// CLOSE THE DOOR AND TAKE ITS RECEIPT. The whole stderr is the receipt the reader judges: the
    /// announcement, the `[resolved-program]` lines the run verb wrote for THIS boot, and the `[pre-entry]`
    /// phase rows that say what the boot spent before it answered.
    fn finish(&mut self) -> InterpretedServeBoot {
        self.reap();
        if let Some(reader) = self.out_reader.take() {
            let _ = reader.join();
        }
        if let Some(reader) = self.err_reader.take() {
            let _ = reader.join();
        }
        let stderr = self.err.lock().unwrap_or_else(|p| p.into_inner()).clone();
        let announcement = stderr
            .lines()
            .find(|line| {
                line.starts_with(self.announce_prefix.as_str())
                    && line.ends_with(self.announce_suffix.as_str())
            })
            .unwrap_or("")
            .to_string();
        let mut measurements = self.measurements.clone();
        measurements.push(format!(
            "receipt_truncated={}",
            self.err_capture_failed
                .load(std::sync::atomic::Ordering::Relaxed)
        ));
        InterpretedServeBoot {
            announcement,
            statuses: std::mem::take(&mut self.statuses),
            bodies: std::mem::take(&mut self.bodies),
            identities: std::mem::take(&mut self.identities),
            receipt: stderr,
            measurements,
            reread_statuses: std::mem::take(&mut self.reread_statuses),
            reread_bodies: std::mem::take(&mut self.reread_bodies),
            reread_identities: std::mem::take(&mut self.reread_identities),
        }
    }
}

/// SPAWN THE STAGED DOOR AND WAIT FOR IT TO ANNOUNCE THE LISTENER THIS RUN ARMED IT WITH. The announcement is
/// matched on both ends -- the prefix the door's ingress writes and the suffix carrying the handler, the
/// revision and the budgets -- because a listener that answers while armed differently is not this run's door.
fn interpreted_serve_door_start(
    binary: &std::path::Path,
    argv: &[String],
    admit_deadline_ms: u64,
    announce_prefix: &str,
    announce_suffix: &str,
) -> Result<InterpretedServeDoor, InvocationOutcome> {
    use std::io::Read;
    let refuse = |termination: Termination, cause: String| {
        Err(InvocationOutcome {
            termination,
            message: format!("interpreted-serve-parity: {cause}"),
        })
    };
    let mut command = std::process::Command::new(binary);
    command
        .args(argv)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped());
    let launched = std::time::Instant::now();
    let mut child = match command.spawn() {
        Ok(child) => child,
        Err(cause) => {
            return refuse(
                Termination::SubjectUnreached,
                format!("could not start the staged door: {cause}"),
            )
        }
    };
    let stdout_pipe = child.stdout.take();
    let stderr_pipe = child.stderr.take();
    let out = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let err = std::sync::Arc::new(std::sync::Mutex::new(String::new()));
    let drain = |pipe: Option<Box<dyn std::io::Read + Send>>,
                 buf: std::sync::Arc<std::sync::Mutex<String>>,
                 failed: std::sync::Arc<std::sync::atomic::AtomicBool>| {
        std::thread::spawn(move || {
            if let Some(mut pipe) = pipe {
                let mut chunk = [0u8; 8192];
                loop {
                    match pipe.read(&mut chunk) {
                        Ok(0) => break,
                        Ok(read) => {
                            let text = String::from_utf8_lossy(&chunk[..read]).to_string();
                            let mut sink = buf.lock().unwrap_or_else(|p| p.into_inner());
                            sink.push_str(&text);
                        }
                        Err(_) => {
                            failed.store(true, std::sync::atomic::Ordering::Relaxed);
                            break;
                        }
                    }
                }
            }
        })
    };
    let err_capture_failed = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
    let out_reader = drain(
        stdout_pipe.map(|pipe| Box::new(pipe) as Box<dyn std::io::Read + Send>),
        std::sync::Arc::clone(&out),
        std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false)),
    );
    let err_reader = drain(
        stderr_pipe.map(|pipe| Box::new(pipe) as Box<dyn std::io::Read + Send>),
        std::sync::Arc::clone(&err),
        std::sync::Arc::clone(&err_capture_failed),
    );
    let snapshot = |buf: &std::sync::Arc<std::sync::Mutex<String>>| {
        buf.lock().unwrap_or_else(|p| p.into_inner()).clone()
    };
    let deadline = std::time::Instant::now() + std::time::Duration::from_millis(admit_deadline_ms);
    let port = loop {
        match child.try_wait() {
            Ok(Some(status)) => {
                return refuse(
                    Termination::SubjectUnreached,
                    format!(
                        "the door exited ({status}) before announcing: {}",
                        snapshot(&err).trim_end()
                    ),
                )
            }
            Ok(None) => {}
            Err(cause) => {
                let _ = child.kill();
                let _ = child.wait();
                return refuse(
                    Termination::SubjectUnreached,
                    format!("could not observe the door before it announced: {cause}"),
                );
            }
        }
        let stderr = snapshot(&err);
        if let Some(line) = stderr
            .lines()
            .find(|line| line.starts_with(announce_prefix) && line.ends_with(announce_suffix))
        {
            let tail = &line[announce_prefix.len()..];
            match tail
                .split_whitespace()
                .next()
                .and_then(|p| p.parse::<u16>().ok())
            {
                Some(port) => break port,
                None => {
                    let _ = child.kill();
                    let _ = child.wait();
                    return refuse(
                        Termination::Refused,
                        format!("the door announced a port this run cannot read: {line}"),
                    );
                }
            }
        }
        if std::time::Instant::now() >= deadline {
            let _ = child.kill();
            let _ = child.wait();
            return refuse(
                Termination::SubjectUnreached,
                format!(
                    "the door did not announce within {admit_deadline_ms} ms: {}",
                    snapshot(&err).trim_end()
                ),
            );
        }
        std::thread::sleep(std::time::Duration::from_millis(100));
    };
    let _ = out;
    let pid = child.id();
    Ok(InterpretedServeDoor {
        child: Some(child),
        pid,
        out_reader: Some(out_reader),
        err_reader: Some(err_reader),
        err,
        err_capture_failed,
        port,
        announce_prefix: announce_prefix.to_string(),
        announce_suffix: announce_suffix.to_string(),
        statuses: Vec::new(),
        bodies: Vec::new(),
        identities: Vec::new(),
        reread_statuses: Vec::new(),
        reread_bodies: Vec::new(),
        reread_identities: Vec::new(),
        launched,
        measurements: Vec::new(),
    })
}

/// THE ONE RE-READ THE RULING ALLOWS: for every case whose two arms answered under DIFFERENT record
/// version headers, ask that one case again on both doors, back to back, once. It is blind by design --
/// the host reads only what the framing route already read (the version header, `""` where a route
/// carries none) and compares that, exactly as it compares content-length octets; bodies never pass
/// through this function's judgment. Cases whose headers agree are not re-asked, so the common run pays
/// nothing; a case whose headers disagree costs one request per arm in a window of seconds, which is
/// where a moved record either settles (the store did not change again: the reader will find the two
/// re-read headers equal) or stands proven moved (a second writer inside the window: the reader will
/// find them unequal and refuse the case). Whether either outcome is a pass is the reader's, not here.
fn interpreted_serve_reread_pass(
    door1: &mut InterpretedServeDoor,
    door2: &mut InterpretedServeDoor,
    requests: &[String],
) -> Result<(), InvocationOutcome> {
    for (index, request) in requests.iter().enumerate() {
        let differs = match (door1.identities.get(index), door2.identities.get(index)) {
            (Some(one), Some(other)) => one != other,
            _ => false,
        };
        if !differs {
            continue;
        }
        door1.send(std::slice::from_ref(request), true)?;
        door2.send(std::slice::from_ref(request), true)?;
    }
    Ok(())
}

/// THE NATIVE SERVE PROGRAM PRODUCER: emit, build and start a `NativeIngressDriver` entry, exchange
/// the requests the binding row's probe reader names over real TCP, then let that reader decide what
/// the run established. The host decides nothing about a case, and branches on no binding: the
/// reader module and the phases come from the row (`read_native_serve_binding`), the requests and
/// every launch's argv are read from the reader module, the bytes go back to its
/// `native_serve_probe_standing` unjudged, and its `ProcessExit` maps through the one classifier
/// exactly as the claim producer's does.
fn run_native_serve_program(entry: &'static str) -> InvocationOutcome {
    let label_name = "native-serve";
    if let Err(e) = std::env::set_current_dir(cli_run::workspace_root()) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label_name}: refused: could not anchor at the workspace root: {e}"),
        };
    }
    let binding = match read_native_serve_binding(entry) {
        Ok(binding) => binding,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!("{label_name}: the binding row is unreadable: {cause}"),
            }
        }
    };
    #[allow(non_snake_case)]
    let READER: &str = binding.reader.as_str();
    const PHASES: &str = "native_serve_probe_phases_refused";
    const REQUESTS: &str = "native_serve_probe_requests";
    const STANDING: &str = "native_serve_probe_standing";
    const UNIX_LAUNCH: &str = "native_serve_probe_unix_launch_argv";
    const LAUNCH: &str = "native_serve_probe_launch_argv";
    const REFUSED_LAUNCHES: &str = "native_serve_probe_refused_launches";
    const DEADLINE_LAUNCHES: &str = "native_serve_probe_deadline_launches";
    const DEADLINE_REQUESTS: &str = "native_serve_probe_deadline_requests";
    let launch = if binding.phases.unix_socket {
        UNIX_LAUNCH
    } else {
        LAUNCH
    };
    let mut requested = vec![PHASES, REQUESTS, STANDING, launch];
    if binding.phases.refused_launch {
        requested.push(REFUSED_LAUNCHES);
    }
    if binding.phases.deadline_exit {
        requested.extend([DEADLINE_LAUNCHES, DEADLINE_REQUESTS]);
    }
    let roots = cli_run::default_source_roots();
    let (_, ctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(READER),
        &requested,
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(resolved) => resolved,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: resolve failed for {READER}: {cause}"),
            };
        }
    };
    let read = |function: &str| -> Result<crate::v1_interpreter::Value, String> {
        crate::v1_interpreter::run_in_context_with_args(&ctx, function, &[])
            .map_err(|cause| format!("{label_name}: {READER} {function} failed: {cause}"))
    };
    let text = |value: &crate::v1_interpreter::Value| -> Option<String> {
        match value {
            crate::v1_interpreter::Value::Str(s) => Some(s.to_string()),
            _ => None,
        }
    };
    // A DECLARED PHASE THE READER CANNOT JUDGE (or a judged phase nobody declared) STOPS THE LINE
    // before anything is built: the join is the reader's native_serve_probe_phases_refused.
    let declared_value = crate::v1_interpreter::Value::List(std::rc::Rc::new(
        binding
            .declared
            .iter()
            .map(|name| crate::v1_interpreter::str_value(name))
            .collect::<Vec<_>>()
            .into(),
    ));
    let refusals = crate::v1_interpreter::run_in_context_with_args(
        &ctx,
        PHASES,
        &[(Some("declared".to_string()), declared_value)],
    );
    match &refusals {
        Ok(crate::v1_interpreter::Value::List(items)) if items.is_empty() => {}
        Ok(crate::v1_interpreter::Value::List(items)) => {
            let causes: Vec<String> = items.iter().filter_map(|item| text(item)).collect();
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!(
                    "{label_name}: NATIVE-SERVE REFUSAL cause=PhaseUnsatisfied entry={entry} reader={READER} — {}",
                    causes.join("; ")
                ),
            };
        }
        Ok(other) => {
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!(
                "{label_name}: {READER} native_serve_probe_phases_refused is not a List: {other:?}"
            ),
            }
        }
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!(
                    "{label_name}: {READER} native_serve_probe_phases_refused failed: {cause}"
                ),
            }
        }
    }
    // The requests may depend on the peer's bound port, which only exists once the peer is up (and
    // is -1 for a row declaring no peer), so they are read from the reader module with that port as
    // its argument -- still every byte there.
    let requests_for_peer_port = |peer_port: i64| -> Result<Vec<String>, String> {
        let value = crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            REQUESTS,
            &[(
                Some("peer_port".to_string()),
                crate::v1_interpreter::Value::Int(peer_port),
            )],
        )
        .map_err(|cause| {
            format!("{label_name}: {READER} native_serve_probe_requests failed: {cause}")
        })?;
        match &value {
            crate::v1_interpreter::Value::List(items) => items
                .iter()
                .map(|item| text(item).ok_or("a request is not a String".to_string()))
                .collect::<Result<Vec<String>, String>>(),
            _ => Err("native_serve_probe_requests is not a List".to_string()),
        }
    };
    let deadline_requests_for_silent_port = |silent_port: i64| -> Result<Vec<String>, String> {
        let value = crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            DEADLINE_REQUESTS,
            &[(
                Some("silent_port".to_string()),
                crate::v1_interpreter::Value::Int(silent_port),
            )],
        )
        .map_err(|cause| {
            format!("{label_name}: {READER} native_serve_probe_deadline_requests failed: {cause}")
        })?;
        match &value {
            crate::v1_interpreter::Value::List(items) => items
                .iter()
                .map(|item| text(item).ok_or("a deadline request is not a String".to_string()))
                .collect::<Result<Vec<String>, String>>(),
            _ => Err("native_serve_probe_deadline_requests is not a List".to_string()),
        }
    };
    let words = |value: &crate::v1_interpreter::Value| -> Option<Vec<String>> {
        match value {
            crate::v1_interpreter::Value::List(items) => {
                items.iter().map(|item| text(item)).collect()
            }
            _ => None,
        }
    };
    let argvs = |value: &crate::v1_interpreter::Value| -> Option<Vec<Vec<String>>> {
        match value {
            crate::v1_interpreter::Value::List(items) => {
                items.iter().map(|item| words(item)).collect()
            }
            _ => None,
        }
    };
    // UNDER THE UNIX-SOCKET PHASE the host chooses the socket's path, in a fresh directory only this
    // process may enter, under /tmp because a socket path is bounded by sun_path (108 bytes) and a
    // deep temp root would not fit. The reader renders the argv over that path.
    let unix_socket_dir = if binding.phases.unix_socket {
        let nanos = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0);
        let dir = std::path::PathBuf::from(format!(
            "/tmp/gunbc-native-serve-unix-{}-{nanos}",
            std::process::id()
        ));
        let created = {
            use std::os::unix::fs::DirBuilderExt;
            std::fs::DirBuilder::new().mode(0o700).create(&dir)
        };
        if let Err(cause) = created {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!(
                    "{label_name}: NATIVE-SERVE REFUSAL cause=SocketDirectoryUncreated path={} — {cause}",
                    dir.display()
                ),
            };
        }
        Some(NativeServeSocketDir(dir))
    } else {
        None
    };
    let unix_socket_path = unix_socket_dir
        .as_ref()
        .map(|dir| dir.0.join("serve.sock").display().to_string());
    // Every launch's argv is the reader's (gunbc.native_serve_probe_plan native_serve_probe_launch); a
    // phase the row does not declare owes no function.
    let unix_launch = |path: &str| -> Result<Vec<String>, String> {
        let value = crate::v1_interpreter::run_in_context_with_args(
            &ctx,
            UNIX_LAUNCH,
            &[(
                Some("socket_path".to_string()),
                crate::v1_interpreter::str_value(path),
            )],
        )
        .map_err(|cause| {
            format!("{label_name}: {READER} native_serve_probe_unix_launch_argv failed: {cause}")
        })?;
        words(&value).ok_or_else(|| "the unix launch argv is not a List of String".to_string())
    };
    // The contended paths, one per way another realization can be found at a path.
    let unix_contended_paths: Vec<(cli_run::NativeServeContention, String)> = match &unix_socket_dir
    {
        Some(dir) => vec![
            (
                cli_run::NativeServeContention::LiveListener,
                dir.0.join("live.sock").display().to_string(),
            ),
            (
                cli_run::NativeServeContention::HeldLock,
                dir.0.join("locked.sock").display().to_string(),
            ),
        ],
        None => Vec::new(),
    };
    let plan = (|| -> Result<cli_run::NativeServeLaunches, String> {
        let subject = match &unix_socket_path {
            Some(path) => unix_launch(path)?,
            None => words(&read(LAUNCH)?).ok_or("the launch argv is not a List of String")?,
        };
        let unix_contended = unix_contended_paths
            .iter()
            .map(|(contention, path)| Ok((*contention, path.clone(), unix_launch(path)?)))
            .collect::<Result<Vec<_>, String>>()?;
        let refused = if binding.phases.refused_launch {
            argvs(&read(REFUSED_LAUNCHES)?).ok_or("the refused launches are not a List of argv")?
        } else {
            Vec::new()
        };
        let deadline = if binding.phases.deadline_exit {
            argvs(&read(DEADLINE_LAUNCHES)?)
                .ok_or("the deadline launches are not a List of argv")?
        } else {
            Vec::new()
        };
        Ok(cli_run::NativeServeLaunches {
            subject,
            unix_socket_path: unix_socket_path.clone(),
            unix_contended,
            refused,
            deadline,
        })
    })();
    let launches = match plan {
        Ok(plan) => plan,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: the probe plan is unreadable: {cause}"),
            }
        }
    };
    let run = cli_run::run_native_serve_program(
        &v2_native_cli_source_roots(),
        entry,
        &launches,
        binding.phases,
        &requests_for_peer_port,
        &deadline_requests_for_silent_port,
    );
    let run = match run {
        Ok(run) => run,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: cause,
            }
        }
    };
    let statuses = |items: &[Option<i32>]| -> crate::v1_interpreter::Value {
        crate::v1_interpreter::Value::List(std::rc::Rc::new(
            items
                .iter()
                .map(|s| crate::v1_interpreter::Value::Int(i64::from(s.unwrap_or(-1))))
                .collect::<Vec<_>>()
                .into(),
        ))
    };
    let texts = |items: &[String]| -> crate::v1_interpreter::Value {
        crate::v1_interpreter::Value::List(std::rc::Rc::new(
            items
                .iter()
                .map(|r| crate::v1_interpreter::Value::Str(r.clone().into()))
                .collect::<Vec<_>>()
                .into(),
        ))
    };
    let refused_status = i64::from(
        run.refused_statuses
            .first()
            .copied()
            .flatten()
            .unwrap_or(-1),
    );
    let args = [
        (
            Some("announcement".to_string()),
            crate::v1_interpreter::Value::Str(run.announcement.clone().into()),
        ),
        (
            Some("peer_announcement".to_string()),
            crate::v1_interpreter::Value::Str(run.peer_announcement.clone().into()),
        ),
        (
            Some("peer_port".to_string()),
            crate::v1_interpreter::Value::Int(run.peer_port),
        ),
        (Some("responses".to_string()), texts(&run.responses)),
        (
            Some("refused_statuses".to_string()),
            statuses(&run.refused_statuses),
        ),
        (
            Some("refused_stderrs".to_string()),
            texts(&run.refused_stderrs),
        ),
        (
            Some("deadline_announcements".to_string()),
            texts(&run.deadline_announcements),
        ),
        (
            Some("deadline_responses".to_string()),
            texts(&run.deadline_responses),
        ),
        (
            Some("deadline_exit_statuses".to_string()),
            statuses(&run.deadline_exit_statuses),
        ),
        (
            Some("unix_peer_account".to_string()),
            crate::v1_interpreter::Value::Str(run.unix_peer_account.clone().into()),
        ),
        (
            Some("unix_contended_statuses".to_string()),
            statuses(&run.unix_contended_statuses),
        ),
        (
            Some("unix_contended_stderrs".to_string()),
            texts(&run.unix_contended_stderrs),
        ),
        (
            Some("unix_contended_kept".to_string()),
            crate::v1_interpreter::Value::List(std::rc::Rc::new(
                run.unix_contended_kept
                    .iter()
                    .map(|k| crate::v1_interpreter::Value::Bool(*k))
                    .collect::<Vec<_>>()
                    .into(),
            )),
        ),
    ];
    let standing = match crate::v1_interpreter::run_in_context_with_args(&ctx, STANDING, &args) {
        Ok(value) => cli_run::classify_exit(&value, &ctx),
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label_name}: the probe reader failed: {cause}"),
            }
        }
    };
    let (termination, verdict) = match standing {
        cli_run::ExitClass::Success => (Termination::ObservationHeld, "held".to_string()),
        cli_run::ExitClass::Failure { code: 1, reason } => (
            Termination::ObservationDidNotHold,
            reason.unwrap_or_else(|| "not held".to_string()),
        ),
        cli_run::ExitClass::Failure { reason, .. } => (
            Termination::SubjectUnreached,
            reason.unwrap_or_else(|| "no observation".to_string()),
        ),
        cli_run::ExitClass::NotProcessExit { type_name } => (
            Termination::Refused,
            format!("the probe reader returned `{type_name}`, not a ProcessExit"),
        ),
    };
    InvocationOutcome {
        termination,
        message: format!(
            "{label_name}: entry={entry} closure={} binary={} seed={} warning_count={} requests={} refused_status={refused_status} -- {verdict}\n{}\n{}",
            run.closure_identity,
            run.binary_identity,
            run.seed_identity,
            run.warning_count,
            run.responses.len(),
            run.announcement,
            run.stderr.trim_end(),
        ),
    }
}

/// `extdeps.bazel.target_pattern` `target_pattern_package`, mirrored.
fn target_pattern_package(pattern: &TargetPattern) -> &[String] {
    match pattern {
        TargetPattern::SingleTarget(label) => &label.package_segments,
        TargetPattern::PackageTargets(package) => package,
        TargetPattern::SubtreeTargets(package) => package,
    }
}

/// `extdeps.bazel.target_pattern` `package_within`, mirrored: `a` is `b` or lies under it.
fn package_within(a: &[String], b: &[String]) -> bool {
    b.len() <= a.len() && b.iter().zip(a.iter()).all(|(outer, inner)| outer == inner)
}

/// `extdeps.bazel.target_pattern` `target_pattern_within`, mirrored arm for arm, including the
/// subtree-inside-package arm that answers `false` rather than claiming a containment this side
/// cannot establish either.
fn target_pattern_within(inner: &TargetPattern, outer: &TargetPattern) -> bool {
    match outer {
        TargetPattern::SubtreeTargets(package) => {
            package_within(target_pattern_package(inner), package)
        }
        TargetPattern::PackageTargets(package) => match inner {
            TargetPattern::SingleTarget(label) => &label.package_segments == package,
            TargetPattern::PackageTargets(inner_package) => inner_package == package,
            TargetPattern::SubtreeTargets(_) => false,
        },
        TargetPattern::SingleTarget(label) => match inner {
            TargetPattern::SingleTarget(inner_label) => inner_label == label,
            TargetPattern::PackageTargets(_) | TargetPattern::SubtreeTargets(_) => false,
        },
    }
}

/// `extdeps.bazel.target_pattern` `render_target_pattern`, mirrored. This is what reaches the
/// emitted binary's `adjudicate` operand, so the pattern the operator wrote and the pattern the
/// native universe is selected by are one value rendered once, never two spellings.
fn render_target_pattern(pattern: &TargetPattern) -> String {
    match pattern {
        TargetPattern::SingleTarget(label) => render_label(label),
        TargetPattern::PackageTargets(package) => format!("//{}:all", package.join("/")),
        TargetPattern::SubtreeTargets(package) => {
            if package.is_empty() {
                "//...".to_string()
            } else {
                format!("//{}/...", package.join("/"))
            }
        }
    }
}

/// `gunbc.native_route_universe` `native_route_default_pattern`, READ from the file rendered from
/// it: the native test route's whole universe. An operand CONTAINED in it belongs to that route.
///
/// THIS SEED HAS NO SPELLING OF THAT UNIVERSE. `NATIVE_ROUTE_DEFAULT_PATTERN` is a constant of
/// `native_route_seed_boundary_generated`, which `gunbc.native_route_seed_boundary_emit` renders from
/// the one declaration and the generated-artifact drift wall holds to it: moving the boundary in
/// `.dag` moves this routing at the next regeneration, and a hand edit of the constant is a drift
/// finding that regeneration undoes.
/// The declaration cannot be read here directly, because this decision is taken before any emitted
/// binary exists. The text goes through this file's own pattern parser, and a text that does not
/// parse is a refusal the caller reports, never a panic and never a fallback to some other universe.
///
/// The universe the EMITTED binary adjudicates by default is the same declaration read inside the
/// compiler (`v2.compiler.source_root_eval`, `adjudicate` without `--pattern`); the seed passes it a pattern
/// only when the operator wrote one, so nothing here is handed to it as text.
fn native_route_default_pattern() -> Result<TargetPattern, TargetPatternRefusal> {
    parse_target_pattern(crate::native_route_seed_boundary_generated::NATIVE_ROUTE_DEFAULT_PATTERN)
}

/// THE NATIVE TEST ROUTE, ENTERED WITH THE OPERAND'S OWN PATTERN.
///
/// The seed emits the compiler closure, cargo builds it, and the EMITTED BINARY adjudicates the
/// selected population. Nothing on this path consults the interpreter, and nothing substitutes a
/// cached or seed-side answer.
///
/// THE TERMINATION IS THE OPERAND'S OWN, FOLDED FROM THE PER-IDENTITY ROWS. Every arm of this
/// function used to answer `SubjectUnreached`, because the only bit the route returned was the
/// LANE'S whole-route qualification and consuming that as the operand's verdict conflates two
/// scopes in both directions -- a typo reported as a failing test, and worse, a held qualification
/// reported as the operator's tests PASSING. That class is rostered as
/// `gunbc.recurring_failure_mode` `route_scoped_qualification_read_as_one_members_verdict`.
///
/// The route now folds the population it actually emitted -- INSIDE the emitted binary, by
/// `v2.workflow.native_route_member_termination` `native_route_member_termination` and
/// `native_route_termination_under_qualification`, over the rows, the universe and the file refusals
/// that run holds -- and carries the two words `gunbc.invocation_termination`
/// `invocation_termination_word` minted for them. This caller reads those words and decides nothing
/// of its own. The lane's qualification is still carried and still reported, because a
/// route-integrity refusal is something an operator needs to see -- but the seed no longer holds a
/// second copy of either fold.
///
/// THE LANE'S QUALIFICATION GATES A PASS, AND THE SUMMARY RIDES ON EVERY ARM. An earlier shape of
/// this function said "only the member one decides the status", which over-corrected the original
/// conflation: ruling out "qualification IS the verdict" never licensed "qualification may be
/// IGNORED", and a refused route beside an all-passing population answered exit 0 with the refusal
/// demoted to a sentence (review 70107). A refused qualification now clamps a `held` to
/// `SubjectUnreached` while letting a definite member failure through unchanged.
fn run_native_test_route(pattern: &TargetPattern) -> InvocationOutcome {
    let rendered = render_target_pattern(pattern);
    match cli_run::run_required_v2_native(&self_host_source_roots(), Some(&rendered)) {
        cli_run::NativeRouteOutcome::LaneQualificationHeld {
            summary,
            member_termination,
            termination,
        } => native_member_outcome(
            &rendered,
            &member_termination,
            &termination,
            "the lane's qualification held",
            &summary,
        ),
        cli_run::NativeRouteOutcome::LaneQualificationRefused {
            summary,
            member_termination,
            termination,
        } => native_member_outcome(
            &rendered,
            &member_termination,
            &termination,
            "the lane's qualification REFUSED",
            &summary,
        ),
        cli_run::NativeRouteOutcome::Unreached { cause } => InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: format!("native test route: {rendered} — {cause}"),
        },
    }
}

/// THE AUTHORITY'S WORDS BECOME THIS VERB'S TERMINATION, AND AN UNKNOWN ONE IS NEVER A PASS.
///
/// Both arrive from the emitted binary, minted by `gunbc.invocation_termination`
/// `invocation_termination_word` over what `v2.workflow.native_route_member_termination`
/// `native_route_member_termination` and `native_route_termination_under_qualification` decided
/// there -- the same boundary shape `run_v2_native_frontier` already uses for
/// `native_frontier_verdict_word`. What no longer exists is the seed's copy of either fold. The
/// words' own round trip through `invocation_termination_of_word` is held by the `.dag` witness
/// `each_termination_word_reads_back_as_its_termination`; this side's refusal is held by
/// `an_unknown_termination_word_is_no_observation` below.
fn native_member_outcome(
    rendered: &str,
    member_word: &str,
    termination_word: &str,
    lane_note: &str,
    summary: &str,
) -> InvocationOutcome {
    let (member, termination) = match (
        native_termination_from_word(member_word),
        native_termination_from_word(termination_word),
    ) {
        (Ok(member), Ok(termination)) => (member, termination),
        (Err(cause), _) | (_, Err(cause)) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("native test route: {rendered} — {cause}"),
            }
        }
    };
    let members_note = match member {
        Termination::ObservationHeld => "every selected test passed",
        Termination::ObservationDidNotHold => "a selected test evaluated and did not hold",
        Termination::SubjectUnreached | Termination::Refused => {
            "no verdict was obtained for part of the selection (an empty selection, or a test that \
             could not be reached)"
        }
    };
    InvocationOutcome {
        termination,
        message: format!(
            "native test route: {rendered} adjudicated — {members_note}; {lane_note} — {summary}"
        ),
    }
}

/// THE ONE SEAM: argv operand -> pattern admission -> route. Mirrors `gunbc.target_invocation`
/// `admit_test_operand`, including the containment that decides WHICH executor answers.
///
/// An operand inside the native route's universe -- single target or set form alike -- enters the
/// native implementation carrying that pattern. Outside it, a SINGLE target builds the registry
/// and looks up EXACTLY — no prefix, suffix or "did you mean": a near miss silently running a
/// different target is worse than a refusal naming the one asked for. A SET form outside it has no
/// executor and is refused with status 2, no observation; handing it to the interpreter would let
/// an interpreted run stand in for a native one. Mirrors
/// `test_operand_set_form_refusal_rendered`.
fn test_operand_set_form_refusal_rendered(operand: &str) -> String {
    format!(
        "gunbc test: {operand} denotes a SET of targets outside every route's universe (the native test route and the claim route); no executor enumerates that population, and a set form is never widened into another route"
    )
}

/// ONE WORD TO ONE STATUS, OR A REFUSAL NAMING THE AUTHORITY IT DISAGREES WITH. An unknown word is
/// a harness defect, and it is reported as NO OBSERVATION -- never a pass, never a guessed status.
/// (v1 PURPOSE admission, `gunbc.v1.v1_maintenance_standing`: this arm only maps a word the `.dag`
/// authority minted onto this verb's own termination; the fold and the lane's clamp are decided in
/// `.dag`, inside the emitted binary, so no seed growth.)
fn native_termination_from_word(word: &str) -> Result<Termination, String> {
    match word {
        "held" => Ok(Termination::ObservationHeld),
        "did_not_hold" => Ok(Termination::ObservationDidNotHold),
        "subject_unreached" => Ok(Termination::SubjectUnreached),
        "refused" => Ok(Termination::Refused),
        other => Err(format!(
            "the emitted binary reported an unknown termination word {other:?}; \
             gunbc.invocation_termination invocation_termination_word and this match must agree"
        )),
    }
}
}

fn claim_route_empty_selection_note(patterns: &[TargetPattern]) -> String {
    let subtrees: Vec<String> = patterns
        .iter()
        .filter_map(|pattern| match pattern {
            TargetPattern::SingleTarget(label) => {
                Some(format!("`//{}:all`", label.package_segments.join("/")))
            }
            TargetPattern::PackageTargets(_) | TargetPattern::SubtreeTargets(_) => None,
        })
        .collect();
    if subtrees.is_empty() {
        " — the pattern selected no discovered claim".to_string()
    } else {
        format!(
            " — the pattern selected no discovered claim; an exact label names one claim, and every \
             claim of its module is {}",
            subtrees.join(", ")
        )
    }
}

/// The claim-runner protocol's own "the subject was not reached" exit code. A claim that returns a
/// typed `ProcessExit::ExitFailure` carries a protocol verdict, not an OS status: code 1 (and any
/// other code) is the runner's definite refusal -- an observation that did not hold -- while code 2
/// is the runner saying it never reached the subject. That is the same 2 the invocation reserves for
/// `SubjectUnreached` (`invocation_exit_status`), and it is read HERE, at the typed claim-result
/// boundary, because a host command's exit code is not a claim-runner protocol result: a
/// `NotProcessExit` value, whatever integer it holds, is a non-Bool observation (`NotBool`), never a
/// protocol exit, and it stays did-not-hold above.
const CLAIM_RUNNER_UNREACHED_EXIT_CODE: i32 = 2;

/// One member's outcome as the route's verdict. An evaluated claim is read by the claim-arm rule
/// below. A known selected claim that cannot execute is ALWAYS the absence of an observation -- an
/// unobserved outcome carrying its cause (plan `claim_execution_consolidation` section 2: "A known
/// selected claim that cannot execute gets an unobserved outcome with its cause") -- a resolve
/// finding is not evidence that the claim evaluated and did not hold. Wildcard-free on both layers
/// so a new arm must be classified here.
fn claim_route_verdict(outcome: &cli_run::ClaimMemberOutcome) -> ClaimRouteVerdict {
    use cli_run::{ClaimMemberOutcome as M, EntryResolveRefusal as R};
    match outcome {
        M::Evaluated(o) => evaluated_claim_verdict(o),
        // Every resolve refusal is the absence of an observation, not a failing claim. The refusal's
        // kind (ClosureDiagnostics / EntryMissing / ResolveInfrastructure) stays on the line as the
        // typed `outcome=` and its text as `detail`; only the VERDICT is uniformly unobserved.
        M::Unresolved(R::ClosureDiagnostics { .. })
        | M::Unresolved(R::EntryMissing { .. })
        | M::Unresolved(R::ResolveInfrastructure { .. }) => ClaimRouteVerdict::ClaimUnobserved,
    }
}

/// The claim-arm reading: `Fail`, `NotBool` and a definite `ExitFailure` are observations that did
/// not hold; every other arm -- an error, a refusal, an unwind, a budget interrupt, and an
/// `ExitFailure` the runner raised as "subject unreached" (code 2) -- is the absence of an
/// observation and is never reported as a failing claim.
fn evaluated_claim_verdict(outcome: &cli_run::ClaimOutcome) -> ClaimRouteVerdict {
    use cli_run::ClaimOutcome as O;
    match outcome {
        O::Pass => ClaimRouteVerdict::ClaimHeld,
        // A typed ProcessExit refusal: code 2 is the claim-runner's own "unreached" protocol
        // result and belongs to the unobserved family; any other code is a definite refusal.
        O::ExitFailure { code, .. } => {
            if *code == CLAIM_RUNNER_UNREACHED_EXIT_CODE {
                ClaimRouteVerdict::ClaimUnobserved
            } else {
                ClaimRouteVerdict::ClaimDidNotHold
            }
        }
        O::Fail | O::NotBool { .. } => ClaimRouteVerdict::ClaimDidNotHold,
        // THE RUNNER'S REFUSAL, NOT THE SUBJECT'S FAILURE. A fixture the runner could not compile
        // produced no observation of any compile, and reporting it as a claim that did not hold
        // would put a broken harness in the same column as a witness that is wrong -- which is the
        // reading an expected-red enrollment agrees with. It is the absence of an observation.
        O::FixtureCheckRefused { .. } => ClaimRouteVerdict::ClaimUnobserved,
        O::RuntimeError { .. }
        | O::BudgetInterrupted { .. }
        | O::CompletedOverBudget { .. }
        | O::HostToolUnresolved { .. }
        | O::HostEffectRefused { .. }
        | O::CacheNamespaceUnobserved { .. }
        | O::Panicked { .. }
        | O::NotAttempted { .. } => ClaimRouteVerdict::ClaimUnobserved,
    }
}

/// `gunbc.target_invocation` `claim_route_termination`, mirrored: a definite failure dominates, an
/// unobserved member or an empty selection is `SubjectUnreached`.
fn claim_route_termination(verdicts: &[ClaimRouteVerdict]) -> Termination {
    if verdicts.contains(&ClaimRouteVerdict::ClaimDidNotHold) {
        Termination::ObservationDidNotHold
    } else if verdicts.contains(&ClaimRouteVerdict::ClaimUnobserved) || verdicts.is_empty() {
        Termination::SubjectUnreached
    } else {
        Termination::ObservationHeld
    }
}

/// The ONE FOLD: printed lines and the exit status are BOTH derived here, from the single
/// collection of per-claim outcomes the route established once. Nothing else computes the route's
/// verdict.
///
/// The fold keys on the claim IDENTITY (module path and function), so the contract "exactly one
/// outcome per identity" is enforced at the only place that turns outcomes into a result: a second
/// outcome for identity A is dropped and the run cannot certify SUCCESS -- though a definite failure
/// still keeps precedence over the duplicate in the exit status -- so a duplicated outcome for A can
/// never stand in for a missing B. Every kept identity's verdict is folded by the EXISTING rule
/// `claim_route_termination` -- the policy is not redesigned here.
struct ClaimRouteFold {
    lines: Vec<String>,
    verdicts: Vec<ClaimRouteVerdict>,
    duplicate: Option<String>,
    /// The operands (rendered) that selected no discovered claim, each already carrying its own located
    /// line in `lines`. `gunbc.target_invocation` `claim_route_unmatched_operands`, mirrored: they are not
    /// claims, so they are not counted among `verdicts`, and each folds into the exit as one unobserved
    /// result (`claim_route_batch_termination`), so a member another operand selected cannot stand in for
    /// an operand that selected nothing.
    unmatched: Vec<String>,
}

impl ClaimRouteFold {
    fn count(&self, verdict: ClaimRouteVerdict) -> usize {
        self.verdicts.iter().filter(|x| **x == verdict).count()
    }

    /// THE ONE EXIT STATUS. The existing `claim_route_termination` rule decides: a definite failure
    /// dominates (exit 1), otherwise an unobserved member or an empty selection is the subject
    /// unreached (exit 2), otherwise success (exit 0). A duplicated identity is a broken
    /// one-outcome-per-claim contract, so it blocks SUCCESS only: it upgrades a would-be success to
    /// the subject unreached, but it never overrides a definite failure (which still exits 1) and
    /// never softens an unobserved/empty result (which already exits 2).
    fn termination(&self) -> Termination {
        let base = claim_route_termination(&self.verdicts);
        if (self.duplicate.is_some() || !self.unmatched.is_empty())
            && base == Termination::ObservationHeld
        {
            Termination::SubjectUnreached
        } else {
            base
        }
    }
}

/// The label a member carries: its module path as package segments and its function as the target.
fn claim_route_member_label(m: &cli_run::ClaimRouteMember) -> Label {
    Label {
        package_segments: m.module_path.split('.').map(str::to_string).collect(),
        target: m.function.clone(),
    }
}

/// `gunbc.target_invocation` `claim_route_unmatched_operands`, mirrored: the operands no member's label lies
/// within. Selection is driven by the discovered corpus, so an exact label naming a claim that does not
/// exist -- or a set form over a package with no claims -- selects no member and would otherwise leave no
/// trace in the fold at all.
fn claim_route_unmatched_operands<'a>(
    patterns: &'a [TargetPattern],
    members: &[cli_run::ClaimRouteMember],
) -> Vec<&'a TargetPattern> {
    // Retain only the outstanding operands, in caller order. Each candidate is
    // converted once and can discharge several overlapping operands.
    let mut outstanding: Vec<_> = patterns.iter().map(|p| (p, p.model())).collect();
    for member in members {
        if outstanding.is_empty() {
            break;
        }
        let inner = Rc::new(patterns::TargetPattern::SingleTarget {
            label: claim_route_member_label(member).model(),
        });
        outstanding
            .retain(|(_, outer)| !patterns::target_pattern_within(inner.clone(), outer.clone()));
    }
    outstanding.into_iter().map(|(p, _)| p).collect()
}

fn claim_route_fold(
    patterns: &[TargetPattern],
    members: &[cli_run::ClaimRouteMember],
    standings: &[Option<ClaimEvalStepStanding>],
) -> ClaimRouteFold {
    let mut lines = Vec::with_capacity(members.len());
    let mut verdicts = Vec::with_capacity(members.len());
    let mut seen: std::collections::HashSet<(String, String)> = std::collections::HashSet::new();
    let mut duplicate = None;
    for (index, m) in members.iter().enumerate() {
        let label = render_label(&claim_route_member_label(m));
        if !seen.insert((m.module_path.clone(), m.function.clone())) {
            // This identity already carries an outcome. Keep the first printed line; refuse to
            // let the duplicate fold, so it cannot satisfy the contract in another claim's place.
            if duplicate.is_none() {
                duplicate = Some(label);
            }
            continue;
        }
        let verdict = claim_route_verdict(&m.outcome);
        let word = match verdict {
            ClaimRouteVerdict::ClaimHeld => CLAIM_ROUTE_VERDICT_WORD_HELD,
            ClaimRouteVerdict::ClaimDidNotHold => CLAIM_ROUTE_VERDICT_WORD_DID_NOT_HOLD,
            ClaimRouteVerdict::ClaimUnobserved => CLAIM_ROUTE_VERDICT_WORD_UNOBSERVED,
        };
        // THE ONE LINE, per the ruled schema:
        //   <label> <VERDICT> outcome=<kind> [cause=<token>] [code=<n>] [at=<file:line:col>] [detail="<quoted>"] eval_steps=<n> cpu_ms=<n>
        // `outcome` is the CLOSED kind name (never Rust Debug, which is not a schema); `cause` and
        // `code` are the only machine keys beyond the verdict; every free-text fact goes to `detail`,
        // the LAST field, double-quoted and single-line, and parsers never key on it. `at=` is emitted
        // only where a file:line:col is known -- on this revision no claim outcome carries one (the
        // raise path records a byte offset, not a line/col; a panic carries no location), so it stays
        // absent rather than fabricated. Populating it once a source location is carried on the
        // outcome is the deferred trigger, not this item.
        use cli_run::{ClaimMemberOutcome as M, ClaimOutcome as O};
        let (kind, cause, code, detail): (&str, Option<String>, Option<i32>, Option<String>) =
            match &m.outcome {
                M::Evaluated(o) => {
                    let cause = match o {
                        O::RuntimeError { cause, .. } => Some(cause.token().to_string()),
                        // The runner's own refusal of a fixture row: its token is the closed arm
                        // name, so `cause=` is a key and `detail=` carries the located text.
                        O::FixtureCheckRefused { cause } => Some(cause.token().to_string()),
                        O::CacheNamespaceUnobserved { cause, .. } => {
                            Some(cause.token().to_string())
                        }
                        // The cause token is the TYPED payload kind decided at the catch site, so a
                        // non-string panic renders `non_string_payload`, never `string_payload`.
                        O::Panicked { payload_kind, .. } => Some(payload_kind.token().to_string()),
                        _ => None,
                    };
                    let code = match o {
                        O::ExitFailure { code, .. } => Some(*code),
                        _ => None,
                    };
                    let detail = match o {
                        O::RuntimeError { message, .. } => Some(message.clone()),
                        O::Panicked { payload, .. } => Some(payload.clone()),
                        O::ExitFailure { reason, .. } => reason.clone(),
                        O::NotBool { got } => Some(got.clone()),
                        O::NotAttempted { halted_by } => Some(halted_by.clone()),
                        O::HostToolUnresolved { name, .. } => Some(name.clone()),
                        O::HostEffectRefused { operation, .. } => Some(operation.clone()),
                        O::FixtureCheckRefused { cause } => Some(cause.to_string()),
                        O::CacheNamespaceUnobserved { detail, .. } => Some(detail.clone()),
                        _ => None,
                    };
                    (cli_run::claim_outcome_kind(o), cause, code, detail)
                }
                M::Unresolved(r) => (r.kind(), None, None, Some(r.message().to_string())),
            };
        let mut line = format!("{label} {word} outcome={kind}");
        if let Some(cause) = &cause {
            line.push_str(&format!(" cause={cause}"));
        }
        if let Some(code) = code {
            line.push_str(&format!(" code={code}"));
        }
        if let Some(detail) = &detail {
            line.push_str(&format!(" detail={}", quote_detail(detail)));
        }
        line.push_str(&format!(" eval_steps={} cpu_ms={}", m.eval_steps, m.cpu_ms));
        if let Some(Some(standing)) = standings.get(index) {
            line.push_str(&claim_eval_step_standing_fields(standing));
        }
        lines.push(line);
        verdicts.push(verdict);
    }
    // EVERY OPERAND THAT SELECTED NOTHING IS LOCATED, after the members: the operand is the key (it is not a
    // claim identity, and none is invented for it), the verdict is UNOBSERVED because no observation was
    // taken, and `OperandSelectedNothing` is its closed kind.
    let mut unmatched = Vec::new();
    for pattern in claim_route_unmatched_operands(patterns, members) {
        let rendered = render_target_pattern(pattern);
        lines.push(format!(
            "{rendered} {CLAIM_ROUTE_VERDICT_WORD_UNOBSERVED} outcome={CLAIM_ROUTE_OUTCOME_KIND_OPERAND_SELECTED_NOTHING} detail={} eval_steps=0 cpu_ms=0",
            quote_detail("the operand selected no discovered claim")
        ));
        unmatched.push(rendered);
    }
    ClaimRouteFold {
        lines,
        verdicts,
        duplicate,
        unmatched,
    }
}

/// The `detail` field: one double-quoted, escaped, single-line string, so the human text (panic
/// payload verbatim, error message, exit reason, refusal message) is on the line for a reader but is
/// always the LAST free-text field a parser ignores. Backslashes and quotes are escaped and any line
/// break is folded to a space so the record stays one line.
fn quote_detail(text: &str) -> String {
    let mut out = String::with_capacity(text.len() + 2);
    out.push('"');
    for ch in text.chars() {
        match ch {
            '"' => out.push_str("\\\""),
            '\\' => out.push_str("\\\\"),
            '\n' | '\r' | '\t' => out.push(' '),
            c => out.push(c),
        }
    }
    out.push('"');
    out
}

/// THE CLAIM ROUTE: select the discovered claims the batch's patterns contain, evaluate each, print one
/// line per claim, fold the verdicts. THE BATCH IS ONE PROCESS AND ONE SELECTION: the selected modules
/// are read once (`cli_run::run_claim_route`'s selection), the claims are enumerated from them, and
/// each is matched against EVERY pattern -- so selection is driven by the discovered corpus rather
/// than by the operand list, and a claim two operands both denote is enrolled once, not twice. No
/// operand widens another: a pattern selects only what it contains, and no selected module changes
/// what another module's entry resolves against.
///
/// The subject is narrowed to the modules the patterns can reach BEFORE discovery, so a batch of exact
/// labels reads those modules rather than the corpus; the corpus roots arrive from the caller's
/// `admitted_source_roots` (the witness-layer roots when no option was given) and are the floor's own
/// authority for them.
fn claim_selection_scopes(patterns: &[TargetPattern]) -> Vec<cli_run::ClaimSelectionScope> {
    patterns
        .iter()
        .map(|pattern| match pattern {
            TargetPattern::SingleTarget(label) => cli_run::ClaimSelectionScope {
                module_segments: label.package_segments.clone(),
                beneath: false,
            },
            TargetPattern::PackageTargets(package) => cli_run::ClaimSelectionScope {
                module_segments: package.clone(),
                beneath: false,
            },
            TargetPattern::SubtreeTargets(package) => cli_run::ClaimSelectionScope {
                module_segments: package.clone(),
                beneath: true,
            },
        })
        .collect()
}

/// ONE HELD CLAIM'S EVAL-STEP STANDING, AS THE REQUIRED FLOOR JUDGES IT. `gunbc.target_invocation`
/// `ClaimRouteEvalStepStanding`, mirrored: the floor's answer reduced to whether it blocks, beside the budget
/// it was judged against, or no answer at all. The route decides none of it.
#[derive(Debug, Clone, PartialEq, Eq)]
enum ClaimEvalStepStanding {
    Admits { budget_steps: i64 },
    Blocks { budget_steps: i64 },
    Unjudged,
}

/// The fields that close a judged claim's line, after `cpu_ms=` (`gunbc.target_invocation`
/// `claim_route_eval_step_standing_of_line` reads them from the end): the keys are
/// `claim_route_eval_step_budget_key` and `claim_route_eval_step_standing_key`, the words
/// `claim_route_eval_step_standing_word_admits`, `_blocks` and `_unjudged`.
fn claim_eval_step_standing_fields(standing: &ClaimEvalStepStanding) -> String {
    match standing {
        ClaimEvalStepStanding::Admits { budget_steps } => format!(
            " {CLAIM_ROUTE_EVAL_STEP_BUDGET_KEY}={budget_steps} {CLAIM_ROUTE_EVAL_STEP_STANDING_KEY}={CLAIM_ROUTE_EVAL_STEP_STANDING_WORD_ADMITS}"
        ),
        ClaimEvalStepStanding::Blocks { budget_steps } => format!(
            " {CLAIM_ROUTE_EVAL_STEP_BUDGET_KEY}={budget_steps} {CLAIM_ROUTE_EVAL_STEP_STANDING_KEY}={CLAIM_ROUTE_EVAL_STEP_STANDING_WORD_BLOCKS}"
        ),
        ClaimEvalStepStanding::Unjudged => format!(
            " {CLAIM_ROUTE_EVAL_STEP_STANDING_KEY}={CLAIM_ROUTE_EVAL_STEP_STANDING_WORD_UNJUDGED}"
        ),
    }
}

/// The floor authority the standing is evaluated from, in the corpus this run reads -- the workspace's own
/// tree, as the floor's discovery authority is (`FLOOR_DISCOVERY_PRODUCER_ENTRY`).
const REQUIRED_FLOOR_STANDING_ENTRY: &str = "src/v2/workflow/required_floor.dag";
const REQUIRED_FLOOR_STANDING_FUNCTIONS: [&str; 5] = [
    "claim_eval_step_budget_for_identity",
    "claim_eval_step_standing_for_identity",
    "claim_eval_step_standing_blocks",
    "corpus_census_member_for",
    "corpus_census_eval_step_allowance",
];

/// `--eval-step-standing`: THE STANDING OF EVERY HELD CLAIM, aligned with `members`, judged by the required
/// floor's own chain, evaluated from the corpus this run reads, so the tiers, the rate, the census line and
/// the declared drop are the floor's and none of them is restated here. The budget is the floor's for the
/// identity: an identity `corpus_census_roster` names is judged ONLY by its corpus-census allowance
/// (`corpus_census_eval_step_allowance` over the bytes of the subject its row names), never by a tier;
/// every other identity by `claim_eval_step_budget_for_identity`. The standing is then
/// `claim_eval_step_standing_for_identity` over the claim's measured eval steps and that budget, and
/// `claim_eval_step_standing_blocks` decides it. A claim that did not hold or was not observed is not
/// judged: it is never stored, so its standing decides nothing. The floor's questions about a change's diff
/// (the edit tier, the enrolment margin) are not asked: a run has no base.
///
/// No answer is `Unjudged`, never a guess and never a fallback to another budget: the authority not
/// resolving makes every held claim unjudged; a census subject that cannot be read, or an allowance the
/// floor refuses, makes that claim unjudged; one evaluation failing makes that claim unjudged; each with
/// its cause on stderr.
fn claim_eval_step_standings(
    acquisition: &cli_run::DemandAcquisition,
    members: &[cli_run::ClaimRouteMember],
) -> Vec<Option<ClaimEvalStepStanding>> {
    let held: Vec<bool> = members
        .iter()
        .map(|m| claim_route_verdict(&m.outcome) == ClaimRouteVerdict::ClaimHeld)
        .collect();
    if !held.iter().any(|h| *h) {
        return vec![None; members.len()];
    }
    let entry = cli_run::process_workspace_root().join(REQUIRED_FLOOR_STANDING_ENTRY);
    let resolved = match acquisition
        .resolve_path(&entry.to_string_lossy(), &REQUIRED_FLOOR_STANDING_FUNCTIONS)
    {
        Ok(resolved) => resolved,
        Err(refusal) => {
            eprintln!(
                "claim route: eval-step standing unjudged: {} did not resolve: {}: {}",
                REQUIRED_FLOOR_STANDING_ENTRY,
                refusal.kind(),
                refusal.message()
            );
            return held
                .iter()
                .map(|h| h.then_some(ClaimEvalStepStanding::Unjudged))
                .collect();
        }
    };
    let ctx = cli_run::make_eval_context(
        &resolved.graph,
        resolved.source_indices,
        crate::v1_interpreter::ExecutionMode::Hermetic,
    );
    members
        .iter()
        .zip(held)
        .map(|(m, held)| {
            if !held {
                return None;
            }
            let identity = format!("{}.{}", m.module_path, m.function);
            Some(
                claim_eval_step_standing_of(&ctx, &identity, m.eval_steps).unwrap_or_else(
                    |cause| {
                        eprintln!(
                            "claim route: eval-step standing unjudged for {identity}: {cause}"
                        );
                        ClaimEvalStepStanding::Unjudged
                    },
                ),
            )
        })
        .collect()
}

/// THE FLOOR'S BUDGET FOR ONE IDENTITY. Membership in `corpus_census_roster` is asked of the floor
/// (`corpus_census_member_for`), never mirrored: a member's budget is its census allowance, derived by the
/// floor from the subject's bytes, which the host only reads (reading a file is transport); a refused
/// allowance refuses the judgement rather than falling back to the tier the identity would otherwise have.
fn claim_eval_step_budget_of(
    ctx: &crate::v1_interpreter::InterpContext,
    identity: &str,
    call: &dyn Fn(
        &str,
        &[(Option<String>, crate::v1_interpreter::Value)],
    ) -> Result<crate::v1_interpreter::Value, String>,
) -> Result<crate::v1_interpreter::Value, String> {
    use crate::v1_interpreter::{eval_data_item_value, str_value, Value};
    let named = |name: &str, value: Value| (Some(name.to_string()), value);
    let roster = eval_data_item_value(ctx, "v2.workflow.required_floor.corpus_census_roster")
        .map_err(|e| format!("corpus_census_roster: {e}"))?
        .ok_or_else(|| "corpus_census_roster is not in the floor's closure".to_string())?;
    let members = call(
        REQUIRED_FLOOR_STANDING_FUNCTIONS[3],
        &[
            named("identity", str_value(identity)),
            named("roster", roster),
        ],
    )?;
    let subject_path = match &members {
        Value::List(rows) if rows.is_empty() => None,
        Value::List(rows) => match rows.iter().next() {
            Some(Value::Record { fields, .. }) => match ctx.field(fields, "subject_path") {
                Some(Value::Str(path)) => Some(path.to_string()),
                _ => return Err("a corpus_census_roster row carries no subject_path".to_string()),
            },
            _ => return Err("a corpus_census_roster row is not a record".to_string()),
        },
        other => {
            return Err(format!(
                "corpus_census_member_for returned {}",
                ctx.format_value(other)
            ))
        }
    };
    let Some(subject_path) = subject_path else {
        return call(
            REQUIRED_FLOOR_STANDING_FUNCTIONS[0],
            &[named("identity", str_value(identity))],
        );
    };
    let subject = cli_run::process_workspace_root().join(&subject_path);
    let content = std::fs::read_to_string(&subject)
        .map_err(|e| format!("the corpus-census subject {subject_path} could not be read: {e}"))?;
    let allowance = call(
        REQUIRED_FLOOR_STANDING_FUNCTIONS[4],
        &[
            named("identity", str_value(identity)),
            named("subject_content", str_value(content)),
        ],
    )?;
    match &allowance {
        Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "CensusAllowanceDerived") => ctx
            .field(fields, "budget_steps")
            .cloned()
            .ok_or_else(|| "a derived census allowance carries no budget_steps".to_string()),
        Value::Variant {
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*variant_name, "CensusAllowanceRefused") => Err(format!(
            "the floor refused the corpus-census allowance: {}",
            match ctx.field(fields, "reason") {
                Some(reason) => ctx.format_value(reason),
                None => String::new(),
            }
        )),
        other => Err(format!(
            "corpus_census_eval_step_allowance returned {}",
            ctx.format_value(other)
        )),
    }
}

/// One identity through the floor's chain. The observed count is carried in the budget's own carrier
/// (`std.measure` `EvalStepCount`, the value the budget function returned) so the standing compares two
/// values of one type, as the floor does.
fn claim_eval_step_standing_of(
    ctx: &crate::v1_interpreter::InterpContext,
    identity: &str,
    eval_steps: u64,
) -> Result<ClaimEvalStepStanding, String> {
    use crate::v1_interpreter::{run_in_context_with_args, str_value, Value};
    let call = |function: &str, args: &[(Option<String>, Value)]| {
        run_in_context_with_args(ctx, &format!("v2.workflow.required_floor.{function}"), args)
            .map_err(|e| format!("{function}: {e}"))
    };
    let named = |name: &str, value: Value| (Some(name.to_string()), value);
    let budget = claim_eval_step_budget_of(ctx, identity, &call)?;
    let (budget_steps, observed) = match &budget {
        Value::Record { type_name, fields } => {
            let budget_steps = match ctx.field(fields, "count") {
                Some(Value::Int(n)) => *n,
                _ => {
                    return Err(format!(
                        "the budget is not a count: {}",
                        ctx.format_value(&budget)
                    ))
                }
            };
            let observed = i64::try_from(eval_steps)
                .map_err(|_| format!("{eval_steps} eval steps do not fit the count"))?;
            let observed_fields = fields
                .iter()
                .map(|(name, value)| {
                    if ctx.sym_eq(*name, "count") {
                        (*name, Value::Int(observed))
                    } else {
                        (*name, value.clone())
                    }
                })
                .collect();
            (
                budget_steps,
                Value::Record {
                    type_name: *type_name,
                    fields: std::rc::Rc::new(observed_fields),
                },
            )
        }
        other => {
            return Err(format!(
                "the budget is not a count: {}",
                ctx.format_value(other)
            ))
        }
    };
    let standing = call(
        REQUIRED_FLOOR_STANDING_FUNCTIONS[1],
        &[
            named("identity", str_value(identity)),
            named("observed_eval_steps", observed),
            named("budget_steps", budget),
        ],
    )?;
    match call(
        REQUIRED_FLOOR_STANDING_FUNCTIONS[2],
        &[named("standing", standing)],
    )? {
        Value::Bool(true) => Ok(ClaimEvalStepStanding::Blocks { budget_steps }),
        Value::Bool(false) => Ok(ClaimEvalStepStanding::Admits { budget_steps }),
        other => Err(format!(
            "claim_eval_step_standing_blocks returned {}",
            ctx.format_value(&other)
        )),
    }
}

// Convert each operand once per batch and each candidate once per lookup.
fn claim_selectors(
    operands: &[TargetPattern],
) -> (impl Fn(&str) -> bool, impl Fn(&str, &str) -> bool) {
    use patterns::TargetPattern as P;
    let claims: Vec<_> = operands.iter().map(TargetPattern::model).collect();
    let modules = claims.clone();
    let package = |path: &str| {
        Rc::new(labels::PackageName::PackagePath {
            segments: Rc::new(path.split('.').map(str::to_owned).collect()),
        })
    };
    let module_selected = move |path: &str| {
        let package = package(path);
        let inner = Rc::new(P::PackageTargets {
            package: package.clone(),
        });
        modules.iter().any(|outer| match outer.as_ref() {
            P::SingleTarget { label } => label.package == package,
            _ => patterns::target_pattern_within(inner.clone(), outer.clone()),
        })
    };
    let claim_selected = move |path: &str, function: &str| {
        let inner = Rc::new(P::SingleTarget {
            label: Rc::new(labels::Label {
                package: package(path),
                target: Rc::new(labels::TargetName {
                    name: function.to_owned(),
                }),
            }),
        });
        claims
            .iter()
            .any(|outer| patterns::target_pattern_within(inner.clone(), outer.clone()))
    };
    (module_selected, claim_selected)
}

fn run_claim_selection(
    patterns: &[TargetPattern],
    acquisition: Result<cli_run::DemandAcquisition, String>,
    execution_mode: crate::v1_interpreter::ExecutionMode,
    fixture_store: Option<std::rc::Rc<crate::recorded_fixture::RecordedFixtureStore>>,
    eval_step_standing: bool,
) -> InvocationOutcome {
    let rendered = patterns
        .iter()
        .map(render_target_pattern)
        .collect::<Vec<String>>()
        .join(", ");
    let (module_selected, claim_selected) = claim_selectors(patterns);
    let scopes = claim_selection_scopes(patterns);
    let (members, standings) = match acquisition.and_then(|acquisition| {
        let store = cli_run::resolved_program_store_beside_running_binary()
            .map_err(|refusal| refusal.to_string())?;
        let members = cli_run::run_claims(
            &acquisition,
            &scopes,
            &module_selected,
            &claim_selected,
            execution_mode,
            fixture_store,
            store.as_deref(),
        )?;
        let standings = if eval_step_standing {
            claim_eval_step_standings(&acquisition, &members)
        } else {
            Vec::new()
        };
        Ok((members, standings))
    }) {
        Ok(judged) => judged,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("claim route: {rendered} — {cause}"),
            }
        }
    };
    // Both the printed lines and the exit status come from the ONE fold over this collection.
    let fold = claim_route_fold(patterns, &members, &standings);
    for line in &fold.lines {
        println!("{line}");
    }
    // The expectation frontier, AFTER the located lines and ON STDERR. The two channels are the
    // boundary: stdout is the machine-readable line schema a decoder keys on, and this receipt is a
    // diagnostic about the subject, not an outcome — putting it on stdout would make a parser decide
    // whether an unrelated line is a claim. It is the same call the legacy batch made, through the one
    // renderer in `v1_interpreter`, so the consumer at
    // `dag/test/claim/expectation_frontier_witness.dag` reads the identical line from a `gunbc test`
    // child and the claim route is not a route that loses an observation on the way to becoming the
    // only one. Empty tally prints nothing: the negative half of that pair is the point.
    if let Some(line) = crate::v1_interpreter::expectation_frontier_receipt_line() {
        eprintln!("{line}");
    }
    let held = fold.count(ClaimRouteVerdict::ClaimHeld);
    let did_not_hold = fold.count(ClaimRouteVerdict::ClaimDidNotHold);
    let unobserved = fold.count(ClaimRouteVerdict::ClaimUnobserved);
    let selected = fold.verdicts.len();
    if let Some(label) = fold.duplicate.as_deref() {
        return InvocationOutcome {
            termination: fold.termination(),
            message: format!(
                "claim route: {rendered} — {label} carries more than one outcome; the route owes \
                 exactly one outcome per claim identity ({selected} claim(s): {held} held, \
                 {did_not_hold} did not hold, {unobserved} unobserved)",
            ),
        };
    }
    let mut note = if fold.verdicts.is_empty() {
        claim_route_empty_selection_note(patterns)
    } else {
        String::new()
    };
    if !fold.unmatched.is_empty() {
        note.push_str(&format!(
            " — {} operand(s) selected no discovered claim: {}",
            fold.unmatched.len(),
            fold.unmatched.join(", ")
        ));
    }
    InvocationOutcome {
        termination: fold.termination(),
        message: format!(
            "claim route: {rendered} — {selected} claim(s): {held} held, {did_not_hold} did not \
             hold, {unobserved} unobserved{note}",
        ),
    }
}

/// THE IDENTITY THIS BINARY CARRIES: the build slice it was compiled from, stamped by build.rs
/// through `cli_run::build_slice_identity`. It is in the binary's bytes, so it travels with every
/// copy (a store blob, a scratch path, a guest's staged seed) and no file beside the binary is read.
pub const CARRIED_BUILD_SLICE_IDENTITY: &str = env!("GUNBC_BUILD_SLICE_IDENTITY");

/// THE OTHER CAUSAL INPUT THIS BINARY CARRIES: the toolchain that compiled it, observed by build.rs
/// under the same pin this checkout declares. Read together with `CARRIED_BUILD_SLICE_IDENTITY` by
/// `closure_identity::transform_content_digest`, which folds the two into the native compiler's
/// identity; neither is the identity on its own. Carried rather than observed at run time because
/// the image's causes are fixed when it is built, and because the guest or store unit that runs a
/// copied binary may have no toolchain to observe.
pub const CARRIED_BUILD_TOOLCHAIN_IDENTITY: &str = env!("GUNBC_BUILD_TOOLCHAIN_IDENTITY");

/// `gunbc.target_invocation` `BinaryProvenanceObservation`, mirrored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinaryProvenanceObservation {
    Observed {
        binary: String,
        carried: String,
        checkout: String,
    },
    CheckoutSliceUnreadable {
        binary: String,
        reason: String,
    },
}

/// `gunbc.target_invocation` `BinaryFreshness`, mirrored.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum BinaryFreshness {
    Fresh {
        binary: String,
        identity: String,
    },
    Stale {
        binary: String,
        carried: String,
        checkout: String,
    },
    Undecided {
        binary: String,
        reason: String,
    },
}

/// `gunbc.target_invocation` `assess_binary_freshness`, mirrored arm for arm.
pub fn assess_binary_freshness(observed: &BinaryProvenanceObservation) -> BinaryFreshness {
    match observed {
        BinaryProvenanceObservation::CheckoutSliceUnreadable { binary, reason } => {
            BinaryFreshness::Undecided {
                binary: binary.clone(),
                reason: reason.clone(),
            }
        }
        BinaryProvenanceObservation::Observed {
            binary,
            carried,
            checkout,
        } => {
            if carried == checkout {
                BinaryFreshness::Fresh {
                    binary: binary.clone(),
                    identity: carried.clone(),
                }
            } else {
                BinaryFreshness::Stale {
                    binary: binary.clone(),
                    carried: carried.clone(),
                    checkout: checkout.clone(),
                }
            }
        }
    }
}

/// `gunbc.target_invocation` `binary_freshness_rendered`, mirrored.
pub fn binary_freshness_rendered(f: &BinaryFreshness) -> String {
    match f {
        BinaryFreshness::Fresh { binary, identity } => {
            format!("gunbc test: binary fresh against this checkout's build slice: {binary} ({identity})")
        }
        BinaryFreshness::Stale {
            binary,
            carried,
            checkout,
        } => format!(
            "gunbc test: REFUSED cause=StaleBinary — {binary}: it was built from build slice {carried} and this checkout's build slice is {checkout}; rebuild before measuring"
        ),
        BinaryFreshness::Undecided { binary, reason } => {
            format!("gunbc test: REFUSED cause=BinaryFreshnessUndecided — {binary}: {reason}")
        }
    }
}

/// The effectful half: derive this checkout's build-slice identity, by the same function that
/// stamped `carried`. A slice that cannot be read refuses. It is never a pass because the
/// question could not be asked. `binary` names the running program in the message only.
/// `gunbc build-slice-identity --checkout <dir>`: the two sides of the freshness equality
/// `assess_binary_freshness` judges, printed for a caller that keys binaries on them (ctrl's
/// interpreter store). `checkout` is the one derivation `observe_binary_provenance_of` runs;
/// `carried` is this binary's stamp. Equality is the caller's question, not this verb's.
pub fn build_slice_identity_report(checkout: &std::path::Path) -> Result<String, String> {
    let derived =
        cli_run::build_slice_identity::build_slice_identity(checkout).map_err(|cause| {
            format!(
                "the build slice of {} cannot be derived: {cause}",
                checkout.display()
            )
        })?;
    Ok(format!(
        "checkout {derived}\ncarried {CARRIED_BUILD_SLICE_IDENTITY}\n"
    ))
}

pub fn observe_binary_provenance_of(
    binary: &str,
    carried: &str,
    workspace: &std::path::Path,
) -> BinaryProvenanceObservation {
    match cli_run::build_slice_identity::build_slice_identity(workspace) {
        Ok(checkout) => BinaryProvenanceObservation::Observed {
            binary: binary.to_string(),
            carried: carried.to_string(),
            checkout,
        },
        Err(cause) => BinaryProvenanceObservation::CheckoutSliceUnreadable {
            binary: binary.to_string(),
            reason: format!(
                "this checkout's build slice cannot be derived under {}: {cause}",
                workspace.display()
            ),
        },
    }
}

fn observe_binary_provenance() -> BinaryProvenanceObservation {
    let binary = std::env::current_exe()
        .map(|exe| exe.display().to_string())
        .unwrap_or_else(|e| format!("<current_exe unreadable: {e}>"));
    observe_binary_provenance_of(
        &binary,
        CARRIED_BUILD_SLICE_IDENTITY,
        &cli_run::process_workspace_root(),
    )
}

/// THE INVOCATION'S FIRST ACT: refuse a binary that does not answer for this checkout's build
/// slice (`gunbc.target_invocation` `assess_binary_freshness`), then route. Kept beside `test_verb`
/// rather than inside it so the routing tests stay a function of the operand alone.
/// WHAT A `gunbc test` INVOCATION ASKED FOR, as the CLI collected it. One struct rather than six
/// parameters, because the admission below reads all of it together: the batch route decides whether the
/// mode and the corpus may be spelled at all, so the operands and the options are one decision, not two.
///
/// `gunbc.target_invocation` mirrors: the operand list is admitted by `admit_test_operands`, the options
/// by `admit_test_execution_mode` and `admit_test_source_roots`, each keyed on `test_selection_batch_route`.
pub struct TestInvocationOptions {
    /// Absolute labels and target patterns, as typed. At least one; an empty batch refuses.
    pub operands: Vec<String>,
    pub hermetic: bool,
    pub wet: bool,
    pub record: bool,
    pub fixture_store: Option<String>,
    /// Corpus the batch's labels are looked up in, replacing the default witness-layer roots.
    pub source_roots: Vec<String>,
    /// `--eval-step-standing`: judge each held claim's eval steps by the required floor's step standing
    /// for its identity and print it on the claim's line (`claim_eval_step_standings`).
    pub eval_step_standing: bool,
    /// The global `--dry-run`, handed over by the verb kernel the way `run` and `stage0` hand it over.
    /// It is a demand that NO service call be made, so the route either honours it (a hermetic claim
    /// batch, where it agrees with the claim default) or refuses it typed: `--wet` and `--record` run
    /// real effects, a native batch runs a real test binary, and a remote dispatch is itself a service
    /// call. Never a mode of its own, and never silently dropped.
    pub dry_run: bool,
}

impl TestInvocationOptions {
    /// The options a hand-off or a witness uses: one operand, default corpus, default mode.
    pub fn single_operand(operand: &str) -> Self {
        Self {
            operands: vec![operand.to_string()],
            hermetic: false,
            wet: false,
            record: false,
            fixture_store: None,
            source_roots: Vec::new(),
            eval_step_standing: false,
            dry_run: false,
        }
    }

    /// The first mode flag spelled, in the order `--hermetic --wet --record`: `None` means the mode is
    /// unspelled, which is a GRANT of Hermetic rather than a failure.
    fn spelled_mode_flag(&self) -> Option<&'static str> {
        [
            (self.hermetic, "--hermetic"),
            (self.wet, "--wet"),
            (self.record, "--record"),
        ]
        .into_iter()
        .find(|(set, _)| *set)
        .map(|(_, name)| name)
    }

    /// THE OPTION SURFACE, ADMITTED ONCE FOR THE WHOLE BATCH. THE DECISION is
    /// `gunbc.target_invocation` `admit_test_execution_mode`; this function is its arm-for-arm host
    /// mirror, and the in-file witness module `admission_differential` runs BOTH realizations over every
    /// combination of the input bits and refuses on any variant-name or payload divergence -- the
    /// two cannot drift without a cargo test going red. The result is TYPED (`TestExecutionModeAdmissionHost`
    /// mirrors the .dag union variant for variant); prose appears only in
    /// `test_execution_mode_refusal_text`, at the boundary where a refusal is reported.
    ///
    /// Five claim-batch refusals, each naming what the caller typed: two mode flags (Record is a mode
    /// of its own, so `--record --wet` is a conflict rather than a combination -- naming BOTH is what
    /// lets a reader correct it); `--record` with nowhere to write; a fixture store with no mode to
    /// belong to; and `--dry-run` spelled with `--wet` or with `--record`, the two modes whose whole
    /// point is that effects really happen. On a non-claim batch the FIRST spelled claim-route option
    /// is refused, in host order. `--dry-run` is no mode of its own: with nothing else spelled it
    /// agrees with the claim route's Hermetic default and is honoured by handing the flag to
    /// `execution_mode_for`. With nothing spelled this returns `GrantedUnspelled` and the caller's
    /// `execution_mode_for` supplies Hermetic, which is what every existing `gunbc test <label>`
    /// depends on -- there is deliberately no refusal arm for an unspelled mode.
    pub fn admit_test_execution_mode_typed(
        &self,
        is_claim: bool,
    ) -> TestExecutionModeAdmissionHost {
        let store = self.fixture_store.as_deref().unwrap_or("");
        let store_spelled = self.fixture_store.is_some();
        let store_nonblank = !store.trim().is_empty();
        use crate::v1_interpreter::ExecutionMode;
        if !is_claim {
            // THE FIRST SPELLED OPTION, IN HOST ORDER: mode flag in `--hermetic`, `--wet`,
            // `--record` order (the same order `spelled_mode_flag` reads), then `--fixture-store`,
            // `--source-root`, `--eval-step-standing`, `--dry-run`.
            if self.hermetic {
                return TestExecutionModeAdmissionHost::Denied {
                    cause: TestExecutionModeRefusalHost::OptionOnOtherRoute {
                        option: "--hermetic",
                    },
                };
            }
            if self.wet {
                return TestExecutionModeAdmissionHost::Denied {
                    cause: TestExecutionModeRefusalHost::OptionOnOtherRoute { option: "--wet" },
                };
            }
            if self.record {
                return TestExecutionModeAdmissionHost::Denied {
                    cause: TestExecutionModeRefusalHost::OptionOnOtherRoute { option: "--record" },
                };
            }
            if store_spelled {
                return TestExecutionModeAdmissionHost::Denied {
                    cause: TestExecutionModeRefusalHost::OptionOnOtherRoute {
                        option: "--fixture-store",
                    },
                };
            }
            if !self.source_roots.is_empty() {
                return TestExecutionModeAdmissionHost::Denied {
                    cause: TestExecutionModeRefusalHost::OptionOnOtherRoute {
                        option: "--source-root",
                    },
                };
            }
            if self.eval_step_standing {
                return TestExecutionModeAdmissionHost::Denied {
                    cause: TestExecutionModeRefusalHost::OptionOnOtherRoute {
                        option: "--eval-step-standing",
                    },
                };
            }
            if self.dry_run {
                return TestExecutionModeAdmissionHost::Denied {
                    cause: TestExecutionModeRefusalHost::OptionOnOtherRoute {
                        option: "--dry-run",
                    },
                };
            }
            return TestExecutionModeAdmissionHost::GrantedUnspelled;
        }
        // THE CLAIM BATCH. THE ORDER IS THE DECISION, shared with the .dag: the two-mode conflict
        // first (flags read in `--hermetic`, `--wet`, `--record` order; the first two spelled are
        // named), then `--dry-run` against each effects mode, then the fixture-store arms, then the
        // grant.
        if self.hermetic && self.wet {
            return TestExecutionModeAdmissionHost::Denied {
                cause: TestExecutionModeRefusalHost::TwoModeFlags {
                    first: "--hermetic",
                    second: "--wet",
                },
            };
        }
        if self.hermetic && self.record {
            return TestExecutionModeAdmissionHost::Denied {
                cause: TestExecutionModeRefusalHost::TwoModeFlags {
                    first: "--hermetic",
                    second: "--record",
                },
            };
        }
        if self.wet && self.record {
            return TestExecutionModeAdmissionHost::Denied {
                cause: TestExecutionModeRefusalHost::TwoModeFlags {
                    first: "--wet",
                    second: "--record",
                },
            };
        }
        if self.dry_run && self.wet {
            return TestExecutionModeAdmissionHost::Denied {
                cause: TestExecutionModeRefusalHost::DryRunRequestsWetEffects,
            };
        }
        if self.dry_run && self.record {
            return TestExecutionModeAdmissionHost::Denied {
                cause: TestExecutionModeRefusalHost::DryRunRequestsRecordedEffects,
            };
        }
        if self.record && !store_nonblank {
            return TestExecutionModeAdmissionHost::Denied {
                cause: TestExecutionModeRefusalHost::RecordWithoutFixtureStore,
            };
        }
        if store_nonblank && !self.record && !self.hermetic {
            return TestExecutionModeAdmissionHost::Denied {
                cause: TestExecutionModeRefusalHost::FixtureStoreWithoutMode,
            };
        }
        if self.record {
            return TestExecutionModeAdmissionHost::Granted {
                mode: ExecutionMode::Record,
            };
        }
        if self.wet {
            return TestExecutionModeAdmissionHost::Granted {
                mode: ExecutionMode::Wet,
            };
        }
        if self.hermetic {
            return TestExecutionModeAdmissionHost::Granted {
                mode: ExecutionMode::Hermetic,
            };
        }
        TestExecutionModeAdmissionHost::GrantedUnspelled
    }

    /// The boundary's renderer: prose lives ONLY here, generated from the typed cause. The decision
    /// itself is `admit_test_execution_mode_typed` (mirroring the .dag authority); this function
    /// refuses to decide anything.
    fn admitted_execution_mode(
        &self,
    ) -> Result<Option<crate::v1_interpreter::ExecutionMode>, String> {
        match self.admit_test_execution_mode_typed(true) {
            TestExecutionModeAdmissionHost::Granted { mode } => Ok(Some(mode)),
            TestExecutionModeAdmissionHost::GrantedUnspelled => Ok(None),
            TestExecutionModeAdmissionHost::Denied { cause } => {
                Err(test_execution_mode_refusal_text(&cause))
            }
        }
    }

    fn fixture_store_path(&self) -> Option<std::path::PathBuf> {
        self.fixture_store
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(std::path::PathBuf::from)
    }

    /// `gunbc.target_invocation` `admit_test_source_roots`, mirrored. THE REPLACE-NOT-APPEND RULE IS IN
    /// THE SHAPE: this returns the corpus the route will read, and the route reads only what it returns,
    /// so `default_roots` is a parameter here rather than something the route adds later -- an option
    /// given leaves the defaults nowhere to reappear. The control that makes that readable gives one
    /// root and asserts no default is among the granted roots.
    /// THE PURE HALF of `admitted_source_roots`: a spelled root that is blank refuses from the argv
    /// alone, so the early admission can refuse it before the prelude, and `reading_outcome` carries
    /// the answer into BOTH arms of the early gate (all-bound and unanimous). Walkability is the
    /// envelope half and stays with the route. One source for the sentence: `admitted_source_roots`
    /// calls this, so the early refusal and the body's cannot drift.
    fn blank_source_root_refusal(&self) -> Option<String> {
        self.source_roots
            .iter()
            .any(|r| r.trim().is_empty())
            .then(|| {
                "--source-root was given without a value; a root is a directory the module index walks"
                    .to_string()
            })
    }

    fn admitted_source_roots(&self, default_roots: &[String]) -> Result<Vec<String>, String> {
        if self.source_roots.is_empty() {
            return Ok(default_roots.to_vec());
        }
        if let Some(reason) = self.blank_source_root_refusal() {
            return Err(reason);
        }
        // `gunbc.target_invocation` `test_source_root_not_walkable`: a root the walk cannot read refuses
        // here rather than reaching the route, because an unreadable root selects no claims and the batch
        // would report "selected no discovered claim" -- a true sentence about the wrong subject.
        for root in &self.source_roots {
            if let Some(reason) = test_source_root_not_walkable(root) {
                return Err(format!("--source-root {root} cannot be read: {reason}"));
            }
        }
        Ok(self.source_roots.clone())
    }
}

/// WHY ONE INVOCATION RUNS ONE ROUTE. The counts are in the message because the remedy is to pass
/// separate invocations, and a reader needs to know what was mixed with what.
fn mixed_batch_refusal(native: usize, claim: usize, exact: usize) -> InvocationOutcome {
    InvocationOutcome {
        termination: Termination::Refused,
        message: format!(
            "gunbc test: one invocation runs one route's batch; this mixed {native} native, {claim} claim and {exact} registry operand(s). Pass them as separate invocations -- an invocation's result is derived by one rule, and a mixed batch would have two",
        ),
    }
}

/// THE ONE REFUSAL SHAPE FOR AN OPTION THE BATCH'S ROUTE CANNOT RECEIVE. Names the option, the route
/// it was spelled on, and the reason -- the reason differs per option, so it is passed in rather than
/// written twice.
fn option_on_other_route_refusal(option: &str, route: &str, why: &str) -> InvocationOutcome {
    InvocationOutcome {
        termination: Termination::Refused,
        message: format!("gunbc test: {option} is a claim-route option; {route}. {why}"),
    }
}

/// `gunbc.target_invocation` `test_source_root_not_walkable`, mirrored: `Some(reason)` when the walk could
/// not read this root. Absence is reported distinctly from emptiness, because the two have different
/// remedies -- a missing root is a typo or a deleted directory, an empty one is a corpus with no claims in
/// it, which is a legitimate (if suspicious) request.
fn test_source_root_not_walkable(root: &str) -> Option<String> {
    let path = std::path::Path::new(root);
    if !path.exists() {
        return Some("no such path".to_string());
    }
    if !path.is_dir() {
        return Some("it is not a directory".to_string());
    }
    match std::fs::read_dir(path) {
        Ok(_) => None,
        Err(error) => Some(error.to_string()),
    }
}

/// WHY THE NATIVE AND REGISTRY ROUTES STILL ANSWER ONE OPERAND. Both enumerate a population the caller
/// cannot see (the native compiler's build graph; one registry binding), so a second operand is not a
/// second claim added to a batch -- it is a second run whose result the route's fold has no rule for.
/// The plan's batch is the CLAIM batch; widening these two is a change to those routes, not to this one.
fn single_operand_route_refusal(route: &str, count: usize) -> InvocationOutcome {
    InvocationOutcome {
        termination: Termination::Refused,
        message: format!(
            "gunbc test: the {route} route runs one operand per invocation and this named {count}; the batch form is the claim route's (claim-entrypoints-cutover, gunb-ai/gunbc#16872)",
        ),
    }
}

pub fn test_verb_checked(options: &TestInvocationOptions) -> InvocationOutcome {
    // THE DECIDABLE REFUSALS, BEFORE ANY HOST EFFECT (gunb-ai/gunbc#18210 review P1, round 3).
    // THE RULE: everything refused here is decided WITHOUT the promotion probe, so no answer here
    // can turn on what the roots hold. The prelude may do real host work -- the user-work re-exec
    // and the memory-cgroup bind can call systemctl, re-exec through systemd-run and write cgroup
    // state -- and a request that was ALWAYS going to refuse must not pay for it. The body below
    // repeats every check (defence in depth); what this block guarantees is ORDER.
    //   * The boundary read, the operand fold and the empty-batch refusal are pure (the fold reads
    //     only the generated boundary and universes), so their refusals -- including a classification
    //     refusal, which round 2 found being discarded and re-reported after the prelude -- return
    //     here, before any host effect.
    //   * When every exact label in the batch is registry-bound, promotion cannot move any operand:
    //     the body's OWN pure decision (`reading_outcome`: option, mixed-batch, claim-mode,
    //     blank-root, single-operand) runs here -- every refusal the body
    //     would reach without the probe, from one enumeration rather than a hand-kept copy (round 4).
    //   * When an exact label is UNBOUND, the batch's class is the probe's answer. A combination
    //     refused under EVERY class promotion could produce (e.g. `--wet --dry-run`, refused on the
    //     claim batch AND on a non-claim batch) is still decidable and is refused here; only
    //     refusals whose answer DEPENDS on the promoted class wait, and the body runs them after the
    //     prelude and before any producer. The probe itself -- a census walk and module reads in
    //     `cli_run::demand_acquire`, read-only unless `GUNBC_READ_SET_OUT` asks for a receipt, which
    //     an ordinary invocation does not -- never runs outside the envelope this line would open.
    let classes = match classify_decidable(options) {
        Ok(classes) => classes,
        Err(refused) => return refused,
    };
    if classes
        .exact
        .iter()
        .all(|label| instrument_registry_binds(label))
    {
        // THE BODY'S OWN PURE DECISION for a finished class reading (round 4): option, mixed-batch,
        // claim-mode, blank-root and single-operand refusals all run here,
        // so every refusal the body would reach WITHOUT the probe is hoisted, not one of them by
        // hand-maintained copy. `reading_outcome` is the single enumeration of that decision; the
        // body repeats it after the prelude as defence in depth.
        if let Some(refused) = reading_outcome(&classes, options) {
            return refused;
        }
    } else if let Some(refused) = unanimous_promotion_refusal(&classes, options) {
        return refused;
    }
    cli_run::user_work_scope::reexec_into_user_work_slice_if_owed();
    // THE SECOND ACT, BEFORE ANY PRODUCER: bind this process to a kernel memory limit when the
    // invocation asked for one (`GUNBC_BIND_MEMORY_CGROUP_BYTES`, gunbc.host.memory_cgroup_binding --
    // the same bind claim_executor takes; claim_batch took it too until the cutover deleted it) at gunbc.emitted_subject_build_gate
    // native_step_memory_trip, the slot's MemoryHigh less a declared headroom. The required
    // `witnesses` job passes that input only where a job owns a bounded cgroup
    // (gunbc.runner.runner_slot_desired gunbc_runner_slot_job_cgroup_ownership decides; today a fleet job
    // is the deprivileged job user under a root unit and the governor's leaf lives at the cgroup
    // root, and the climb is gunbc.guarantee_stall native_step_trip_awaits_fleet_job_cgroup_stall).
    // A refused bind stops the line: the run asked to be bounded and is not.
    let bind = crate::memory_governor::apply_memory_cgroup_bind();
    eprintln!("{}", crate::memory_governor::cgroup_bind_note(&bind));
    if let Some(diagnostic) = crate::memory_governor::cgroup_bind_refusal_diagnostic(&bind) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: diagnostic,
        };
    }
    // THE THIRD ACT: what bounds this run, decided and READ before the producer. The required job
    // passes `GUNBC_MEMORY_ENVELOPE_REQUIRED=slot` on every subject step
    // (gunbc.emitted_subject_build_gate native_step_memory_envelope_env_name): a cgroup memory.max
    // must already bind the step -- the fleet slot's -- and a run none binds is refused, because a
    // required step that cannot say what bounded it is not the measurement the gate names
    // (operator ruling 2026-10-09: a fixed hard maximum, swap refused, a peak-and-swap receipt,
    // no larger-runner retry).
    let envelope = match memory_envelope_requirement(&bind) {
        Ok(envelope) => envelope,
        Err(refusal) => {
            eprintln!("{refusal}");
            return InvocationOutcome {
                termination: Termination::Refused,
                message: refusal,
            };
        }
    };
    let outcome = test_verb_after(
        options,
        &assess_binary_freshness(&observe_binary_provenance()),
    );
    // THE PEAK-AND-SWAP RECEIPT, after the producer and whatever it spawned have run: read from
    // the cgroup that bounds the step (every child process was charged to it), against the
    // reading taken before the producer, so a cgroup that outlives the step -- the slot's --
    // reports what THIS step added. A violated envelope -- an OOM kill, swap charged, or a swap
    // counter that cannot be read -- is a refusal even over a producer that held, because "no
    // thrashing, ever" is part of the verdict.
    match memory_envelope_receipt(&envelope) {
        None => outcome,
        Some(Ok(receipt)) => {
            eprintln!("{receipt}");
            outcome
        }
        Some(Err(violation)) => {
            eprintln!("{violation}");
            InvocationOutcome {
                termination: Termination::Refused,
                message: format!("{}\n{violation}", outcome.message),
            }
        }
    }
}

/// Authority: `gunbc.emitted_subject_build_gate` `native_step_memory_envelope_env_name` and
/// `native_step_memory_envelope_slot_value` (the latter the projection of `gunbc.host.memory_envelope`
/// `EnvelopeSlotRequired`), pinned by `test.claim.compiler_gate_emit_build_lane_witness`
/// `the_seed_envelope_requirement_inputs_are_the_dag_rows`.
const MEMORY_ENVELOPE_REQUIRED_ENV: &str = "GUNBC_MEMORY_ENVELOPE_REQUIRED";
const MEMORY_ENVELOPE_SLOT_VALUE: &str = "slot";

/// Authority: `gunbc.host.memory_envelope` `MemoryEnvelopeRequirement`. Absent and unreadable are
/// different answers, exactly as for the bind request.
#[derive(Debug, Clone, PartialEq, Eq)]
enum MemoryEnvelopeRequirement {
    NotRequested,
    SlotRequired,
    Unreadable { raw: String },
}

/// Authority: `gunbc.host.memory_envelope` `MemoryEnvelopeGrain` / `memory_envelope_grain_label`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum MemoryEnvelopeGrain {
    Leaf,
    Existing,
    Slot,
}

impl MemoryEnvelopeGrain {
    fn label(self) -> &'static str {
        match self {
            MemoryEnvelopeGrain::Leaf => "leaf",
            MemoryEnvelopeGrain::Existing => "existing",
            MemoryEnvelopeGrain::Slot => "slot",
        }
    }
}

/// Authority: `gunbc.host.memory_envelope` `MemoryEnvelopeRefusalCause`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum MemoryEnvelopeRefusalCause {
    GrainUnknown { raw: String },
    Absent { grain: MemoryEnvelopeGrain },
}

/// Authority: `gunbc.host.memory_envelope` `MemoryEnvelopeDecision`.
#[derive(Debug, Clone, PartialEq, Eq)]
enum MemoryEnvelopeDecision {
    NotRequired,
    Bounded { grain: MemoryEnvelopeGrain },
    Refused { cause: MemoryEnvelopeRefusalCause },
}

/// Mirror of `gunbc.host.memory_envelope` `memory_envelope_requirement_from_text`.
fn memory_envelope_requirement_from_text(raw: Option<&str>) -> MemoryEnvelopeRequirement {
    match raw {
        None => MemoryEnvelopeRequirement::NotRequested,
        Some(v) if v == MEMORY_ENVELOPE_SLOT_VALUE => MemoryEnvelopeRequirement::SlotRequired,
        Some(v) => MemoryEnvelopeRequirement::Unreadable { raw: v.to_string() },
    }
}

/// THE PURE DECISION, mirroring `gunbc.host.memory_envelope` `memory_envelope_decision` arm for arm:
/// every input is a parameter so the discriminating cases -- above all a slot requirement over a
/// process no numeric memory.max binds, which must refuse -- are reachable from a test on any
/// machine. `numeric_max_binds` is the governor's `binding_cap_cgroup_dir` walk, read once by the
/// shell below; a body of `max` is no limit.
fn memory_envelope_decision(
    bind: &crate::memory_governor::CgroupBindDecision,
    requirement: &MemoryEnvelopeRequirement,
    numeric_max_binds: bool,
) -> MemoryEnvelopeDecision {
    use crate::memory_governor::CgroupBindDecision as Bind;
    let bounded_or_absent = |grain: MemoryEnvelopeGrain| {
        if numeric_max_binds {
            MemoryEnvelopeDecision::Bounded { grain }
        } else {
            MemoryEnvelopeDecision::Refused {
                cause: MemoryEnvelopeRefusalCause::Absent { grain },
            }
        }
    };
    match requirement {
        MemoryEnvelopeRequirement::Unreadable { raw } => MemoryEnvelopeDecision::Refused {
            cause: MemoryEnvelopeRefusalCause::GrainUnknown { raw: raw.clone() },
        },
        MemoryEnvelopeRequirement::NotRequested => match bind {
            Bind::Applicable { .. } => bounded_or_absent(MemoryEnvelopeGrain::Leaf),
            Bind::UnnecessaryLimitAlreadyBinds { .. } => {
                bounded_or_absent(MemoryEnvelopeGrain::Existing)
            }
            Bind::NotRequested => MemoryEnvelopeDecision::NotRequired,
            Bind::Refused { .. } => MemoryEnvelopeDecision::Refused {
                cause: MemoryEnvelopeRefusalCause::Absent {
                    grain: MemoryEnvelopeGrain::Leaf,
                },
            },
        },
        MemoryEnvelopeRequirement::SlotRequired => match bind {
            Bind::Applicable { .. } => bounded_or_absent(MemoryEnvelopeGrain::Leaf),
            Bind::UnnecessaryLimitAlreadyBinds { .. } => {
                bounded_or_absent(MemoryEnvelopeGrain::Existing)
            }
            Bind::NotRequested => bounded_or_absent(MemoryEnvelopeGrain::Slot),
            Bind::Refused { .. } => MemoryEnvelopeDecision::Refused {
                cause: MemoryEnvelopeRefusalCause::Absent {
                    grain: MemoryEnvelopeGrain::Leaf,
                },
            },
        },
    }
}

/// THE PURE VERDICT, mirroring `gunbc.host.memory_envelope` `memory_envelope_verdict`: violated on any
/// OOM kill the step added, any swap resident at exit, an unreadable swap gauge, a swap peak that
/// rose during the step, or a swap peak that could not be observed (`None`: no memory.swap.peak on
/// this kernel) under a cgroup whose memory.swap.max is not zero -- unobservable is not "did not
/// rise", and only a zero swap limit makes the missing counter moot.
fn memory_envelope_violated(
    oom_kills_delta: u64,
    swap_current: Option<u64>,
    swap_peak_rose: Option<bool>,
    swap_max_zero: bool,
) -> bool {
    let swap_rose_or_unobservable = match swap_peak_rose {
        Some(rose) => rose,
        None => !swap_max_zero,
    };
    oom_kills_delta > 0 || swap_current.map(|v| v > 0).unwrap_or(true) || swap_rose_or_unobservable
}

/// What bounds this run's memory, decided before any producer, with the readings taken at the
/// start so the receipt can report what this step added to a cgroup that outlives it.
enum MemoryEnvelope {
    NotRequired,
    Bounded {
        grain: MemoryEnvelopeGrain,
        dir: std::path::PathBuf,
        start: cli_run::cgroup_memory::CgroupMemoryRead,
        start_swap: cli_run::cgroup_memory::CgroupSwapRead,
    },
}

/// The effectful shell: read the requirement and the one host fact the decision needs, decide
/// through the mirror, and take the start readings of the cgroup the decision named.
fn memory_envelope_requirement(
    bind: &crate::memory_governor::CgroupBindDecision,
) -> Result<MemoryEnvelope, String> {
    use crate::memory_governor::CgroupBindDecision as Bind;
    let raw = std::env::var(MEMORY_ENVELOPE_REQUIRED_ENV).ok();
    let requirement = memory_envelope_requirement_from_text(raw.as_deref());
    // THE ONE HOST FACT: which cgroup carries the numeric memory.max that binds this process. The
    // governor's walk is the authority (gunbc.design_argument::single_authority) and reads `max` as unset; the peak locator
    // the first version used answers where counters may be read, never whether anything bounds them.
    let binding_dir = crate::memory_governor::binding_cap_cgroup_dir();
    let required_by = match (&requirement, bind) {
        (MemoryEnvelopeRequirement::SlotRequired, Bind::NotRequested) => {
            format!("{MEMORY_ENVELOPE_REQUIRED_ENV}={MEMORY_ENVELOPE_SLOT_VALUE}")
        }
        (MemoryEnvelopeRequirement::SlotRequired, _) => format!(
            "{MEMORY_ENVELOPE_REQUIRED_ENV}={MEMORY_ENVELOPE_SLOT_VALUE} and the bind {}",
            crate::memory_governor::BIND_MEMORY_CGROUP_ENV
        ),
        (_, _) => format!(
            "the bind {} ({MEMORY_ENVELOPE_REQUIRED_ENV} unset)",
            crate::memory_governor::BIND_MEMORY_CGROUP_ENV
        ),
    };
    match memory_envelope_decision(bind, &requirement, binding_dir.is_some()) {
        MemoryEnvelopeDecision::NotRequired => Ok(MemoryEnvelope::NotRequired),
        MemoryEnvelopeDecision::Refused {
            cause: MemoryEnvelopeRefusalCause::GrainUnknown { raw },
        } => Err(format!(
            "gunbc test: MEMORY ENVELOPE REFUSED cause=MemoryEnvelopeGrainUnknown — \
             {MEMORY_ENVELOPE_REQUIRED_ENV}={raw:?} names no envelope grain this binary knows \
             (it knows {MEMORY_ENVELOPE_SLOT_VALUE:?}); a run that asked to be bounded with a \
             value the binary cannot read proceeds nowhere"
        )),
        MemoryEnvelopeDecision::Refused {
            cause: MemoryEnvelopeRefusalCause::Absent { grain },
        } => Err(format!(
            "gunbc test: MEMORY ENVELOPE REFUSED cause=MemoryEnvelopeAbsent — {required_by} \
             requires a cgroup memory.max to bind this process (grain {}), and no cgroup on its \
             path to the root carries a numeric memory.max: a body of `max` is no limit \
             (extdeps.linux.cgroup_v2_memory CgroupMemoryUnlimited), and an unconverged slot is \
             refused rather than receipted as a bound",
            grain.label()
        )),
        MemoryEnvelopeDecision::Bounded { grain } => {
            let Some(dir) = binding_dir else {
                return Err(
                    "gunbc test: MEMORY ENVELOPE REFUSED cause=MemoryEnvelopeAbsent — the decision \
                     bounded this run but the governor's walk found no binding cgroup; refusing \
                     rather than reading an unnamed one"
                        .to_string(),
                );
            };
            let start = cli_run::cgroup_memory::read_cgroup_memory(&dir).map_err(|refusal| {
                format!(
                    "gunbc test: MEMORY RECEIPT REFUSED cause=MemoryReceiptUnreadable — {}",
                    refusal.render()
                )
            })?;
            let start_swap = cli_run::cgroup_memory::read_cgroup_swap(&dir).map_err(|refusal| {
                format!(
                    "gunbc test: MEMORY RECEIPT REFUSED cause=MemoryReceiptUnreadable — {}",
                    refusal.render()
                )
            })?;
            Ok(MemoryEnvelope::Bounded {
                grain,
                dir,
                start,
                start_swap,
            })
        }
    }
}

/// `None` when nothing bounds the run by request (an operator-local run measures nothing);
/// otherwise the receipt line, or the violation that refuses the run. The counters are the
/// cgroup's own, read through the floor memory supervisor's readers so a missing key is never a
/// zero; the event counters are reported as the DIFFERENCE from the start reading, because a slot
/// cgroup outlives this step; and the peak is labelled by whether it ROSE during the step, because
/// memory.peak is a lifetime maximum and the bind leaf is reused across runs.
fn memory_envelope_receipt(envelope: &MemoryEnvelope) -> Option<Result<String, String>> {
    let MemoryEnvelope::Bounded {
        grain,
        dir,
        start,
        start_swap,
    } = envelope
    else {
        return None;
    };
    let unreadable = |refusal: cli_run::cgroup_memory::QualificationRefusal| {
        format!(
            "gunbc test: MEMORY RECEIPT REFUSED cause=MemoryReceiptUnreadable — {}",
            refusal.render()
        )
    };
    let end = match cli_run::cgroup_memory::read_cgroup_memory(dir) {
        Ok(read) => read,
        Err(refusal) => return Some(Err(unreadable(refusal))),
    };
    let end_swap = match cli_run::cgroup_memory::read_cgroup_swap(dir) {
        Ok(read) => read,
        Err(refusal) => return Some(Err(unreadable(refusal))),
    };
    let oom_kills_delta = end.oom_kills.saturating_sub(start.oom_kills);
    let max_events_delta = end.max_events.saturating_sub(start.max_events);
    let high_events_delta = end.high_events.saturating_sub(start.high_events);
    let (swap_peak_rose, swap_peak_text) = match (start_swap.swap_peak, end_swap.swap_peak) {
        (Some(before), Some(after)) => (
            Some(after > before),
            after.saturating_sub(before).to_string(),
        ),
        _ => (
            None,
            "unobservable (no memory.swap.peak on this kernel)".to_string(),
        ),
    };
    let swap_max_zero = end_swap.swap_max.trim() == "0";
    let peak_scope = if end.peak > start.peak {
        format!("rose from {} during this step", start.peak)
    } else {
        format!(
            "prior history of the cgroup: memory.peak stood at {} before the producer and did not rise",
            start.peak
        )
    };
    let line = format!(
        "gunbc test: MEMORY RECEIPT grain={} cgroup={} limit_max={} limit_high={} swap_max={} \
         peak_bytes={} (peak: {peak_scope}) high_events_delta={high_events_delta} \
         max_events_delta={max_events_delta} oom_kills_delta={oom_kills_delta} \
         swap_current_bytes={} swap_peak_delta={swap_peak_text}",
        grain.label(),
        end.dir,
        end.limit_max,
        end.limit_high,
        end_swap.swap_max,
        end.peak,
        end_swap.swap_current
    );
    if memory_envelope_violated(
        oom_kills_delta,
        Some(end_swap.swap_current),
        swap_peak_rose,
        swap_max_zero,
    ) {
        Some(Err(format!(
            "gunbc test: MEMORY ENVELOPE VIOLATED cause=MemoryEnvelopeViolated — an OOM kill this \
             step added, swap resident at exit, a swap peak that rose during the step, or a swap peak \
             this kernel cannot show under a cgroup that permits swap, inside the bounding cgroup; the \
             run is refused even if its producer held. {line}"
        )))
    } else {
        Some(Ok(line))
    }
}

#[cfg(test)]
mod memory_envelope_tests {
    use super::*;
    use crate::memory_governor::{
        CgroupBindDecision as Bind, CgroupBindRefusalCause, HostBudgetSource,
    };

    fn existing() -> Bind {
        Bind::UnnecessaryLimitAlreadyBinds {
            source: HostBudgetSource::CgroupMemoryMax {
                cgroup_dir: "/sys/fs/cgroup/system.slice/actions-runner@srv4-15.service"
                    .to_string(),
            },
        }
    }

    #[test]
    fn requirement_reads_absent_slot_and_anything_else_as_three_answers() {
        assert_eq!(
            memory_envelope_requirement_from_text(None),
            MemoryEnvelopeRequirement::NotRequested
        );
        assert_eq!(
            memory_envelope_requirement_from_text(Some("slot")),
            MemoryEnvelopeRequirement::SlotRequired
        );
        assert_eq!(
            memory_envelope_requirement_from_text(Some("leaf")),
            MemoryEnvelopeRequirement::Unreadable {
                raw: "leaf".to_string()
            }
        );
    }

    #[test]
    #[allow(non_snake_case)]
    fn RED_a_slot_requirement_with_no_numeric_max_refuses_as_absent() {
        let d = memory_envelope_decision(
            &Bind::NotRequested,
            &MemoryEnvelopeRequirement::SlotRequired,
            false,
        );
        assert_eq!(
            d,
            MemoryEnvelopeDecision::Refused {
                cause: MemoryEnvelopeRefusalCause::Absent {
                    grain: MemoryEnvelopeGrain::Slot
                }
            }
        );
    }

    #[test]
    fn a_slot_requirement_under_a_numeric_max_is_bounded_at_the_slot() {
        assert_eq!(
            memory_envelope_decision(
                &Bind::NotRequested,
                &MemoryEnvelopeRequirement::SlotRequired,
                true
            ),
            MemoryEnvelopeDecision::Bounded {
                grain: MemoryEnvelopeGrain::Slot
            }
        );
    }

    #[test]
    fn no_requirement_and_no_bind_is_not_required_whatever_the_host() {
        for binds in [true, false] {
            assert_eq!(
                memory_envelope_decision(
                    &Bind::NotRequested,
                    &MemoryEnvelopeRequirement::NotRequested,
                    binds
                ),
                MemoryEnvelopeDecision::NotRequired
            );
        }
    }

    #[test]
    fn binds_are_bounded_at_their_own_grains() {
        assert_eq!(
            memory_envelope_decision(
                &Bind::Applicable { bound: 1 },
                &MemoryEnvelopeRequirement::NotRequested,
                true
            ),
            MemoryEnvelopeDecision::Bounded {
                grain: MemoryEnvelopeGrain::Leaf
            }
        );
        assert_eq!(
            memory_envelope_decision(&existing(), &MemoryEnvelopeRequirement::SlotRequired, true),
            MemoryEnvelopeDecision::Bounded {
                grain: MemoryEnvelopeGrain::Existing
            }
        );
    }

    #[test]
    #[allow(non_snake_case)]
    fn RED_a_refused_bind_and_an_unknown_value_refuse() {
        let refused = Bind::Refused {
            cause: CgroupBindRefusalCause::CgroupTreeNotWritable,
        };
        assert!(matches!(
            memory_envelope_decision(&refused, &MemoryEnvelopeRequirement::SlotRequired, true),
            MemoryEnvelopeDecision::Refused {
                cause: MemoryEnvelopeRefusalCause::Absent {
                    grain: MemoryEnvelopeGrain::Leaf
                }
            }
        ));
        assert!(matches!(
            memory_envelope_decision(
                &Bind::Applicable { bound: 1 },
                &MemoryEnvelopeRequirement::Unreadable {
                    raw: "leaf".to_string()
                },
                true
            ),
            MemoryEnvelopeDecision::Refused {
                cause: MemoryEnvelopeRefusalCause::GrainUnknown { .. }
            }
        ));
    }

    #[test]
    fn the_verdict_holds_only_on_a_clean_pair_of_readings() {
        assert!(!memory_envelope_violated(0, Some(0), Some(false), false));
        assert!(!memory_envelope_violated(0, Some(0), None, true));
        assert!(memory_envelope_violated(1, Some(0), Some(false), false));
        assert!(memory_envelope_violated(0, Some(1), Some(false), false));
        assert!(memory_envelope_violated(0, None, Some(false), false));
        assert!(memory_envelope_violated(0, Some(0), Some(true), false));
    }

    #[test]
    #[allow(non_snake_case)]
    fn RED_an_unobservable_swap_peak_refuses_unless_the_swap_limit_is_zero() {
        assert!(memory_envelope_violated(0, Some(0), None, false));
        assert!(!memory_envelope_violated(0, Some(0), None, true));
    }

    #[test]
    #[allow(non_snake_case)]
    fn RED_an_applied_or_existing_bind_over_no_numeric_max_refuses_at_its_grain() {
        assert!(matches!(
            memory_envelope_decision(
                &Bind::Applicable { bound: 1 },
                &MemoryEnvelopeRequirement::NotRequested,
                false
            ),
            MemoryEnvelopeDecision::Refused {
                cause: MemoryEnvelopeRefusalCause::Absent {
                    grain: MemoryEnvelopeGrain::Leaf
                }
            }
        ));
        assert!(matches!(
            memory_envelope_decision(&existing(), &MemoryEnvelopeRequirement::NotRequested, false),
            MemoryEnvelopeDecision::Refused {
                cause: MemoryEnvelopeRefusalCause::Absent {
                    grain: MemoryEnvelopeGrain::Existing
                }
            }
        ));
        assert!(matches!(
            memory_envelope_decision(&existing(), &MemoryEnvelopeRequirement::NotRequested, true),
            MemoryEnvelopeDecision::Bounded {
                grain: MemoryEnvelopeGrain::Existing
            }
        ));
    }
}

fn test_verb_after(
    options: &TestInvocationOptions,
    freshness: &BinaryFreshness,
) -> InvocationOutcome {
    match stale_binary_refusal(freshness) {
        Some(refused) => refused,
        None => test_verb(options),
    }
}

/// THE FRESHNESS DECISION, ALONE: `Some` is the refusal a stale or undecided binary earns before any
/// producer runs, `None` admits the run (after logging the identity it matched). Split from
/// `test_verb_after` so its witness exercises the decision without reaching `test_verb`'s producers,
/// several of which set the process cwd (`process_cwd_mutation_reachability_gate`).
fn stale_binary_refusal(freshness: &BinaryFreshness) -> Option<InvocationOutcome> {
    let line = binary_freshness_rendered(freshness);
    match freshness {
        BinaryFreshness::Fresh { .. } => {
            eprintln!("{line}");
            None
        }
        BinaryFreshness::Stale { .. } | BinaryFreshness::Undecided { .. } => {
            Some(InvocationOutcome {
                termination: Termination::Refused,
                message: line,
            })
        }
    }
}

/// WHAT A FOLDED BATCH CONTAINS, by route population. The three populations are the three arms of
/// `gunbc.target_invocation` `TestOperandSelection` (`exact` = `TestOperandExactTarget`, the registry's
/// to answer; `native` and `claim` the two universes' patterns), and `selected` counts the operands that
/// were admitted -- kept because a refusal that says "named nothing" must not fire on a batch whose
/// operands were all duplicates of one another.
pub struct TestOperandClasses {
    pub exact: Vec<Label>,
    pub native: Vec<TargetPattern>,
    pub claim: Vec<TargetPattern>,
    pub selected: usize,
}

impl TestOperandClasses {
    fn selected_is_empty(&self) -> bool {
        self.selected == 0
    }
    fn is_claim_selection(&self) -> bool {
        !self.claim.is_empty() && self.native.is_empty() && self.exact.is_empty()
    }
}

/// THE FOLD, WHICH IS THE ADMISSION: each operand is classified by the SAME authority a single operand is
/// classified by today (`gunbc.target_invocation` `admit_test_operand`, mirrored by the two universe tests
/// below), duplicates are dropped on the operand text so AN OVERLAP SELECTS ONCE, and the first refusal
/// ends the batch -- an operand whose pattern cannot be read is never run as if it had been.
///
/// It is a function of its operands and the two universes and nothing else, so the controls can ask it what
/// a batch denotes without selecting a producer, and the answer they check is the same one `test_verb`
/// routes on.
fn classify_test_operands(
    operands: &[String],
    native_universe: &TargetPattern,
    claim_universe: &TargetPattern,
) -> Result<TestOperandClasses, InvocationOutcome> {
    let mut exact: Vec<Label> = Vec::new();
    let mut native: Vec<TargetPattern> = Vec::new();
    let mut claim: Vec<TargetPattern> = Vec::new();
    let mut seen: Vec<String> = Vec::new();
    for operand in operands {
        if seen.iter().any(|previous| previous == operand) {
            continue;
        }
        seen.push(operand.clone());
        let pattern = match parse_target_pattern(operand) {
            Ok(pattern) => pattern,
            Err(cause) => {
                return Err(InvocationOutcome {
                    termination: Termination::Refused,
                    message: format!(
                    "gunbc test: operand is not an admitted target pattern: {operand}\n  cause: {}",
                    target_pattern_refusal_text(&cause)
                ),
                })
            }
        };
        if target_pattern_within(&pattern, native_universe) {
            native.push(pattern);
        } else if target_pattern_within(&pattern, claim_universe) {
            claim.push(pattern);
        } else {
            match pattern {
                // An exact label outside both universes is the registry's to answer (an instrument
                // subject), and an unknown one is refused as TargetIsUnknown when the registry is read.
                TargetPattern::SingleTarget(label) => exact.push(label),
                TargetPattern::PackageTargets(_) | TargetPattern::SubtreeTargets(_) => {
                    return Err(InvocationOutcome {
                        termination: Termination::Refused,
                        message: test_operand_set_form_refusal_rendered(operand),
                    })
                }
            }
        }
    }
    Ok(TestOperandClasses {
        exact,
        native,
        claim,
        selected: seen.len(),
    })
}

/// `gunbc.target_invocation` `admit_resolvable_exact_targets`, mirrored: an exact label the registry
/// does not bind, whose module resolves in the roots, moves to the claim route as a `SingleTarget`.
/// The registry is asked first, so a bound instrument subject keeps its producer, and an unbound label
/// whose module does not resolve stays exact and is refused as `TargetIsUnknown`. Both questions are
/// parameters, so the controls ask the step without a registry or a corpus.
fn admit_resolvable_exact_targets(
    classes: TestOperandClasses,
    registry_binds: &dyn Fn(&Label) -> bool,
    module_resolves: &dyn Fn(&Label) -> bool,
) -> TestOperandClasses {
    let (exact, moved): (Vec<Label>, Vec<Label>) = classes
        .exact
        .into_iter()
        .partition(|label| registry_binds(label) || !module_resolves(label));
    let mut claim = classes.claim;
    claim.extend(moved.into_iter().map(TargetPattern::SingleTarget));
    TestOperandClasses {
        exact,
        native: classes.native,
        claim,
        selected: classes.selected,
    }
}

/// Whether the instrument registry binds this exact label (`gunbc.instrument_targets`).
fn instrument_registry_binds(label: &Label) -> bool {
    let key = render_label(label);
    instrument_registry()
        .iter()
        .any(|(candidate, _)| render_label(candidate) == key)
}

/// THE OPTION REFUSAL, KEPT OUT OF THE DISPATCH SO IT CAN BE ASKED WITHOUT RUNNING ANYTHING: an option
/// belonging to the claim route, spelled on a batch that is not one, is refused with the reason that names
/// the route it landed on.
/// THE TYPED ADMISSION OUTCOME, a variant-for-variant mirror of `gunbc.target_invocation`
/// `TestExecutionModeAdmission` / `TestExecutionModeRefusal`. The variant NAMES are the differential
/// witness's comparison key (`admission_differential`, below in this file, compares the .dag
/// interpreter's `Value::Variant` name and payload against these, per combination, with no expected
/// values written down); the .dag is the authority and this realization must agree everywhere.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestExecutionModeRefusalHost {
    OptionOnOtherRoute {
        option: &'static str,
    },
    TwoModeFlags {
        first: &'static str,
        second: &'static str,
    },
    DryRunRequestsWetEffects,
    DryRunRequestsRecordedEffects,
    RecordWithoutFixtureStore,
    FixtureStoreWithoutMode,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestExecutionModeAdmissionHost {
    Granted {
        mode: crate::v1_interpreter::ExecutionMode,
    },
    GrantedUnspelled,
    Denied {
        cause: TestExecutionModeRefusalHost,
    },
}

/// THE BOUNDARY'S PROSE, rendered from a typed cause and deciding nothing. Each sentence names the
/// caller's own spelling and the remedy; `OptionOnOtherRoute` is rendered by
/// `claim_route_option_refusal` with the route's own reason, so its text here is the route-free
/// fallback the differential witness reads.
pub fn test_execution_mode_refusal_text(cause: &TestExecutionModeRefusalHost) -> String {
    match cause {
        TestExecutionModeRefusalHost::OptionOnOtherRoute { option } => format!(
            "{option} is an option on claim evaluation, which is the claim route, and was spelled on a batch that names no claim"
        ),
        TestExecutionModeRefusalHost::TwoModeFlags { first, second } => format!(
            "two mode flags are not one batch's mode: {first} and {second}. Record is a mode of its own (effects run and fixtures are written), so --record --wet is not a combination"
        ),
        TestExecutionModeRefusalHost::DryRunRequestsWetEffects => "--dry-run mocks all service calls and --wet asks for this batch's real effects: a mocked wet claim observes nothing. Drop --dry-run to run the effects, or drop --wet to verify against the declared mocks".to_string(),
        TestExecutionModeRefusalHost::DryRunRequestsRecordedEffects => "--dry-run mocks all service calls and --record writes fixtures from effects that must really run: a mocked batch has nothing to record. Drop --dry-run to record, or drop --record to replay from the declared mocks".to_string(),
        TestExecutionModeRefusalHost::RecordWithoutFixtureStore => "--record writes fixtures and was given nowhere to write them: pass --fixture-store <dir>. The fixture store is the mode's own argument, never a source root".to_string(),
        TestExecutionModeRefusalHost::FixtureStoreWithoutMode => "--fixture-store names the mode it belongs to and no mode was spelled: use --record (effects run, fixtures written) or --hermetic (replay from the store, no effects)".to_string(),
    }
}

/// THE PURE FRONT OF THE ROUTING DECISION (round 3): the native-boundary read, the operand fold and
/// the empty-batch refusal, in ONE function shared by the pre-check in `test_verb_checked` and the
/// body in `test_verb`, so the two can never disagree about what the batch is before the probe
/// speaks. Every refusal it returns is a refusal the body has always returned for the same input;
/// nothing is discarded on the way -- an `Err` here is the caller's last word.
fn classify_decidable(
    options: &TestInvocationOptions,
) -> Result<TestOperandClasses, InvocationOutcome> {
    let native_universe = match native_route_default_pattern() {
        Ok(universe) => universe,
        Err(cause) => {
            return Err(InvocationOutcome {
                termination: Termination::Refused,
                message: format!(
                    "gunbc test: the native route's boundary, {:?}, is not an admitted target pattern; \
                     src/v1/stage0/src/native_route_seed_boundary_generated.rs is rendered from \
                     gunbc.native_route_universe native_route_default_pattern by \
                     gunbc.native_route_seed_boundary_emit, so regenerate it rather than route without a boundary\n  cause: {}",
                    crate::native_route_seed_boundary_generated::NATIVE_ROUTE_DEFAULT_PATTERN,
                    patterns::target_pattern_refusal_text(cause)
                ),
            });
        }
    };
    let claim_universe = claim_route_universe();
    let classes = classify_test_operands(&options.operands, &native_universe, &claim_universe)?;
    if classes.selected_is_empty() {
        return Err(InvocationOutcome {
            termination: Termination::Refused,
            message: "gunbc test: an invocation names at least one target; nothing was supplied"
                .to_string(),
        });
    }
    Ok(classes)
}

/// WHAT THE BODY WOULD ANSWER for one finished class reading, refusing or running: `None` means the
/// reading RUNS (a pure claim batch with an admitted mode, one native pattern, one bound subject).
fn reading_outcome(
    reading: &TestOperandClasses,
    options: &TestInvocationOptions,
) -> Option<InvocationOutcome> {
    if let Some(refused) = claim_route_option_refusal(reading, options) {
        return Some(refused);
    }
    if let Some(refused) = mixed_batch_refusal_if_mixed(reading) {
        return Some(refused);
    }
    if !reading.claim.is_empty() {
        if let Err(reason) = options.admitted_execution_mode() {
            return Some(InvocationOutcome {
                termination: Termination::Refused,
                message: format!("gunbc test: {reason}"),
            });
        }
        // THE PURE HALF of the root admission, shared with the body's `admitted_source_roots`
        // (round 4, review P1): a blank spelled root is decided from the argv, so it refuses here
        // and never pays for the prelude. Walkability stays with the body, inside the envelope --
        // it reads the filesystem, which is what the envelope bounds.
        if let Some(reason) = options.blank_source_root_refusal() {
            return Some(root_refusal_outcome(reason));
        }
        return None;
    }
    if !reading.native.is_empty() {
        return if reading.native.len() != 1 {
            Some(single_operand_route_refusal(
                "native test",
                reading.native.len(),
            ))
        } else {
            None
        };
    }
    if reading.exact.len() != 1 {
        return Some(single_operand_route_refusal(
            "instrument registry",
            reading.exact.len(),
        ));
    }
    None
}

/// THE UNANIMOUS REFUSAL (round 3, operator-ruled): with an unbound exact label in the batch the
/// class is the probe's answer -- but a combination REFUSED UNDER EVERY CLASS the promotion could
/// produce is decidable without the probe, and refusing it before the prelude cannot be wrong. The
/// readings enumerated are the two extremes of promotion; the middle (some unbound labels resolve,
/// some do not) keeps a surviving exact label and so takes the non-claim side's answer, which is
/// one of the two readings already. If BOTH readings refuse -- for any reason the body refuses for
/// -- the request was always going to refuse and the prelude is not its price. The message is the
/// PROMOTED reading's, the one under which the request could ever run -- QUALIFIED AS HYPOTHETICAL
/// (round-1 review, P2-1): this arm is reached only when at least one exact label is unbound, and
/// the promoted reading counts every such label as a claim operand though no probe ever showed its
/// module to exist. The counts in the message are therefore the promoted reading's hypothesis, not
/// an observed batch, and the message says so and names the labels.
fn unanimous_promotion_refusal(
    classes: &TestOperandClasses,
    options: &TestInvocationOptions,
) -> Option<InvocationOutcome> {
    let (bound, unbound): (Vec<&Label>, Vec<&Label>) = classes
        .exact
        .iter()
        .partition(|label| instrument_registry_binds(label));
    let bound: Vec<Label> = bound.into_iter().cloned().collect();
    let mut promoted_claim = classes.claim.clone();
    promoted_claim.extend(
        unbound
            .iter()
            .cloned()
            .cloned()
            .map(TargetPattern::SingleTarget),
    );
    let promoted = TestOperandClasses {
        exact: bound,
        native: classes.native.clone(),
        claim: promoted_claim,
        selected: classes.selected,
    };
    // When both readings refuse, the invocation refuses before the probe. Otherwise, promotion
    // remains necessary. The shared pure root check lives in `reading_outcome` alone (round 6,
    // review P2-1): a blank spelled root is already refused by non-claim admission and by the
    // claim branch of the very same enumeration, so a fallback here would be unreachable.
    if reading_outcome(classes, options).is_none() {
        return None;
    }
    let promoted_refused = reading_outcome(&promoted, options)?;
    // The caller's condition (`!classes.exact.iter().all(binds)`) makes `unbound` non-empty on
    // every path through this arm, so the qualification always names at least one label. The
    // wording must be valid for EVERY refusal the arm can return (round-2 review, P2): the
    // promoted message may name counts (a mixed batch) or none at all (a mode-flag or blank-root
    // refusal), so the sentence speaks of the ASSUMPTION, not of "the counts above".
    let unbound_names: Vec<String> = unbound.iter().map(|label| render_label(label)).collect();
    Some(InvocationOutcome {
        termination: promoted_refused.termination,
        message: format!(
            "{} This explanation assumes hypothetically that the unbound exact label(s) [{}] \
             are claims. Every classification refuses this invocation, so no module lookup ran.",
            promoted_refused.message,
            unbound_names.join(", "),
        ),
    })
}

/// THE RENDERED ROOT REFUSAL, the one sentence shared by the claim branch and the unanimity arm.
fn root_refusal_outcome(reason: String) -> InvocationOutcome {
    InvocationOutcome {
        termination: Termination::Refused,
        message: format!("gunbc test: {reason}"),
    }
}

fn claim_route_option_refusal(
    classes: &TestOperandClasses,
    options: &TestInvocationOptions,
) -> Option<InvocationOutcome> {
    if classes.is_claim_selection() {
        return None;
    }
    // THE DECISION IS THE TYPED JUDGMENT, consumed verbatim (round 3 P1-3): the non-claim arm of
    // `gunbc.target_invocation` `admit_test_execution_mode` is what the native and registry routes
    // decide on -- production calls THIS function, so the differential witness over
    // `admit_test_execution_mode_typed` covers what production decides for those routes, variant to
    // variant, and not a shadow. Only the RENDERING is route-specific here.
    let cause = match options.admit_test_execution_mode_typed(false) {
        TestExecutionModeAdmissionHost::Denied { cause } => cause,
        _ => return None,
    };
    let option = match &cause {
        TestExecutionModeRefusalHost::OptionOnOtherRoute { option } => *option,
        other => {
            return Some(InvocationOutcome {
                termination: Termination::Refused,
                message: format!("gunbc test: {}", test_execution_mode_refusal_text(other)),
            })
        }
    };
    let route = if !classes.native.is_empty() {
        "the native route compiles and builds under the native compiler's own authority"
    } else if !classes.exact.is_empty() {
        "an instrument subject is one registry binding, run by its own producer"
    } else {
        "no claim was named, so there is no claim evaluation for the option to reach"
    };
    Some(option_on_other_route_refusal(
        option,
        route,
        "the execution mode and the corpus are options on claim evaluation, which is the claim route",
    ))
}

/// THE ROUTE, TYPED, ON THE HOST — the second host realization of the .dag
/// `test_selection_batch_route` (gunbc.target_invocation), consumed by
/// `mixed_batch_refusal_if_mixed` so the question "would this one invocation be answered by
/// more than one executor" has exactly one typed authority. The arm order and the guards
/// mirror the .dag ONE FOR ONE:
///   - `ClaimBatch`                  claim nonempty, native empty, exact empty
///   - `NativeBatch`                 native NONEMPTY (any count), claim empty, exact empty —
///       a two-native batch is NOT mixed (the route says so); the separate single-operand
///       rule refuses it naming its count, and that refusal depends on the route calling it
///       `NativeBatch`, which is why this arm keys on native-only and not on a count of one.
///   - `InstrumentRegistryBatch`     exact nonempty, native empty, claim empty
///   - `NoOperandsSelected`          everything empty
///   - `MixedBatch`                  every other combination, with the three counts
/// The differential leg `the_host_route_agrees_with_the_dag_route_on_every_operand_combination` in
/// `admission_differential` compares this function against the .dag function over every
/// (native, claim, exact) in {0,1,2}^3, so the two realizations cannot drift without a
/// cargo-test red.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum TestBatchRouteHost {
    ClaimBatch,
    NativeBatch,
    InstrumentRegistryBatch {
        exact: usize,
    },
    MixedBatch {
        native: usize,
        claim: usize,
        exact: usize,
    },
    NoOperandsSelected,
}

fn test_selection_batch_route_host(
    native: usize,
    claim: usize,
    exact: usize,
) -> TestBatchRouteHost {
    if claim > 0 && native == 0 && exact == 0 {
        TestBatchRouteHost::ClaimBatch
    } else if native > 0 && claim == 0 && exact == 0 {
        TestBatchRouteHost::NativeBatch
    } else if exact > 0 && native == 0 && claim == 0 {
        TestBatchRouteHost::InstrumentRegistryBatch { exact }
    } else if native == 0 && claim == 0 && exact == 0 {
        TestBatchRouteHost::NoOperandsSelected
    } else {
        TestBatchRouteHost::MixedBatch {
            native,
            claim,
            exact,
        }
    }
}

/// WHY A MIXED BATCH IS REFUSED RATHER THAN SPLIT: one invocation's result is derived by one rule, and a
/// batch whose claims and native patterns would be answered by two executors has no single such rule.
/// THE VERDICT COMES FROM THE ROUTE, not from an ad-hoc presence test: the previous shape
/// (`classes.claim.is_empty() || (classes.native.is_empty() && classes.exact.is_empty())`) silently
/// DISCARDED the registry operand of a native+registry batch — the route said `MixedBatch`, the
/// refusal did not see it, and the invocation answered with the native operand alone. The class
/// `a_native_and_registry_batch_is_answered_by_one_operand` is CLOSED here: the mirror decides every
/// combination, the differential pins the two realizations equal, and
/// `a_native_and_registry_batch_refuses_naming_the_counts` plus
/// `native_plus_registry_batch_refuses_before_any_host_effect` go red if the discard returns.
fn mixed_batch_refusal_if_mixed(classes: &TestOperandClasses) -> Option<InvocationOutcome> {
    match test_selection_batch_route_host(
        classes.native.len(),
        classes.claim.len(),
        classes.exact.len(),
    ) {
        TestBatchRouteHost::MixedBatch {
            native,
            claim,
            exact,
        } => Some(mixed_batch_refusal(native, claim, exact)),
        _ => None,
    }
}

pub fn test_verb(options: &TestInvocationOptions) -> InvocationOutcome {
    // THE PURE FRONT (boundary read, operand fold, empty-batch refusal), in the ONE function the
    // pre-check in `test_verb_checked` uses too -- the two paths cannot disagree about what the
    // batch is. The boundary's own failure is reported as itself: it is a generated artifact of the
    // seed build, and a batch cannot be routed without it.
    let classes = match classify_decidable(options) {
        Ok(classes) => classes,
        Err(refused) => return refused,
    };
    // AN EXACT CLAIM OUTSIDE `//test/claim/...` (a pinned oracle under dag/test/manual, a parse control
    // under src/v1/tests/claim) is admitted by its module resolving in the roots the batch would read.
    // Probe only the unbound labels. Selection and evaluation reuse the layout answers.
    let mut prepared = None;
    let requested: Vec<_> = classes
        .exact
        .iter()
        .filter(|label| !instrument_registry_binds(label))
        .collect();
    let classes = if !requested.is_empty() {
        let roots = if options.source_roots.is_empty() {
            cli_run::witness_layer_roots()
        } else {
            options.source_roots.clone()
        };
        let probe = || -> Result<_, String> {
            let acquisition = cli_run::DemandAcquisition::for_claims(&roots)?;
            let mut held = std::collections::HashSet::new();
            for label in &requested {
                let name = label.package_segments.join(".");
                if acquisition.read(&name)?.is_some() {
                    held.insert(name);
                }
            }
            Ok((acquisition, held))
        };
        let (acquisition, modules) = match probe() {
            Ok(modules) => modules,
            Err(cause) => {
                let unbound: Vec<_> = requested.into_iter().map(render_label).collect();
                return InvocationOutcome {
                    termination: Termination::SubjectUnreached,
                    message: format!(
                        "gunbc test: {} is bound to no instrument, and whether it names a claim \
                         could not be decided because module lookup in ({}) failed — no \
                         observation\n  cause: {cause}",
                        unbound.join(", "),
                        roots.join(", ")
                    ),
                };
            }
        };
        prepared = Some(acquisition);
        admit_resolvable_exact_targets(classes, &instrument_registry_binds, &|label: &Label| {
            modules.contains(&label.package_segments.join("."))
        })
    } else {
        classes
    };

    // THE EMPTY-BATCH REFUSAL lives in `classify_decidable` (it runs before the probe too); the
    // promotion cannot change `selected`, so there is no second copy to keep honest here.

    // THE ROUTE, DECIDED FROM WHAT THE BATCH CONTAINS. An option that belongs to the claim route is
    // refused on every other route, because there is no claim evaluation there for it to reach -- and it
    // is refused BEFORE any producer is selected, so an option cannot be silently dropped on a route
    // that ignores it and read as honoured.
    if let Some(refused) = claim_route_option_refusal(&classes, options) {
        return refused;
    }
    if let Some(refused) = mixed_batch_refusal_if_mixed(&classes) {
        return refused;
    }
    let (exact, native, claim) = (classes.exact, classes.native, classes.claim);
    if !claim.is_empty() {
        let execution_mode = match options.admitted_execution_mode() {
            Ok(explicit) => {
                cli_run::execution_mode_for(explicit, /*is_claim*/ true, options.dry_run)
            }
            Err(reason) => {
                return InvocationOutcome {
                    termination: Termination::Refused,
                    message: format!("gunbc test: {reason}"),
                }
            }
        };
        let roots = match options.admitted_source_roots(&cli_run::witness_layer_roots()) {
            Ok(roots) => roots,
            Err(reason) => {
                return InvocationOutcome {
                    termination: Termination::Refused,
                    message: format!("gunbc test: {reason}"),
                }
            }
        };
        return run_claim_selection(
            &claim,
            prepared.map_or_else(|| cli_run::DemandAcquisition::for_claims(&roots), Ok),
            execution_mode,
            cli_run::claim_fixture_store_rc(&options.fixture_store_path()),
            options.eval_step_standing,
        );
    }
    if !native.is_empty() {
        if native.len() != 1 {
            return single_operand_route_refusal("native test", native.len());
        }
        return run_native_test_route(&native[0]);
    }
    if exact.len() != 1 {
        return single_operand_route_refusal("instrument registry", exact.len());
    }
    let label = &exact[0];
    let key = render_label(label);
    match instrument_registry()
        .into_iter()
        .find(|(candidate, _)| render_label(candidate) == key)
    {
        None => {
            let refusal = InvocationRefusal::TargetIsUnknown { target: key };
            InvocationOutcome {
                termination: Termination::Refused,
                message: invocation_refusal_rendered(&refusal),
            }
        }
        Some((bound, producer)) => run_producer(producer, &bound.target),
    }
}

/// THE TYPED GRAPH'S BYTES BY CLASS, READ LEAVE-ONE-OUT. The floor's sequential byte attribution
/// (`cli_run::typed_graph_byte_attribution`) credits a class dropped late with every node it shared
/// with classes dropped before it, so its figures are an order-dependent upper bound -- read as a
/// saving, its `emit_graph_info` share predicted a peak cut that measured -0.07 GB (gunbc#12832).
/// What a removal SAVES is the bytes freed by dropping that class alone while every other class is
/// still held, and that needs a fresh graph per class: a dropped class cannot be restored and a
/// deep clone would double the heap under measurement.
///
/// THE SUBJECT IS THE WHOLE-TREE STRICT CLOSURE over `dag` and `src/v2`, the floor's own
/// exclusions applied: at roughly five thousand modules it is the size at which the floor's
/// superlinear growth is the question, and it needs no diff to reproduce. The graph is taken
/// whether or not the typecheck refuses, since a refused graph is the same allocation a refusing
/// floor holds. Six classes, the ones carrying the bytes; the rest are inside the shared residual.
fn run_typed_graph_exclusive_bytes() -> InvocationOutcome {
    let roots = vec!["dag".to_string(), "src/v2".to_string()];
    let excludes = cli_run::floor_prepared_subject_exclusions();
    typed_graph_exclusive_bytes_over("typed-graph-exclusive-bytes", || {
        let picked = cli_run::whole_tree_strict_sources(&roots, &excludes)?;
        let result = crate::v1_compiler_compile::compile_to_resolved(std::rc::Rc::new(
            picked.sources.into(),
        ));
        std::rc::Rc::try_unwrap(result)
            .ok()
            .and_then(|r| r.graph)
            .ok_or_else(|| {
                "the strict resolve produced no graph, or its result has another owner".to_string()
            })
    })
}

/// The leave-one-out loop, over whichever subject `subject` resolves -- once per class, from a
/// fresh graph each time, since a dropped class cannot be restored.
fn typed_graph_exclusive_bytes_over(
    label: &str,
    subject: impl Fn() -> Result<std::rc::Rc<crate::v1_compiler_compile::ResolvedGraph>, String>,
) -> InvocationOutcome {
    use cli_run::TypedModuleClass as C;
    if let Err(e) = std::env::set_current_dir(cli_run::workspace_root()) {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label}: refused: could not anchor at the workspace root: {e}"),
        };
    }
    // Every single class, then the union's carriers JOINTLY: the per-module import union is
    // materialized both as TypeEnv.ancestry_str_bindings and as the TypeEnvCache the module's
    // interface hands its importers, and those share spine, so neither alone reads what removing
    // the union would save.
    let sets: Vec<Vec<C>> = vec![
        vec![C::TypeEnv],
        vec![C::TypeEnvCache],
        vec![C::Interface],
        vec![C::Items],
        vec![C::ModuleNodes],
        vec![C::FuncEnv],
        vec![C::OccurrenceTransport],
        vec![C::TypeEnv, C::TypeEnvCache, C::Interface],
    ];
    let mut raw = Vec::new();
    for set in &sets {
        let class_name = set.iter().map(|c| c.name()).collect::<Vec<_>>().join("+");
        let graph = match subject() {
            Ok(g) => g,
            Err(e) => {
                return InvocationOutcome {
                    termination: Termination::SubjectUnreached,
                    message: format!("{label}: subject unreached: {e}"),
                }
            }
        };
        match cli_run::typed_module_class_exclusive_bytes(graph, set) {
            Ok(r) => raw.push((class_name, r)),
            Err(cause) => {
                return InvocationOutcome {
                    termination: Termination::Refused,
                    message: format!("{label}: class {class_name} unattributable: {cause}"),
                }
            }
        }
    }
    // THE HOST TRANSCRIBES, THE .dag FOLD DECIDES (gunbc.floor.typed_graph_exclusive_bytes). Every
    // reading crosses as primitives; a count past i64 refuses rather than clamping.
    const ENTRY: &str = "dag/gunbc/floor/typed_graph_exclusive_bytes.dag";
    const REPORT: &str = "typed_graph_exclusive_report";
    let roots = vec!["dag".to_string(), "src/v2".to_string()];
    let (_, ctx, _) = match cli_run::load_entry_for_functions(
        &cli_run::EntrySession::per_entry(&roots),
        cli_run::ProgramEntry::Path(ENTRY),
        &[REPORT],
        crate::v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    ) {
        Ok(resolved) => resolved,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label}: resolve failed for {ENTRY}: {cause}"),
            }
        }
    };
    use crate::v1_interpreter::Value;
    let int = |v: u64| i64::try_from(v).map(Value::Int);
    let mut readings = Vec::new();
    for (class, r) in &raw {
        let counts = [
            r.members as u64,
            r.modules as u64,
            r.in_use_all,
            r.in_use_after_class,
            r.in_use_end,
            r.ancestry_entries,
            r.own_entries,
        ];
        let Ok(vals) = counts
            .iter()
            .map(|v| int(*v))
            .collect::<Result<Vec<_>, _>>()
        else {
            return InvocationOutcome {
                termination: Termination::Refused,
                message: format!(
                    "{label}: class {} carries a count past the i64 the fold reads",
                    class
                ),
            };
        };
        let names = [
            "members",
            "modules",
            "in_use_all",
            "in_use_after_class",
            "in_use_end",
            "ancestry_entries",
            "own_entries",
        ];
        let mut fields = vec![(ctx.sym("class"), crate::v1_interpreter::str_value(class))];
        for (n, v) in names.iter().zip(vals) {
            fields.push((ctx.sym(n), v));
        }
        readings.push(Value::Record {
            type_name: ctx.sym("TypedGraphClassReading"),
            fields: std::rc::Rc::new(fields),
        });
    }
    let args = vec![(
        Some("readings".to_string()),
        crate::v1_interpreter::list_value(readings),
    )];
    let report = match crate::v1_interpreter::run_in_context_with_args(&ctx, REPORT, &args) {
        Ok(v) => v,
        Err(cause) => {
            return InvocationOutcome {
                termination: Termination::SubjectUnreached,
                message: format!("{label}: the report could not be reached: {cause}"),
            }
        }
    };
    let bytes = |v: Option<&Value>| -> String {
        match v {
            Some(Value::Record { fields, .. }) => match ctx.field(fields, "count") {
                Some(Value::Int(n)) => n.to_string(),
                other => format!("{other:?}"),
            },
            Some(other) => ctx.format_value(other),
            None => "<absent>".to_string(),
        }
    };
    let Value::Variant {
        variant_name,
        fields,
        ..
    } = &report
    else {
        return InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: format!("{label}: unrecognised report {}", ctx.format_value(&report)),
        };
    };
    if !ctx.sym_eq(*variant_name, "ExclusiveBytesReported") {
        return InvocationOutcome {
            termination: Termination::Refused,
            message: format!("{label}: {}", ctx.format_value(&report)),
        };
    }
    let mut lines = Vec::new();
    if let Some(Value::List(cs)) = ctx.field(fields, "classes") {
        for c in cs.iter() {
            if let Value::Record { fields: cf, .. } = c {
                let f = |n: &str| {
                    ctx.field(cf, n)
                        .map(|v| ctx.format_value(v))
                        .unwrap_or_default()
                };
                lines.push(format!(
                    "{label} class={} exclusive={} graph_total={} modules={} ancestry_entries={} own_entries={}",
                    f("class"), bytes(ctx.field(cf, "exclusive")), bytes(ctx.field(cf, "graph_total")),
                    f("modules"), f("ancestry_entries"), f("own_entries")
                ));
            }
        }
    }
    let residual = match ctx.field(fields, "shared_or_unlisted") {
        Some(Value::Variant {
            variant_name,
            fields: rf,
            ..
        }) if ctx.sym_eq(*variant_name, "MeasureDifference") => bytes(ctx.field(rf, "value")),
        Some(other) => ctx.format_value(other),
        None => "<absent>".to_string(),
    };
    lines.push(format!(
        "{label} graph_total={} sum_of_exclusives={} shared_or_unlisted={residual} (gunbc.floor.typed_graph_exclusive_bytes; graph_total from the first run, every class from its own fresh resolve)",
        bytes(ctx.field(fields, "graph_total")),
        bytes(ctx.field(fields, "sum_of_exclusives")),
    ));
    InvocationOutcome {
        termination: Termination::ObservationHeld,
        message: lines.join("\n"),
    }
}

/// ONE SCRATCH CLAIM CORPUS, written where the module index will find it and named so two controls that
/// build different corpora cannot read each other's. `name` is the directory suffix; `files` are
/// `(file, source)` pairs placed under `<dir>/test/claim`, which is the claim universe's location under a
/// root -- the same shape the route's own discovery expects.
#[cfg(test)]
fn scratch_claim_root(name: &str, files: &[(&str, &str)]) -> String {
    let dir = cli_run::workspace_root()
        .join("target")
        .join(format!("gunbc_claim_route_contract_{name}"));
    let _ = std::fs::remove_dir_all(&dir);
    let claim_dir = dir.join("test").join("claim");
    std::fs::create_dir_all(&claim_dir).expect("scratch claim dir");
    for (file, body) in files {
        std::fs::write(claim_dir.join(file), body).expect("scratch claim source");
    }
    dir.to_string_lossy().into_owned()
}

#[cfg(test)]
mod claim_route_result_contract_tests {
    // THE CONTRACT: one located outcome per selected claim, with printed lines AND the exit status
    // both derived from that single collection -- and the seed adapter `claim_route_verdict` reading
    // the typed ProcessExit code 2 as the subject unreached. These run the REAL seed path: the real
    // `claim_route_verdict` adapter and the real `claim_route_fold` (not the `.dag` model's pure
    // fold), and, for the outcomes a `.dag` claim can actually return, the real `cli_run::run_claim_route`
    // selection-and-execution. Executed locally / on a fleet host, never by required CI
    // (gunbc.design_ruling::no_ci_claim_execution_until_native_frontier_clears).

    use super::*;
    use crate::v1_interpreter::RaisePath;
    use cli_run::{
        ClaimMemberOutcome as M, ClaimOutcome as O, ClaimRouteMember, EntryResolveRefusal as R,
        PanicPayloadKind as K, WitnessRuntimeCause,
    };

    /// An EVALUATED member as the route would hand it to the fold. The receipts are irrelevant to
    /// the verdict (only the outcome is read) and so are pinned to zero here.
    fn member(module_path: &str, function: &str, outcome: O) -> ClaimRouteMember {
        ClaimRouteMember {
            module_path: module_path.to_string(),
            function: function.to_string(),
            outcome: M::Evaluated(outcome),
            eval_steps: 0,
            cpu_ms: 0,
        }
    }

    /// An UNRESOLVED member: the entry carried this identity but its refusal says what kind of
    /// failure it is. The fold reads it by the resolve authority's rule, not as a claim outcome.
    fn unresolved_member(module_path: &str, function: &str, refusal: R) -> ClaimRouteMember {
        ClaimRouteMember {
            module_path: module_path.to_string(),
            function: function.to_string(),
            outcome: M::Unresolved(refusal),
            eval_steps: 0,
            cpu_ms: 0,
        }
    }

    fn runtime_error() -> O {
        O::RuntimeError {
            cause: WitnessRuntimeCause::DivisionByZero,
            message: "division by zero".into(),
            raised_in: RaisePath {
                frames: Vec::new(),
                elided: 0,
            },
        }
    }

    fn budget_interrupt() -> O {
        O::BudgetInterrupted {
            elapsed_at_least_ms: 1000,
            budget_ms: 1000,
            kind: cli_run::BudgetKind::Cpu,
        }
    }

    /// (printed lines, exit status, fold) for one collection -- the only place the route turns
    /// outcomes into a result.
    fn route_fold(members: &[ClaimRouteMember]) -> (Vec<String>, i32, ClaimRouteFold) {
        let fold = claim_route_fold(&[], members, &[]);
        let status = invocation_exit_status(fold.termination());
        (fold.lines.clone(), status, fold)
    }

    /// A JUDGED LINE CLOSES WITH ITS STANDING, after `cpu_ms=`, so `gunbc.target_invocation`
    /// `claim_route_eval_step_standing_of_line` reads it from the end, where the quoted detail cannot reach; a
    /// member with no standing prints no field. The route's own exit does not read the standing: a held claim
    /// that blocks still exits 0 here, and storing it is the reader's decision.
    #[test]
    fn a_judged_line_closes_with_its_standing_and_the_route_exit_does_not_read_it() {
        let members = [
            member("test.claim.zz", "a", O::Pass),
            member("test.claim.zz", "b", O::Pass),
            member("test.claim.zz", "c", O::Pass),
            member("test.claim.zz", "d", O::Pass),
        ];
        let standings = [
            Some(ClaimEvalStepStanding::Admits { budget_steps: 7 }),
            Some(ClaimEvalStepStanding::Blocks { budget_steps: 7 }),
            Some(ClaimEvalStepStanding::Unjudged),
            None,
        ];
        let fold = claim_route_fold(&[], &members, &standings);
        assert!(
            fold.lines[0]
                .ends_with(" eval_steps=0 cpu_ms=0 eval_step_budget=7 eval_step_standing=admits"),
            "{}",
            fold.lines[0]
        );
        assert!(
            fold.lines[1]
                .ends_with(" eval_steps=0 cpu_ms=0 eval_step_budget=7 eval_step_standing=blocks"),
            "{}",
            fold.lines[1]
        );
        assert!(
            fold.lines[2].ends_with(" eval_steps=0 cpu_ms=0 eval_step_standing=unjudged"),
            "{}",
            fold.lines[2]
        );
        assert!(
            fold.lines[3].ends_with(" eval_steps=0 cpu_ms=0"),
            "{}",
            fold.lines[3]
        );
        assert_eq!(invocation_exit_status(fold.termination()), 0);
    }

    // ---- the line schema (gunbc ruling, manager msg_1c4665df) -----------------------------
    // <label> <VERDICT> outcome=<kind> [cause=<token>] [code=<n>] [at=<file:line:col>] [detail="<quoted>"] eval_steps=<n> cpu_ms=<n>
    // Parsers key ONLY on label, verdict, outcome, cause, code, at -- never on detail.

    /// A runtime-error line carries the CLOSED kind and the typed cause token, NOT Rust `Debug`
    /// output (Debug is not a schema -- it re-renders whenever a field is added). The frozen policy
    /// reads a runtime error as NO OBSERVATION (exit 2), never as a definite failure: a raise is the
    /// subject not producing an answer, not the subject answering false.
    #[test]
    fn a_runtime_error_line_carries_the_closed_kind_and_cause_not_debug() {
        let (lines, status, _) = route_fold(&[member("test/claim/x", "boom", runtime_error())]);
        assert_eq!(
            status, 2,
            "a runtime error is no observation, not a failure"
        );
        let line = lines
            .iter()
            .find(|l| l.starts_with("//test/claim/x:boom"))
            .expect("one located line for the identity");
        // Fields parsers key on, verbatim.
        assert!(line.contains("UNOBSERVED"), "the verdict word: {line}");
        assert!(line.contains("outcome=RuntimeError"), "closed kind: {line}");
        assert!(
            line.contains("cause=division-by-zero"),
            "the closed cause token: {line}"
        );
        // The human text is in detail, and it is the last free-text field before the counters.
        assert!(
            line.contains("detail=\"division by zero\""),
            "quoted detail: {line}"
        );
        assert!(
            line.trim_end().ends_with("eval_steps=0 cpu_ms=0"),
            "counters last: {line}"
        );
        // Debug output would open the arm with a brace -- the kind name must not.
        assert!(
            !line.contains("outcome=RuntimeError {"),
            "no Debug rendering: {line}"
        );
    }

    /// The `detail` field is one double-quoted, escaped, SINGLE-LINE string and always the last
    /// free-text field: a panic payload carrying a quote, a backslash and a newline stays on one
    /// line and never leaks a raw newline that would break a parser's per-line read.
    #[test]
    fn a_detail_is_one_escaped_single_line_field_last() {
        let payload = "boom\nsay \"hi\" \\ done";
        let panicked = O::Panicked {
            payload: payload.to_string(),
            payload_kind: K::StringPayload,
        };
        let (lines, status, _) = route_fold(&[member("test/claim/x", "pan", panicked)]);
        assert_eq!(status, 2, "a panic is no observation");
        let line = lines
            .iter()
            .find(|l| l.starts_with("//test/claim/x:pan"))
            .expect("one located line for the identity");
        assert!(line.contains("UNOBSERVED"), "a panic is unobserved: {line}");
        assert!(line.contains("outcome=Panicked"), "closed kind: {line}");
        // The payload kind is StringPayload here, so the typed cause is the string arm.
        assert!(
            line.contains("cause=string_payload"),
            "closed cause: {line}"
        );
        // The whole record is ONE physical line even though the payload carried a newline.
        assert!(!line.contains('\n'), "single line: {line:?}");
        let after_detail = line.split("detail=").nth(1).expect("a detail field");
        assert!(after_detail.starts_with('"'), "detail opens quoted");
        assert!(
            after_detail.ends_with(" eval_steps=0 cpu_ms=0"),
            "detail precedes the trailing counters: {after_detail}"
        );
        // The payload's inner quote is escaped, so the quoted field does not terminate early.
        assert!(
            after_detail.contains("\\\"hi\\\""),
            "the inner quote is escaped: {after_detail}"
        );
        assert!(
            !after_detail.contains("boom\n"),
            "no raw newline from the payload survives"
        );
        // The words survived the escaping round trip.
        assert!(after_detail.contains("boom") && after_detail.contains("done"));
    }

    /// A NON-string panic payload (the kind a `panic_any(42u32)` produces -- two real floor claims do
    /// this) must carry `cause=non_string_payload`, never the fabricated `string_payload`. The kind is
    /// decided at the catch site (`panic_payload_text`), and the fold renders the typed kind.
    #[test]
    fn a_non_string_panic_line_carries_non_string_payload_cause() {
        // `panic_payload_text` substitutes the placeholder text for a non-string payload; the kind is
        // what distinguishes it, so a wrong kind is a wrong machine key on a real crash.
        let placeholder =
            "panic payload is not a string; see the panic hook's stderr line for the \
                           message and location";
        let (lines, status, _) = route_fold(&[member(
            "test/claim/x",
            "nonstring",
            O::Panicked {
                payload: placeholder.to_string(),
                payload_kind: K::NonStringPayload,
            },
        )]);
        assert_eq!(status, 2, "a panic is no observation");
        let line = lines
            .iter()
            .find(|l| l.starts_with("//test/claim/x:nonstring"))
            .expect("one located line for the identity");
        assert!(line.contains("outcome=Panicked"), "closed kind: {line}");
        assert!(
            line.contains("cause=non_string_payload"),
            "the non-string kind, never string_payload: {line}"
        );
        assert!(
            !line.contains("cause=string_payload"),
            "must not mislabel a non-string payload: {line}"
        );
    }

    // ---- held ---------------------------------------------------------------------------
    #[test]
    fn a_held_claim_is_held_and_the_route_exits_zero() {
        let (lines, status, fold) = route_fold(&[member("test.claim.zz", "a_holds", O::Pass)]);
        assert_eq!(status, 0);
        assert_eq!(lines.len(), 1);
        assert!(
            lines[0].contains("a_holds") && lines[0].contains("HELD"),
            "{lines:?}"
        );
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimHeld), 1);
    }

    // ---- false --------------------------------------------------------------------------
    #[test]
    fn a_false_claim_did_not_hold_and_the_route_exits_one() {
        let (lines, status, _) = route_fold(&[member("test.claim.zz", "b_fails", O::Fail)]);
        assert_eq!(status, 1);
        assert!(lines[0].contains("b_fails") && lines[0].contains("DID-NOT-HOLD"));
    }

    // ---- non-Bool -----------------------------------------------------------------------
    #[test]
    fn a_non_bool_claim_is_an_observation_that_did_not_hold() {
        let (_lines, status, fold) = route_fold(&[member(
            "test.claim.zz",
            "c_nonbool",
            O::NotBool { got: "5".into() },
        )]);
        assert_eq!(
            status, 1,
            "a non-Bool observation is did-not-hold, never unobserved"
        );
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimDidNotHold), 1);
    }

    // ---- runtime error ------------------------------------------------------------------
    #[test]
    fn a_runtime_error_is_unobserved_and_the_route_exits_two() {
        let (_lines, status, fold) =
            route_fold(&[member("test.claim.zz", "d_error", runtime_error())]);
        assert_eq!(status, 2);
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimUnobserved), 1);
    }

    // ---- unwind -------------------------------------------------------------------------
    #[test]
    fn an_unwind_is_unobserved_not_a_failing_claim() {
        let (_lines, status, fold) = route_fold(&[member(
            "test.claim.zz",
            "e_unwind",
            O::Panicked {
                payload: "boom".into(),
                payload_kind: K::StringPayload,
            },
        )]);
        assert_eq!(status, 2);
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimUnobserved), 1);
    }

    // ---- budget interrupt ---------------------------------------------------------------
    #[test]
    fn a_budget_interrupt_is_unobserved_not_a_failing_claim() {
        let (_lines, status, fold) =
            route_fold(&[member("test.claim.zz", "f_budget", budget_interrupt())]);
        assert_eq!(status, 2);
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimUnobserved), 1);
    }

    // ---- ExitFailure code 1 (the definite refusal) --------------------------------------
    #[test]
    fn a_definite_process_exit_refusal_is_did_not_hold() {
        let (_lines, status, fold) = route_fold(&[member(
            "test.claim.zz",
            "g_exit1",
            O::ExitFailure {
                code: 1,
                reason: Some("refused".into()),
            },
        )]);
        assert_eq!(
            status, 1,
            "a code-1 protocol refusal is an observation that did not hold"
        );
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimDidNotHold), 1);
    }

    // ---- ExitFailure code 2 (THE REPAIR) ------------------------------------------------
    #[test]
    fn a_process_exit_code_two_is_unobserved_not_a_failing_claim() {
        let (lines, status, fold) = route_fold(&[member(
            "test.claim.zz",
            "h_exit2",
            O::ExitFailure {
                code: 2,
                reason: Some("unreached".into()),
            },
        )]);
        assert_eq!(
            status, 2,
            "code 2 is the claim-runner's own 'subject unreached' protocol result"
        );
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimUnobserved), 1);
        assert!(
            lines[0].contains("UNOBSERVED"),
            "must not be reported as a failing claim: {lines:?}"
        );
    }

    // ---- false together with unobserved: exits 1 and reports both -----------------------
    #[test]
    fn a_false_claim_beside_an_unobserved_exit_reports_both_and_exits_one() {
        let (lines, status, fold) = route_fold(&[
            member("test.claim.zz", "i_fails", O::Fail),
            member(
                "test.claim.zz",
                "j_unreached",
                O::ExitFailure {
                    code: 2,
                    reason: None,
                },
            ),
        ]);
        assert_eq!(status, 1, "a definite failure dominates");
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimDidNotHold), 1);
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimUnobserved), 1);
        // BOTH are reported, on their own located lines.
        assert!(lines
            .iter()
            .any(|l| l.contains("i_fails") && l.contains("DID-NOT-HOLD")));
        assert!(lines
            .iter()
            .any(|l| l.contains("j_unreached") && l.contains("UNOBSERVED")));
    }

    // ---- empty selection exits 2 --------------------------------------------------------
    #[test]
    fn an_empty_selection_is_the_subject_unreached() {
        let (lines, status, fold) = route_fold(&[]);
        assert_eq!(status, 2);
        assert!(lines.is_empty());
        assert!(fold.verdicts.is_empty());
    }

    // ---- a resolve failure is NOT a finding: it is the absence of an observation -------------
    //
    // The route calls the TYPED resolve, so each refusal carries its own kind, and the fold maps
    // EVERY unresolved entry to UNOBSERVED (plan section 2: a known selected claim that cannot
    // execute gets an unobserved outcome with its cause). A resolve finding is not evidence the claim
    // evaluated and did not hold. `NotAttempted` is NOT reused here -- it means "a sibling's unwind
    // stopped the line."
    #[test]
    fn a_closure_diagnostic_is_unobserved_and_held_siblings_still_run() {
        // The brief's A/B/C case: A holds, B cannot resolve, C holds. A and C run; B is located as
        // an unobserved outcome carrying its cause; the aggregate is subject unreached (exit 2), not
        // success and not a finding.
        let (lines, status, fold) = route_fold(&[
            member("test.claim.zz", "a_holds", O::Pass),
            unresolved_member(
                "test.claim.zz",
                "b_broken",
                R::ClosureDiagnostics {
                    message: "name 'phantom_fn' not found in test.claim.zz_broken".into(),
                },
            ),
            member("test.claim.zz", "c_holds", O::Pass),
        ]);
        assert_eq!(
            status, 2,
            "one unobserved among held siblings, no definite failure -> subject unreached (exit 2)"
        );
        assert_eq!(
            fold.count(ClaimRouteVerdict::ClaimHeld),
            2,
            "A and C still run"
        );
        assert_eq!(
            fold.count(ClaimRouteVerdict::ClaimUnobserved),
            1,
            "B is an absence of an observation, not a finding"
        );
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimDidNotHold), 0);
        assert!(
            lines.iter().any(|l| l.contains("b_broken")
                && l.contains("UNOBSERVED")
                && l.contains("outcome=ClosureDiagnostics")
                && l.contains("phantom_fn")),
            "B is located as unobserved with its typed arm keyed and text in detail: {lines:?}"
        );
        // A and C report their own held lines -- one resolve failure does not abort the others.
        assert!(lines
            .iter()
            .any(|l| l.contains("a_holds") && l.contains("HELD")));
        assert!(lines
            .iter()
            .any(|l| l.contains("c_holds") && l.contains("HELD")));
    }

    #[test]
    fn a_missing_entry_is_no_observation() {
        let (lines, status, fold) = route_fold(&[unresolved_member(
            "test.claim.zz",
            "b_missing",
            R::EntryMissing {
                message: "entry test/claim/zz_missing.dag is absent".into(),
            },
        )]);
        assert_eq!(status, 2);
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimUnobserved), 1);
        assert!(
            lines[0].contains("UNOBSERVED")
                && lines[0].contains("outcome=EntryMissing")
                && lines[0].contains("detail=\"entry "),
            "the located arm is keyed and the refusal text is in detail: {lines:?}"
        );
    }

    #[test]
    fn a_resolve_infrastructure_refusal_is_no_observation() {
        let (_lines, status, fold) = route_fold(&[unresolved_member(
            "test.claim.zz",
            "b_infra",
            R::ResolveInfrastructure {
                message: "HostBudgetUnreadable: no modeled host memory source".into(),
            },
        )]);
        assert_eq!(
            status, 2,
            "an unresolved infrastructure refusal is no observation, never a finding"
        );
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimUnobserved), 1);
    }

    // ---- an operand that selected nothing is located, and a held claim cannot hide it -------
    #[test]
    fn an_operand_that_selected_no_claim_is_located_and_blocks_success() {
        let held = TargetPattern::SingleTarget(Label {
            package_segments: vec!["test".into(), "claim".into(), "zz".into()],
            target: "a".into(),
        });
        let missing = TargetPattern::SingleTarget(Label {
            package_segments: vec!["test".into(), "claim".into(), "zz".into()],
            target: "b".into(),
        });
        let members = [member("test.claim.zz", "a", O::Pass)];
        let fold = claim_route_fold(&[held.clone(), missing.clone()], &members, &[]);
        assert_eq!(
            invocation_exit_status(fold.termination()),
            2,
            "A held and B selected nothing: the batch has no observation for B"
        );
        assert_eq!(
            fold.verdicts.len(),
            1,
            "no claim identity is invented for B"
        );
        assert_eq!(fold.unmatched, vec!["//test/claim/zz:b".to_string()]);
        assert!(
            fold.lines
                .iter()
                .any(|l| l
                    .starts_with("//test/claim/zz:b UNOBSERVED outcome=OperandSelectedNothing")),
            "B is located on its own line: {:?}",
            fold.lines
        );
        // A definite failure still dominates the missing operand (exit 1, not 2).
        let failed = claim_route_fold(
            &[held.clone(), missing],
            &[member("test.claim.zz", "a", O::Fail)],
            &[],
        );
        assert_eq!(invocation_exit_status(failed.termination()), 1);
        // The discriminating control: the same member under the operand that selects it alone holds.
        let alone = claim_route_fold(&[held], &members, &[]);
        assert_eq!(invocation_exit_status(alone.termination()), 0);
        assert!(alone.unmatched.is_empty());
    }

    // ---- a duplicated outcome for A cannot satisfy B ------------------------------------
    #[test]
    fn a_duplicated_outcome_for_one_identity_cannot_satisfy_a_missing_one() {
        // Two outcomes for A, none for B: the contract is one outcome per identity, so the route
        // fails closed rather than reporting success on a doubled A.
        let (lines, status, fold) = route_fold(&[
            member("test.claim.zz", "a", O::Pass),
            member("test.claim.zz", "a", O::Pass),
        ]);
        assert_ne!(status, 0, "a doubled A must not certify success");
        assert_eq!(status, 2);
        assert!(fold.duplicate.as_deref().is_some());
        assert_eq!(
            fold.verdicts.len(),
            1,
            "the duplicate is dropped, not counted"
        );
        assert_eq!(lines.len(), 1, "only the first line for A survives");

        // The discriminating control: the SAME two held outcomes across two DISTINCT identities DO
        // satisfy the contract -- so the failure above is about the identity join, not the count.
        let (_l2, status2, fold2) = route_fold(&[
            member("test.claim.zz", "a", O::Pass),
            member("test.claim.zz", "b", O::Pass),
        ]);
        assert_eq!(status2, 0);
        assert!(fold2.duplicate.is_none());
    }

    // ---- a duplicate blocks success but NEVER overrides a definite failure -----------------
    #[test]
    fn a_duplicate_does_not_override_a_definite_failure() {
        // A Pass, A Pass (the second dropped as a duplicate), B Fail. The rule gives exit 1 (a
        // definite failure dominates), NOT the subject unreached a lone duplicate would give.
        let (lines, status, fold) = route_fold(&[
            member("test.claim.zz", "a", O::Pass),
            member("test.claim.zz", "a", O::Pass),
            member("test.claim.zz", "b", O::Fail),
        ]);
        assert_eq!(
            status, 1,
            "a definite failure still gives 1 despite the duplicate"
        );
        assert!(
            fold.duplicate.as_deref().is_some(),
            "the duplicate is still recorded (it blocks success)"
        );
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimDidNotHold), 1);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("b") && l.contains("DID-NOT-HOLD")),
            "B's definite failure is reported on its own line: {lines:?}"
        );
    }

    // ---- the real selection-and-execution path, end to end ------------------------------
    //
    // These drive the WHOLE seed claim route on scratch sources -- the floor's discovery authority,
    // the real per-claim evaluation, then the one fold -- which is "the real gunbc test path" as
    // opposed to the pure adapter/fold controls above. Discovery resolves the floor's own authority
    // module from the real witness roots and the scratch claims from the scratch root; entry
    // resolution reads workspace-relative paths against the process cwd (the `gunbc` binary stands
    // at the workspace root, a cargo test at the crate), so each run pins it to the workspace root
    // -- the value the seed's own `run_claim_route` sets it to anyway.
    //
    // The live execution controls run explicitly on a local or fleet worker under release.
    //     cargo test -p v1-compiler --release --lib claim_route_result_contract_tests::<name> -- --ignored --test-threads=1
    //
    // ONE scratch corpus carries every scenario; a single route run selects them all and returns the
    // ONE collection every assertion below is drawn from -- so the contract is checked over the very
    // collection the route produced, not a hand-assembled one.
    #[test]
    #[ignore = "executes live claims; run explicitly with --release"]
    fn the_real_route_gives_each_selected_identity_one_located_outcome() {
        let members = real_route(&[
            // A and C: resolvable entries, both hold.
            ("zz_ac.dag", "module test.claim.zz_ac\n\ntest fn zz_a() -> Bool {\n  true\n}\n\ntest fn zz_c() -> Bool {\n  true\n}\n"),
            // B: its entry imports a module the subject does not hold, so the entry cannot resolve.
            ("zz_broken.dag", "module test.claim.zz_broken\nimport test.claim.zz_nonexistent_module_xyz { phantom_fn }\n\ntest fn zz_b() -> Bool {\n  phantom_fn()\n}\n"),
            // The code-2 repair, end to end: a held claim and an unobserved ProcessExit code 2.
            ("zz_exits.dag", "module test.claim.zz_exits\nimport std.process { ProcessExit, ExitSuccess, ExitFailure }\n\ntest fn held() -> Bool {\n  true\n}\n\ntest fn unreached() -> ProcessExit {\n  ExitFailure { code: 2, reason: \"the subject was not reached\" }\n}\n"),
            // The value-returning outcomes the real runner produces.
            ("zz_truths.dag", "module test.claim.zz_truths\nimport std.process { ProcessExit, ExitSuccess, ExitFailure }\n\ntest fn passes() -> Bool {\n  true\n}\n\ntest fn fails() -> Bool {\n  false\n}\n\ntest fn nonbool() -> Int {\n  5\n}\n\ntest fn refused() -> ProcessExit {\n  ExitFailure { code: 1, reason: \"a definite refusal\" }\n}\n"),
        ]);

        let outcome_of = |name: &str| -> M {
            members
                .iter()
                .find(|m| m.function == name)
                .unwrap_or_else(|| panic!("the selected identity {name} must appear once"))
                .outcome
                .clone()
        };

        // Each selected identity is present EXACTLY once and carries the outcome its runner observed.
        for name in ["zz_a", "zz_c", "held", "passes"] {
            assert!(
                matches!(outcome_of(name), M::Evaluated(O::Pass)),
                "{name} must hold"
            );
            assert_eq!(
                members.iter().filter(|m| m.function == name).count(),
                1,
                "{name} appears exactly once"
            );
        }
        assert!(matches!(outcome_of("fails"), M::Evaluated(O::Fail)));
        assert!(matches!(
            outcome_of("nonbool"),
            M::Evaluated(O::NotBool { .. })
        ));
        assert!(matches!(
            outcome_of("refused"),
            M::Evaluated(O::ExitFailure { code: 1, .. })
        ));
        // THE REPAIR, end to end: the runner hands back the typed ProcessExit; the fold reads code 2.
        assert!(
            matches!(
                outcome_of("unreached"),
                M::Evaluated(O::ExitFailure { code: 2, .. })
            ),
            "the code-2 claim must arrive as a typed ProcessExit, not a Bool"
        );
        // B's entry cannot resolve: a phantom import is a CLOSURE DIAGNOSTIC carried as the typed
        // refusal -- an ABSENCE of an observation (unobserved) with its cause, NOT a finding that the
        // claim evaluated and did not hold (plan section 2) -- on exactly one located line.
        assert!(
            matches!(
                outcome_of("zz_b"),
                M::Unresolved(R::ClosureDiagnostics { .. })
            ),
            "B's phantom import must be a located closure refusal: {:?}",
            outcome_of("zz_b")
        );

        // Both the printed lines and the exit status come from THIS one collection.
        let (lines, status, fold) = route_fold(&members);
        assert_eq!(members.len(), 9, "one outcome per selected identity");
        assert_eq!(fold.verdicts.len(), 9);
        assert_eq!(fold.count(ClaimRouteVerdict::ClaimHeld), 4); // zz_a, zz_c, held, passes
        assert_eq!(
            fold.count(ClaimRouteVerdict::ClaimDidNotHold),
            3,
            "the definite observations: fails, nonbool, refused(1)"
        );
        assert_eq!(
            fold.count(ClaimRouteVerdict::ClaimUnobserved),
            2,
            "the code-2 exit AND B's unresolved closure -- both absences of an observation"
        );
        // A definite failure is present, so the route exits 1 -- and A and C still ran, B is located.
        assert_eq!(status, 1);
        assert_eq!(lines.len(), 9);
        assert!(
            lines
                .iter()
                .any(|l| l.contains("unreached") && l.contains("UNOBSERVED")),
            "code 2 must be reported unobserved, never as a failing claim: {lines:?}"
        );
        assert!(
            lines.iter().any(|l| l.contains("zz_b")
                && l.contains("UNOBSERVED")
                && l.contains("outcome=ClosureDiagnostics")),
            "B is located on its own unobserved line with its typed cause: {lines:?}"
        );
        assert!(lines
            .iter()
            .any(|l| l.contains("zz_a") && l.contains("HELD")));
    }

    // ---- an empty selection through the real route is the subject unreached ---------------
    #[test]
    #[ignore = "executes live claims; run explicitly with --release"]
    fn an_empty_selection_through_the_real_route_is_the_subject_unreached() {
        let members = real_route_named(
            "zz_ac.dag",
            "module test.claim.zz_ac\n\ntest fn zz_a() -> Bool {\n  true\n}\n",
            "test.claim.zz_matches_nothing",
        );
        assert!(members.is_empty(), "selecting nothing yields no outcome");
        let (lines, status, fold) = route_fold(&members);
        assert_eq!(status, 2);
        assert!(lines.is_empty());
        assert!(fold.verdicts.is_empty());
    }

    // ---- scratch claim root + the real route --------------------------------------------
    fn scratch_root(name: &str, files: &[(&str, &str)]) -> String {
        let dir = cli_run::workspace_root()
            .join("target")
            .join(format!("gunbc_claim_route_contract_{name}"));
        let _ = std::fs::remove_dir_all(&dir);
        let claim_dir = dir.join("test").join("claim");
        std::fs::create_dir_all(&claim_dir).expect("scratch claim dir");
        for (file, body) in files {
            std::fs::write(claim_dir.join(file), body).expect("scratch claim source");
        }
        dir.to_string_lossy().into_owned()
    }

    /// Run the REAL claim route over one scratch corpus, selecting ONLY the scratch modules (the
    /// `zz_` prefix is unique to these fixtures -- no real `test.claim.zz_*` module exists), so the
    /// route evaluates the scratch claims and not the floor. This is the host route's own discipline
    /// (the operand narrows the module before evaluation); a `_|_ true` selector would select every
    /// corpus claim and run the floor, which is out of scope here.
    fn real_route(files: &[(&str, &str)]) -> Vec<ClaimRouteMember> {
        real_route_run(files, &|module| module.starts_with("test.claim.zz_"))
    }

    /// As `real_route`, but selecting only `selected_module` (so a corpus can drive an empty
    /// selection by naming a module it does not contain).
    fn real_route_named(file: &str, body: &str, selected_module: &str) -> Vec<ClaimRouteMember> {
        real_route_run(&[(file, body)], &|module| module == selected_module)
    }

    fn real_route_run(
        files: &[(&str, &str)],
        module_selected: &dyn Fn(&str) -> bool,
    ) -> Vec<ClaimRouteMember> {
        std::env::set_current_dir(cli_run::workspace_root()).expect("enter workspace");
        let scratch = scratch_root("shared", files);
        // The floor discovery authority and every real import a scratch fixture's closure can reach
        // are under the floor's own witness roots, so the index walk uses them; the scratch dir is
        // prepended so the scratch modules themselves are in the index.
        let mut roots = vec![scratch];
        roots.extend(cli_run::witness_layer_roots());
        // The witness exercises SELECTION, not a mode: it asks the question an unspelled `gunbc test`
        // asks, which `execution_mode_for` answers Hermetic, and passes no fixture store.
        cli_run::run_claim_route(
            &roots,
            &[],
            module_selected,
            &|_, _| true,
            crate::v1_interpreter::ExecutionMode::Hermetic,
            None,
            None,
        )
        .expect("the scratch corpus must resolve to a collection, not a route refusal")
    }

    fn route_over(
        roots: &[String],
        scopes: &[cli_run::ClaimSelectionScope],
        module_selected: &dyn Fn(&str) -> bool,
    ) -> Result<Vec<ClaimRouteMember>, String> {
        std::env::set_current_dir(cli_run::workspace_root()).expect("enter workspace");
        cli_run::run_claim_route(
            roots,
            scopes,
            module_selected,
            &|_, _| true,
            crate::v1_interpreter::ExecutionMode::Hermetic,
            None,
            None,
        )
    }

    fn module_scope(module: &str, beneath: bool) -> cli_run::ClaimSelectionScope {
        cli_run::ClaimSelectionScope {
            module_segments: module.split('.').map(str::to_string).collect(),
            beneath,
        }
    }

    fn outcomes_of(members: &[ClaimRouteMember], module: &str) -> Vec<(String, M)> {
        let mut out: Vec<(String, M)> = members
            .iter()
            .filter(|m| m.module_path == module)
            .map(|m| (m.function.clone(), m.outcome.clone()))
            .collect();
        out.sort_by(|a, b| a.0.cmp(&b.0));
        out
    }

    fn labels_of(members: &[ClaimRouteMember]) -> Vec<String> {
        let mut labels: Vec<String> = members
            .iter()
            .map(|m| format!("{}:{}", m.module_path, m.function))
            .collect();
        labels.sort();
        labels
    }

    struct GovernedClaimPackage(std::path::PathBuf);

    impl GovernedClaimPackage {
        fn new(package: &str, files: &[(&str, &str)]) -> Self {
            let dir = cli_run::workspace_root()
                .join("dag/test/claim")
                .join(package);
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("governed fixture package");
            for (file, body) in files {
                std::fs::write(dir.join(file), body).expect("governed fixture source");
            }
            GovernedClaimPackage(dir)
        }
    }

    impl Drop for GovernedClaimPackage {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    #[test]
    #[ignore = "drives the real claim route over the live corpus; run with --release --ignored"]
    fn a_generated_provider_is_acquired_whatever_else_the_batch_selects() {
        let importer = "test.claim.zz_coercion_importer";
        let scratch = scratch_root(
            "provider_batch",
            &[(
                "zz_coercion_importer.dag",
                "module test.claim.zz_coercion_importer\n\nimport std.coercion { dag_can_cast }\n\ntest fn zz_imports_the_route() -> Bool {\n  dag_can_cast(source_type: \"Int\", target_type: \"Int\") || true\n}\n",
            )],
        );
        let mut roots = vec![scratch];
        roots.extend(cli_run::witness_layer_roots());
        let crossing = "test.claim.host_text_crossing_entry_witness";
        let isolated = route_over(&roots, &[module_scope(crossing, false)], &|m| m == crossing)
            .expect("the isolated crossing witness is a collection, not a route refusal");
        let batched = route_over(
            &roots,
            &[module_scope(crossing, false), module_scope(importer, false)],
            &|m| m == crossing || m == importer,
        )
        .expect("the batched crossing witness is a collection, not a route refusal");
        let held = vec![
            (
                "a_nonempty_host_text_crosses_to_a_nonempty_sequence".to_string(),
                M::Evaluated(O::Pass),
            ),
            (
                "an_empty_host_text_crosses_to_an_empty_sequence".to_string(),
                M::Evaluated(O::Pass),
            ),
        ];
        assert_eq!(outcomes_of(&isolated, crossing), held, "isolated");
        assert_eq!(outcomes_of(&batched, crossing), held, "batched");
    }

    #[test]
    #[ignore = "drives the real claim route over the live corpus; run with --release --ignored"]
    fn a_bare_name_binds_alike_whatever_else_the_batch_selects() {
        let parent = "test.claim.zz_bare_parent";
        let child = "test.claim.zz_bare_parent.child";
        let scratch = scratch_root(
            "bare_batch",
            &[
                (
                    "zz_bare_parent.dag",
                    "module test.claim.zz_bare_parent\n\nfn zz_bare_unique_helper() -> Bool {\n  true\n}\n\ntest fn zz_parent_calls_its_helper() -> Bool {\n  zz_bare_unique_helper()\n}\n",
                ),
                (
                    "zz_bare_child.dag",
                    "module test.claim.zz_bare_parent.child\n\ntest fn zz_child_calls_the_parent_helper() -> Bool {\n  zz_bare_unique_helper()\n}\n",
                ),
            ],
        );
        let mut roots = vec![scratch];
        roots.extend(cli_run::witness_layer_roots());
        let isolated = route_over(&roots, &[module_scope(child, false)], &|m| m == child)
            .expect("the isolated child is a collection, not a route refusal");
        let batched = route_over(
            &roots,
            &[module_scope(child, false), module_scope(parent, false)],
            &|m| m == child || m == parent,
        )
        .expect("the batched child is a collection, not a route refusal");
        assert_eq!(outcomes_of(&isolated, child).len(), 1);
        assert_eq!(
            outcomes_of(&isolated, child),
            outcomes_of(&batched, child),
            "the child's bare name must bind alike whether or not its parent is selected"
        );
        assert_eq!(
            outcomes_of(&batched, parent),
            vec![(
                "zz_parent_calls_its_helper".to_string(),
                M::Evaluated(O::Pass)
            )],
            "the helper binds for the module that declares it"
        );
    }

    #[test]
    #[ignore = "drives the real claim route over the live corpus; run with --release --ignored"]
    fn every_spelling_of_a_governed_root_selects_the_same_subtree() {
        let package = format!("zz_claim_route_spelling_{}", std::process::id());
        let _fixture = GovernedClaimPackage::new(
            &package,
            &[
                (
                    "a.dag",
                    &format!(
                        "module test.claim.{package}.a\n\ntest fn zz_a() -> Bool {{\n  true\n}}\n"
                    ),
                ),
                (
                    "b.dag",
                    &format!(
                        "module test.claim.{package}.b\n\ntest fn zz_b() -> Bool {{\n  true\n}}\n"
                    ),
                ),
            ],
        );
        let subtree = format!("test.claim.{package}");
        let prefix = format!("{subtree}.");
        let absolute = cli_run::workspace_root()
            .join("dag")
            .to_string_lossy()
            .into_owned();
        let labels_under = |dag: &str| {
            let roots = vec![dag.to_string(), "src/v2".to_string()];
            labels_of(
                &route_over(&roots, &[module_scope(&subtree, true)], &|m| {
                    m.starts_with(&prefix)
                })
                .unwrap_or_else(|cause| panic!("--source-root {dag}: {cause}")),
            )
        };
        let expected = vec![format!("{subtree}.a:zz_a"), format!("{subtree}.b:zz_b")];
        assert_eq!(labels_under("dag"), expected, "dag");
        assert_eq!(labels_under("./dag"), expected, "./dag");
        assert_eq!(labels_under(&absolute), expected, "{absolute}");
    }

    #[test]
    #[ignore = "drives the real claim route over the live corpus; run with --release --ignored"]
    fn a_module_two_roots_declare_refuses_under_every_selector_and_one_file_is_one_member() {
        let package = format!("zz_claim_route_dup_{}", std::process::id());
        let child = format!("test.claim.{package}.child");
        let body = format!("module {child}\n\ntest fn zz_child() -> Bool {{\n  true\n}}\n");
        let _fixture = GovernedClaimPackage::new(&package, &[("child.dag", &body)]);
        let governed_path = format!("dag/test/claim/{package}/child.dag");
        let custom = scratch_root(
            &format!("dup_{}", std::process::id()),
            &[("child.dag", &body)],
        );
        let custom_path = format!(
            "target/gunbc_claim_route_contract_dup_{}/test/claim/child.dag",
            std::process::id()
        );
        let subtree = format!("test.claim.{package}");
        let prefix = format!("{subtree}.");
        let selected = |m: &str| m.starts_with(&prefix);
        let both_roots = vec!["dag".to_string(), "src/v2".to_string(), custom.clone()];
        for (spelling, scope) in [
            ("subtree", module_scope(&subtree, true)),
            (":all", module_scope(&child, false)),
        ] {
            let refused = route_over(&both_roots, &[scope], &selected);
            let cause = refused
                .as_ref()
                .err()
                .unwrap_or_else(|| panic!("{spelling} must refuse the collision: {refused:?}"));
            assert!(
                cause.contains(&format!("module {child} is declared in both"))
                    && cause.contains(&governed_path)
                    && cause.contains(&custom_path),
                "{spelling} must name both files: {cause}"
            );
        }
        let _ = std::fs::remove_dir_all(&custom);
        let governed_only = vec!["dag".to_string(), "src/v2".to_string()];
        let members = route_over(
            &governed_only,
            &[module_scope(&subtree, true), module_scope(&child, false)],
            &selected,
        )
        .expect("overlapping selectors over one file are a collection, not a refusal");
        assert_eq!(labels_of(&members), vec![format!("{child}:zz_child")]);
    }
}

#[cfg(test)]
mod native_route_termination_tests {
    use super::*;

    /// THE CONTROL FOR THE NATIVE ROUTE OF THE GENERATOR SWEEP. The instrument's only producer is
    /// `TargetProducer::NativeClaimProgram` -- emit-by-seed + cargo-build + exec, the same authority
    /// instrument labels travel. If the row is removed, retargeted at any interpreter route
    /// (SelfHost/Interpreted/RetainedHost) or downgraded to a wrapper, this test goes red: the
    /// sweep's native route is the claim, and a fallback in the registry would silently run the
    /// interpreter instead of the emitted program while still printing rows.
    #[test]
    fn roster_import_sweep_native_is_bound_to_the_native_claim_program_producer() {
        let label = instrument_label("roster-import-sweep-native");
        let row = instrument_registry()
            .into_iter()
            .find(|(l, _)| l == &label)
            .unwrap_or_else(|| panic!("roster-import-sweep-native lost its registry row"));
        assert!(
            matches!(
                row.1,
                TargetProducer::NativeClaimProgram {
                    entry: "dag/gunbc/instruments/roster_import_sweep_native.dag"
                }
            ),
            "roster-import-sweep-native must run through NativeClaimProgramProducer, found a fallback: {:?}",
            row.1
        );
    }

    /// `gunbc.target_invocation` `claim_route_termination`, mirrored: the same five rows
    /// `test.claim.target_invocation_witness` `the_claim_route_termination_maps_to_the_three_exit_statuses`
    /// pins on the model, so the host mirror cannot drift from it silently.
    #[test]
    fn claim_route_termination_matches_the_model() {
        use ClaimRouteVerdict::*;
        let status = |v: &[ClaimRouteVerdict]| invocation_exit_status(claim_route_termination(v));
        assert_eq!(status(&[ClaimHeld, ClaimHeld]), 0);
        assert_eq!(status(&[ClaimHeld, ClaimDidNotHold]), 1);
        assert_eq!(status(&[ClaimUnobserved, ClaimDidNotHold]), 1);
        assert_eq!(status(&[ClaimHeld, ClaimUnobserved]), 2);
        assert_eq!(status(&[]), 2);
    }

    /// The claim universe is asked AFTER the native one and refuses what lies outside it, mirroring
    /// the model's admission rows.
    #[test]
    fn claim_universe_containment_matches_the_model() {
        let within = |operand: &str| {
            target_pattern_within(
                &parse_target_pattern(operand).expect("pattern"),
                &claim_route_universe(),
            )
        };
        assert!(within("//test/claim/target_invocation_witness:w"));
        assert!(within("//test/claim/target_invocation_witness:all"));
        assert!(within("//test/claim/..."));
        assert!(!within("//test/..."));
        assert!(!within("//dag/test/claim/compute:all"));
        assert!(!within("//gunbc/instruments:self-host"));
    }

    /// THE TERMINATION WORD DECIDES THIS VERB'S STATUS, NOT THE MEMBER WORD.
    ///
    /// `native_route_termination_under_qualification` now runs INSIDE the emitted binary, so the
    /// `.dag` witness (`a_refused_qualification_cannot_yield_a_pass`) pins the clamp; what is pinned
    /// HERE is that this host obeys the clamped word. The pair below is review 70107 read off the
    /// authority's own words -- every member passed, the lane refused -- and a host that took the
    /// status from the member word again goes red here and only here. A definite failure is status 1
    /// whatever the lane says: demoting it would bury a located defect behind an infrastructure
    /// problem. The member word still reaches the message, so a reader sees which of the two
    /// questions the authority answered.
    #[test]
    fn the_termination_word_and_not_the_member_word_decides_the_status() {
        let outcome = |member: &str, termination: &str| {
            native_member_outcome(
                "//v2/test/claim/parse:all",
                member,
                termination,
                "the lane's qualification REFUSED",
                "s",
            )
        };
        let out = outcome("held", "subject_unreached");
        assert_eq!(
            (out.termination, invocation_exit_status(out.termination)),
            (Termination::SubjectUnreached, 2)
        );
        let out = outcome("held", "held");
        assert_eq!(
            (out.termination, invocation_exit_status(out.termination)),
            (Termination::ObservationHeld, 0)
        );
        let out = outcome("did_not_hold", "did_not_hold");
        assert_eq!(
            (out.termination, invocation_exit_status(out.termination)),
            (Termination::ObservationDidNotHold, 1)
        );
        assert!(
            out.message
                .contains("a selected test evaluated and did not hold"),
            "{}",
            out.message
        );
        let out = outcome("subject_unreached", "subject_unreached");
        assert_eq!(out.termination, Termination::SubjectUnreached);
        assert!(
            out.message.contains("no verdict was obtained"),
            "{}",
            out.message
        );
    }

    /// AN UNKNOWN WORD IS NO OBSERVATION, IN EITHER SLOT. A binary printing a word outside the
    /// authority's closed set is not the binary this host was built against, and reading it as any
    /// status is the absorbing answer gunbc.design_argument::fail_closed refuses.
    #[test]
    fn an_unknown_termination_word_is_no_observation() {
        for (member, termination) in [("admitted", "held"), ("held", "admitted"), ("", "held")] {
            let out = native_member_outcome(
                "//v2/test/claim/parse:all",
                member,
                termination,
                "the lane's qualification held",
                "s",
            );
            assert_eq!(out.termination, Termination::SubjectUnreached);
            assert!(
                out.message.contains("invocation_termination_word"),
                "the refusal must name the authority it disagrees with, got: {}",
                out.message
            );
        }
    }
}

#[cfg(test)]
mod binary_freshness_tests {
    use super::*;
    use cli_run::build_slice_identity::{
        build_slice_files, build_slice_identity, build_slice_roots,
    };
    use std::path::{Path, PathBuf};

    fn observed(carried: &str, checkout: &str) -> BinaryProvenanceObservation {
        BinaryProvenanceObservation::Observed {
            binary: "bin".into(),
            carried: carried.into(),
            checkout: checkout.into(),
        }
    }

    /// Mirrors `test.claim.target_invocation_witness`'s freshness tests: equal identities admit,
    /// unequal refuse naming BOTH, an unreadable slice is undecided.
    #[test]
    fn freshness_matches_the_model() {
        assert_eq!(
            assess_binary_freshness(&observed("sha256:aa", "sha256:aa")),
            BinaryFreshness::Fresh {
                binary: "bin".into(),
                identity: "sha256:aa".into()
            }
        );
        let stale = assess_binary_freshness(&observed("sha256:aa", "sha256:bb"));
        let line = binary_freshness_rendered(&stale);
        assert!(line.contains("cause=StaleBinary"), "{line}");
        assert!(
            line.contains("sha256:aa") && line.contains("sha256:bb"),
            "{line}"
        );
        assert!(matches!(
            assess_binary_freshness(&BinaryProvenanceObservation::CheckoutSliceUnreadable {
                binary: "bin".into(),
                reason: "none".into()
            }),
            BinaryFreshness::Undecided { .. }
        ));
    }

    fn write(root: &Path, rel: &str, body: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, body).unwrap();
    }

    /// A workspace shaped like this one: the seed build inputs (`rust-toolchain` absent, as here),
    /// the executable's package with its projection, one linked partition crate, and non-members
    /// beside them.
    fn fixture(root: &Path) {
        let _ = std::fs::remove_dir_all(root);
        for f in [
            "Cargo.toml",
            "Cargo.lock",
            "rust-toolchain.toml",
            ".cargo/config.toml",
        ] {
            write(root, f, f);
        }
        write(root, "src/v1/stage0/Cargo.toml", "pkg");
        write(root, "src/v1/stage0/build.rs", "fn main() {}");
        write(
            root,
            "src/v1/stage0/linked_partition_crates.generated.txt",
            "# header\nsrc/v1/part\n",
        );
        write(root, "src/v1/stage0/src/main.rs", "fn main() {}");
        write(root, "src/v1/stage0/src/cli_run/deep.rs", "// deep");
        write(root, "src/v1/part/Cargo.toml", "part");
        write(root, "src/v1/part/src/lib.rs", "");
        write(root, "src/v1/stage0/tests/integration.rs", "");
        write(root, "dag/std/types.dag", "module std.types");
    }

    fn scratch(name: &str) -> PathBuf {
        std::env::temp_dir().join(format!("build-slice-{}-{name}", std::process::id()))
    }

    /// THE RELATION, OVER REAL FILES. The identity is the same for the same bytes at another path
    /// (a copy of the checkout, the guest's staged tree), moves with any member, and does not move
    /// with a dag/ edit or a test-only file outside the linked sources.
    #[test]
    fn the_build_slice_identity_is_content_over_the_members_only() {
        let a = scratch("a");
        let b = scratch("b");
        fixture(&a);
        fixture(&b);
        let base = build_slice_identity(&a).unwrap();
        assert!(
            base.starts_with("sha256:") && base.len() == 7 + 64,
            "{base}"
        );
        assert_eq!(
            build_slice_identity(&b).unwrap(),
            base,
            "location-independent"
        );
        write(&b, "dag/std/types.dag", "module std.types // edited");
        write(&b, "src/v1/stage0/tests/integration.rs", "// edited");
        assert_eq!(
            build_slice_identity(&b).unwrap(),
            base,
            "non-members do not move it"
        );
        for member in [
            "Cargo.lock",
            "rust-toolchain.toml",
            "src/v1/stage0/src/cli_run/deep.rs",
            "src/v1/part/src/lib.rs",
            "src/v1/stage0/build.rs",
            ".cargo/config.toml",
        ] {
            fixture(&b);
            write(&b, member, "edited");
            assert_ne!(
                build_slice_identity(&b).unwrap(),
                base,
                "{member} is a member"
            );
        }
        // A FILE MOVED BETWEEN TWO MEMBERS IS A DIFFERENT SLICE: the path is in the preimage.
        fixture(&b);
        std::fs::rename(
            b.join("src/v1/stage0/src/cli_run/deep.rs"),
            b.join("src/v1/stage0/src/deep.rs"),
        )
        .unwrap();
        assert_ne!(build_slice_identity(&b).unwrap(), base);
        // A FILE ADDED where nothing was hashed moves it: a seed-input file absent at build, a file
        // added beside a linked crate's manifest (a build.rs Cargo discovers), one in `.cargo`.
        for added in [
            "rust-toolchain",
            "src/v1/part/build.rs",
            ".cargo/extra.toml",
        ] {
            fixture(&b);
            write(&b, added, "added");
            assert_ne!(build_slice_identity(&b).unwrap(), base, "{added} added");
        }
        // AN ABSENT SEED-INPUT FILE is a different slice, not a refusal: its path left the preimage.
        fixture(&b);
        std::fs::remove_file(b.join("rust-toolchain.toml")).unwrap();
        assert_ne!(build_slice_identity(&b).unwrap(), base);
        // A REQUIRED MEMBER ABSENT, A NON-FILE AT A FILE INPUT, OR A PROJECTED CRATE WITH NO src
        // REFUSES, never a smaller slice.
        fixture(&b);
        std::fs::remove_dir_all(b.join(".cargo")).unwrap();
        assert!(build_slice_identity(&b).is_err());
        fixture(&b);
        std::fs::create_dir_all(b.join("rust-toolchain")).unwrap();
        assert!(build_slice_identity(&b).is_err());
        fixture(&b);
        std::fs::remove_dir_all(b.join("src/v1/part/src")).unwrap();
        assert!(build_slice_identity(&b).is_err());
        let _ = std::fs::remove_dir_all(&a);
        let _ = std::fs::remove_dir_all(&b);
    }

    /// WATCHED EQUALS HASHED (the build script's `rerun-if-changed` list is `build_slice_roots`):
    /// every hashed file lies under a watched root, so cargo cannot recompile a member without
    /// rerunning the build script and restamping. Run over this checkout, not a fixture.
    #[test]
    fn every_hashed_file_lies_under_a_watched_root() {
        let ws = cli_run::process_workspace_root();
        let roots = build_slice_roots(&ws).unwrap();
        let files = build_slice_files(&ws).unwrap();
        assert!(files.len() > roots.len(), "{} files", files.len());
        for (rel, _) in &files {
            assert!(
                roots
                    .iter()
                    .any(|r| rel == r.relative() || rel.starts_with(&format!("{}/", r.relative()))),
                "{rel} is hashed and watched by no root"
            );
        }
    }

    /// THE REAL PATH: this test binary was compiled from this checkout by the same build script, so
    /// the identity it carries is the identity re-derived over the checkout. A tree edited after the
    /// build makes this red, which is the refusal `gunbc test` owes that tree.
    #[test]
    fn the_carried_identity_is_this_checkouts_slice() {
        let ws = cli_run::process_workspace_root();
        assert_eq!(
            assess_binary_freshness(&observe_binary_provenance_of(
                "test",
                CARRIED_BUILD_SLICE_IDENTITY,
                &ws
            )),
            BinaryFreshness::Fresh {
                binary: "test".into(),
                identity: CARRIED_BUILD_SLICE_IDENTITY.into()
            }
        );
    }

    /// THE REAL PATH of `gunbc build-slice-identity`: over the checkout this test binary was built
    /// from, the report's two lines are the same identity, the one `gunbc test` judges fresh.
    #[test]
    fn the_build_slice_identity_report_over_this_checkout_names_the_carried_identity_twice() {
        let ws = cli_run::process_workspace_root();
        assert_eq!(
            build_slice_identity_report(&ws).expect("this checkout's slice derives"),
            format!(
                "checkout {CARRIED_BUILD_SLICE_IDENTITY}\ncarried {CARRIED_BUILD_SLICE_IDENTITY}\n"
            )
        );
    }

    /// THE DISCRIMINATING RED: the checkout line is derived from the named tree, never copied from
    /// the stamp. A tree with its own slice reports its own identity beside the unchanged stamp,
    /// and an edit to a member moves the checkout line only.
    #[test]
    fn the_build_slice_identity_report_derives_the_checkout_line_from_the_named_tree() {
        let root = scratch("report");
        fixture(&root);
        let derived = build_slice_identity(&root).unwrap();
        assert_ne!(
            derived, CARRIED_BUILD_SLICE_IDENTITY,
            "the fixture is not this checkout"
        );
        assert_eq!(
            build_slice_identity_report(&root).unwrap(),
            format!("checkout {derived}\ncarried {CARRIED_BUILD_SLICE_IDENTITY}\n")
        );
        std::fs::write(root.join("Cargo.lock"), "# edited").unwrap();
        let edited = build_slice_identity_report(&root).unwrap();
        let moved = build_slice_identity(&root).unwrap();
        assert_ne!(moved, derived);
        assert_eq!(
            edited,
            format!("checkout {moved}\ncarried {CARRIED_BUILD_SLICE_IDENTITY}\n")
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    /// A tree with no build slice refuses; the verb never prints a checkout line it did not derive.
    #[test]
    fn the_build_slice_identity_report_refuses_a_tree_with_no_slice() {
        let empty = scratch("report-empty");
        std::fs::create_dir_all(&empty).unwrap();
        let refused = build_slice_identity_report(&empty).expect_err("no slice, no identity");
        assert!(refused.contains("cannot be derived"), "{refused}");
        let _ = std::fs::remove_dir_all(&empty);
    }

    /// THE ROUTE: a stale verdict refuses with status 2 and never reaches the producer.
    #[test]
    fn a_stale_binary_is_refused_before_any_instrument_runs() {
        let stale = assess_binary_freshness(&observed("sha256:aa", "sha256:bb"));
        let outcome = stale_binary_refusal(&stale).expect("a stale binary is refused");
        assert_eq!(outcome.termination, Termination::Refused);
        assert!(
            outcome.message.contains("cause=StaleBinary"),
            "{}",
            outcome.message
        );
        let fresh = assess_binary_freshness(&observed("sha256:aa", "sha256:aa"));
        assert!(stale_binary_refusal(&fresh).is_none());
    }
}

fn run_self_host_frontier(source_roots: &[String], stage0_crate_dir: &str) -> InvocationOutcome {
    match cli_run::run_self_host_frontier(source_roots, stage0_crate_dir) {
        Ok(code) => InvocationOutcome {
            termination: match code {
                0 => Termination::ObservationHeld,
                1 => Termination::ObservationDidNotHold,
                _ => Termination::SubjectUnreached,
            },
            message: format!(
                "self-host-frontier: exit {code}; the [self-host-frontier] lines above are the derived frontier"
            ),
        },
        Err(cause) => InvocationOutcome {
            termination: Termination::SubjectUnreached,
            message: cause,
        },
    }
}

#[cfg(test)]
mod registry_rows_identity_tests {
    use super::*;
    use crate::v1_interpreter::Value;
    use std::collections::BTreeMap;

    /// One row as the identity join reads it: producer variant name, entry, function and fixture.
    /// `fixture` is part of the identity: production dispatches on it (`run_producer` hands
    /// `(entry, fixture)` to `run_interpreted_serve_parity_witness`, whose canned arm and expected
    /// verdict differ per fixture), and the parity witnesses all share one entry and differ ONLY by
    /// fixture -- omitting it makes twenty distinct producers compare equal.
    type RowReading = (
        String,
        Option<String>,
        Option<String>,
        Option<String>,
        Option<String>,
    );

    fn text(
        ctx: &crate::v1_interpreter::InterpContext,
        fields: &[(crate::v1_interpreter::Symbol, Value)],
        name: &str,
    ) -> Option<String> {
        match ctx.field(fields, name) {
            Some(Value::Str(s)) => Some(s.to_string()),
            _ => None,
        }
    }

    fn row_label(ctx: &crate::v1_interpreter::InterpContext, target: &Value) -> String {
        let Value::Record { fields, .. } = target else {
            panic!("binding target is not a Label")
        };
        let Some(Value::Record { fields: name, .. }) = ctx.field(fields, "target") else {
            panic!("Label.target missing")
        };
        let target_name = text(ctx, name, "name").expect("TargetName.name");
        let package = match ctx.field(fields, "package") {
            Some(Value::Variant {
                variant_name,
                fields,
                ..
            }) if ctx.sym_eq(*variant_name, "PackagePath") => {
                let Some(Value::List(segments)) = ctx.field(fields, "segments") else {
                    panic!("PackagePath.segments missing")
                };
                segments
                    .iter()
                    .map(|s| match s {
                        Value::Str(s) => s.to_string(),
                        other => panic!("segment {other:?}"),
                    })
                    .collect::<Vec<_>>()
                    .join("/")
            }
            _ => String::new(),
        };
        format!("//{package}:{target_name}")
    }

    /// The identity and mutation controls share one observation of the declared rows.
    fn read_rows() -> &'static BTreeMap<String, RowReading> {
        static ROWS: std::sync::OnceLock<BTreeMap<String, RowReading>> = std::sync::OnceLock::new();
        ROWS.get_or_init(evaluate_rows)
    }

    fn evaluate_rows() -> BTreeMap<String, RowReading> {
        let reader = cli_run::workspace_root().join("dag/gunbc/instrument_targets.dag");
        let roots = cli_run::default_source_roots();
        let (_, ctx, _) = cli_run::load_entry_for_functions(
            &cli_run::EntrySession::per_entry(&roots),
            cli_run::ProgramEntry::Path(reader.to_str().expect("utf8 path")),
            &["instrument_bindings".to_string()],
            crate::v1_interpreter::ExecutionMode::Wet,
            None,
            None,
        )
        .expect("resolve instrument_bindings");
        let value =
            crate::v1_interpreter::run_in_context_with_args(&ctx, "instrument_bindings", &[])
                .expect("instrument_bindings");
        let Value::List(bindings) = &value else {
            panic!("instrument_bindings is not a List")
        };
        let mut rows = BTreeMap::new();
        for binding in bindings.iter() {
            let Value::Record { fields, .. } = binding else {
                panic!("binding is not a record")
            };
            let label = row_label(&ctx, ctx.field(fields, "target").expect("binding.target"));
            let Some(Value::Variant {
                variant_name,
                fields: producer,
                ..
            }) = ctx.field(fields, "producer")
            else {
                panic!("{label}: producer is not a variant")
            };
            let (entry, function, fixture) = if ctx.sym_eq(*variant_name, "CliWireProgramProducer")
            {
                let Some(Value::Record { fields: target, .. }) = ctx.field(producer, "target")
                else {
                    panic!("{label}: CliWire target missing")
                };
                let Some(Value::Record {
                    fields: declaration,
                    ..
                }) = ctx.field(target, "declaration")
                else {
                    panic!("{label}: target declaration missing")
                };
                let module = text(&ctx, declaration, "module_path").expect("declaration module");
                let name = text(&ctx, declaration, "decl_name").expect("declaration name");
                let path = cli_run::source_layout_lookup::module_storage_relative(&module)
                    .expect("repository entry path");
                (Some(path), Some(name), None)
            } else {
                (
                    text(&ctx, producer, "entry"),
                    None,
                    text(&ctx, producer, "fixture"),
                )
            };
            let case = text(&ctx, producer, "case");
            let reading = (ctx.resolve(*variant_name), entry, function, fixture, case);
            assert!(
                rows.insert(label.clone(), reading).is_none(),
                "duplicate row {label}"
            );
        }
        rows
    }

    fn registry_reading(producer: &TargetProducer) -> RowReading {
        let debug = format!("{producer:?}");
        let kind = debug
            .split(|c: char| c == ' ' || c == '{')
            .next()
            .unwrap()
            .to_string();
        let (entry, function, fixture, case) = match producer {
            TargetProducer::NativeClaimProgram { entry }
            | TargetProducer::NativeServeProgram { entry } => {
                (Some(entry.to_string()), None, None, None)
            }
            TargetProducer::InterpretedServeProgram { entry, case } => {
                (Some(entry.to_string()), None, None, Some(case.to_string()))
            }
            TargetProducer::InterpretedServeParityWitness {
                entry,
                fixture,
                case,
            } => (
                Some(entry.to_string()),
                None,
                Some(fixture.to_string()),
                Some(case.to_string()),
            ),
            TargetProducer::CliWireProgram { entry, function } => (
                Some(entry.to_string()),
                Some(function.to_string()),
                None,
                None,
            ),
            TargetProducer::SelfHost
            | TargetProducer::V2NativeCli
            | TargetProducer::V2NativeFrontier
            | TargetProducer::EmittedCrateWorkspace
            | TargetProducer::HeadsReadingDifferential
            | TargetProducer::TypedGraphExclusiveBytes
            | TargetProducer::SelfHostBehavioralEquivalence
            | TargetProducer::SelfHostFrontier
            | TargetProducer::CardinalityRealization => (None, None, None, None),
        };
        (format!("{kind}Producer"), entry, function, fixture, case)
    }

    /// Every disagreement, each naming its label; empty when the two populations agree by identity.
    fn mismatches(
        registry: &[(Label, TargetProducer)],
        rows: &BTreeMap<String, RowReading>,
    ) -> Vec<String> {
        let mut out = Vec::new();
        let mut seen = std::collections::BTreeSet::new();
        for (label, producer) in registry {
            let name = render_label(label);
            seen.insert(name.clone());
            match rows.get(&name) {
                None => out.push(format!("{name}: in registry, no row")),
                Some(row) if *row != registry_reading(producer) => out.push(format!(
                    "{name}: registry {:?} != row {row:?}",
                    registry_reading(producer)
                )),
                Some(_) => {}
            }
        }
        out.extend(
            rows.keys()
                .filter(|n| !seen.contains(*n))
                .map(|n| format!("{n}: row, not in registry")),
        );
        out
    }

    /// POSITIVE CONTROL: today's registry and rows agree on all labels.
    #[test]
    fn registry_matches_rows() {
        let rows = read_rows();
        let registry = instrument_registry();
        assert_eq!(registry.len(), rows.len(), "label count differs");
        let found = mismatches(&registry, rows);
        assert!(
            found.is_empty(),
            "registry/rows drift:\n{}",
            found.join("\n")
        );
    }

    /// RED: a shared label whose entry (or function, or kind) differs is the silent hazard; the
    /// check must fail and name that label.
    #[test]
    fn a_mutated_registry_entry_fails_by_name() {
        let rows = read_rows();
        let mut registry = instrument_registry();
        let at = registry
            .iter()
            .position(|(_, p)| matches!(p, TargetProducer::CliWireProgram { .. }))
            .expect("a CliWireProgram arm");
        let victim = render_label(&registry[at].0);
        registry[at].1 = TargetProducer::CliWireProgram {
            entry: "dag/gunbc/instruments/mutated.dag",
            function: "mutated",
        };
        let found = mismatches(&registry, rows);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with(&victim), "{found:?}");
        let at = registry
            .iter()
            .position(|(_, p)| matches!(p, TargetProducer::SelfHost))
            .expect("SelfHost arm");
        registry[at].1 = TargetProducer::V2NativeCli;
        assert_eq!(
            mismatches(&registry, rows).len(),
            2,
            "a kind change must also be named"
        );
    }

    /// RED: the twenty parity witnesses share one entry and differ ONLY by `fixture`, which
    /// production dispatches on (`run_producer` -> `run_interpreted_serve_parity_witness(entry,
    /// fixture, case)`; canned arm and expected verdict are per-fixture). A fixture-only change is the
    /// silent hazard: with `fixture` absent from the reading it compares equal and nothing reports
    /// it. The check must fail and name that label.
    #[test]
    fn a_mutated_parity_fixture_fails_by_name() {
        let rows = read_rows();
        let mut registry = instrument_registry();
        let at = registry
            .iter()
            .position(|(_, p)| matches!(p, TargetProducer::InterpretedServeParityWitness { .. }))
            .expect("a parity-witness arm");
        let victim = render_label(&registry[at].0);
        let (entry, case) = match &registry[at].1 {
            TargetProducer::InterpretedServeParityWitness { entry, case, .. } => (*entry, *case),
            _ => unreachable!("matched above"),
        };
        registry[at].1 = TargetProducer::InterpretedServeParityWitness {
            entry,
            fixture: "fixture-mutated-control",
            case,
        };
        let found = mismatches(&registry, rows);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with(&victim), "{found:?}");
    }

    /// RED: the restart-cost instruments share one entry and one producer kind and differ ONLY by
    /// `case`, which production dispatches on (`run_producer` -> `run_interpreted_serve_program(entry,
    /// case)`; reader, judge, report and boot budget are looked up per entry AND case). A case-only
    /// change is the same silent hazard as a fixture-only one: with `case` absent from the reading it
    /// compares equal and nothing reports it. The check must fail and name that label.
    #[test]
    fn a_mutated_case_fails_by_name() {
        let rows = read_rows();
        let mut registry = instrument_registry();
        let at = registry
            .iter()
            .position(|(_, p)| matches!(p, TargetProducer::InterpretedServeProgram { .. }))
            .expect("an interpreted-serve-program arm");
        let victim = render_label(&registry[at].0);
        let entry = match &registry[at].1 {
            TargetProducer::InterpretedServeProgram { entry, .. } => *entry,
            _ => unreachable!("matched above"),
        };
        registry[at].1 = TargetProducer::InterpretedServeProgram {
            entry,
            case: "case-mutated-control",
        };
        let found = mismatches(&registry, rows);
        assert_eq!(found.len(), 1, "{found:?}");
        assert!(found[0].starts_with(&victim), "{found:?}");
    }
}

#[cfg(test)]
mod instrument_registry_generated_falsifier {
    use super::*;

    // Completeness of this table is not asserted here by counting rows. The identity join already lives
    // in this file: `registry_rows_identity_tests::registry_matches_rows` evaluates
    // gunbc.instrument_targets instrument_bindings through the interpreter and joins it against
    // instrument_registry() by label, kind, entry and function in BOTH directions, so a row dropped from
    // the roster, a row added to the roster without one, or a subject rewritten on either side is named
    // by label. A count copied from today's tree would be a change detector, which gunbc.design_argument::fail_closed refuses:
    // "Completeness is an identity join, not a count equality."

    /// CONTROL: every subject the committed table names is present in this checkout. This is the leg
    /// that a stale table fails -- it is the shape of PR 15298, where a row named a subject that was
    /// no longer the one the model declared.
    #[test]
    fn every_declared_subject_is_present() {
        for (label, producer) in instrument_registry() {
            if let Some(refusal) = instrument_subject_absence_refusal(&producer, &label.target) {
                panic!(
                    "the committed instrument table names a subject the checkout lacks: {}",
                    invocation_refusal_rendered(&refusal)
                );
            }
        }
    }

    /// RED, AND THE FAST ONE: the gate itself refuses a subject the checkout does not carry. This
    /// leg calls the gate directly so the refusal is observed without a dispatch that, absent the
    /// gate, walks into the interpreter on a path that is gone -- the fail-open behaviour this gate
    /// exists to stop, and the reason the dispatch leg below is the slower one.
    #[test]
    fn the_gate_refuses_an_absent_subject_by_name() {
        let absent = "dag/gunbc/instruments/absent_subject_fixture.dag";
        assert!(!std::path::Path::new(absent).exists());
        let refusal = instrument_subject_absence_refusal(
            &TargetProducer::NativeClaimProgram { entry: absent },
            "native-claim-program",
        )
        .expect("an absent subject must be refused, not dispatched");
        let rendered = invocation_refusal_rendered(&refusal);
        assert!(
            rendered.contains("instrument native-claim-program")
                && rendered.contains("names entry ")
                && rendered.contains(absent)
                && rendered.contains("absent from this checkout"),
            "the refusal must name the instrument, the field and the path: {rendered}"
        );
        assert!(
            rendered.contains("instrument_registry_generated.rs"),
            "the refusal must name the file to regenerate: {rendered}"
        );
    }

    /// RED: a generated row whose subject the checkout lacks refuses, typed and located, at exit 2,
    /// and never reaches the subject. Without the check the host would evaluate a path that is gone
    /// and report on it.
    #[test]
    fn a_row_naming_an_absent_subject_refuses_at_the_instrument_exit_two() {
        let absent = "dag/gunbc/instruments/absent_subject_fixture.dag";
        assert!(
            !std::path::Path::new(absent).exists(),
            "the fixture path must stay absent for this test to mean anything"
        );
        let cases = vec![
            (
                TargetProducer::NativeClaimProgram { entry: absent },
                "native-claim-program",
            ),
            (
                TargetProducer::NativeServeProgram { entry: absent },
                "native-serve-startup-refusal",
            ),
            (
                TargetProducer::CliWireProgram {
                    entry: absent,
                    function: "a_function",
                },
                "roster-import-sweep-controls",
            ),
        ];
        for (producer, label) in cases {
            let outcome = run_producer(producer, label);
            assert_eq!(
                outcome.termination,
                Termination::Refused,
                "an absent subject must refuse, not run: {label}"
            );
            assert!(
                outcome
                    .message
                    .contains("which is absent from this checkout")
                    && outcome.message.contains(absent)
                    && outcome.message.contains(&format!("instrument {label}")),
                "the refusal must name the instrument, the field and the path: {}",
                outcome.message
            );
            assert_eq!(
                invocation_exit_status(outcome.termination),
                2,
                "the instrument contract refuses at exit 2"
            );
        }
    }
}

#[cfg(test)]
mod test_batch_admission_controls {
    use super::*;

    /// One request, as the CLI would hand it: nothing spelled but the operands.
    fn request(operands: &[&str]) -> TestInvocationOptions {
        TestInvocationOptions {
            eval_step_standing: false,
            operands: operands.iter().map(|o| o.to_string()).collect(),
            hermetic: false,
            wet: false,
            record: false,
            fixture_store: None,
            source_roots: Vec::new(),
            dry_run: false,
        }
    }

    fn universes() -> (TargetPattern, TargetPattern) {
        (
            native_route_default_pattern().expect("the seed build must hand over its boundary"),
            claim_route_universe(),
        )
    }

    const CANARY: &str =
        "//test/manual/roadmap_launch_canary_oracle:roadmap_launch_canary_oracle_completed";

    fn classified(operands: &[&str]) -> TestOperandClasses {
        let (native, claim) = universes();
        let operands: Vec<String> = operands.iter().map(|o| o.to_string()).collect();
        match classify_test_operands(&operands, &native, &claim) {
            Ok(classes) => classes,
            Err(refused) => panic!("the fold refused: {}", refused.message),
        }
    }

    /// `test.claim.target_invocation_exact_claim_admission_witness` `an_unbound_exact_label_whose_module_resolves_is_a_claim`,
    /// on the mirror: only the canary's module resolves, so the typo beside it stays exact.
    #[test]
    fn an_unbound_exact_label_whose_module_resolves_is_a_claim() {
        let routed = admit_resolvable_exact_targets(
            classified(&[CANARY, "//test/manual/roadmap_launch_canary_oracle_typo:x"]),
            &|_| false,
            &|label: &Label| render_label(label) == CANARY,
        );
        assert_eq!(routed.exact.len(), 1);
        assert_eq!(
            render_label(&routed.exact[0]),
            "//test/manual/roadmap_launch_canary_oracle_typo:x"
        );
        assert_eq!(routed.claim.len(), 1);
        assert!(
            !routed.is_claim_selection(),
            "a batch holding an unknown exact stays mixed"
        );
    }

    /// A lookup failure leaves the exact label undecided and carries the located source error.
    #[test]
    fn a_failed_module_lookup_leaves_the_subject_unreached() {
        let root = scratch_claim_root(
            "unindexable_exact_label",
            &[("headerless.dag", "fn not_a_module() -> Bool { true }\n")],
        );
        let mut options = request(&[CANARY]);
        options.source_roots = vec![root];
        let out = test_verb(&options);
        assert_eq!(
            out.termination,
            Termination::SubjectUnreached,
            "{}",
            out.message
        );
        assert!(out.message.contains("module lookup"), "{}", out.message);
        assert!(!out.message.contains("unknown"), "{}", out.message);
    }

    #[test]
    fn an_unbound_exact_label_whose_module_does_not_resolve_stays_unknown() {
        let routed = admit_resolvable_exact_targets(classified(&[CANARY]), &|_| false, &|_| false);
        assert_eq!((routed.exact.len(), routed.claim.len()), (1, 0));
    }

    #[test]
    fn a_registry_bound_label_keeps_its_producer_even_when_a_module_resolves() {
        let routed = admit_resolvable_exact_targets(
            classified(&["//gunbc/instruments:self-host"]),
            &instrument_registry_binds,
            &|_| true,
        );
        assert_eq!((routed.exact.len(), routed.claim.len()), (1, 0));
    }

    /// The fold, as `test_verb` uses it. `InvocationOutcome` carries no `Debug`, so a refusal is reported
    /// through the message the caller would have read rather than through a derived dump.
    fn admitted(operands: &[&str]) -> TestOperandClasses {
        let (native_universe, claim_universe) = universes();
        classify_test_operands(
            &operands
                .iter()
                .map(|o| o.to_string())
                .collect::<Vec<String>>(),
            &native_universe,
            &claim_universe,
        )
        .unwrap_or_else(|refused| panic!("the batch was refused: {}", refused.message))
    }

    fn refused(operands: &[&str]) -> InvocationOutcome {
        let (native_universe, claim_universe) = universes();
        match classify_test_operands(
            &operands
                .iter()
                .map(|o| o.to_string())
                .collect::<Vec<String>>(),
            &native_universe,
            &claim_universe,
        ) {
            Ok(classes) => panic!(
                "the batch was admitted; it had to be refused (selected {} operand(s))",
                classes.selected
            ),
            Err(refused) => refused,
        }
    }

    /// THE DEFAULT IS A GRANT, NOT A REFUSAL. `gunbc test //test/claim/x:y` is today's contributor and
    /// remote-build test command; an admission that demanded a spelled mode would break every one of them,
    /// so an unspelled mode must reach `execution_mode_for` and come back Hermetic -- the same answer the
    /// claim path gets today.
    #[test]
    fn an_unspelled_mode_grants_hermetic() {
        let request = request(&["//test/claim/github_pull_request_decode_witness:the_recorded_pull_request_body_decodes_at_all"]);
        assert_eq!(request.spelled_mode_flag(), None);
        let granted = request
            .admitted_execution_mode()
            .expect("no mode spelled is not a refusal");
        assert_eq!(granted, None);
        assert_eq!(
            cli_run::execution_mode_for(granted, true, false),
            crate::v1_interpreter::ExecutionMode::Hermetic
        );
    }

    /// THE THREE ARMS OF `std.execution_mode` `ExecutionMode`, each reached by the option that names it.
    /// Record is an arm in its own right -- effects run AND fixtures are written -- which is why it is a
    /// mode flag and not a modifier on another mode.
    #[test]
    fn each_mode_flag_grants_the_mode_it_names() {
        let hermetic = TestInvocationOptions {
            hermetic: true,
            ..request(&["//test/claim/x:y"])
        };
        assert_eq!(
            cli_run::execution_mode_for(
                hermetic
                    .admitted_execution_mode()
                    .expect("--hermetic is admissible"),
                true,
                false
            ),
            crate::v1_interpreter::ExecutionMode::Hermetic
        );

        let wet = TestInvocationOptions {
            wet: true,
            ..request(&["//test/claim/x:y"])
        };
        assert_eq!(
            cli_run::execution_mode_for(
                wet.admitted_execution_mode().expect("--wet is admissible"),
                true,
                false
            ),
            crate::v1_interpreter::ExecutionMode::Wet
        );

        let record = TestInvocationOptions {
            record: true,
            fixture_store: Some("/tmp/keen-fox-230-fixture-store".to_string()),
            ..request(&["//test/claim/x:y"])
        };
        assert_eq!(
            cli_run::execution_mode_for(
                record
                    .admitted_execution_mode()
                    .expect("--record with a store is admissible"),
                true,
                false
            ),
            crate::v1_interpreter::ExecutionMode::Record
        );
    }

    /// `--record --wet` IS A CONFLICT, NOT A COMBINATION, and the refusal names both flags as typed: a
    /// reader who typed two needs to know which two. Under the alternative -- last flag wins -- the same
    /// argv would silently run a different mode from the one the caller asked for.
    #[test]
    fn two_mode_flags_refuse_naming_both() {
        let request = TestInvocationOptions {
            record: true,
            wet: true,
            fixture_store: Some("/tmp/keen-fox-230-fixture-store".to_string()),
            ..request(&["//test/claim/x:y"])
        };
        let reason = request
            .admitted_execution_mode()
            .expect_err("two mode flags are one batch's mode");
        assert!(
            reason.contains("--wet") && reason.contains("--record"),
            "{reason}"
        );
    }

    /// `--record` WITH NOWHERE TO WRITE REFUSES. A recorded batch whose fixtures go nowhere is a batch that
    /// reports success while discarding the evidence it exists to produce.
    #[test]
    fn record_without_a_fixture_store_refuses() {
        let request = TestInvocationOptions {
            record: true,
            ..request(&["//test/claim/x:y"])
        };
        let reason = request
            .admitted_execution_mode()
            .expect_err("--record must name a store");
        assert!(reason.contains("--fixture-store"), "{reason}");
    }

    /// A FIXTURE STORE NAMES THE MODE IT BELONGS TO: a bare `--fixture-store` does not default a mode, it
    /// is refused. Defaulting one would let a caller point at a store and get effects (or none) they never
    /// asked for.
    #[test]
    fn a_fixture_store_without_a_mode_refuses() {
        let request = TestInvocationOptions {
            fixture_store: Some("/tmp/keen-fox-230-fixture-store".to_string()),
            ..request(&["//test/claim/x:y"])
        };
        let reason = request
            .admitted_execution_mode()
            .expect_err("a store must name the mode it belongs to");
        assert!(
            reason.contains("--record") && reason.contains("--hermetic"),
            "{reason}"
        );
    }

    /// `--hermetic --fixture-store` IS GRANTED: replay from a store with no effects is a coherent request,
    /// and refusing it would leave recorded fixtures with no reader.
    #[test]
    fn hermetic_with_a_fixture_store_grants() {
        let request = TestInvocationOptions {
            hermetic: true,
            fixture_store: Some("/tmp/keen-fox-230-fixture-store".to_string()),
            ..request(&["//test/claim/x:y"])
        };
        let granted = request
            .admitted_execution_mode()
            .expect("--hermetic with a store is one mode plus its argument");
        assert_eq!(
            cli_run::execution_mode_for(granted, true, false),
            crate::v1_interpreter::ExecutionMode::Hermetic
        );
        assert!(cli_run::claim_fixture_store_rc(&request.fixture_store_path()).is_some());
    }

    /// THE REPLACE-NOT-APPEND RULE, READABLE IN THE GRANTED VALUE. `--source-root` REPLACES the default
    /// pair: what is granted here is what the route will read, and a granted value still carrying a default
    /// would mean the option was additive -- which is the case where a caller's extra root silently coexists
    /// with a corpus it did not ask for. The control the ruling asked for: give one root, assert the
    /// defaults are absent from what the route receives.
    #[test]
    fn source_roots_replace_the_defaults_rather_than_joining_them() {
        let defaults = cli_run::witness_layer_roots();
        // A root the walk could read: walkability is refused, so the control has to hand over a real
        // directory -- and only ONE, which is the point of the assertion below it.
        let given_root = std::env::temp_dir().join("keen-fox-230-given-root");
        std::fs::create_dir_all(&given_root).expect("a readable root for the control");
        let given = TestInvocationOptions {
            source_roots: vec![given_root.to_string_lossy().into_owned()],
            ..request(&["//test/claim/x:y"])
        };
        let granted = given
            .admitted_source_roots(&defaults)
            .expect("one given root is admissible");
        assert_eq!(granted, vec![given_root.to_string_lossy().into_owned()]);
        for default in &defaults {
            assert!(
                !granted.contains(default),
                "a default root survived an option that replaces the corpus: {default}"
            );
        }
        // And with no option the defaults are what the route reads: setting the corpus is not what the option is for.
        assert_eq!(
            request(&["//test/claim/x:y"])
                .admitted_source_roots(&defaults)
                .expect("no option is admissible"),
            defaults
        );
    }

    /// AN UNREADABLE ROOT REFUSES AT ADMISSION. A root that is absent, or is a file, or cannot be listed
    /// selects no claims, and the batch would then report the true sentence "the pattern selected no
    /// discovered claim" about a subject it never read -- which is how a typo becomes a passing run.
    #[test]
    fn an_unreadable_source_root_refuses_with_its_reason() {
        let missing = TestInvocationOptions {
            source_roots: vec!["/tmp/keen-fox-230-no-such-root".to_string()],
            ..request(&["//test/claim/x:y"])
        };
        let reason = missing
            .admitted_source_roots(&cli_run::witness_layer_roots())
            .expect_err("an absent root is not an empty corpus");
        assert!(
            reason.contains("--source-root") && reason.contains("no such path"),
            "{reason}"
        );

        let file = std::env::temp_dir().join("keen-fox-230-not-a-root");
        std::fs::write(&file, "not a directory").expect("a file to name as a root");
        let not_a_dir = TestInvocationOptions {
            source_roots: vec![file.to_string_lossy().into_owned()],
            ..request(&["//test/claim/x:y"])
        };
        let reason = not_a_dir
            .admitted_source_roots(&cli_run::witness_layer_roots())
            .expect_err("a file is not a root");
        assert!(reason.contains("not a directory"), "{reason}");
    }

    /// A ROOT WITH NO VALUE IS NOT AN EMPTY CORPUS: it refuses, because a walk of "" is a walk of nothing,
    /// and a batch that selected no claims from it would read like an empty selection.
    #[test]
    fn a_source_root_without_a_value_refuses() {
        let request = TestInvocationOptions {
            source_roots: vec!["  ".to_string()],
            ..request(&["//test/claim/x:y"])
        };
        let reason = request
            .admitted_source_roots(&cli_run::witness_layer_roots())
            .expect_err("a root needs a value");
        assert!(reason.contains("--source-root"), "{reason}");
    }

    /// AN OPTION ON A ROUTE THAT CANNOT RECEIVE IT REFUSES, PER ROUTE. The native route builds under the
    /// native compiler's authority and the registry runs one bound producer: neither evaluates a claim, so
    /// there is no evaluation for a mode or a corpus to apply to. Dropping the option silently would let a
    /// caller read a hermetic run as a wet one.
    #[test]
    fn a_claim_route_option_on_another_route_refuses() {
        let native_operand = render_target_pattern(&universes().0);
        let cases: Vec<(&str, &str)> = vec![
            ("native", native_operand.as_str()),
            ("registry", "//gunbc/instruments/registry-absent-subject:x"),
        ];
        for (route, operand) in cases {
            let classes = admitted(&[operand]);
            let request = TestInvocationOptions {
                wet: true,
                ..request(&[operand])
            };
            let refused = claim_route_option_refusal(&classes, &request).unwrap_or_else(|| {
                panic!("{route} batch must refuse --wet; it cannot be honoured there")
            });
            assert_eq!(refused.termination, Termination::Refused);
            assert!(refused.message.contains("--wet"), "{}", refused.message);
            assert!(
                refused.message.contains("claim-route option"),
                "{}",
                refused.message
            );
        }
    }

    /// ONE INVOCATION RUNS ONE ROUTE, and the refusal counts what was mixed so the remedy is visible: a
    /// mixed batch would have two result rules, and an invocation whose exit status came from both would not
    /// mean anything.
    #[test]
    fn a_mixed_batch_refuses_naming_the_counts() {
        let native_operand = render_target_pattern(&universes().0);
        let classes = admitted(&[native_operand.as_str(), "//test/claim/x:y"]);
        assert_eq!(classes.native.len(), 1);
        assert_eq!(classes.claim.len(), 1);
        let refused = mixed_batch_refusal_if_mixed(&classes).expect("a mixed batch refuses");
        assert_eq!(refused.termination, Termination::Refused);
        assert!(
            refused.message.contains("1 native") && refused.message.contains("1 claim"),
            "{}",
            refused.message
        );
    }

    /// A NATIVE + REGISTRY BATCH IS ANSWERED BY ITS ROUTE, NOT BY A COUNT. The route
    /// `gunbc.target_invocation.test_selection_batch_route` calls a batch with a native operand and
    /// a registry operand `MixedBatch` -- there is no arm for that pair -- so the host's mixed
    /// refusal must answer it, naming all three counts. Before this witness the host keyed the
    /// refusal on claim-count presence alone, so this batch fell through the match and the registry
    /// operand was silently discarded while the native operand ran; the row
    /// `recurring_failure_mode a_native_and_registry_batch_is_answered_by_one_operand`
    /// (gunb-ai/gunbc#18374) records the class, and the differential below in
    /// `mod admission_differential` pins the host verdict to the .dag's on every combination.
    #[test]
    fn a_native_and_registry_batch_refuses_naming_the_counts() {
        let native_operand = render_target_pattern(&universes().0);
        let registry_operand = "//gunbc/instruments:v2-native-cli";
        let classes = admitted(&[native_operand.as_str(), registry_operand]);
        assert_eq!(classes.native.len(), 1);
        assert_eq!(classes.exact.len(), 1);
        assert_eq!(classes.claim.len(), 0);
        let refused = mixed_batch_refusal_if_mixed(&classes)
            .expect("native + registry is mixed on the .dag route and must refuse");
        assert_eq!(refused.termination, Termination::Refused);
        assert!(
            refused.message.contains("1 native")
                && refused.message.contains("1 registry")
                && refused.message.contains("0 claim"),
            "{}",
            refused.message
        );
    }

    /// NATIVE + AN UNBOUND EXACT LABEL REFUSES EARLY, WITH THE COUNTS MARKED HYPOTHETICAL
    /// (round-1 review, P2-1): the unbound label names no instrument and its module is never
    /// resolved -- the probe is precisely what this arm declines to run -- yet the promoted
    /// reading, whose message is the one under which the request could ever run, counts it as a
    /// claim. The refusal must stay (both readings refuse: pre-promotion 1 native and 1 registry,
    /// promoted 1 native and 1 claim) but it must not report an unobserved claim as fact. The
    /// control goes red if the early refusal is dropped (the `expect`), if the promotion loses the
    /// claim count (the promoted counts), or if the qualification disappears.
    #[test]
    fn a_native_and_unbound_exact_batch_refuses_with_hypothetical_counts() {
        let native_operand = render_target_pattern(&universes().0);
        let unbound_operand = "//test/manual/qc_batch_route_unbound:ghost";
        let options = request(&[native_operand.as_str(), unbound_operand]);
        let classes = admitted(&[native_operand.as_str(), unbound_operand]);
        assert_eq!(classes.native.len(), 1);
        assert_eq!(classes.exact.len(), 1);
        assert_eq!(classes.claim.len(), 0);
        assert!(
            !instrument_registry_binds(&classes.exact[0]),
            "the control's exact label must be unbound, or this arm is not reached"
        );
        let refused = unanimous_promotion_refusal(&classes, &options).expect(
            "native + an unbound exact label refuses under every reading and must refuse early",
        );
        assert_eq!(refused.termination, Termination::Refused);
        assert!(
            refused
                .message
                .contains("1 native, 1 claim and 0 registry operand(s)"),
            "the message must be the promoted reading's, naming its counts: {}",
            refused.message
        );
        assert!(
            refused.message.contains("hypothetical") && refused.message.contains(unbound_operand),
            "the message must mark the promoted counts hypothetical and name the unbound label: {}",
            refused.message
        );
    }

    /// EVERY SINGLE-KIND BATCH STAYS SINGLE-ROUTE: exactly one class populated, or none, must be
    /// that class's route (or `NoOperandsSelected`), so the mixed refusal fires ONLY where the .dag
    /// says MixedBatch. Two-native is the load-bearing row: it is NOT mixed, which is why the
    /// existing single-operand refusal still owns it (and names "2"). Together with the witness
    /// above this is the positive-control pair the manager ruled in.
    #[test]
    fn the_route_verdicts_for_every_single_kind_batch() {
        let native_operand = render_target_pattern(&universes().0);
        let registry_operand = "//gunbc/instruments:v2-native-cli";
        let cases: &[(&[&str], &str)] = &[
            (&[], "NoOperandsSelected"),
            (&["//test/claim/x:y"], "ClaimBatch"),
            (&[native_operand.as_str()], "NativeBatch"),
            (&["//v2/alpha:one", "//v2/beta:two"], "NativeBatch"),
            (&[registry_operand], "InstrumentRegistryBatch"),
            (&["//test/claim/x:y", registry_operand], "MixedBatch"),
            (&[native_operand.as_str(), "//test/claim/x:y"], "MixedBatch"),
        ];
        for (argv, want) in cases {
            let classes = admitted(argv);
            let got = test_selection_batch_route_host(
                classes.native.len(),
                classes.claim.len(),
                classes.exact.len(),
            );
            let name = match got {
                TestBatchRouteHost::NoOperandsSelected => "NoOperandsSelected",
                TestBatchRouteHost::ClaimBatch => "ClaimBatch",
                TestBatchRouteHost::NativeBatch => "NativeBatch",
                TestBatchRouteHost::InstrumentRegistryBatch { exact: _ } => {
                    "InstrumentRegistryBatch"
                }
                TestBatchRouteHost::MixedBatch { .. } => "MixedBatch",
            };
            assert_eq!(&name, want, "argv {argv:?}");
        }
    }

    /// AN OVERLAP SELECTS ONCE, at the fold: the same operand text twice is one selection, so a caller that
    /// builds an argv by concatenation cannot run a claim twice and read two outcomes for one identity. Two
    /// DISTINCT exact labels plus one of them repeated select two -- the dedup is on operand text, so the
    /// second selection is another exact label (a package-wide `:all` is no longer an admissible claim
    /// operand to test with; see `a_package_wide_all_refuses_on_the_claim_route`).
    #[test]
    fn a_repeated_operand_selects_once() {
        let classes = admitted(&[
            "//test/claim/x:y",
            "//test/claim/x:y",
            "//test/claim/two:fn",
        ]);
        assert_eq!(
            classes.selected, 2,
            "the duplicate operand must not select twice"
        );
        assert_eq!(classes.claim.len(), 2);
    }

    #[test]
    fn a_package_wide_all_selects_the_package_on_the_claim_route() {
        for operand in ["//test/claim/x:all", "//test/claim/x:*"] {
            let all = admitted(&[operand]);
            assert_eq!(all.claim.len(), 1, "{operand}");
            assert_eq!(
                all.claim[0],
                TargetPattern::PackageTargets(vec![
                    "test".to_string(),
                    "claim".to_string(),
                    "x".to_string()
                ]),
                "{operand}"
            );
        }
        let subtree = admitted(&["//test/claim/x/..."]);
        assert_eq!(subtree.claim.len(), 1);
    }

    #[test]
    fn an_empty_single_label_selection_names_the_module_form() {
        let bare = parse_target_pattern("//test/claim/a/b").expect("a bare label parses");
        let note = claim_route_empty_selection_note(&[bare]);
        assert!(note.contains("selected no discovered claim"), "{note}");
        assert!(note.contains("`//test/claim/a/b:all`"), "{note}");
        let subtree = parse_target_pattern("//test/claim/a/b/...").expect("a subtree parses");
        let plain = claim_route_empty_selection_note(&[subtree]);
        assert_eq!(plain, " — the pattern selected no discovered claim");
    }

    /// A SET FORM OUTSIDE EVERY UNIVERSE REFUSES RATHER THAN WIDENING: `//not/a/universe/...` names no
    /// population the route can enumerate, and running it as a subtree of the whole corpus is exactly the
    /// widening the plan refuses.
    #[test]
    fn a_set_form_outside_every_universe_refuses() {
        let refused = refused(&["//not/a/universe/..."]);
        assert_eq!(refused.termination, Termination::Refused);
    }

    /// `:all-targets` IS NOT THIS GRAMMAR'S ALL, and the refusal carries the pattern authority's own cause
    /// rather than a batch-shaped paraphrase of it: the remedy for `:all-targets` is `:all`, not the remedy
    /// for a relative label.
    #[test]
    fn all_targets_refuses_with_the_pattern_authoritys_cause() {
        let refused = refused(&["//test/claim/x:all-targets"]);
        assert!(
            refused.message.contains("all") && refused.message.contains("//test/claim/x:all"),
            "{}",
            refused.message
        );
    }

    /// THE EMPTY BATCH: an invocation must name something. `selected == 0` is what the refusal keys on, so
    /// a batch whose operands were all duplicates of one another still selects its one claim.
    #[test]
    fn an_empty_batch_selects_nothing_and_a_duplicated_batch_does_not() {
        assert!(admitted(&[]).selected_is_empty());
        assert!(!admitted(&["//test/claim/x:y", "//test/claim/x:y"]).selected_is_empty());
    }

    /// [HELD, MISSING] AND [HELD, HELD] THROUGH THE VERB, ON ONE READABLE MODULE. The missing label's module
    /// resolves and is discovered; only the claim it names does not exist, so the route discovers exactly one
    /// member. Before the fold located unmatched operands this batch exited 0 as a one-member success. The
    /// overlap half is the control that the repair did not cost the shared-member rule: one operand repeated
    /// selects, runs and reports its claim once.
    #[test]
    fn a_held_claim_cannot_hide_an_operand_that_selected_nothing() {
        std::env::set_current_dir(cli_run::workspace_root()).expect("enter workspace");
        let scratch = scratch_claim_root(
            "unmatched_operand",
            &[(
                "zz_unmatched.dag",
                "module test.claim.zz_unmatched_scratch\n\ntest fn zz_held() -> Bool {\n  true\n}\n",
            )],
        );
        let mut roots = vec![scratch];
        roots.extend(cli_run::witness_layer_roots());
        let held = "//test/claim/zz_unmatched_scratch:zz_held";
        let missing = "//test/claim/zz_unmatched_scratch:zz_no_such_claim";

        let mut both = request(&[held, missing]);
        both.source_roots = roots.clone();
        let out = test_verb(&both);
        assert_eq!(
            out.termination,
            Termination::SubjectUnreached,
            "{}",
            out.message
        );
        assert!(
            out.message.contains("1 claim(s): 1 held")
                && out
                    .message
                    .contains("1 operand(s) selected no discovered claim")
                && out.message.contains(missing),
            "{}",
            out.message
        );

        let mut twice = request(&[held, held]);
        twice.source_roots = roots;
        let out = test_verb(&twice);
        assert_eq!(
            out.termination,
            Termination::ObservationHeld,
            "{}",
            out.message
        );
        assert!(
            out.message.contains("1 claim(s): 1 held"),
            "{}",
            out.message
        );
        assert!(
            !out.message.contains("selected no discovered claim"),
            "{}",
            out.message
        );
    }

    /// THE BATCH AT THE ROUTE, ON A SCRATCH CORPUS: three claims under one subtree plus one exact label
    /// INSIDE that subtree, named together in one batch, produce one result per claim with the FULL LABEL as
    /// its key, and no claim twice. Selection is driven by the discovered corpus -- claims are enumerated
    /// from the walk and matched against every pattern -- so an overlap cannot enroll a claim twice. The
    /// label key is dated provenance from before the cutover: the deleted `claim_batch` printed the bare
    /// function name on its verdict line, so two entries declaring one function name printed
    /// indistinguishable lines there; the route keys with the full label.
    ///
    /// The subtree operand is scoped to `test/claim/zz_batch_scratch/...`, a package only this scratch
    /// corpus has, so the batch stays three claims rather than every claim in the corpus: a control that
    /// asked for the whole universe would be a floor run wearing a test name.
    #[test]
    fn one_process_runs_the_named_claims_once_each_and_keys_them_by_label() {
        std::env::set_current_dir(cli_run::workspace_root()).expect("enter workspace");
        let scratch = scratch_claim_root(
            "batch",
            &[
                (
                    "zz_scratch_a.dag",
                    "module test.claim.zz_batch_scratch.a\n\ntest fn zz_a1() -> Bool {\n  true\n}\n\ntest fn zz_a2() -> Bool {\n  true\n}\n",
                ),
                (
                    "zz_scratch_b.dag",
                    "module test.claim.zz_batch_scratch.b\n\ntest fn zz_b1() -> Bool {\n  true\n}\n",
                ),
            ],
        );
        let mut roots = vec![scratch];
        roots.extend(cli_run::witness_layer_roots());
        let (native_universe, claim_universe) = universes();
        let operands = vec![
            "//test/claim/zz_batch_scratch/a:zz_a1".to_string(),
            "//test/claim/zz_batch_scratch/...".to_string(),
        ];
        let classes = match classify_test_operands(&operands, &native_universe, &claim_universe) {
            Ok(classes) => classes,
            Err(refused) => panic!(
                "an exact label and a subtree over it are one batch: {}",
                refused.message
            ),
        };
        assert_eq!(classes.claim.len(), 2, "both operands are claim patterns");
        let patterns = classes.claim.clone();
        let (module_selected, claim_selected) = claim_selectors(&patterns);
        let members = match cli_run::run_claim_route(
            &roots,
            &claim_selection_scopes(&patterns),
            &module_selected,
            &claim_selected,
            crate::v1_interpreter::ExecutionMode::Hermetic,
            None,
            None,
        ) {
            Ok(members) => members,
            Err(cause) => panic!("the scratch corpus must resolve, not refuse: {cause}"),
        };
        let fold = claim_route_fold(&patterns, &members, &[]);
        assert!(
            fold.duplicate.is_none(),
            "one identity carried more than one outcome"
        );
        let mut labels: Vec<String> = members
            .iter()
            .map(|member| {
                render_label(&Label {
                    package_segments: member.module_path.split('.').map(str::to_string).collect(),
                    target: member.function.clone(),
                })
            })
            .collect();
        labels.sort();
        assert_eq!(
            labels,
            vec![
                "//test/claim/zz_batch_scratch/a:zz_a1".to_string(),
                "//test/claim/zz_batch_scratch/a:zz_a2".to_string(),
                "//test/claim/zz_batch_scratch/b:zz_b1".to_string(),
            ],
            "the batch must run exactly the claims its operands denote, each once, keyed by full label"
        );
        assert!(
            fold.lines
                .iter()
                .any(|line| line.starts_with("//test/claim/zz_batch_scratch/a:zz_a1 HELD")),
            "the line is keyed on the full label: {:?}",
            fold.lines
        );
    }

    /// THE FLAG PROMISES THAT NO SERVICE CALL IS MADE; THOSE TWO MODES ASK FOR REAL ONES.
    /// `--dry-run --wet` and `--dry-run --record` are refused typed by the same admission that refuses
    /// two mode flags, and before any producer is selected: a mocked wet claim observes nothing, and a
    /// mocked record has nothing to write. The plain `--wet` / `--record` admissions are untouched,
    /// which is what `each_mode_flag_grants_the_mode_it_names` reads.
    #[test]
    fn a_mocked_request_that_asks_for_real_effects_refuses() {
        let wet = TestInvocationOptions {
            wet: true,
            dry_run: true,
            ..request(&["//test/claim/x:y"])
        };
        let reason = wet
            .admitted_execution_mode()
            .expect_err("--wet beside --dry-run is no observation");
        assert!(
            reason.contains("--dry-run") && reason.contains("--wet"),
            "{reason}"
        );

        let record = TestInvocationOptions {
            record: true,
            dry_run: true,
            ..request(&["//test/claim/x:y"])
        };
        let reason = record
            .admitted_execution_mode()
            .expect_err("--record beside --dry-run is no observation");
        assert!(
            reason.contains("--dry-run") && reason.contains("--record"),
            "{reason}"
        );
    }

    /// HONOURED WHERE IT CAN BE: on the claim route with no mode spelled, `--dry-run` is no mode of its
    /// own -- it reaches `execution_mode_for` and comes back Hermetic, the same answer the claim
    /// default gives, which is why no existing `gunbc test <label>` changes. `--hermetic --dry-run`
    /// agrees with itself.
    #[test]
    fn a_mocked_hermetic_claim_batch_is_admitted_as_hermetic() {
        let unspelled = TestInvocationOptions {
            dry_run: true,
            ..request(&["//test/claim/x:y"])
        };
        assert_eq!(
            cli_run::execution_mode_for(
                unspelled
                    .admitted_execution_mode()
                    .expect("--dry-run is admissible on the claim route"),
                true,
                unspelled.dry_run,
            ),
            crate::v1_interpreter::ExecutionMode::Hermetic
        );

        let spelled = TestInvocationOptions {
            hermetic: true,
            dry_run: true,
            ..request(&["//test/claim/x:y"])
        };
        assert_eq!(
            cli_run::execution_mode_for(
                spelled
                    .admitted_execution_mode()
                    .expect("--hermetic beside --dry-run is admissible"),
                true,
                spelled.dry_run,
            ),
            crate::v1_interpreter::ExecutionMode::Hermetic
        );
    }

    /// AND REFUSED ON THE ROUTES THAT CANNOT RECEIVE IT AT ALL: a native batch builds under the native
    /// compiler's own authority and a registry operand runs its bound producer; neither evaluates a
    /// claim, so there is no evaluation for the flag to govern and dropping it silently would let a
    /// caller read a run that made real calls as a mocked one.
    #[test]
    fn a_mocked_native_or_registry_batch_refuses_the_flag() {
        let native_operand = render_target_pattern(&universes().0);
        for operand in [
            native_operand.as_str(),
            "//gunbc/instruments/registry-absent-subject:x",
        ] {
            let classes = admitted(&[operand]);
            let request = TestInvocationOptions {
                dry_run: true,
                ..request(&[operand])
            };
            let refused = claim_route_option_refusal(&classes, &request).unwrap_or_else(|| {
                panic!("{operand} batch must refuse --dry-run; nothing on that route can honour it")
            });
            assert!(
                refused.message.contains("--dry-run"),
                "the refusal must name what was typed: {:?}",
                refused.message
            );
        }
    }
}

#[cfg(all(test, unix))]
mod interpreted_serve_lifecycle_tests {
    use super::*;

    /// THE PARENT A CONTROL HAS ACQUIRED, AND ONLY THEN OWNS. The fixture used to `remove_dir_all` a
    /// predictable name and then create it, so anything already sitting at that name -- a pid recycled onto
    /// this path, or simply a directory somebody else made first -- was deleted before this invocation had
    /// any claim on it. That is the ownership defect this head fixed in production, reproduced inside the
    /// thing that tests it. A parent is now taken by an EXCLUSIVE create: a name already held is left
    /// exactly as it was and another is tried, and only a parent whose acquisition this run recorded exists
    /// for it to clean up. Nothing here remembers to ask for the cleanup; the guard is the cleanup.
    struct ControlParent {
        dir: std::path::PathBuf,
    }

    impl ControlParent {
        fn acquire(name: &str) -> Self {
            for attempt in 0u32..16 {
                let parent = std::env::temp_dir().join(format!(
                    "gunbc-interpreted-serve-lifecycle-control-{name}-{}-{attempt}",
                    std::process::id()
                ));
                match std::fs::DirBuilder::new().create(&parent) {
                    // THE NAME IS THIS INVOCATION'S NOW, and only now is it this invocation's to remove.
                    Ok(()) => return Self { dir: parent },
                    Err(cause) if cause.kind() == std::io::ErrorKind::AlreadyExists => continue,
                    Err(cause) => panic!(
                        "the control could not acquire its own parent {}: {cause}",
                        parent.display()
                    ),
                }
            }
            panic!(
                "the control could not acquire a parent under {name}: every candidate name was already held"
            )
        }

        fn path(&self) -> &std::path::Path {
            &self.dir
        }
    }

    impl Drop for ControlParent {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.dir);
        }
    }

    /// A CREATION REFUSAL MUST NOT COST ANYONE THEIR DIRECTORY. The instrument used to hand a collided name
    /// to the same cleanup as a successful create: this invocation never had the tree, and deleted it anyway.
    /// The guard can only be got by an exclusive create that succeeded, so this run asks for a name that is
    /// already taken and checks that the thing inside it survives the refusal.
    #[test]
    fn staging_refuses_a_name_that_exists_and_leaves_the_other_directory_alone() {
        let parent = ControlParent::acquire("unowned");
        let dir = parent.path().join("staged");
        std::fs::create_dir(&dir).expect("the control creates the directory in advance");
        let sentinel = dir.join("a-file-this-run-did-not-write");
        std::fs::write(&sentinel, b"somebody else's staged executable")
            .expect("the control writes its sentinel");

        let taken = InterpretedServeStage::take(dir.clone());
        assert!(
            taken.is_err(),
            "taking a staging directory whose name is already in use must refuse, and it was granted"
        );
        drop(taken);
        assert!(
            sentinel.exists(),
            "a refusal to create the staging directory deleted a directory this invocation never created: {}",
            dir.display()
        );
    }

    /// WHAT A RUN TOOK, A RUN LETS GO. The same guard that refuses an unowned name removes the tree it did
    /// create, so no path out of a run -- held, refused, or returned early -- leaves a staged executable
    /// behind, and no path has to remember to ask.
    #[test]
    fn staging_removes_the_directory_this_invocation_took_when_the_guard_goes() {
        let parent = ControlParent::acquire("owned");
        let dir = parent.path().join("staged");

        let stage = InterpretedServeStage::take(dir.clone()).expect("a free name is taken");
        assert!(dir.is_dir(), "taking the staging directory must create it");
        assert!(
            stage.stage_binary().is_ok(),
            "the guard stages the executable both doors run beside the store"
        );
        assert!(
            dir.join("gunbc").is_file(),
            "the staged executable is there to boot"
        );

        let again = InterpretedServeStage::take(dir.clone());
        assert!(
            again.is_err(),
            "a second invocation must not be handed the same staging tree"
        );

        drop(stage);
        assert!(
            !dir.exists(),
            "the directory this invocation created outlived its guard: {}",
            dir.display()
        );
    }

    /// A STARTED DOOR THAT WAS NEVER FINISHED STILL HAS TO BE CLOSED. The instrument's refusals between the
    /// first boot and the second used to return with the child handle dropped and the door still listening:
    /// the refusal was paid for by an orphan this run started. So the control starts a door, lets go of it
    /// the way an early refusal does -- without `finish` -- and requires the process to be gone.
    ///
    /// THE GATE IS NARROWER THAN THE MODULE'S. Whether a process is still there is read from `/proc/<pid>`,
    /// which is Linux; the module is admitted on any unix, so this one control asks for the platform whose
    /// process observation it actually uses. On a unix without `/proc` the two staging controls still run,
    /// and this one is not silently dropped on the platform it was written for.
    #[cfg(target_os = "linux")]
    #[test]
    fn a_door_dropped_before_it_is_finished_is_killed_and_reaped() {
        let prefix = "[gunbc] interpreted-serve-parity: the door bound on ";
        let suffix = " under the armed contract";
        let script = format!(
            "printf '{prefix}8099 handler=dispatch rev=control budgets=none{suffix}\\n' >&2; sleep 30"
        );
        let door = match interpreted_serve_door_start(
            std::path::Path::new("/bin/sh"),
            &["-c".to_string(), script],
            10_000,
            prefix,
            suffix,
        ) {
            Ok(door) => door,
            Err(cause) => panic!("the control's door did not start: {}", cause.message),
        };
        let pid = door
            .child
            .as_ref()
            .expect("a started door owns its child")
            .id();
        let proc = format!("/proc/{pid}");
        assert!(
            std::path::Path::new(&proc).exists(),
            "the control's door is not running, so it cannot show anything about closing one"
        );

        // THE WAY OUT AN EARLY REFUSAL TAKES: the handle is simply let go, with no `finish` anywhere near it.
        drop(door);

        // A bounded wait, because killing is asynchronous: the process is gone shortly after SIGKILL, and
        // never comes back. No pid is reused inside these milliseconds by anything this test started.
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(5);
        while std::path::Path::new(&proc).exists() && std::time::Instant::now() < deadline {
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        assert!(
            !std::path::Path::new(&proc).exists(),
            "the door this run started outlived the run that let go of it: pid {pid} is still there"
        );
    }
}

#[cfg(test)]
mod admission_differential {
    //! BOTH REALIZATIONS, EVERY COMBINATION, NO EXPECTED VALUES WRITTEN DOWN
    //! (gunb-ai/gunbc#18210 review P1-2, manager ruling (a)/(b)). The .dag
    //! `gunbc.target_invocation.admit_test_execution_mode` is the AUTHORITY; the host's
    //! `admit_test_execution_mode_typed` is a second hand-written realization that must return the
    //! SAME typed outcome -- variant to variant, by name -- for every combination of the input
    //! space (the nine bits below; the store string is carried from its two bits). A divergence
    //! here is a cargo-test red, which makes drift MECHANICALLY PREVENTABLE; it is not a structural
    //! guarantee, because the host arm is still hand-written. SCAFFOLD (one sentence, no rung row
    //! -- nothing is being lowered): the host arm becomes generated, and this differential becomes
    //! the generator's own control, once the seed host's admission path is emitted from the .dag.

    use super::*;
    use crate::v1_interpreter::{self, ExecutionMode, Symbol, Value};
    use std::rc::Rc;

    fn repo_root() -> std::path::PathBuf {
        std::path::Path::new(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("the repo root sits three levels above src/v1/stage0")
            .to_path_buf()
    }

    /// The .dag judgment, executed by the seed interpreter over the real resolved graph -- the
    /// same interpreter `gunbc test` evaluates claims with. One resolve for the whole run.
    struct DagJudge {
        ctx: v1_interpreter::InterpContext,
    }

    impl DagJudge {
        fn open() -> Self {
            let root = repo_root();
            let source_roots = vec![
                root.join("dag").to_string_lossy().to_string(),
                root.join("src/v2").to_string_lossy().to_string(),
            ];
            let entry_file = root
                .join("dag/gunbc/target_invocation.dag")
                .to_string_lossy()
                .to_string();
            let (graph, indices) =
                crate::cli_run::resolve_required_lane_graph(&source_roots, &entry_file)
                    .expect("the authority module resolves in the corpus it lives in");
            Self {
                ctx: crate::cli_run::make_eval_context(&graph, indices, ExecutionMode::Hermetic),
            }
        }

        fn admission(&self, is_claim: bool, bits: &Bits) -> TestExecutionModeAdmissionHost {
            let ctx = &self.ctx;
            let bool_value = |b: bool| Value::Bool(b);
            let flags = Value::Record {
                type_name: ctx.sym("TestModeFlags"),
                fields: Rc::new(vec![
                    (ctx.sym("hermetic"), bool_value(bits.hermetic)),
                    (ctx.sym("wet"), bool_value(bits.wet)),
                    (ctx.sym("record"), bool_value(bits.record)),
                    (ctx.sym("dry_run"), bool_value(bits.dry_run)),
                    (
                        ctx.sym("eval_step_standing"),
                        bool_value(bits.eval_step_standing),
                    ),
                    (ctx.sym("store_spelled"), bool_value(bits.store_spelled)),
                    (ctx.sym("store_nonblank"), bool_value(bits.store_nonblank)),
                    (
                        ctx.sym("source_roots_nonempty"),
                        bool_value(bits.source_roots_nonempty),
                    ),
                    (
                        ctx.sym("fixture_store"),
                        Value::Str(if bits.store_nonblank { "store" } else { "" }.into()),
                    ),
                ]),
            };
            let batch = Value::Variant {
                type_name: ctx.sym("TestBatchRoute"),
                variant_name: ctx.sym(if is_claim {
                    "ClaimBatch"
                } else {
                    "NativeBatch"
                }),
                fields: Rc::new(vec![]),
            };
            let out = v1_interpreter::run_in_context_with_args(
                ctx,
                "gunbc.target_invocation.admit_test_execution_mode",
                &[
                    (Some("batch".to_string()), batch),
                    (Some("flags".to_string()), flags),
                ],
            )
            .expect("the admission judgment executes on total inputs");
            self.decode(&out)
        }

        /// THE ROUTE AUTHORITY, executed: `gunbc.target_invocation.test_selection_batch_route`
        /// (dag/gunbc/target_invocation.dag) on a `TestOperandsSelected` carrying the three counts.
        /// `exact`, `native` and `claim` are lists of distinct placeholder values of those lengths;
        /// `seen` is the fold's text-dedup set, so it carries one distinct string per selected
        /// operand -- the route reads only the three lengths, and the fold's own invariant is that
        /// `seen` is exactly that set. The answer is decoded INTO the host enum by variant name,
        /// through `sym_eq` -- a variant the host mirror cannot name is a panic, the same
        /// refusal-by-divergence discipline as `decode`.
        fn batch_route(&self, native: usize, claim: usize, exact: usize) -> TestBatchRouteHost {
            let ctx = &self.ctx;
            let labels = |n: usize| {
                Value::List(Rc::new(
                    (0..n)
                        .map(|i| Value::Record {
                            type_name: ctx.sym("Label"),
                            fields: Rc::new(vec![(
                                ctx.sym("text"),
                                Value::Str(format!("l{i}").into()),
                            )]),
                        })
                        .collect::<Vec<Value>>()
                        .into(),
                ))
            };
            let patterns = |n: usize| {
                Value::List(Rc::new(
                    (0..n)
                        .map(|i| Value::Record {
                            type_name: ctx.sym("TargetPattern"),
                            fields: Rc::new(vec![(
                                ctx.sym("text"),
                                Value::Str(format!("p{i}").into()),
                            )]),
                        })
                        .collect::<Vec<Value>>()
                        .into(),
                ))
            };
            let selection = Value::Variant {
                type_name: ctx.sym("TestOperandSelection"),
                variant_name: ctx.sym("TestOperandsSelected"),
                fields: Rc::new(vec![
                    (ctx.sym("exact"), labels(exact)),
                    (ctx.sym("native"), patterns(native)),
                    (ctx.sym("claim"), patterns(claim)),
                    (
                        ctx.sym("seen"),
                        Value::List(Rc::new(
                            (0..native + claim + exact)
                                .map(|i| Value::Str(format!("o{i}").into()))
                                .collect::<Vec<Value>>()
                                .into(),
                        )),
                    ),
                ]),
            };
            let out = v1_interpreter::run_in_context_with_args(
                ctx,
                "gunbc.target_invocation.test_selection_batch_route",
                &[(Some("selection".to_string()), selection)],
            )
            .expect("the route executes on total inputs");
            let (variant_name, fields) = match &out {
                Value::Variant {
                    type_name,
                    variant_name,
                    fields,
                } => {
                    assert!(
                        ctx.sym_eq(*type_name, "TestBatchRoute"),
                        "the .dag answered the wrong type"
                    );
                    (variant_name, fields)
                }
                other => panic!("the .dag answered a non-variant route: {other:?}"),
            };
            let count = |name: &str| -> usize {
                fields
                    .iter()
                    .find(|(field, _)| ctx.sym_eq(*field, name))
                    .map(|(_, value)| match value {
                        Value::Int(i) => usize::try_from(*i).expect("a count is not negative"),
                        other => panic!("{name} answered {other:?}"),
                    })
                    .unwrap_or_else(|| panic!("{name} absent from the .dag's MixedBatch answer"))
            };
            if ctx.sym_eq(*variant_name, "NoOperandsSelected") {
                TestBatchRouteHost::NoOperandsSelected
            } else if ctx.sym_eq(*variant_name, "ClaimBatch") {
                TestBatchRouteHost::ClaimBatch
            } else if ctx.sym_eq(*variant_name, "NativeBatch") {
                TestBatchRouteHost::NativeBatch
            } else if ctx.sym_eq(*variant_name, "InstrumentRegistryBatch") {
                TestBatchRouteHost::InstrumentRegistryBatch {
                    exact: count("exact"),
                }
            } else if ctx.sym_eq(*variant_name, "MixedBatch") {
                TestBatchRouteHost::MixedBatch {
                    native: count("native"),
                    claim: count("claim"),
                    exact: count("exact"),
                }
            } else {
                panic!(
                    "the .dag answered a route variant the host mirror cannot name: {:?}",
                    variant_name
                );
            }
        }

        /// Decode the .dag's answer INTO the host's typed enum, comparing variant names through the
        /// interpreter's own Symbol equality (`sym_eq`, never an ad-hoc string compare on symbols).
        /// A variant name the host mirror does not have is refusal-by-panic: that is exactly the
        /// divergence this witness exists to catch.
        fn decode(&self, v: &Value) -> TestExecutionModeAdmissionHost {
            let ctx = &self.ctx;
            let (variant_name, fields) = match v {
                Value::Variant {
                    type_name,
                    variant_name,
                    fields,
                } => {
                    assert!(
                        ctx.sym_eq(*type_name, "TestExecutionModeAdmission"),
                        "the .dag answered the wrong type"
                    );
                    (variant_name, fields)
                }
                other => panic!("the .dag answered a non-variant admission: {other:?}"),
            };
            let field_in = |fields: &[(Symbol, Value)], name: &str| -> Option<Value> {
                let key = ctx.sym(name);
                fields
                    .iter()
                    .find(|(k, _)| *k == key)
                    .map(|(_, v)| v.clone())
            };
            let str_in = |fields: &[(Symbol, Value)], name: &str| -> String {
                let value = field_in(fields, name);
                match value {
                    Some(Value::Str(ref s)) => s.to_string(),
                    Some(other) => panic!("field {name} is not a Str: {other:?}"),
                    None => panic!("field {name} absent"),
                }
            };
            if ctx.sym_eq(*variant_name, "TestExecutionModeGranted") {
                let mode = match field_in(fields, "mode").as_ref() {
                    Some(Value::Variant {
                        type_name,
                        variant_name,
                        ..
                    }) if ctx.sym_eq(*type_name, "ExecutionMode") => {
                        if ctx.sym_eq(*variant_name, "Wet") {
                            ExecutionMode::Wet
                        } else if ctx.sym_eq(*variant_name, "Record") {
                            ExecutionMode::Record
                        } else if ctx.sym_eq(*variant_name, "Hermetic") {
                            ExecutionMode::Hermetic
                        } else {
                            panic!("an ExecutionMode variant the host mirror cannot name")
                        }
                    }
                    other => panic!("granted without an ExecutionMode mode: {other:?}"),
                };
                return TestExecutionModeAdmissionHost::Granted { mode };
            }
            if ctx.sym_eq(*variant_name, "TestExecutionModeGrantedUnspelled") {
                return TestExecutionModeAdmissionHost::GrantedUnspelled;
            }
            if ctx.sym_eq(*variant_name, "TestExecutionModeDenied") {
                let cause_value = field_in(fields, "cause");
                let (cause_sym, cause_fields) = match cause_value.as_ref() {
                    Some(Value::Variant {
                        variant_name,
                        fields,
                        ..
                    }) => (*variant_name, fields),
                    other => panic!("denied without a cause variant: {other:?}"),
                };
                let cause = match ctx.resolve(cause_sym).as_str() {
                    "OptionOnOtherRoute" => {
                        let option = str_in(cause_fields, "option");
                        let named = match option.as_str() {
                            "--hermetic" => "--hermetic",
                            "--wet" => "--wet",
                            "--record" => "--record",
                            "--fixture-store" => "--fixture-store",
                            "--source-root" => "--source-root",
                            "--eval-step-standing" => "--eval-step-standing",
                            "--dry-run" => "--dry-run",
                            other => panic!(
                                "an OptionOnOtherRoute option the host mirror cannot name: {other}"
                            ),
                        };
                        TestExecutionModeRefusalHost::OptionOnOtherRoute { option: named }
                    }
                    "TwoModeFlags" => {
                        let flag = |s: &str| match s {
                            "--hermetic" => "--hermetic",
                            "--wet" => "--wet",
                            "--record" => "--record",
                            other => panic!("a mode flag the host mirror cannot name: {other}"),
                        };
                        TestExecutionModeRefusalHost::TwoModeFlags {
                            first: flag(&str_in(cause_fields, "first")),
                            second: flag(&str_in(cause_fields, "second")),
                        }
                    }
                    "DryRunRequestsWetEffects" => {
                        TestExecutionModeRefusalHost::DryRunRequestsWetEffects
                    }
                    "DryRunRequestsRecordedEffects" => {
                        TestExecutionModeRefusalHost::DryRunRequestsRecordedEffects
                    }
                    "RecordWithoutFixtureStore" => {
                        TestExecutionModeRefusalHost::RecordWithoutFixtureStore
                    }
                    "FixtureStoreWithoutMode" => {
                        TestExecutionModeRefusalHost::FixtureStoreWithoutMode
                    }
                    other => panic!("a refusal cause the host mirror cannot name: {other}"),
                };
                return TestExecutionModeAdmissionHost::Denied { cause };
            }
            panic!(
                "the .dag answered an admission variant the host mirror cannot name: {:?}",
                variant_name
            );
        }
    }

    #[derive(Clone, Copy, Debug)]
    struct Bits {
        hermetic: bool,
        wet: bool,
        record: bool,
        dry_run: bool,
        eval_step_standing: bool,
        store_spelled: bool,
        store_nonblank: bool,
        source_roots_nonempty: bool,
    }

    /// The differential: 2 x 2^8 combinations (the store pair `nonblank without spelled` is not a
    /// spellable request and is skipped), each judged by BOTH realizations and compared as the same
    /// typed Rust value. No expected outcome is written down anywhere in this file; the .dag is the
    /// authority and the host must agree with it everywhere.
    #[test]
    fn the_host_admission_agrees_with_the_dag_authority_on_every_combination() {
        let judge = DagJudge::open();
        let mut checked = 0_usize;
        for is_claim in [true, false] {
            for hermetic in [false, true] {
                for wet in [false, true] {
                    for record in [false, true] {
                        for dry_run in [false, true] {
                            for eval_step_standing in [false, true] {
                                for store_spelled in [false, true] {
                                    for store_nonblank in [false, true] {
                                        for source_roots_nonempty in [false, true] {
                                            if store_nonblank && !store_spelled {
                                                continue; // not spellable: a blank value was never spelled
                                            }
                                            let bits = Bits {
                                                hermetic,
                                                wet,
                                                record,
                                                dry_run,
                                                eval_step_standing,
                                                store_spelled,
                                                store_nonblank,
                                                source_roots_nonempty,
                                            };
                                            let fixture_store = if !store_spelled {
                                                None
                                            } else if store_nonblank {
                                                Some("store".to_string())
                                            } else {
                                                Some("   ".to_string())
                                            };
                                            let options = TestInvocationOptions {
                                                eval_step_standing,
                                                operands: vec![
                                                    "//test/claim/self_control/x:all".to_string()
                                                ],
                                                hermetic,
                                                wet,
                                                record,
                                                fixture_store,
                                                source_roots: if source_roots_nonempty {
                                                    vec!["dag".to_string()]
                                                } else {
                                                    Vec::new()
                                                },
                                                dry_run,
                                            };
                                            let host =
                                                options.admit_test_execution_mode_typed(is_claim);
                                            let authority = judge.admission(is_claim, &bits);
                                            assert_eq!(
                                                authority, host,
                                                "the two realizations diverged for is_claim={is_claim} {bits:?}"
                                            );
                                            checked += 1;
                                        }
                                    }
                                }
                            }
                        }
                    }
                }
            }
        }
        assert_eq!(
            checked, 384,
            "the enumeration must cover the whole spellable space (2 x 2^8, minus the 2^6 combinations where a blank value is spelled on an unspellable empty store)"
        );
    }

    /// THE ROUTE DIFFERENTIAL: all 3 x 3 x 3 combinations of the three operand counts (0, 1, 2 of
    /// each), each judged by BOTH realizations -- the .dag `test_selection_batch_route` executed by
    /// the seed interpreter, and the host mirror `test_selection_batch_route_host` -- and compared as
    /// the same typed value. No expected route is written down; the .dag is the authority, so the
    /// silent-discard class (`a_native_and_registry_batch_is_answered_by_one_operand`,
    /// gunb-ai/gunbc#18374) cannot return on either side without a cargo-test red: the host refusal
    /// consumes THIS verdict, so if the mirror and the .dag ever diverge on which batches are mixed,
    /// this test fails before any invocation can discard an operand.
    #[test]
    fn the_host_route_agrees_with_the_dag_route_on_every_operand_combination() {
        let judge = DagJudge::open();
        let mut checked = 0_usize;
        for native in 0..=2_usize {
            for claim in 0..=2_usize {
                for exact in 0..=2_usize {
                    let host = test_selection_batch_route_host(native, claim, exact);
                    let authority = judge.batch_route(native, claim, exact);
                    assert_eq!(
                        authority, host,
                        "the two route realizations diverged for native={native} claim={claim} exact={exact}"
                    );
                    checked += 1;
                }
            }
        }
        assert_eq!(
            checked, 27,
            "the enumeration must cover every combination of the three counts at {{0,1,2}}"
        );
    }
}
