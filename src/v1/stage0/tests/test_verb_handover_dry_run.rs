//! THE HANDOVER-CROSSING DRY-RUN CONTROLS (gunb-ai/gunbc#18210 review P1-3).
//!
//! The six host-side controls inject the flag on either side of the handover independently, so
//! hard-coding `dry_run: false` where main.rs hands the clap-parsed flag over (the `test_route`
//! call and the `TestInvocationOptions` construction in `invoke_bound_target_producer`) left every
//! one of them green. These controls cross the REAL handover: they drive the shipped binary with
//! raw argv, so the flag a test asserts on is the flag clap parsed and main.rs handed over -- a
//! handover-only mutation drops the refusal and turns these red (stub branch
//! `red/18210-handover-crossing`).
//!
//! THE FORBIDDEN PRODUCER IS OBSERVABLE, not inferred: every refused request must (a) carry its
//! own typed admission refusal in the output, (b) never reach the remote dispatch -- no `gunbc
//! remote test` child, no ssh, no bundle -- and (c) never reach the memory-cgroup prelude, whose
//! `memory-cgroup-bind:` note the bind itself prints before it binds (a hoisted refusal means a
//! request that was always going to refuse causes NO host effect: the same note absence proves
//! the P1-1 hoist).
//!
//! THE VALID FIXTURE STORE is exercised at the boundary: the record controls pass a real,
//! existing store directory, so the refusals they assert can only come from the mocked-mode arm,
//! never from a blank-store accident; the GRANTED record arm over that same valid store is
//! exercised variant-for-variant by the differential witness
//! (`src/target_invocation_host.rs` `admission_differential`), which runs every combination
//! including record-with-valid-store on both realizations. Entering record's producer here would
//! build a full corpus index for one absent label, so the granted arm is not executed as a
//! subprocess; its admission equality is what this layer can decide.

use std::path::Path;
use std::process::Command;

fn repo_root() -> &'static Path {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .nth(3)
        .expect("the repo root sits three levels above src/v1/stage0")
}

/// One shipped-binary invocation, argv as the operator would type it, under a stripped
/// environment: no `GUNBC_WORKSPACE_ROOT`, no `GITHUB_ACTIONS`, no `GUNBC_TEST_ROUTE` -- so the
/// route is decided by the argv alone, exactly as the handover decides it in production.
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

const CLAIM: &str = "//test/claim/self_control/handover_dry_run/no_such_witness:all";

/// `--dry-run` on the remote route: the dispatch IS a service call, so the request refuses before
/// `run_test_remotely` is entered -- no child, no ssh. This crosses the `self.dry_run` handover at
/// the `test_route` call.
#[test]
fn dry_run_refuses_the_remote_dispatch_before_any_service_call() {
    let out = gunbc(&["test", "--dry-run", CLAIM]);
    let t = text(&out);
    assert_eq!(
        out.status.code(),
        Some(2),
        "a refused dispatch exits 2; output: {t}"
    );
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
    let out = gunbc(&["test", "--local", "--wet", "--dry-run", CLAIM]);
    let t = text(&out);
    assert_eq!(
        out.status.code(),
        Some(2),
        "a refused admission exits 2; output: {t}"
    );
    assert!(
        t.contains(
            "--dry-run mocks all service calls and --wet asks for this batch's real effects"
        ),
        "the wet-under-mock admission refusal must appear; output: {t}"
    );
    assert!(
        !t.contains("memory-cgroup-bind:"),
        "a request refused on its options must not pay for the cgroup prelude; output: {t}"
    );
}

/// `--local --record --dry-run` with a VALID, EXISTING fixture store: the refusal can only come
/// from the mocked-record arm -- the store is there, recording is not missing, mocking it is.
#[test]
fn dry_run_refuses_record_even_over_a_valid_fixture_store() {
    let store = std::env::temp_dir().join(format!(
        "gunbc-handover-record-store-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&store).expect("the fixture store exists; it is the control");
    let out = gunbc(&[
        "test",
        "--local",
        "--record",
        "--dry-run",
        "--fixture-store",
        store.to_str().expect("utf-8 temp dir"),
        CLAIM,
    ]);
    let t = text(&out);
    assert_eq!(
        out.status.code(),
        Some(2),
        "a refused admission exits 2; output: {t}"
    );
    assert!(
        t.contains("--dry-run mocks all service calls and --record writes fixtures"),
        "the record-under-mock admission refusal must appear; output: {t}"
    );
    assert!(
        !t.contains("was given nowhere to write them"),
        "the store is valid, so the blank-store refusal is the wrong cause; output: {t}"
    );
    assert!(
        !t.contains("memory-cgroup-bind:"),
        "a request refused on its options must not pay for the cgroup prelude; output: {t}"
    );
    let _ = std::fs::remove_dir_all(&store);
}

/// `--local --hermetic --record` over the SAME valid store: record is a mode of its own, so two
/// mode flags are one batch's refusal -- and with a valid store present, only the typed
/// two-mode-flag arm can produce it. Granted over that store is the differential's ground.
#[test]
fn two_mode_flags_refuse_over_a_valid_fixture_store() {
    let store = std::env::temp_dir().join(format!(
        "gunbc-handover-twoflags-store-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&store).expect("the fixture store exists; it is the control");
    let out = gunbc(&[
        "test",
        "--local",
        "--hermetic",
        "--record",
        "--fixture-store",
        store.to_str().expect("utf-8 temp dir"),
        CLAIM,
    ]);
    let t = text(&out);
    assert_eq!(
        out.status.code(),
        Some(2),
        "a refused admission exits 2; output: {t}"
    );
    assert!(
        t.contains("two mode flags are not one batch's mode: --hermetic and --record"),
        "the two-mode-flag refusal must name both flags in host order; output: {t}"
    );
    assert!(
        !t.contains("memory-cgroup-bind:"),
        "a request refused on its options must not pay for the cgroup prelude; output: {t}"
    );
    let _ = std::fs::remove_dir_all(&store);
}
