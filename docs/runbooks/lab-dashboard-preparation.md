# Prepare the lab dashboard before a restart

The lab runs the dashboard and the standings refresh through the interpreter. Its release gate exercises the dashboard once. Preparation then resolves the actual unit entry points without starting a listener or running a belt step. The two native emission checks belong in compiler verification. The dashboard gate makes no claim about native emission.

[The command plan](../../dag/gunbc/live_deploy/dashboard_release_programs.dag) is shared by [the in-place installation](../../dag/gunbc/roadmap/roadmap_dashboard_instance_apply.dag) and [release-pair publication](../../dag/gunbc/live_deploy/release_pair_activation_exec.dag). The [deployment roster](../../dag/gunbc/live_deploy/desired.dag) selects the route. This change leaves that selection alone.

## Move the srv1 lab

As the lab operator on srv1, run `~/scratch/operator-cutover/lab-move-lgull.sh FULL_MAIN_SHA` with a full, admitted main revision. The host wrapper checks ancestry and checkout state. It runs the gate, ingress preparation and standings preparation concurrently in private mount namespaces. Each process sees the candidate at the service paths while the running lab keeps its original files. A single readback confirms both programs before the switch. Keep the same revision when retrying exit 75. The prepared files remain under `~/scratch/operator-cutover/move-<first 11 characters of the SHA>`.

Only the short switch needs the lab to be idle. The wrapper rechecks under the deployment lease, pauses active triggers, retains rollback material, swaps the verified files and restarts the dashboard. It restores the previous trigger set and requests a refresh when the standings timer was active. A separate read-only check records publication and reuse in `confirmation.log`. Check freshness even when the service has passed its startup checks. A previous page can return HTTP 409 while a newer worker event awaits projection.

### Reuse the compiler

Verify the previous receipt and hash the installed executable before invoking it. A receipt linked through the release selector belongs to the pair route. For a fixed binary with a matching digest, run the following against the new clean checkout and its declared Rust compiler.

```bash
"$CANDIDATE" stage0 verify-compiler "$GATE_SOURCE" "$RUSTC"
```

Both paths must be absolute. A successful check prints one compiler identity. The linked source files and the full output of the selected `rustc --version --verbose` must agree with the build. A missing or incompatible compiler requires a locked build and fresh verification. A change confined to dashboard sources can reuse the same executable. Record the new admitted revision and the digest of the actual executable after preparation succeeds.

### Run the gate independently

For an operator-driven move, replace the four missing-function probes, the bundle return-value check and the two compile checks with the gate below. Use a candidate containing the gate and the new seed. A script with a hardcoded entry list ignores `CHECK_ENTRIES`. Running the old loops as well would retain their cost.

The gate can run in the candidate checkout before the idle check. Preparation must use the **actual directory and root spellings the unit will use**. A successful rehearsal in another worktree does not prewarm the installed unit. Keep the deployment lease and writer protections around changes to a shared checkout.

Run as the service owner. Supply the absolute path to the verified staged binary beside the installed binary as `CANDIDATE` and the clean checkout of the candidate revision as `GATE_SOURCE`. The [lab directory plan](../../dag/gunbc/roadmap/roadmap_dashboard_instance.dag) provisions `resolved-programs` (0711) beside the binary and `resolved-programs/service` (0700) inside it, both owned by the service. A separate account invoking the shared binary can run without using that private store. The release-pair path creates a private store beside its dedicated executable.

```bash
set -euo pipefail
: "${CANDIDATE:?verified staged binary}" "${GATE_SOURCE:?candidate checkout}"
systemd-run --user --scope --quiet -pMemoryMax=17179869184 -pMemorySwapMax=0 -pRuntimeMaxSec=1800 \
  /usr/bin/env -C "$GATE_SOURCE" -u GUNBC_WORKSPACE_ROOT "$CANDIDATE" \
  run --source-root dag --source-root src/v2 \
  --entry dag/gunbc/live_deploy/dashboard_release_gate.dag --function dashboard_release_gate_cli
```

The gate checks declared entry paths, ingress handlers, the belt pass bound and the route table. It requires a successful planning projection and nonempty daily, dispatch, JavaScript and health responses. A nonzero exit stops the move. No error text counts as success.

## Defer a busy move

For the hand-operated srv1 lab move, replace the outer unbounded polling loop with the following one-shot check. Run it before touching the checkout and again before switching. Exit 75 means to defer and retry later. Keep the inner trigger drain, writer exclusion and checks under the deployment lease. An idle observation alone cannot prevent another worker from starting.

```bash
set -euo pipefail
busy_units=$(timeout 30 /usr/bin/systemctl list-units --type=service \
  --state=active,activating,reloading,deactivating --plain --no-legend --no-pager --full \
  'gunbc-attempt-*.service' 'gunbc-srv1-lab-codex-feedback-v0-*.service' 'gunbc-lab-*.service') || {
  echo 'Cannot observe lab activity, deferring the move' >&2
  exit 75
}
if [[ -n "$busy_units" ]]; then
  printf 'Lab move deferred while these units are busy\n%s\n' "$busy_units" >&2
  exit 75
fi
```

The modeled fixed route also defers on busy or unobservable units. The release-pair route can gate and prepare the candidate in its own directory while the old revision serves. It checks for blockers before publication and restart, excluding only the delivery unit itself from the matching services.

## Prepare the installed invocations

For the fixed route, run this step after the admitted checkout is in position and before renaming the staged binary. Use the same candidate bytes as the gate. Set `SOURCE` to the absolute unit working directory. When gating in the installed checkout, `GATE_SOURCE` and `SOURCE` are the same directory.

```bash
set -euo pipefail
: "${CANDIDATE:?verified staged binary}" "${SOURCE:?unit working directory}"
systemd-run --user --scope --quiet -pMemoryMax=17179869184 -pMemorySwapMax=0 -pRuntimeMaxSec=3600 \
  /usr/bin/env -C "$SOURCE" -u GUNBC_WORKSPACE_ROOT "$CANDIDATE" \
  stage0 prepare-programs --source-root dag --source-root src/v2 \
  dag/gunbc/roadmap/roadmap_ingress.dag roadmap_ingress \
  dag/gunbc/roadmap/roadmap_belt_tick_cli.dag belt_observe_once_cli
```

The fixed-binary route prepares both programs. The selected release pair prepares ingress in its own release directory. The standings unit still runs from the fixed checkout. Warming it in a release directory would produce a different key.

## Recover an interrupted release-pair move

The launcher and belt read `bin/.gunbc-tree-receipt` beside the fixed binary. In pair mode this path links through `serving/current/.gunbc-pair-receipt`. On the first upgrade from a plain receipt, delivery verifies the selected executable and preserves the exact receipt bytes in that release before installing the link. Each incoming release gets its own verified receipt member. Renaming `serving/current.next` to `serving/current` publishes the executable, source and receipt together.

If a move stops before that rename, the old selection stays startable. On a first install with no previous selection the link can remain dangling until the selector is published. Retry the same admitted move under the deployment lease. Matching staged links and receipt bytes can be reused. A foreign link, conflicting receipt or digest mismatch requires investigation. Never copy the incoming receipt over the selected release's receipt.

## Verify the switch

1. Require successful exits and a `prepare-programs: ready` line for each requested entry. A verified hit needs one read. After a write, preparation reopens all entries up to and including that write to catch failed writes and budget evictions. A missing store, a missed readback, a missing function or an unreadable program stops preparation.
2. Retain the deployment lease, idle check, revision and digest checks, previous binary and receipt handling. If the lab stays busy, defer the switch and repeat preparation on retry. Never force a restart through active work.
3. Verify that the launched program reports `[resolved-program] reuse key=` with the prepared key, `resolve 0 modules, typing 0 functions` and a `stored_program_load` phase. A changed compiler, input, entry, function, workspace or source root can require a fresh resolve. Treat a corrupt or inaccessible service store as a failure.
4. Match the running revision, executable path, executable digest and working directory within one systemd invocation. The lab standings writer verifies these against the receipt and the declared deployment. An unobserved or mixed release cannot replace the previous dashboard snapshot.
5. Check the roadmap and dispatch responses. Require a successful standings service run after startup. In `/standings.json`, match `source_head` to the health revision and `release_identity` to `surface_bundle_identity`. HTTP 409 can preserve a matching but stale publication. Only HTTP 200 confirms current standings. Inspect `X-Gunbc-Snapshot-Verdict-Cause` if a later event has overtaken the refresh.

The standalone gate and preparation commands leave admission, switching and service control to the deployment process.
