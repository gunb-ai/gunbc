//! The v2-native ROUTE's host harness (route authority: `v2.workflow.v2_native_route`).
//!
//! HOW IT IS REACHED, both ways, named where each lives: as the stage0 operation
//! `v2-native-route` (`cli_run/stage0_command.rs` `native_route`), which passes no pattern and so
//! adjudicates the whole planned universe; and as `gunbc test <operand>` for an operand inside that
//! universe (`target_invocation_host.rs` `run_native_test_route`), which carries the operand's own
//! pattern. `claim_executor` has no `--v2-native-route` flag and never spawned this harness, so an
//! earlier sentence naming that as the route's entry was false and is corrected rather than softened.
//!
//! IT IS NOT A REQUIRED LANE, and the prefixes below say so. The required-v2-native CI job was
//! deleted by the 2026-09-11 operator ruling (#11003) because its wall did not fit the acceptance
//! path; the route survives as an operator-invoked instrument under the declared drop
//! `gunbc.rung_drop` `v2_native_route_off_the_merge_path`, whose restoration trigger is a required
//! native-route job designed against an operator-agreed contract rather than this one re-added.
//!
//! WHAT THIS ROUTE CLAIMS, AND WHAT IT DOES NOT. It claims NATIVE UNIVERSE DERIVATION, NATIVE
//! EVALUATION, NATIVE RECEIPT CONSTRUCTION AND NATIVE ADMISSION over a SEED-PREPARED COMPILER
//! ARTIFACT. It does NOT claim to be interpreter-free end to end, and must not be described that
//! way while `prepare_emitted_compiler` below calls `compile_entry_emission` in the v1 process
//! (operator design review 2026-09-11, C1). The seed is never the ordinary miss path: the intended
//! ancestry is one genesis (V1SeedEmitter -> NativeGeneration0) and thereafter only
//! V2EmitterNative(N) -> N+1, with a missing native ancestor a typed refusal. Replacing the call
//! below is the native ancestry acquisition lane's subject, not this one's; nothing here forecloses
//! it.
//!
//! THE SEED PREPARES; THE EMITTED COMPILER DECIDES. This harness emits the compiler closure once,
//! builds it with cargo, withdraws the old-route CLI, and spawns the emitted binary — twice: once
//! in `census` mode over the malformed specimen's scratch root, and once in `adjudicate` mode over
//! the real source roots. Everything semantic happens inside that binary: it derives the universe
//! (the marked declarations of the `v2` modules) with the floor's own per-file discovery producer,
//! executes every derived identity plus the authority's named live-verdict controls, mints the `NativeRouteReceipt`, and
//! evaluates `native_route_admission` and `native_route_admission_summary` over it
//! (`v2.workflow.v2_native_route` `native_route_admission`).
//!
//! WHAT THIS MODULE NO LONGER DOES, AND WHY THE DELETION IS THE POINT. It used to bracket the
//! route with the v1 interpreter on both ends: a Wet interpreter context folding
//! `discover_floor_rows_for_source` over ~5300 sources to derive the universe (~4 minutes
//! interpreted), and a second context evaluating the admission authority over a receipt built
//! here as interpreter `Value`s. The lane's whole claim is that the emitted compiler answers, so
//! both brackets are deleted rather than kept as a fallback (gunbc.design_argument::single_authority: a replacement
//! migration cuts at the root; a surviving X is an attractor). If the emitted closure cannot
//! carry the admission the emission refuses by name — there is no interpreted arm to fall back
//! to. The one v1 evaluation left in the route is the PREPARATION above, and it is named rather
//! than counted as absent.
//!
//! WHAT THE OLD-ROUTE CONTROL PROVES HERE, AND WHAT IT DOES NOT. The verdicts are the spawned
//! binary's own stdout, so the execution route is a process boundary, not a call convention.
//! Withdrawing the seed's `gunbc` binary for the spawn window proves no subprocess fallback to
//! the seed CLI occurred; the receipt's route identity (binary path + content hash) is what
//! admission checks. This process now interprets nothing at all during the lane.

use std::path::{Path, PathBuf};
use std::process::Command;
// The restored executable is written with `std::fs::write` (0644) and then made executable; the mode is
// set via `Permissions::from_mode`, which the unix `PermissionsExt` trait provides. The seed compiler is a
// unix program (this module already uses `std::os::unix` elsewhere).
use std::os::unix::fs::PermissionsExt;

/// THE FAULT-EXPERIMENT INPUT, joined to `gunbc.emitted_subject_build_gate`
/// `native_fault_experiment_env_name` / `native_fault_experiment_skip_value` by
/// `test.claim.compiler_gate_emit_build_lane_witness` `the_seed_fault_experiment_input_is_the_dag_rows`.
const FAULT_EXPERIMENT_ENV: &str = "GUNBC_NATIVE_FAULT_EXPERIMENT";
const FAULT_EXPERIMENT_SKIP_VALUE: &str = "skip_pull_request";

/// THE PRODUCT-REUSE INPUT, joined to `gunbc.emitted_subject_build_gate`
/// `native_product_reuse_env_name` / `native_product_reuse_fresh_value` by the same witness.
/// `fresh` (operator ruling 2026-10-09, whose standing for the required job was withdrawn by
/// gunbc.design_ruling::required_check_may_serve_trusted_products_2026_12_01: naming `fresh` still
/// refuses to serve; the required job is no longer required to name it)
/// means the native product store is NOT consulted for serving: the closure is emitted and built
/// here, and a run that binds a store root while asking for `fresh` is REFUSED rather than served
/// -- two inputs that contradict each other are a defect in the invocation, never a quiet miss.
/// Absent or any other value keeps the store's own behaviour (consulted only when a root is bound).
const PRODUCT_REUSE_ENV: &str = "GUNBC_NATIVE_PRODUCT_REUSE";
const PRODUCT_REUSE_FRESH_VALUE: &str = "fresh";

/// The compiler entry whose closure becomes the lane's emitted-native compiler. Its
/// `compiler_pipeline_entry` is `SourceRootEvalDriver`, so the emitted crate's `main.rs` is the
/// whole-source-root Eval driver this lane exists to route through — and, since the admission
/// authority is now inside that closure, the binary judges its own receipt.
const NATIVE_COMPILE_ENTRY: &str = "src/v2/compiler/source_root_eval.dag";

/// THE V2-EXCLUSIVE CLI'S ENTRY, AND WHY IT IS A SECOND CONSTANT RATHER THAN A SECOND ROUTE.
///
/// One emitted crate has one entry point, and the emitter admits exactly one
/// `compiler_pipeline_entry` declaration per closure, so the v2-native CLI cannot be a mode of
/// the module above: it is a DIFFERENT closure with a different declared driver
/// (`std.compiler_entry` `NativeCliDriver`). Everything downstream of the entry -- the emission,
/// the crate write, the cargo invocation, the clean-build verdict -- is the same producer
/// parameterised by it, which is why `prepare_emitted_compiler_for_entry` takes the entry rather
/// than this file growing a second copy of that sequence.
const V2_NATIVE_CLI_ENTRY: &str = "src/v2/cli/compile_cli.dag";

/// The malformed control: deliberately unterminating bytes any honest front-end must refuse at
/// tokenize. THE COMMITTED CARRIER IS NOT A `.dag` FILE — the bytes are not a dag program, and
/// carrying the extension put them in the changed-witness observation's parse path, where the
/// deliberate tokenize failure refused the whole floor lane (run 34471447387). The harness
/// materializes the specimen under the lane's scratch root at the position the storage rule gives
/// the module `gunbc.malformed_specimen` (a census reads the modules a tree's declared namespaces
/// hold, so a file at any other position would never be read), and only that materialized copy ever
/// enters an ingest — the control run's own source root.
const MALFORMED_SPECIMEN_COMMITTED: &str = "fixtures/native_lane_malformed/poison.dag.poisoned";
/// The control run's scratch source root and the materialized specimen's path under it,
/// workspace-relative like every path this harness hands the binary (its working directory is
/// the workspace root). The receipt records the observed refusal path; the admission authority
/// requires it non-empty, and this harness requires it to name the materialized specimen.
const MALFORMED_CONTROL_ROOT: &str = "target/v2-native-lane/malformed-control-root/dag";
const MALFORMED_MATERIALIZED_PATH: &str =
    "target/v2-native-lane/malformed-control-root/dag/gunbc/malformed_specimen.dag";
/// The specimen's SOURCE IDENTITY as the driver names it in a refusal: the root-relative key
/// (`<source root label>:<path under the root>`, v2.compiler.source_authority `module_file_key`), not
/// the host path, so a refusal does not depend on where the control root is mounted. The control
/// requires a refusal whose path IS that key, so a refusal naming any other file does not
/// satisfy it.
const MALFORMED_SPECIMEN_KEY: &str = "dag:gunbc/malformed_specimen.dag";

/// THE TWO DOORS' CONTROL INPUTS, AS THE THREE FACTS THEIR ARGV IS BUILT FROM.
///
/// The root is named for its PROPERTY and not for one of its readers, because both walks use it:
/// the CLI door emits this subject, and the eval driver's accepting control censuses it. A
/// `CLI_DOOR_` prefix would have been a fact about which caller was written first.
///
/// The source root is a directory of its own, named for the governed tree it stands for (`dag`),
/// because a root is recognised by the tree directory it ends in and never by what it contains.
/// The door reads only the modules the entry's closure requests, so a sibling file would not be
/// compiled; the directory still holds one file, because the census control enumerates the declared
/// namespaces under it and a second module there would change what that control observes.
/// The subject is the module that directory's one file declares, stored where its name puts it.
///
/// `CLI_DOOR_EMITTED_WITNESS` AND `CLI_DOOR_EMITTED_VALUE` ARE WHAT AN EMISSION MUST CARRY, and the
/// NAME ALONE WAS AN OVER-CLAIM. On 2026-09-23 this arm was flipped to admit exit 0 plus the
/// declaration's name, and the door's text was a record rendering with the member printed as its
/// type -- `native_cli_door_probe_value: ( {  }) -> (i32) -> i32` -- the value `606060` absent and
/// the text not Rust (gunbc.recurring_failure_mode closure_emit_renders_an_arrow_without_its_body).
/// So an exit 0 now has to carry the declaration's NAME and its VALUE in text a Rust compiler
/// ACCEPTS; anything less is that class returning, not an emission.
const WELL_FORMED_CONTROL_ROOT: &str = "fixtures/native_cli_door/dag";
const NATIVE_INGEST_COPIED_SINGLE_ROOT: &str = "fixtures/native_ingest_copied_single_root";
const LAYOUT_CHECK_MISPLACED_ROOT: &str = "fixtures/layout_check_misplaced/dag";
const NATIVE_INGEST_TWO_ROOTS_DAG: &str = "fixtures/native_ingest_two_roots/dag";
const NATIVE_INGEST_TWO_ROOTS_V2: &str = "fixtures/native_ingest_two_roots/src/v2";
const CLI_DOOR_ENTRY_MODULE: &str = "gunbc.native_cli_door_probe";
/// THE ACQUISITION-PROJECTION CONTROLS' SUBJECT: one committed tree, `dag`-rooted, holding two entries and
/// the module `product.y` that one of them spells as a field projection and the other names for real. The
/// two scratch trees the walk derives from it differ from it in that module alone.
const NATIVE_PROJECTION_ROOT: &str = "fixtures/native_acquisition_projection/dag";
const NATIVE_PROJECTION_SAME_NAMED_FILE: &str = "product/y.dag";
const NATIVE_PROJECTION_PROJECTED_ENTRY: &str = "test.fixture.native_projection_projected";
/// The module the projection entry spells as a field access and the qualified entry names for real: the
/// closure the door reports holds it for one entry and must not hold it for the other.
const NATIVE_PROJECTION_SAME_NAMED_MODULE: &str = "product.y";
const NATIVE_PROJECTION_QUALIFIED_ENTRY: &str = "test.fixture.native_projection_qualified";
/// The declaration the same-named module emits, present in the carrier's arm for that module when it is read.
const NATIVE_PROJECTION_SAME_NAMED_WITNESS: &str = "projection_same_named_value";
const CLI_DOOR_EMITTED_WITNESS: &str = "native_cli_door_probe_value";
const CLI_DOOR_EMITTED_VALUE: &str = "606060";

/// THE REFUSAL THE EMIT PROBE PINNED UNTIL THE RENDERING LANDED, NOW THE REGRESSION IT NAMES
/// (gunbc.design_argument::guarantee_ladder (dissolution on climb)). From gunbc#12207 the door's translate refused the fixture's member body at
/// the type-expression projection (`v2.compiler.translate` `translate_type_expression_arrow_project`)
/// rather than dropping it, and the probe expected that refusal by name. The door now renders the
/// module member by member through the Rust target's declared rows (`v2.compiler.emit_produced`
/// `emit_produced_module`, routed from `v2.compiler.program_partition`), so an exit 0 carrying the
/// name, the value and Rust the compiler accepts is the admitting arm, and a refusal with THIS
/// determining reason is reported as `NativeCliDoorBodyRefusalReturned`.
const CLI_DOOR_EMIT_BODY_REFUSAL: &str = "translate_arrow_body_not_a_type_expression";

/// THE LIMITATION THE EMIT PROBE USED TO PIN, NOW THE REGRESSION IT NAMES.
///
/// SUPERSEDED AS THE PIN 2026-09-23 (gunbc.design_argument::guarantee_ladder (dissolution on climb)): once v2 lowered and grounded a `data`
/// declaration the door got past this refusal (it then stopped at `CLI_DOOR_EMIT_BODY_REFUSAL`, and now emits), so
/// a refusal with THIS determining reason is reported as `NativeCliDoorGroundingLimitationReturned`. What the rest of this paragraph records
/// is why the constant exists and what the refusal looked like while it held.
///
/// The built door COULD NOT EMIT A CLOSURE. Measured on the artifact this preparation produced:
/// over the fixture root it refuses with a chain of `infer_grounding_not_derived` ADVISORIES whose
/// LAST link -- the fatal -- is `translate_rejected_grounding_not_derived`; over
/// the real corpus it answers a LOCATED `parse_g0_tokens_remain` at
/// `dag/extdeps/access/posix_effective_principal_read_op.dag`, whose bytes at that offset are the
/// `service ... { operation ... }` form. Those are COMPILER LIMITATIONS in the emitted front end,
/// not defects in this instrument, and `v2.cli.compile_cli` already records the same shape measured
/// at gunbc#11507 on three different entries.
///
/// SO THE PROBE EXPECTS RED, AND IT IS ENROLLED RATHER THAN DELETED (gunbc.design_argument::guarantee_ladder (dissolution on climb)). A probe
/// that is removed because its subject cannot pass yet leaves nothing to notice when the subject
/// starts passing. This one pins the limitation by its CAUSE, so the day the door can ground a
/// closure the probe stops matching and this instrument REFUSES -- which is the signal to flip it
/// into a permanent regression control asserting the door emits. It is deliberately NOT satisfied
/// by any non-zero exit: a door that refused for some other reason, or crashed, would establish
/// nothing about the limitation this row pins.
/// THIS CONSTANT PINNED THE ADVISORY UNTIL 2026-09-21, AND THE SUBSTRING DECODER HID IT. It read
/// `infer_grounding_not_derived` -- what the chain is FULL of, and never the fatal. The original
/// measurement printed only the chain's HEAD, so the tail was never seen: exactly the error
/// `v2.cli.compile_cli`'s own annotation warns about ("the head is not the cause"), kept invisible
/// by a `contains()` that matched the advisory anywhere in the line. Decoding the LAST link
/// surfaced it on the first real run against the built binary. The corpus already held the answer:
/// `v2.test.claim.translate_underived_refusal` `translate_refused_canonical_grounding` asserts BOTH
/// halves -- the fatal is `translate_rejected_grounding_not_derived`, and it is NOT the advisory.
const CLI_DOOR_EMIT_LIMITATION: &str = "translate_rejected_grounding_not_derived";

/// THE EXACT STATUS A CLI REFUSAL TAKES, AND ANY-NONZERO IS NOT IT.
///
/// `v2.cli.compile_cli` `v2_cli_exit` maps every `CliRunRefused` through `std.process`
/// `exit_failure`, which is `ExitFailure { code: exit_code_general_error }` -- and
/// `extdeps.process.posix_exit` declares that as `1`. So a refusal this harness pins takes exactly
/// 1. Accepting any non-zero admitted `101` (a Rust panic's status) beside plausible stderr, which
/// is a crash wearing a refusal's clothes. The emit arm compares against this; the no-entry
/// control is a parse refusal and compares against `CLI_DOOR_USAGE_REFUSAL_EXIT`.
const CLI_DOOR_REFUSAL_EXIT: i32 = 1;

/// THE STATUS A PARSE REFUSAL TAKES, WHICH IS NOT THE EMIT REFUSAL'S. `v2_cli_exit` maps a
/// `CliUsageRefused` -- a command line that was not usable, decided before any walk -- to
/// `extdeps.process.gnu_bash_exit` `exit_code_misuse`, which is `2`, the same split
/// `v2.compiler.source_root_eval` `native_driver_plan_exit` makes. The no-entry control is such a refusal.
const CLI_DOOR_USAGE_REFUSAL_EXIT: i32 = 2;

/// THE THREE MARKERS OF THE CLI'S REFUSAL RECORD, named so each is required rather than sought.
/// The rendered main prints `REFUSED: <reason>`; for an emit refusal that reason is
/// `v2.cli.compile_cli`'s `the closure did not emit; diagnostic chain: <links> | FATAL AT <locus>`.
const CLI_REFUSAL_PREFIX: &str = "REFUSED: ";

/// THE NO-ENTRY DETAIL'S OTHER TWO PARTS. `v2.cli.compile_cli` `cli_parse_finish` renders
/// `concat("emit needs the module to resolve as its subject -- ", cli_usage)`, so the record is the
/// detail, a ` -- ` boundary, and the module's DECLARED usage line -- not the detail alone.
const CLI_DETAIL_USAGE_BOUNDARY: &str = " -- ";
const CLI_DOOR_DECLARED_USAGE: &str =
    "usage: <binary> emit --entry <module.path> --source-root <dir> [--source-root <dir>]... [--target <target>]";
const CLI_EMIT_REFUSAL_HEAD: &str = "the closure did not emit; diagnostic chain: ";
const CLI_FATAL_AT_MARKER: &str = " | FATAL AT ";

/// The refusal control's expected cause, quoted from `v2.cli.compile_cli` `cli_parse_finish`'s
/// `cli_no_entry` arm. It is the DETAIL and not the reason symbol because the rendered main prints
/// the `ProcessExit` reason string and nothing else, so the detail is the only part of the refusal
/// that crosses the process boundary — the gap `compile_cli`'s own annotation records having been
/// measured on a built binary. Matching the sentence therefore establishes that the arm the door
/// took is the one this control asked for; matching only "REFUSED" would be satisfied by every
/// other refusal the door has.
const CLI_DOOR_REFUSAL_DETAIL: &str = "emit needs the module to resolve as its subject";

/// What one spawn of the built CLI observed. Returned rather than adjudicated so the step that
/// knows which control it was running decides what the observation means — the same split
/// `run_self_host` and `run_v2_native_cli` make against the instrument seam.
struct CliDoorRun {
    status: Option<i32>,
    stdout: String,
    stderr: String,
}

/// The emitted compiler, prepared: where the binary is, what its bytes are, and the identity of
/// the closure it was emitted from.
struct EmittedPreparation {
    binary_path: PathBuf,
    binary_identity: String,
    closure_identity: String,
    parse_compiler_identity: String,
    seed_identity: String,
    build: EmittedBuildObserved,
    /// THE RUN'S OWN PROBE ROOT TRAVELS WITH THE PREPARATION, so the directory the artifact was
    /// emitted into is named by the value that owns it for as long as the preparation is read.
    /// It is private by construction (`emitted_closure_compile_host` `PrivateProbeRoot`): no other
    /// run can create it, so no peer can overwrite the crate, or the executable built into its target dir, between
    /// emission and every spawn.
    _probe_root: super::emitted_closure_compile_host::PrivateProbeRoot,
    /// The workspace the preparation's consumers judge: the one this run built (fresh), or the
    /// producer's workspace this run wrote under the recorded closure identity (served restore);
    /// `None` carries no workspace, and the identity- and calibration-owing operations refuse it.
    emitted_crate_dir: Option<PathBuf>,
    /// THE FRESH/RESTORED DISTINCTION, made explicit (not inferred from `emitted_crate_dir`). A fresh
    /// preparation is a product THIS run emitted and built; it owes no hit-evidence verification and the
    /// usable-hit guard is never run on it. A restored preparation came from the native product cache; the
    /// guard runs on it and nothing else. The required `fresh` route never restores, so it never runs it.
    restored: bool,
    served_from_shared_this_run: bool,
}

/// Whose store a preparation may consult for a restored product.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ServedSource {
    RequiredSharedOnly,
    PerHostProbe,
}

fn consults_perhost_tier(served: ServedSource) -> bool {
    match served {
        ServedSource::RequiredSharedOnly => false,
        ServedSource::PerHostProbe => true,
    }
}

/// The one product-store probe of a preparation: which root to read, whether a restore is asked and
/// where it installs, and the lookup after it.
fn probe_prepared_product(
    served: ServedSource,
    perhost_root: &std::path::Path,
    private_root: &std::path::Path,
    key: &super::native_product_cache::ProductKey,
    lookup: &dyn Fn(
        &std::path::Path,
        &super::native_product_cache::ProductKey,
    ) -> super::native_product_cache::Lookup,
    restore: &mut dyn FnMut(&std::path::Path, &super::native_product_cache::ProductKey) -> bool,
) -> (super::native_product_cache::Lookup, bool) {
    let required = !consults_perhost_tier(served);
    let read_root: &std::path::Path = if required { private_root } else { perhost_root };
    let mut looked = if required {
        super::native_product_cache::Lookup::Miss
    } else {
        lookup(perhost_root, key)
    };
    let mut restore_installed = false;
    if matches!(looked, super::native_product_cache::Lookup::Miss) {
        restore_installed = restore(read_root, key);
        looked = lookup(read_root, key);
    }
    (looked, restore_installed)
}

// THE USABLE-HIT DECISION — THE SINGLE AUTHORITY, HOSTED IN RUST.
//
// The optional native product store lets a verified HIT stand in for the cargo BUILD and the
// discriminating red (gunbc.design_ruling::required_check_may_serve_trusted_products_2026_12_01
// withdrew the fresh rule). A serve is not a bare binary: this run writes the subject's emitted
// inputs into its own private probe root and admits that workspace only under the closure identity
// the manifest records beside the verified binary hash (`serve_workspace_verification`); the
// `parse_compiler_identity` of a served preparation is derived from those served emitted inputs
// through the same single derivation the fresh path uses (`parse_compiler_identity`). An
// admitted serve therefore discharges both required entries' obligations; a serve whose closure
// differs is counted once and falls to the cold path, and a preparation that carries no workspace
// is refused by the identity- and calibration-owing operations.
//
// WHY THIS LIVES IN THE SEED AND NOWHERE ELSE. The seed is the bootstrap compiler; it cannot call a
// v2-emitted function at runtime (chicken-and-egg), and adding an emitted module to the seed closure is
// the two-generation regenerated-seed / behavioral-transport path. So the usable-hit rule is authored
// once, here, in `native_lane_runner.rs`, and the two required entries (`run_v2_native_cli`,
// `run_runtime_calibration`) consume it through exactly ONE surface — `native_hit_consumer_refusal` — and
// nothing else (gunbc.design_argument::single_authority: one decision, one home).
//
// EXECUTION / RUNG, stated plainly. The executed red and green for this decision are Rust `#[test]`s
// (`native_hit_evidence_tests`) that drive `native_hit_consumer_refusal` — the function the guards
// actually call — including a PLANT that flips an evidence bit and shows a usable product turn red, so
// the control is discriminating and no check is vacuous. They run LOCALLY (the seed's cargo suite); the
// required lane does NOT run seed cargo tests (the declared drop
// gunbc.rung_drop::v1_required_lanes_withdrawn), so these are a mitigation-rung control, NOT a gate, and
// are NOT enrolled on any required route.
//
// WHAT THE REQUIRED LANE DOES, byte-unchanged. The required emit/build job passes
// GUNBC_NATIVE_PRODUCT_REUSE=fresh (gunbc.emitted_subject_build_gate native_product_reuse_env_name): no
// store is consulted, the preparation is fresh, so the identity is present and the workspace exists, and
// at both call sites `native_hit_consumer_refusal` returns None — the `if let Some(..)` branch is not
// entered, and the prepare/emit/build path is byte-unchanged. Enabling the optional cache in CI, deriving
// a new identity from the binary, and building the shared provider are all out of scope here; the
// optional hit path this governs is reached only when GUNBC_NATIVE_CACHE_ROOT is bound outside the
// required lane.

/// Which required entry is judging a restored native product. Named rather than a boolean so the two
/// entries' distinct evidence debts cannot be collapsed by a reader, and a new consumer is added by a new
/// arm here rather than a new flag.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NativeProductConsumer {
    /// Publishes the gated parse-compiler identity (the live CLI door + verdict). A restored candidate
    /// carries no identity this run can establish, so it refuses one and requests fresh.
    CliProduct,
    /// Runs the calibration suite against the workspace it built. A restored candidate has no workspace,
    /// so it refuses one and requests fresh.
    SelfHostCalibration,
    /// Runs the emitted program to consume its emitted results (e.g. `run_v2_native_cli_emit`). It owes
    /// only a present, executable binary — which the restore serves verified — so a restored candidate is
    /// usable. Bound to the consuming OPERATION, not the entry.
    NativeProgramRun,
}

/// The consumer's name in a refusal. An ordinary helper function, not an inherent method: the seed-growth
/// host observation (`rust_item_host_observation.dag`) classifies inherent `impl` methods as uncitable
/// declarations, so the words the controls assert are named by citable free functions (P2).
fn native_product_consumer_word(consumer: NativeProductConsumer) -> &'static str {
    match consumer {
        NativeProductConsumer::CliProduct => "cli_product",
        NativeProductConsumer::SelfHostCalibration => "self_host_calibration",
        NativeProductConsumer::NativeProgramRun => "native_program_run",
    }
}

/// The cause word this entry's refusal carries. The CLI entry's refusal is new; the self-host entry keeps
/// the cause word the seam and the runtime-calibration seed-growth receipt already name. An ordinary helper
/// function, not an inherent method (see `native_product_consumer_word`).
fn native_product_consumer_refusal_cause(consumer: NativeProductConsumer) -> &'static str {
    match consumer {
        NativeProductConsumer::CliProduct => "NativeProductHitLacksEvidence",
        NativeProductConsumer::SelfHostCalibration => "RuntimeCalibrationSuiteNotRun",
        NativeProductConsumer::NativeProgramRun => "NativeProductHitLacksExecutable",
    }
}

// THE MISSING-EVIDENCE WORDS. Naming them (rather than inlining at each branch) lets the controls assert
// exactly WHICH gap a refusal must name.
const NATIVE_HIT_MISSING_BINARY: &str = "binary_absent";
const NATIVE_HIT_MISSING_PARSE_IDENTITY: &str =
    "parse_compiler_identity_absent_from_emitted_inputs";
const NATIVE_HIT_MISSING_IDENTITY_UNBOUND: &str = "original_identity_not_bound_to_this_binary";
const NATIVE_HIT_MISSING_CALIBRATION_EVIDENCE: &str = "calibration_evidence_absent";
const NATIVE_HIT_MISSING_NOT_SHARED_SERVED: &str = "product_not_served_from_shared_store_this_run";

// THE LIVE CHECKS THAT ALWAYS REMAIN, per entry. A usable hit stands in for emit + build + the
// discriminating red ONLY; it never stands in for the live gate / calibration a matching product runs
// against the executable.
const NATIVE_HIT_LIVE_CHECK_CLI: &str = "cli_door_live_gate";
const NATIVE_HIT_LIVE_CHECK_SELF_HOST: &str = "runtime_calibration_suite";
const NATIVE_HIT_LIVE_CHECK_PROGRAM: &str = "native_program_spawn";

/// The verified evidence a restored product carries, computed by `native_hit_product_from_preparation` from
/// the manifest-bound field the restore installed — never from supplied booleans. The controls build the SAME
/// `EmittedPreparation` from a real restored binary plus a real manifest-carried identity and drive the very
/// same `native_hit_consumer_refusal`, so a swapped identity is refused on the production path
/// (gunbc.design_argument::witness_one_interface).
#[derive(Debug, Clone, Copy)]
pub struct NativeHitProduct {
    pub binary_present: bool,
    pub parse_compiler_identity_present: bool,
    pub original_identity_bound_to_binary: bool,
    pub served_from_shared_this_run: bool,
}

/// The typed outcome of the usable-hit decision. `missing` carries WHICH evidence was absent, so a reader
/// of a refusal sees the gap the consumer must act on rather than a flattened Bool — the same flattening
/// this file's `SelfHostHeld::door_refusal_reason` annotation warns against.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum NativeHitVerdict {
    UsableNativeHit {
        consumer: NativeProductConsumer,
    },
    FreshProductionRequired {
        consumer: NativeProductConsumer,
        missing: &'static str,
    },
}

/// The one missing-evidence word for a consumer over a product, or `None` when the hit carries everything
/// that consumer verifies. Ordered so the most basic absence names first (no binary, then bytes this run
/// never fetched from the shared store, then no identity, then an identity not bound to this binary): a
/// product with no executable has none of the rest whatever, and naming a finer gap over it would describe
/// a fact that cannot hold anyway.
fn native_hit_missing_evidence(
    consumer: NativeProductConsumer,
    product: &NativeHitProduct,
) -> Option<&'static str> {
    match consumer {
        NativeProductConsumer::CliProduct => {
            if !product.binary_present {
                Some(NATIVE_HIT_MISSING_BINARY)
            } else if !product.served_from_shared_this_run {
                Some(NATIVE_HIT_MISSING_NOT_SHARED_SERVED)
            } else if !product.parse_compiler_identity_present {
                Some(NATIVE_HIT_MISSING_PARSE_IDENTITY)
            } else if !product.original_identity_bound_to_binary {
                Some(NATIVE_HIT_MISSING_IDENTITY_UNBOUND)
            } else {
                None
            }
        }
        NativeProductConsumer::SelfHostCalibration => {
            if !product.binary_present {
                Some(NATIVE_HIT_MISSING_BINARY)
            } else if !product.served_from_shared_this_run {
                Some(NATIVE_HIT_MISSING_NOT_SHARED_SERVED)
            } else if !product.original_identity_bound_to_binary {
                // The self-host entry's calibration evidence is that it RAN the suite against the workspace
                // it built; a restored candidate has no workspace and carries no binary-bound calibration
                // evidence, so there is nothing to admit and the entry requests fresh production. The suite is
                // a fresh-only action, so this arm is the only self-host gap a restored candidate can have.
                Some(NATIVE_HIT_MISSING_CALIBRATION_EVIDENCE)
            } else {
                None
            }
        }
        NativeProductConsumer::NativeProgramRun => {
            // The emit-only / program-running operation owes only a present executable binary — it consumes
            // the emitted results of running the program, and publishes no parse identity. The restore serves
            // the verified, executable bytes, so a restored candidate satisfies it; the only gap is no binary.
            if !product.binary_present {
                Some(NATIVE_HIT_MISSING_BINARY)
            } else {
                None
            }
        }
    }
}

/// The decision as a value. The guard below and the controls both read this one definition.
fn native_hit_verdict(
    consumer: NativeProductConsumer,
    product: &NativeHitProduct,
) -> NativeHitVerdict {
    match native_hit_missing_evidence(consumer, product) {
        None => NativeHitVerdict::UsableNativeHit { consumer },
        Some(missing) => NativeHitVerdict::FreshProductionRequired { consumer, missing },
    }
}

/// The live check that always remains for an entry, named so the rule "a hit may replace production but
/// never the live observation for a matching product" has one home.
fn native_hit_live_check_remains(consumer: NativeProductConsumer) -> &'static str {
    match consumer {
        NativeProductConsumer::CliProduct => NATIVE_HIT_LIVE_CHECK_CLI,
        NativeProductConsumer::SelfHostCalibration => NATIVE_HIT_LIVE_CHECK_SELF_HOST,
        NativeProductConsumer::NativeProgramRun => NATIVE_HIT_LIVE_CHECK_PROGRAM,
    }
}

/// THE EXACT COLD FALLBACK a consumer issues when its hit lacks evidence, in one place so both entries
/// refuse the affected hit with the same shape: the entry's cause word, the missing word, the live check a
/// matching product always runs, and the ACTUAL cold fallback — the typed `FreshProductionRequired` is
/// carried to the consumer, which does not use the restored hit and instead requires this run to produce
/// the product fresh.
///
/// WHY NOT "set {PRODUCT_REUSE_ENV}={PRODUCT_REUSE_FRESH_VALUE}". A guard refusal is reached ONLY over a
/// restored product, which exists only when `GUNBC_NATIVE_CACHE_ROOT` binds a store; advising `fresh` while
/// a root is bound names a combination the preparation itself refuses (`NativeProductReuseRefused`, above).
/// The real cold fallback the preparation already implements is a store MISS or a refused entry — then the
/// store is not served and THIS run emits and builds the product itself. So the advice is to fall to that
/// path: unbind the native product store (or let the entry MISS) so the product is produced fresh.
fn native_hit_fresh_production_refusal(consumer: NativeProductConsumer, missing: &str) -> String {
    format!(
        "V2-NATIVE REFUSAL cause={} consumer={} missing={} — a restored native product carries the \
         executable but not the verified evidence {} owes; {} always runs against the executable for a \
         matching product, so this entry requires a fresh product. The run does not use the restored hit; \
         fall to the cold path the preparation already implements — a store MISS or refused entry, reached \
         by unbinding GUNBC_NATIVE_CACHE_ROOT — where THIS run emits and builds {PRODUCT_REUSE_FRESH_VALUE} \
         itself ({PRODUCT_REUSE_ENV}={PRODUCT_REUSE_FRESH_VALUE} is the cold path only when no store root is \
         bound; with a root bound the preparation refuses that combination) rather than a restored hit",
        native_product_consumer_refusal_cause(consumer),
        native_product_consumer_word(consumer),
        missing,
        native_product_consumer_word(consumer),
        native_hit_live_check_remains(consumer),
    )
}

/// THE SINGLE PRODUCTION SURFACE. Both required entries call THIS and nothing else: given the evidence
/// this run's preparation holds for the named consumer, it returns `Some(cold-fallback refusal)` when the
/// hit lacks evidence that entry owes — directing fresh production — and `None` when the hit is usable and
/// the entry proceeds to its live gate / calibration. The executed red and green drive this function, so
/// the control and production share one code path (gunbc.design_argument::witness_one_interface).
///
/// On the required `fresh` run both entries pass a fully evidenced preparation here and it returns None,
/// so the `if let Some(..)` branch at each call site is not entered.
fn native_hit_consumer_refusal(
    consumer: NativeProductConsumer,
    product: &NativeHitProduct,
) -> Option<String> {
    match native_hit_verdict(consumer, product) {
        NativeHitVerdict::UsableNativeHit { .. } => None,
        NativeHitVerdict::FreshProductionRequired { consumer, missing } => {
            Some(native_hit_fresh_production_refusal(consumer, missing))
        }
    }
}

// WHY AN ADMITTED SERVE DISCHARGES THE IDENTITY/WORKSPACE OBLIGATIONS FOR BOTH REQUIRED OPERATIONS,
// AND WHAT STILL SEPARATES THE CONSUMERS.
//
// (Named again in the seed-growth row `gunbc.native_hit_evidence_seed_growth`.)
//
// A served product is not a bare binary: this run wrote the emitted inputs, `serve_workspace_verification`
// admitted that workspace under the closure identity the manifest records beside the verified binary hash,
// and the parse identity is this run's own derivation from those served inputs. Whether a preparation is
// usable is still decided per CONSUMING OPERATION, not per entry — read off the preparation's evidence:
//
// * CLI PRODUCT (publishes the gated parse-compiler identity). It owes the ORIGINAL PARSE-COMPILER IDENTITY,
//   which `parse_compiler_identity` derives from THIS run's own EMITTED Rust of the parse-compiler
//   modules (+ the runtime crate + rustc). A served preparation carries exactly that: the identity is
//   computed by THIS run from the emitted inputs IT wrote, under the closure identity the manifest records —
//   never a manifest-carried identity to trust (a carried claim has no recomputable value to bind to, since
//   `derive_key` never includes the EMITTED Rust the identity hashes). An admitted serve therefore publishes
//   the gated verdict; a preparation with no derivation is refused.
//
// * SELF-HOST CALIBRATION. Its evidence is that it RAN the calibration suite AGAINST THE WORKSPACE IT BUILT;
//   a served preparation carries the workspace this run wrote under the admitted closure identity
//   (`emitted_crate_dir` is Some), so the suite runs live against it. A preparation with no workspace is
//   refused.
//
// * NATIVE PROGRAM RUN (emit-only). It consumes the emitted results of RUNNING the program and publishes no
//   parse identity, so a verified, executable binary is enough — a restored candidate is usable. This is why
//   the decision is bound to the OPERATION: a restored CLI candidate must not stand in for the CLI product's
//   gated verdict, yet must still serve `run_v2_native_cli_emit`.
//
// CONSEQUENCE FOR THE REQUIRED LANE (byte-unchanged). A FRESH preparation carries this run's own identity and
// workspace, so every operation's decision returns None and the prepare/emit/build path is untouched; the
// required `fresh` route also never restores.

/// The evidence a preparation carries for the named consumer, read from the preparation's REAL state — never
/// from supplied booleans. A fresh preparation carries this run's own parse identity (non-empty) and built
/// workspace (`emitted_crate_dir`), so every operation admits it; an ADMITTED serve carries both as well —
/// the identity derived by this run from the served emitted inputs — and a preparation missing either (a
/// bare binary that reached no serve admission) is refused by the identity-/workspace-owing operations while
/// the emit-only operation admits it. The controls build a REAL `EmittedPreparation` (a real executable on disk in a real private probe root)
/// and drive the very same `native_hit_consumer_refusal` the consumers call, so the verdict is decided on the
/// production path (gunbc.design_argument::witness_one_interface).
fn native_hit_product_from_preparation(
    prepared: &EmittedPreparation,
    consumer: NativeProductConsumer,
) -> NativeHitProduct {
    let binary_present = prepared.binary_path.is_file();
    let served_from_shared_this_run = !prepared.restored || prepared.served_from_shared_this_run;
    match consumer {
        // The CLI-product operation owes the parse-compiler identity. A fresh preparation holds this run's own
        // identity (derived from its emitted inputs, bound to the binary it built); a restored preparation
        // carries an empty identity (the restore publishes none), so it is neither present nor bound.
        NativeProductConsumer::CliProduct => {
            let identity_present = !prepared.parse_compiler_identity.is_empty();
            NativeHitProduct {
                binary_present,
                parse_compiler_identity_present: identity_present,
                original_identity_bound_to_binary: identity_present,
                served_from_shared_this_run,
            }
        }
        // The self-host operation's evidence is the workspace IT BUILT, against which it ran the calibration
        // suite. Only a fresh preparation has that workspace; a restored product has none, so it carries no
        // binary-bound calibration evidence.
        NativeProductConsumer::SelfHostCalibration => NativeHitProduct {
            binary_present,
            parse_compiler_identity_present: true,
            original_identity_bound_to_binary: prepared.emitted_crate_dir.is_some(),
            served_from_shared_this_run,
        },
        NativeProductConsumer::NativeProgramRun => NativeHitProduct {
            binary_present,
            parse_compiler_identity_present: true,
            original_identity_bound_to_binary: true,
            served_from_shared_this_run: prepared.served_from_shared_this_run,
        },
    }
}

/// THE CLI-PRODUCT USABLE-HIT DECISION, called by the ONE operation that publishes the parse identity
/// (`run_v2_native_cli`), BEFORE the live door runs and before `write_parse_verdict_github_outputs`. A
/// `Some(refusal)` means the restored candidate carries no verifiable identity: it is not used, the identity is
/// never published, and the run falls back to fresh production. A fresh preparation carries this run's own
/// identity, so it returns None and the live door runs. The controls drive this exact function over a real
/// `EmittedPreparation` (a real executable on disk in a real private probe root), so the decision a test sees is
/// the decision the publishing consumer makes (gunbc.design_argument::witness_one_interface).
fn cli_product_hit_refusal(prepared: &EmittedPreparation) -> Option<String> {
    // THE GUARD RUNS ONLY ON A RESTORED CANDIDATE. A fresh preparation is a product this run emitted and
    // built; it carries its own real parse identity and is never a substitution, so it owes no hit-evidence
    // verification and must not even be stat'd here (the required `fresh` route is untouched, mirroring the
    // `prepared.restored` gate `run_runtime_calibration` already has).
    if !prepared.restored {
        return None;
    }
    let product = native_hit_product_from_preparation(prepared, NativeProductConsumer::CliProduct);
    native_hit_consumer_refusal(NativeProductConsumer::CliProduct, &product)
}

/// THE EMIT-ONLY / PROGRAM-RUN USABLE-HIT DECISION, called by the operations that RUN the emitted program to
/// consume its emitted results (`run_v2_native_cli_emit`) and publish no parse identity. A restored candidate
/// serves this operation — its decision returns None — while the same preparation the CLI-product operation
/// refuses is admitted here. Bound to the consuming OPERATION, not the entry.
fn native_program_hit_refusal(prepared: &EmittedPreparation) -> Option<String> {
    // THE GUARD RUNS ONLY ON A RESTORED CANDIDATE (see `cli_product_hit_refusal`). A fresh preparation has a
    // binary this run built and is always usable, so it is never stat'd here.
    if !prepared.restored {
        return None;
    }
    let product =
        native_hit_product_from_preparation(prepared, NativeProductConsumer::NativeProgramRun);
    native_hit_consumer_refusal(NativeProductConsumer::NativeProgramRun, &product)
}

/// WRITE A VERIFIED RESTORED EXECUTABLE AND MAKE IT EXECUTABLE. `std::fs::write` creates a 0644 file — the
/// executable bit is lost and a later `Command::spawn` fails with EACCES, which is exactly what broke restored
/// native claim and serve programs. A native product is meant to be run, so the mode is set explicitly here.
/// The restore calls this with the bytes `lookup` verified against the manifest, and the executed controls drive
/// this exact function and then SPAWN the result, so the control and production share the install path
/// (gunbc.design_argument::witness_one_interface).
fn install_restored_executable(verified_bytes: &[u8], binary_path: &Path) -> Result<(), String> {
    if let Some(parent) = binary_path.parent() {
        std::fs::create_dir_all(parent).map_err(|e| {
            format!(
                "V2-NATIVE REFUSAL cause=NativeProductNotRestored — mkdir {}: {e}",
                parent.display()
            )
        })?;
    }
    std::fs::write(binary_path, verified_bytes).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=NativeProductNotRestored — write {}: {e}",
            binary_path.display()
        )
    })?;
    std::fs::set_permissions(binary_path, std::fs::Permissions::from_mode(0o755)).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=NativeProductNotExecutable — chmod {}: {e}",
            binary_path.display()
        )
    })?;
    Ok(())
}

/// ADMIT AND INSTALL ONE VERIFIED SERVE: install first, and count the hit only once the
/// executable is on disk and runnable — an entry whose install failed was never served, so
/// counting it as a hit would credit the store with a product the run could not execute. An
/// install failure is counted exactly once with the installer's own cause, leaving the entry
/// standing for the writer. The production restore and the unit controls share this function
/// (gunbc.design_argument::witness_one_interface).
fn admit_restored_serve(
    root: &Path,
    entry: &str,
    key: &super::native_product_cache::ProductKey,
    manifest: &super::native_product_cache::Manifest,
    verified_bytes: &[u8],
    binary_path: &Path,
) -> Result<(), String> {
    if let Err(cause) = install_restored_executable(verified_bytes, binary_path) {
        super::native_product_cache::record_outcome(
            root,
            entry,
            key,
            "refused",
            Some(&cause),
            None,
        );
        return Err(cause);
    }
    super::native_product_cache::record_outcome(
        root,
        entry,
        key,
        "hit",
        None,
        Some(&manifest.seed_sha256),
    );
    Ok(())
}

/// The emitted compiler's build as the receipt records it — mirror of
/// `v2.workflow.v2_native_route` `NativeRouteEmittedBuild`. Every field is read from the
/// spawn that ran or the toolchain that answered, never composed from what was intended.
struct EmittedBuildObserved {
    cargo_argv: Vec<String>,
    rustflags: String,
    compiler_path: String,
    rustc_identity: String,
    exit_status: i64,
    warning_count: i64,
    warning_headers: Vec<String>,
}

/// WHY A COMPLETED EMITTED BUILD IS NOT CLEAN, as one typed, located sentence -- or `None` when it
/// is. The instrument seam maps a non-clean build to `ObservationDidNotHold` (exit 1), and before
/// this the only thing printed beside that exit was the counters line, so a run whose every step
/// said "success" exited 1 with no stated cause (gunbc.design_argument::fail_closed). The cause names the counter that
/// decided and the warning lines themselves, which are the only evidence of WHAT warned: under
/// `-D warnings` a rustc lint is an error, so a warning beside status 0 is one the denial did not
/// own, and naming it is the whole point of carrying the count.
pub fn emitted_build_not_clean_cause(
    label: &str,
    exit_status: i64,
    warning_count: i64,
    warning_headers: &[String],
) -> Option<String> {
    if exit_status != 0 {
        return Some(format!(
            "{label} REFUSAL cause=EmittedBuildNonZeroStatus exit_status={exit_status}"
        ));
    }
    if warning_count == 0 {
        return None;
    }
    let mut distinct: Vec<(&str, usize)> = Vec::new();
    for header in warning_headers {
        match distinct
            .iter_mut()
            .find(|(line, _)| *line == header.as_str())
        {
            Some((_, n)) => *n += 1,
            None => distinct.push((header.as_str(), 1)),
        }
    }
    let shown: Vec<String> = distinct
        .iter()
        .take(40)
        .map(|(line, n)| format!("  {n}x {line}"))
        .collect();
    Some(format!(
        "{label} REFUSAL cause=EmittedBuildWarnings warning_count={warning_count} \
         distinct_headers={} — the emitted crate built with status 0 under -D warnings and cargo's \
         JSON stream carried these warning-level compiler messages on the emitted crate (first 40 distinct, with multiplicity):\n{}",
        distinct.len(),
        shown.join("\n")
    ))
}

fn sha256_file(path: &Path) -> Result<String, String> {
    use sha2::Digest;
    let bytes = std::fs::read(path).map_err(|e| {
        format!(
            "could not read {} for its content identity: {e}",
            path.display()
        )
    })?;
    Ok(format!("{:x}", sha2::Sha256::digest(&bytes)))
}

/// The emitted closure's identity: one digest over EVERY file the realized workspace holds --
/// module sources, the binary's entry, each crate's manifest and root -- path relative to the
/// workspace root and content, in sorted path order. The population is the realization's own
/// (`EmittedWorkspace::files`), so the identity names what was compiled and does not depend on
/// where the workspace was written.
fn emitted_closure_identity(emitted: &super::EmittedWorkspace) -> Result<String, String> {
    use sha2::Digest;
    let mut paths: Vec<&String> = emitted.files.iter().collect();
    paths.sort();
    let mut hasher = sha2::Sha256::new();
    for relative in paths {
        let path = emitted.root.join(relative);
        let bytes =
            std::fs::read(&path).map_err(|e| format!("could not read {}: {e}", path.display()))?;
        hasher.update(relative.as_bytes());
        hasher.update([0u8]);
        hasher.update((bytes.len() as u64).to_le_bytes());
        hasher.update(&bytes);
    }
    Ok(format!("{:x}", hasher.finalize()))
}

/// A FAILED BUILD KEEPS ITS ROOT. Dropping it deleted the emitted sources the first error names,
/// so the one artefact a reader needs to open `file:line` was gone before the refusal printed
/// (a one-line E0308 in the self-host closure cost three rounds that way). The root is consumed
/// here and retained, and its path is printed beside the first error's typed locus.
fn emitted_build_failed_refusal(
    probe_root: super::emitted_closure_compile_host::PrivateProbeRoot,
    crate_dir: &Path,
    verdict: &super::emitted_closure_compile_host::CargoVerdict,
    invocation: &str,
) -> String {
    let first_error = super::emitted_closure_compile_host::rustc_error_locus_render(
        super::emitted_closure_compile_host::cargo_verdict_first_error(verdict),
    );
    let retained = probe_root.retain();
    format!(
        "V2-NATIVE REFUSAL cause=EmittedCompilerBuildFailed first_error={first_error} \
         retained_probe_root={} crate_dir={} — {} ({invocation})",
        retained.display(),
        crate_dir.display(),
        super::emitted_closure_compile_host::cargo_verdict_summary(verdict),
    )
}

/// PREPARATION IS THE EMIT-COMPILE PHASE'S OWN MACHINERY, REUSED. The same emission entry
/// point, the same crate writer, the same cargo invocation the required emit-compile probes use
/// — a second emit-or-build path beside them would be free to disagree about what "the emitted
/// compiler" is. The seed is used exactly once here, in-process, to emit; the receipt records
/// the seed's identity honestly, and this job claims no native bootstrap.
fn prepare_emitted_compiler(source_roots: &[String]) -> Result<EmittedPreparation, String> {
    prepare_emitted_compiler_with_restore(
        source_roots,
        None,
        super::IndexResidency::SharedProcessPool,
    )
}

fn prepare_emitted_compiler_with_restore(
    source_roots: &[String],
    restore: Option<
        &mut dyn FnMut(&std::path::Path, &super::native_product_cache::ProductKey) -> bool,
    >,
    residency: super::IndexResidency,
) -> Result<EmittedPreparation, String> {
    prepare_emitted_compiler_for_entry_with_restore(
        source_roots,
        NATIVE_COMPILE_ENTRY,
        ServedSource::RequiredSharedOnly,
        restore,
        residency,
    )
    .map_err(String::from)
}

/// WHICH PREPARATION REFUSAL, carried by the producer that knows. The two causes a consumer must tell
/// apart (the seed emit refused the entry; the emitted compiler did not build) are variants set at the
/// refusing site, so no caller reads the message text to classify. Every other refusal is `Other`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PreparationCause {
    EmissionRefused,
    EmittedCompilerBuildFailed,
    Other,
}

#[derive(Debug)]
pub struct PreparationRefusal {
    pub cause: PreparationCause,
    pub message: String,
}

impl From<String> for PreparationRefusal {
    fn from(message: String) -> Self {
        PreparationRefusal {
            cause: PreparationCause::Other,
            message,
        }
    }
}

impl From<PreparationRefusal> for String {
    fn from(refusal: PreparationRefusal) -> String {
        refusal.message
    }
}

impl PreparationRefusal {
    fn emission(phase: &str, cause: &str) -> Self {
        Self {
            cause: PreparationCause::EmissionRefused,
            message: format!("V2-NATIVE REFUSAL cause=EmissionRefused stage={phase} — {cause}"),
        }
    }
}

fn prepare_emitted_compiler_for_entry(
    source_roots: &[String],
    entry: &str,
    served: ServedSource,
) -> Result<EmittedPreparation, PreparationRefusal> {
    prepare_emitted_compiler_for_entry_with_restore(
        source_roots,
        entry,
        served,
        None,
        super::IndexResidency::SharedProcessPool,
    )
}

fn probe_early_entry(
    served: ServedSource,
    store: Option<&std::path::Path>,
    workspace: &std::path::Path,
    build_location: &std::path::Path,
    source_roots: &[String],
    entry: &str,
    probe: &dyn Fn(
        &std::path::Path,
        &std::path::Path,
        &std::path::Path,
        &[String],
        &str,
    ) -> Option<super::native_product_cache::EntryProbe>,
) -> Option<super::native_product_cache::EntryProbe> {
    if consults_perhost_tier(served) {
        store.and_then(|root| probe(root, workspace, build_location, source_roots, entry))
    } else {
        None
    }
}

fn prepare_emitted_compiler_for_entry_with_restore(
    source_roots: &[String],
    entry: &str,
    served: ServedSource,
    mut restore: Option<
        &mut dyn FnMut(&std::path::Path, &super::native_product_cache::ProductKey) -> bool,
    >,
    residency: super::IndexResidency,
) -> Result<EmittedPreparation, PreparationRefusal> {
    let workspace = super::process_workspace_root();
    // A root PRIVATE TO THIS RUN, created under the declared execution environment's base
    // (per-job runner temp in CI, system temp locally): `emitted_closure_compile_host`
    // `PrivateProbeRoot`. No other run can name it, so nothing here needs excluding a peer.
    let probe_root = super::lane_emit_compile_probe_root()
        .map_err(|cause| format!("V2-NATIVE REFUSAL cause=ProbeRootNotCreated — {cause}"))?;
    eprintln!(
        "v2-native-route: private probe root {} for emit+build+fault+restore+spawn",
        probe_root.display()
    );
    // PRODUCT REUSE (`native_product_cache`): the key is derived from the effective inputs before
    // anything is emitted. A verified hit stands in for emit + build + the red that
    // admitted the entry; the caller's door and refusal controls then run against the reused
    // executable exactly as they would against a fresh one.
    //
    // UNLESS THE CALLER ASKED FOR A FRESH PRODUCT (`PRODUCT_REUSE_ENV`): then no store is consulted
    // and nothing is committed, and a bound store root is a contradiction the run refuses.
    let fresh_required =
        std::env::var(PRODUCT_REUSE_ENV).ok().as_deref() == Some(PRODUCT_REUSE_FRESH_VALUE);
    let store = if fresh_required {
        if let Some(root) = super::native_product_cache::store_root() {
            return Err(PreparationRefusal::from(format!(
                "V2-NATIVE REFUSAL cause=NativeProductReuseRefused — {PRODUCT_REUSE_ENV}={PRODUCT_REUSE_FRESH_VALUE} \
                 requires this run to emit and build {entry} itself, yet GUNBC_NATIVE_CACHE_ROOT binds a native \
                 product store at {}; a restored final product may not stand in for the build this run owes, so \
                 unbind the store or withdraw the input",
                root.display()
            )));
        }
        eprintln!(
            "v2-native-route: FRESH PRODUCT REQUIRED — {PRODUCT_REUSE_ENV}={PRODUCT_REUSE_FRESH_VALUE}: the native \
             product store is not consulted and nothing is committed; {entry} is emitted and built by this run"
        );
        None
    } else {
        super::native_product_cache::store_root()
    };
    let request = super::CompileRequest::entry(
        source_roots,
        entry,
        true,
        crate::v1_compiler_artifact::RenderTarget::Rust,
        // BOTH NATIVE ENTRIES (self-host and v2-native-cli) are emitted HERE and realized as their
        // partitioned Cargo workspace through `write_probe_crate` -> `write_emitted_workspace`. That
        // route supersedes the standalone crate root and population manifest by path
        // (v1.compiler.emitted_workspace emitted_file_placement PlacedSuperseded), so the request
        // states WorkspaceFinalFiles and the emitter renders each final file once, where it is
        // consumed (gunbc.recurring_failure_mode a_producer_renders_an_output_its_consumer_discards).
        crate::v1_compiler_artifact::RustEmitOutputForm::WorkspaceFinalFiles,
    );
    // An entry with a complete, still-current read set can try its product
    // before resolving. Missing evidence and all fresh runs use the cold route.
    let build_location = super::emitted_closure_compile_host::probe_crate_dir(&probe_root, entry);
    std::fs::create_dir_all(&build_location).map_err(|e| {
        PreparationRefusal::from(format!(
            "V2-NATIVE REFUSAL cause=BuildLocationUnprepared — {build_location:?}: {e}"
        ))
    })?;
    let early = probe_early_entry(
        served,
        store.as_deref(),
        &workspace,
        &build_location,
        source_roots,
        entry,
        &|root, workspace, build_location, source_roots, entry| {
            super::native_product_cache::probe_entry(
                root,
                workspace,
                build_location,
                source_roots,
                entry,
            )
        },
    );
    let prepare = || {
        let resolve = || super::emission::prepare(&request, residency);
        let (prepared, reads) = if store.is_some()
            && super::native_product_cache::event_may_publish(
                std::env::var("GITHUB_EVENT_NAME").ok().as_deref(),
            ) {
            let (result, reads) = super::demand_acquire::with_read_facts(resolve);
            (result, Some(reads))
        } else {
            (resolve(), None)
        };
        let prepared = prepared
            .map_err(|stopped| PreparationRefusal::emission(stopped.phase, &stopped.cause))?;
        let key = store
            .as_ref()
            .map(|_| {
                super::native_product_cache::derive_key(
                    &prepared.sources,
                    entry,
                    &workspace,
                    &build_location,
                )
                .map_err(|cause| format!("V2-NATIVE REFUSAL cause={cause}"))
            })
            .transpose()?;
        let inputs = match (&store, &key, reads) {
            (Some(root), Some(key), Some(reads)) => {
                super::native_product_cache::capture_entry_inputs(
                    root,
                    &workspace,
                    source_roots,
                    entry,
                    key,
                    &prepared,
                    &reads,
                )
            }
            _ => None,
        };
        // Even a product with no local emission must supply the current workspace.
        // Emit at most once and retain this run for a cold build after any refusal.
        eprintln!("v2-native-route: emitting {entry} (seed, in-process)");
        let run = prepared.emit();
        match &run.disposition {
            super::CompileDisposition::Completed { .. } => {}
            super::CompileDisposition::Refused { phase, cause }
            | super::CompileDisposition::NotExecuted {
                earlier_phase: phase,
                cause,
            } => {
                return Err(PreparationRefusal::emission(phase, cause));
            }
        }
        let inputs =
            inputs.and_then(|i| super::native_product_cache::capture_entry_emission(i, &run));
        Ok::<_, PreparationRefusal>((run, key, inputs))
    };
    let prepared_once = if early.is_none() {
        Some(prepare()?)
    } else {
        None
    };
    let lookup_key = early
        .as_ref()
        .map(|probe| &probe.key)
        .or_else(|| prepared_once.as_ref().and_then(|(_, key, _)| key.as_ref()));
    // A labeled block so an INCOMPATIBLE Hit can fall through to the cold-production path
    // below -- the same route a miss takes -- instead of refusing the preparation.
    'product: {
        if let (Some(root), Some(key)) = (&store, lookup_key) {
            let required = !consults_perhost_tier(served);
            let private_store = probe_root
                .path()
                .join(super::native_product_cache::STORE_DIR);
            let mut restore_miss: Option<&'static str> = None;
            let mut production_restore =
                |r: &std::path::Path, k: &super::native_product_cache::ProductKey| {
                    match super::native_product_cache::restore_from_shared_store(
                        source_roots,
                        r,
                        k,
                        &workspace,
                        if required {
                            Some(probe_root.path())
                        } else {
                            None
                        },
                    ) {
                        super::native_product_cache::RestoreOutcome::Restored => {
                            eprintln!(
                                "v2-native-route: native product SHARED-RESTORED key={}",
                                k.digest
                            );
                            true
                        }
                        super::native_product_cache::RestoreOutcome::Unavailable {
                            cause,
                            detail,
                        } => {
                            eprintln!(
                        "v2-native-route: native product NativeProductRestoreUnavailable cause={cause} key={} — {detail}; counted as a MISS, building cold",
                        k.digest
                    );
                            restore_miss = Some(cause);
                            false
                        }
                    }
                };
            let store_lookup =
                |r: &std::path::Path, k: &super::native_product_cache::ProductKey| {
                    super::native_product_cache::lookup(r, k)
                };
            let (looked, restore_installed) = match &mut restore {
                Some(injected) => probe_prepared_product(
                    served,
                    root,
                    private_store.as_path(),
                    key,
                    &store_lookup,
                    injected,
                ),
                None => probe_prepared_product(
                    served,
                    root,
                    private_store.as_path(),
                    key,
                    &store_lookup,
                    &mut production_restore,
                ),
            };
            // ONE structured record per preparation: the final outcome and, for a miss, the restore cause.
            match &looked {
                // The hit outcome is NOT counted here: compatibility must settle first (the serve
                // path below counts exactly one final outcome for a Hit entry).
                super::native_product_cache::Lookup::Hit { .. } => {}
                super::native_product_cache::Lookup::Miss => {
                    super::native_product_cache::record_outcome(
                        root,
                        entry,
                        key,
                        "miss",
                        restore_miss,
                        None,
                    )
                }
                super::native_product_cache::Lookup::Refused { cause } => {
                    super::native_product_cache::record_outcome(
                        root,
                        entry,
                        key,
                        "refused",
                        Some(cause),
                        None,
                    )
                }
            }
            match looked {
                super::native_product_cache::Lookup::Hit {
                    executable: _,
                    verified_bytes,
                    manifest,
                } => {
                    let binary_path = probe_root.target_dir().join("release").join(
                        super::emitted_closure_compile_host::probe_package_name(entry),
                    );
                    // WRITE THE ALREADY-VERIFIED BYTES AND MAKE THEM EXECUTABLE. `lookup` read and hashed the
                    // store's executable ONCE and returned the bytes proven to hash to `manifest.binary_sha256`;
                    // the restore never re-reads or re-hashes the store, so the bytes this run runs are the
                    // verified bytes (one hash over the whole path, no re-open of the file). The parent directory
                    // and the executable mode are the installer's job — `install_restored_executable` creates the
                    // parent and chmods (the executed controls drive that same function and spawn the result), so
                    // the caller does not duplicate the mkdir.
                    // THE ORACLE COMPILER IS THIS HOST'S, NOT THE PRODUCER'S, and compatibility
                    // SETTLES BEFORE ANY OUTCOME IS RECORDED OR ANY BYTE IS INSTALLED: resolve this
                    // host's compiler and require it to be the toolchain the manifest records. An
                    // incompatible entry is counted exactly once with its key and cause, is NEVER
                    // installed and NEVER deleted -- a same-key rustc mismatch proves reader-side
                    // drift or observation divergence, not an entry no other host can use, and
                    // deleting shared-store entries is the writer's standing, not the reader's
                    // (gunbc.native_product_shared_store) -- and the run falls through to the
                    // cold-production path, the same route a miss takes.
                    let (local_compiler, local_identity) =
                        match super::emitted_closure_compile_host::resolve_local_compiler(
                            &super::process_workspace_root(),
                        ) {
                            Ok(pair) => pair,
                            Err(cause) => {
                                // A host that cannot name its own compiler has proven nothing about
                                // the entry: count once, build cold, leave the entry standing.
                                super::native_product_cache::record_outcome(
                                    root,
                                    entry,
                                    key,
                                    "refused",
                                    Some(&format!(
                                        "cause=NativeProductCompilerUnresolved — {cause}"
                                    )),
                                    None,
                                );
                                break 'product;
                            }
                        };
                    if let Err(cause) = super::native_product_cache::serve_identity_verification(
                        &manifest,
                        &local_compiler,
                        &local_identity,
                    ) {
                        super::native_product_cache::record_outcome(
                            root,
                            entry,
                            key,
                            "refused",
                            Some(&cause),
                            None,
                        );
                        break 'product;
                    }
                    // THE SERVE WRITES THE PRODUCER'S WORKSPACE, AND IT IS ADMITTED ONLY UNDER THE
                    // RECORDED CLOSURE IDENTITY. The workspace this run wrote from its own emission
                    // must hash (relative paths + bytes, `emitted_closure_identity`) to the value the
                    // manifest records beside the verified binary hash. A mismatch means this host's
                    // emitted view diverges from the producer's: count exactly once with the cause,
                    // leave the entry standing (deletion is the writer's standing), and fall to the
                    // cold path -- the consumers never see a foreign workspace.
                    // Use the ordinary writer in both cases. An earlier verified
                    // emission supplies its input files, edges and crate declarations,
                    // never a previously built directory or a carried parse identity.
                    let emitted = if let Some(probe) = &early {
                        let snapshot = &probe.emission;
                        match super::emitted_closure_compile_host::write_probe_crate_files(
                            &snapshot.files,
                            &snapshot.edges,
                            &snapshot.crates,
                            &probe_root,
                            entry,
                        ) {
                            Ok(emitted) => emitted,
                            Err(cause) => {
                                super::native_product_cache::record_outcome(
                                    root,
                                    entry,
                                    key,
                                    "refused",
                                    Some(&cause),
                                    None,
                                );
                                break 'product;
                            }
                        }
                    } else {
                        let (run, _, _) = prepared_once
                            .as_ref()
                            .expect("an ordinary lookup has its emission");
                        super::emitted_closure_compile_host::write_probe_crate(
                            run,
                            &probe_root,
                            entry,
                        )
                        .map_err(|cause| {
                            format!("V2-NATIVE REFUSAL cause=EmittedCrateNotWritten — {cause}")
                        })?
                    };
                    let served_closure =
                        emitted_closure_identity(&emitted).map_err(PreparationRefusal::from)?;
                    if let Err(cause) = super::native_product_cache::serve_workspace_verification(
                        &manifest,
                        &served_closure,
                    ) {
                        super::native_product_cache::record_outcome(
                            root,
                            entry,
                            key,
                            "refused",
                            Some(&cause),
                            None,
                        );
                        break 'product;
                    }
                    let parse_compiler_identity = if entry == V2_NATIVE_CLI_ENTRY {
                        parse_compiler_identity(
                            source_roots,
                            &workspace,
                            &emitted,
                            &manifest.rustc_identity,
                        )
                        .map_err(PreparationRefusal::from)?
                    } else {
                        String::new()
                    };
                    // INSTALL AND COUNT IN THAT ORDER: compatibility settled against this host AND
                    // the workspace admitted under the recorded closure; then the executable lands,
                    // and only then the hit is counted. The producer's recorded seed rides on the
                    // receipt as builder PROVENANCE; the reader is the hit-rate audit reading
                    // `receipt.jsonl`, and the seed never gates admission. An install failure is
                    // counted once with the installer's cause and this run falls to the cold path.
                    // The bytes are exactly those `lookup` verified against `manifest.binary_sha256`;
                    // nothing re-hashes, so the executed binary's content identity is that value.
                    if admit_restored_serve(
                        root,
                        entry,
                        key,
                        &manifest,
                        &verified_bytes,
                        &binary_path,
                    )
                    .is_err()
                    {
                        break 'product;
                    }
                    if let Some(probe) = &early {
                        super::demand_acquire::read_set_replay(&probe.reads);
                        eprintln!("v2-native-route: verified entry before resolution entry={entry} key={}", key.digest);
                    }
                    let seed_identity = std::env::current_exe()
                        .ok()
                        .and_then(|exe| sha256_file(&exe).ok())
                        .unwrap_or_else(|| "unobserved".to_string());
                    let binary_identity = manifest.binary_sha256.clone();
                    // THE SERVE CARRIES REAL EVIDENCE: the workspace this run wrote under the admitted
                    // closure identity, and the parse-compiler identity derived from those served emitted
                    // inputs through the fresh path's single derivation. NO usable-hit decision is made
                    // HERE: the restore serves the verified bytes AND the admitted workspace to EVERY
                    // consumer; the consuming OPERATION decides with `native_hit_consumer_refusal`, which
                    // reads the evidence off the preparation.
                    let restored = EmittedPreparation {
                        binary_path,
                        binary_identity,
                        closure_identity: manifest.closure_identity,
                        parse_compiler_identity,
                        seed_identity,
                        build: EmittedBuildObserved {
                            cargo_argv: manifest.cargo_argv,
                            rustflags: manifest.rustflags,
                            compiler_path: local_compiler,
                            rustc_identity: manifest.rustc_identity,
                            exit_status: manifest.exit_status,
                            warning_count: manifest.warning_count,
                            warning_headers: manifest.warning_headers,
                        },
                        _probe_root: probe_root,
                        emitted_crate_dir: Some(emitted.root),
                        restored: true,
                        served_from_shared_this_run: required && restore_installed,
                    };
                    eprintln!(
                        "v2-native-route: native product RESTORED entry={entry} key={} axes={:?}",
                        key.digest, key.axes
                    );
                    return Ok(restored);
                }
                super::native_product_cache::Lookup::Refused { cause } => eprintln!(
                    "v2-native-route: native product REFUSED entry={entry} key={} cause={cause} — \
                 entry left in place, rebuilding",
                    key.digest
                ),
                super::native_product_cache::Lookup::Miss => eprintln!(
                    "v2-native-route: native product MISS entry={entry} key={} axes={:?}",
                    key.digest, key.axes
                ),
            }
        }
    }
    drop(early);
    eprintln!("v2-native-route: building {entry} cold (seed, in-process)");
    // A refused early hit has not performed acquisition yet. Key the
    // replacement on what the actual emission consumes, even if inputs moved.
    let (run, product_key, inputs) = match prepared_once {
        Some(cold) => cold,
        None => prepare()?,
    };
    let emitted = super::emitted_closure_compile_host::write_probe_crate(&run, &probe_root, entry)
        .map_err(|cause| format!("V2-NATIVE REFUSAL cause=EmittedCrateNotWritten — {cause}"))?;
    let crate_dir = emitted.root.clone();
    let written = emitted.files.len();
    let closure_identity = emitted_closure_identity(&emitted)?;
    // THE BUILD'S PEAK MUST NOT STACK ON THE EMISSION'S RETAINED ARENA. The emission's resolved
    // graph died when `prepared.emit()` consumed it and the emitted file texts die with `run` here,
    // but glibc retains the freed arena — and the cargo build below needs gigabytes beside this
    // process. Measured: the lane's first run held ~15GiB RSS into the build and was SIGKILLed
    // (rc=137, no diagnostic). Drop, trim, and report in the same motion — the floor runner's
    // full-inventory release is the pattern, and a trim that cannot release live memory doubles
    // as the measurement that nothing here is still held.
    drop(run);
    let rss_before_kb = super::current_rss_bytes().map(|b| b / 1024);
    let trim_reclaimed_kb = super::trim_retained_heap();
    let rss_after_kb = super::current_rss_bytes().map(|b| b / 1024);
    eprintln!(
        "v2-native-route: emitted {written} files into {} (closure {closure_identity}); \
         emission arena released (rss_kb_before={rss_before_kb:?} trim_reclaimed_kb={trim_reclaimed_kb:?} \
         rss_kb_after={rss_after_kb:?}); cargo build",
        crate_dir.display()
    );
    // The invocation resolves and binds the one compiler the build runs under and takes its
    // identity from the crate's own directory; a compiler that cannot be resolved or named is
    // a refusal before the build is paid for.
    let invocation = super::emitted_closure_compile_host::probe_cargo_invocation(
        &crate_dir,
        &probe_root.target_dir(),
    )
    .map_err(|cause| format!("V2-NATIVE REFUSAL cause={cause}"))?;
    let rustc = invocation.rustc_identity.clone();
    // THE PLANTED DEFECT, ON THE ARTIFACT THIS PREPARATION HANDS ON.
    //
    // Both retained native build subjects -- the test driver (`v2.compiler.source_root_eval`) and the
    // CLI (`v2.cli.compile_cli`) -- were once admitted on a GREEN CARGO RUN ALONE. A cargo phase that
    // is green because nothing was measured is the decoration gunbc.design_argument::guarantee_ladder
    // calls worse than absent: a fingerprint alias, a replayed cached verdict or an emitter that
    // stopped reaching rustc all report `Completed status=0` byte-identically to a real compile.
    //
    // IT IS THE SAME PRODUCER THE REQUIRED PHASE USES, NOT A SECOND ONE.
    // `emitted_closure_compile_host` `build_with_discriminating_red` injects ONE type error into the
    // ENTRY'S OWN emitted module, requires cargo to fail ALONE on it with a diagnostic NAMING the
    // injected symbol, restores the bytes byte-exactly, and then runs the one green build of the
    // emitted bytes -- the build this preparation identifies and hands on, so no later cargo run
    // can replace the executable after it is hashed. Calling it here rather than copying its shape
    // keeps "the emitted tree is really being compiled" one fact with one home
    // (gunbc.design_argument::single_authority). Both builds are attributed to the one probe
    // symbol, so the green arm never searches for a symbol the red arm did not inject.
    let entry_module = super::emitted_closure_compile_host::entry_rust_module(entry, &workspace)
        .map_err(|cause| format!("V2-NATIVE REFUSAL cause=EntryModuleUnreadable — {cause}"))?;
    // THE FAULT EXPERIMENT IS SKIPPED ONLY WHEN THE WORKFLOW SAYS SO, and says so in the log. The
    // input is `gunbc.emitted_subject_build_gate` `native_fault_experiment_env_name`, set by
    // `gunbc.witness.compiler_gate_workflow` from the event: pull_request passes `skip_pull_request`,
    // and every other event passes `run` (including merge_group, push to main, workflow_dispatch
    // and schedule). Absent or any other value RUNS it. The skip is the declared drop
    // `gunbc.rung_drop` `native_fault_experiment_off_pull_requests`.
    let experiment = if std::env::var(FAULT_EXPERIMENT_ENV).ok().as_deref()
        == Some(FAULT_EXPERIMENT_SKIP_VALUE)
    {
        eprintln!(
            "v2-native-route: DISCRIMINATING RED SKIPPED — GUNBC_NATIVE_FAULT_EXPERIMENT=skip_pull_request \
             (pull_request run; declared drop native_fault_experiment_off_pull_requests). The emit, \
             build, census pair, door, refusal and filesystem controls still run; the faulted build \
             runs on every other event, including merge_group, push to main and workflow_dispatch."
        );
        super::emitted_closure_compile_host::FaultExperiment::Skipped {
            reason: "GUNBC_NATIVE_FAULT_EXPERIMENT=skip_pull_request".to_string(),
        }
    } else {
        eprintln!(
            "v2-native-route: establishing the discriminating red on {entry_module}, then the green build"
        );
        super::emitted_closure_compile_host::FaultExperiment::Run
    };
    let fault_ran = matches!(
        experiment,
        super::emitted_closure_compile_host::FaultExperiment::Run
    );
    let built = super::emitted_closure_compile_host::build_with_discriminating_red(
        &emitted,
        &probe_root.target_dir(),
        &entry_module,
        experiment,
    );
    // A FAILED RESTORE IS TERMINAL, and no green build ran after it: the tree it would have built is
    // not the emitted one.
    if let super::emitted_closure_compile_host::MutationVerdict::RestoreFailed { .. } =
        &built.mutation
    {
        return Err(PreparationRefusal::from(format!(
            "V2-NATIVE REFUSAL cause=EmittedBuildNotDiscriminating — {}",
            super::emitted_closure_compile_host::mutation_verdict_summary(&built.mutation)
        )));
    }
    // THE GREEN BUILD IS JUDGED BEFORE THE RED: a red over a tree that does not compile is not
    // attributable, so a failing green build is the build failure, whatever the red said.
    let verdict = built.green;
    if let super::emitted_closure_compile_host::CargoVerdict::DependencyFetchFailed { .. } =
        &verdict
    {
        // INFRA, NOT A SELF-HOST DEFECT: no compiler judged the emitted crate.
        return Err(PreparationRefusal::from(format!(
            "V2-NATIVE REFUSAL cause=EmittedBuildDependencyFetchFailed class=Infra — {}",
            super::emitted_closure_compile_host::cargo_verdict_summary(&verdict),
        )));
    }
    if !super::emitted_closure_compile_host::cargo_verdict_compiled(&verdict) {
        return Err(PreparationRefusal {
            cause: PreparationCause::EmittedCompilerBuildFailed,
            message: emitted_build_failed_refusal(
                probe_root,
                &crate_dir,
                &verdict,
                &format!(
                    "argv={:?} RUSTFLAGS={:?} rustc={rustc}",
                    invocation.argv, invocation.rustflags
                ),
            ),
        });
    }
    // `cargo_verdict_compiled` admitted only the `Completed { status: 0 }` arm, so the fields
    // below are the run's own; a verdict of any other shape refused above.
    let (exit_status, warning_count, warning_headers, cargo_network_retries) = match &verdict {
        super::emitted_closure_compile_host::CargoVerdict::Completed {
            status,
            warning_count,
            warning_headers,
            cargo_network_retries,
            ..
        } => (
            i64::from(*status),
            *warning_count as i64,
            warning_headers.clone(),
            *cargo_network_retries,
        ),
        other => {
            return Err(PreparationRefusal {
                cause: PreparationCause::EmittedCompilerBuildFailed,
                message: format!(
                    "V2-NATIVE REFUSAL cause=EmittedCompilerBuildFailed — verdict admitted as compiled \
                     is not a completed run: {}",
                    super::emitted_closure_compile_host::cargo_verdict_summary(other)
                ),
            })
        }
    };
    let build = EmittedBuildObserved {
        cargo_argv: invocation.argv,
        rustflags: invocation.rustflags,
        compiler_path: invocation.compiler_path,
        rustc_identity: rustc,
        exit_status,
        warning_count,
        warning_headers,
    };
    eprintln!(
        "v2-native-route: emitted crate built — argv={:?} RUSTFLAGS={:?} compiler={} \
         exit_status={exit_status} warning_count={warning_count} \
         cargo_network_retries={cargo_network_retries} rustc={}",
        build.cargo_argv, build.rustflags, build.compiler_path, build.rustc_identity
    );
    // THE RED, JUDGED ONCE THE GREEN BUILD HAS PASSED. Only `Discriminated` is a pass.
    let red_completed = if fault_ran {
        if !super::emitted_closure_compile_host::mutation_verdict_discriminated(&built.mutation) {
            return Err(PreparationRefusal::from(format!(
                "V2-NATIVE REFUSAL cause=EmittedBuildNotDiscriminating — {}",
                super::emitted_closure_compile_host::mutation_verdict_summary(&built.mutation)
            )));
        }
        eprintln!(
            "v2-native-route: discriminating red established — {}",
            super::emitted_closure_compile_host::mutation_verdict_summary(&built.mutation)
        );
        true
    } else {
        false
    };
    // Under the run's own target dir (`PrivateProbeRoot` `target_dir`), so the executable hashed
    // below and spawned by every entrypoint walk is one no other run can rebuild (review 70338).
    let binary_path = probe_root.target_dir().join("release").join(
        super::emitted_closure_compile_host::probe_package_name(entry),
    );
    if !binary_path.is_file() {
        return Err(PreparationRefusal::from(format!(
            "V2-NATIVE REFUSAL cause=EmittedCompilerAbsent — cargo reported success but {} is \
             not a file",
            binary_path.display()
        )));
    }
    let binary_identity = sha256_file(&binary_path)?;
    let seed_identity = sha256_file(&std::env::current_exe().map_err(|e| {
        format!("V2-NATIVE REFUSAL cause=SeedIdentityUnreadable — current_exe: {e}")
    })?)?;
    // THE FRESH-PRODUCT RECEIPT (operator ruling 2026-10-09): one line per product stating that THIS
    // run realized it, with the identities a reader needs to tie the executable to its inputs: the
    // source tree the run judged (GITHUB_SHA where a workflow set it; the receipt says so when it
    // did not), the emitted closure, the seed executable, the toolchain and build configuration
    // (the same two helpers the product key hashes), and the built executable. Printed only under
    // `fresh`, because only then is `realization=fresh` a fact this run owns. Nothing here is
    // computed for the receipt alone.
    if fresh_required {
        let source_tree = std::env::var("GITHUB_SHA")
            .ok()
            .filter(|s| !s.trim().is_empty())
            .unwrap_or_else(|| "unset(GITHUB_SHA absent: an operator-local run)".to_string());
        let build_location =
            super::emitted_closure_compile_host::probe_crate_dir(&probe_root, entry);
        let toolchain =
            super::emitted_closure_compile_host::toolchain_axis_for_key(&build_location)?;
        let build_configuration =
            super::emitted_closure_compile_host::probe_build_configuration_for_key(
                &build_location,
            )?;
        eprintln!(
            "v2-native-route: FRESH PRODUCT RECEIPT entry={entry} realization=fresh \
             source_tree={source_tree} closure_identity={closure_identity} \
             seed_sha256={seed_identity} toolchain={toolchain} \
             build_configuration={build_configuration} executable_sha256={binary_identity}"
        );
    }
    eprintln!(
        "v2-native-route: emitted compiler at {} (sha256 {binary_identity})",
        binary_path.display()
    );

    // Publication needs a protected writer AND a completed red+restore: a skipped experiment or a
    // pull-request miss builds and runs its controls but never publishes evidence it did not earn.
    let publish = super::native_product_cache::publication_admitted(
        red_completed,
        std::env::var("GITHUB_EVENT_NAME").ok().as_deref(),
    );
    // Self-host emits `v2.compiler.compile` and does not include parse-verdict schema .rs.
    // The sidecar is only owed by the native-cli generation-one keep. The parse identity is derived ONCE
    // here, from this run's emitted inputs, for the gated sidecar — it is never recomputed. It is NOT stored
    // in the cache manifest: a later run cannot verify it on a restore (it depends on this run's emitted Rust),
    // so there is no consumer for a committed copy, and a never-trusted identity in the manifest only invites
    // someone to trust it later (gunbc.design_argument::consumption).
    let parse_compiler_identity = if entry == V2_NATIVE_CLI_ENTRY {
        let digest =
            parse_compiler_identity(source_roots, &workspace, &emitted, &build.rustc_identity)?;
        eprintln!(
            "v2-native-route: parse-compiler identity {digest} \
             (every module the per-file parse answer reaches; their emitted Rust; the emitted \
             runtime, manifests and lock; the build configuration; the toolchain)"
        );
        digest
    } else {
        String::new()
    };
    // Only the protected writer retains local emission inputs. A restored
    // consumer must still establish its own parse identity and workspace.
    // The required fresh route has no store and never enters this block.
    if let (true, Some(root), Some(key)) = (publish, &store, &product_key) {
        let manifest = super::native_product_cache::Manifest {
            inputs,
            key: key.digest.clone(),
            binary_sha256: binary_identity.clone(),
            closure_identity: closure_identity.clone(),
            cargo_argv: build.cargo_argv.clone(),
            rustflags: build.rustflags.clone(),
            compiler_path: build.compiler_path.clone(),
            rustc_identity: build.rustc_identity.clone(),
            seed_sha256: seed_identity.clone(),
            exit_status: build.exit_status,
            warning_count: build.warning_count,
            warning_headers: build.warning_headers.clone(),
            discriminating_red_held: red_completed,
        };
        match super::native_product_cache::commit(root, key, &binary_path, &manifest) {
            Ok(()) => eprintln!(
                "v2-native-route: native product committed entry={entry} key={}",
                key.digest
            ),
            // A store that cannot be written costs the next run its hit, never this run its result.
            Err(cause) => eprintln!(
                "v2-native-route: native product NOT committed entry={entry} key={} — {cause}",
                key.digest
            ),
        }
    }
    Ok(EmittedPreparation {
        binary_path,
        binary_identity,
        closure_identity,
        parse_compiler_identity,
        seed_identity,
        build,
        _probe_root: probe_root,
        emitted_crate_dir: Some(crate_dir),
        restored: false,
        served_from_shared_this_run: false,
    })
}

/// THE OLD-ROUTE WITHDRAWAL, AS A GUARD SO A REFUSAL PATH CANNOT SKIP THE RESTORE. The seed's
/// `gunbc` binary — the old compiler/interpreter route's CLI — is renamed out of the way before
/// the first native spawn and restored when the guard drops, on every exit path.
///
/// ITS ABSENCE IS AN OBSERVATION, NOT A REFUSAL (operator design review 2026-09-11, C5). This
/// harness used to REQUIRE the old route to exist so that it could move it, which made a property
/// of the developer's target directory a precondition of the route's contract — and reads exactly
/// backwards, since a route that is not there is one the spawns could not have reached. The guard
/// therefore carries which control held, and the receipt records the authority's own arm:
/// `OldRouteWithdrawn` when a file was moved aside, `OldRouteNotPresentAtWindow` when the path
/// held nothing for the whole spawn window. Neither claims the stronger
/// `OldRouteAbsentByConstruction` — no v1 emitter or interpreter reachable at all — which the
/// native ancestry acquisition lane introduces with the producer that can establish it.
struct OldRouteWithdrawalGuard {
    original: PathBuf,
    withdrawn: Option<PathBuf>,
}

/// Which old-route control the window actually held, as the two host-fact rows the emitted binary
/// decodes into the authority's coproduct.
struct OldRouteControlFacts {
    disposition: &'static str,
    executable: String,
}

fn withdraw_old_route(workspace: &Path) -> Result<OldRouteWithdrawalGuard, String> {
    let original = workspace.join("target").join("release").join("gunbc");
    if !original.is_file() {
        eprintln!(
            "v2-native-route: old route not present at {} for the spawn window (nothing to \
             withdraw; the receipt records the path it looked for)",
            original.display()
        );
        return Ok(OldRouteWithdrawalGuard {
            original,
            withdrawn: std::option::Option::None,
        });
    }
    let withdrawn = workspace
        .join("target")
        .join("release")
        .join("gunbc.withdrawn-v2-native");
    std::fs::rename(&original, &withdrawn).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=OldRouteWithdrawalImpossible — renaming {}: {e}",
            original.display()
        )
    })?;
    eprintln!(
        "v2-native-route: old route withdrawn ({} moved aside for the native spawns)",
        original.display()
    );
    Ok(OldRouteWithdrawalGuard {
        original,
        withdrawn: Some(withdrawn),
    })
}

impl OldRouteWithdrawalGuard {
    /// THE NOT-PRESENT ARM IS A CLAIM ABOUT A WINDOW, SO IT IS CHECKED AT BOTH ENDS (review
    /// 64075). The withdrawn arm HOLDS the path closed: the rename is what makes "the old route
    /// was unreachable while the spawns ran" true, and the guard restores it afterwards. The
    /// not-present arm holds nothing, so a single `is_file()` before the spawns is evidence about
    /// t0 and the receipt clause reads it as evidence about the whole window -- and a binary that
    /// materializes mid-run (a concurrent build, a cache landing) would green the one control
    /// whose entire job is to prove the native route could not have fallen back. gunbc.design_argument::epistemic_humility:
    /// an inference is not promoted to a deduction. So the window is re-read after the last spawn
    /// and a path that became occupied REFUSES the run rather than widening the arm to mean
    /// "absent at some point" (gunbc.design_argument::fail_closed: a failure arm refuses, never widens). This does not
    /// collapse the two arms: withdrawal still closes the window by construction, and this one is
    /// an observation checked at both of its ends.
    fn verify_window_stayed_closed(&self) -> Result<(), String> {
        if self.withdrawn.is_some() {
            return Ok(());
        }
        if self.original.is_file() {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=OldRouteAppearedDuringWindow — {} held no file when the \
                 spawn window opened and holds one now, so the receipt cannot record \
                 not_present_at_window: the old route was reachable for part of the window",
                self.original.display()
            ));
        }
        Ok(())
    }

    fn control_facts(&self) -> OldRouteControlFacts {
        match &self.withdrawn {
            Some(_) => OldRouteControlFacts {
                disposition: "withdrawn",
                executable: self.original.display().to_string(),
            },
            std::option::Option::None => OldRouteControlFacts {
                disposition: "not_present_at_window",
                executable: self.original.display().to_string(),
            },
        }
    }
}

impl Drop for OldRouteWithdrawalGuard {
    fn drop(&mut self) {
        let Some(withdrawn) = self.withdrawn.as_ref() else {
            return;
        };
        if let Err(e) = std::fs::rename(withdrawn, &self.original) {
            eprintln!(
                "v2-native-route: WARNING — restoring the old route failed ({}): {e}",
                self.original.display()
            );
        }
    }
}

/// Build the malformed control's scratch source root: exactly the committed specimen,
/// materialized under its `.dag` name. The root is REMOVED first — a scratch root that
/// accumulates whatever earlier runs left behind would let a stale second file into the
/// control's ingest, and the control's whole value is that its root holds exactly one poisoned
/// file. Returns the workspace-relative root the binary is spawned with.
fn materialize_malformed_specimen(workspace: &Path) -> Result<String, String> {
    let specimen = workspace.join(MALFORMED_SPECIMEN_COMMITTED);
    let bytes = std::fs::read(&specimen).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=MalformedSpecimenUnreadable — reading {}: {e}",
            specimen.display()
        )
    })?;
    let root = workspace.join(MALFORMED_CONTROL_ROOT);
    if root.exists() {
        std::fs::remove_dir_all(&root).map_err(|e| format!("clearing {}: {e}", root.display()))?;
    }
    let materialized = workspace.join(MALFORMED_MATERIALIZED_PATH);
    let parent = materialized
        .parent()
        .expect("the materialized path names a file under the control root");
    std::fs::create_dir_all(parent).map_err(|e| format!("creating {}: {e}", parent.display()))?;
    std::fs::write(&materialized, bytes)
        .map_err(|e| format!("writing {}: {e}", materialized.display()))?;
    Ok(MALFORMED_CONTROL_ROOT.to_string())
}

/// One per-file front-end refusal the emitted binary's collecting context fold observed. The
/// census run's only consumed output.
struct NativeFileRefusalObserved {
    path: String,
    /// The FIRST diagnostic of the file's chain -- possibly a non-fatal advisory that
    /// `rejected_with_pending` prepended. Carried so the summary can show it AS the head, beside
    /// the cause, rather than leaving a reader to mistake it for one.
    head_reason: String,
    fatal_reason: String,
    /// Where the FATAL link points, rendered from the row's `chain`
    /// (`v2.compiler.native_test_vocabulary` `FileRefusalAt`): `line:byte_column` when the cause
    /// is positioned in this file, otherwise the typed reason it has no line.
    fatal_at: String,
}

/// `v2.compiler.native_test_vocabulary` `FileRefusalAt`, rendered. Wildcard-free over the arms
/// the vocabulary declares; an unknown `_variant` is a decoder refusal, never a blank position.
fn file_refusal_at_text(at: &serde_json::Value) -> Result<String, String> {
    let variant = at
        .get("_variant")
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("file refusal locus carries no _variant: {at}"))?;
    let field = |name: &str| {
        at.get(name)
            .ok_or_else(|| format!("{variant} carries no {name}: {at}"))
    };
    let numbered = |name: &str| -> Result<u64, String> {
        match field(name)?.as_u64() {
            Some(0) => Err(format!(
                "{variant} field {name} is not a positive whole number"
            )),
            Some(n) => Ok(n),
            None => Err(format!("{variant} field {name} is not a whole number")),
        }
    };
    let column = |name: &str| -> Result<u64, String> {
        match field(name)?.get("value") {
            None => Err(format!("{variant} field {name} carries no value")),
            Some(value) => match value.as_u64() {
                Some(0) => Err(format!(
                    "{variant} field {name} value is not a positive whole number"
                )),
                Some(n) => Ok(n),
                None => Err(format!(
                    "{variant} field {name} value is not a whole number"
                )),
            },
        }
    };
    let counted = |name: &str| -> Result<u64, String> {
        match field(name)?.get("value") {
            None => Err(format!("{variant} field {name} carries no value")),
            Some(value) => match value.as_u64() {
                Some(n) => Ok(n),
                None => Err(format!(
                    "{variant} field {name} value is not a whole number"
                )),
            },
        }
    };
    let named = |name: &str, what: &str| -> Result<String, String> {
        let value = field(name)?;
        if value.is_string() {
            Ok(value.to_string())
        } else {
            Err(format!("{variant} field {name} is not {what}"))
        }
    };
    Ok(match variant {
        "FileRefusalAtLine" => format!("{}:{}", numbered("line")?, column("byte_column")?),
        "FileRefusalAtWholeFile" => "<whole-file>".to_string(),
        "FileRefusalAtOtherFile" => format!("<other-file {}>", named("file", "a file name")?),
        "FileRefusalAtOtherFileLine" => format!(
            "<other-file {} at {}:{}>",
            named("file", "a file name")?,
            numbered("line")?,
            column("byte_column")?
        ),
        "FileRefusalAtInvariant" => format!("<invariant {}>", named("invariant", "a name")?),
        "FileRefusalAtDeclaration" => {
            let value = field("declaration")?;
            let parts = value.as_array().ok_or_else(|| {
                format!("{variant} field declaration is not a qualified name: {value}")
            })?;
            for part in parts {
                if !part.is_string() {
                    return Err(format!(
                        "{variant} field declaration carries a part that is not a name: {value}"
                    ));
                }
            }
            format!("<declaration {value}>")
        }
        "FileRefusalAtOccurrenceSynthetic" => "<occurrence-synthetic>".to_string(),
        "FileRefusalAtOccurrenceUnowned" => {
            format!("<occurrence-unowned {}>", counted("occurrence")?)
        }
        "FileRefusalAtFileNotAbsorbed" => {
            format!("<file-not-absorbed {}>", named("file", "a file name")?)
        }
        "FileRefusalAtSpanNotRecorded" => format!(
            "<span-not-recorded {} in {}>",
            counted("occurrence")?,
            named("file", "a file name")?
        ),
        "FileRefusalAtUnresolvedNode" => "<unresolved-node>".to_string(),
        other => return Err(format!("unknown file refusal locus variant {other}: {at}")),
    })
}

fn native_file_refusal_summary(refusals: &[NativeFileRefusalObserved]) -> String {
    // First-seen order, one map probe per refusal (gunbc.design_argument::how_to_work bare minimum cost: no linear
    // scan per row, whatever the cause count is today).
    let mut slot: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut by_cause: Vec<(&str, usize)> = Vec::new();
    for refusal in refusals {
        let cause = refusal.fatal_reason.as_str();
        match slot.get(cause) {
            Some(&i) => by_cause[i].1 += 1,
            None => {
                slot.insert(cause, by_cause.len());
                by_cause.push((cause, 1));
            }
        }
    }
    let mut out = format!(
        "v2-native-route: refused files={} distinct_fatal_causes={}",
        refusals.len(),
        by_cause.len()
    );
    for (cause, n) in &by_cause {
        out.push_str(&format!("\n  fatal_cause {n}x {cause}"));
    }
    for refusal in refusals {
        out.push_str(&format!(
            "\n  refused {} at={} fatal={}",
            refusal.path, refusal.fatal_at, refusal.fatal_reason
        ));
        if refusal.head_reason != refusal.fatal_reason {
            out.push_str(&format!(" head(advisory)={}", refusal.head_reason));
        }
    }
    out
}

/// One ACCEPTED file whose front end attached advisories (`v2.compiler.native_test_vocabulary`
/// `NativeTestFileAdvisories`). The reasons are the identities, in chain order; the count is their
/// length. Before this row the context fold matched an accepted file's advisories away, so they
/// were visible only as the head of some later refusal and could not be counted at all.
struct NativeFileAdvisoriesObserved {
    path: String,
    reasons: Vec<String>,
}

/// THE ACCEPTED FILES' ADVISORIES, COUNTED BY IDENTITY. A tally by reason over every advised
/// accepted file, then one line per file naming its reasons. A grammar-level advisory copied onto
/// every module shows here as one reason whose count equals the number of advised files -- which
/// is the measurement the advisory program's later steps are judged against.
fn native_file_advisories_summary(advised: &[NativeFileAdvisoriesObserved]) -> String {
    let mut slot: std::collections::HashMap<&str, usize> = std::collections::HashMap::new();
    let mut by_reason: Vec<(&str, usize)> = Vec::new();
    let mut total = 0usize;
    for file in advised {
        for reason in &file.reasons {
            total += 1;
            match slot.get(reason.as_str()) {
                Some(&i) => by_reason[i].1 += 1,
                None => {
                    slot.insert(reason.as_str(), by_reason.len());
                    by_reason.push((reason.as_str(), 1));
                }
            }
        }
    }
    let mut out = format!(
        "v2-native-route: accepted files with advisories={} advisories={} distinct_advisory_reasons={}",
        advised.len(),
        total,
        by_reason.len()
    );
    for (reason, n) in &by_reason {
        out.push_str(&format!("\n  advisory {n}x {reason}"));
    }
    for file in advised {
        out.push_str(&format!(
            "\n  advised {} reasons={}",
            file.path,
            file.reasons.join(",")
        ));
    }
    out
}

/// The spawned run's terminal marker, decoded. THE MARKER IS THE VERDICT SURFACE: the binary
/// prints one, carrying the authority's own admission summary, and its absence is a refusal — a
/// crash mid-population cannot be read as a quiet green.
struct NativeTerminalMarker {
    mode: String,
    rows: u64,
    universe: u64,
    file_refusals: u64,
    /// How many accepted files the run reported advisories for; checked against the rows decoded.
    advised_files: u64,
    admitted: bool,
    summary: String,
    /// `v2.workflow.native_frontier_ratchet` `native_frontier_verdict_word`, read verbatim. Empty on a
    /// census marker, which carries no population to judge; nothing reads it there.
    frontier: String,
    /// `gunbc.invocation_termination` `invocation_termination_word`, read verbatim: the member fold's
    /// answer over the population this run emitted, as `v2.workflow.native_route_member_termination`
    /// `native_route_member_termination` decided it INSIDE the emitted binary. This host no longer
    /// folds, so a marker without the word is a refusal rather than a stand-in. Empty on a census
    /// marker, which carries no population to judge, and nothing reads it there.
    member_termination: String,
    /// The same word for the member fold under the lane's qualification, from
    /// `native_route_termination_under_qualification`. THIS is the word `gunbc test <operand>` exits
    /// on: the emitted binary holds both inputs -- the fold's answer and `native_route_admitted` --
    /// so the clamp is applied where its operands are and no consumer re-derives it. Empty on a
    /// census marker for the same reason as `member_termination`.
    termination: String,
}

struct NativeRunOutput {
    file_refusals: Vec<NativeFileRefusalObserved>,
    advised_files: Vec<NativeFileAdvisoriesObserved>,
    terminal: NativeTerminalMarker,
}

/// One `accepted_file_advisories` row, decoded. Shared by every verb that prints the row
/// (`census`, `adjudicate`, `census-resolve`), so a malformed row refuses identically under each.
fn decode_file_advisories_row(
    advised: &serde_json::Value,
    line: &str,
) -> Result<NativeFileAdvisoriesObserved, String> {
    let path = advised
        .get("path")
        .and_then(|v| v.as_str())
        .ok_or_else(|| format!("accepted-file advisories carry no path: {line}"))?;
    // The row is head plus tail, non-empty by its producer's type
    // (`NativeTestFileAdvisories`), so the decoder reads a head it can require rather than
    // a list it would have to refuse when empty.
    let as_reason = |r: &serde_json::Value| {
        r.as_str()
            .map(|s| s.to_string())
            .ok_or_else(|| format!("an advisory reason is not a string: {line}"))
    };
    let mut reasons =
        vec![as_reason(advised.get("head").ok_or_else(|| {
            format!("accepted-file advisories carry no head: {line}")
        })?)?];
    for r in advised
        .get("tail")
        .and_then(|v| v.as_array())
        .ok_or_else(|| format!("accepted-file advisories carry no tail: {line}"))?
    {
        reasons.push(as_reason(r)?);
    }
    Ok(NativeFileAdvisoriesObserved {
        path: path.to_string(),
        reasons,
    })
}

/// The terminal's `advised_files` must equal the rows printed: a run that reports more than it
/// printed dropped some, and the decode refuses rather than reporting the short list.
fn advised_files_agree(reported: u64, rows: &[NativeFileAdvisoriesObserved]) -> Result<(), String> {
    if reported != rows.len() as u64 {
        return Err(format!(
            "the terminal marker reports advised_files={} but {} accepted-file advisory rows were \
             printed",
            reported,
            rows.len()
        ));
    }
    Ok(())
}

/// The host reads exactly two kinds of line: a per-file refusal row and the terminal marker.
/// Population rows are the binary's own evidence surface and are counted by the marker, so they
/// are passed through to the log rather than re-decoded here — decoding them would be this
/// harness re-forming a receipt the authority has already judged.
fn parse_native_run_output(stdout: &str) -> Result<NativeRunOutput, String> {
    let mut file_refusals = Vec::new();
    let mut advised_files: Vec<NativeFileAdvisoriesObserved> = Vec::new();
    let mut terminal: Option<NativeTerminalMarker> = None;
    for line in stdout.lines() {
        if line.trim().is_empty() {
            continue;
        }
        let value: serde_json::Value = serde_json::from_str(line)
            .map_err(|e| format!("unparseable line on the native run's stdout: {e}: {line}"))?;
        if value.get("_terminal").is_some() {
            if value.get("_terminal").and_then(|t| t.as_str()) != Some("complete") {
                return Err(format!("terminal marker is not complete: {line}"));
            }
            // EVERY FIELD THE MODE CARRIES IS REQUIRED, NONE IS DEFAULTED -- AND WHICH FIELDS THOSE
            // ARE IS A FACT ABOUT THE MODE. These were `unwrap_or` defaults, and each one
            // fabricated a different lie: a missing `rows`/`universe`/`file_refusals` printed as
            // `0` in the route's own summary line, and a missing `admitted` defaulted to `false`
            // with an empty `summary`, so the refusal downstream read `cause=AdmissionRefused — `
            // with no cause at all.
            //
            // THE FIRST FIX WAS TOO STRICT AND THE ROUTE CAUGHT IT. Requiring the adjudicate field
            // set on EVERY marker refused the census run, whose marker is
            // `{"_terminal":"complete","mode":"census","file_refusals":N}` and which has no
            // population to count: census exists to report the malformed control's per-file
            // refusals and nothing else. Demanding `rows`/`universe`/`admitted`/`summary` there was
            // requiring a fact the mode does not have -- the mirror image of defaulting one it
            // does. So the required set is keyed by mode, and both modes still refuse a missing
            // field rather than inventing it.
            //
            // THE CENSUS ARM'S ZEROS ARE NOT A MEASUREMENT AND NOTHING READS THEM, which is what
            // keeps this from being the defaulting it replaces: the census consumer touches
            // `terminal.mode` and the separately carried file refusals, and never `rows`,
            // `universe`, `admitted` or `summary`. They are struct fill for fields the mode does
            // not have. If a future consumer wants a count from a census marker, the honest change
            // is a per-mode marker type, not a zero that has quietly become load-bearing.
            let need_u64 = |key: &str| -> Result<u64, String> {
                value
                    .get(key)
                    .and_then(|v| v.as_u64())
                    .ok_or_else(|| format!("terminal marker carries no {key}: {line}"))
            };
            let need_str = |key: &str| -> Result<String, String> {
                value
                    .get(key)
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .ok_or_else(|| format!("terminal marker carries no {key}: {line}"))
            };
            let mode = need_str("mode")?;
            let file_refusals = need_u64("file_refusals")?;
            let advised_files = need_u64("advised_files")?;
            terminal = Some(match mode.as_str() {
                "census" => NativeTerminalMarker {
                    mode,
                    rows: 0,
                    universe: 0,
                    file_refusals,
                    advised_files,
                    admitted: false,
                    summary: String::new(),
                    frontier: String::new(),
                    member_termination: String::new(),
                    termination: String::new(),
                },
                "adjudicate" => NativeTerminalMarker {
                    frontier: need_str("frontier")?,
                    member_termination: need_str("member_termination")?,
                    termination: need_str("termination")?,
                    rows: need_u64("rows")?,
                    universe: need_u64("universe")?,
                    admitted: value
                        .get("admitted")
                        .and_then(|a| a.as_bool())
                        .ok_or_else(|| format!("terminal marker carries no admitted: {line}"))?,
                    summary: need_str("summary")?,
                    mode,
                    file_refusals,
                    advised_files,
                },
                other => {
                    return Err(format!(
                        "terminal marker reports an unknown mode {other:?}: {line}"
                    ))
                }
            });
            continue;
        }
        if let Some(refusal) = value.get("file_refusal") {
            let path = refusal
                .get("path")
                .and_then(|v| v.as_str())
                .ok_or_else(|| format!("file refusal carries no path: {line}"))?;
            // THE CHAIN IS THE ROW (`v2.compiler.native_test_vocabulary` `NativeTestFileRefusal`):
            // a non-empty `{head, tail}` of links in carriage order, the head first and the fatal
            // last. The head and fatal reasons are read from it, never from stored copies. A row
            // without a chain, a head or a tail refuses rather than printing an unpositioned or
            // invented cause.
            let chain = refusal
                .get("chain")
                .ok_or_else(|| format!("file refusal carries no chain: {line}"))?;
            let head_link = chain
                .get("head")
                .ok_or_else(|| format!("file refusal chain carries no head: {line}"))?;
            let tail = chain
                .get("tail")
                .and_then(|v| v.as_array())
                .ok_or_else(|| format!("file refusal chain carries no tail: {line}"))?;
            let fatal_link = tail.last().unwrap_or(head_link);
            let link_reason = |link: &serde_json::Value| -> Result<String, String> {
                link.get("reason")
                    .and_then(|v| v.as_str())
                    .map(|s| s.to_string())
                    .ok_or_else(|| format!("file refusal link carries no reason: {line}"))
            };
            let head_reason = link_reason(head_link)?;
            let fatal_reason = link_reason(fatal_link)?;
            let fatal_at = file_refusal_at_text(
                fatal_link
                    .get("at")
                    .ok_or_else(|| format!("file refusal link carries no at: {line}"))?,
            )?;
            file_refusals.push(NativeFileRefusalObserved {
                path: path.to_string(),
                head_reason,
                fatal_reason,
                fatal_at,
            });
            continue;
        }
        // A CAUSE GROUP IS RECOGNIZED AND NOT CONSUMED HERE. `census` now prints the same file
        // refusals grouped by fatal reason (v2.compiler.source_root_eval native_census_cause_group_rows);
        // the malformed control reads the per-file row above and owes nothing to the grouping,
        // whose consumer is the census instrument (`//gunbc/instruments:v2-native-census`). A
        // `census_root` row is the same members ranked by closure fan-out
        // (`native_census_roots_ranked`), and is recognized and not consumed for the same reason.
        if value.get("cause_group").is_some() || value.get("census_root").is_some() {
            continue;
        }
        if let Some(advised) = value.get("accepted_file_advisories") {
            advised_files.push(decode_file_advisories_row(advised, line)?);
            continue;
        }
        // THE BASE CONTRACT, RESTORED (review 64181). This loop had no final arm, so any line that
        // was neither the terminal marker nor a file refusal fell off the end silently — an
        // undeclared drop of the rule the base states in as many words: the binary's stdout is a
        // receipt surface, and an unrecognized line on it is a harness defect, not noise.
        //
        // A POPULATION ROW IS RECOGNIZED AND ITS VERDICT IS NOT RE-DECODED HERE. The two facts this
        // host needs from the population -- what the operator's selection did, and whether the lane
        // qualified -- arrive on the terminal marker as words the .dag authorities minted inside the
        // emitted binary, so a per-row mirror here was a second fold of rows the authority had
        // already judged.
        //
        // THE ROW IS STILL REQUIRED TO CARRY A VERDICT, so dropping the arm decode does not drop the
        // shape check: a population row without one is a malformed receipt and refuses, which is also
        // how the persisted-receipt count filter below reads the same lines. WHAT A NEW VERDICT ARM
        // MEANS IS NO LONGER DECIDED AT THIS BOUNDARY --
        // `v2.workflow.native_route_member_termination` `native_route_termination_step` and the
        // emitted main's operator-visible match are both exhaustive over
        // `v2.compiler.native_test_vocabulary` `NativeTestVerdict`, so a new arm refuses to BUILD
        // rather than being defaulted by a host that had not heard of it.
        if value.get("identity").is_some() {
            value
                .get("verdict")
                .ok_or_else(|| format!("population row carries no verdict: {line}"))?;
            continue;
        }
        return Err(format!(
            "unrecognized line on the native run's stdout — it is a receipt surface, so this is a \
             harness defect rather than noise: {line}"
        ));
    }
    let terminal =
        terminal.ok_or_else(|| "the native run printed no terminal marker".to_string())?;
    advised_files_agree(terminal.advised_files, &advised_files)?;
    Ok(NativeRunOutput {
        file_refusals,
        advised_files,
        terminal,
    })
}

/// Spawn the emitted binary once, by explicit path, and decode its stdout. A NON-ZERO EXIT IS
/// NOT ITSELF THE ANSWER: `adjudicate` exits 1 on a refused admission after printing the
/// authority's summary, so the stdout is parsed first and a marker-carrying refusal is reported
/// with the cause the authority gave. A non-zero exit with no marker is a lane refusal carrying
/// the process's own stderr — never a truncated green.
// `rows_out` PERSISTS THE CHILD'S STDOUT BESIDE THE RECEIPT (eager-raven-113 ruling, 2026-09-12).
// The driver prints one population row per identity, each carrying a TYPED verdict -- for a refused
// module, NativeTestRefused { stage, reason }. This host parsed that stream for counts and then
// DROPPED it, so the only surviving artifact was the `[native-prepare]` stderr line, which collapses
// the same fact to `outcome=accepted|refused` through a matches!. A typed refusal computed and then
// flattened to a Bool at the reporting boundary is the gunbc.design_argument::fail_closed shape, and the cost was
// measured rather than argued: after a 113-minute full-N run at 36e6ad91 the question "why did 575
// of 713 modules refuse" was unanswerable from anything on disk, and answering it would have meant
// running the whole route again.
//
// WRITTEN BEFORE THE PARSE, DELIBERATELY. A run that ends in a refusal is exactly the run whose rows
// someone needs, and the 36e6ad91 run refused at the cost partition before printing its terminal
// marker -- had the write been gated on a successful parse, the rows would have been discarded on
// the one occasion they mattered most.
//
// TWO CHECKS, TWO QUESTIONS, AND THEY ARE NOT INTERCHANGEABLE (side-chat 10:23). Byte equality
// between the child stdout and its read-back answers "is this artifact what the child wrote". The
// population count answers "does the row set the marker claims match the row set on the surface" --
// a check about the DRIVER agreeing with itself, not about storage. An earlier revision ran only
// the count and described it as the first guarantee, which is why the distinction is written down:
// a same-count substitution passes a count and fails the bytes, so conflating them would have left
// the stronger claim resting on the weaker check.
fn run_native_binary(
    binary: &Path,
    args: &[String],
    rows_out: Option<&Path>,
) -> Result<NativeRunOutput, String> {
    let output = Command::new(binary).args(args).output().map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=NativeRunSpawnFailed — spawning {}: {e}",
            binary.display()
        )
    })?;
    // CHECKED UTF-8, NOT LOSSY (side-chat 10:23). from_utf8_lossy substitutes U+FFFD for invalid
    // sequences, so a corrupted stream would be PARSED AND PERSISTED as though it were the bytes
    // the child wrote -- the decoder silently repairing the evidence it is supposed to carry. A
    // receipt surface cannot transform its own subject; invalid UTF-8 on this stream is a refusal.
    let stdout = match String::from_utf8(output.stdout.clone()) {
        Ok(text) => text,
        Err(cause) => {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=NativeRunStdoutNotUtf8 — {} wrote {} byte(s) that are not valid UTF-8: {cause}",
                binary.display(),
                output.stdout.len()
            ))
        }
    };
    // THE CHILD'S STDERR IS RELAYED, NOT SWALLOWED. The spawned binary writes its cost receipt
    // (`[native-cost-partition]`, `[native-prepare]`) to its own stderr, and `Command::output`
    // buffers it, so without this relay those rows would exist inside the child and reach nobody
    // — which is what they do on the pre-#10940 host, where `output.stderr` is read only on the
    // error path. Written through before the verdict is decided, so a refusal path still carries
    // the rows that led to it.
    //
    // WHAT THIS RELAY DOES NOT DO, corrected rather than left overclaiming: it does not preserve a
    // CANCELLED run's rows. `Command::output()` collects to completion, so nothing is forwarded
    // until the child exits — on a multi-hour run the host stays silent throughout and a cancel or
    // a killed parent loses every row the child had already printed. The earlier wording here said
    // the relay existed "so a cancelled run keeps the phases it already paid for", which the
    // mechanism does not deliver. Streaming is the close: `Stdio::piped` with a reader draining the
    // child as it runs, which is also what would let a watcher see progress rather than a silence
    // indistinguishable from "no rows". Reported to the #11060 lane (smart-eagle-506), whose
    // zero-rows observation on srv2 is the pre-relay host, not a missing emission.
    for line in String::from_utf8_lossy(&output.stderr).lines() {
        eprintln!("{line}");
    }
    if let Some(path) = rows_out {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                format!(
                    "V2-NATIVE REFUSAL cause=NativeRunRowsUnwritable — creating {}: {e}",
                    parent.display()
                )
            })?;
        }
        std::fs::write(path, &output.stdout).map_err(|e| {
            format!(
                "V2-NATIVE REFUSAL cause=NativeRunRowsUnwritable — writing {}: {e}",
                path.display()
            )
        })?;
        // STORAGE INTEGRITY IS A BYTE COMPARISON, AND NOTHING ELSE IS (side-chat 10:23). The
        // earlier form of this check counted records carrying identity+verdict and compared that
        // count with the terminal marker, then claimed the file could not silently disagree with
        // the verdict path. THAT CLAIM EXCEEDED THE CHECK: a same-count substitution -- another
        // identity, a flipped verdict -- or a mangled file_refusal record passes a count
        // unchanged. The count answers a different question and is kept below for that question
        // alone. What establishes that the artifact IS what the child wrote is reading the bytes
        // back and comparing them to the bytes in hand.
        let persisted_bytes = std::fs::read(path).map_err(|e| {
            format!(
                "V2-NATIVE REFUSAL cause=NativeRunRowsUnreadable — reading back {}: {e}",
                path.display()
            )
        })?;
        if persisted_bytes != output.stdout {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=NativeRunRowsNotPreserved — {} holds {} byte(s) but the child wrote {}; the persisted rows are not the rows that were produced",
                path.display(),
                persisted_bytes.len(),
                output.stdout.len()
            ));
        }
        eprintln!(
            "v2-native-route: driver rows persisted to {} ({} bytes, byte-for-byte verified)",
            path.display(),
            output.stdout.len()
        );
    }
    match parse_native_run_output(&stdout) {
        Ok(parsed) => {
            if let Some(path) = rows_out {
                let persisted = std::fs::read_to_string(path).map_err(|e| {
                    format!(
                        "V2-NATIVE REFUSAL cause=NativeRunRowsUnreadable — reading back {}: {e}",
                        path.display()
                    )
                })?;
                let in_file = persisted
                    .lines()
                    .filter(|line| {
                        serde_json::from_str::<serde_json::Value>(line)
                            .ok()
                            .is_some_and(|v| {
                                v.get("identity").is_some() && v.get("verdict").is_some()
                            })
                    })
                    .count() as u64;
                if in_file != parsed.terminal.rows {
                    return Err(format!(
                        "V2-NATIVE REFUSAL cause=NativeRunRowsDisagree — {} carries {in_file} population row(s) but the terminal marker declares {}; a persisted receipt that disagrees with the verdict path is not a receipt",
                        path.display(),
                        parsed.terminal.rows
                    ));
                }
            }
            // THE EXIT STATUS AND THE RECEIPT MUST AGREE (review 64499). The unconditional
            // `if !output.status.success()` gate that main carries was removed on this branch
            // (abe5a17bb4) for a real reason -- the driver exits non-zero on a REFUSED admission
            // after printing its summary, so treating status as the whole answer would discard the
            // receipt that explains the refusal. But that justifies not treating status as the
            // whole answer; it does not justify discarding it, and discarding it left the host
            // accepting a run that exits non-zero while claiming `admitted: true`. Fail-closure
            // then rested on an unchecked ordering invariant in GENERATED code -- that the emitted
            // main happens to print `_terminal` last -- which is not a thing this host can see.
            //
            // THE CHECK IS AN AGREEMENT, WHICH IS STRICTLY STRONGER THAN THE GATE IT RESTORES:
            // main's version could not catch the other contradiction, a zero exit carrying a
            // refused receipt. Both directions are a disagreement between two independent
            // observations of one run, and a disagreement is refused rather than resolved in
            // favour of whichever one we prefer.
            //
            // SCOPED TO ADJUDICATE because `admitted` is not a fact the census mode has: its
            // marker carries only mode and file_refusals, and the false there is struct fill
            // documented as never read. Asking a mode for a fact it does not carry is how the
            // first version of the marker parser refused every census run.
            if parsed.terminal.mode == "adjudicate"
                && output.status.success() != parsed.terminal.admitted
            {
                return Err(format!(
                    "V2-NATIVE REFUSAL cause=NativeRunStatusReceiptDisagree — {} exited {:?} but its terminal marker reports admitted={}; the exit status and the receipt are two observations of one run and they disagree",
                    binary.display(),
                    output.status.code(),
                    parsed.terminal.admitted
                ));
            }
            Ok(parsed)
        }
        Err(parse_cause) => Err(format!(
            "V2-NATIVE REFUSAL cause=NativeRunFailed status={:?} — {} — {parse_cause}\n{}",
            output.status.code(),
            binary.display(),
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .rev()
                .take(20)
                .collect::<Vec<_>>()
                .into_iter()
                .rev()
                .collect::<Vec<_>>()
                .join("\n")
        )),
    }
}

/// THE HOST FACTS ARE EXACTLY WHAT THE ROUTE CANNOT OBSERVE OF ITSELF, and nothing else. Each row
/// is `key<TAB>value`; the binary refuses a missing or duplicated key rather than defaulting one,
/// so a harness that forgets to record an identity fails loudly instead of minting a receipt with
/// an empty field the authority would then refuse for the wrong reason.
fn write_host_facts(
    path: &Path,
    tested_tree: &str,
    preparation: &EmittedPreparation,
    old_route: &OldRouteControlFacts,
    malformed_control: &(String, String),
) -> Result<(), String> {
    let build = &preparation.build;
    let executable_path = preparation.binary_path.display().to_string();
    let mut rows: Vec<(String, &str)> = vec![
        ("tested_tree".to_string(), tested_tree),
        (
            "preparation_seed_identity".to_string(),
            preparation.seed_identity.as_str(),
        ),
        (
            "emitted_closure_identity".to_string(),
            preparation.closure_identity.as_str(),
        ),
        ("executable_path".to_string(), executable_path.as_str()),
        (
            "executable_identity".to_string(),
            preparation.binary_identity.as_str(),
        ),
        ("old_route_disposition".to_string(), old_route.disposition),
        (
            "old_route_executable".to_string(),
            old_route.executable.as_str(),
        ),
        (
            "malformed_control_path".to_string(),
            malformed_control.0.as_str(),
        ),
        (
            "malformed_control_reason".to_string(),
            malformed_control.1.as_str(),
        ),
    ];
    // THE EMITTED BUILD CROSSES AS ROWS TOO: the six facts of NativeRouteEmittedBuild
    // (v2.workflow.v2_native_route) are the host's own spawn observations, so they are host
    // facts by the same rule as the identities above. The argv is one row per word under a
    // length row, because a word is opaque bytes and the TSV grammar has one value per key --
    // no separator is smuggled into a value.
    let argv_len = build.cargo_argv.len().to_string();
    let exit_status = build.exit_status.to_string();
    let warning_count = build.warning_count.to_string();
    rows.push(("cargo_argv_len".to_string(), argv_len.as_str()));
    for (index, word) in build.cargo_argv.iter().enumerate() {
        rows.push((format!("cargo_argv_{index}"), word.as_str()));
    }
    rows.push(("rustflags".to_string(), build.rustflags.as_str()));
    rows.push(("compiler_path".to_string(), build.compiler_path.as_str()));
    rows.push(("rustc_identity".to_string(), build.rustc_identity.as_str()));
    rows.push(("exit_status".to_string(), exit_status.as_str()));
    rows.push(("warning_count".to_string(), warning_count.as_str()));
    let mut text = String::new();
    for (key, value) in &rows {
        // A value carrying the row grammar's own delimiters would be read back as a different
        // row set by the binary; refuse here rather than let the decoder refuse a fact that
        // was never the one written.
        if value.contains('\t') || value.contains('\n') {
            return Err(format!(
                "host fact {key} carries a tab or newline and cannot cross as one TSV row: {value:?}"
            ));
        }
        text.push_str(key);
        text.push('\t');
        text.push_str(value);
        text.push('\n');
    }
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent)
            .map_err(|e| format!("creating {}: {e}", parent.display()))?;
    }
    std::fs::write(path, text).map_err(|e| format!("writing {}: {e}", path.display()))
}

/// The lane's one phase. Green exactly when the emitted binary's own admission admitted the
/// receipt it minted; every earlier failure is a located refusal that stops the line.
/// THE V1 -> V2 SELF-HOST STEP, AND ITS WHOLE POINT IS THAT WHERE IT STOPS IS THE STATUS.
///
/// The seed emits v2's compiler closure, assembles it as a crate, and builds it. That is the
/// generation the repository can perform today, and it either holds or it does not -- there is no
/// roster of which entries are known-good, because a roster is a second representation of what this
/// process demonstrates by running (gunbc.design_argument::minimize_redundancy, gunbc.design_argument::single_authority). A regression here fails the step;
/// progress moves the failure later. Nothing separate has to be updated for either.
///
/// WHY THIS IS A PREFIX OF `--v2-native-route` RATHER THAN A SECOND PATH. That route already
/// performs exactly these boundaries in `prepare_emitted_compiler` and then spends roughly nine
/// further minutes executing the marked `v2` declarations through the emitted binary. The test fold is a
/// different claim -- what the emitted compiler ANSWERS -- and bundling it here would price the
/// self-host question at the cost of a question nobody asked. So this calls the same producer and
/// returns on its verdict; the two modes cannot disagree about whether the seed can build v2,
/// because only one of them decides it.
///
/// WHAT THIS DOES NOT ESTABLISH, named so the green is not read for more than it carries. It is
/// EMISSION, COMPILATION AND A BOUNDED EXECUTION — `walk_eval_driver_door` starts the built driver
/// and requires it to accept a well-formed root and refuse a malformed one — and it is still not
/// behavioural equivalence: gunbc.design_argument::self_hosting asks that the emitted
/// module also behave as the seed does on a discriminating corpus, and that half
/// (the removed `--behavioral-receipt-*` entry points) is a declared drop that no required run performs. Nor is it the
/// second generation: the built binary emitting the same closure is the v2 -> v2 boundary, and it
/// refuses today because `v2.compiler.source_root_eval` declares `SourceRootEvalDriver`, whose rendered main
/// answers `census` and `adjudicate` and has no compile mode at all. That refusal is the honest next
/// position and belongs in this step when a driver exists that can reach it.
/// What the self-host generation observed, as the fields a caller renders. Returned rather than
/// printed so the instrument seam decides the termination: a producer that only printed would make
/// every caller re-derive the verdict from stderr, which is the second representation
/// gunbc.design_argument::single_authority forbids.
pub struct SelfHostHeld {
    pub closure_identity: String,
    pub binary_identity: String,
    pub seed_identity: String,
    pub exit_status: i64,
    pub warning_count: i64,
    /// The warning header lines behind `warning_count`, so the seam can name them.
    pub warning_headers: Vec<String>,
    /// The cause the built driver gave for refusing the poison specimen when this instrument
    /// STARTED it. Carried as the refusal's own sentence rather than as a Bool, so a receipt reader
    /// can see WHICH refusal fired — the flattening this file's `run_native_binary` annotation
    /// records having already cost one unanswerable question.
    ///
    /// A `door_universe` FIELD STOOD BESIDE THIS AND IS DELETED (review 69673). It read
    /// `clean.terminal.universe` from a CENSUS marker, and the census arm of this file's own
    /// decoder fills `universe: 0` unconditionally because census markers carry no such key — its
    /// annotation says so in terms: "THE CENSUS ARM'S ZEROS ARE NOT A MEASUREMENT AND NOTHING READS
    /// THEM ... If a future consumer wants a count from a census marker, the honest change is a
    /// per-mode marker type, not a zero that has quietly become load-bearing." This field was that
    /// consumer, and its doc called the struct fill "the size of the universe its accepting control
    /// derived". That is the fabricated plausible output gunbc.design_argument::fail_closed forbids outright, and
    /// gunbc.design_argument::guarantee_ladder (rung honesty)'s rung inflation in a receipt. It is REMOVED rather than re-described, because
    /// the accepting arm's real evidence is the assertion the control already makes -- mode is
    /// `census` and there are ZERO per-file refusals over a well-formed root -- and a receipt field
    /// that restates a required constant adds nothing a reader can act on.
    pub door_refusal_reason: String,
}

/// WALK THROUGH THE TEST DRIVER'S DOOR, BOTH WAYS.
///
/// WHAT THIS CLOSES, AND WHY IT IS NOT THE SAME GAP THE CLI HAD. The eval driver's entrypoint IS
/// spawned somewhere — by `run_required_v2_native`, which the operator invokes with
/// `--required-v2-native` — but nothing spawned it from `//gunbc/instruments:self-host`, so that
/// instrument's green said "the closure emitted and cargo accepted it" about an executable it never
/// started. An artifact admitted without being run is the specification-without-execution shape
/// gunbc.design_argument::fail_closed names, and it is that shape whether or not a DIFFERENT route happens to run the
/// same program: the instrument is the thing reporting, and its evidence has to be its own.
///
/// THIS CONTROL IS A SECOND READER OF THE EVAL DRIVER'S VERB SURFACE, AND SAYS SO RATHER THAN
/// LEAVING IT TO BE DISCOVERED. The argv below spells `census` as a literal. The driver itself is
/// the first reader and the authority: it decides what verbs it accepts. So there are two places
/// that know this driver's argv, which is the gunbc.design_argument::single_authority fork in its mildest form -- mild because the
/// literal is one word in one call, and real because a change to the driver's surface makes this
/// control spawn an argv the driver no longer accepts, and the failure would look like a broken
/// door rather than a stale spelling.
///
/// IT IS ADMITTED RATHER THAN REPAIRED HERE BECAUSE THE JOIN HAS ANOTHER OWNER. gunbc#11952 turns
/// that verb surface into a plan -- `native_driver_parse` and the plan it returns -- which is
/// exactly the authority this control should ASK instead of spelling. That PR is OPEN and its
/// symbols DO NOT RESOLVE in this tree; they are named here as provenance for the trigger, not as
/// citations of declarations that exist (`gunbc.recurring_failure_mode`
/// `unlanded_citation_indistinguishable_at_the_citing_end`). Consuming it from here would invert
/// the dependency and block this instrument on an unlanded PR.
///
/// RETIREMENT TRIGGER, AT CAPABILITY GRAIN AND NOT ARTIFACT GRAIN: this literal is retired when THE
/// ENTRYPOINT CONTROL DERIVES ITS ARGV FROM THE DRIVER'S OWN PLAN, once that plan is on main --
/// sufficient that no spelling of any verb survives in this file. It is deliberately NOT "when
/// #11952 lands": that PR could land with the plan reachable and this call still spelling `census`,
/// which would satisfy an artifact-grain trigger while the second reader stood (gunbc.design_argument::guarantee_ladder (no silent regression) --
/// a trigger naming less than the capability is satisfied while the capability stays dead).
///
/// THE PAIR IS TWO CENSUS RUNS DIFFERING ONLY IN THEIR ROOT. Over `fixtures/native_cli_door` — one
/// well-formed module — the driver must reach `census` and report NO per-file refusal; over the
/// materialized poison specimen it must report one naming that path. A binary that refused
/// everything would pass the second alone, and one whose front-end refusal arm is dead would pass
/// the first alone; only the pair discriminates. It is `census` rather than `adjudicate` because
/// the question is whether the ENTRYPOINT executes and the front end answers, and adjudication
/// would additionally derive and judge the whole native universe — the hours-long subject of
/// the required-v2-native route, and a different claim.
fn walk_eval_driver_door(binary: &Path, workspace: &Path) -> Result<String, String> {
    let clean_root = workspace.join(WELL_FORMED_CONTROL_ROOT);
    if !clean_root.is_dir() {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorControlRootAbsent — {} is not a directory, so \
             the accepting control has no input",
            clean_root.display()
        ));
    }
    eprintln!(
        "self-host: walking the driver — census over {}",
        clean_root.display()
    );
    let clean = run_native_binary(
        binary,
        &["census".to_string(), clean_root.display().to_string()],
        None,
    )?;
    if clean.terminal.mode != "census" {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeRunFailed — the accepting control reported mode {}, not census",
            clean.terminal.mode
        ));
    }
    if !clean.file_refusals.is_empty() {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=EvalDriverRefusedItsAcceptingControl — the driver reported {} \
             per-file refusal(s) over {}, whose one file is well formed; a front end that refuses \
             this input makes the refusal beside it uninformative",
            clean.file_refusals.len(),
            clean_root.display()
        ));
    }
    // WHAT IS PRINTED IS WHAT THE MARKER ACTUALLY CARRIES. A census marker is
    // `{"_terminal":"complete","mode":"census","file_refusals":N}`; `rows`, `universe`, `admitted`
    // and `summary` are struct fill for fields this mode does not have.
    eprintln!(
        "self-host: driver accepted the clean root — mode={} file_refusals={}",
        clean.terminal.mode, clean.terminal.file_refusals
    );

    // THE ROOT IS ABSOLUTE HERE AND RELATIVE IN `run_required_v2_native`, and the difference is the
    // caller's cwd rather than a preference. That lane anchors at the workspace root before it
    // spawns; an instrument producer is invoked from wherever the operator ran `gunbc test`, so a
    // workspace-relative root would name a directory that does not exist and the refusal control
    // would report "no refusal" for a reason that has nothing to do with the front end.
    let poison_root = workspace
        .join(materialize_malformed_specimen(workspace)?)
        .display()
        .to_string();
    eprintln!("self-host: refusal control — the same mode over the materialized poison specimen");
    let poisoned = run_native_binary(binary, &["census".to_string(), poison_root], None)?;
    let Some(refusal) = poisoned
        .file_refusals
        .iter()
        .find(|fr| fr.path == MALFORMED_SPECIMEN_KEY)
    else {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=EvalDriverAcceptedThePoisonSpecimen — the driver reported no \
             per-file refusal naming {MALFORMED_SPECIMEN_KEY}; a route that accepts a source \
             whose string never terminates has a dead front-end refusal arm, and every refusal \
             verdict it reports elsewhere is then worthless"
        ));
    };
    eprintln!(
        "self-host: driver refused the poison specimen — path=\"{}\" reason=\"{}\"",
        refusal.path, refusal.fatal_reason
    );
    Ok(refusal.fatal_reason.clone())
}

/// THE RUNTIME CALIBRATION SUITE, AN ACTION OF THIS PRODUCER over the workspace it just built. A
/// restored product has no workspace, so the suite was not run against what is being judged and the
/// run refuses; the required lane asks for a fresh product. Every expected identity must have
/// executed and passed (`run_runtime_calibration_suite`).
fn run_runtime_calibration(prepared: &EmittedPreparation) -> Result<(), String> {
    // THE DECISION IS THE SHARED USABLE-HIT GUARD, run ONLY on a restored candidate. A fresh preparation is
    // a product this run emitted and built; it owes no hit-evidence verification and proceeds straight to
    // the calibration suite. A restored candidate carries no workspace and no binary-bound calibration
    // evidence, so the guard requests fresh production rather than reporting calibration it did not run.
    if prepared.restored {
        let self_host_product = native_hit_product_from_preparation(
            prepared,
            NativeProductConsumer::SelfHostCalibration,
        );
        if let Some(refusal) = native_hit_consumer_refusal(
            NativeProductConsumer::SelfHostCalibration,
            &self_host_product,
        ) {
            return Err(refusal);
        }
    }
    let Some(crate_dir) = &prepared.emitted_crate_dir else {
        // Unreachable: the guard above refuses exactly the no-workspace case (and, through the same
        // missing-evidence function, the no-calibration-input case). Kept so the borrow of the workspace
        // below has no optional.
        return Err(
            "V2-NATIVE REFUSAL cause=RuntimeCalibrationSuiteNotRun — no emitted workspace to \
                    run counting_allocator_tests against; require a fresh product"
                .to_string(),
        );
    };
    let started = std::time::Instant::now();
    let executed = super::emitted_closure_compile_host::run_runtime_calibration_suite(
        crate_dir,
        &prepared._probe_root.target_dir(),
    )
    .map_err(|cause| {
        format!("V2-NATIVE REFUSAL cause=RuntimeCalibrationSuiteNotPassed — {cause}")
    })?;
    eprintln!(
        "v2-native-route: runtime calibration suite passed — {} tests executed ({}) wall_s={}",
        executed.len(),
        executed.join(", "),
        started.elapsed().as_secs()
    );
    Ok(())
}

pub fn run_self_host(source_roots: &[String]) -> Result<SelfHostHeld, String> {
    let started = std::time::Instant::now();
    eprintln!(
        "self-host: v1 -> v2 — seed emits {NATIVE_COMPILE_ENTRY}, assembles the crate, and builds it"
    );
    let prepared = prepare_emitted_compiler(source_roots)?;
    let wall_s = started.elapsed().as_secs();
    // THE BUILD'S OWN COUNTERS DECIDE, NOT THE ABSENCE OF A REFUSAL ABOVE. prepare_emitted_compiler
    // admits only a completed zero-status run, so these are already its verdict; reading them here
    // is what makes the step's claim ("built clean") the one the receipt carries rather than one
    // inferred from control flow having reached this line.
    eprintln!(
        "self-host: v1->v2 emit and build completed — exit_status={} warning_count={} wall_s={wall_s}",
        prepared.build.exit_status, prepared.build.warning_count,
    );
    // THE COUNTERS ARE CARRIED, NOT ADJUDICATED HERE. A non-clean build is an observation that DID
    // NOT HOLD, and a refusal above is the subject never having been reached; those are different
    // terminations with different exit statuses, and the instrument seam is the one place that
    // knows the vocabulary. Deciding it here too would give one fact two homes.
    run_runtime_calibration(&prepared)?;
    let door_refusal_reason =
        walk_eval_driver_door(&prepared.binary_path, &super::process_workspace_root())?;
    Ok(SelfHostHeld {
        closure_identity: prepared.closure_identity,
        binary_identity: prepared.binary_identity,
        seed_identity: prepared.seed_identity,
        exit_status: prepared.build.exit_status,
        warning_count: prepared.build.warning_count,
        warning_headers: prepared.build.warning_headers.clone(),
        door_refusal_reason,
    })
}

/// What the v2-native CLI generation observed, as the fields a caller renders. It is deliberately
/// the SAME shape as `SelfHostHeld`: both instruments ask one question -- can the seed emit this
/// entry's closure and build it clean -- about two different entries, and giving them two shapes
/// would make the difference look semantic when it is only which closure was compiled.
pub struct V2NativeCliHeld {
    pub closure_identity: String,
    pub binary_identity: String,
    pub seed_identity: String,
    pub exit_status: i64,
    pub warning_count: i64,
    /// The warning header lines behind `warning_count`, so the seam can name them.
    pub warning_headers: Vec<String>,
    /// The status the built binary itself took on the EMIT PROBE, and the length of what it wrote on
    /// stdout. Carried rather than folded into a Bool because a receipt that says only "the probe
    /// held" cannot be read afterwards for what the door actually did — the flattening
    /// `run_native_binary`'s annotation records paying for once already.
    ///
    /// THE ADMITTING ARM IS THE EMISSION, so the status is a confirmation (0) and the byte count is a
    /// measurement of the Rust the door wrote: `walk_cli_door` builds a receipt only from
    /// `EmissionHolds`, which requires the declaration's name, its value and the compiler's
    /// acceptance. (From 2026-09-23 until gunbc#12207 the arm admitted exit 0 plus the name alone,
    /// over an emission that had dropped the value; until this flip it pinned the body refusal, 1 and
    /// 0.) They are recorded so the receipt states what the door was OBSERVED to do.
    pub door_exit_status: i64,
    pub door_emitted_bytes: i64,
    /// The status the same binary took when `--entry` was removed from the emit probe's argv.
    ///
    /// THIS IS THE ARM THAT ESTABLISHES THE ENTRYPOINT EXECUTES, and it is recorded beside the emit
    /// probe's status because the PAIR is the evidence: one argument differs between the two spawns,
    /// and they reach DIFFERENT located causes, which is what distinguishes a door that decides from
    /// one that fails uniformly. An earlier version of this doc called the emit arm "the green" and
    /// spoke of "the one argument the positive control supplies" -- both wrong since that arm became
    /// an expecting-red probe, and corrected rather than left standing (review 69621).
    pub door_refusal_exit_status: i64,
    /// Where the generation-one executable was kept (`keep_generation_one_executable`), named by
    /// its own sha256, carried so the instrument's receipt names the file generation two invokes.
    pub generation_one_executable: String,
}

/// THE V2-EXCLUSIVE CLI, EMITTED AND BUILT. This is the door the self-host step stops in front of.
///
/// `//gunbc/instruments:self-host` establishes that the seed can emit and build
/// `v2.compiler.source_root_eval`; what it explicitly does NOT establish is the second generation, because
/// that entry declares `SourceRootEvalDriver`, whose rendered main answers `census` and `adjudicate`
/// and has no compile mode. `v2.cli.compile_cli` is the entry that does have one, and this producer
/// is the question "does that door exist as a built binary today" asked the same way its sibling
/// asks its own.
///
/// WHY IT IS A SEPARATE INSTRUMENT AND NOT A PHASE OF THE SELF-HOST ONE. They compile DIFFERENT
/// CLOSURES, and different is the operative word rather than smaller: the two are close in size,
/// neither contains the other's `compiler_pipeline_entry` declaration, and this one reaches modules
/// the compiler entry's does not (`v2.extdeps.languages.rust` among them). So a green here and a
/// green there are two facts about two compilations, and collapsing them would let one subject's
/// regression be reported under the other's name.
///
/// WHAT A GREEN ESTABLISHES, CORRECTED BY THIS CHANGE RATHER THAN RESTATED. The paragraph here
/// used to end "a green here plus those witnesses is 'the decisions hold and the door compiles',
/// not 'the door has been walked through'" — an accurate description of an instrument that stopped
/// at cargo. It no longer stops there: `walk_cli_door` below spawns the binary this preparation
/// produced, twice, and admits it only on a refusal whose determining reason is pinned and a refusal that
/// names its cause. So the door IS walked through, on a fixture closure.
///
/// WHAT IS STILL NOT CLAIMED, and the distinction is the whole reason the door exists. This is not
/// the second generation: that is this binary emitting the COMPILER'S OWN closure, and the subject
/// walked here is `gunbc.native_cli_door_probe`, a single import-free module. What the walk
/// establishes is that argv parsing, the source-root read, ingest, resolution, emission and the
/// process exit all execute in the built artifact — the inhabitance obligation beside
/// `v2.test.claim.cli.v2_native_cli`, whose rows supply their argv and their ingest and are claims about
/// the folds rather than about the program.
/// SPAWN THE BUILT CLI ONCE, BY EXPLICIT PATH, AND CARRY WHAT IT DID.
///
/// IT IS NOT `run_native_binary`, AND THE DIFFERENCE IS THE PROTOCOL RATHER THAN THE PROCESS. That
/// function decodes the SourceRootEvalDriver's stdout — population rows and a terminal marker —
/// and every check it performs is about that stream. The CLI driver's rendered main prints the
/// EMITTED TEXT on stdout and `REFUSED: <reason>` on stderr, so handing its output to that parser
/// would report a working door as an unparseable one. Two drivers, two stdout contracts; sharing
/// the reader would be a fork of the contract, not a saving.
///
/// BOTH STREAMS ARE CHECKED UTF-8, on the rule `run_native_binary` already states: a lossy decode
/// substitutes U+FFFD and would let this harness assert about bytes the child did not write.
///
/// AN EARLIER VERSION OF THIS PARAGRAPH SAID STDERR WAS "diagnostic relay rather than a subject"
/// AND DECODED IT LOSSILY. That is false about which stream carries the claim: both door arms read
/// their ENTIRE verdict out of stderr -- the located chain, the determining reason, the no-entry
/// frame. The safety consequence was small (U+FFFD cannot fabricate the pinned ASCII, so a mangled
/// stream would refuse rather than pass) but the stated REASON was wrong about the subject, in a
/// change whose whole business is retracting annotations that describe what the code does not do
/// (review 69687). Corrected by making the DECODE match the claim, not by rewriting the sentence:
/// the sibling's own words are "a receipt surface cannot transform its own subject".
fn run_cli_door(binary: &Path, args: &[String]) -> Result<CliDoorRun, String> {
    let output = Command::new(binary).args(args).output().map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorSpawnFailed — spawning {} {args:?}: {e}",
            binary.display()
        )
    })?;
    let stdout = String::from_utf8(output.stdout.clone()).map_err(|cause| {
        format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorStdoutNotUtf8 — {} {args:?} wrote {} byte(s) that are not valid UTF-8: {cause}",
            binary.display(),
            output.stdout.len()
        )
    })?;
    // STDERR IS CHECKED TOO, BECAUSE STDERR IS THIS DOOR'S SUBJECT. Both arms read their entire
    // verdict out of it -- `cli_refusal_determining_reason` decodes the located chain from it and
    // `cli_no_entry_refusal_framed` reads its frame -- so `run_native_binary`'s rule applies here
    // verbatim, and a lossy decode would substitute U+FFFD into the very bytes those functions
    // adjudicate.
    let stderr = String::from_utf8(output.stderr.clone()).map_err(|cause| {
        format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorStderrNotUtf8 — {} {args:?} wrote {} stderr byte(s) that are not valid UTF-8: {cause}",
            binary.display(),
            output.stderr.len()
        )
    })?;
    Ok(CliDoorRun {
        status: output.status.code(),
        stdout,
        stderr,
    })
}

/// WHAT THE EMIT PROBE OBSERVED, as a closed partition rather than a chain of early returns.
///
/// IT IS A SEPARATE PURE FUNCTION SO ITS ARMS CAN BE DISCRIMINATED WITHOUT A BUILT COMPILER. The
/// probe's subject is a process TERMINATION plus a rendered refusal, and both are values; running a
/// ten-minute emit to find out whether a signal is admitted would make the arms untestable in
/// practice, which is how the first cut of this probe shipped with a hole in it.
#[derive(Debug)]
enum CliEmitProbeVerdict {
    /// The one admitting arm: exit 0, and the text names the declaration, carries its value, and a
    /// Rust compiler accepts it. The door rendered the fixture's module and its member's body.
    EmissionHolds { stdout_bytes: usize },
    /// The door refused with the body refusal this probe pinned before the rendering landed: the
    /// module or its member is being refused at the type-expression projection again.
    BodyRefusalReturned { locus: String },
    /// Exit 0 without all three of name, value and valid Rust. Emitting SOMETHING is not emitting
    /// this subject: an empty program exits 0, and so did the record rendering that dropped the value.
    EmittedWithoutSubstance {
        stdout_bytes: usize,
        names_declaration: bool,
        carries_value: bool,
        rust_verdict: Result<(), String>,
    },
    /// The door refused with the limitation this probe used to pin. The grounding frontier is back
    /// in front of the fixture.
    GroundingLimitationReturned { locus: String },
    /// A non-zero status that is not the one a CLI refusal takes -- 101 for a panic, say.
    UnexpectedExitCode { status: i32 },
    /// No exit status at all: killed by a signal. NOT a refusal, and the reason this partition
    /// exists -- the previous cut compared `status == Some(0)`, so a signal fell through to the
    /// stderr test, and `unwrap_or_default()` then recorded the run as `exit 0`. A process killed
    /// after printing its diagnostic would have been admitted as the expected red AND filed under a
    /// status it never took.
    TerminatedBySignal,
    /// A fully rendered refusal for any other determining reason.
    DeterminingReasonDiffers { determining: String, locus: String },
    /// Non-zero, but nothing matching the CLI's refusal contract reached stderr.
    RefusalNotRendered,
    /// The carrier's typed arm for the fixture and the stderr rendering disagree -- an emitted arm
    /// under a refusal, or a refused arm whose reason is not the rendered one. Two representations of
    /// one fact that differ are not a termination this door takes.
    CarrierContradictsRendering { carried: String, rendered: String },
    /// The pinned member refusal rendered on stderr with NO carrier on stdout. The door writes every
    /// member's arm when a member refuses, so this is the door losing its output, not the regression.
    MemberRefusalCarrierMissing { locus: String },
    /// A refusal whose stdout is neither empty nor the door's `ClosureEmission` carrier holding the
    /// fixture member's arm: bytes the door's contract does not produce.
    StdoutNotEmpty { stdout_bytes: usize },
}

/// One member's arm in the door's `ClosureEmission` carrier, as `closure_emission_json` renders it:
/// `{"module": .., "emitted": <text>}` or `{"module": .., "refused": <fatal reason>}`.
enum CliDoorMemberArm {
    Emitted(String),
    Refused(String),
}

/// Read one member's arm out of the carrier. Every way the bytes fail to be that carrier, or fail to
/// hold exactly one arm for `module`, is its own located sentence rather than a default.
fn cli_door_member_arm(stdout: &str, module: &str) -> Result<CliDoorMemberArm, String> {
    let carrier: serde_json::Value = serde_json::from_str(stdout)
        .map_err(|e| format!("stdout is not the door's ClosureEmission carrier: {e}"))?;
    let modules = carrier
        .get("modules")
        .and_then(|m| m.as_array())
        .ok_or_else(|| "the carrier has no `modules` array".to_string())?;
    let arms: Vec<&serde_json::Value> = modules
        .iter()
        .filter(|arm| arm.get("module").and_then(|m| m.as_str()) == Some(module))
        .collect();
    let [arm] = arms.as_slice() else {
        return Err(format!(
            "the carrier holds {} arms for {module}, not exactly one",
            arms.len()
        ));
    };
    // A PRESENT FIELD OF THE WRONG TYPE REFUSES: reading it as absent would let `"emitted": 5`
    // beside a `refused` string pass as a clean refusal.
    let field = |key: &str| -> Result<Option<&str>, String> {
        match arm.get(key) {
            None => Ok(None),
            Some(v) => v
                .as_str()
                .map(Some)
                .ok_or_else(|| format!("the arm for {module} carries a non-string `{key}`: {v}")),
        }
    };
    match (field("emitted")?, field("refused")?) {
        (Some(text), None) => Ok(CliDoorMemberArm::Emitted(text.to_string())),
        (None, Some(reason)) => Ok(CliDoorMemberArm::Refused(reason.to_string())),
        _ => Err(format!(
            "the arm for {module} is neither exactly `emitted` nor exactly `refused`"
        )),
    }
}

/// The modules the door's `ClosureEmission` carrier reports reading: its `members`, every entry a string.
fn cli_door_carrier_members(stdout: &str) -> Result<Vec<String>, String> {
    let carrier: serde_json::Value = serde_json::from_str(stdout)
        .map_err(|e| format!("stdout is not the door's ClosureEmission carrier: {e}"))?;
    carrier
        .get("members")
        .and_then(|m| m.as_array())
        .ok_or_else(|| "the carrier has no `members` array".to_string())?
        .iter()
        .map(|m| {
            m.as_str()
                .map(str::to_string)
                .ok_or_else(|| format!("the carrier's `members` holds a non-string entry: {m}"))
        })
        .collect()
}

/// What the CLI's refusal rendering decoded to: the determining reason and where it was located.
struct CliRefusalRendering {
    determining_reason: String,
    determining_locus: String,
}

/// THE DETERMINING REASON, READ THROUGH THE CLI'S CURRENT CONTRACT.
///
/// `v2.cli.compile_cli` renders `REFUSED: the closure did not emit; diagnostic chain: <links> |
/// FATAL AT <locus>`, and `diagnostics_fatal` folds the chain to its LAST link -- that module's
/// annotation states why: a head can be a non-fatal advisory, and the fatal is the last link.
///
/// EVERY LINK IS NOW LOCATED, AND THIS DECODER DID NOT KNOW THAT. gunbc#11965/#11985 moved the chain
/// to `lens_verdict_diagnostics_located_chain_text`, so a link is
/// `<reason> @ <locus>` (`lens_verdict_diagnostic_located_text`) rather than a bare reason. The
/// previous decoder compared the WHOLE last link against the bare constant, so a CORRECT current
/// refusal decoded as `DeterminingReasonDiffers` -- and the controls did not catch it because their
/// fixture still fed the OLD unlocated rendering. That is the designed-fixture failure
/// gunbc.design_argument::single_authority names: the claim stayed green while the world it was written against moved. The reason
/// is now split off the locus and the LOCATION IS KEPT, because where the fatal sits is the part a
/// reader needs when the pinned limitation changes.
///
/// THE WHOLE RENDERING IS REQUIRED, NOT A PREFIX OF IT. `split(" | FATAL AT").next()` succeeds when
/// the delimiter is ABSENT -- it returns the input -- so a truncated or malformed refusal would have
/// decoded as if it were complete. Each marker is located explicitly and a missing one is `None`.
fn cli_refusal_determining_reason(stderr: &str) -> Option<CliRefusalRendering> {
    // THE PREFIX MUST FRAME THE LINE, NOT MERELY OCCUR IN THE STREAM. `contains("REFUSED: ")` is a
    // presence test: a stray `REFUSED:` anywhere -- in a relayed child log, in a quoted sentence --
    // followed by an unframed chain satisfied it. The refusal is ONE LINE that STARTS with the
    // prefix, so the line is located and stripped.
    let body = stderr
        .lines()
        .find_map(|line| line.trim_start().strip_prefix(CLI_REFUSAL_PREFIX))?;
    // The whole record, in order, with every marker required rather than sought.
    let chain_and_fatal = body.trim_start().strip_prefix(CLI_EMIT_REFUSAL_HEAD)?;
    let (chain, fatal_locus) = chain_and_fatal.split_once(CLI_FATAL_AT_MARKER)?;
    // THE TAIL IS NOT DISCARDED. `split_once` gave it to us and the previous cut threw it away, so
    // `... | FATAL AT` with NOTHING after it parsed as a complete record.
    let fatal_locus = fatal_locus.trim();
    if fatal_locus.is_empty() {
        return None;
    }
    let last_link = chain.split(" -> ").last()?.trim();
    // A located link is `<reason> @ <locus>`. An unlocated one is not this contract.
    let (reason, locus) = last_link.split_once(" @ ")?;
    let locus = locus.trim();
    // THE TWO HALVES MUST AGREE. `diagnostics_fatal` picks the last link and
    // `lens_verdict_diagnostic_locus_text` renders THAT diagnostic's locus, so a record whose
    // `FATAL AT` names somewhere else is self-contradictory and is not this door's rendering --
    // whatever produced it, the probe cannot claim to have read the fatal from it.
    if locus != fatal_locus {
        return None;
    }
    Some(CliRefusalRendering {
        determining_reason: reason.trim().to_string(),
        determining_locus: locus.to_string(),
    })
}

/// THE NO-ENTRY ARM VALIDATES ITS OWN COMPLETE RECORD, and deliberately not through the chain
/// decoder.
///
/// `cli_no_entry` is a PARSE refusal: `v2_cli_run` never runs, so there is no diagnostic chain and
/// no `FATAL AT` -- the rendering is `REFUSED: <detail>` and nothing else. Routing it through the
/// emit decoder would demand markers this arm's contract does not have; testing it with
/// `contains(detail)` accepted the sentence occurring anywhere in the stream, including inside a
/// longer refusal that failed for another reason. So the prefix must FRAME the line and the detail
/// must be what that line carries.
fn cli_no_entry_refusal_framed(stderr: &str) -> bool {
    // THE COMPLETE RECORD, NOT A PREFIX OF IT. `starts_with(detail)` admitted the detail TRUNCATED
    // (nothing after it) and the detail followed by ANY continuation -- `<detail>; instead the fatal
    // is ...` would have passed while describing a different refusal. The rendered line is exactly
    // the detail, the boundary and the declared usage, so that is what is required.
    let expected =
        format!("{CLI_DOOR_REFUSAL_DETAIL}{CLI_DETAIL_USAGE_BOUNDARY}{CLI_DOOR_DECLARED_USAGE}");
    stderr.lines().any(|line| {
        line.trim_start()
            .strip_prefix(CLI_REFUSAL_PREFIX)
            .is_some_and(|body| body.trim() == expected)
    })
}

/// `rust_accepts` IS SUPPLIED so the partition stays a pure function of values: the instrument hands
/// it a real compiler check over the emitted text, and the tests hand it a stub. It is consulted only
/// on an exit 0, the one arm whose subject is emitted text.
fn adjudicate_cli_emit_probe(
    run: &CliDoorRun,
    rust_accepts: &dyn Fn(&str) -> Result<(), String>,
) -> CliEmitProbeVerdict {
    // THE TERMINATION IS DECIDED FIRST AND `None` IS ITS OWN ARM. A signal is not a refusal, and it
    // must not reach any test over the child's output: a killed process can have already printed a
    // complete, correct-looking diagnostic.
    let Some(status) = run.status else {
        return CliEmitProbeVerdict::TerminatedBySignal;
    };
    if status == 0 {
        // ALL THREE ARE READ FROM WHAT THE DOOR EMITTED FOR THE FIXTURE MODULE. stdout is the door's
        // `ClosureEmission` carrier (`v2.compiler.self_host.closure_emission`
        // `closure_emission_json`), so the text judged is the fixture member's emitted arm, never
        // the carrier around it: a carrier that merely mentions the name is not an emission of it.
        // The name alone admitted a rendering with the value dropped; the value alone admits it
        // printed anywhere; neither says the text is a program. The compiler is asked only when the
        // other two hold.
        let emitted = match cli_door_member_arm(&run.stdout, CLI_DOOR_ENTRY_MODULE) {
            Ok(CliDoorMemberArm::Emitted(text)) => text,
            Ok(CliDoorMemberArm::Refused(reason)) => {
                return CliEmitProbeVerdict::EmittedWithoutSubstance {
                    stdout_bytes: run.stdout.len(),
                    names_declaration: false,
                    carries_value: false,
                    rust_verdict: Err(format!(
                        "the carrier's arm for {CLI_DOOR_ENTRY_MODULE} is refused ({reason}) under exit 0"
                    )),
                }
            }
            Err(cause) => {
                return CliEmitProbeVerdict::EmittedWithoutSubstance {
                    stdout_bytes: run.stdout.len(),
                    names_declaration: false,
                    carries_value: false,
                    rust_verdict: Err(cause),
                }
            }
        };
        let names_declaration = emitted.contains(CLI_DOOR_EMITTED_WITNESS);
        let carries_value = emitted.contains(CLI_DOOR_EMITTED_VALUE);
        let rust_verdict = if names_declaration && carries_value {
            rust_accepts(&emitted)
        } else {
            Err("not consulted: the text lacks the declaration's name or value".to_string())
        };
        return if rust_verdict.is_ok() {
            CliEmitProbeVerdict::EmissionHolds {
                stdout_bytes: run.stdout.len(),
            }
        } else {
            CliEmitProbeVerdict::EmittedWithoutSubstance {
                stdout_bytes: run.stdout.len(),
                names_declaration,
                carries_value,
                rust_verdict,
            }
        };
    }
    // THE STATUS IS THE ONE THE CLI'S OWN EXIT AUTHORITY PRODUCES, not merely "not success". A
    // panic exits 101 and can carry plausible text on stderr; admitting it would file a crash as
    // the pinned refusal.
    if status != CLI_DOOR_REFUSAL_EXIT {
        return CliEmitProbeVerdict::UnexpectedExitCode { status };
    }
    // A REFUSAL MAY CARRY THE CARRIER, AND MAY CARRY NOTHING ELSE. A member's refusal fails the
    // process while every member's arm is still written, so a non-empty stdout on a refusal must be
    // a readable `ClosureEmission`; any other bytes there are not a termination this door takes.
    // A closure-level refusal writes nothing. The determining reason is read from stderr either way,
    // where the door renders the refused member's located chain.
    let carried_reason = if run.stdout.is_empty() {
        None
    } else {
        match cli_door_member_arm(&run.stdout, CLI_DOOR_ENTRY_MODULE) {
            Ok(CliDoorMemberArm::Refused(reason)) => Some(reason),
            Ok(CliDoorMemberArm::Emitted(_)) => {
                return CliEmitProbeVerdict::CarrierContradictsRendering {
                    carried: "emitted".to_string(),
                    rendered: cli_refusal_determining_reason(&run.stderr)
                        .map(|r| r.determining_reason)
                        .unwrap_or_default(),
                }
            }
            Err(_) => {
                return CliEmitProbeVerdict::StdoutNotEmpty {
                    stdout_bytes: run.stdout.len(),
                }
            }
        }
    };
    // THE CARRIED CAUSE IS THE TYPED ONE, AND THE RENDERING MUST AGREE WITH IT. When the door writes
    // the carrier, the fixture member's arm carries its fatal reason as a value; the stderr rendering
    // is a second representation of the same fact, so the two are required to be equal and the verdict
    // is decided from the carried reason. Trusting stderr alone would admit any refusal whose text
    // happened to render the pinned cause.
    let rendering = match cli_refusal_determining_reason(&run.stderr) {
        None => return CliEmitProbeVerdict::RefusalNotRendered,
        Some(rendering) => rendering,
    };
    match carried_reason {
        Some(carried) => {
            if carried != rendering.determining_reason {
                return CliEmitProbeVerdict::CarrierContradictsRendering {
                    carried,
                    rendered: rendering.determining_reason,
                };
            }
        }
        // A BODY REFUSAL IS A MEMBER'S REFUSAL, AND A MEMBER'S REFUSAL ARRIVES WITH THE CARRIER. By the
        // door's contract it is `CliEmitted` -- every member's arm on stdout -- plus the located chain
        // on stderr. An empty stdout beside that rendering is the door dropping its own output (the
        // shape the pre-fix main produced), so it is refused here and never read as the pinned cause.
        None if rendering.determining_reason == CLI_DOOR_EMIT_BODY_REFUSAL => {
            return CliEmitProbeVerdict::MemberRefusalCarrierMissing {
                locus: rendering.determining_locus,
            };
        }
        None => {}
    }
    match Some(rendering) {
        None => CliEmitProbeVerdict::RefusalNotRendered,
        Some(rendering) if rendering.determining_reason == CLI_DOOR_EMIT_BODY_REFUSAL => {
            CliEmitProbeVerdict::BodyRefusalReturned {
                locus: rendering.determining_locus,
            }
        }
        Some(rendering) if rendering.determining_reason == CLI_DOOR_EMIT_LIMITATION => {
            CliEmitProbeVerdict::GroundingLimitationReturned {
                locus: rendering.determining_locus,
            }
        }
        Some(rendering) => CliEmitProbeVerdict::DeterminingReasonDiffers {
            determining: rendering.determining_reason,
            locus: rendering.determining_locus,
        },
    }
}

/// One refusal sentence per non-admitting arm, so the operator is told which distinction failed.
fn cli_emit_probe_refusal(verdict: &CliEmitProbeVerdict, run: &CliDoorRun) -> String {
    match verdict {
        CliEmitProbeVerdict::EmissionHolds { .. } => String::new(),
        CliEmitProbeVerdict::BodyRefusalReturned { locus } => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorBodyRefusalReturned — the built CLI refused the \
             fixture with `{CLI_DOOR_EMIT_BODY_REFUSAL}` at {locus}. The door rendered this fixture \
             once the Rust target's rows rendered a module and its members' bodies, so the body is \
             being refused at the type-expression projection again. stderr: {}",
            run.stderr.trim()
        ),
        CliEmitProbeVerdict::EmittedWithoutSubstance {
            stdout_bytes,
            names_declaration,
            carries_value,
            rust_verdict,
        } => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorEmittedWithoutSubstance — the built CLI exited 0 \
             and wrote {stdout_bytes} byte(s), but an emission of `{CLI_DOOR_ENTRY_MODULE}` must name \
             `{CLI_DOOR_EMITTED_WITNESS}` (named={names_declaration}), carry its value \
             `{CLI_DOOR_EMITTED_VALUE}` (carried={carries_value}), and be Rust a compiler accepts \
             ({rust_verdict:?}). This is closure_emit_renders_an_arrow_without_its_body returning: \
             the door reported success over text that lost the program's substance. stdout: {}",
            run.stdout.trim()
        ),
        CliEmitProbeVerdict::GroundingLimitationReturned { locus } => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorGroundingLimitationReturned — the built CLI refused \
             the fixture with `{CLI_DOOR_EMIT_LIMITATION}` at {locus}. It emitted this fixture once \
             v2 lowered a `data` declaration to a named member and infer grounded its literal \
             payload and empty domain, so the grounding frontier has come back in front of it. \
             stderr: {}",
            run.stderr.trim()
        ),
        CliEmitProbeVerdict::UnexpectedExitCode { status } => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorUnexpectedExitCode — the built CLI exited \
             {status}, and a refusal from this door exits {CLI_DOOR_REFUSAL_EXIT}: `v2_cli_exit` \
             sends every `CliRunRefused` through `std.process` `exit_failure`, whose code is \
             `exit_code_general_error`. A different non-zero status is a crash or another \
             convention wearing a refusal's clothes. stderr: {}",
            run.stderr.trim()
        ),
        CliEmitProbeVerdict::TerminatedBySignal => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorTerminatedBySignal — the built CLI produced NO EXIT \
             STATUS, so it was killed rather than having refused. A signal is not this probe's \
             subject however complete the diagnostic on stderr looks. stderr: {}",
            run.stderr.trim()
        ),
        CliEmitProbeVerdict::DeterminingReasonDiffers { determining, locus } => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorRefusedForAnUnpinnedReason — the built CLI's \
             DETERMINING diagnostic is `{determining}` at {locus}: the door refused a fixture it \
             emits. stderr: {}",
            run.stderr.trim()
        ),
        CliEmitProbeVerdict::RefusalNotRendered => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorRefusalNotRendered — the built CLI exited {:?} \
             without the FULL refusal rendering its contract specifies: a `REFUSED: ` prefix, a \
             `diagnostic chain: ` section, a ` | FATAL AT ` delimiter, and a last link of the form \
             `<reason> @ <locus>`. A truncated or malformed render has no determining reason to \
             compare and must not be decoded as though it were complete. stderr: {}",
            run.status,
            run.stderr.trim()
        ),
        CliEmitProbeVerdict::MemberRefusalCarrierMissing { locus } => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorMemberRefusalCarrierMissing — the built CLI \
             rendered the member refusal `{CLI_DOOR_EMIT_BODY_REFUSAL}` at {locus} with an EMPTY \
             stdout; a member's refusal is written with the ClosureEmission carrier, so the door \
             dropped its own output. stderr: {}",
            run.stderr.trim()
        ),
        CliEmitProbeVerdict::CarrierContradictsRendering { carried, rendered } => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorCarrierContradictsRendering — the fixture member's \
             arm in the door's ClosureEmission carrier says `{carried}` while stderr renders the \
             determining reason `{rendered}`; one fact with two answers is refused rather than read \
             either way. stderr: {}",
            run.stderr.trim()
        ),
        CliEmitProbeVerdict::StdoutNotEmpty { stdout_bytes } => format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorRefusedWithOutput — the built CLI refused but wrote \
             {stdout_bytes} byte(s) to stdout, where it writes emitted text and nothing else. A \
             refusal carrying output is not the termination this probe pins."
        ),
    }
}

/// WALK THROUGH THE DOOR, BOTH WAYS.
///
/// WHAT THIS CLOSES. Before it, `//gunbc/instruments:v2-native-cli` emitted the CLI's closure and
/// built it, and stopped — the door compiled and nothing ever opened it. gunbc.design_argument::fail_closed names
/// that exactly: a typecheck is not a consumer, and "done" is a real consumer green BY EXECUTION
/// plus a discriminating input that goes red. `v2.test.claim.cli.v2_native_cli` executes the door's
/// FOLDS over supplied argv and a supplied ingest, which is the right subject for those claims and
/// is not this one; the inhabitance obligation beside them is that the REAL PATH runs, and the real
/// path is the built process reading real argv and real files.
///
/// FLIPPED: THE EMIT ARM ADMITS AN EMISSION AGAIN, UNDER THE STRONGER ORACLE. It was flipped on
/// 2026-09-23 to admit exit 0 plus the declaration's name, and that emission had dropped the value;
/// gunbc#12207 re-pinned it to the body refusal. The Rust target's rows now render the module and
/// its member's body, so the arm admits exit 0 only when the text names the declaration, carries its
/// value and is Rust the build's own compiler accepts, and `CLI_DOOR_EMIT_BODY_REFUSAL` is the
/// regression it reports. The paragraphs below record the probe's history as a pinned refusal.
///
/// AND THE FIRST THING IT ESTABLISHED WAS THAT THE DOOR DOES NOT EMIT, which is the point rather
/// than a disappointment. An entrypoint-execution control exists to find out what the program
/// actually does, and on its first real run it found a limitation the instrument had been silently
/// carrying: the emitted front end cannot ground a closure. The probe is enrolled around that fact
/// instead of being tuned until it passes.
///
/// WHAT THE PAIR ESTABLISHES, AND IT IS NOT WHAT AN EARLIER DRAFT OF THIS COMMENT CLAIMED. The
/// door CANNOT EMIT yet, so there is no arm here that ends in a successful emission. What the pair
/// does establish is that THE BUILT BINARY'S ENTRYPOINT EXECUTES: the `cli_no_entry` arm reaches a
/// LOCATED refusal that only this program's own `.dag` fold can produce, which means the process
/// started, read argv, parsed it, decided, rendered its own cause and set its own exit status.
/// That is the inhabitance claim `v2.test.claim.cli.v2_native_cli` cannot make, because its rows supply
/// argv and ingest rather than running the program.
///
/// TWO SPAWNS, ONE BINARY, DIFFERING IN ONE ARGUMENT. The emit probe hands the door a complete
/// argv and pins the named limitation that stops it (`CLI_DOOR_EMIT_LIMITATION`). The refusal
/// control removes ONLY `--entry` and requires `cli_no_entry`'s located sentence. One argument
/// differs, so the second arm's cause is information about THAT argument rather than about the door
/// being broken in general — and the two causes being DIFFERENT is itself the evidence that the
/// door is deciding rather than failing uniformly.
///
/// NEITHER ARM IS SATISFIED BY A NON-ZERO EXIT. A door that panicked, could not find its source
/// root, or refused for any of its other causes also exits non-zero, and admitting those would
/// green this control on a broken door. Both arms match the CAUSE, and a non-zero exit with the
/// wrong cause refuses the instrument rather than passing it.
/// THE COMPILER ORACLE FOR EMITTED TEXT: the same compiler the emitted CLI was built with, asked for
/// metadata only over the text as a library crate. Its answer is a value the adjudication reads; it
/// is invoked only when the door exits 0.
fn emitted_text_compiles_as_rust(compiler: &str, scratch: &Path, text: &str) -> Result<(), String> {
    std::fs::create_dir_all(scratch)
        .map_err(|e| format!("could not create {}: {e}", scratch.display()))?;
    let source = scratch.join("door_emission.rs");
    std::fs::write(&source, text)
        .map_err(|e| format!("could not write {}: {e}", source.display()))?;
    let output = std::process::Command::new(compiler)
        .args([
            "--edition",
            "2021",
            "--crate-type",
            "lib",
            "--emit",
            "metadata",
            "--out-dir",
        ])
        .arg(scratch)
        .arg(&source)
        .output()
        .map_err(|e| format!("could not spawn {compiler}: {e}"))?;
    if output.status.success() {
        Ok(())
    } else {
        Err(format!(
            "{compiler} refused the emitted text ({:?}): {}",
            output.status.code(),
            String::from_utf8_lossy(&output.stderr).trim()
        ))
    }
}

fn walk_cli_door(
    binary: &Path,
    workspace: &Path,
    compiler: &str,
    scratch: &Path,
) -> Result<(i64, usize, i64), String> {
    let root = workspace.join(WELL_FORMED_CONTROL_ROOT);
    if !root.is_dir() {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorControlRootAbsent — {} is not a directory, so \
             neither control has an input and a green here would describe nothing",
            root.display()
        ));
    }
    let root_arg = root.display().to_string();

    eprintln!(
        "v2-native-cli: walking the door — emit --entry {CLI_DOOR_ENTRY_MODULE} --source-root {root_arg}"
    );
    let emitted = run_cli_door(
        binary,
        &[
            "emit".to_string(),
            "--entry".to_string(),
            CLI_DOOR_ENTRY_MODULE.to_string(),
            "--source-root".to_string(),
            root_arg.clone(),
        ],
    )?;
    let rust_accepts = |text: &str| emitted_text_compiles_as_rust(compiler, scratch, text);
    let (door_exit_status, emitted_bytes) = match adjudicate_cli_emit_probe(&emitted, &rust_accepts)
    {
        CliEmitProbeVerdict::EmissionHolds { stdout_bytes } => {
            eprintln!(
                "v2-native-cli: door emitted {stdout_bytes} byte(s) of Rust naming \
                 {CLI_DOOR_EMITTED_WITNESS} and carrying {CLI_DOOR_EMITTED_VALUE}, accepted by the compiler"
            );
            (0, stdout_bytes)
        }
        other => return Err(cli_emit_probe_refusal(&other, &emitted)),
    };

    eprintln!("v2-native-cli: refusal control — the same argv with --entry removed");
    let refused = run_cli_door(
        binary,
        &[
            "emit".to_string(),
            "--source-root".to_string(),
            root_arg.clone(),
        ],
    )?;
    // THE PARSE-REFUSAL EXIT RULE. `cli_no_entry` is a `CliUsageRefused`, so it exits
    // `exit_code_misuse`; accepting any non-zero here would admit a panic or a spawn convention as
    // the located refusal this arm exists to observe.
    match refused.status {
        Some(CLI_DOOR_USAGE_REFUSAL_EXIT) => {}
        other => {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=NativeCliDoorRefusalNotDiscriminating — the built CLI \
                 exited {other:?} on an argv naming no --entry, and this door's parse refusals \
                 exit {CLI_DOOR_USAGE_REFUSAL_EXIT}. A zero accepts the argv its own `cli_no_entry` arm exists \
                 to refuse; a signal or any other status is not a refusal at all."
            ))
        }
    }
    // THE REFUSAL MUST BE THE WHOLE OUTPUT, not merely present in it. A `cli_no_entry` refusal is a
    // PARSE refusal: `v2_cli_run` never runs, so nothing is emitted and stdout is empty.
    if !refused.stdout.is_empty() {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorRefusedWithOutput — the built CLI refused the \
             no-entry argv but wrote {} byte(s) to stdout. `cli_no_entry` is decided during the \
             PARSE, before `v2_cli_run` is reached, so nothing can have been emitted; bytes there \
             mean this is not the termination this control observes.",
            refused.stdout.len()
        ));
    }
    if !cli_no_entry_refusal_framed(&refused.stderr) {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeCliDoorRefusedForAnotherReason — the built CLI exited \
             {:?} without a line FRAMED as `{CLI_REFUSAL_PREFIX}{CLI_DOOR_REFUSAL_DETAIL}...`. A \
             `contains` would accept that sentence occurring anywhere in the stream — inside a \
             longer refusal that failed for another reason, or in relayed child output — so the \
             prefix must start the line and the detail must be what that line carries. stderr: {}",
            refused.status,
            refused.stderr.trim()
        ));
    }
    // Permanent filesystem controls execute the same built CLI as the emission control. Each root is
    // spelled as the governed tree directory it stands for (`dag`), because a root is recognised by
    // that name and an argument naming no tree is refused as usage before any file is read. A panic
    // is not a typed refusal: require the acquisition refusal's status, empty stdout, and the
    // located diagnostic. The unreadable file is stored where the entry's name puts it, so the exact
    // read reaches it and the host's kind rides the refusal; the absent root names a directory that
    // is not there, so the exact read of the entry's file concludes absence for that path alone.
    let filesystem_probe = scratch.join("filesystem-door-controls");
    std::fs::create_dir_all(&filesystem_probe)
        .map_err(|e| format!("create filesystem controls: {e}"))?;
    let acquisition_refusal_frame =
        format!("{CLI_REFUSAL_PREFIX}the source roots did not yield an exact closure: ");
    for (name, bytes, expected_causes) in [
        (
            "invalid-utf8",
            Some(&[0xff_u8][..]),
            vec![
                format!("module {CLI_DOOR_ENTRY_MODULE} at "),
                "could not be read: other:".to_string(),
            ],
        ),
        (
            "absent-root",
            None,
            vec![format!("no module is stored for {CLI_DOOR_ENTRY_MODULE}")],
        ),
    ] {
        let subject = filesystem_probe.join(name).join("dag");
        if let Some(bytes) = bytes {
            let stored = subject.join("gunbc");
            std::fs::create_dir_all(&stored)
                .map_err(|e| format!("create {}: {e}", stored.display()))?;
            std::fs::write(stored.join("native_cli_door_probe.dag"), bytes)
                .map_err(|e| format!("write unreadable source: {e}"))?;
        }
        let observation = run_cli_door(
            binary,
            &[
                "emit".into(),
                "--entry".into(),
                CLI_DOOR_ENTRY_MODULE.into(),
                "--source-root".into(),
                subject.display().to_string(),
            ],
        )?;
        if observation.status != Some(CLI_DOOR_REFUSAL_EXIT)
            || !observation.stdout.is_empty()
            || !observation.stderr.lines().any(|line| {
                line.starts_with(&acquisition_refusal_frame)
                    && expected_causes.iter().all(|cause| line.contains(cause))
            })
        {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=NativeFilesystemControlFailed — {name}: status={:?} stderr={}",
                observation.status, observation.stderr));
        }
    }
    eprintln!("v2-native-cli: filesystem controls refused absent root and unreadable source with typed, located causes");
    walk_native_ingest_layout_controls(binary, workspace)?;
    walk_native_acquisition_projection_controls(binary, workspace, scratch)?;
    walk_population_controls(binary, workspace, scratch)?;
    walk_reference_controls(binary, workspace)?;
    let refusal_status = i64::from(refused.status.unwrap_or_default());
    eprintln!("v2-native-cli: door refused as cli_no_entry — exit {refusal_status}");
    Ok((door_exit_status, emitted_bytes, refusal_status))
}

/// THE LAYOUT REDS THE NATIVE DOOR IS ASKED TO EXECUTE. Claims over `v2_cli_run` supply ingest at
/// that fold; these walks are the inhabitance that a root is a governed tree's directory and that the
/// acquirer reads the entry's closure and nothing beside it -- deleting any of the fixture roots
/// makes this control fail. Three controls, each differing from the accepting one in a single fact:
///
/// - a root that is no tree's directory is refused as usage, naming the argument;
/// - two roots, each a tree's directory, emit the entry that lives in one of them, and the module the
///   OTHER root stores (which nothing requests) is absent from the emission, so a door that read
///   whatever its roots held would be told apart from one that reads the requested closure;
/// - two directories for one tree are refused as usage, because which of them stores a module would
///   otherwise be a fact of argument order.
///
/// SEED DELTA (ctrl hand-Rust receipt): extend `walk_cli_door`; no new production route and no
/// deleted scaffold. Accounted on `gunbc.source_root_eval_driver_seed_growth`
/// `source_root_eval_driver_seed_growth_justification` (lane `v1-hand-queue-drain`). Net seed is
/// this inhabitance walk over existing `run_cli_door`.
fn walk_native_ingest_layout_controls(binary: &Path, workspace: &Path) -> Result<(), String> {
    let copied = workspace.join(NATIVE_INGEST_COPIED_SINGLE_ROOT);
    let copied_dag = copied.join("dag");
    let two_dag = workspace.join(NATIVE_INGEST_TWO_ROOTS_DAG);
    let two_v2 = workspace.join(NATIVE_INGEST_TWO_ROOTS_V2);
    for (label, path) in [
        ("copied-single-root", copied.as_path()),
        ("copied-single-root-dag", copied_dag.as_path()),
        ("two-roots-dag", two_dag.as_path()),
        ("two-roots-v2", two_v2.as_path()),
    ] {
        if !path.is_dir() {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=NativeIngestLayoutRootAbsent — {label} {} is not a directory",
                path.display()
            ));
        }
    }

    let copied_obs = run_cli_door(
        binary,
        &[
            "emit".into(),
            "--entry".into(),
            "fixture.native_ingest.copied_dag".into(),
            "--source-root".into(),
            copied.display().to_string(),
        ],
    )?;
    if copied_obs.status != Some(CLI_DOOR_USAGE_REFUSAL_EXIT)
        || !copied_obs.stdout.is_empty()
        || !copied_obs
            .stderr
            .contains("source root is not a governed tree directory")
        || !copied_obs.stderr.contains(&copied.display().to_string())
    {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeIngestCopiedRootNotUnrecognized — status={:?} stderr={}",
            copied_obs.status,
            copied_obs.stderr.trim()
        ));
    }

    let emit_two_roots = |second: &Path| {
        run_cli_door(
            binary,
            &[
                "emit".into(),
                "--entry".into(),
                "test.fixture.native_ingest_two_roots_entry".into(),
                "--source-root".into(),
                two_dag.display().to_string(),
                "--source-root".into(),
                second.display().to_string(),
            ],
        )
    };
    let two_obs = emit_two_roots(&two_v2)?;
    if two_obs.status != Some(0)
        || !two_obs.stdout.contains("native_ingest_dag_entry_value")
        || two_obs.stdout.contains("native_ingest_v2_other_value")
    {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeIngestTwoRootsDidNotEmitTheRequestedClosure — status={:?} \
             stdout_bytes={} stderr={}",
            two_obs.status,
            two_obs.stdout.len(),
            two_obs.stderr.trim()
        ));
    }

    let duplicate_obs = emit_two_roots(&copied_dag)?;
    if duplicate_obs.status != Some(CLI_DOOR_USAGE_REFUSAL_EXIT)
        || !duplicate_obs.stdout.is_empty()
        || !duplicate_obs
            .stderr
            .contains("source root names a tree another --source-root already binds")
        || !duplicate_obs
            .stderr
            .contains(&copied_dag.display().to_string())
    {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeIngestDuplicateRootNotRefused — status={:?} stderr={}",
            duplicate_obs.status,
            duplicate_obs.stderr.trim()
        ));
    }
    eprintln!("v2-native-cli: native-ingest layout controls held (unrecognized copied root, two roots emit only the requested closure, two directories for one tree)");
    Ok(())
}

/// THE ACQUISITION-PROJECTION CONTROLS: WHAT A DOTTED SPELLING MEANS IS A FACT OF THE PROGRAM'S BINDERS AND
/// NEVER OF WHICH FILES THE ROOT HOLDS. Claims over `v2.compiler.module_acquisition` supply the member's text
/// and read the requests it makes; these walks are the inhabitance that the built door, over a real source
/// root, reads no file for a spelling whose head a visible binder binds -- deleting the fixture tree, or
/// letting acquisition probe `product.y` for the projection `product.y`, makes this control fail. The subject is the
/// module `product.y`, a two-segment name stored at `product/y.dag` under the root, and the two entries below it.
/// THE OBSERVATION IS THE CLOSURE THE DOOR REPORTS (the carrier's `members`: what acquisition read), not the
/// entry's emission, so the control holds whatever the entry's own verdict is and pins none:
///
/// - `projected` spells `product.y` where `product` is a parameter the function binds: a field projection, no module reference. It is
///   walked over three trees that differ only in whether `product/y.dag` is absent, malformed or well-formed;
///   the closure must be the entry alone, with the same status and the same carrier, in all three. A malformed
///   file that was read would refuse the closure; a well-formed one that was read would make it a member.
/// - `qualified` names `product.y.projection_same_named_value`, which no binder binds, so it IS a qualified
///   reference. The well-formed tree's closure holds the module and carries its declaration, and the malformed
///   tree refuses naming the file, so silence about the file in the first control is the head's binding and not
///   a door that never reads `product/y.dag`.
///
/// The scratch trees are rebuilt from the committed one on every run (a tree that kept what an earlier run
/// left could carry a second file into the closure).
///
/// SEED DELTA (ctrl hand-Rust receipt): extend `walk_cli_door`; no new production route and no deleted
/// scaffold. Accounted on `gunbc.source_root_eval_driver_seed_growth`
/// `source_root_eval_driver_seed_growth_justification` (lane `v1-hand-queue-drain`). Net seed is this
/// inhabitance walk over existing `run_cli_door`.
fn walk_native_acquisition_projection_controls(
    binary: &Path,
    workspace: &Path,
    scratch: &Path,
) -> Result<(), String> {
    let present = workspace.join(NATIVE_PROJECTION_ROOT);
    let same_named_present = present.join(NATIVE_PROJECTION_SAME_NAMED_FILE);
    if !same_named_present.is_file() {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeAcquisitionProjectionRootAbsent — {} is not a file, so the \
             projection controls have no same-named module and a green here would describe nothing",
            same_named_present.display()
        ));
    }
    let poison = workspace.join(MALFORMED_SPECIMEN_COMMITTED);
    let poison_bytes = std::fs::read(&poison).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=MalformedSpecimenUnreadable — reading {}: {e}",
            poison.display()
        )
    })?;
    let scratch_trees = scratch.join("acquisition-projection-controls");
    if scratch_trees.exists() {
        std::fs::remove_dir_all(&scratch_trees)
            .map_err(|e| format!("clearing {}: {e}", scratch_trees.display()))?;
    }
    let absent = scratch_trees.join("absent").join("dag");
    copy_directory_tree(&present, &absent)?;
    std::fs::remove_file(absent.join(NATIVE_PROJECTION_SAME_NAMED_FILE)).map_err(|e| {
        format!(
            "removing the same-named module from {}: {e}",
            absent.display()
        )
    })?;
    let malformed = scratch_trees.join("malformed").join("dag");
    copy_directory_tree(&present, &malformed)?;
    std::fs::write(
        malformed.join(NATIVE_PROJECTION_SAME_NAMED_FILE),
        poison_bytes,
    )
    .map_err(|e| {
        format!(
            "poisoning the same-named module in {}: {e}",
            malformed.display()
        )
    })?;

    let emit = |root: &Path, entry: &str| {
        run_cli_door(
            binary,
            &[
                "emit".into(),
                "--entry".into(),
                entry.into(),
                "--source-root".into(),
                root.display().to_string(),
            ],
        )
    };

    let mut projected: Option<(Option<i32>, String)> = None;
    for (label, root) in [
        ("absent", absent.as_path()),
        ("malformed", malformed.as_path()),
        ("well-formed", present.as_path()),
    ] {
        let observation = emit(root, NATIVE_PROJECTION_PROJECTED_ENTRY)?;
        let members = cli_door_carrier_members(&observation.stdout).map_err(|e| {
            format!(
                "V2-NATIVE REFUSAL cause=NativeProjectionReadSameNamedModule — the projection entry over \
                 the {label} same-named module exited {:?} without the closure carrier a closure that \
                 read nothing of `{NATIVE_PROJECTION_SAME_NAMED_MODULE}` prints: {e}; stderr={}",
                observation.status,
                observation.stderr.trim()
            )
        })?;
        if members != [NATIVE_PROJECTION_PROJECTED_ENTRY] {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=NativeProjectionReadSameNamedModule — the projection entry over \
                 the {label} same-named module reported the closure {members:?}; a projection requests no \
                 module, so the closure it reads is the entry alone"
            ));
        }
        match &projected {
            None => projected = Some((observation.status, observation.stdout)),
            Some((status, stdout))
                if *status == observation.status && *stdout == observation.stdout => {}
            Some(_) => {
                return Err(format!(
                    "V2-NATIVE REFUSAL cause=NativeProjectionVerdictDependsOnSameNamedModule — the \
                     projection entry's status or carrier over the {label} same-named module differs from \
                     the absent one, so a file the program does not mention changed what it means"
                ))
            }
        }
    }

    let referenced = emit(&present, NATIVE_PROJECTION_QUALIFIED_ENTRY)?;
    let referenced_members = cli_door_carrier_members(&referenced.stdout).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=NativeQualifiedReferenceDidNotReadNamedModule — the qualified entry \
             over the well-formed same-named module exited {:?} without the closure carrier: {e}; stderr={}",
            referenced.status,
            referenced.stderr.trim()
        )
    })?;
    let mut expected_members = vec![
        NATIVE_PROJECTION_QUALIFIED_ENTRY.to_string(),
        NATIVE_PROJECTION_SAME_NAMED_MODULE.to_string(),
    ];
    let mut reported_members = referenced_members.clone();
    expected_members.sort();
    reported_members.sort();
    let named_arm = cli_door_member_arm(&referenced.stdout, NATIVE_PROJECTION_SAME_NAMED_MODULE);
    if reported_members != expected_members
        || !matches!(&named_arm, Ok(CliDoorMemberArm::Emitted(text)) if text.contains(NATIVE_PROJECTION_SAME_NAMED_WITNESS))
    {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeQualifiedReferenceDidNotReadNamedModule — the qualified entry \
             over the well-formed same-named module reported the closure {referenced_members:?}; a qualified \
             reference reads the module it names, so the closure must hold `{NATIVE_PROJECTION_SAME_NAMED_MODULE}` \
             and carry its `{NATIVE_PROJECTION_SAME_NAMED_WITNESS}` declaration (that module's arm: {})",
            match &named_arm {
                Ok(CliDoorMemberArm::Emitted(_)) => "emitted without the declaration".to_string(),
                Ok(CliDoorMemberArm::Refused(reason)) => format!("refused {reason}"),
                Err(e) => e.clone(),
            }
        ));
    }
    let refused = emit(&malformed, NATIVE_PROJECTION_QUALIFIED_ENTRY)?;
    if refused.status != Some(CLI_DOOR_REFUSAL_EXIT)
        || !refused.stdout.is_empty()
        || !refused.stderr.contains(CLI_REFUSAL_PREFIX)
        || !refused.stderr.contains(NATIVE_PROJECTION_SAME_NAMED_FILE)
    {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeQualifiedReferenceDidNotRefuseMalformedModule — the qualified \
             entry over the malformed same-named module exited {:?} with {} stdout byte(s); a qualified \
             reference reads the module it names, so this must refuse (exit {CLI_DOOR_REFUSAL_EXIT}, empty \
             stdout, a `{CLI_REFUSAL_PREFIX}` line naming `{NATIVE_PROJECTION_SAME_NAMED_FILE}`); stderr={}",
            refused.status,
            refused.stdout.len(),
            refused.stderr.trim()
        ));
    }
    eprintln!("v2-native-cli: acquisition-projection controls held (a projection reads no module, with the same-named module absent, malformed and well-formed, and one carrier in all three; a qualified reference reads it)");
    Ok(())
}

/// Copy a directory tree, creating `to`. The projection controls derive their scratch trees from the
/// committed one with it so the three trees share every byte the control does not vary.
fn copy_directory_tree(from: &Path, to: &Path) -> Result<(), String> {
    std::fs::create_dir_all(to).map_err(|e| format!("creating {}: {e}", to.display()))?;
    let entries =
        std::fs::read_dir(from).map_err(|e| format!("reading {}: {e}", from.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("reading {}: {e}", from.display()))?;
        let target = to.join(entry.file_name());
        let kind = entry
            .file_type()
            .map_err(|e| format!("typing {}: {e}", entry.path().display()))?;
        if kind.is_dir() {
            copy_directory_tree(&entry.path(), &target)?;
        } else {
            std::fs::copy(entry.path(), &target).map_err(|e| {
                format!(
                    "copying {} to {}: {e}",
                    entry.path().display(),
                    target.display()
                )
            })?;
        }
    }
    Ok(())
}

/// THE FIRST LINES OF THE TWO POPULATION VERBS' HELD REPORTS, from `v2.compiler.source_authority`
/// `layout_verdict_text` and `v2.cli.population_verbs` `population_parse_report`. Each control reads
/// the head it owes and no more, so a report that held for a different reason cannot satisfy it.
const POPULATION_LAYOUT_HOLDS_HEAD: &str = "layout holds";
const POPULATION_PARSES_HEAD: &str = "population parses: ";
const POPULATION_PARSED_UNIT: &str = " module(s)";
const POPULATION_NOTHING_DETAIL: &str = "a parse over nothing is not a parse of zero";
/// What follows `D` in the tally every held parse report carries, declared or not
/// (`v2.cli.population_verbs` `population_parse_report`): D declared modules were met refused exactly as
/// declared by `gunbc.parse_population_refusals`, and a held report says every declared refusal was met.
const POPULATION_DECLARED_TALLY_TAIL: &str =
    " refusal(s) declared by gunbc.parse_population_refusals, each met";
/// What every located line of a declared refusal the walk never judged contains
/// (`v2.cli.population_verbs` `population_parse_unmet`).
const POPULATION_UNMET_MARKER: &str = "but the population parse never met the module";

/// The held tally is the first line. Later lines are request-key receipts
/// (`parse-verdict <TAB> …`) and are not part of the tally preimage.
fn population_tally_line(report: &str) -> &str {
    report.trim().lines().next().unwrap_or("")
}

/// The count of modules a held parse report says parsed outright (`population parses: N module(s)...`).
fn population_parsed_count(report: &str) -> Option<usize> {
    population_tally_line(report)
        .strip_prefix(POPULATION_PARSES_HEAD)?
        .split_once(POPULATION_PARSED_UNIT)?
        .0
        .parse()
        .ok()
}

/// The number of declared refusals a held parse report says it met, or `None` when it carries no tally,
/// which the verb never does: it prints the tally even when nothing is declared, so a report without one
/// is a verb that stopped reporting what it judged. A held report meets EVERY declared refusal, so this
/// is also the size of the declaration.
fn population_declared_met(report: &str) -> Option<usize> {
    population_tally_line(report)
        .strip_suffix(POPULATION_DECLARED_TALLY_TAIL)?
        .rsplit("; ")
        .next()?
        .parse()
        .ok()
}

/// The lines of a population report worth quoting in a refusal: the report of a refused layout
/// lists one line per refusal, so the whole of it would bury the control that failed.
fn population_excerpt(text: &str) -> String {
    population_excerpt_lines(text, 12)
}

// A refused population is reported by the list of its members, so the excerpt of that verdict
// carries every line (bounded only so a runaway report cannot flood a log).
fn population_excerpt_lines(text: &str, limit: usize) -> String {
    let lines: Vec<&str> = text.lines().take(limit).collect();
    format!(
        "{} (first {} line(s) of {} byte(s))",
        lines.join(" // "),
        lines.len(),
        text.len()
    )
}

fn population_argv(verb: &str, roots: &[&Path]) -> Vec<String> {
    let mut argv = vec![verb.to_string()];
    for root in roots {
        argv.push("--source-root".to_string());
        argv.push(root.display().to_string());
    }
    argv
}

/// A line of `stderr` the rendered main framed as a refusal and that carries every part in `parts`.
fn population_refusal_framed(stderr: &str, parts: &[&str]) -> bool {
    stderr.lines().any(|line| {
        line.starts_with(CLI_REFUSAL_PREFIX) && parts.iter().all(|part| line.contains(part))
    })
}

/// THE WHOLE-POPULATION VERBS, WALKED. `check-layout` and `parse-population`
/// (`v2.cli.population_verbs`) are folds over what the host handed them; claims over those folds
/// supply the observations, so these walks are the inhabitance that the BUILT binary reads real
/// directories and decides with the real verdicts -- deleting the integration makes a control here
/// fail. `check-layout` holds over the live governed roots (`dag` and `src/v2`); `parse-population` is
/// walked over the live roots by the workflow's parse-verdict steps (`gunbc.parse_verdict_restore`), and
/// over fixture roots here.
/// Every other control differs from a holding one in a single fact:
///
/// - `parse-population` over the door fixture's root refuses every declared refusal the root does not
///   hold (the declaration is an obligation on the walk) and nothing else, and over the materialized
///   malformed specimen refuses it by file; an empty root refuses (a parse over nothing is not a parse
///   of zero) and an absent root refuses instead of reading as empty;
/// - the same specimen, as the dag tree of a compile whose closure never requests it, is refused by
///   `parse-population` while that compile's verdict and emission equal the clean tree's;
/// - `check-layout` over the misplaced fixture refuses the module whose line disagrees with its
///   position and the namespace no row declares, while the door fixture, where the same module line
///   IS at its rule position, is not refused for either; both refuse the declared rows their small
///   roots do not occupy, which is the check observing the whole declared roster;
/// - a population verb takes source roots and nothing else, and an argument naming no tree is usage.
///
/// SEED DELTA (ctrl hand-Rust receipt): extend `walk_cli_door` with one inhabitance walk over the
/// existing `run_cli_door`; no new production route and no scaffold. Accounted on
/// `gunbc.source_root_eval_driver_seed_growth` `source_root_eval_driver_seed_growth_justification`
/// (lane `v1-hand-queue-drain`), with the walk above it.
fn walk_population_controls(binary: &Path, workspace: &Path, scratch: &Path) -> Result<(), String> {
    let live_dag = workspace.join("dag");
    let live_v2 = workspace.join("src/v2");
    let door_root = workspace.join(WELL_FORMED_CONTROL_ROOT);
    let misplaced_root = workspace.join(LAYOUT_CHECK_MISPLACED_ROOT);
    let copied_root = workspace.join(NATIVE_INGEST_COPIED_SINGLE_ROOT);
    let malformed_root = workspace.join(materialize_malformed_specimen(workspace)?);
    for (label, path) in [
        ("live-dag", live_dag.as_path()),
        ("live-v2", live_v2.as_path()),
        ("door", door_root.as_path()),
        ("misplaced", misplaced_root.as_path()),
        ("copied-single-root", copied_root.as_path()),
        ("malformed", malformed_root.as_path()),
    ] {
        if !path.is_dir() {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=NativePopulationControlRootAbsent — {label} {} is not a directory, \
                 so the control has no input and a green here would describe nothing",
                path.display()
            ));
        }
    }
    let probes = scratch.join("population-door-controls");
    let empty_root = probes.join("empty").join("dag");
    let absent_root = probes.join("absent").join("dag");
    if probes.exists() {
        std::fs::remove_dir_all(&probes)
            .map_err(|e| format!("clearing {}: {e}", probes.display()))?;
    }
    std::fs::create_dir_all(&empty_root)
        .map_err(|e| format!("create {}: {e}", empty_root.display()))?;

    let fail = |cause: &str, run: &CliDoorRun| -> String {
        format!(
            "V2-NATIVE REFUSAL cause={cause} — status={:?} stdout={} stderr={}",
            run.status,
            population_excerpt(&run.stdout),
            population_excerpt(&run.stderr)
        )
    };

    // `check-layout` holds over the live governed roots.
    eprintln!("v2-native-cli: population controls — check-layout over the live roots");
    let live = [live_dag.as_path(), live_v2.as_path()];
    let layout_live = run_cli_door(binary, &population_argv("check-layout", &live))?;
    if layout_live.status != Some(0)
        || !layout_live.stdout.starts_with(POPULATION_LAYOUT_HOLDS_HEAD)
    {
        return Err(fail(
            "NativeLayoutCheckDoesNotHoldOverTheLiveRoots",
            &layout_live,
        ));
    }
    // `parse-population` over the live roots is walked by the workflow's parse-verdict steps (reusing the
    // base commit's receipts on a pull request); the fixture roots below walk the verb on real directories.
    eprintln!(
        "v2-native-cli: live roots — check-layout held; parse-population walked by the workflow"
    );

    // PARSE: the door root is refused for the declaration alone, the malformed specimen is refused by file.
    let door = run_cli_door(
        binary,
        &population_argv("parse-population", &[door_root.as_path()]),
    )?;
    // THE DOOR ROOT HOLDS ONE CLEAN MODULE AND NONE OF THE DECLARED ONES, so the declaration is the only
    // thing that can refuse it: every declared refusal is a module this root does not have, one located
    // line each, and nothing else is reported (the module it holds parses).
    let door_text = door.stdout.trim();
    let door_declared_unmet = door_text
        .lines()
        .filter(|line| line.contains(POPULATION_UNMET_MARKER))
        .count();
    let door_is_only_the_unmet_declaration = !door_text.is_empty()
        && door_text
            .lines()
            .all(|line| line.contains(POPULATION_UNMET_MARKER));
    // WITH NO DECLARED REFUSAL THE DECLARATION CANNOT REFUSE THE DOOR ROOT: there is no unmet class to
    // report, so the root's one clean module parses and the verb holds with its zero tally. That is the
    // only reading in which the door root holds; the unmet-declaration
    // arm below runs whenever a class is declared; its discriminating case with a SUPPLIED roster is the claim suite
    // `v2.test.claim.cli.population_verbs` `a_walk_that_never_met_a_declared_refusal_does_not_hold`, since the built
    // binary reads only the compiled roster.
    let door_holds_with_nothing_declared = door.status == Some(0)
        && population_parsed_count(&door.stdout) == Some(1)
        && population_declared_met(&door.stdout) == Some(0);
    if !door_holds_with_nothing_declared
        && (door.status != Some(CLI_DOOR_REFUSAL_EXIT)
            || door.stdout.starts_with(POPULATION_PARSES_HEAD)
            || !door_is_only_the_unmet_declaration
            || !population_refusal_framed(
                &door.stderr,
                &[
                    "0 module(s) did not parse",
                    &format!("{door_declared_unmet} declared refusal(s) never met"),
                ],
            ))
    {
        return Err(fail(
            "NativePopulationParseDoorRootDeclarationNotUnmet",
            &door,
        ));
    }
    let malformed = run_cli_door(
        binary,
        &population_argv("parse-population", &[malformed_root.as_path()]),
    )?;
    if malformed.status != Some(CLI_DOOR_REFUSAL_EXIT)
        || malformed.stdout.starts_with(POPULATION_PARSES_HEAD)
        || !malformed
            .stdout
            .lines()
            .any(|line| line.starts_with("dag:gunbc/malformed_specimen.dag: "))
        || !population_refusal_framed(&malformed.stderr, &["1 module(s) did not parse"])
    {
        return Err(fail(
            "NativePopulationParseMalformedSpecimenNotRefusedByFile",
            &malformed,
        ));
    }
    // A MODULE NO REQUEST NAMES FAILS THE POPULATION AND CHANGES NOTHING ABOUT A COMPILE. The malformed
    // specimen's root is the dag tree of a compile whose closure (a v2 entry importing nothing) never asks
    // for it: the emission must be the one a clean dag tree gives, so the specimen is neither read into
    // the verdict nor into the output, while the population parse over the same two roots still refuses it
    // by file. Reading it would change the verdict, because the acquirer refuses a read nothing requested.
    // The v2 member sits in a declared namespace (`v2.native_lane_fixture`): a member whose namespace has no
    // `gunbc.source_layout` row refuses at enumeration (`v2.compiler.module_acquisition`
    // `bound_modules_admitted`) before any parse, which would mask the parse refusal this control reads.
    let outside_two_v2 = workspace.join(NATIVE_INGEST_TWO_ROOTS_V2);
    let outside_clean_dag = workspace.join(NATIVE_INGEST_TWO_ROOTS_DAG);
    let emit_v2_entry = |dag_root: &Path| {
        run_cli_door(
            binary,
            &[
                "emit".to_string(),
                "--entry".to_string(),
                "v2.native_lane_fixture.two_roots_other".to_string(),
                "--source-root".to_string(),
                dag_root.display().to_string(),
                "--source-root".to_string(),
                outside_two_v2.display().to_string(),
            ],
        )
    };
    let outside_clean = emit_v2_entry(&outside_clean_dag)?;
    let outside_poisoned = emit_v2_entry(&malformed_root)?;
    if outside_clean.status != Some(0)
        || !outside_clean
            .stdout
            .contains("native_ingest_v2_other_value")
        || outside_poisoned.status != outside_clean.status
        || outside_poisoned.stdout != outside_clean.stdout
    {
        return Err(fail(
            "NativeMalformedModuleOutsideTheClosureChangedTheCompile",
            &outside_poisoned,
        ));
    }
    let outside_parse = run_cli_door(
        binary,
        &population_argv(
            "parse-population",
            &[malformed_root.as_path(), outside_two_v2.as_path()],
        ),
    )?;
    if outside_parse.status != Some(CLI_DOOR_REFUSAL_EXIT)
        || !outside_parse
            .stdout
            .lines()
            .any(|line| line.starts_with("dag:gunbc/malformed_specimen.dag: "))
        || !population_refusal_framed(&outside_parse.stderr, &["1 module(s) did not parse"])
    {
        return Err(fail(
            "NativeMalformedModuleOutsideTheClosureNotRefusedByTheParse",
            &outside_parse,
        ));
    }
    let empty = run_cli_door(
        binary,
        &population_argv("parse-population", &[empty_root.as_path()]),
    )?;
    if empty.status != Some(CLI_DOOR_REFUSAL_EXIT)
        || !population_refusal_framed(&empty.stderr, &[POPULATION_NOTHING_DETAIL])
    {
        return Err(fail("NativePopulationParseEmptyRootNotRefused", &empty));
    }
    for verb in ["parse-population", "check-layout"] {
        let absent = run_cli_door(binary, &population_argv(verb, &[absent_root.as_path()]))?;
        if absent.status != Some(CLI_DOOR_REFUSAL_EXIT)
            || absent.stdout.starts_with(POPULATION_PARSES_HEAD)
            || absent.stdout.starts_with(POPULATION_LAYOUT_HOLDS_HEAD)
            || !absent.stdout.contains(&absent_root.display().to_string())
            || !absent
                .stderr
                .lines()
                .any(|line| line.starts_with(CLI_REFUSAL_PREFIX))
        {
            return Err(fail("NativePopulationAbsentRootNotRefused", &absent));
        }
    }

    // LAYOUT: the misplaced fixture is refused by file; the door fixture, whose module line is at its
    // rule position, is refused for neither fact.
    let misplaced = run_cli_door(
        binary,
        &population_argv("check-layout", &[misplaced_root.as_path()]),
    )?;
    let misplaced_line = "dag:gunbc/misplaced.dag: declares module gunbc.native_cli_door_probe, \
                          whose rule position is dag:gunbc/native_cli_door_probe.dag";
    if misplaced.status != Some(CLI_DOOR_REFUSAL_EXIT)
        || !misplaced.stdout.lines().any(|line| line == misplaced_line)
        || !misplaced.stdout.lines().any(|line| {
            line.starts_with("dag:undeclared_probe/member.dag: ")
                && line.contains("has no declared row")
        })
    {
        return Err(fail(
            "NativeLayoutCheckMisplacementNotRefusedByFile",
            &misplaced,
        ));
    }
    let placed = run_cli_door(
        binary,
        &population_argv("check-layout", &[door_root.as_path()]),
    )?;
    if placed.status != Some(CLI_DOOR_REFUSAL_EXIT)
        || placed.stdout.contains("whose rule position is")
        || placed.stdout.contains("has no declared row")
        || placed.stdout.contains("namespace gunbc is declared but")
        || !placed
            .stdout
            .contains("is declared but no governed file holds a module in it")
    {
        return Err(fail(
            "NativeLayoutCheckPlacedFixtureRefusedForTheWrongFact",
            &placed,
        ));
    }

    // USAGE: a population verb takes source roots, at least one, each a governed tree directory.
    let no_roots = run_cli_door(binary, &["check-layout".to_string()])?;
    if no_roots.status != Some(CLI_DOOR_USAGE_REFUSAL_EXIT)
        || !no_roots.stdout.is_empty()
        || !population_refusal_framed(
            &no_roots.stderr,
            &["check-layout needs at least one source root"],
        )
    {
        return Err(fail("NativePopulationVerbWithoutRootsNotUsage", &no_roots));
    }
    let with_entry = run_cli_door(
        binary,
        &[
            "parse-population".to_string(),
            "--entry".to_string(),
            CLI_DOOR_ENTRY_MODULE.to_string(),
            "--source-root".to_string(),
            door_root.display().to_string(),
        ],
    )?;
    if with_entry.status != Some(CLI_DOOR_USAGE_REFUSAL_EXIT)
        || !with_entry.stdout.is_empty()
        || !population_refusal_framed(&with_entry.stderr, &["unknown option --entry"])
    {
        return Err(fail("NativePopulationVerbTookAnEntry", &with_entry));
    }
    let unrecognized = run_cli_door(
        binary,
        &population_argv("check-layout", &[copied_root.as_path()]),
    )?;
    if unrecognized.status != Some(CLI_DOOR_USAGE_REFUSAL_EXIT)
        || !unrecognized.stdout.is_empty()
        || !unrecognized
            .stderr
            .contains("source root is not a governed tree directory")
        || !unrecognized
            .stderr
            .contains(&copied_root.display().to_string())
    {
        return Err(fail(
            "NativePopulationVerbUnrecognizedRootNotUsage",
            &unrecognized,
        ));
    }
    eprintln!(
        "v2-native-cli: population controls held (check-layout holds over the live roots; door root parses one module, \
         the malformed specimen and an empty or absent root refuse, and a malformed module outside a compile's \
         closure refuses the parse and leaves the compile unchanged; misplaced and undeclared files are \
         refused by file; usage refusals)"
    );
    Ok(())
}

const REFERENCE_CHECK_HOLDS_ROOT: &str = "fixtures/annotation_reference_holds/dag";
const REFERENCE_CHECK_REFUSED_ROOT: &str = "fixtures/annotation_reference_refused/dag";
/// `v2.cli.reference_check` `reference_check_holds_head` / `reference_check_refused_head`.
const REFERENCE_CHECK_HOLDS_HEAD: &str = "references resolve:";
const REFERENCE_CHECK_REFUSED_HEAD: &str = "references refused:";

/// THE MARKED-REFERENCE CHECK, WALKED. `check-references` (`v2.cli.reference_check`) reads every module
/// under the bound trees, extracts the hashtag markers (`#module.path::decl`, the one grammar of
/// `std.annotation_reference`) from their annotations and resolves each in
/// the context built from the cited modules. The claims over that fold
/// (`v2.test.claim.cli.reference_check`) run it on the interpreter; these walks are the inhabitance on
/// the BUILT binary, and the first is the check itself:
///
/// - over the live governed roots (`dag`, `src/v2`) it holds, so every marked reference on the subject
///   revision resolves -- this is the verdict the required job carries;
/// - over the holding fixture it holds with every marker resolved (a field, a function, a relay hop);
/// - over the refusing fixture it refuses, and each marker's own finding is on stdout: no such
///   declaration, no such field, a cited module that does not read, a contested name, an unsupported
///   type parameter and a malformed coordinate.
///
/// SEED DELTA (ctrl hand-Rust receipt): one more inhabitance walk over the existing `run_cli_door`; no
/// new production route. Accounted on `gunbc.source_root_eval_driver_seed_growth`
/// `source_root_eval_driver_seed_growth_justification` with the walks above it.
fn walk_reference_controls(binary: &Path, workspace: &Path) -> Result<(), String> {
    let live_dag = workspace.join("dag");
    let live_v2 = workspace.join("src/v2");
    let holds_root = workspace.join(REFERENCE_CHECK_HOLDS_ROOT);
    let refused_root = workspace.join(REFERENCE_CHECK_REFUSED_ROOT);
    for (label, path) in [
        ("holds", holds_root.as_path()),
        ("refused", refused_root.as_path()),
    ] {
        if !path.is_dir() {
            return Err(format!(
                "V2-NATIVE REFUSAL cause=NativeReferenceControlRootAbsent — {label} {} is not a directory",
                path.display()
            ));
        }
    }
    let fail = |cause: &str, run: &CliDoorRun| -> String {
        format!(
            "V2-NATIVE REFUSAL cause={cause} — status={:?} stdout={} stderr={}",
            run.status,
            population_excerpt_lines(&run.stdout, 40),
            population_excerpt(&run.stderr)
        )
    };

    eprintln!("v2-native-cli: reference controls — check-references over the live roots");
    let live = run_cli_door(
        binary,
        &population_argv("check-references", &[live_dag.as_path(), live_v2.as_path()]),
    )?;
    if live.status != Some(0) || !live.stdout.starts_with(REFERENCE_CHECK_HOLDS_HEAD) {
        return Err(fail(
            "NativeMarkedReferenceDoesNotResolveOnTheLiveRoots",
            &live,
        ));
    }
    eprintln!(
        "v2-native-cli: live roots — {}",
        live.stdout.lines().next().unwrap_or("")
    );

    let holds = run_cli_door(
        binary,
        &population_argv("check-references", &[holds_root.as_path()]),
    )?;
    if holds.status != Some(0)
        || !holds.stdout.starts_with(REFERENCE_CHECK_HOLDS_HEAD)
        || !holds.stdout.contains("6 marked reference(s), 6 resolved")
    {
        return Err(fail("NativeReferenceHoldingFixtureDidNotHold", &holds));
    }

    let refused = run_cli_door(
        binary,
        &population_argv("check-references", &[refused_root.as_path()]),
    )?;
    let expected = [
        "6 marked reference(s), 1 resolved",
        "#gunbc.annotation_reference_home::NoSuchDeclaration: no such declaration",
        "#gunbc.annotation_reference_home::AnnotationReferenceHome::no_such_field: the declaration has no such field",
        "#gunbc.annotation_reference_no_such_module::Anything: cited module not read:",
        "#gunbc.annotation_reference_contested::AnnotationReferenceTwin: contested between",
        "#gunbc.annotation_reference_home::AnnotationReferenceBox::<T>: UnsupportedTarget",
        "#gunbc.annotation_reference_home: malformed coordinate",
    ];
    if refused.status != Some(CLI_DOOR_REFUSAL_EXIT)
        || !refused.stdout.starts_with(REFERENCE_CHECK_REFUSED_HEAD)
        || !expected
            .iter()
            .all(|fragment| refused.stdout.contains(fragment))
    {
        return Err(fail(
            "NativeReferenceRefusingFixtureNotRefusedPerMarker",
            &refused,
        ));
    }
    eprintln!(
        "v2-native-cli: reference controls held (live roots resolve; holding fixture resolves every marker; \
         refusing fixture refuses each broken marker with its own finding)"
    );
    Ok(())
}

const PARSE_COMPILER_ENTRY: &str = "src/v2/compiler/member_parse.dag";

fn feed_identity_file(hasher: &mut sha2::Sha256, rel: &str, bytes: &[u8]) {
    use sha2::Digest;
    hasher.update(rel.as_bytes());
    hasher.update([0u8]);
    hasher.update((bytes.len() as u64).to_le_bytes());
    hasher.update(bytes);
}

/// Module `a.b.c` is stored at `<root(a)>/b/c.dag` (`gunbc.source_layout`: `v2` under `src/v2`,
/// every other top-level namespace under `dag/`), so the name is read from the path, never from
/// the file's text. Its one consumer is `parse_compiler_identity_digest` below.
pub(super) fn dag_module_name_from_path(rel: &str) -> Option<String> {
    let (prefix, rest) = match rel.strip_prefix("src/v2/") {
        Some(rest) => (Some("v2"), rest),
        None => (None, rel.strip_prefix("dag/")?),
    };
    let stem = rest.strip_suffix(".dag")?;
    if stem.is_empty() {
        return None;
    }
    let dotted = stem.replace('/', ".");
    Some(match prefix {
        Some(p) => format!("{p}.{dotted}"),
        None => dotted,
    })
}

/// Retain, in path order, the source bytes of every module the entry reaches, by the closure the
/// loaders share (`import_closure_dag_files`: imports and references).
fn parse_compiler_sources(
    workspace: &Path,
    source_roots: &[String],
    entry: &str,
) -> Result<std::collections::BTreeMap<String, Vec<u8>>, String> {
    let roots: Vec<PathBuf> = super::pool_roots_abs(source_roots)
        .into_iter()
        .map(PathBuf::from)
        .collect();
    let closure = super::entry_resolve::import_closure_dag_files(workspace, &roots, &[entry])
        .map_err(|e| format!("V2-NATIVE REFUSAL cause=IdentityUnknown: parse closure: {e}"))?;
    if closure.len() <= 1 {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=IdentityUnknown: {entry} reaches no other module"
        ));
    }
    let mut sources = std::collections::BTreeMap::new();
    for rel in closure {
        let path = workspace.join(&rel);
        let bytes = std::fs::read(&path).map_err(|e| {
            format!(
                "V2-NATIVE REFUSAL cause=IdentityUnknown: read parse-closure source {}: {e}",
                path.display()
            )
        })?;
        super::demand_acquire::read_set_record("file", &rel);
        sources.insert(rel, bytes);
    }
    Ok(sources)
}

/// The identity of the per-file parse answer this run emitted. The fresh build and the admitted
/// product hit both call this.
fn parse_compiler_identity(
    source_roots: &[String],
    workspace: &Path,
    emitted: &super::EmittedWorkspace,
    rustc_identity: &str,
) -> Result<String, String> {
    let sources = parse_compiler_sources(workspace, source_roots, PARSE_COMPILER_ENTRY)?;
    let cargo = super::emitted_closure_compile_host::probe_resolved_cargo_binary();
    parse_compiler_identity_digest(&sources, emitted, &cargo, rustc_identity)
}

/// Hash the sources and their emitted Rust, then what those modules are built with, the build
/// configuration and the toolchain.
fn parse_compiler_identity_digest(
    sources: &std::collections::BTreeMap<String, Vec<u8>>,
    emitted: &super::EmittedWorkspace,
    cargo: &str,
    rustc_identity: &str,
) -> Result<String, String> {
    use sha2::Digest;
    let unknown = |cause: String| format!("V2-NATIVE REFUSAL cause=IdentityUnknown: {cause}");
    let mut hasher = sha2::Sha256::new();
    let mut modules = std::collections::BTreeSet::new();
    for (rel, bytes) in sources {
        feed_identity_file(&mut hasher, rel, bytes);
        let module_name = dag_module_name_from_path(rel)
            .ok_or_else(|| unknown(format!("{rel} is outside the source layout")))?;
        let module = crate::gunbc_rust_emitted_edge::rust_module_emit_filename(module_name);
        let want = format!("{module}.rs");
        modules.insert(module);
        let emitted_rel = emitted
            .files
            .iter()
            .find(|p| Path::new(p).file_name().is_some_and(|n| n == want.as_str()))
            .ok_or_else(|| unknown(format!("no emitted Rust {want} for {rel}")))?;
        let emitted_path = emitted.root.join(emitted_rel);
        let emitted_bytes = std::fs::read(&emitted_path)
            .map_err(|e| unknown(format!("read {}: {e}", emitted_path.display())))?;
        feed_identity_file(&mut hasher, emitted_rel, &emitted_bytes);
    }
    let built_with = super::emitted_crate_workspace_host::emitted_build_inputs(emitted, &modules)
        .map_err(unknown)?;
    for (name, content) in &built_with {
        feed_identity_file(&mut hasher, name, content.as_bytes());
    }
    let build_configuration =
        super::emitted_closure_compile_host::probe_build_configuration_for_key(&emitted.root)
            .map_err(unknown)?;
    feed_identity_file(
        &mut hasher,
        "build_configuration",
        build_configuration.as_bytes(),
    );
    let toolchain = super::emitted_closure_compile_host::toolchain_axis_from_cargo(
        cargo,
        &emitted.root,
        rustc_identity,
    )
    .map_err(unknown)?;
    feed_identity_file(&mut hasher, "toolchain", toolchain.as_bytes());
    Ok(format!("{:x}", hasher.finalize()))
}

/// Basename of the publisher copy. YAML interpolates `${{ runner.temp }}/` + this name;
/// keep_generation_one_executable writes that path when RUNNER_TEMP is set. No glob.
const PARSE_VERDICT_GENERATION_ONE_BASENAME: &str = "v2-native-cli-gen-one";

/// When Actions set `GITHUB_OUTPUT`, bind compiler_identity for the receipts cache key
/// and `--compiler`. The binary path is the fixed RUNNER_TEMP basename, not an output.
fn write_parse_verdict_github_outputs(parse_compiler_identity: &str) -> Result<(), String> {
    if parse_compiler_identity.is_empty() {
        return Ok(());
    }
    let Ok(path) = std::env::var("GITHUB_OUTPUT") else {
        return Ok(());
    };
    if path.is_empty() {
        return Ok(());
    }
    use std::io::Write;
    let mut f = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
        .map_err(|e| format!("V2-NATIVE REFUSAL cause=GithubOutputUnwritable — {path}: {e}"))?;
    writeln!(f, "compiler_identity={parse_compiler_identity}")
        .map_err(|e| format!("V2-NATIVE REFUSAL cause=GithubOutputUnwritable — {path}: {e}"))?;
    Ok(())
}

/// THE GENERATION-ONE EXECUTABLE OUTLIVES THE RUN, because generation two is that executable
/// emitting `v2.compiler.source_root_eval` and nothing else may stand in for it. The probe root is NOT
/// retained: once the executable is copied out and its copy re-hashes to the identity the run
/// recorded, the root and its per-run cargo target dir have no further consumer, so it drops as
/// `PrivateProbeRoot` is designed to. The copy is named by its own sha256, so the path names the
/// bytes that ran, and the printed line carries the closure and seed identities beside it so the
/// provenance is one record. Declared at `gunbc.gen_one_executable_keep_seed_growth`; it
/// dissolves when the door writes its own crate.
fn keep_generation_one_executable(prepared: &EmittedPreparation) -> Result<PathBuf, String> {
    let base = prepared
        ._probe_root
        .path()
        .parent()
        .ok_or_else(|| {
            format!(
                "V2-NATIVE REFUSAL cause=GenOneExecutableNotKept — probe root {} has no parent",
                prepared._probe_root.display()
            )
        })?
        .to_path_buf();
    let kept = base.join(format!(
        "v2-native-cli-gen-one-{}",
        prepared.binary_identity
    ));
    std::fs::copy(&prepared.binary_path, &kept).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=GenOneExecutableNotKept — copy {} -> {}: {e}",
            prepared.binary_path.display(),
            kept.display()
        )
    })?;
    if sha256_file(&kept)? != prepared.binary_identity {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=GenOneExecutableNotKept — {} does not hash to {}",
            kept.display(),
            prepared.binary_identity
        ));
    }
    eprintln!(
        "v2-native-cli: generation-one executable kept path={} binary_sha256={} closure_identity={} seed_sha256={}",
        kept.display(),
        prepared.binary_identity,
        prepared.closure_identity,
        prepared.seed_identity
    );
    let identity_path = PathBuf::from(format!("{}.closure_identity", kept.display()));
    std::fs::write(&identity_path, prepared.closure_identity.as_bytes()).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=GenOneExecutableNotKept — write {}: {e}",
            identity_path.display()
        )
    })?;
    if !prepared.parse_compiler_identity.is_empty() {
        let parse_identity_path =
            PathBuf::from(format!("{}.parse_compiler_identity", kept.display()));
        std::fs::write(
            &parse_identity_path,
            prepared.parse_compiler_identity.as_bytes(),
        )
        .map_err(|e| {
            format!(
                "V2-NATIVE REFUSAL cause=GenOneExecutableNotKept — write {}: {e}",
                parse_identity_path.display()
            )
        })?;
    }
    if let Ok(runner_temp) = std::env::var("RUNNER_TEMP") {
        if !runner_temp.is_empty() {
            let publisher =
                std::path::Path::new(&runner_temp).join(PARSE_VERDICT_GENERATION_ONE_BASENAME);
            std::fs::copy(&kept, &publisher).map_err(|e| {
                format!(
                    "V2-NATIVE REFUSAL cause=GenOneExecutableNotKept — copy {} -> {}: {e}",
                    kept.display(),
                    publisher.display()
                )
            })?;
            if sha256_file(&publisher)? != prepared.binary_identity {
                return Err(format!(
                    "V2-NATIVE REFUSAL cause=GenOneExecutableNotKept — {} does not hash to {}",
                    publisher.display(),
                    prepared.binary_identity
                ));
            }
        }
    }
    Ok(kept)
}

pub fn run_v2_native_cli(source_roots: &[String]) -> Result<V2NativeCliHeld, String> {
    let started = std::time::Instant::now();
    eprintln!(
        "v2-native-cli: v1 -> v2 — seed emits {V2_NATIVE_CLI_ENTRY}, assembles the crate, and builds it"
    );
    let prepared = prepare_emitted_compiler_for_entry(
        source_roots,
        V2_NATIVE_CLI_ENTRY,
        ServedSource::RequiredSharedOnly,
    )?;
    // THE CLI USABLE-HIT DECISION, BOUND TO THIS CONSUMING OPERATION (not the entry). This consumer is the
    // one that PUBLISHES the gated parse-compiler identity; a restored candidate carries none this run can
    // establish (see the finding at `native_hit_product_from_preparation`), so it must NOT publish a hit it
    // cannot verify — the decision refuses the restored candidate and requests fresh production, BEFORE the
    // live door runs and before `write_parse_verdict_github_outputs`. The emit-only consumer
    // (`run_v2_native_cli_emit`) runs the SAME restored candidate: it publishes no identity, so a hit is
    // enough for it. The decision is reached through `native_hit_consumer_refusal`, the single surface the
    // executed controls drive (gunbc.design_argument::witness_one_interface).
    if let Some(refusal) = cli_product_hit_refusal(&prepared) {
        return Err(refusal);
    }
    let wall_s = started.elapsed().as_secs();
    eprintln!(
        "v2-native-cli: emit and build completed — exit_status={} warning_count={} wall_s={wall_s}",
        prepared.build.exit_status, prepared.build.warning_count,
    );
    // THE ENTRYPOINT EXECUTES, OR THE SUBJECT WAS NEVER REACHED. A refusal from the walk is a
    // `SubjectUnreached` at the instrument seam for the same reason a refusal from the preparation
    // is: the door failing to spawn, to find its control root or to emit says the observation could
    // not be taken, which is a different termination from the build having reported non-zero
    // counters. The one arm that is deliberately NOT a "did not hold" is the refusal control going
    // green — a door that accepts everything is a broken instrument, not a broken build.
    let (door_exit_status, door_emitted_bytes, door_refusal_exit_status) = walk_cli_door(
        &prepared.binary_path,
        &super::process_workspace_root(),
        &prepared.build.compiler_path,
        &prepared
            ._probe_root
            .target_dir()
            .join("cli_door_emission_check"),
    )?;
    let generation_one_executable = keep_generation_one_executable(&prepared)?;
    write_parse_verdict_github_outputs(&prepared.parse_compiler_identity)?;
    // The counters are carried and not adjudicated here, on the same rule `run_self_host` follows:
    // a non-clean build is an observation that did not hold, a refusal above is the subject never
    // having been reached, and the instrument seam is the one place that knows the difference.
    Ok(V2NativeCliHeld {
        closure_identity: prepared.closure_identity,
        binary_identity: prepared.binary_identity,
        seed_identity: prepared.seed_identity,
        exit_status: prepared.build.exit_status,
        warning_count: prepared.build.warning_count,
        warning_headers: prepared.build.warning_headers.clone(),
        door_exit_status,
        door_emitted_bytes: door_emitted_bytes as i64,
        door_refusal_exit_status,
        generation_one_executable: generation_one_executable.display().to_string(),
    })
}

/// ONE `emit --entry <module>` RUN OF THE NATIVE v2 CLI PER MODULE, over a CLI prepared once. The
/// caller reads each module's own refusal out of the JSON; this carries status and both streams
/// unjudged (`gunbc.cardinality_realization_seed_growth`).
pub fn run_v2_native_cli_emit(
    source_roots: &[String],
    entries: &[String],
) -> Result<Vec<(String, Option<i32>, String, String)>, String> {
    let prepared = prepare_emitted_compiler_for_entry(
        source_roots,
        V2_NATIVE_CLI_ENTRY,
        ServedSource::PerHostProbe,
    )?;
    // THE EMIT-ONLY / PROGRAM-RUN OPERATION: it consumes the emitted results of running the program and
    // publishes NO parse identity, so a verified, executable restored candidate is USABLE here — the same
    // preparation the CLI-product operation refuses is admitted. Bound to the consuming operation, not the
    // entry (gunbc.design_argument::witness_one_interface: the executed controls drive this same
    // `native_program_hit_refusal`). The only thing that stops it is no executable to run.
    if let Some(refusal) = native_program_hit_refusal(&prepared) {
        return Err(refusal);
    }
    let mut runs = Vec::new();
    for entry in entries {
        let mut args = vec!["emit".to_string(), "--entry".to_string(), entry.clone()];
        for root in source_roots {
            args.push("--source-root".to_string());
            args.push(root.clone());
        }
        let run = run_cli_door(&prepared.binary_path, &args)?;
        runs.push((entry.clone(), run.status, run.stdout, run.stderr));
    }
    Ok(runs)
}

/// ONE RUN OF A `std.compiler_entry` `NativeClaimDriver` PROGRAM, as the observation the reader
/// needs and nothing it decides. `gunbc.native_claim_program` `native_claim_program_standing` reads
/// `stdout` and `status` and answers held / not held / no observation; this struct carries them
/// there unjudged. `status` is `None` when the process ended on a signal, which the reader receives
/// as a negative status and treats as no observation.
pub struct NativeClaimProgramRun {
    pub closure_identity: String,
    pub binary_identity: String,
    pub seed_identity: String,
    pub warning_count: i64,
    pub status: Option<i32>,
    pub child_wall: std::time::Duration,
    pub deadline: std::time::Duration,
    pub stdout: String,
    pub stderr: String,
}

/// Child wait under the binding's `std.measure` Millisecond deadline
/// (`gunbc.target_binding` `NativeClaimProgramProducer.deadline`). Expiry kills the child and does
/// not carry stdout: a partial report is not an observation of the cases.
pub enum NativeClaimProgramAttempt {
    Completed(NativeClaimProgramRun),
    DeadlineExceeded {
        entry: String,
        budget: std::time::Duration,
        elapsed: std::time::Duration,
        closure_identity: String,
        binary_identity: String,
        seed_identity: String,
        warning_count: i64,
    },
}

/// EMIT, BUILD AND RUN ONE `NativeClaimDriver` ENTRY. The emission and build are the preparation
/// every native route already uses (`prepare_emitted_compiler_for_entry`), so there is one answer to
/// what "the emitted program" is; the one thing added is spawning it, waiting up to `deadline`, and
/// keeping what it wrote if it exits in time. A refusal here -- emission refused, build failed,
/// spawn failed -- is the subject never having been reached, and the caller reports it as such
/// rather than as a case that did not hold. Deadline expiry is a completed observation that the
/// bound did not hold (caller maps to exit 1), not a subject-unreached refusal.
pub fn run_native_claim_program(
    source_roots: &[String],
    entry: &str,
    deadline: std::time::Duration,
) -> Result<NativeClaimProgramAttempt, PreparationRefusal> {
    let prepared =
        prepare_emitted_compiler_for_entry(source_roots, entry, ServedSource::PerHostProbe)?;
    eprintln!(
        "native-claim: {entry} built (closure {}) -- running {} deadline_ms={}",
        prepared.closure_identity,
        prepared.binary_path.display(),
        deadline.as_millis()
    );
    let mut child = std::process::Command::new(&prepared.binary_path)
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|cause| {
            format!("NATIVE-CLAIM REFUSAL cause=SpawnFailed entry={entry} — {cause}")
        })?;
    // Drain both pipes on reader threads while the deadline loop waits. `.output()` used to
    // do this; polling `try_wait` with unread pipes deadlocks once a child fills ~64 KiB and
    // then looks like a hang (review 78857).
    let stdout_pipe = child
        .stdout
        .take()
        .ok_or_else(|| format!("NATIVE-CLAIM REFUSAL cause=StdoutPipeMissing entry={entry}"))?;
    let stderr_pipe = child
        .stderr
        .take()
        .ok_or_else(|| format!("NATIVE-CLAIM REFUSAL cause=StderrPipeMissing entry={entry}"))?;
    let stdout_join = std::thread::spawn(move || {
        let mut pipe = stdout_pipe;
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut pipe, &mut buf).map(|_| buf)
    });
    let stderr_join = std::thread::spawn(move || {
        let mut pipe = stderr_pipe;
        let mut buf = Vec::new();
        std::io::Read::read_to_end(&mut pipe, &mut buf).map(|_| buf)
    });
    let started = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status,
            Ok(None) if started.elapsed() < deadline => {
                std::thread::sleep(std::time::Duration::from_millis(20))
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                let _ = stdout_join.join();
                let _ = stderr_join.join();
                return Ok(NativeClaimProgramAttempt::DeadlineExceeded {
                    entry: entry.to_string(),
                    budget: deadline,
                    elapsed: started.elapsed(),
                    closure_identity: prepared.closure_identity,
                    binary_identity: prepared.binary_identity,
                    seed_identity: prepared.seed_identity,
                    warning_count: prepared.build.warning_count,
                });
            }
            Err(cause) => {
                let _ = child.kill();
                let _ = stdout_join.join();
                let _ = stderr_join.join();
                return Err(PreparationRefusal::from(format!(
                    "NATIVE-CLAIM REFUSAL cause=WaitFailed entry={entry} — {cause}"
                )));
            }
        }
    };
    let stdout = stdout_join
        .join()
        .map_err(|_| format!("NATIVE-CLAIM REFUSAL cause=StdoutDrainPanicked entry={entry}"))?
        .map_err(|cause| {
            format!("NATIVE-CLAIM REFUSAL cause=StdoutDrainFailed entry={entry} — {cause}")
        })?;
    let stderr = stderr_join
        .join()
        .map_err(|_| format!("NATIVE-CLAIM REFUSAL cause=StderrDrainPanicked entry={entry}"))?
        .map_err(|cause| {
            format!("NATIVE-CLAIM REFUSAL cause=StderrDrainFailed entry={entry} — {cause}")
        })?;
    Ok(NativeClaimProgramAttempt::Completed(
        NativeClaimProgramRun {
            closure_identity: prepared.closure_identity,
            binary_identity: prepared.binary_identity,
            seed_identity: prepared.seed_identity,
            warning_count: prepared.build.warning_count,
            status: status.code(),
            child_wall: started.elapsed(),
            deadline,
            stdout: String::from_utf8_lossy(&stdout).into_owned(),
            stderr: String::from_utf8_lossy(&stderr).into_owned(),
        },
    ))
}

/// ONE RUN OF A `std.compiler_entry` `NativeIngressDriver` SERVICE, as the observation
/// `gunbc.native_serve_probe` `native_serve_probe_standing` needs and nothing it decides: the line
/// each instance announced, the responses in request order, each refused launch's status and stderr,
/// and each deadline launch's announcement, response and exit status. Every argv is the reader's
/// (`gunbc.http_ingress` `native_serve_probe_launch`); the host spells no flag. A status
/// is None when the process had to be killed at the run deadline, which the reader receives as a
/// negative status and so as a process that did not exit by itself.
pub struct NativeServeProgramRun {
    pub closure_identity: String,
    pub binary_identity: String,
    pub seed_identity: String,
    pub warning_count: i64,
    pub announcement: String,
    pub peer_announcement: String,
    pub peer_port: i64,
    pub responses: Vec<String>,
    pub refused_statuses: Vec<Option<i32>>,
    pub refused_stderrs: Vec<String>,
    pub deadline_announcements: Vec<String>,
    pub deadline_responses: Vec<String>,
    pub deadline_exit_statuses: Vec<Option<i32>>,
    /// The account the host's own effective uid resolves to, when the subject was served on a unix
    /// socket: the peer the kernel must attest for every connection the host made. Empty otherwise.
    pub unix_peer_account: String,
    /// The contended launches, in `NativeServeLaunches::unix_contended` order: each one's status
    /// and stderr, and whether its path still holds what the host put there (empty when not run).
    pub unix_contended_statuses: Vec<Option<i32>>,
    pub unix_contended_stderrs: Vec<String>,
    pub unix_contended_kept: Vec<bool>,
    pub stderr: String,
}

/// WHICH PHASES A RUN PERFORMS, as the binding row declares them (`gunbc.native_serve_probe_plan`
/// `NativeServePhase`). The host reads the four answers off the row and holds no per-binding
/// branch: a phase that is not declared is not run, and its observation reaches the reader as the
/// absent value (no announcement, port -1, empty lists).
#[derive(Clone, Copy)]
pub struct NativeServePhases {
    pub peer_instance: bool,
    pub refused_launch: bool,
    pub deadline_exit: bool,
    pub unix_socket: bool,
}

/// The launches a run performs, each an argv the reader rendered. Under the unix-socket phase the
/// subject's argv names the socket path the host chose (`unix_socket_path`), and every request is
/// exchanged over that socket.
pub struct NativeServeLaunches {
    pub subject: Vec<String>,
    pub unix_socket_path: Option<String>,
    /// Under the unix-socket phase, the CONTENDED launches: each a path the host contends, how it
    /// contends it, and the argv that launches the subject's binary there. Each must refuse and
    /// leave the path as the host holds it.
    pub unix_contended: Vec<(NativeServeContention, String, Vec<String>)>,
    pub refused: Vec<Vec<String>>,
    pub deadline: Vec<Vec<String>>,
}

/// HOW THE HOST CONTENDS A SOCKET PATH under the unix-socket phase, the two ways another
/// realization can be found at a path.
#[derive(Clone, Copy)]
pub enum NativeServeContention {
    /// A live listener that never took the path's lock: the launch must find it live and refuse,
    /// and a connection by that path must still reach the host's listener afterwards.
    LiveListener,
    /// A stale socket whose lock the host holds, the moment at which another realization has
    /// judged the path stale and not yet bound it: the launch must refuse on the lock and leave the
    /// stale socket untouched (the same inode).
    HeldLock,
}

/// How long a launch, an announcement or one exchange may take before the run stops waiting. A
/// deadline here is the instrument refusing to hang, not a budget the service is judged by.
const NATIVE_SERVE_DEADLINE: std::time::Duration = std::time::Duration::from_secs(30);

/// A launch that must refuse: wait for it to exit by itself, killing it at the deadline.
fn native_serve_refused_launch(
    binary: &Path,
    argv: &[String],
) -> Result<(Option<i32>, String), String> {
    use std::io::Read;
    let mut child = Command::new(binary)
        .args(argv)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|cause| format!("NATIVE-SERVE REFUSAL cause=SpawnFailed — {cause}"))?;
    let started = std::time::Instant::now();
    let status = loop {
        match child.try_wait() {
            Ok(Some(status)) => break status.code(),
            Ok(None) if started.elapsed() < NATIVE_SERVE_DEADLINE => {
                std::thread::sleep(std::time::Duration::from_millis(20))
            }
            Ok(None) => {
                let _ = child.kill();
                let _ = child.wait();
                break None;
            }
            Err(cause) => return Err(format!("NATIVE-SERVE REFUSAL cause=WaitFailed — {cause}")),
        }
    };
    let mut stderr = String::new();
    if let Some(mut pipe) = child.stderr.take() {
        let _ = pipe.read_to_string(&mut stderr);
    }
    Ok((status, stderr))
}

/// One request written to a fresh connection, and every byte the service sent before closing it.
fn native_serve_exchange(address: &str, request: &str) -> String {
    match std::net::TcpStream::connect(address) {
        Ok(stream) => native_serve_exchange_on(stream, request),
        Err(cause) => format!("connect failed: {cause}"),
    }
}

/// The same exchange over the unix socket at `path`, the host's own process being the peer the
/// service's kernel attests.
fn native_serve_unix_exchange(path: &str, request: &str) -> String {
    match std::os::unix::net::UnixStream::connect(path) {
        Ok(stream) => native_serve_exchange_on(stream, request),
        Err(cause) => format!("connect failed: {cause}"),
    }
}

fn native_serve_exchange_on<S: std::io::Read + std::io::Write + NativeServeTimeouts>(
    mut stream: S,
    request: &str,
) -> String {
    stream.bound(NATIVE_SERVE_DEADLINE);
    if let Err(cause) = stream.write_all(request.as_bytes()) {
        return format!("write failed: {cause}");
    }
    let mut bytes = Vec::new();
    if let Err(cause) = stream.read_to_end(&mut bytes) {
        return format!("read failed after {} bytes: {cause}", bytes.len());
    }
    String::from_utf8_lossy(&bytes).into_owned()
}

/// The read and write bound on one exchange's connection, either kind.
trait NativeServeTimeouts {
    fn bound(&self, deadline: std::time::Duration);
}

impl NativeServeTimeouts for std::net::TcpStream {
    fn bound(&self, deadline: std::time::Duration) {
        let _ = self.set_read_timeout(Some(deadline));
        let _ = self.set_write_timeout(Some(deadline));
    }
}

impl NativeServeTimeouts for std::os::unix::net::UnixStream {
    fn bound(&self, deadline: std::time::Duration) {
        let _ = self.set_read_timeout(Some(deadline));
        let _ = self.set_write_timeout(Some(deadline));
    }
}

/// The account this host process's effective uid resolves to: under the unix-socket phase, the peer
/// the service's kernel must attest. Read the way the service reads its peer (getpwuid_r), from the
/// host's own uid rather than any connection.
fn native_serve_host_account() -> Result<String, String> {
    let uid = unsafe { libc::geteuid() };
    let mut pwd: libc::passwd = unsafe { std::mem::zeroed() };
    let mut buf = vec![0 as libc::c_char; 4096];
    let mut result: *mut libc::passwd = std::ptr::null_mut();
    let rc = unsafe { libc::getpwuid_r(uid, &mut pwd, buf.as_mut_ptr(), buf.len(), &mut result) };
    if rc != 0 || result.is_null() {
        return Err(format!(
            "NATIVE-SERVE REFUSAL cause=HostAccountUnresolved — uid {uid} resolves to no account"
        ));
    }
    Ok(unsafe { std::ffi::CStr::from_ptr(pwd.pw_name) }
        .to_string_lossy()
        .into_owned())
}

/// EMIT, BUILD, START AND EXCHANGE WITH ONE `NativeIngressDriver` ENTRY. Preparation is the same
/// `prepare_emitted_compiler_for_entry` every native route uses. The host reads the bound address
/// off the announcement (the service binds port 0, so the OS chooses and the announcement is the
/// only place the choice is published) and otherwise carries bytes. A refusal here -- emission,
/// build, spawn, or no announcement -- is the subject never having been reached.
///
/// THE DEADLINE LAUNCHES each start their own instance, send it one request and await its exit:
/// a request that crosses the effective deadline ends the process (`gunbc.native_serve`
/// `native_serve_deadline_exit_code`), so one instance can show one crossing. The host holds a
/// loopback listener it never answers for the whole run and hands its port to the reader's
/// deadline requests, which is how a handler is made to wait on the wall clock at almost no CPU.
pub fn run_native_serve_program(
    source_roots: &[String],
    entry: &str,
    launches: &NativeServeLaunches,
    phases: NativeServePhases,
    requests_for_peer_port: &dyn Fn(i64) -> Result<Vec<String>, String>,
    deadline_requests_for_silent_port: &dyn Fn(i64) -> Result<Vec<String>, String>,
) -> Result<NativeServeProgramRun, String> {
    let prepared =
        prepare_emitted_compiler_for_entry(source_roots, entry, ServedSource::PerHostProbe)?;
    eprintln!(
        "native-serve: {entry} built (closure {}) -- starting {}",
        prepared.closure_identity,
        prepared.binary_path.display()
    );
    let mut refused_statuses = Vec::new();
    let mut refused_stderrs = Vec::new();
    if phases.refused_launch {
        for argv in &launches.refused {
            let (status, stderr) = native_serve_refused_launch(&prepared.binary_path, argv)?;
            refused_statuses.push(status);
            refused_stderrs.push(stderr);
        }
    }
    // THE CONTENDED LAUNCHES: each path is held by the host in the way its contention names, the
    // binary is launched there, and what the path holds afterwards is read back.
    let mut unix_contended_statuses = Vec::new();
    let mut unix_contended_stderrs = Vec::new();
    let mut unix_contended_kept = Vec::new();
    for (contention, path, argv) in &launches.unix_contended {
        let unbound = |cause: std::io::Error| {
            format!(
                "NATIVE-SERVE REFUSAL cause=ContentionUnheld entry={entry} path={path} — {cause}"
            )
        };
        let (status, stderr, kept) = match contention {
            NativeServeContention::LiveListener => {
                let held = std::os::unix::net::UnixListener::bind(path).map_err(unbound)?;
                let (status, stderr) = native_serve_refused_launch(&prepared.binary_path, argv)?;
                let kept = std::os::unix::net::UnixStream::connect(path).is_ok()
                    && held.set_nonblocking(true).is_ok()
                    && held.accept().is_ok();
                (status, stderr, kept)
            }
            NativeServeContention::HeldLock => {
                use std::os::unix::fs::MetadataExt;
                use std::os::unix::io::AsRawFd;
                drop(std::os::unix::net::UnixListener::bind(path).map_err(unbound)?);
                let before = std::fs::metadata(path).map_err(unbound)?.ino();
                let lock = std::fs::OpenOptions::new()
                    .read(true)
                    .write(true)
                    .create(true)
                    .truncate(false)
                    .open(format!("{path}.lock"))
                    .map_err(unbound)?;
                if unsafe { libc::flock(lock.as_raw_fd(), libc::LOCK_EX | libc::LOCK_NB) } != 0 {
                    return Err(unbound(std::io::Error::last_os_error()));
                }
                let (status, stderr) = native_serve_refused_launch(&prepared.binary_path, argv)?;
                let kept = std::fs::metadata(path)
                    .map(|m| m.ino() == before)
                    .unwrap_or(false);
                drop(lock);
                (status, stderr, kept)
            }
        };
        unix_contended_statuses.push(status);
        unix_contended_stderrs.push(stderr);
        unix_contended_kept.push(kept);
    }
    // THE STALE SOCKET: under the unix-socket phase the subject's path already holds a socket no
    // process listens on, which the subject must show stale and replace before it can announce.
    if let Some(path) = &launches.unix_socket_path {
        drop(std::os::unix::net::UnixListener::bind(path).map_err(|cause| {
            format!("NATIVE-SERVE REFUSAL cause=StaleSocketUncreated entry={entry} path={path} — {cause}")
        })?);
    }
    // The PEER is a second instance of the same entry: the local server the entry's bound REST
    // handler is pointed at, so the answered arm is produced by a real exchange. Its port is the
    // one fact only it can publish, so the reader module is asked for the requests only after it.
    let mut peer = if phases.peer_instance {
        Some(native_serve_start(
            &prepared.binary_path,
            entry,
            &launches.subject,
        )?)
    } else {
        None
    };
    let peer_port = match &mut peer {
        None => -1,
        Some(instance) => match instance
            .address
            .as_deref()
            .and_then(|address| address.rsplit(':').next())
            .and_then(|port| port.parse::<i64>().ok())
        {
            Some(port) => port,
            None => {
                let peer_stderr = instance.stop();
                return Err(format!(
                    "NATIVE-SERVE REFUSAL cause=PeerUnannounced entry={entry} announcement={:?} — the peer instance printed no bound address, so no request can name its port{}",
                    instance.announcement,
                    if peer_stderr.is_empty() { String::new() } else { format!(" (stderr: {})", peer_stderr.trim_end()) }
                ));
            }
        },
    };
    let requests = match requests_for_peer_port(peer_port) {
        Ok(requests) => requests,
        Err(cause) => {
            if let Some(instance) = &mut peer {
                instance.stop();
            }
            return Err(cause);
        }
    };
    let mut subject = match native_serve_start(&prepared.binary_path, entry, &launches.subject) {
        Ok(subject) => subject,
        Err(cause) => {
            if let Some(instance) = &mut peer {
                instance.stop();
            }
            return Err(cause);
        }
    };
    // UNDER THE UNIX-SOCKET PHASE every request goes over the socket the reader's argv named; the
    // announcement still says whether the service bound, and the reader judges it.
    let responses = match (&launches.unix_socket_path, &subject.address) {
        (Some(path), Some(_)) => requests
            .iter()
            .map(|request| native_serve_unix_exchange(path, request))
            .collect(),
        (None, Some(address)) => requests
            .iter()
            .map(|request| native_serve_exchange(address, request))
            .collect(),
        (_, None) => Vec::new(),
    };
    let unix_peer_account = if phases.unix_socket {
        match native_serve_host_account() {
            Ok(account) => account,
            Err(cause) => {
                subject.stop();
                if let Some(instance) = &mut peer {
                    instance.stop();
                }
                return Err(cause);
            }
        }
    } else {
        String::new()
    };
    let stderr = subject.stop();
    let (peer_announcement, peer_stderr) = match &mut peer {
        Some(instance) => (instance.announcement.clone(), instance.stop()),
        None => (String::new(), String::new()),
    };
    let mut deadline_announcements = Vec::new();
    let mut deadline_responses = Vec::new();
    let mut deadline_exit_statuses = Vec::new();
    let mut deadline_stderr = String::new();
    if phases.deadline_exit {
        let silent = std::net::TcpListener::bind(("127.0.0.1", 0)).map_err(|cause| {
            format!("NATIVE-SERVE REFUSAL cause=SilentListenerUnbound entry={entry} — {cause}")
        })?;
        let silent_port = silent
            .local_addr()
            .map_err(|cause| {
                format!("NATIVE-SERVE REFUSAL cause=SilentListenerUnbound entry={entry} — {cause}")
            })?
            .port() as i64;
        let deadline_requests = deadline_requests_for_silent_port(silent_port)?;
        if deadline_requests.len() != launches.deadline.len() {
            return Err(format!(
                "NATIVE-SERVE REFUSAL cause=DeadlineCasesUnjoined entry={entry} — {} deadline launches but {} deadline requests",
                launches.deadline.len(),
                deadline_requests.len()
            ));
        }
        for (argv, request) in launches.deadline.iter().zip(deadline_requests.iter()) {
            let mut instance = native_serve_start(&prepared.binary_path, entry, argv)?;
            let response = match &instance.address {
                Some(address) => native_serve_exchange(address, request),
                None => String::new(),
            };
            let (status, instance_stderr) = instance.await_exit();
            deadline_announcements.push(instance.announcement.clone());
            deadline_responses.push(response);
            deadline_exit_statuses.push(status);
            deadline_stderr.push_str(&instance_stderr);
        }
        drop(silent);
    }
    Ok(NativeServeProgramRun {
        closure_identity: prepared.closure_identity,
        binary_identity: prepared.binary_identity,
        seed_identity: prepared.seed_identity,
        warning_count: prepared.build.warning_count,
        announcement: subject.announcement,
        peer_announcement,
        peer_port,
        responses,
        refused_statuses,
        refused_stderrs,
        deadline_announcements,
        deadline_responses,
        deadline_exit_statuses,
        unix_peer_account,
        unix_contended_statuses,
        unix_contended_stderrs,
        unix_contended_kept,
        stderr: format!("{stderr}{peer_stderr}{deadline_stderr}"),
    })
}

/// One started instance of a served entry: its announcement, the address read off it, and the
/// process to stop. The host reads the address because the service binds port 0.
struct NativeServeInstance {
    child: std::process::Child,
    reader: Option<std::thread::JoinHandle<String>>,
    announcement: String,
    address: Option<String>,
}

impl NativeServeInstance {
    /// Wait up to the run deadline for the instance to exit by itself, killing it only past that;
    /// the status is None when it had to be killed.
    fn await_exit(&mut self) -> (Option<i32>, String) {
        let started = std::time::Instant::now();
        let status = loop {
            match self.child.try_wait() {
                Ok(Some(status)) => break status.code(),
                Ok(None) if started.elapsed() < NATIVE_SERVE_DEADLINE => {
                    std::thread::sleep(std::time::Duration::from_millis(20))
                }
                _ => {
                    let _ = self.child.kill();
                    let _ = self.child.wait();
                    break None;
                }
            }
        };
        let stderr = self
            .reader
            .take()
            .and_then(|reader| reader.join().ok())
            .unwrap_or_default();
        (status, stderr)
    }

    fn stop(&mut self) -> String {
        let _ = self.child.kill();
        let _ = self.child.wait();
        self.reader
            .take()
            .and_then(|reader| reader.join().ok())
            .unwrap_or_default()
    }
}

fn native_serve_start(
    binary: &Path,
    entry: &str,
    argv: &[String],
) -> Result<NativeServeInstance, String> {
    use std::io::{BufRead, Read};
    let mut child = Command::new(binary)
        .args(argv)
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .map_err(|cause| {
            format!("NATIVE-SERVE REFUSAL cause=SpawnFailed entry={entry} — {cause}")
        })?;
    let pipe = match child.stderr.take() {
        Some(pipe) => pipe,
        None => {
            let _ = child.kill();
            let _ = child.wait();
            return Err("NATIVE-SERVE REFUSAL cause=NoStderrPipe".to_string());
        }
    };
    let (lines, announced) = std::sync::mpsc::channel::<String>();
    let reader = std::thread::spawn(move || {
        let mut pipe = std::io::BufReader::new(pipe);
        let mut first = String::new();
        let _ = pipe.read_line(&mut first);
        let _ = lines.send(first.trim_end().to_string());
        let mut rest = String::new();
        let _ = pipe.read_to_string(&mut rest);
        rest
    });
    let announcement = announced
        .recv_timeout(NATIVE_SERVE_DEADLINE)
        .unwrap_or_default();
    let address = announcement
        .strip_prefix("native-serve listening on ")
        .and_then(|rest| rest.split(' ').next())
        .map(str::to_string);
    Ok(NativeServeInstance {
        child,
        reader: Some(reader),
        announcement,
        address,
    })
}

/// HOW A NATIVE ROUTE RUN ENDED, AS A TYPED VALUE RATHER THAN A SENTENCE A CALLER RE-READS.
///
/// The admission is a BOOLEAN INSIDE THE BINARY (`run.terminal.admitted`, derived with its summary
/// by `native_lane_run`), and flattening it into `Result<(), String>` made every consumer recover
/// it by sniffing the rendered text for `cause=AdmissionRefused`. That is a second representation
/// of a decision this function already holds, free to disagree with it.
///
/// THE ARMS ARE NAMED FOR WHAT THE BIT ACTUALLY DECIDES, AND THE NAMING IS THE WHOLE POINT. It is
/// `v2.workflow.v2_native_route` `native_route_admission_with`'s WHOLE-ROUTE LANE QUALIFICATION
/// -- a conjunction over roughly twenty clauses including `JobNameMismatch`,
/// `PreparationSeedUnrecorded`, `EmittedBuildNotClean`, `MalformedControlAcceptedByRoute`,
/// `PositivePopulationEmpty` and `RequiredNativePassRegressed`. It is NOT "the targets the operator
/// asked for were observed and held". An earlier spelling of this enum called the arms
/// `AdmissionHeld`/`AdmissionRefused`, which invited exactly the misreading that a consumer could
/// take them for a per-operand verdict -- and one did.
#[derive(Debug)]
/// TWO QUESTIONS, CARRIED SEPARATELY, BECAUSE TWO CONSUMERS ASK DIFFERENT ONES. The lane asks
/// whether the ROUTE qualified; `gunbc test <operand>` asks what the operator's OWN SELECTION did.
/// Both arms therefore carry the two WORDS the emitted binary printed -- `member_termination`, the
/// fold's answer over the population this run emitted, and `termination`, that answer under the
/// lane's qualification -- beside the lane summary, and neither consumer has to recover the other's
/// fact from a value that does not hold it. Both are read verbatim from
/// `gunbc.invocation_termination` `invocation_termination_word`; this file holds no fold and no word list
/// of its own, and the single match over the words is `target_invocation_host`
/// `native_member_outcome`, which refuses a word it does not know.
pub enum NativeRouteOutcome {
    /// The emitted binary adjudicated and the LANE'S QUALIFICATION held. Says nothing per target;
    /// `member_termination` is what does.
    LaneQualificationHeld {
        summary: String,
        member_termination: String,
        termination: String,
    },
    /// The emitted binary adjudicated and the LANE'S QUALIFICATION refused. The cause may be any
    /// of the route-integrity clauses and need not involve any selected test at all, which is
    /// exactly why the member word is carried beside it rather than inferred from it.
    LaneQualificationRefused {
        summary: String,
        member_termination: String,
        termination: String,
    },
    /// No adjudication was produced, so there is no population to fold and no member standing.
    Unreached { cause: String },
}

pub fn run_required_v2_native(
    source_roots: &[String],
    pattern: Option<&str>,
) -> NativeRouteOutcome {
    // The `?`-carrying body stays one function; only the ADMISSION leaves it as a value, so this
    // wrapper is the single place the three-way partition is made and no consumer re-derives it.
    match run_required_v2_native_inner(source_roots, pattern) {
        Ok(admission) => {
            if admission.admitted {
                NativeRouteOutcome::LaneQualificationHeld {
                    summary: admission.summary,
                    member_termination: admission.member_termination,
                    termination: admission.termination,
                }
            } else {
                NativeRouteOutcome::LaneQualificationRefused {
                    summary: admission.summary,
                    member_termination: admission.member_termination,
                    termination: admission.termination,
                }
            }
        }
        Err(cause) => NativeRouteOutcome::Unreached { cause },
    }
}

/// THE FRONTIER RATCHET'S ANSWER FOR ONE WHOLE-UNIVERSE RUN, as `v2.workflow.native_frontier_ratchet`
/// `native_frontier_verdict_word` rendered it inside the emitted binary. The host decides nothing
/// here: it carries the word, and the lane's own qualification summary beside it for the reader.
/// Which words pass is the instrument's single match, `target_invocation_host`
/// `run_v2_native_frontier`.
pub struct NativeFrontierRun {
    pub frontier: String,
    pub admission_summary: String,
}

/// The same adjudicating run the lane and `gunbc test` spawn, over the whole planned universe: no
/// pattern is passed, so the emitted binary adjudicates by its own default. A narrower pattern would
/// make the ratchet answer `not-a-measurement`, and the only way to name one is `gunbc test <operand>`.
pub fn run_v2_native_frontier(source_roots: &[String]) -> Result<NativeFrontierRun, String> {
    run_required_v2_native_inner(source_roots, None).map(|admission| NativeFrontierRun {
        frontier: admission.frontier,
        admission_summary: admission.summary,
    })
}

/// What the adjudicating run decided, carried out of the body as a value.
struct NativeRunAdmission {
    admitted: bool,
    summary: String,
    member_termination: String,
    termination: String,
    frontier: String,
}

fn run_required_v2_native_inner(
    source_roots: &[String],
    pattern: Option<&str>,
) -> Result<NativeRunAdmission, String> {
    let lane_started = std::time::Instant::now();
    let workspace = super::process_workspace_root();
    // THE TESTED TREE IS OBSERVED OR THE RUN REFUSES (review 64210). This defaulted to the literal
    // "local", and `tested_tree` is not telemetry: `v2.workflow.v2_native_route`
    // `native_route_tested_tree_recorded` admits on `tested_tree != ""`, so the default SATISFIED
    // its own admission clause and the receipt then asserted it described a tree named `local`.
    // That is the defect the rendered main fixes for its sibling field in this same change, and
    // the clause-bearing field is the one where it actually buys a false green.
    //
    // WHY NOT FALL BACK TO `git rev-parse HEAD`, which the seed can do: on a dirty worktree HEAD
    // names a commit whose content is NOT what ran, so it is the same plausible-identity defect
    // wearing a real sha. An identity that is only sometimes true is worse here than none.
    //
    // A LOCAL RUN IS STILL AVAILABLE, and deliberately so: the operator sets GITHUB_SHA to the
    // commit the tree describes, which makes the identity an assertion someone made rather than
    // one the harness invented. Refusing without saying that would have turned an honesty fix into
    // the removal of an operator-invoked instrument.
    let tested_tree = std::env::var("GITHUB_SHA").map_err(|_| {
        "V2-NATIVE REFUSAL cause=TestedTreeUnobservable — GITHUB_SHA is unset, so the tree this run \
         describes cannot be observed. The receipt's tested_tree carries an admission clause, so a \
         placeholder would green it and assert a tree that was never tested. Set GITHUB_SHA to the \
         commit this worktree describes to run the route outside CI."
            .to_string()
    })?;

    // 1. PREPARATION. The seed emits the compiler closure once, in-process; cargo builds the
    // emitted crate; the receipt records all three identities. This is the seed's whole job.
    let preparation = prepare_emitted_compiler(source_roots)?;

    // 2. THE OLD ROUTE IS WITHDRAWN for the whole spawn window (census and adjudication alike);
    // the guard restores it on every exit path.
    let withdrawal = withdraw_old_route(&workspace)?;
    let old_route = withdrawal.control_facts();

    // 3. THE MALFORMED CONTROL, FIRST, because its observed refusal is a host fact the
    // adjudicating run records in the receipt. The same binary in `census` mode over the
    // materialized specimen's scratch root ALONE: the run's only consumed output is the poison
    // path's per-file refusal, and rooting the control at the full corpus paid a second
    // whole-corpus context fold — the lane's dominant cost — to produce it. Tokenization is
    // per-file and deterministic, so the observed refusal is identical under the restricted root.
    let control_root = materialize_malformed_specimen(&workspace)?;
    // No rows file for the census control: that mode reports per-file refusals and prints no
    // population rows, so a file there would be an empty artifact inviting the reading that the
    // census found nothing to say.
    let control_output = run_native_binary(
        &preparation.binary_path,
        &["census".to_string(), control_root],
        None,
    )?;
    if control_output.terminal.mode != "census" {
        drop(withdrawal);
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeRunFailed — the control run reported mode {}, not census",
            control_output.terminal.mode
        ));
    }
    let malformed_control = match control_output
        .file_refusals
        .iter()
        .find(|fr| fr.path == MALFORMED_SPECIMEN_KEY)
    {
        Some(fr) => (fr.path.clone(), fr.fatal_reason.clone()),
        None => (String::new(), String::new()),
    };
    eprintln!(
        "v2-native-route: malformed control observed path=\"{}\" reason=\"{}\"",
        malformed_control.0, malformed_control.1
    );

    // 4. THE HOST FACTS, WRITTEN. Everything else the receipt carries is the binary's own
    // observation.
    let facts_file = workspace
        .join("target")
        .join("v2-native-lane")
        .join("host-facts.tsv");
    write_host_facts(
        &facts_file,
        &tested_tree,
        &preparation,
        &old_route,
        &malformed_control,
    )?;

    // 5. THE LANE RUN. The emitted binary, by explicit path, over the real source roots: it
    // derives the universe, executes it, mints the receipt and judges it.
    eprintln!("v2-native-route: adjudicating through the emitted compiler");
    // A PATTERN IS PASSED ONLY WHEN THE OPERATOR WROTE ONE, which is what makes a focused run
    // possible. `gunbc test <operand>` passes the operand's own pattern, already admitted by
    // `extdeps.bazel.target_pattern` and rendered by its own renderer; the lane and the frontier
    // pass none, and the emitted binary adjudicates by its own default,
    // `gunbc.native_route_universe` `native_route_default_pattern` (the whole native universe), read
    // inside the compiler where it is declared. The seed therefore carries no spelling of that default
    // to hand over. This runner does not parse, default or widen the pattern it is given: a pattern
    // that reached here was decided by the authority, and substituting one here would let the run
    // adjudicate a population the caller did not ask for while reporting under the caller's name.
    let mut args = vec!["adjudicate".to_string(), facts_file.display().to_string()];
    if let Some(pattern) = pattern {
        args.push("--pattern".to_string());
        args.push(pattern.to_string());
    }
    args.extend(source_roots.iter().cloned());
    let rows_file = workspace
        .join("target")
        .join("v2-native-lane")
        .join("driver-rows.jsonl");
    let run = run_native_binary(&preparation.binary_path, &args, Some(&rows_file));
    // The window closes here, so this is where the not-present arm is re-read. Taken BEFORE the
    // guard drops, because dropping it restores the withdrawn file and would make the path
    // occupied again for the other arm.
    let window = withdrawal.verify_window_stayed_closed();
    drop(withdrawal);
    eprintln!("v2-native-route: old route restored");
    window?;
    let run = run?;
    if run.terminal.mode != "adjudicate" {
        return Err(format!(
            "V2-NATIVE REFUSAL cause=NativeRunFailed — the lane run reported mode {}, not \
             adjudicate",
            run.terminal.mode
        ));
    }
    eprintln!(
        "v2-native-route: universe={} population={} file_refusals={}",
        run.terminal.universe, run.terminal.rows, run.terminal.file_refusals
    );
    if !run.file_refusals.is_empty() {
        eprintln!("{}", native_file_refusal_summary(&run.file_refusals));
    }
    eprintln!("{}", native_file_advisories_summary(&run.advised_files));

    // REALIZATION TELEMETRY, ON ITS OWN LINE AND ON NO RECEIPT FIELD: this host process's peak
    // RSS and current RSS (process-scoped -- the emitted binary and the rustc children cargo
    // spawned are not in it; the binary's own figures ride its [native-cost-partition] line),
    // the slot cgroup's memory.current/memory.peak (peak spans the runner service's lifetime,
    // not this run), and the lane's wall. It re-derives the run's cost; it decides nothing.
    // Resource preflight (predicted critical path and memory envelope against
    // gunbc.runner.runner_slot_allocation's slot rows) is std.realization cost vocabulary and lands
    // with route integration, not here.
    let (cgroup_current, cgroup_peak) = super::p1_cohort::p1_cohort_cgroup_memory();
    eprintln!(
        "v2-native-route: telemetry peak_rss_bytes={:?} rss_bytes={:?} cgroup_current_bytes={cgroup_current:?} \
         cgroup_peak_bytes_slot_lifetime={cgroup_peak:?} wall_s={}",
        super::peak_rss_vhwm_bytes(),
        super::current_rss_bytes(),
        lane_started.elapsed().as_secs()
    );

    // 6. THE VERDICT IS THE AUTHORITY'S, REPORTED AS GIVEN. The summary and the admission are one
    // value inside the binary (`native_lane_run` derives the summary from the admission it
    // returns), so the terminal line and the admission cannot disagree about what was decided.
    eprintln!("v2-native-route: admission {}", run.terminal.summary);
    // THE MEMBER FOLD IS APPLIED INSIDE THE EMITTED BINARY, over the population it actually
    // emitted, by `v2.workflow.native_route_member_termination` `native_route_member_termination` and
    // `native_route_termination_under_qualification`. This host carries those two words and decides
    // nothing between them: the two inputs the clamp needs -- the fold and `native_route_admitted` --
    // are both values the binary holds, so the clamp is applied where its operands are.
    Ok(NativeRunAdmission {
        frontier: run.terminal.frontier.clone(),
        admitted: run.terminal.admitted,
        summary: run.terminal.summary,
        member_termination: run.terminal.member_termination.clone(),
        termination: run.terminal.termination.clone(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn write_identity_file(root: &Path, rel: &str, content: &str) {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, content).unwrap();
    }

    const IDENTITY_FIXTURE_RUNTIME: &str = "src/v1/v2-emitted-runtime";
    const IDENTITY_FIXTURE_WORKSPACE: &str = "[package]\nname = \"fx\"\nedition = \"2021\"\n[dependencies]\nim = \"15.1\"\nv2-emitted-u0 = { path = \"src/v1/v2-emitted-u0\" }\n\n[workspace]\nresolver = \"2\"\nmembers = [\n    \"src/v1/v2-emitted-u0\",\n]\n";
    const IDENTITY_FIXTURE_MEMBER: &str = "[package]\nname = \"v2-emitted-u\"\nedition = \"2021\"\n[dependencies]\nim = \"15.1\"\nv2-emitted-runtime = { path = \"../v2-emitted-runtime\" }\n";
    const IDENTITY_FIXTURE_ROOT: &str = "#![recursion_limit = \"256\"]\npub use v2_emitted_runtime::*;\n#[rustfmt::skip]\n#[path = \"../../stage0/src/fx_a.rs\"]\npub mod fx_a;\n";
    const IDENTITY_FIXTURE_LOCK: &str = "version = 4\n\n[[package]]\nname = \"im\"\nversion = \"15.1.0\"\nsource = \"registry+x\"\nchecksum = \"aa\"\n\n[[package]]\nname = \"v2-emitted-u1\"\nversion = \"0.1.0\"\n";

    fn identity_fixture_emission(root: &Path, modules: &[&str]) -> super::super::EmittedWorkspace {
        let module_dir = "src/v1/stage0/src";
        let mut files: Vec<(String, &str)> = modules
            .iter()
            .map(|m| (format!("{module_dir}/{m}.rs"), "pub fn f() {}\n"))
            .collect();
        files.push((format!("{module_dir}/v1_rt.rs"), "pub fn rt() {}\n"));
        files.push((
            format!("{IDENTITY_FIXTURE_RUNTIME}/Cargo.toml"),
            "[package]\nname = \"v2-emitted-runtime\"\n[features]\ndefault = []\n[dependencies]\nim = \"15.1\"\n",
        ));
        for (i, _) in modules.iter().enumerate() {
            files.push((
                format!("src/v1/v2-emitted-u{i}/Cargo.toml"),
                IDENTITY_FIXTURE_MEMBER,
            ));
            files.push((
                format!("src/v1/v2-emitted-u{i}/src/lib.rs"),
                IDENTITY_FIXTURE_ROOT,
            ));
        }
        files.push((
            format!("{IDENTITY_FIXTURE_RUNTIME}/src/lib.rs"),
            "pub mod v1_rt;\n",
        ));
        files.push(("Cargo.toml".to_string(), IDENTITY_FIXTURE_WORKSPACE));
        files.push(("Cargo.lock".to_string(), IDENTITY_FIXTURE_LOCK));
        for (rel, content) in &files {
            write_identity_file(root, rel, content);
        }
        super::super::EmittedWorkspace {
            root: root.to_path_buf(),
            module_dir: root.join(module_dir),
            modules: modules.iter().map(|m| m.to_string()).collect(),
            crate_count: modules.len() + 2,
            members: modules
                .iter()
                .enumerate()
                .map(|(i, m)| (format!("src/v1/v2-emitted-u{i}"), vec![m.to_string()]))
                .chain(std::iter::once((
                    IDENTITY_FIXTURE_RUNTIME.to_string(),
                    vec!["v1_rt".to_string()],
                )))
                .collect(),
            files: files.into_iter().map(|(rel, _)| rel).collect(),
        }
    }

    #[test]
    fn parse_compiler_identity_reads_every_reached_module_and_hashes_its_current_bytes() {
        let workspace = super::super::workspace_root();
        let relative = format!("target/native-parse-closure-{}", std::process::id());
        let dir = workspace.join(&relative);
        let file = |name: &str| format!("dag/fx/native/{name}.dag");
        let write = |name: &str, content: &str| write_identity_file(&dir, &file(name), content);
        let entry = format!("{relative}/{}", file("entry"));
        write(
            "entry",
            "module fx.native.entry\nimport fx.native.imported { one }\n\
             fn use_both() -> Int { one() + fx.native.named.two() }\n",
        );
        write(
            "imported",
            "module fx.native.imported\nfn one() -> Int { 1 }\n",
        );
        write(
            "named",
            "module fx.native.named\nfn two() -> Int { fx.native.behind.three() }\n",
        );
        write(
            "behind",
            "module fx.native.behind\nfn three() -> Int { 3 }\n",
        );
        write(
            "outside",
            "module fx.native.outside\nfn unused() -> Int { 4 }\n",
        );
        let roots = [dir.join("dag").display().to_string()];
        let emitted = identity_fixture_emission(
            &dir.join("emitted"),
            &[
                "fx_native_entry",
                "fx_native_imported",
                "fx_native_named",
                "fx_native_behind",
            ],
        );
        let read = || -> std::collections::BTreeMap<String, Vec<u8>> {
            parse_compiler_sources(&workspace, &roots, &entry)
                .unwrap()
                .into_iter()
                .map(|(rel, bytes)| {
                    let rel = rel.strip_prefix(&format!("{relative}/")).unwrap();
                    (rel.to_string(), bytes)
                })
                .collect()
        };
        let digest =
            || parse_compiler_identity_digest(&read(), &emitted, "cargo", "rustc").unwrap();
        let mut reached: Vec<_> = ["entry", "imported", "named", "behind"]
            .iter()
            .map(|name| file(name))
            .collect();
        reached.sort();
        assert_eq!(read().keys().cloned().collect::<Vec<_>>(), reached);
        let identity = digest();
        write(
            "outside",
            "module fx.native.outside\nfn unused() -> Int { 5 }\n",
        );
        assert_eq!(digest(), identity);
        for (name, body) in [
            (
                "entry",
                "module fx.native.entry\nimport fx.native.imported { one }\n\
                 fn use_both() -> Int { one() + fx.native.named.two() + 1 }\n",
            ),
            (
                "imported",
                "module fx.native.imported\nfn one() -> Int { 6 }\n",
            ),
            (
                "named",
                "module fx.native.named\nfn two() -> Int { fx.native.behind.three() + 1 }\n",
            ),
            (
                "behind",
                "module fx.native.behind\nfn three() -> Int { 7 }\n",
            ),
        ] {
            let before = digest();
            write(name, body);
            assert_ne!(digest(), before, "{name} is not hashed");
        }
        write("alone", "module fx.native.alone\nfn eight() -> Int { 8 }\n");
        let alone = format!("{relative}/{}", file("alone"));
        let alone = parse_compiler_sources(&workspace, &roots, &alone).unwrap_err();
        assert!(alone.contains("reaches no other module"), "{alone}");
        write(
            "behind",
            "module fx.native.behind\nfn three( -> Int { 7 }\n",
        );
        assert!(parse_compiler_sources(&workspace, &roots, &entry).is_err());
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn parse_compiler_identity_hashes_what_the_emitted_compiler_is_built_with() {
        let base = std::env::temp_dir().join(format!("parse-identity-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let sources: std::collections::BTreeMap<String, Vec<u8>> =
            [("dag/fx/a.dag".to_string(), b"module fx.a\n".to_vec())].into();
        let emitted = identity_fixture_emission(&base.join("fresh/crate"), &["fx_a", "fx_b"]);
        let digest = |e: &super::super::EmittedWorkspace| {
            parse_compiler_identity_digest(&sources, e, "cargo", "rustc 1")
        };
        let identity = digest(&emitted).unwrap();
        let elsewhere = identity_fixture_emission(&base.join("served/crate"), &["fx_a", "fx_b"]);
        assert_eq!(digest(&elsewhere).unwrap(), identity);
        let other_rustc =
            parse_compiler_identity_digest(&sources, &emitted, "cargo", "rustc 2").unwrap();
        assert_ne!(other_rustc, identity);
        let other_cargo = base.join("cargo");
        write_identity_file(&base, "cargo", "#!/bin/sh\necho cargo 0.0.0\n");
        std::fs::set_permissions(
            &other_cargo,
            std::os::unix::fs::PermissionsExt::from_mode(0o755),
        )
        .unwrap();
        let other_cargo = other_cargo.to_str().unwrap();
        let under_other_cargo =
            parse_compiler_identity_digest(&sources, &emitted, other_cargo, "rustc 1");
        assert_ne!(under_other_cargo.unwrap(), identity);

        let root = &emitted.root;
        let runtime_manifest = format!("{IDENTITY_FIXTURE_RUNTIME}/Cargo.toml");
        let runtime_root = format!("{IDENTITY_FIXTURE_RUNTIME}/src/lib.rs");
        let member = "src/v1/v2-emitted-u0/Cargo.toml";
        let other_member = "src/v1/v2-emitted-u1/Cargo.toml";
        let member_root = "src/v1/v2-emitted-u0/src/lib.rs";
        let other_root = "src/v1/v2-emitted-u1/src/lib.rs";
        for (rel, from, to, moves) in [
            ("src/v1/stage0/src/fx_a.rs", "fn f", "fn g", true),
            ("src/v1/stage0/src/fx_b.rs", "fn f", "fn g", false),
            ("src/v1/stage0/src/v1_rt.rs", "fn rt", "fn other", true),
            (runtime_manifest.as_str(), "15.1", "16", true),
            (runtime_root.as_str(), "v1_rt", "other", true),
            (
                "Cargo.toml",
                "\n[workspace]",
                "[profile.release]\noverflow-checks = true\n[workspace]",
                true,
            ),
            ("Cargo.toml", "resolver = \"2\"", "resolver = \"1\"", true),
            (
                "Cargo.toml",
                "members = [\n",
                "members = [\n    \"src/v1/v2-emitted-u9\",\n",
                false,
            ),
            (
                "Cargo.toml",
                "v2-emitted-u0 = {",
                "v2-emitted-u9 = { path = \"src/v1/v2-emitted-u9\" }\nv2-emitted-u0 = {",
                false,
            ),
            (
                member,
                "[dependencies]",
                "[features]\nx = []\n[dependencies]",
                true,
            ),
            (
                member,
                "[dependencies]",
                "[unknown]\nx = 1\n[dependencies]",
                true,
            ),
            (
                member,
                "runtime\" }",
                "runtime\", features = [\"x\"] }",
                true,
            ),
            (
                member,
                "name = \"v2-emitted-u\"",
                "name = \"v2-emitted-u7\"",
                false,
            ),
            (
                member,
                "v2-emitted-runtime = {",
                "v2-emitted-u9 = { path = \"../v2-emitted-u9\" }\nv2-emitted-runtime = {",
                false,
            ),
            (
                other_member,
                "[dependencies]",
                "[features]\nx = []\n[dependencies]",
                true,
            ),
            (
                other_member,
                "im = \"15.1\"",
                "im = { version = \"15.1\", features = [\"serde\"] }",
                true,
            ),
            (
                other_member,
                "name = \"v2-emitted-u\"",
                "name = \"v2-emitted-u8\"",
                false,
            ),
            (member_root, "256", "128", true),
            (member_root, "pub use v2", "pub use other::*;\npub use v2", true),
            (member_root, "../../stage0/src/fx_a.rs", "fx_a.rs", true),
            (
                member_root,
                "#[rustfmt::skip]",
                "#[rustfmt::skip]\n#[path = \"../../stage0/src/fx_z.rs\"]\npub mod fx_z;\n#[rustfmt::skip]",
                false,
            ),
            (member_root, "pub use v2", "pub use v2_emitted_u1::*;\npub use v2", false),
            (other_root, "256", "128", false),
            ("Cargo.lock", "\"aa\"", "\"bb\"", true),
            ("Cargo.lock", "v2-emitted-u1", "v2-emitted-u2", false),
        ] {
            let was = std::fs::read_to_string(root.join(rel)).unwrap();
            assert_eq!(was.matches(from).count(), 1, "{rel}: {from}");
            let now = was.replace(from, to);
            if rel.ends_with("Cargo.toml") {
                now.parse::<toml::Table>().expect(&now);
            }
            write_identity_file(root, rel, &now);
            assert_eq!(digest(&emitted).unwrap() != identity, moves, "{rel}: {to}");
            std::fs::remove_file(root.join(rel)).unwrap();
            let unread = rel == other_root || rel.ends_with("fx_b.rs");
            assert_eq!(digest(&emitted).is_err(), !unread, "{rel} absent");
            write_identity_file(root, rel, &was);
        }
        for (at, member) in ["v2-emitted-u1", "v2-emitted-u0", "v2-emitted-runtime"]
            .into_iter()
            .enumerate()
        {
            let mut scripted =
                identity_fixture_emission(&base.join(format!("script-{at}")), &["fx_a", "fx_b"]);
            assert_eq!(digest(&scripted).unwrap(), identity);
            let script = format!("src/v1/{member}/build.rs");
            write_identity_file(&scripted.root, &script, "fn main() {}\n");
            scripted.files.push(script);
            let refused = digest(&scripted).unwrap_err();
            assert!(refused.contains("BuildInputUnknown"), "{member}: {refused}");
        }
        let workspace_manifest = std::fs::read_to_string(root.join("Cargo.toml")).unwrap();
        for setting in [
            "[profile.release.package.v2-emitted-u0]\nopt-level = 0\n",
            "[profile.dev]\npackage = { v2-emitted-u0 = { opt-level = 0 } }\n",
        ] {
            let now = format!("{workspace_manifest}{setting}");
            now.parse::<toml::Table>().expect(&now);
            write_identity_file(root, "Cargo.toml", &now);
            let refused = digest(&emitted).unwrap_err();
            assert!(
                refused.contains("BuildInputUnknown"),
                "{setting}: {refused}"
            );
        }
        write_identity_file(root, "Cargo.toml", &workspace_manifest);

        let both: std::collections::BTreeMap<String, Vec<u8>> = ["a", "b"]
            .map(|m| (format!("dag/fx/{m}.dag"), Vec::new()))
            .into();
        let of_both =
            || parse_compiler_identity_digest(&both, &emitted, "cargo", "rustc 1").unwrap();
        let special = |rel: &str| {
            let was = std::fs::read_to_string(root.join(rel)).unwrap();
            let now = was.replace("2021", "2018");
            now.parse::<toml::Table>().expect(&now);
            write_identity_file(root, rel, &now);
            let identity = of_both();
            write_identity_file(root, rel, &was);
            identity
        };
        assert_ne!(special(member), special(other_member), "swapped manifests");

        assert_eq!(digest(&emitted).unwrap(), identity);
        write_identity_file(
            &base.join("fresh"),
            ".cargo/config.toml",
            "[profile.release]\nopt-level = 0\n",
        );
        assert_ne!(digest(&emitted).unwrap(), identity);
        std::fs::remove_dir_all(base).unwrap();
    }

    #[test]
    fn parse_compiler_identity_reads_the_per_file_answer_and_what_it_calls() {
        let workspace = super::super::workspace_root();
        let roots = ["dag".to_string(), "src/v2".to_string()];
        let sources = parse_compiler_sources(&workspace, &roots, PARSE_COMPILER_ENTRY).unwrap();
        for reached in [
            "src/v2/compiler/member_parse.dag",
            "src/v2/compiler/tokenize.dag",
            "src/v2/compiler/parse.dag",
            "dag/gunbc/parse_verdict_schema.dag",
            "src/v2/std/grammar.dag",
            "src/v2/std/compilers/lexing.dag",
            "src/v2/std/diagnostic.dag",
        ] {
            assert!(sources.contains_key(reached), "{reached} is not covered");
        }
        assert!(!sources.contains_key("src/v2/compiler/infer.dag"));
    }

    /// THE IDENTITY IS THE WORKSPACE'S FILES, NOT ITS MODULE DIRECTORY. Relocating identical files
    /// keeps it; changing only the binary's entry, or only a crate root outside the module
    /// directory, changes it. The last two are what an identity over the module directory alone
    /// could not see.
    #[test]
    fn the_closure_identity_covers_the_entry_and_crate_roots_and_ignores_location() {
        let base = std::env::temp_dir().join(format!("nlr-identity-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&base);
        let files = [
            ("Cargo.toml", "[package]\nname = \"fx\"\n"),
            ("src/lib.rs", "pub mod a { pub use fx_a::a::*; }\n"),
            ("src/main.rs", "fn main() {}\n"),
            ("src/v1/stage0/src/a.rs", "pub fn a() {}\n"),
        ];
        let workspace =
            |name: &str, overrides: &[(&str, &str)]| -> super::super::EmittedWorkspace {
                let root = base.join(name);
                for (path, content) in files.iter() {
                    let content = overrides
                        .iter()
                        .find(|(p, _)| p == path)
                        .map(|(_, c)| *c)
                        .unwrap_or(content);
                    let full = root.join(path);
                    std::fs::create_dir_all(full.parent().expect("parent")).expect("mkdir");
                    std::fs::write(&full, content).expect("write");
                }
                super::super::EmittedWorkspace {
                    root: root.clone(),
                    module_dir: root.join("src/v1/stage0/src"),
                    modules: vec!["a".to_string()],
                    crate_count: 2,
                    members: Vec::new(),
                    files: files.iter().map(|(p, _)| p.to_string()).collect(),
                }
            };
        let here = emitted_closure_identity(&workspace("here", &[])).expect("identity");
        let there = emitted_closure_identity(&workspace("there", &[])).expect("identity");
        let entry = emitted_closure_identity(&workspace(
            "entry",
            &[("src/main.rs", "fn main() { 1; }\n")],
        ))
        .expect("identity");
        let facade =
            emitted_closure_identity(&workspace("facade", &[("src/lib.rs", "pub mod b {}\n")]))
                .expect("identity");
        let _ = std::fs::remove_dir_all(&base);
        assert_eq!(
            here, there,
            "relocating identical files changed the identity"
        );
        assert_ne!(
            here, entry,
            "changing only the entry left the identity unchanged"
        );
        assert_ne!(
            here, facade,
            "changing only the facade left the identity unchanged"
        );
    }

    /// A HEAD SHARED BY EVERY FILE IS NOT THE CAUSE. The old summary was `file_refusals=2` and
    /// named neither file; this control reds on any rendering that drops a path, leads with the
    /// head, or tallies heads instead of fatal causes.
    #[test]
    fn the_refusal_summary_names_each_file_and_leads_with_the_fatal_cause() {
        let row = |path: &str, head: &str, fatal: &str, at: &str| NativeFileRefusalObserved {
            path: path.to_string(),
            head_reason: head.to_string(),
            fatal_reason: fatal.to_string(),
            fatal_at: at.to_string(),
        };
        let summary = native_file_refusal_summary(&[
            row("a.dag", "advisory_head_x", "parse_g0_tokens_remain", "12:5"),
            row(
                "b.dag",
                "advisory_head_x",
                "body_lowering_reason_x",
                "<unresolved-node>",
            ),
            row(
                "c.dag",
                "parse_g0_tokens_remain",
                "parse_g0_tokens_remain",
                "<whole-file>",
            ),
        ]);
        assert!(
            summary.contains("refused files=3 distinct_fatal_causes=2"),
            "{summary}"
        );
        assert!(
            summary.contains("fatal_cause 2x parse_g0_tokens_remain"),
            "{summary}"
        );
        assert!(
            summary.contains("fatal_cause 1x body_lowering_reason_x"),
            "{summary}"
        );
        assert!(!summary.contains("fatal_cause 2x advisory_head_x"));
        // EVERY SUPPLIED FILE, EXACTLY ONCE, AS ITS WHOLE LINE. Asserting a and c alone let a
        // rendering that dropped b pass (review on #13005); the expected line is derived per row,
        // so the head appears only where it differs from the cause.
        let expected = [
            "  refused a.dag at=12:5 fatal=parse_g0_tokens_remain head(advisory)=advisory_head_x",
            "  refused b.dag at=<unresolved-node> fatal=body_lowering_reason_x head(advisory)=advisory_head_x",
            "  refused c.dag at=<whole-file> fatal=parse_g0_tokens_remain",
        ];
        assert_eq!(
            each_line_exactly_once(&summary, &expected),
            Ok(()),
            "{summary}"
        );
        // THE MUTATIONS THE CHECK MUST RED ON: b's line dropped, and a's line duplicated.
        let dropped_b: String = summary
            .lines()
            .filter(|l| !l.contains("refused b.dag"))
            .collect::<Vec<_>>()
            .join("\n");
        assert_eq!(
            each_line_exactly_once(&dropped_b, &expected),
            Err(format!("{} appears 0 times", expected[1]))
        );
        let doubled_a = format!("{summary}\n{}", expected[0]);
        assert_eq!(
            each_line_exactly_once(&doubled_a, &expected),
            Err(format!("{} appears 2 times", expected[0]))
        );
    }

    fn each_line_exactly_once(summary: &str, expected: &[&str]) -> Result<(), String> {
        for line in expected {
            let n = summary.lines().filter(|l| l == line).count();
            if n != 1 {
                return Err(format!("{line} appears {n} times"));
            }
        }
        Ok(())
    }

    /// A FAILED BUILD'S ROOT OUTLIVES THE REFUSAL. Before this, the root dropped on the `Err`
    /// return and the emitted sources the error names were deleted; the control reds there
    /// (`exists()` false) and names the first error's span, which the old message did not carry.
    #[test]
    fn a_failed_emitted_build_retains_its_root_and_names_the_first_error() {
        use super::super::emitted_closure_compile_host as host;
        let base = std::env::temp_dir().join(format!("nlr-retain-{}", std::process::id()));
        std::fs::create_dir_all(&base).unwrap();
        let root = host::create_private_probe_root(&base).unwrap();
        let path = root.path().to_path_buf();
        let stderr = "error[E0308]: mismatched types\n --> src/m.rs:7:3\n";
        let verdict = host::CargoVerdict::Completed {
            status: 101,
            stderr_tail: stderr.to_string(),
            probe_line: None,
            probe_diagnostic: None,
            warning_count: 0,
            warning_headers: Vec::new(),
            cargo_network_retries: 0,
            first_error: host::first_rustc_error(stderr).map(Box::new),
        };
        let message = emitted_build_failed_refusal(root, &path.join("crate"), &verdict, "argv=[]");
        assert!(
            path.is_dir(),
            "the root was deleted with the refusal: {message}"
        );
        assert!(message.contains(&format!("retained_probe_root={}", path.display())));
        assert!(message.contains("first_error=error[E0308]: mismatched types @ src/m.rs:7:3"));
        let _ = std::fs::remove_dir_all(&base);
    }

    /// THE MARKER'S WORDS ARE CARRIED VERBATIM, NOT RE-DECIDED.
    ///
    /// This row is VERBATIM from an executed native run -- `session/sharp-bear-756` at
    /// `6032d50be7d`, where the emitted compiler built clean under `-D warnings`, adjudicated
    /// `universe=3992 population=3992`, and persisted 3,483,310 bytes of per-identity rows
    /// byte-for-byte verified. All 3992 carried `NativeTestRefused`. So this is a reading of the
    /// shape the real producer emits, not a hypothesis about it, and it needs no closure to run --
    /// which is the point: a decoder over a receipt surface must be reddable by handing it bytes.
    /// What the ROW MEANS is no longer this host's question:
    /// `v2.workflow.native_route_member_termination` `native_route_member_termination` decides it
    /// inside the emitted binary, and `v2.test.claim.native_route_member_termination` carries the
    /// discriminating rows (empty population, omitted identity, file refusals, a definite failure
    /// outranking an unobserved sibling, a Typed member reading as unobserved). What is asserted
    /// here is the boundary: the two words arrive, unchanged.
    const REAL_REFUSED_ROW: &str = r#"{"identity":{"module":"v2.test.v2_native_route","declaration":"a_divergence_is_refused"},"verdict":{"_variant":"NativeTestRefused","stage":{"_variant":"NativeTestStageContext"},"diagnostics":{"head":{"reason":"parse_g0_tokens_remain","at":{"_variant":"Textual","file":"src/v2/test/v2_native_route.dag","extent":{"_variant":"WholeFile"}},"correction":{"_variant":"Unavailable","reason":{"_variant":"UserInputBoundary"}}},"tail":[]}}}"#;

    /// An adjudicate marker as the emitted main prints it. The two words are named per control
    /// because WHICH word the authority minted is the fact under test; every other field is fixture.
    fn adjudicate_marker(
        rows: u64,
        universe: u64,
        file_refusals: u64,
        admitted: bool,
        summary: &str,
        member_termination: &str,
        termination: &str,
    ) -> String {
        format!(
            "{{\"_terminal\":\"complete\",\"mode\":\"adjudicate\",\"rows\":{rows},\"universe\":{universe},\"file_refusals\":{file_refusals},\"advised_files\":0,\"admitted\":{admitted},\"summary\":\"{summary}\",\"frontier\":\"held\",\"member_termination\":\"{member_termination}\",\"termination\":\"{termination}\"}}"
        )
    }

    #[test]
    fn a_real_refused_row_decodes_and_carries_the_authoritys_words() {
        let stdout = format!(
            "{REAL_REFUSED_ROW}\n{}\n",
            adjudicate_marker(
                1,
                1,
                0,
                false,
                "s",
                "subject_unreached",
                "subject_unreached"
            )
        );
        let out = parse_native_run_output(&stdout).expect("the real row must decode");
        assert_eq!(out.terminal.member_termination, "subject_unreached");
        assert_eq!(out.terminal.termination, "subject_unreached");
    }

    /// AN ADJUDICATE MARKER WITHOUT EITHER WORD REFUSES. The emitted main always prints both --
    /// `gunbc.invocation_termination` `invocation_termination_word` over the fold's answer, and over the
    /// fold under the lane's qualification -- so a marker missing one is a binary this host was not
    /// built against. Defaulting it would be the absorbing arm `gunbc.design_argument::fail_closed`
    /// refuses, and here the direction is the expensive one: the word that is missing IS the
    /// operand's exit status.
    #[test]
    fn an_adjudicate_marker_without_the_termination_words_refuses() {
        for (dropped, expected) in [
            ("member_termination", "carries no member_termination"),
            ("termination", "carries no termination"),
        ] {
            let marker = adjudicate_marker(0, 0, 0, true, "s", "held", "held")
                .replace(&format!(",\"{dropped}\":\"held\""), "");
            let cause = match parse_native_run_output(&format!("{marker}\n")) {
                Err(cause) => cause,
                Ok(_) => panic!("a marker without {dropped} must refuse, not default"),
            };
            assert!(cause.contains(expected), "got: {cause}");
        }
    }

    /// A POPULATION ROW MUST STILL CARRY A VERDICT. Dropping the arm decode must not drop the shape
    /// check: a row with no verdict is a malformed receipt, and this is the same predicate the
    /// persisted-receipt count reads over the same bytes. That a NEW verdict arm reads as unobserved
    /// rather than as a pass is no longer decided here -- `native_route_termination_step` and the
    /// emitted main's operator-visible match are both exhaustive over
    /// `v2.compiler.native_test_vocabulary` `NativeTestVerdict`, so a new arm refuses to BUILD.
    #[test]
    fn a_population_row_without_a_verdict_refuses() {
        let stdout = "{\"identity\":{\"module\":\"m\",\"declaration\":\"d\"}}\n";
        let cause = match parse_native_run_output(stdout) {
            Ok(_) => panic!("a population row without a verdict must refuse, not pass"),
            Err(cause) => cause,
        };
        assert!(
            cause.contains("population row carries no verdict"),
            "{cause}"
        );
    }

    /// STORAGE INTEGRITY, BOTH ARMS. The mutation is a SAME-COUNT substitution -- one verdict
    /// flipped, the row count untouched -- which is exactly the case the count check cannot see.
    /// It is performed on the persisted file after the run, then the read-back is compared, so the
    /// control exercises the comparison rather than a mocked version of it.
    #[test]
    fn a_same_count_substitution_in_the_persisted_rows_is_detected() {
        let dir = std::env::temp_dir().join(format!("dc655-tee-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let path = dir.join("rows.jsonl");
        let produced = b"{\"identity\":{\"module\":\"m\",\"declaration\":\"d\"},\"verdict\":\"NativeTestPassed\"}\n".to_vec();
        std::fs::write(&path, &produced).unwrap();

        // same record count, one verdict changed
        let substituted = String::from_utf8(produced.clone())
            .unwrap()
            .replace("NativeTestPassed", "NativeTestFailed");
        std::fs::write(&path, substituted.as_bytes()).unwrap();
        let read_back = std::fs::read(&path).unwrap();
        assert_eq!(
            read_back.iter().filter(|b| **b == b'\n').count(),
            produced.iter().filter(|b| **b == b'\n').count(),
            "the substitution must preserve the record count, or it is not testing what it claims"
        );
        assert_ne!(
            read_back, produced,
            "a flipped verdict must be visible as a byte difference -- this is the comparison the tee performs"
        );

        // positive control: unchanged bytes compare equal
        std::fs::write(&path, &produced).unwrap();
        assert_eq!(std::fs::read(&path).unwrap(), produced);
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// THE DISAGREEMENT ARM HAS AN EXECUTING RED, and it is authorable without an emitted
    /// compiler: run_native_binary takes a path, so a shell fixture can produce exactly the
    /// contradiction the arm exists for -- a marker claiming admitted while the process exits
    /// non-zero. Writing the check without this pair would have left a refusal nobody has watched
    /// fire, which is the state this PR has already had to repair twice.
    #[test]
    fn a_nonzero_exit_claiming_admitted_is_refused() {
        let marker = "{\"_terminal\":\"complete\",\"mode\":\"adjudicate\",\"rows\":0,\"universe\":0,\"file_refusals\":0,\"advised_files\":0,\"admitted\":true,\"summary\":\"s\",\"frontier\":\"held\",\"member_termination\":\"held\",\"termination\":\"held\"}";
        let result = run_native_binary(
            Path::new("/bin/sh"),
            &["-c".to_string(), format!("echo '{marker}'; exit 1")],
            None,
        );
        let cause = match result {
            Err(cause) => cause,
            Ok(_) => panic!("a non-zero exit claiming admitted must refuse"),
        };
        assert!(
            cause.contains("NativeRunStatusReceiptDisagree"),
            "the refusal must name the disagreement, got: {cause}"
        );
    }

    /// POSITIVE CONTROL: the same marker with a zero exit is accepted, so the arm above
    /// discriminates on the disagreement rather than on the fixture.
    #[test]
    fn a_zero_exit_claiming_admitted_is_accepted() {
        let marker = "{\"_terminal\":\"complete\",\"mode\":\"adjudicate\",\"rows\":0,\"universe\":0,\"file_refusals\":0,\"advised_files\":0,\"admitted\":true,\"summary\":\"s\",\"frontier\":\"held\",\"member_termination\":\"held\",\"termination\":\"held\"}";
        let parsed = run_native_binary(
            Path::new("/bin/sh"),
            &["-c".to_string(), format!("echo '{marker}'; exit 0")],
            None,
        )
        .expect("a zero exit agreeing with an admitted marker is the ordinary accepted run");
        assert!(parsed.terminal.admitted);
    }

    /// THE OTHER DIRECTION, which main's unconditional status gate could not catch: a zero exit
    /// carrying a REFUSED receipt is equally a disagreement between two observations of one run.
    #[test]
    fn a_zero_exit_claiming_refused_is_refused() {
        let marker = "{\"_terminal\":\"complete\",\"mode\":\"adjudicate\",\"rows\":0,\"universe\":0,\"file_refusals\":0,\"advised_files\":0,\"admitted\":false,\"summary\":\"s\",\"frontier\":\"held\",\"member_termination\":\"held\",\"termination\":\"subject_unreached\"}";
        let result = run_native_binary(
            Path::new("/bin/sh"),
            &["-c".to_string(), format!("echo '{marker}'; exit 0")],
            None,
        );
        let cause = match result {
            Err(cause) => cause,
            Ok(_) => panic!("a zero exit claiming refused must refuse"),
        };
        assert!(
            cause.contains("NativeRunStatusReceiptDisagree"),
            "got: {cause}"
        );
    }

    /// EXIT 2 WITH NO MARKER STILL REFUSES, and it refuses at the PARSE rather than at the
    /// agreement arm -- the driver that exits before doing work prints no terminal marker, so
    /// there is no `admitted` to disagree with. Enrolled because "refused before work" and
    /// "disagreed about the verdict" are different causes and a reader must not see one reported
    /// as the other.
    #[test]
    fn an_early_refusal_with_no_marker_refuses_at_the_parse() {
        let result = run_native_binary(
            Path::new("/bin/sh"),
            &["-c".to_string(), "exit 2".to_string()],
            None,
        );
        let cause = match result {
            Err(cause) => cause,
            Ok(_) => panic!("a marker-less stream must refuse"),
        };
        assert!(
            cause.contains("printed no terminal marker"),
            "an early refusal is a missing marker, not a disagreement, got: {cause}"
        );
    }

    /// THE MARKER IS THE VERDICT SURFACE, AND A REFUSED ADMISSION MUST SURVIVE THE PARSE. The
    /// binary exits non-zero on a refused admission after printing its summary, so the host must
    /// read the marker rather than treat the exit status as the whole answer.
    #[test]
    fn terminal_marker_carries_the_refused_admission_summary() {
        let stdout = concat!(
            "{\"file_refusal\":{\"path\":\"a.dag\",",
            "\"chain\":{\"head\":{\"reason\":\"f\",\"at\":{\"_variant\":\"FileRefusalAtWholeFile\"}},\"tail\":[]}}}\n",
            "{\"_terminal\":\"complete\",\"mode\":\"adjudicate\",\"rows\":3,\"universe\":3,",
            "\"file_refusals\":1,\"advised_files\":0,\"admitted\":false,\"summary\":\"REFUSED: population_omissions_present\",\"frontier\":\"held\",\"member_termination\":\"held\",\"termination\":\"subject_unreached\"}\n"
        );
        let parsed = parse_native_run_output(stdout).expect("the marker parses");
        assert!(!parsed.terminal.admitted);
        assert_eq!(
            parsed.terminal.summary,
            "REFUSED: population_omissions_present"
        );
        assert_eq!(parsed.file_refusals.len(), 1);
        assert_eq!(parsed.file_refusals[0].fatal_reason, "f");
    }

    /// THE FATAL LINK'S POSITION REACHES THE SUMMARY, AND A ROW WITHOUT ONE REFUSES. Before the
    /// chain, a file_refusal row carried three symbols and 0 positioned lines. The row below is
    /// the shape `serde_json` gives `NativeTestFileRefusal` with a two-link chain: the advisory
    /// head at an invariant port, the fatal at line 12 byte column 5.
    #[test]
    fn a_file_refusal_row_decodes_its_fatal_line_and_byte_column() {
        let marker = "{\"_terminal\":\"complete\",\"mode\":\"adjudicate\",\"rows\":0,\"universe\":0,\"file_refusals\":1,\"advised_files\":0,\"admitted\":false,\"summary\":\"s\",\"frontier\":\"held\",\"member_termination\":\"held\",\"termination\":\"subject_unreached\"}";
        let located = format!(
            "{{\"file_refusal\":{{\"path\":\"a.dag\",\"module\":{{\"_variant\":\"Absent\"}},\"chain\":{{\"head\":{{\"reason\":\"advisory_head_x\",\"at\":{{\"_variant\":\"FileRefusalAtInvariant\",\"invariant\":\"grammar_choice_overlap\"}}}},\"tail\":[{{\"reason\":\"parse_g0_tokens_remain\",\"at\":{{\"_variant\":\"FileRefusalAtLine\",\"line\":12,\"byte_column\":{{\"value\":5}}}}}}]}}}}}}\n{marker}\n"
        );
        let parsed = parse_native_run_output(&located).expect("a located row parses");
        assert_eq!(parsed.file_refusals[0].fatal_at, "12:5");
        // Both reasons are DERIVED from the chain: the head link's and the last link's.
        assert_eq!(parsed.file_refusals[0].head_reason, "advisory_head_x");
        assert_eq!(
            parsed.file_refusals[0].fatal_reason,
            "parse_g0_tokens_remain"
        );
        assert!(native_file_refusal_summary(&parsed.file_refusals)
            .contains("refused a.dag at=12:5 fatal=parse_g0_tokens_remain"));
        // The pre-chain row shape: three symbols, no position. It must refuse, not print a cause
        // with no locus.
        let unlocated = format!(
            "{{\"file_refusal\":{{\"path\":\"a.dag\",\"head_reason\":\"h\",\"fatal_reason\":\"f\"}}}}\n{marker}\n"
        );
        // Asserted by CAUSE, not by is_err: a marker the decoder rejects for another reason would
        // also be an error, and this arm passed that way once (after #13022 made advised_files
        // required) while proving nothing about the chain.
        let cause = match parse_native_run_output(&unlocated) {
            Err(cause) => cause,
            Ok(_) => panic!("a row with no chain must refuse"),
        };
        assert!(cause.contains("carries no chain"), "got: {cause}");
        // A chain with no head refuses: the row is non-empty by construction, so a missing head is
        // a producer or decoder defect, never a refusal with no cause.
        let headless = format!(
            "{{\"file_refusal\":{{\"path\":\"a.dag\",\"chain\":{{\"tail\":[]}}}}}}\n{marker}\n"
        );
        let cause = match parse_native_run_output(&headless) {
            Err(cause) => cause,
            Ok(_) => panic!("a chain with no head must refuse"),
        };
        assert!(cause.contains("carries no head"), "got: {cause}");
        // An arm the vocabulary does not declare is a decoder refusal, never a blank position.
        assert!(file_refusal_at_text(&serde_json::json!({"_variant": "Somewhere"})).is_err());
    }

    #[test]
    fn file_refusal_at_text_renders_other_file_line_with_its_column() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtOtherFileLine",
            "file": "b.dag",
            "line": 7,
            "byte_column": { "value": 3 }
        });
        assert_eq!(
            file_refusal_at_text(&at).expect("renders the owner's line"),
            "<other-file \"b.dag\" at 7:3>"
        );
        let bare = serde_json::json!({
            "_variant": "FileRefusalAtOtherFileLine",
            "file": "b.dag",
            "line": 7,
            "byte_column": 3
        });
        assert!(file_refusal_at_text(&bare)
            .unwrap_err()
            .contains("byte_column carries no value"));
    }

    #[test]
    fn file_refusal_at_text_renders_synthetic_occurrence_and_refuses_a_nearer_name() {
        let at = serde_json::json!({ "_variant": "FileRefusalAtOccurrenceSynthetic" });
        assert_eq!(
            file_refusal_at_text(&at).expect("renders the synthetic answer"),
            "<occurrence-synthetic>"
        );
        let near = serde_json::json!({ "_variant": "FileRefusalAtSynthetic" });
        assert!(file_refusal_at_text(&near)
            .unwrap_err()
            .contains("unknown file refusal locus variant"));
    }

    #[test]
    fn file_refusal_at_text_renders_unowned_occurrence_by_its_number() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtOccurrenceUnowned",
            "occurrence": { "value": 7 }
        });
        assert_eq!(
            file_refusal_at_text(&at).expect("names the occurrence"),
            "<occurrence-unowned 7>"
        );
        let unbranded = serde_json::json!({
            "_variant": "FileRefusalAtOccurrenceUnowned",
            "occurrence": 7
        });
        assert!(file_refusal_at_text(&unbranded)
            .unwrap_err()
            .contains("occurrence carries no value"));
    }

    #[test]
    fn file_refusal_at_text_renders_file_not_absorbed_and_refuses_without_its_file() {
        let at = serde_json::json!({ "_variant": "FileRefusalAtFileNotAbsorbed", "file": "b.dag" });
        assert_eq!(
            file_refusal_at_text(&at).expect("names the unread file"),
            "<file-not-absorbed \"b.dag\">"
        );
        let nameless = serde_json::json!({ "_variant": "FileRefusalAtFileNotAbsorbed" });
        assert!(file_refusal_at_text(&nameless)
            .unwrap_err()
            .contains("carries no file"));
    }

    #[test]
    fn file_refusal_at_text_names_the_occurrence_and_the_file_whose_table_lacks_it() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtSpanNotRecorded",
            "occurrence": { "value": 4 },
            "file": "b.dag"
        });
        assert_eq!(
            file_refusal_at_text(&at).expect("names the unrecorded span's occurrence and its file"),
            "<span-not-recorded 4 in \"b.dag\">"
        );
        let nameless = serde_json::json!({ "_variant": "FileRefusalAtSpanNotRecorded" });
        assert!(file_refusal_at_text(&nameless)
            .unwrap_err()
            .contains("carries no occurrence"));
        let fileless = serde_json::json!({
            "_variant": "FileRefusalAtSpanNotRecorded",
            "occurrence": { "value": 4 }
        });
        assert!(file_refusal_at_text(&fileless)
            .unwrap_err()
            .contains("carries no file"));
    }

    #[test]
    fn file_refusal_at_text_refuses_a_line_that_is_not_a_number() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtLine",
            "line": "7",
            "byte_column": { "value": 3 }
        });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field line is not a whole number"));
    }

    #[test]
    fn file_refusal_at_text_refuses_a_column_whose_value_is_not_a_number() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtLine",
            "line": 7,
            "byte_column": { "value": "x" }
        });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field byte_column value is not a whole number"));
    }

    #[test]
    fn file_refusal_at_text_refuses_a_file_that_is_not_a_name() {
        let at = serde_json::json!({ "_variant": "FileRefusalAtOtherFile", "file": false });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field file is not a file name"));
    }

    #[test]
    fn file_refusal_at_text_refuses_an_other_file_line_without_a_numbered_line() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtOtherFileLine",
            "file": "b.dag",
            "line": null,
            "byte_column": { "value": 3 }
        });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field line is not a whole number"));
    }

    #[test]
    fn file_refusal_at_text_refuses_an_unowned_occurrence_without_a_number() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtOccurrenceUnowned",
            "occurrence": { "value": "x" }
        });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field occurrence value is not a whole number"));
    }

    #[test]
    fn file_refusal_at_text_refuses_a_not_absorbed_place_without_a_file_name() {
        let at = serde_json::json!({ "_variant": "FileRefusalAtFileNotAbsorbed", "file": 5 });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field file is not a file name"));
    }

    #[test]
    fn file_refusal_at_text_refuses_a_span_not_recorded_without_a_recorded_number() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtSpanNotRecorded",
            "occurrence": 4,
            "file": "b.dag"
        });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field occurrence carries no value"));
    }

    #[test]
    fn file_refusal_at_text_refuses_a_line_of_zero() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtLine",
            "line": 0,
            "byte_column": { "value": 1 }
        });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field line is not a positive whole number"));
    }

    #[test]
    fn file_refusal_at_text_refuses_a_column_of_zero() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtLine",
            "line": 1,
            "byte_column": { "value": 0 }
        });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field byte_column value is not a positive whole number"));
    }

    #[test]
    fn file_refusal_at_text_refuses_an_invariant_that_is_not_a_name() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtInvariant",
            "invariant": false
        });
        assert!(file_refusal_at_text(&at)
            .unwrap_err()
            .contains("field invariant is not a name"));
    }

    #[test]
    fn file_refusal_at_text_refuses_a_declaration_that_is_not_a_qualified_name() {
        let number = serde_json::json!({
            "_variant": "FileRefusalAtDeclaration",
            "declaration": 5
        });
        assert!(file_refusal_at_text(&number)
            .unwrap_err()
            .contains("field declaration is not a qualified name"));
        let record = serde_json::json!({
            "_variant": "FileRefusalAtDeclaration",
            "declaration": {}
        });
        assert!(file_refusal_at_text(&record)
            .unwrap_err()
            .contains("field declaration is not a qualified name"));
        let unnamed = serde_json::json!({
            "_variant": "FileRefusalAtDeclaration",
            "declaration": [5]
        });
        assert!(file_refusal_at_text(&unnamed)
            .unwrap_err()
            .contains("carries a part that is not a name"));
    }

    #[test]
    fn file_refusal_at_text_renders_a_declaration_by_its_parts() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtDeclaration",
            "declaration": ["T", "A"]
        });
        assert_eq!(
            file_refusal_at_text(&at).expect("renders the qualified name"),
            "<declaration [\"T\",\"A\"]>"
        );
        let missing = serde_json::json!({ "_variant": "FileRefusalAtDeclaration" });
        assert!(file_refusal_at_text(&missing)
            .unwrap_err()
            .contains("carries no declaration"));
    }

    #[test]
    fn file_refusal_at_text_renders_an_empty_qualified_name() {
        let at = serde_json::json!({
            "_variant": "FileRefusalAtDeclaration",
            "declaration": []
        });
        assert_eq!(
            file_refusal_at_text(&at).expect("the empty list is writable as std.algebra.Empty"),
            "<declaration []>"
        );
    }

    /// ACCEPTED FILES' ADVISORIES ARE DECODED BY IDENTITY AND COUNTED. Two accepted files, one
    /// carrying two advisories: both rows decode with their reasons in chain order, and the summary
    /// tallies the shared reason twice and the other once.
    #[test]
    fn accepted_file_advisories_decode_and_tally_by_reason() {
        let stdout = concat!(
            "{\"accepted_file_advisories\":{\"path\":\"a.dag\",\"head\":\"r\",\"tail\":[\"s\"]}}\n",
            "{\"accepted_file_advisories\":{\"path\":\"b.dag\",\"head\":\"r\",\"tail\":[]}}\n",
            "{\"_terminal\":\"complete\",\"mode\":\"census\",\"file_refusals\":0,\"advised_files\":2}\n"
        );
        let parsed = parse_native_run_output(stdout).expect("advisory rows decode");
        assert_eq!(parsed.advised_files.len(), 2);
        assert_eq!(parsed.advised_files[0].reasons, vec!["r", "s"]);
        let summary = native_file_advisories_summary(&parsed.advised_files);
        assert!(
            summary.contains(
                "accepted files with advisories=2 advisories=3 distinct_advisory_reasons=2"
            ),
            "got: {summary}"
        );
        assert!(summary.contains("advisory 2x r"), "got: {summary}");
        assert!(
            summary.contains("advised a.dag reasons=r,s"),
            "got: {summary}"
        );
    }

    /// THE MARKER'S COUNT AND THE ROWS MUST AGREE. A run that reports more advised files than it
    /// printed rows dropped some, and the decode refuses rather than reporting the short list.
    #[test]
    fn advised_files_count_disagreeing_with_rows_refuses() {
        let stdout = concat!(
            "{\"accepted_file_advisories\":{\"path\":\"a.dag\",\"head\":\"r\",\"tail\":[]}}\n",
            "{\"_terminal\":\"complete\",\"mode\":\"census\",\"file_refusals\":0,\"advised_files\":2}\n"
        );
        let cause = match parse_native_run_output(stdout) {
            Err(cause) => cause,
            Ok(_) => panic!("a short advisory list must refuse"),
        };
        assert!(cause.contains("advised_files=2"), "got: {cause}");
    }

    /// NO MARKER IS A REFUSAL, NEVER A GREEN. A run that crashed mid-population prints rows and
    /// then stops; the absence of the terminal line is the only evidence of the truncation, so
    /// the parse must refuse it.
    #[test]
    fn a_missing_terminal_marker_refuses() {
        let stdout =
            "{\"identity\":{\"module\":\"v2.test.a\",\"declaration\":\"t\"},\"verdict\":\"NativeTestPassed\"}\n";
        assert!(parse_native_run_output(stdout).is_err());
    }

    /// AN ADJUDICATE MARKER WITHOUT THE FRONTIER WORD REFUSES. The emitted main always prints
    /// `v2.workflow.native_frontier_ratchet` `native_frontier_verdict_word` on it, so its absence means
    /// the binary is not the one this host was built against; defaulting it would be the
    /// absorbing arm.
    #[test]
    fn an_adjudicate_marker_without_frontier_refuses() {
        let stdout = "{\"_terminal\":\"complete\",\"mode\":\"adjudicate\",\"rows\":0,\"universe\":0,\"file_refusals\":0,\"advised_files\":0,\"admitted\":true,\"summary\":\"s\"}\n";
        let cause = match parse_native_run_output(stdout) {
            Err(cause) => cause,
            Ok(_) => panic!("a marker without frontier must refuse"),
        };
        assert!(cause.contains("carries no frontier"), "got: {cause}");
    }
}

/// THE EMIT PROBE'S OWN DISCRIMINATING EVIDENCE.
///
/// These are SUPPLIED-VALUE claims over one interface -- `adjudicate_cli_emit_probe` decides a
/// termination plus a rendered refusal, and both are values, so constructing them IS the mechanism
/// (gunbc.design_argument::witness_one_interface). The pairing obligation is discharged by the instrument itself: the real path
/// spawns the built binary and feeds this same function its real output, and deleting that spawn
/// makes `//gunbc/instruments:v2-native-cli` stop observing the door entirely.
///
/// EACH ARM EXISTS BECAUSE THE PREVIOUS CUT ADMITTED IT. The first version compared
/// `status == Some(0)` and then tested `stderr.contains(...)`, so a signal-killed run that had
/// already printed a plausible diagnostic passed both tests and was recorded as `exit 0` by
/// `unwrap_or_default()`.
#[cfg(test)]
mod cli_emit_probe_tests {
    use super::*;

    fn run(status: Option<i32>, stdout: &str, stderr: &str) -> CliDoorRun {
        CliDoorRun {
            status,
            stdout: stdout.to_string(),
            stderr: stderr.to_string(),
        }
    }

    /// THE CURRENT RENDERING, AND THE FIXTURE THAT USED TO BE HERE WAS THE OLD ONE.
    ///
    /// gunbc#11965/#11985 located every link: `lens_verdict_diagnostic_located_text` emits
    /// `<reason> @ <locus>`. The previous fixture fed bare reasons, so these controls stayed green
    /// while a CORRECT refusal from the built binary decoded as `DeterminingReasonDiffers` -- the
    /// designed-fixture failure gunbc.design_argument::single_authority names, where the claim survives the world it was
    /// written against moving.
    /// The door's stdout for a closure whose one member is the fixture, as
    /// `closure_emission_json` renders it: the fixture's emitted text inside the carrier.
    fn carrier(emitted: &str) -> String {
        serde_json::json!({
            "entry": CLI_DOOR_ENTRY_MODULE,
            "members": [CLI_DOOR_ENTRY_MODULE],
            "modules": [{ "module": CLI_DOOR_ENTRY_MODULE, "emitted": emitted }]
        })
        .to_string()
    }

    fn carrier_refused(reason: &str) -> String {
        serde_json::json!({
            "entry": CLI_DOOR_ENTRY_MODULE,
            "members": [CLI_DOOR_ENTRY_MODULE],
            "modules": [{ "module": CLI_DOOR_ENTRY_MODULE, "refused": reason }]
        })
        .to_string()
    }

    /// A WRONG-TYPED ARM FIELD REFUSES; IT IS NEVER READ AS ABSENT. `"emitted": 5` beside a
    /// `refused` string would otherwise decode as a clean refusal. The positive control is the
    /// same arm with the stray field removed.
    #[test]
    fn a_wrong_typed_arm_field_refuses_rather_than_reading_as_absent() {
        let stray = serde_json::json!({
            "modules": [{ "module": CLI_DOOR_ENTRY_MODULE, "emitted": 5, "refused": "r" }]
        })
        .to_string();
        let cause = match cli_door_member_arm(&stray, CLI_DOOR_ENTRY_MODULE) {
            Err(cause) => cause,
            Ok(_) => panic!("a non-string `emitted` must refuse"),
        };
        assert!(cause.contains("non-string `emitted`"), "got: {cause}");
        assert!(matches!(
            cli_door_member_arm(&carrier_refused("r"), CLI_DOOR_ENTRY_MODULE),
            Ok(CliDoorMemberArm::Refused(r)) if r == "r"
        ));
    }

    fn located_pinned_refusal() -> String {
        // THE REAL SHAPE, transcribed from the built binary's own stderr: a run of
        // `infer_grounding_not_derived` ADVISORIES and a final
        // `translate_rejected_grounding_not_derived` FATAL. The advisory in front is what makes this
        // fixture discriminating -- a decoder matching anywhere in the chain would accept it while
        // pinning the wrong symbol, which is the defect the first real run exposed.
        "REFUSED: the closure did not emit; diagnostic chain: infer_grounding_not_derived @ <node occurrence #15> -> infer_grounding_not_derived @ <synthetic node occurrence> -> translate_rejected_grounding_not_derived @ <synthetic node occurrence> | FATAL AT <synthetic node occurrence>"
            .to_string()
    }

    /// THE COMPILER ORACLE IS SUPPLIED. Every arm but the exit-0 one never consults it; the exit-0
    /// rows below supply the answer they are about, so they discriminate the partition rather than
    /// a toolchain.
    fn adjudicate(r: &CliDoorRun) -> CliEmitProbeVerdict {
        adjudicate_cli_emit_probe(r, &|_| Err("stub: the compiler refused".to_string()))
    }

    fn adjudicate_with_rust(r: &CliDoorRun) -> CliEmitProbeVerdict {
        adjudicate_cli_emit_probe(r, &|_| Ok(()))
    }

    /// THE SHAPE OF THE BODY REFUSAL THE PROBE PINNED UNTIL THE RENDERING LANDED: one located link whose reason is the body refusal, in the
    /// rendering the door's fold produced when run over the fixture's declaration (`v2_cli_run`,
    /// gunbc#12207). The byte range is illustrative -- the adjudication reads the reason and requires a
    /// locus, and does not compare offsets.
    fn located_body_refusal() -> String {
        format!(
            "REFUSED: the closure did not emit; diagnostic chain: {CLI_DOOR_EMIT_BODY_REFUSAL} @ fixtures/native_cli_door/dag/gunbc/native_cli_door_probe.dag bytes 43..47 | FATAL AT fixtures/native_cli_door/dag/gunbc/native_cli_door_probe.dag bytes 43..47"
        )
    }

    /// REFUSED: the body refusal this probe pinned before the rendering landed -- the regression.
    #[test]
    fn the_old_body_refusal_is_a_regression() {
        match adjudicate(&run(
            Some(1),
            &carrier_refused(CLI_DOOR_EMIT_BODY_REFUSAL),
            &located_body_refusal(),
        )) {
            CliEmitProbeVerdict::BodyRefusalReturned { locus } => {
                assert!(locus.contains("native_cli_door_probe.dag bytes 43..47"));
            }
            other => panic!("expected BodyRefusalReturned, got {other:?}"),
        }
    }

    /// REFUSED: THE EMISSION #12197 ADMITTED -- exit 0 and the declaration's NAME, with the value
    /// dropped and the text a record rendering. Name-only was the over-claim; it is the class
    /// returning, even with a compiler stub that would accept anything.
    #[test]
    fn a_name_only_emission_is_the_dropped_body_returning() {
        let emitted = format!(
            "{{ door_probe: {{ {CLI_DOOR_EMITTED_WITNESS}: ( {{  }}) -> (i32) -> i32 }} }}"
        );
        match adjudicate_with_rust(&run(Some(0), &carrier(&emitted), "")) {
            CliEmitProbeVerdict::EmittedWithoutSubstance {
                names_declaration,
                carries_value,
                rust_verdict,
                ..
            } => {
                assert!(names_declaration);
                assert!(!carries_value);
                assert!(rust_verdict.is_err());
            }
            other => panic!("expected EmittedWithoutSubstance, got {other:?}"),
        }
    }

    /// REFUSED: name and value present, but the text is not Rust the compiler accepts.
    #[test]
    fn name_and_value_in_text_the_compiler_refuses_fails() {
        let emitted = format!("{{ {CLI_DOOR_EMITTED_WITNESS}: {CLI_DOOR_EMITTED_VALUE} }}");
        match adjudicate(&run(Some(0), &carrier(&emitted), "")) {
            CliEmitProbeVerdict::EmittedWithoutSubstance {
                names_declaration: true,
                carries_value: true,
                rust_verdict: Err(_),
                ..
            } => {}
            other => panic!("expected EmittedWithoutSubstance, got {other:?}"),
        }
    }

    /// REFUSED: an empty emission exits 0 too.
    #[test]
    fn an_empty_emission_fails() {
        assert!(matches!(
            adjudicate_with_rust(&run(Some(0), "", "")),
            CliEmitProbeVerdict::EmittedWithoutSubstance {
                stdout_bytes: 0,
                ..
            }
        ));
    }

    /// ACCEPTED: name, value and a compiler that accepts -- the one admitting arm. The text is what
    /// the door's fold emits for the fixture (`v2_cli_run` over `gunbc.native_cli_door_probe`).
    #[test]
    fn a_rust_emission_carrying_the_value_passes() {
        let emitted =
            format!("fn {CLI_DOOR_EMITTED_WITNESS}() -> i32 {{ {CLI_DOOR_EMITTED_VALUE} }}\n\n");
        let stdout = carrier(&emitted);
        assert!(matches!(
            adjudicate_with_rust(&run(Some(0), &stdout, "")),
            CliEmitProbeVerdict::EmissionHolds { stdout_bytes } if stdout_bytes == stdout.len()
        ));
    }

    /// REFUSED: the SAME text with a compiler that refuses it. Only the oracle's answer differs, so
    /// the admitting arm is shown to depend on the compiler and not on name and value alone.
    #[test]
    fn the_same_emission_the_compiler_refuses_fails() {
        let emitted =
            format!("fn {CLI_DOOR_EMITTED_WITNESS}() -> i32 {{ {CLI_DOOR_EMITTED_VALUE} }}\n\n");
        assert!(matches!(
            adjudicate(&run(Some(0), &carrier(&emitted), "")),
            CliEmitProbeVerdict::EmittedWithoutSubstance {
                rust_verdict: Err(_),
                ..
            }
        ));
    }

    /// REFUSED: the grounding limitation the probe pinned before #12197.
    /// A member refusal writes the carrier AND fails the process; the determining reason is still
    /// read from the rendered chain on stderr, so the old body refusal is still the regression.
    #[test]
    fn a_member_refusal_carrying_the_carrier_is_judged_by_its_rendered_reason() {
        match adjudicate(&run(
            Some(1),
            &carrier_refused(CLI_DOOR_EMIT_BODY_REFUSAL),
            &located_body_refusal(),
        )) {
            CliEmitProbeVerdict::BodyRefusalReturned { .. } => {}
            other => panic!("expected BodyRefusalReturned, got {other:?}"),
        }
    }

    /// REFUSED: the carrier's arm names a DIFFERENT refusal than the one stderr renders, so a refusal
    /// cannot pass by rendering the pinned cause over a carrier that says otherwise.
    #[test]
    fn a_carried_reason_that_differs_from_the_rendered_one_fails() {
        assert!(matches!(
            adjudicate(&run(
                Some(1),
                &carrier_refused(CLI_DOOR_EMIT_LIMITATION),
                &located_body_refusal(),
            )),
            CliEmitProbeVerdict::CarrierContradictsRendering { .. }
        ));
    }

    /// REFUSED: an emitted arm under a refusal status contradicts the rendering.
    #[test]
    fn an_emitted_arm_under_a_refusal_fails() {
        assert!(matches!(
            adjudicate(&run(
                Some(1),
                &carrier("fn x() {}"),
                &located_body_refusal()
            )),
            CliEmitProbeVerdict::CarrierContradictsRendering { .. }
        ));
    }

    /// REFUSED: status 1, EMPTY stdout, and the located body refusal on stderr -- exactly what the
    /// door produced before its main wrote the fold's text on every status. It must not pass as the
    /// pinned body refusal.
    #[test]
    fn a_body_refusal_without_its_carrier_is_not_the_pinned_arm() {
        assert!(matches!(
            adjudicate(&run(Some(1), "", &located_body_refusal())),
            CliEmitProbeVerdict::MemberRefusalCarrierMissing { .. }
        ));
    }

    /// THE GENERATED MAIN WRITES THE FOLD'S TEXT ONCE, BEFORE IT DISPATCHES ON THE STATUS: removing the
    /// write, duplicating it into the arms, or moving it after the dispatch reds here, so no per-status
    /// write can drift from the fold that decides the text.
    #[test]
    fn the_cli_main_writes_the_fold_text_once_before_the_status_dispatch() {
        let main = crate::v1_compiler_emit_rust::emit_native_cli_driver_main_rs(
            "crate_x".to_string(),
            "pipeline_x".to_string(),
            std::rc::Rc::new(im::Vector::new()),
        );
        let source = main.content.as_str();
        let write = "print!(\"{text}\");";
        let dispatch = "match &*v2_cli_exit(outcome)";
        assert_eq!(
            source.matches(write).count(),
            1,
            "exactly one write of the fold's text"
        );
        let at_write = source.find(write).expect("the write");
        let at_dispatch = source.find(dispatch).expect("the status dispatch");
        assert!(
            at_write < at_dispatch,
            "the write precedes the status dispatch"
        );
    }

    /// REFUSED: exit 0 with the fixture's arm refused is not an emission, whatever else the carrier says.
    #[test]
    fn exit_zero_with_the_fixture_arm_refused_fails() {
        assert!(matches!(
            adjudicate_with_rust(&run(
                Some(0),
                &carrier_refused(CLI_DOOR_EMIT_BODY_REFUSAL),
                ""
            )),
            CliEmitProbeVerdict::EmittedWithoutSubstance { .. }
        ));
    }

    #[test]
    fn the_old_grounding_refusal_is_a_regression() {
        match adjudicate(&run(Some(1), "", &located_pinned_refusal())) {
            CliEmitProbeVerdict::GroundingLimitationReturned { locus } => {
                assert_eq!(locus, "<synthetic node occurrence>");
            }
            other => panic!("expected GroundingLimitationReturned, got {other:?}"),
        }
    }

    /// REFUSED: the same output with a SIGNAL. Byte-identical stderr; only the termination differs.
    #[test]
    fn the_same_output_with_a_signal_fails() {
        assert!(matches!(
            adjudicate(&run(None, "", &located_pinned_refusal())),
            CliEmitProbeVerdict::TerminatedBySignal
        ));
    }

    /// REFUSED: the same output with an UNEXPECTED CODE. 101 is a Rust panic's status, and plausible
    /// stderr beside it is exactly the crash-as-refusal this arm exists to reject.
    #[test]
    fn the_same_output_with_an_unexpected_code_fails() {
        assert!(matches!(
            adjudicate(&run(Some(101), "", &located_pinned_refusal())),
            CliEmitProbeVerdict::UnexpectedExitCode { status: 101 }
        ));
    }

    /// REFUSED: a DIFFERENT determining reason, whose chain still mentions the pinned word.
    #[test]
    fn a_different_determining_reason_fails() {
        // THE PINNED REASON SITS IN A NON-FINAL LINK. This is the control's whole point: the fatal
        // is the LAST link, so a record that mentions `translate_rejected_grounding_not_derived`
        // earlier and ends somewhere else must REFUSE. Using the old advisory here tested nothing
        // about the current pin -- it could not distinguish "reads the last link" from "matches the
        // pinned word anywhere".
        let stderr = "REFUSED: the closure did not emit; diagnostic chain: translate_rejected_grounding_not_derived @ <synthetic node occurrence> -> parse_g0_tokens_remain @ dag/extdeps/access/posix_effective_principal_read_op.dag bytes 1295..1302 | FATAL AT dag/extdeps/access/posix_effective_principal_read_op.dag bytes 1295..1302";
        match adjudicate(&run(Some(1), "", stderr)) {
            CliEmitProbeVerdict::DeterminingReasonDiffers { determining, locus } => {
                assert_eq!(determining, "parse_g0_tokens_remain");
                assert!(locus.contains("posix_effective_principal_read_op.dag"));
            }
            other => panic!("expected DeterminingReasonDiffers, got {other:?}"),
        }
    }

    /// REFUSED: the record is TRUNCATED AFTER THE MARKER — ` | FATAL AT` with nothing following.
    /// `split_once` hands back an empty tail, and the previous cut discarded that tail entirely, so
    /// this parsed as a complete record with a fatal location nobody wrote.
    #[test]
    fn a_record_truncated_after_the_fatal_marker_fails() {
        let stderr = "REFUSED: the closure did not emit; diagnostic chain: translate_rejected_grounding_not_derived @ <synthetic node occurrence> | FATAL AT ";
        assert!(matches!(
            adjudicate(&run(Some(1), "", stderr)),
            CliEmitProbeVerdict::RefusalNotRendered
        ));
    }

    /// REFUSED: a CONTRADICTING suffix. `diagnostics_fatal` picks the last link and the locus is
    /// rendered from THAT diagnostic, so a `FATAL AT` naming somewhere else is self-contradictory —
    /// the probe cannot claim to have read the fatal from a record that disagrees with itself.
    #[test]
    fn a_contradicting_fatal_location_fails() {
        let stderr = "REFUSED: the closure did not emit; diagnostic chain: translate_rejected_grounding_not_derived @ <synthetic node occurrence> | FATAL AT other.dag bytes 1..2";
        assert!(matches!(
            adjudicate(&run(Some(1), "", stderr)),
            CliEmitProbeVerdict::RefusalNotRendered
        ));
    }

    /// REFUSED: a STRAY prefix. `contains("REFUSED: ")` is a presence test, not framing: a relayed
    /// line mentioning it, followed by an unframed chain, satisfied the old check.
    #[test]
    fn a_stray_refused_prefix_with_an_unframed_chain_fails() {
        let stderr = "note: the child said REFUSED: earlier\n                      the closure did not emit; diagnostic chain: translate_rejected_grounding_not_derived @ <synthetic node occurrence> | FATAL AT <synthetic node occurrence>";
        assert!(matches!(
            adjudicate(&run(Some(1), "", stderr)),
            CliEmitProbeVerdict::RefusalNotRendered
        ));
    }

    /// REFUSED: a TRUNCATED render. `split(" | FATAL AT").next()` returns the whole input when the
    /// delimiter is absent, so this decoded as complete before the delimiter was required.
    #[test]
    fn a_truncated_render_without_the_fatal_delimiter_fails() {
        let stderr = "REFUSED: the closure did not emit; diagnostic chain: translate_rejected_grounding_not_derived @ <synthetic node occurrence>";
        assert!(matches!(
            adjudicate(&run(Some(1), "", stderr)),
            CliEmitProbeVerdict::RefusalNotRendered
        ));
    }

    /// REFUSED: a MALFORMED render -- an unlocated last link is not the current contract.
    #[test]
    fn an_unlocated_last_link_fails() {
        let stderr = "REFUSED: the closure did not emit; diagnostic chain: translate_rejected_grounding_not_derived | FATAL AT <synthetic node occurrence>";
        assert!(matches!(
            adjudicate(&run(Some(1), "", stderr)),
            CliEmitProbeVerdict::RefusalNotRendered
        ));
    }

    /// REFUSED: no `REFUSED: ` prefix at all.
    #[test]
    fn output_without_the_refused_prefix_fails() {
        assert!(matches!(
            adjudicate(&run(Some(1), "", "thread 'main' panicked at src/main.rs")),
            CliEmitProbeVerdict::RefusalNotRendered
        ));
    }

    /// THE NO-ENTRY ARM'S OWN FRAME, validated separately from the chain decoder because
    /// `cli_no_entry` is a PARSE refusal: it renders `REFUSED: <detail>` with no chain and no
    /// `FATAL AT`, so routing it through the emit decoder would demand markers its contract lacks.
    #[test]
    fn the_no_entry_refusal_frame_is_required() {
        let genuine = format!(
            "{CLI_REFUSAL_PREFIX}{CLI_DOOR_REFUSAL_DETAIL}{CLI_DETAIL_USAGE_BOUNDARY}{CLI_DOOR_DECLARED_USAGE}"
        );
        // ACCEPTED: the rendering `cli_parse_finish` actually produces.
        assert!(cli_no_entry_refusal_framed(&genuine));

        // REFUSED: TRUNCATED AFTER THE DETAIL. `starts_with` accepted this; the declared usage is
        // part of the record, so a line that stops at the detail is not that record.
        assert!(!cli_no_entry_refusal_framed(&format!(
            "{CLI_REFUSAL_PREFIX}{CLI_DOOR_REFUSAL_DETAIL}"
        )));

        // REFUSED: A MISLEADING CONTINUATION beside the genuine opening. The detail is present and
        // the line begins exactly as the real one does, but it goes on to describe a DIFFERENT
        // refusal -- which `starts_with` would have read as the one this control asked for.
        assert!(!cli_no_entry_refusal_framed(&format!(
            "{CLI_REFUSAL_PREFIX}{CLI_DOOR_REFUSAL_DETAIL}; instead the fatal is cli_unknown_option"
        )));

        // REFUSED: the detail present but NOT framed -- the shape a `contains` accepted.
        assert!(!cli_no_entry_refusal_framed(&format!(
            "some other refusal mentioning {CLI_DOOR_REFUSAL_DETAIL} in passing"
        )));

        // REFUSED: a framed line carrying a DIFFERENT cause.
        assert!(!cli_no_entry_refusal_framed(
            "REFUSED: unknown verb emitx -- usage: <binary> emit --entry <module.path> --source-root <dir> [--source-root <dir>]..."
        ));

        // REFUSED: no refusal at all.
        assert!(!cli_no_entry_refusal_framed("thread 'main' panicked"));
    }

    /// REFUSED: a refusal that also wrote emitted text is not the termination being pinned.
    #[test]
    fn a_refusal_carrying_stdout_fails() {
        assert!(matches!(
            adjudicate(&run(
                Some(1),
                "some emitted text",
                &located_pinned_refusal()
            )),
            CliEmitProbeVerdict::StdoutNotEmpty { .. }
        ));
    }
}

#[cfg(test)]
mod emitted_build_not_clean_cause_tests {
    use super::emitted_build_not_clean_cause;

    #[test]
    fn a_clean_build_has_no_cause() {
        assert_eq!(emitted_build_not_clean_cause("X", 0, 0, &[]), None);
    }

    #[test]
    fn warnings_name_the_counter_and_the_headers() {
        let headers = vec![
            "warning: spurious thing".to_string(),
            "warning: spurious thing".to_string(),
            "warning: other".to_string(),
        ];
        let cause = emitted_build_not_clean_cause("V2-NATIVE-CLI", 0, 3, &headers)
            .expect("a warning beside status 0 is not clean");
        assert!(
            cause.starts_with("V2-NATIVE-CLI REFUSAL cause=EmittedBuildWarnings warning_count=3")
        );
        assert!(cause.contains("distinct_headers=2"), "{cause}");
        assert!(cause.contains("2x warning: spurious thing"), "{cause}");
        assert!(cause.contains("1x warning: other"), "{cause}");
    }

    #[test]
    fn a_non_zero_status_is_its_own_cause() {
        let cause = emitted_build_not_clean_cause("SELF-HOST", 101, 0, &[]).expect("not clean");
        assert!(
            cause.contains("cause=EmittedBuildNonZeroStatus exit_status=101"),
            "{cause}"
        );
    }
}

/// THE SELF-HOST FRONTIER MODE OF THE EXISTING SELF-HOST STEP. The seed builds the emitted driver and
/// runs the step's controls exactly as `run_self_host` does, then writes the three facts the driver's
/// `self-host-frontier` mode folds: the controls verdict plus the executed closure (the emit basenames
/// of the crate it built), the stage0 crate's declared emitted population, and its observed `.rs`
/// files. Every standing is decided by `v2.compiler.self_host.seed_retention_frontier`
/// `self_host_frontier_report`; this function only observes and relays.
pub fn run_self_host_frontier(
    source_roots: &[String],
    stage0_crate_dir: &str,
) -> Result<i32, String> {
    let prepared = prepare_emitted_compiler(source_roots)?;
    let calibration = run_runtime_calibration(&prepared);
    let door = walk_eval_driver_door(&prepared.binary_path, &super::process_workspace_root());
    for refusal in [calibration.as_ref().err(), door.as_ref().err()]
        .into_iter()
        .flatten()
    {
        eprintln!("[self-host-frontier] control refused: {refusal}");
    }
    let controls_passed = calibration.is_ok() && door.is_ok();
    let emitted_dir = prepared.emitted_crate_dir.clone().ok_or_else(|| {
        "V2-NATIVE REFUSAL cause=SelfHostFrontierNoWorkspace — a restored product has no emitted workspace to read the executed closure from"
            .to_string()
    })?;
    let mut closure = Vec::new();
    for entry in std::fs::read_dir(emitted_dir.join("src")).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=SelfHostFrontierClosureUnreadable — {}: {e}",
            emitted_dir.display()
        )
    })? {
        let path = entry
            .map_err(|e| {
                format!("V2-NATIVE REFUSAL cause=SelfHostFrontierClosureUnreadable — {e}")
            })?
            .path();
        if path.extension().and_then(|x| x.to_str()) == Some("rs") {
            if let Some(stem) = path.file_stem().and_then(|x| x.to_str()) {
                closure.push(stem.to_string());
            }
        }
    }
    closure.sort();
    let verdict = format!(
        "{}\n{}\n",
        if controls_passed {
            crate::gunbc_stage0_stage0_emitted_population_manifest::self_host_frontier_verdict_passed_word()
        } else {
            crate::gunbc_stage0_stage0_emitted_population_manifest::self_host_frontier_verdict_not_passed_word()
        },
        closure.join("\n")
    );
    let crate_dir = super::process_workspace_root().join(stage0_crate_dir);
    let mut observed = Vec::new();
    fn walk(dir: &Path, root: &Path, out: &mut Vec<String>) -> Result<(), String> {
        for entry in std::fs::read_dir(dir).map_err(|e| {
            format!(
                "V2-NATIVE REFUSAL cause=SelfHostFrontierObservedUnreadable — {}: {e}",
                dir.display()
            )
        })? {
            let path = entry
                .map_err(|e| {
                    format!("V2-NATIVE REFUSAL cause=SelfHostFrontierObservedUnreadable — {e}")
                })?
                .path();
            if path.is_dir() {
                walk(&path, root, out)?;
            } else if path.extension().and_then(|x| x.to_str()) == Some("rs") {
                if let Ok(rel) = path.strip_prefix(root) {
                    out.push(rel.to_string_lossy().into_owned());
                }
            }
        }
        Ok(())
    }
    walk(&crate_dir.join("src"), &crate_dir, &mut observed)?;
    // The roster also names the crate's cargo test harnesses and build script, which live outside
    // src/; the observed universe is every .rs file of the crate, not only the src tree.
    // tests/ is not a required member of the crate layout, so its absence is an observation, not a
    // refusal: no harness file is observed, and every roster row naming one under tests/ reaches the
    // fold unmatched, where it is a counted stale row. Any other read failure still refuses.
    let before_tests = observed.len();
    let tests_dir = crate_dir.join("tests");
    match std::fs::metadata(&tests_dir) {
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
        _ => walk(&tests_dir, &crate_dir, &mut observed)?,
    }
    eprintln!(
        "[self-host-frontier] observed tests/ harness files: {} ({})",
        observed.len() - before_tests,
        if tests_dir.is_dir() {
            "tests/ present"
        } else {
            "tests/ absent"
        }
    );
    if crate_dir.join("build.rs").is_file() {
        observed.push("build.rs".to_string());
    }
    observed.sort();
    let scratch = emitted_dir.join("self_host_frontier_operands");
    std::fs::create_dir_all(&scratch).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=SelfHostFrontierOperandsUnwritable — {}: {e}",
            scratch.display()
        )
    })?;
    let verdict_path = scratch.join("verdict.txt");
    let observed_path = scratch.join("observed.txt");
    std::fs::write(&verdict_path, verdict).map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=SelfHostFrontierOperandsUnwritable — {}: {e}",
            verdict_path.display()
        )
    })?;
    std::fs::write(&observed_path, observed.join("\n") + "\n").map_err(|e| {
        format!(
            "V2-NATIVE REFUSAL cause=SelfHostFrontierOperandsUnwritable — {}: {e}",
            observed_path.display()
        )
    })?;
    let manifest_path = crate_dir
        .join("src")
        .join(crate::gunbc_stage0_stage0_emitted_population_manifest::emitted_population_manifest_basename());
    let output = Command::new(&prepared.binary_path)
        .arg("self-host-frontier")
        .arg(&manifest_path)
        .arg(&verdict_path)
        .arg(&observed_path)
        .output()
        .map_err(|e| {
            format!(
                "V2-NATIVE REFUSAL cause=NativeRunSpawnFailed — spawning {}: {e}",
                prepared.binary_path.display()
            )
        })?;
    let stdout = String::from_utf8(output.stdout).map_err(|cause| {
        format!(
            "V2-NATIVE REFUSAL cause=NativeRunStdoutNotUtf8 — self-host-frontier stdout: {cause}"
        )
    })?;
    for line in stdout.lines() {
        println!("{line}");
    }
    for line in String::from_utf8_lossy(&output.stderr).lines() {
        eprintln!("{line}");
    }
    output.status.code().ok_or_else(|| {
        "V2-NATIVE REFUSAL cause=NativeRunKilled — the self-host-frontier child exited without a status"
            .to_string()
    })
}
#[cfg(test)]
mod native_hit_evidence_tests {
    //! THE EXECUTED RED AND GREEN for the usable-hit decision, driven on the functions PRODUCTION runs, and
    //! for the executable install the restore performs — including a REAL spawn.
    //!
    //! The decision is bound to the CONSUMING OPERATION, not the entry. Three operations share one surface,
    //! `native_hit_consumer_refusal`, reached through their own thin helpers so a test sees exactly what the
    //! consumer computes: `cli_product_hit_refusal` (the identity-publishing `run_v2_native_cli`),
    //! `self_host_refusal_on_preparation` (the calibration operation), and `native_program_hit_refusal`
    //! (the emit-only `run_v2_native_cli_emit`). Evidence is read from the REAL `EmittedPreparation` (a real
    //! executable on disk in a real private probe root), never from a supplied Bool
    //! (gunbc.design_argument::witness_one_interface).
    //!
    //! UNDER DESIGN (b): a restored candidate is a BINARY ONLY. The CLI-product operation owes a parse identity
    //! this run cannot establish for a product it did not emit, so it REFUSES a restored candidate and requests
    //! fresh; the self-host calibration operation owes the workspace it built, so it is cold; the EMIT-ONLY
    //! operation publishes no identity, so a restored candidate is USABLE for it. A FRESH preparation carries
    //! this run's own identity and workspace, so all three operations ADMIT it and reach their live checks. The
    //! `Manifest::hit_identity` field, its writer, and the two-record model are deleted.
    //!
    //! P1-A EXECUTABLE: the restore installs the verified bytes with `install_restored_executable`, which sets
    //! the mode explicitly — `std::fs::write` alone leaves a 0644 file whose spawn fails with EACCES. A control
    //! spawns a restored REAL executable; its counterpart writes a 0644 file WITHOUT the chmod and shows the
    //! spawn is refused, so the executable-mode handling is what is under test, not a vacuous success.
    //!
    //! The binary-content binding (bytes hashed once in `native_product_cache::lookup`, compared to
    //! `manifest.binary_sha256`) and the manifest-key match are exercised by the cache witnesses
    //! `corrupted_executable_is_refused_and_left_for_the_writer` and
    //! `a_manifest_naming_another_key_is_refused_and_is_left`. An implementation-mutation witness (make the CLI
    //! arm usable for a restored candidate) is run separately and its red recorded on the PR.
    //!
    //! Run LOCALLY (seed cargo suite); the required lane runs none of these (declared drop
    //! gunbc.rung_drop::v1_required_lanes_withdrawn) — a mitigation-rung control, not a gate.

    use super::super::emitted_closure_compile_host::lane_emit_compile_probe_root;
    use super::*;

    // ---- REAL-ARTEFACT FIXTURE BUILDERS ---------------------------------------------

    fn temp_fixture(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let id = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "native_hit_evidence_{}_{}_{}",
            tag,
            std::process::id(),
            id
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create fixture dir");
        dir
    }

    fn write_file(path: &Path, bytes: &[u8]) {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("create parent");
        }
        std::fs::write(path, bytes).expect("write fixture file");
    }

    fn observed_build() -> EmittedBuildObserved {
        EmittedBuildObserved {
            cargo_argv: vec![],
            rustflags: "-D warnings".to_string(),
            compiler_path: "rustc".to_string(),
            rustc_identity: "rustc 1".to_string(),
            exit_status: 0,
            warning_count: 0,
            warning_headers: vec![],
        }
    }

    /// A restored preparation as the PER-HOST probe route (the emit-only consumers) installs it: a real
    /// executable on disk, a real private probe root, `restored: true` with `served_from_shared_this_run:
    /// false`, an EMPTY parse identity and NO emitted workspace.
    fn restored_preparation(dir: &Path, name: &str, bytes: &[u8]) -> (PathBuf, EmittedPreparation) {
        let bin = dir.join(name);
        write_file(&bin, bytes);
        let prep = EmittedPreparation {
            binary_path: bin.clone(),
            binary_identity: "verified-binary-sha".to_string(),
            closure_identity: "closure".to_string(),
            parse_compiler_identity: String::new(),
            seed_identity: "seed".to_string(),
            build: observed_build(),
            _probe_root: lane_emit_compile_probe_root().expect("private probe root"),
            emitted_crate_dir: None,
            restored: true,
            served_from_shared_this_run: false,
        };
        (bin, prep)
    }

    /// A restored preparation as the REQUIRED route installs it: this run fetched the bytes from the
    /// SHARED store into its private probe root, and the preparation carries the workspace this run
    /// wrote and the identity this run derived from the served emitted inputs.
    fn served_preparation(dir: &Path, name: &str, bytes: &[u8]) -> (PathBuf, EmittedPreparation) {
        let bin = dir.join(name);
        write_file(&bin, bytes);
        let crate_dir = dir.join("emitted_crate");
        std::fs::create_dir_all(&crate_dir).expect("create emitted crate dir");
        let prep = EmittedPreparation {
            binary_path: bin.clone(),
            binary_identity: "verified-binary-sha".to_string(),
            closure_identity: "closure".to_string(),
            parse_compiler_identity: "identity-derived-from-served-inputs".to_string(),
            seed_identity: "seed".to_string(),
            build: observed_build(),
            _probe_root: lane_emit_compile_probe_root().expect("private probe root"),
            emitted_crate_dir: Some(crate_dir),
            restored: true,
            served_from_shared_this_run: true,
        };
        (bin, prep)
    }

    /// A fresh preparation as this run builds it: a real executable, a NON-EMPTY parse identity derived this
    /// run, and the emitted workspace it built (`emitted_crate_dir: Some`).
    fn fresh_preparation(dir: &Path, name: &str, bytes: &[u8]) -> (PathBuf, EmittedPreparation) {
        let bin = dir.join(name);
        write_file(&bin, bytes);
        let crate_dir = dir.join("emitted_crate");
        std::fs::create_dir_all(&crate_dir).expect("create emitted crate dir");
        let prep = EmittedPreparation {
            binary_path: bin.clone(),
            binary_identity: "verified-binary-sha".to_string(),
            closure_identity: "closure".to_string(),
            parse_compiler_identity: "identity-this-run-derived".to_string(),
            seed_identity: "seed".to_string(),
            build: observed_build(),
            _probe_root: lane_emit_compile_probe_root().expect("private probe root"),
            emitted_crate_dir: Some(crate_dir),
            restored: false,
            served_from_shared_this_run: false,
        };
        (bin, prep)
    }

    /// The self-host arm: build the evidence off a preparation and ask for the refusal, the surface the
    /// calibration operation uses.
    fn self_host_refusal_on_preparation(prep: &EmittedPreparation) -> Option<String> {
        let product =
            native_hit_product_from_preparation(prep, NativeProductConsumer::SelfHostCalibration);
        native_hit_consumer_refusal(NativeProductConsumer::SelfHostCalibration, &product)
    }

    // ---- PUBLISHING OPERATION: restored CLI candidate ALWAYS requests fresh ----------

    #[test]
    fn a_restored_cli_candidate_always_requests_fresh() {
        let dir = temp_fixture("cli_fresh");
        let (_bin, prep) = restored_preparation(&dir, "bin_a", b"the-emitted-compiler-A");
        let r = cli_product_hit_refusal(&prep).expect(
            "a restored CLI candidate carries no verifiable parse identity: it must request fresh",
        );
        assert!(r.contains(NATIVE_HIT_LIVE_CHECK_CLI), "{r}");
        assert!(r.contains("requires a fresh product"), "{r}");
    }

    #[test]
    fn a_fresh_cli_product_is_admitted_to_its_live_door() {
        // The fresh counterpart reaches its live check unchanged: this run derived its own identity, so the
        // publishing operation's decision is None (no restored candidate to refuse).
        let dir = temp_fixture("cli_admit");
        let (_bin, prep) = fresh_preparation(&dir, "bin_a", b"the-emitted-compiler-A");
        assert_eq!(cli_product_hit_refusal(&prep), None);
    }

    #[test]
    fn a_restored_cli_candidate_with_no_binary_is_refused_before_the_identity() {
        let dir = temp_fixture("cli_nobin");
        let (bin, prep) = restored_preparation(&dir, "bin_a", b"the-emitted-compiler-A");
        std::fs::remove_file(&bin).expect("remove the restored binary");
        let r = cli_product_hit_refusal(&prep).expect("a product with no binary is refused");
        assert!(r.contains(NATIVE_HIT_MISSING_BINARY), "{r}");
    }

    // ---- OPERATION BINDING: the SAME restored preparation is refused by the publisher and admitted by the
    // emit-only consumer. This is the control that the decision is bound to the OPERATION, not the entry. ----

    #[test]
    fn a_restored_cli_candidate_is_refused_to_publish_yet_admitted_to_run() {
        let dir = temp_fixture("op_bind");
        let (_bin, prep) = restored_preparation(&dir, "bin_a", b"the-emitted-compiler-A");
        // The identity-publishing operation refuses it...
        assert!(
            cli_product_hit_refusal(&prep).is_some(),
            "the CLI-product operation must refuse an unverifiable restored hit"
        );
        // ...while the emit-only operation (run_v2_native_cli_emit) runs it, since it publishes no identity.
        assert_eq!(
            native_program_hit_refusal(&prep),
            None,
            "the emit-only operation must stay usable on a restored candidate"
        );
    }

    #[test]
    fn the_emit_only_operation_is_refused_only_when_there_is_no_binary() {
        let dir = temp_fixture("emit_nobin");
        let (bin, prep) = restored_preparation(&dir, "bin_a", b"the-emitted-compiler-A");
        std::fs::remove_file(&bin).expect("remove the restored binary");
        let r = native_program_hit_refusal(&prep)
            .expect("no executable to run is a refusal for the emit-only operation too");
        assert!(r.contains(NATIVE_HIT_MISSING_BINARY), "{r}");
    }

    // ---- SELF-HOST CALIBRATION OPERATION: restored is cold, fresh is admitted ---------

    #[test]
    fn a_restored_self_host_candidate_is_cold() {
        let dir = temp_fixture("selfhost");
        let (_bin, prep) = restored_preparation(&dir, "bin_a", b"compiler-A");
        let r = self_host_refusal_on_preparation(&prep).expect(
            "a per-host restored candidate is refused: its bytes came from a tier earlier jobs can write",
        );
        assert!(r.contains(NATIVE_HIT_MISSING_NOT_SHARED_SERVED), "{r}");
        assert!(r.contains(NATIVE_HIT_LIVE_CHECK_SELF_HOST), "{r}");
    }

    #[test]
    fn a_shared_served_product_still_owes_its_identity_and_workspace() {
        // The provenance boundary does not replace the evidence: served bytes whose identity this run
        // did not derive are refused by the CLI product, and served bytes with no workspace are refused
        // by the calibration operation.
        let dir = temp_fixture("served_evidence");
        let (_bin, mut prep) = served_preparation(&dir, "bin_a", b"the-emitted-compiler-A");
        prep.parse_compiler_identity = String::new();
        let r = cli_product_hit_refusal(&prep).expect("served yet unverified identity is refused");
        assert!(r.contains(NATIVE_HIT_MISSING_PARSE_IDENTITY), "{r}");
        let dir2 = temp_fixture("served_no_ws");
        let (_bin2, mut prep2) = restored_preparation(&dir2, "bin_b", b"compiler-B");
        prep2.served_from_shared_this_run = true;
        let r =
            self_host_refusal_on_preparation(&prep2).expect("served yet workspace-less is refused");
        assert!(r.contains(NATIVE_HIT_MISSING_CALIBRATION_EVIDENCE), "{r}");
    }

    #[test]
    fn a_fresh_self_host_product_is_admitted_to_its_suite() {
        let dir = temp_fixture("selfhost_admit");
        let (_bin, prep) = fresh_preparation(&dir, "bin_a", b"compiler-A");
        assert_eq!(self_host_refusal_on_preparation(&prep), None);
    }

    #[test]
    fn a_restored_product_is_refused_by_both_required_consumers_unless_the_shared_store_served_it_this_run(
    ) {
        let dir = temp_fixture("served_gate");
        let (_bin, mut prep) = served_preparation(&dir, "bin_a", b"the-emitted-compiler-A");
        prep.served_from_shared_this_run = false;
        let r = cli_product_hit_refusal(&prep).expect(
            "a restored product the shared store did not serve in this run must not publish the identity",
        );
        assert!(r.contains(NATIVE_HIT_MISSING_NOT_SHARED_SERVED), "{r}");
        let r = self_host_refusal_on_preparation(&prep)
            .expect("the same product must be refused for calibration too");
        assert!(r.contains(NATIVE_HIT_MISSING_NOT_SHARED_SERVED), "{r}");
        assert_eq!(
            native_program_hit_refusal(&prep),
            None,
            "the emit-only operation owes no provenance and stays usable"
        );
    }

    #[test]
    fn a_shared_served_product_is_admitted_by_both_required_consumers() {
        let dir = temp_fixture("served_admit");
        let (_bin, prep) = served_preparation(&dir, "bin_a", b"the-emitted-compiler-A");
        assert_eq!(cli_product_hit_refusal(&prep), None);
        assert_eq!(self_host_refusal_on_preparation(&prep), None);
    }

    #[test]
    fn a_required_preparation_never_reads_the_perhost_tier_and_asks_the_shared_store_directly() {
        assert!(!consults_perhost_tier(ServedSource::RequiredSharedOnly));
        assert!(consults_perhost_tier(ServedSource::PerHostProbe));
    }

    fn probe_key(tag: &str) -> super::super::native_product_cache::ProductKey {
        let mut hasher = <sha2::Sha256 as sha2::Digest>::new();
        sha2::Digest::update(&mut hasher, tag.as_bytes());
        super::super::native_product_cache::ProductKey {
            digest: format!("{:x}", sha2::Digest::finalize(hasher)),
            axes: vec![],
        }
    }

    fn probe_manifest(
        key: &super::super::native_product_cache::ProductKey,
        binary_sha256: &str,
    ) -> super::super::native_product_cache::Manifest {
        super::super::native_product_cache::Manifest {
            inputs: None,
            key: key.digest.clone(),
            binary_sha256: binary_sha256.to_string(),
            closure_identity: "sha256:probe-closure".to_string(),
            cargo_argv: vec!["cargo".to_string(), "build".to_string()],
            rustflags: String::new(),
            compiler_path: "/usr/bin/true".to_string(),
            rustc_identity: "rustc-probe".to_string(),
            seed_sha256: "seed-probe".to_string(),
            exit_status: 0,
            warning_count: 0,
            warning_headers: vec![],
            discriminating_red_held: true,
        }
    }

    fn probe_hex(bytes: &[u8]) -> String {
        format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(bytes))
    }

    fn commit_probe_bytes(
        root: &std::path::Path,
        key: &super::super::native_product_cache::ProductKey,
        bytes: &[u8],
    ) {
        use super::super::native_product_cache::{commit, Manifest};
        let exe = std::env::temp_dir().join(format!(
            "probe-exe-{}-{}",
            std::process::id(),
            &key.digest[..16]
        ));
        std::fs::create_dir_all(root).expect("probe store dir");
        std::fs::write(&exe, bytes).expect("probe executable");
        let manifest: Manifest = probe_manifest(key, &probe_hex(bytes));
        commit(root, key, &exe, &manifest).expect("probe commit");
        let _ = std::fs::remove_file(&exe);
    }

    #[test]
    fn a_perhost_entry_is_not_used_by_a_required_preparation_and_the_shared_store_is_still_fetched()
    {
        let dir = temp_fixture("probe_shared_fetched");
        let perhost = dir.join("perhost");
        let private = dir.join("private");
        let key = probe_key("required-shared");
        commit_probe_bytes(&perhost, &key, b"perhost-product");
        let mut asked = 0usize;
        let (looked, installed) = probe_prepared_product(
            ServedSource::RequiredSharedOnly,
            &perhost,
            &private,
            &key,
            &|r, k| super::super::native_product_cache::lookup(r, k),
            &mut |r, k| {
                asked += 1;
                commit_probe_bytes(r, k, b"shared-product");
                true
            },
        );
        assert_eq!(asked, 1, "the shared store is asked once");
        assert!(installed, "the supplied product installed");
        match looked {
            super::super::native_product_cache::Lookup::Hit {
                verified_bytes,
                manifest,
                ..
            } => {
                assert_eq!(
                    verified_bytes, b"shared-product",
                    "the bytes are the ones this run fetched, not the per-host entry's"
                );
                assert_eq!(manifest.binary_sha256, probe_hex(b"shared-product"));
            }
            other => panic!("expected the supplied hit, got {other:?}"),
        }
    }

    #[test]
    fn a_required_preparation_counts_an_unavailable_shared_restore_as_a_miss_beside_a_perhost_entry(
    ) {
        let dir = temp_fixture("probe_unavailable");
        let perhost = dir.join("perhost");
        let private = dir.join("private");
        let key = probe_key("required-miss");
        commit_probe_bytes(&perhost, &key, b"perhost-product");
        let mut asked = 0usize;
        let (looked, installed) = probe_prepared_product(
            ServedSource::RequiredSharedOnly,
            &perhost,
            &private,
            &key,
            &|r, k| super::super::native_product_cache::lookup(r, k),
            &mut |_r, _k| {
                asked += 1;
                false
            },
        );
        assert_eq!(asked, 1, "the shared store was asked");
        assert!(!installed);
        assert!(
            matches!(looked, super::super::native_product_cache::Lookup::Miss),
            "the per-host entry is not used: the probe reports the miss, not its bytes: {looked:?}"
        );
    }

    #[test]
    fn a_perhost_probe_preparation_takes_the_perhost_entry_without_asking_the_shared_store() {
        let dir = temp_fixture("probe_perhost_ok");
        let perhost = dir.join("perhost");
        let private = dir.join("private");
        let key = probe_key("perhost-probe");
        commit_probe_bytes(&perhost, &key, b"perhost-product");
        let mut asked = 0usize;
        let (looked, installed) = probe_prepared_product(
            ServedSource::PerHostProbe,
            &perhost,
            &private,
            &key,
            &|r, k| super::super::native_product_cache::lookup(r, k),
            &mut |_r, _k| {
                asked += 1;
                true
            },
        );
        assert_eq!(
            asked, 0,
            "the standing entry serves without asking the shared store"
        );
        assert!(!installed);
        match looked {
            super::super::native_product_cache::Lookup::Hit { verified_bytes, .. } => {
                assert_eq!(verified_bytes, b"perhost-product");
            }
            other => panic!("expected the standing entry's hit, got {other:?}"),
        }
    }

    fn probe_entry_value(
        key: &super::super::native_product_cache::ProductKey,
    ) -> super::super::native_product_cache::EntryProbe {
        super::super::native_product_cache::EntryProbe {
            emission: super::super::native_product_cache::NativeEmission {
                files: std::rc::Rc::new(im::Vector::new()),
                edges: std::rc::Rc::new(im::Vector::new()),
                crates: std::rc::Rc::new(im::Vector::new()),
            },
            key: key.clone(),
            reads: super::super::demand_acquire::AcquiredReads::default(),
        }
    }

    #[test]
    fn a_required_preparation_never_asks_for_the_perhost_entry() {
        let dir = temp_fixture("early_required");
        let early = probe_early_entry(
            ServedSource::RequiredSharedOnly,
            Some(&dir.join("perhost")),
            &dir.join("ws"),
            &dir.join("build"),
            &[dir.display().to_string()],
            V2_NATIVE_CLI_ENTRY,
            &|_root, _workspace, _build_location, _roots, _entry| {
                panic!("a required preparation must not ask for the per-host entry")
            },
        );
        assert!(early.is_none(), "no early entry for a required preparation");
    }

    #[test]
    fn a_perhost_probe_preparation_asks_for_the_entry_once_and_takes_its_answer() {
        let dir = temp_fixture("early_perhost");
        let perhost = dir.join("perhost");
        let key = probe_key("early-perhost");
        let answer = std::cell::Cell::new(Some(probe_entry_value(&key)));
        let asked: std::rc::Rc<std::cell::RefCell<Vec<std::path::PathBuf>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let early = probe_early_entry(
            ServedSource::PerHostProbe,
            Some(&perhost),
            &dir.join("ws"),
            &dir.join("build"),
            &[dir.display().to_string()],
            V2_NATIVE_CLI_ENTRY,
            &|root, _workspace, _build_location, _roots, _entry| {
                asked.borrow_mut().push(root.to_path_buf());
                answer.take()
            },
        );
        assert_eq!(
            asked.borrow().as_slice(),
            &[perhost.clone()][..],
            "asked once, at the per-host root"
        );
        let early = early.expect("the probe's answer stands");
        assert_eq!(
            early.key.digest, key.digest,
            "the answer is the probe's, unchanged"
        );
    }

    #[test]
    fn a_preparation_without_a_bound_store_does_not_ask_for_the_entry() {
        let dir = temp_fixture("early_nostore");
        let early = probe_early_entry(
            ServedSource::PerHostProbe,
            None,
            &dir.join("ws"),
            &dir.join("build"),
            &[dir.display().to_string()],
            V2_NATIVE_CLI_ENTRY,
            &|_root, _workspace, _build_location, _roots, _entry| {
                panic!("without a bound store nothing is asked")
            },
        );
        assert!(early.is_none(), "no store, no question, no entry");
    }

    // ---- P1-A: the restore installs the verified bytes EXECUTABLE and they SPAWN ------

    #[test]
    fn a_restored_executable_installs_executable_and_spawns() {
        // Drive the exact function the restore calls, then SPAWN the result. A native product is meant to be
        // run; if the executable mode were not set, this spawn would fail with EACCES.
        let dir = temp_fixture("spawn_ok");
        let target = dir.join("release").join("native-program");
        let script = b"#!/bin/sh\necho restored-executable-ok\n";
        install_restored_executable(script, &target).expect("install the restored executable");
        let mode = std::fs::metadata(&target)
            .expect("metadata")
            .permissions()
            .mode();
        assert_ne!(
            mode & 0o111,
            0,
            "the installed file must be executable (mode {mode:o})"
        );
        let out = Command::new(&target)
            .output()
            .expect("spawn the restored executable (EACCES if the exec bit were lost)");
        assert!(out.status.success(), "spawned program did not exit 0");
        assert!(
            String::from_utf8_lossy(&out.stdout).contains("restored-executable-ok"),
            "spawned program did not run the installed bytes"
        );
    }

    #[test]
    fn a_plain_written_restored_file_without_the_chmod_is_not_spawnable() {
        // The regression control: `std::fs::write` (0644) — what the buggy restore used — leaves a file that
        // is NOT executable and whose spawn is refused. This is what `install_restored_executable`'s chmod fixes.
        let dir = temp_fixture("spawn_noexec");
        let target = dir.join("release").join("native-program");
        let script = b"#!/bin/sh\necho should-not-run\n";
        write_file(&target, script);
        std::fs::set_permissions(&target, std::fs::Permissions::from_mode(0o644))
            .expect("force 0644, as std::fs::write would leave it");
        let mode = std::fs::metadata(&target)
            .expect("metadata")
            .permissions()
            .mode();
        assert_eq!(
            mode & 0o111,
            0,
            "fixture must be non-executable (mode {mode:o})"
        );
        let spawn = Command::new(&target).output();
        let err = match spawn {
            Ok(out) if out.status.success() => {
                panic!("a 0644 file must not be spawnable; it ran — the fixture did not reproduce the bug")
            }
            Ok(_) => panic!("a 0644 file must not be spawnable"),
            Err(e) => e,
        };
        assert!(
            err.kind() == std::io::ErrorKind::PermissionDenied
                || format!("{err}")
                    .to_lowercase()
                    .contains("permission denied"),
            "expected EACCES / permission denied for a 0644 spawn, got: {err}"
        );
    }

    // ---- THE DECISION'S CONTRACT (input-variation over the pure decision) -------------

    fn product(binary: bool, identity_present: bool, bound: bool) -> NativeHitProduct {
        NativeHitProduct {
            binary_present: binary,
            parse_compiler_identity_present: identity_present,
            original_identity_bound_to_binary: bound,
            served_from_shared_this_run: true,
        }
    }

    #[test]
    fn a_fully_evidenced_product_is_admitted_to_its_live_check() {
        assert_eq!(
            native_hit_consumer_refusal(
                NativeProductConsumer::CliProduct,
                &product(true, true, true)
            ),
            None
        );
    }

    #[test]
    fn a_missing_binary_names_before_a_missing_identity_for_the_cli() {
        let p = product(false, false, false);
        let r = native_hit_consumer_refusal(NativeProductConsumer::CliProduct, &p)
            .expect("no binary is a refusal");
        assert!(r.contains(NATIVE_HIT_MISSING_BINARY), "{r}");
    }
}

#[cfg(test)]
/// Shared fixture for the served-restore control modules: ONE lock over the process-wide
/// store-root binding and ONE seeding implementation, so both modules serialize their
/// mutations of GUNBC_NATIVE_CACHE_ROOT against each other.
mod native_served_fixture {
    use super::*;
    use std::sync::Mutex;

    pub(super) static SERVE_ENV: Mutex<()> = Mutex::new(());

    pub(super) fn temp_store(tag: &str) -> PathBuf {
        use std::sync::atomic::{AtomicUsize, Ordering};
        static N: AtomicUsize = AtomicUsize::new(0);
        let id = N.fetch_add(1, Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "native_served_restore_{}_{}_{}",
            tag,
            std::process::id(),
            id
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create store dir");
        dir
    }

    /// The fields one seeding control may forge; every other manifest field carries the
    /// real seed product's value.
    #[derive(Default)]
    pub(super) struct SeedOpts<'a> {
        pub(super) forged_rustc: Option<&'a str>,
        pub(super) forged_seed: Option<&'a str>,
        pub(super) forged_closure: Option<&'a str>,
        pub(super) sentinel_emission: bool,
    }

    pub(super) struct SeedProduct {
        pub(super) store: PathBuf,
        pub(super) root: PathBuf,
        pub(super) key: super::super::native_product_cache::ProductKey,
        pub(super) expected_parse_identity: String,
        pub(super) manifest: super::super::native_product_cache::Manifest,
    }

    /// Seed one product entry for `entry` under a bound store: emit the real subject once,
    /// hash a committed product binary, and record the manifest a producer run would have
    /// written — with the REAL served closure identity, the real recorded seed and the real
    /// recorded toolchain unless the options forge one of them. The store environment stays
    /// bound for the caller's prepare. The probe root is removed only after the closure
    /// identity and the expected parse identity were read from the emitted workspace.
    pub(super) fn seed_product_store(
        roots: &[String],
        entry: &str,
        opts: SeedOpts<'_>,
    ) -> SeedProduct {
        let store = temp_store(entry);
        std::env::set_var("GUNBC_NATIVE_CACHE_ROOT", &store);
        let root = super::super::native_product_cache::store_root().expect("bound store root");
        let workspace = super::super::process_workspace_root();
        let request = super::super::CompileRequest::entry(
            roots,
            entry,
            true,
            crate::v1_compiler_artifact::RenderTarget::Rust,
            crate::v1_compiler_artifact::RustEmitOutputForm::WorkspaceFinalFiles,
        );
        let (resolved, reads) = super::super::demand_acquire::with_read_facts(|| {
            super::super::emission::prepare(
                &request,
                super::super::IndexResidency::SharedProcessPool,
            )
        });
        let prepared = match resolved {
            Ok(prepared) => prepared,
            Err(_) => panic!("seed preparation"),
        };
        let probe_base = std::env::temp_dir().join(format!(
            "native_served_probe_{}_{}",
            std::process::id(),
            entry.replace('/', "_")
        ));
        let probe_root =
            super::super::emitted_closure_compile_host::create_private_probe_root(&probe_base)
                .expect("seed probe root");
        let build_location =
            super::super::emitted_closure_compile_host::probe_crate_dir(&probe_root, entry);
        std::fs::create_dir_all(&build_location).expect("seed build location");
        let key = super::super::native_product_cache::derive_key(
            &prepared.sources,
            entry,
            &workspace,
            &build_location,
        )
        .expect("seed key");
        let inputs = super::super::native_product_cache::capture_entry_inputs(
            &root, &workspace, roots, entry, &key, &prepared, &reads,
        )
        .expect("native entry read set");
        let run = prepared.emit();
        assert!(
            matches!(
                run.disposition,
                super::super::CompileDisposition::Completed { .. }
            ),
            "seed emission completed"
        );
        let mut inputs = super::super::native_product_cache::capture_entry_emission(inputs, &run)
            .expect("seed Rust emission");
        if opts.sentinel_emission {
            let mut emission: super::super::native_product_cache::NativeEmission =
                serde_json::from_slice(&inputs.emission).expect("seed emission json");
            let file = std::rc::Rc::new(crate::v1_std_core::TextFile {
                path: "src/early_probe_sentinel.rs".to_string(),
                content: "// EARLY-PROBE-SENTINEL\n".to_string(),
            });
            std::rc::Rc::make_mut(&mut emission.files).push_back(file);
            let payload = serde_json::to_vec(&emission).expect("seed emission payload");
            inputs.emission_digest =
                format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(&payload));
            inputs.emission = payload;
        }
        let probe_root = super::super::lane_emit_compile_probe_root().expect("seed probe root");
        let emitted =
            super::super::emitted_closure_compile_host::write_probe_crate(&run, &probe_root, entry)
                .expect("seed crate");
        drop(run);
        let closure_identity = match opts.forged_closure {
            Some(forged) => forged.to_string(),
            None => emitted_closure_identity(&emitted).expect("seed closure"),
        };
        let (compiler_path, rustc_identity) =
            super::super::emitted_closure_compile_host::resolve_local_compiler(&workspace)
                .expect("seed compiler");
        let expected_parse_identity = if entry == V2_NATIVE_CLI_ENTRY {
            parse_compiler_identity(roots, &workspace, &emitted, &rustc_identity)
                .expect("seed parse identity")
        } else {
            String::new()
        };
        drop(probe_root);
        let rustc_identity = match opts.forged_rustc {
            Some(forged) => forged.to_string(),
            None => rustc_identity,
        };
        let product_binary = store.join("producer-product-binary");
        std::fs::write(&product_binary, b"seeded-product-bytes").expect("seed product binary");
        let binary_sha256 = sha256_file(&product_binary).expect("seed product hash");
        let seed_sha256 = match opts.forged_seed {
            Some(forged) => forged.to_string(),
            None => sha256_file(&std::env::current_exe().expect("seed exe")).expect("seed hash"),
        };
        let manifest = super::super::native_product_cache::Manifest {
            inputs: Some(inputs),
            key: key.digest.clone(),
            binary_sha256,
            closure_identity,
            cargo_argv: vec!["cargo".to_string(), "build".to_string()],
            rustflags: String::new(),
            compiler_path,
            rustc_identity,
            seed_sha256,
            exit_status: 0,
            warning_count: 0,
            warning_headers: vec![],
            discriminating_red_held: true,
        };
        super::super::native_product_cache::commit(&root, &key, &product_binary, &manifest)
            .expect("seed commit");
        let manifest = manifest;
        let early = super::super::native_product_cache::probe_entry(
            &root,
            &workspace,
            &build_location,
            roots,
            entry,
        )
        .expect("the seeded product is eligible before acquisition");
        assert_eq!(early.key.digest, key.digest);
        SeedProduct {
            store,
            root,
            key,
            expected_parse_identity,
            manifest,
        }
    }

    pub(super) fn receipt_lines(root: &Path) -> Vec<String> {
        let mut lines = Vec::new();
        for path in root
            .parent()
            .map(|p| p.join("receipt.jsonl"))
            .into_iter()
            .chain(std::iter::once(root.join("receipt.jsonl")))
        {
            if let Ok(text) = std::fs::read_to_string(&path) {
                lines.extend(text.lines().map(|line| line.to_string()));
            }
        }
        lines
    }

    pub(super) fn commit_shared_serve(
        root: &Path,
        key: &super::super::native_product_cache::ProductKey,
        manifest: &super::super::native_product_cache::Manifest,
        bytes: &[u8],
    ) {
        let mut served: super::super::native_product_cache::Manifest =
            serde_json::from_str(&serde_json::to_string(manifest).expect("serve manifest json"))
                .expect("serve manifest parse");
        served.binary_sha256 = format!("{:x}", <sha2::Sha256 as sha2::Digest>::digest(bytes));
        let exe = std::env::temp_dir().join(format!(
            "shared-serve-{}-{}",
            std::process::id(),
            &key.digest[..16]
        ));
        std::fs::write(&exe, bytes).expect("serve executable");
        super::super::native_product_cache::commit(root, key, &exe, &served).expect("serve commit");
        let _ = std::fs::remove_file(&exe);
    }
}

#[cfg(test)]
/// Serve-time controls for committed products: the recorded builder seed is provenance recorded
/// on the hit receipt, while admission is the manifest's recorded identity that this host can
/// verify (gunbc.design_ruling::required_check_may_serve_trusted_products_2026_12_01).
mod native_served_restore_tests {
    use super::*;

    use super::native_served_fixture::{
        receipt_lines, seed_product_store, temp_store, SeedOpts, SeedProduct, SERVE_ENV,
    };
    use std::sync::Mutex;

    #[test]
    #[ignore = "full-subject serve: the recorded seed is provenance, not a compatibility axis"]
    fn a_restore_admits_a_product_recorded_by_a_differing_seed() {
        let _serial = SERVE_ENV
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let roots = crate::instrument_registry_generated::v2_native_cli_source_roots();
        let forged_seed = "1".repeat(64);
        let seed = seed_product_store(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            SeedOpts {
                forged_seed: Some(&forged_seed),
                ..SeedOpts::default()
            },
        );
        let root = seed.root;
        let outcome = prepare_emitted_compiler_for_entry_with_restore(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            ServedSource::PerHostProbe,
            None,
            super::super::IndexResidency::OwnedByThisCompile,
        );
        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
        let prepared = outcome.expect(
            "a product recorded by a differing seed is admitted: the seed is provenance, not a \
             compatibility axis",
        );
        assert!(
            prepared.restored,
            "the preparation came from the store, not a cold build"
        );
        let lines = receipt_lines(&root);
        let hits: Vec<&String> = lines
            .iter()
            .filter(|line| line.contains("\"outcome\":\"hit\""))
            .collect();
        assert_eq!(hits.len(), 1, "exactly one hit is counted: {lines:?}");
        assert!(
            hits[0].contains(&format!("\"seed_sha256\":\"{forged_seed}\"")),
            "the hit receipt records the producer's recorded seed as provenance: {}",
            hits[0]
        );
    }

    #[test]
    #[ignore = "full-subject serve: an incompatible entry is counted once and falls to cold"]
    fn a_restore_refuses_an_incompatible_product_counted_once_and_builds_cold() {
        let _serial = SERVE_ENV
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let roots = crate::instrument_registry_generated::v2_native_cli_source_roots();
        let seed = seed_product_store(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            SeedOpts {
                forged_rustc: Some("9.9.9-faultserve"),
                ..SeedOpts::default()
            },
        );
        let (root, key) = (seed.root, seed.key);
        let outcome = prepare_emitted_compiler_for_entry_with_restore(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            ServedSource::PerHostProbe,
            None,
            super::super::IndexResidency::OwnedByThisCompile,
        );
        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
        let prepared = outcome.expect(
            "an incompatible entry falls through to the cold-production path, not a refusal",
        );
        assert!(
            !prepared.restored,
            "the incompatible entry was not served; this run built the product itself"
        );
        let lines = receipt_lines(&root);
        let for_key: Vec<&String> = lines
            .iter()
            .filter(|line| line.contains(&format!("\"key\":\"{}\"", key.digest)))
            .collect();
        let refused: Vec<&String> = for_key
            .iter()
            .copied()
            .filter(|line| {
                line.contains("\"outcome\":\"refused\"")
                    && line.contains("cause=NativeProductToolchainDiffers")
            })
            .collect();
        assert_eq!(
            refused.len(),
            1,
            "the incompatible entry is counted exactly once with its key and cause: {for_key:?}"
        );
        assert!(
            !for_key
                .iter()
                .any(|line| line.contains("\"outcome\":\"hit\"")),
            "no hit is counted for the incompatible entry: {for_key:?}"
        );
        // The reader does not DELETE what it cannot prove wrong: an entry that verifies
        // structurally stands for every other host; the key, not deletion, is the answer.
        assert!(
            matches!(
                super::super::native_product_cache::lookup(&root, &key),
                super::super::native_product_cache::Lookup::Hit { .. }
            ),
            "the incompatible entry was counted, not deleted: the store stands untouched"
        );
    }

    #[test]
    fn an_install_failure_counts_no_hit_and_refuses_once() {
        let store = temp_store("install-fail");
        let root = store.join("native-products");
        std::fs::create_dir_all(&root).expect("create store root");
        let key = super::super::native_product_cache::ProductKey {
            digest: "installfailure".to_string(),
            axes: vec![],
        };
        let manifest = super::super::native_product_cache::Manifest {
            inputs: None,
            key: key.digest.clone(),
            binary_sha256: "0".repeat(64),
            closure_identity: "install-fail-closure".to_string(),
            cargo_argv: vec!["cargo".to_string(), "build".to_string()],
            rustflags: String::new(),
            compiler_path: "/bin/cargo".to_string(),
            rustc_identity: "rustc-test".to_string(),
            seed_sha256: "2".repeat(64),
            exit_status: 0,
            warning_count: 0,
            warning_headers: vec![],
            discriminating_red_held: true,
        };
        let blocker = store.join("blocked-binary");
        std::fs::write(&blocker, b"not-a-directory").expect("blocker file");
        let binary_path = blocker.join("release/gunbc");
        let cause = admit_restored_serve(
            &root,
            V2_NATIVE_CLI_ENTRY,
            &key,
            &manifest,
            b"verified-bytes",
            &binary_path,
        )
        .expect_err("an unusable destination refuses the serve");
        assert!(
            cause.contains("cause=NativeProductNotRestored"),
            "the installer's own cause reaches the refusal: {cause}"
        );
        let lines = receipt_lines(&root);
        let refused: Vec<&String> = lines
            .iter()
            .filter(|line| line.contains(&key.digest) && line.contains("\"outcome\":\"refused\""))
            .collect();
        assert_eq!(
            refused.len(),
            1,
            "the failed install is counted exactly once with its cause: {lines:?}"
        );
        let hits: Vec<&String> = lines
            .iter()
            .filter(|line| line.contains(&key.digest) && line.contains("\"outcome\":\"hit\""))
            .collect();
        assert!(
            hits.is_empty(),
            "an entry that was never installed is never a hit: {lines:?}"
        );
    }

    #[test]
    fn an_admitted_install_counts_exactly_one_hit() {
        let store = temp_store("install-ok");
        let root = store.join("native-products");
        std::fs::create_dir_all(&root).expect("create store root");
        let key = super::super::native_product_cache::ProductKey {
            digest: "admittedinstall".to_string(),
            axes: vec![],
        };
        let manifest = super::super::native_product_cache::Manifest {
            inputs: None,
            key: key.digest.clone(),
            binary_sha256: "0".repeat(64),
            closure_identity: "install-ok-closure".to_string(),
            cargo_argv: vec!["cargo".to_string(), "build".to_string()],
            rustflags: String::new(),
            compiler_path: "/bin/cargo".to_string(),
            rustc_identity: "rustc-test".to_string(),
            seed_sha256: "3".repeat(64),
            exit_status: 0,
            warning_count: 0,
            warning_headers: vec![],
            discriminating_red_held: true,
        };
        let binary_path = store.join("okbin/release/gunbc");
        admit_restored_serve(
            &root,
            V2_NATIVE_CLI_ENTRY,
            &key,
            &manifest,
            b"verified-bytes",
            &binary_path,
        )
        .expect("the serve installs and admits");
        assert!(binary_path.exists(), "the restored executable is on disk");
        let lines = receipt_lines(&root);
        let hits: Vec<&String> = lines
            .iter()
            .filter(|line| line.contains(&key.digest) && line.contains("\"outcome\":\"hit\""))
            .collect();
        assert_eq!(
            hits.len(),
            1,
            "the admitted serve counts exactly one hit: {lines:?}"
        );
        let refused: Vec<&String> = lines
            .iter()
            .filter(|line| line.contains(&key.digest) && line.contains("\"outcome\":\"refused\""))
            .collect();
        assert!(
            refused.is_empty(),
            "a successful serve is never counted as refused: {lines:?}"
        );
    }
}

#[cfg(test)]
/// Controls for the SERVED restore: a product admitted from the native product store must carry the
/// evidence its required consumers owe — the emitted workspace, written by this run under the closure
/// identity the manifest records, and the parse-compiler identity derived from those served emitted
/// inputs. A serve whose workspace closure differs from the manifest falls to the cold path, counted
/// once, with the entry left in place. The fresh rule was withdrawn by
/// gunbc.design_ruling::required_check_may_serve_trusted_products_2026_12_01.
///
/// Run LOCALLY (seed cargo suite, `-- --ignored`); the required lane runs none of these (declared drop
/// gunbc.rung_drop::v1_required_lanes_withdrawn).
mod native_served_workspace_tests {
    use super::*;

    use super::native_served_fixture::{
        commit_shared_serve, receipt_lines, seed_product_store, temp_store, SeedOpts, SeedProduct,
        SERVE_ENV,
    };
    use std::sync::Mutex;

    #[test]
    #[ignore = "full-subject serve: seeds the product store and drives the production restore path"]
    fn a_served_cli_restore_admits_the_identity_publishing_operation() {
        let _serial = SERVE_ENV
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let roots = crate::instrument_registry_generated::v2_native_cli_source_roots();
        let seed = seed_product_store(&roots, V2_NATIVE_CLI_ENTRY, SeedOpts::default());
        let expected_parse_identity = seed.expected_parse_identity;
        let mut shared_restore =
            |r: &std::path::Path, k: &super::super::native_product_cache::ProductKey| {
                commit_shared_serve(r, k, &seed.manifest, b"shared-served-product");
                true
            };
        let outcome = prepare_emitted_compiler_for_entry_with_restore(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            ServedSource::RequiredSharedOnly,
            Some(&mut shared_restore),
            super::super::IndexResidency::OwnedByThisCompile,
        );
        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
        let prepared = outcome.expect("served restore");
        assert_eq!(
            std::fs::read(&prepared.binary_path).expect("served binary"),
            b"shared-served-product",
            "the bytes are the ones this run fetched from the shared store"
        );
        assert!(
            prepared.restored,
            "the preparation came from the store, not a fresh build"
        );
        let served = prepared
            .emitted_crate_dir
            .as_ref()
            .expect("the served restore writes the producer's workspace");
        assert!(
            served.join("src").exists(),
            "the served workspace carries its sources"
        );
        assert_eq!(
            prepared.parse_compiler_identity, expected_parse_identity,
            "the served restore derives the parse identity from the served emitted inputs — \
             equal to the seeded workspace's own derivation, so a fabricated identity fails"
        );
        assert_eq!(
            cli_product_hit_refusal(&prepared),
            None,
            "the identity-publishing operation admits the served product"
        );
    }

    #[test]
    #[ignore = "full-subject serve: seeds the product store and drives the production restore path"]
    fn a_served_self_host_restore_admits_the_calibration_operation() {
        let _serial = SERVE_ENV
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let roots = crate::instrument_registry_generated::self_host_source_roots();
        let seed = seed_product_store(&roots, NATIVE_COMPILE_ENTRY, SeedOpts::default());
        let mut shared_restore =
            |r: &std::path::Path, k: &super::super::native_product_cache::ProductKey| {
                commit_shared_serve(r, k, &seed.manifest, b"shared-served-product");
                true
            };
        let outcome = prepare_emitted_compiler_with_restore(
            &roots,
            Some(&mut shared_restore),
            super::super::IndexResidency::OwnedByThisCompile,
        );
        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
        let prepared = outcome.expect("served restore");
        assert_eq!(
            std::fs::read(&prepared.binary_path).expect("served binary"),
            b"shared-served-product",
            "the bytes are the ones this run fetched from the shared store"
        );
        assert!(
            prepared.restored,
            "the preparation came from the store, not a fresh build"
        );
        let served = prepared
            .emitted_crate_dir
            .as_ref()
            .expect("the served restore writes the producer's workspace");
        assert!(
            served.join("src").exists(),
            "the served workspace carries its sources"
        );
        let product = native_hit_product_from_preparation(
            &prepared,
            NativeProductConsumer::SelfHostCalibration,
        );
        assert_eq!(
            native_hit_consumer_refusal(NativeProductConsumer::SelfHostCalibration, &product),
            None,
            "the calibration operation admits the served product and runs its suite live"
        );
    }

    #[test]
    #[ignore = "full-subject serve: seeds the product store and drives the production restore path"]
    fn a_served_restore_falls_cold_and_counts_once_when_the_closure_is_not_the_recorded_one() {
        let _serial = SERVE_ENV
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let roots = crate::instrument_registry_generated::v2_native_cli_source_roots();
        let seed = seed_product_store(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            SeedOpts {
                forged_closure: Some("closure-not-the-served-workspace"),
                ..SeedOpts::default()
            },
        );
        let (root, key) = (seed.root, seed.key);
        let outcome = prepare_emitted_compiler_for_entry_with_restore(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            ServedSource::PerHostProbe,
            None,
            super::super::IndexResidency::OwnedByThisCompile,
        );
        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
        let prepared =
            outcome.expect("an incompatible serve falls to the cold path, not a refusal");
        assert!(
            !prepared.restored,
            "the entry built cold instead of serving a foreign workspace"
        );
        let lines = receipt_lines(&root);
        let refused: Vec<&String> = lines
            .iter()
            .filter(|line| {
                line.contains(&key.digest)
                    && line.contains("\"outcome\":\"refused\"")
                    && line.contains("cause=ClosureIdentityDiffers")
            })
            .collect();
        assert_eq!(
            refused.len(),
            1,
            "the incompatible entry is counted exactly once with its cause: {lines:?}"
        );
        let hits: Vec<&String> = lines
            .iter()
            .filter(|line| line.contains(&key.digest) && line.contains("\"outcome\":\"hit\""))
            .collect();
        assert!(
            hits.is_empty(),
            "an incompatible entry is never counted as a hit: {lines:?}"
        );
        assert!(
            matches!(
                super::super::native_product_cache::lookup(&root, &key),
                super::super::native_product_cache::Lookup::Hit { .. }
            ),
            "the entry stays in place; a read does not mutate the store"
        );
    }

    #[test]
    #[ignore = "full-subject serve: seeds the product store and drives the production restore path"]
    fn a_required_preparation_uses_this_runs_key_files_and_bytes_not_the_seeded_entrys() {
        let _serial = SERVE_ENV
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let roots = crate::instrument_registry_generated::v2_native_cli_source_roots();
        let seed = seed_product_store(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            SeedOpts {
                sentinel_emission: true,
                ..SeedOpts::default()
            },
        );
        let asked: std::rc::Rc<std::cell::RefCell<Vec<String>>> =
            std::rc::Rc::new(std::cell::RefCell::new(Vec::new()));
        let asked_in = asked.clone();
        let mut shared_restore =
            |r: &std::path::Path, k: &super::super::native_product_cache::ProductKey| {
                asked_in.borrow_mut().push(k.digest.clone());
                commit_shared_serve(r, k, &seed.manifest, b"t4-shared-bytes");
                true
            };
        let outcome = prepare_emitted_compiler_for_entry_with_restore(
            &roots,
            V2_NATIVE_CLI_ENTRY,
            ServedSource::RequiredSharedOnly,
            Some(&mut shared_restore),
            super::super::IndexResidency::OwnedByThisCompile,
        );
        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
        let prepared = outcome.expect("required preparation from the shared serve");
        assert_eq!(
            *asked.borrow(),
            vec![seed.key.digest.clone()],
            "the shared store is asked once, for this run's own key"
        );
        assert!(
            prepared.restored,
            "the preparation came from the shared serve"
        );
        assert_eq!(
            std::fs::read(&prepared.binary_path).expect("served binary"),
            b"t4-shared-bytes",
            "the bytes are the ones this run fetched"
        );
        let workspace = prepared
            .emitted_crate_dir
            .as_ref()
            .expect("the required preparation writes this run's own workspace");
        assert!(
            !workspace
                .join("src")
                .join("early_probe_sentinel.rs")
                .exists(),
            "the seeded entry's emitted files are not used"
        );
        assert_eq!(cli_product_hit_refusal(&prepared), None);
    }
}
