# Move the srv1 lab dashboard

Run `~/scratch/operator-cutover/lab-move-lgull.sh FULL_MAIN_SHA` as the lab operator on srv1. Supply the complete admitted commit ID. The [deployment roster](../../dag/gunbc/live_deploy/desired.dag) selects the operator-admitted pair for this instance. The local authority is `refs/gunbc/srv1-lab-admitted` in the lab checkout. The delivery timer for GitHub releases stays off.

The host adapter stages files, acquires the deployment lease, checks active services, drains triggers and manages systemd. The [lab deployment command](../../dag/gunbc/live_deploy/lab_release_pair.dag) renders the two launchers, validates the predecessor and candidate, publishes the selector and checks the running release. It also provides a recovery operation. The [shared release-pair implementation](../../dag/gunbc/live_deploy/release_pair_activation_exec.dag) checks the staged link and receipt immediately before publication.

## Prepare without interrupting the running lab

The adapter fetches main, checks ancestry, and prepares a detached copy of the commit while the old service runs. The move directory is `~/scratch/operator-cutover/move-<first 11 characters of the SHA>`. Follow `move.log` there. Use the same revision if a move defers with exit 75.

1. Verify the installed binary digest against the receipt, the admitted revision and, for an existing pair, the selected release. Run `"$CANDIDATE" stage0 verify-compiler "$GATE_SOURCE" "$RUSTC"` with absolute paths and the candidate checkout's Rust toolchain. The linked sources and the complete `rustc --version --verbose` stamp must match. On incompatible compiler inputs, build the candidate with locked dependencies. Verify the resulting executable again.
2. Run the dashboard gate once. It checks entry points, handlers, routes, the belt pass bound and nonempty planning outputs. A nonzero exit stops the move. Native emission remains a compiler verification task.
3. Prepare the four invocations below using the same candidate executable bytes and source. Use `--source-root dag --source-root src/v2` in that order. Preparation loads the program without executing the entry. The fixed paths are private mounts during preparation. The running service continues to see its own files.
4. Require successful preparation and a `prepare-programs: ready` line for every entry. Confirm all keys after all writers finish. A verified hit needs one read. A write can evict an earlier entry, so preparation rechecks the affected prefix. A corrupt record, missing function or failed readback stops the move.

The instance root is `/opt/gunbc-lab/codex-provider-feedback-v0`. Each directory below is relative to it. The release binary is `releases/<sha>/gunbc` with a private `resolved-programs` store. The fixed binary is `bin/gunbc` with its service store in `bin/resolved-programs/service`.

| Working directory | Entry under `dag/gunbc/` | Function |
| --- | --- | --- |
| `releases/<sha>/source` | `roadmap/roadmap_ingress.dag` | `roadmap_ingress` |
| `releases/<sha>/source` | `live_deploy/lab_release_pair.dag` | `lab_release_pair_cli` |
| `source` | `live_deploy/release_pair_deliver_cli.dag` | `release_pair_launch_admit_cli` |
| `source` | `roadmap/roadmap_belt_tick_cli.dag` | `belt_observe_once_cli` |

### Run the gate independently

Set `GATE_SOURCE` to the clean candidate checkout and `CANDIDATE` to the absolute path to its verified binary. This check alone cannot publish a revision.

```bash
set -euo pipefail
: "${CANDIDATE:?verified staged binary}" "${GATE_SOURCE:?candidate checkout}"
systemd-run --user --scope --quiet -pMemoryMax=17179869184 -pMemorySwapMax=0 -pRuntimeMaxSec=3600 \
  /usr/bin/env -C "$GATE_SOURCE" -u GUNBC_WORKSPACE_ROOT "$CANDIDATE" \
  run --source-root dag --source-root src/v2 \
  --entry dag/gunbc/live_deploy/dashboard_release_gate.dag --function dashboard_release_gate_cli
```

## Switch while verified workers continue

An active worker continues executing during a dashboard restart. The [system unit drain](../../dag/gunbc/roadmap/attempt_system_unit_launch.dag) pins new and resumed harness workers to its root-owned snapshot under `/opt/gunbc/attempt-system-unit-helpers/srv1-lab-codex-feedback-v0/<revision>`. The worker's executable, working directory, `GUNBC_WORKSPACE_ROOT`, entry, source roots and command arguments must agree with that snapshot. Its task uses its own worktree and event log. Retain the helper while a worker or drain can still reference it.

The adapter checks the systemd invocation and process identity twice around inspection. Unknown workers, transitions, reviewers, non-worker attempts, unobservable units and active writers defer the switch. During migration, any exception for a legacy worker is per move and bound to its existing invocation, executable, worktree and event history. Never exempt all attempt units by name.

Wait for ongoing maintenance before the switch. Under the lab deployment lease, pause the previously active event paths and timers, recheck activity and save rollback material. Leave the lock file in place. The deployment command verifies the inherited lock and the deployment identity. This adapter keeps the belt checkout, fixed launcher binary, versioned drain helper and local admission ref coherent with the selected release.

## Publish and recover

The `plan` and `agent_plan` actions render systemd drop-ins for the dashboard and agent door. They keep the existing service accounts and limits. Each launch admits the selected pair before executing the selected binary in its own checkout. The first `bootstrap` action verifies and preserves the old fixed release. The fixed receipt path `bin/.gunbc-tree-receipt` then links through `serving/current/.gunbc-pair-receipt`. Each incoming release carries its own receipt.

The `publish` action requires the expected predecessor, matching fixed binary, clean checkout and admitted ref, an intact candidate and a fast-forward. It records the predecessor in the incoming release's `.gunbc-rollback`. The selector rename publishes the service executable, source and receipt together. Never overwrite a selected receipt with incoming bytes.

For a failed switch **before acceptance**, the srv1 operator adapter restores the previous service configuration, helper binding, fixed binary, program store, checkout and admitted ref under the same lease. If the selector moved, it calls `rollback` for that recorded predecessor and verifies the old service before resuming triggers. A failed first migration also restores the original fixed receipt. If recovery fails, inspect `rollback-<timestamp>/active`, the saved units and the selector before resuming any triggers. A conflicting receipt, foreign link or changed ref requires investigation.

## Verify service and publication separately

- Require `verify` to match the selected release and running process within one systemd invocation. Check the executable path, digest, working directory and health revision. Require a populated page and a nonempty, accepted dispatch response. The `accepted` file records service acceptance.
- Restore the prior trigger set. When the standings timer was active, request an immediate refresh. A later refresh failure leaves the accepted service in place. Check `confirmation.log` and the service journal.
- Match the launcher's, ingress's and standings entry's recorded keys to preparation. Look for `resolve 0 modules, typing 0 functions` and `stored_program_load`. Changes to inputs, compiler, workspace, roots, entry or function can require a fresh resolve.
- Check a successful refresh after startup. In `/standings.json`, match `source_head` to the health revision and `release_identity` to `surface_bundle_identity`. Require a new observation and nonempty standings. HTTP 409 means a snapshot can already be stale. Inspect `X-Gunbc-Snapshot-Verdict-Cause` and wait for a current publication. Only HTTP 200 in `standings-published` confirms freshness.
- The observer reads one closed event snapshot and shares its plan, session slots and attempt observations. It can reuse a verified work-item projection when its release, event log, standings, calendar day and scheduling inputs still match. A missing receipt or mismatched input triggers recomputation. Live worker observations and timestamped outputs are refreshed on every run.
