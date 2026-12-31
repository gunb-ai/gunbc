//! Exercise test admission across the handover from the shipped CLI.
//! Passing the wrong dry-run flag at either call site changes the refusal.
//! Keep a real store for record controls so a missing directory cannot explain them.

use std::path::Path;
use std::process::Command;

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repo root sits three levels above src/v1/stage0")
}

// Exercise the installed argument parser without any routing overrides.
fn gunbc(args: &[&str]) -> std::process::Output {
    Command::new(env!("CARGO_BIN_EXE_gunbc"))
        .args(args)
        .env_clear()
        .env("PATH", "/usr/bin:/bin")
        .current_dir(repo_root())
        .output()
        .expect("the shipped test verb runs")
}

fn text(o: &std::process::Output) -> String {
    format!(
        "{}{}",
        String::from_utf8_lossy(&o.stdout),
        String::from_utf8_lossy(&o.stderr)
    )
}

/// Check the exit code and both prelude markers at the real CLI boundary.
/// A message alone could come from a refusal after dispatch or re-execution.
fn refused(args: &[&str]) -> String {
    let out = gunbc(args);
    let message = text(&out);
    assert_eq!(out.status.code(), Some(2), "{args:?}: {message}");
    for marker in ["memory-cgroup-bind:", "user_work_scope:"] {
        assert!(
            !message.contains(marker),
            "{args:?} reached {marker}: {message}"
        );
    }
    message
}

const CLAIM: &str = "//test/claim/self_control/handover_dry_run/no_such_witness:all";

/// `--dry-run` on the remote route: the dispatch IS a service call, so the request refuses before
/// `run_test_remotely` is entered -- no child, no ssh. This crosses the `self.dry_run` handover at
/// the `test_route` call.
#[test]
fn dry_run_refuses_the_remote_dispatch_before_any_service_call() {
    let t = refused(&["test", "--dry-run", CLAIM]);
    assert!(
        t.contains("--dry-run mocks all service calls, and dispatching"),
        "the remote dry-run refusal must name the dispatch it refuses; output: {t}"
    );
    assert!(
        !t.contains("running on a remote-build serving host"),
        "the remote dispatch was entered despite the dry-run promise; output: {t}"
    );
}

/// `--local --wet --dry-run`: the handover into `test_verb_checked` must carry the parsed
/// `--dry-run`, or this request would enter the wet claim producer -- real effects under a flag
/// that promised mocks. Also proves the P1-1 hoist: the refusal precedes the cgroup prelude.
#[test]
fn dry_run_refuses_the_wet_local_producer_before_any_host_effect() {
    let t = refused(&["test", "--local", "--wet", "--dry-run", CLAIM]);
    assert!(
        t.contains(
            "--dry-run mocks all service calls and --wet asks for this batch's real effects"
        ),
        "the wet-under-mock admission refusal must appear; output: {t}"
    );
}

/// `--local --record --dry-run` with a VALID, EXISTING fixture store: the refusal can only come
/// from the mocked-record arm -- the store is there, recording is not missing, mocking it is.
#[test]
fn dry_run_refuses_record_even_over_a_valid_fixture_store() {
    let store = v1_compiler::cli_run::local_emit_compile_probe_root().expect("valid store");
    let t = refused(&[
        "test",
        "--local",
        "--record",
        "--dry-run",
        "--fixture-store",
        store.to_str().expect("utf-8 temp dir"),
        CLAIM,
    ]);
    assert!(
        t.contains("--dry-run mocks all service calls and --record writes fixtures"),
        "the record-under-mock admission refusal must appear; output: {t}"
    );
    assert!(
        !t.contains("was given nowhere to write them"),
        "the store is valid, so the blank-store refusal is the wrong cause; output: {t}"
    );
    assert_eq!(
        std::fs::read_dir(store.path()).unwrap().count(),
        0,
        "a refused request wrote a fixture"
    );
}

/// `--local --hermetic --record` over the SAME valid store: record is a mode of its own, so two
/// mode flags are one batch's refusal -- and with a valid store present, only the typed
/// two-mode-flag arm can produce it. Granted over that store is the differential's ground.
#[test]
fn two_mode_flags_refuse_over_a_valid_fixture_store() {
    let store = v1_compiler::cli_run::local_emit_compile_probe_root().expect("valid store");
    let t = refused(&[
        "test",
        "--local",
        "--hermetic",
        "--record",
        "--fixture-store",
        store.to_str().expect("utf-8 temp dir"),
        CLAIM,
    ]);
    assert!(
        t.contains("two mode flags are not one batch's mode: --hermetic and --record"),
        "the two-mode-flag refusal must name both flags in host order; output: {t}"
    );
    assert_eq!(
        std::fs::read_dir(store.path()).unwrap().count(),
        0,
        "a refused request wrote a fixture"
    );
}

/// THE CANARY LABEL IS ADMITTED, NOT REFUSED AS A REGISTRY REQUEST (round 3, review P1-1).
/// `//test/manual/roadmap_launch_canary_oracle:roadmap_launch_canary_oracle_completed` is an exact
/// label outside both universes whose module resolves in the roots: the promotion moves it to the
/// claim route BEFORE any option refusal can call it an instrument subject. ADMITTED is what this
/// control asserts -- the sentinel this oracle reads is `data roadmap_launch_canary_sentinel:
/// NonEmptyStr = "pending:FRYKV2DT7ZMYQ6NCMZSQ"`, so the claim's predicate is DESIGNED not to hold
/// until a roadmap launch flips it; the semantic DID-NOT-HOLD verdict, with the claim route naming
/// exactly one claim selected, is the admission evidence (a registry-route refusal or a mixed
/// refusal would mean no claim ran at all). A hoist that refuses claim-route options pre-promotion
/// turns this red (stub branch `red/18210-pre-exact-refusal`).
#[test]
fn the_exact_canary_label_is_admitted_as_a_claim_after_promotion() {
    const CANARY: &str =
        "//test/manual/roadmap_launch_canary_oracle:roadmap_launch_canary_oracle_completed";
    let out = gunbc(&["test", "--local", "--hermetic", CANARY]);
    let t = text(&out);
    assert!(
        !t.contains("is a claim-route option"),
        "the canary is promoted to the claim route before any option refusal; output: {t}"
    );
    assert!(
        !t.contains("one invocation runs one route's batch"),
        "the canary alone is one route's batch; output: {t}"
    );
    assert!(
        !t.contains("bound to no instrument") && !t.contains("TargetIsUnknown"),
        "the canary must not be answered as a registry request; output: {t}"
    );
    assert!(
        t.contains("claim route:") && t.contains("1 claim"),
        "the claim route selected exactly the promoted canary -- that selection IS the admission; output: {t}"
    );
    assert!(
        t.contains("roadmap_launch_canary_oracle_completed"),
        "the promoted label is the claim that ran; output: {t}"
    );
}

/// A CANARY MIXED WITH A CLAIM PATTERN IS ONE CLAIM BATCH (round 3, review P1-1's mixed case):
/// promotion moves the canary to the claim route, so the batch never answers as mixed. What it
/// DOES answer is the claim route's own refusal -- the absent witness operand selected no
/// discovered claim -- which is only reachable by a batch the claim route took.
#[test]
fn a_canary_mixed_with_a_claim_pattern_is_not_refused_as_mixed() {
    const CANARY: &str =
        "//test/manual/roadmap_launch_canary_oracle:roadmap_launch_canary_oracle_completed";
    let out = gunbc(&["test", "--local", "--hermetic", CANARY, CLAIM]);
    let t = text(&out);
    assert!(
        !t.contains("one invocation runs one route's batch"),
        "after promotion both operands are claims; a pre-promotion mixed refusal is the regression; output: {t}"
    );
    assert!(
        t.contains("selected no discovered claim"),
        "the claim route answered the batch, so the batch WAS admitted to it; output: {t}"
    );
}

/// A CLASSIFICATION REFUSAL NEVER REACHES THE PRELUDE (round 3, review P1-2). The manager's exact
/// input: a claim-route mode conflict spelled on a claim pattern. Whatever the fold answers, the
/// hoisted checks decide it -- the fold's own refusals are RETURNED, not discarded into the body
/// (`red/18210-classification-discarded` restores the discard and this goes red: the prelude notes
/// appear).
#[test]
fn a_claim_mode_conflict_refuses_before_any_host_effect() {
    let t = refused(&[
        "test",
        "--local",
        "--wet",
        "--dry-run",
        "//test/claim/x:all-targets",
    ]);
    assert!(
        t.contains("REFUSED") || t.contains("gunbc test:"),
        "the refusal names itself; output: {t}"
    );
}

/// THE UNANIMOUS COMBINATION REFUSES EVEN ON AN UNBOUND EXACT LABEL (round 3, operator ruling).
/// `--wet --dry-run` is refused under EVERY class the promotion could produce -- on the claim batch
/// (a mocked batch has no real effects) and on a non-claim batch (a claim-route option the route
/// cannot receive) -- so it is decidable without the probe and refuses before the prelude. The
/// canary label keeps the batch probe-dependent for every OTHER combination; this control proves
/// the unanimous arm fires.
#[test]
fn the_canary_label_with_wet_and_dry_run_refuses_before_any_host_effect() {
    const CANARY: &str =
        "//test/manual/roadmap_launch_canary_oracle:roadmap_launch_canary_oracle_completed";
    let t = refused(&["test", "--local", "--wet", "--dry-run", CANARY]);
    assert!(
        !t.contains("operand(s)") && !t.contains("claim and"),
        "a count-free unanimity refusal must not name operand counts; output: {t}"
    );
}

/// THE FOLD'S OWN REFUSAL IS RETURNED BEFORE THE PRELUDE (round 3, review P1-2, second input).
/// An operand the fold cannot read -- a set form outside both universes -- is refused by
/// `classify_test_operands` itself. The pre-hoist code DISCARDED that `Err` into the body, which
/// re-reported it only after the prelude; `red/18210-classification-discarded` restores the
/// discard and this control goes red on the prelude notes.
#[test]
fn an_unreadable_operand_refuses_before_any_host_effect() {
    let t = refused(&[
        "test",
        "--local",
        "--wet",
        "--dry-run",
        "//outside/universe:...",
    ]);
    assert!(
        t.contains("not an admitted target pattern") || t.contains("set form"),
        "the fold's own refusal must be reported, not discarded; output: {t}"
    );
}

/// THE PURE ROOT REFUSAL REFUSES BEFORE ANY HOST EFFECT (round 4, review P1). A blank
/// `--source-root` value is decided from the argv alone -- production refuses it in
/// `admitted_source_roots`, which round 3 left after the prelude, so this invocation entered the
/// user-work re-exec and the cgroup bind only to be refused. The pure half now runs in the early
/// gate (shared with the body's check, one source for the sentence); walkability, a filesystem
/// read, stays inside the envelope. `red/18210-blank-root-late` drops the hoisted half and this
/// control goes red on the prelude notes.
#[test]
fn the_blank_source_root_refuses_before_any_host_effect() {
    let t = refused(&[
        "test",
        "--local",
        "--dry-run",
        "--source-root",
        "  ",
        "//test/claim/x:all",
    ]);
    assert!(
        t.contains("--source-root") && t.contains("was given without a value"),
        "the refusal must be the ROOT-specific one, not a selection miss; output: {t}"
    );
}

/// AN UNBOUND EXACT LABEL MUST NOT REACH THE PROBE WITH A DOOMED COMBINATION (round 4, review P1
/// second sentence; round 5, made discriminating). The blank root is the ONLY decider here:
/// `--local --dry-run` alone admits under both classes, so the request refuses solely because the
/// unanimity arm -- whose per-class decision includes the shared pure root check -- refuses under
/// EVERY class the promotion could produce. Without the hoist this control goes red on the prelude
/// notes (`red/18210-blank-root-late`), which is what makes it carry the unanimity half of the
/// hoist rather than riding the `--wet --dry-run` refusal. The census probe -- which would walk
/// the blank root -- never runs outside the envelope.
#[test]
fn a_doomed_combination_with_an_unbound_label_refuses_before_the_probe() {
    const CANARY: &str =
        "//test/manual/roadmap_launch_canary_oracle:roadmap_launch_canary_oracle_completed";
    let t = refused(&[
        "test",
        "--local",
        "--dry-run",
        "--source-root",
        "  ",
        CANARY,
    ]);
    assert!(
        t.contains("--source-root") && t.contains("was given without a value"),
        "the refusal must be the ROOT-specific one under the promoted reading; output: {t}"
    );
}

/// THE SINGLE-OPERAND REFUSALS ARE PURE AND REFUSE BEFORE ANY HOST EFFECT (round 4 scan): the
/// native route names its one pattern from the argv, so a second one is refused without the
/// prelude. Production reached this only at the route dispatch, after the bind.
#[test]
fn two_native_patterns_refuse_before_any_host_effect() {
    let t = refused(&["test", "--local", "//v2/alpha:one", "//v2/beta:two"]);
    assert!(
        t.contains("one operand per invocation") && t.contains("named 2"),
        "the single-operand refusal must name the route and the count; output: {t}"
    );
}

/// A NATIVE + REGISTRY BATCH REFUSES BEFORE ANY HOST EFFECT, class
/// `a_native_and_registry_batch_is_answered_by_one_operand` (gunb-ai/gunbc#18374): the route
/// `gunbc.target_invocation.test_selection_batch_route` (dag/gunbc/target_invocation.dag) calls a
/// batch with a native operand and a registry operand `MixedBatch` -- there is no arm for that pair --
/// so the mixed refusal must answer it. The registry subject is BOUND, so no unbound label is
/// probed: the refusal runs with no filesystem effect, no producer selection and no cgroup prelude,
/// and NO operand runs. Before the refusal consumed the route verdict, this argv ran the native
/// operand alone: the registry operand produced no output at all, and the invocation stopped only
/// because the native lane's own qualification refused the synthetic pattern (exit 2 through native
/// qualification -- universe_underived, positive_population_empty, required_native_pass_regressed --
/// after paying for the whole native route; the RED run comment on the PR carries the verbatim
/// output). The discard showed in the OUTPUT, not the exit code. The unit pair
/// `a_native_and_registry_batch_refuses_naming_the_counts` and the 27-combination route differential
/// in `mod admission_differential` are the same witness at the other two heights.
#[test]
fn native_plus_registry_batch_refuses_before_any_host_effect() {
    let t = refused(&[
        "test",
        "--local",
        "//v2/alpha:one",
        "//gunbc/instruments:v2-native-cli",
    ]);
    assert!(
        t.contains("1 native") && t.contains("1 registry") && t.contains("0 claim"),
        "the mixed refusal must name all three counts; output: {t}"
    );
}

/// THE FALLBACK'S OWN CONTROL (gunb-ai/gunbc#18488). The stripped environment carries no SSH
/// identity, so remote dispatch cannot serve this claim. The request refuses with exit 2 and runs
/// nothing here: no local prelude, no claim execution. Before #18488 the same argv fell back to
/// running the batch on this host.
#[test]
fn a_remote_that_cannot_serve_refuses_instead_of_running_the_claim_here() {
    let t = refused(&["test", CLAIM]);
    assert!(
        t.contains("gunbc test: REFUSED: remote-client-unavailable (identity-unconfigured)")
            && t.contains("nothing ran on this host")
            && t.contains("receipt .gunbc-remote-receipts/"),
        "the refusal must name its typed cause, that nothing ran here, and its receipt; output: {t}"
    );
    assert!(
        !t.contains("falling back to local execution"),
        "the request fell back to a local run; output: {t}"
    );
}

/// A blank `--fixture-store` used to select the local route and then be discarded at admission, so
/// an ordinary hermetic claim ran here. It now refuses before any host effect.
#[test]
fn a_blank_fixture_store_refuses_before_any_host_effect() {
    let t = refused(&["test", "--fixture-store", " ", CLAIM]);
    assert!(
        t.contains("--fixture-store names no directory"),
        "the refusal must name the blank store; output: {t}"
    );
}

/// The positive route control: `--local` is the one spelling that runs a claim here, and it takes
/// the local route without attempting remote dispatch or printing the remote refusal.
#[test]
fn the_local_flag_runs_here_without_attempting_remote_dispatch() {
    let out = gunbc(&["test", "--local", CLAIM]);
    let t = text(&out);
    assert!(
        !t.contains("attempting remote execution") && !t.contains("remote-client-unavailable"),
        "--local must not enter the remote dispatch; output: {t}"
    );
    assert!(
        t.contains("memory-cgroup-bind:") && t.contains("claim route:"),
        "--local must reach the local prelude and the claim route; output: {t}"
    );
}
