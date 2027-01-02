# Move an operator-admitted dashboard release

One operation moves an instance whose deployment roster row is an operator-admitted pair: [`gunbc.live_deploy.instance_release_move`](../../dag/gunbc/live_deploy/instance_release_move.dag) `instance_release_move_cli`. It looks the instance up in the [deployment roster](../../dag/gunbc/live_deploy/desired.dag), so the same command serves every such row: the lab and production. The local authority for the admitted revision is the instance's converged ref in its checkout (`refs/gunbc/srv1-lab-admitted` for the lab, `refs/gunbc/srv1-prod-admitted` for production). The delivery timer for GitHub releases stays off.

Admission derives whether the move owes an approval. The effect is classified with `gunbc.live_deploy.apply_legs` `deploy_apply_privileged_effect` and `gunbc.auth.authorization_pattern_selection` `witness_required`. A TestRisk instance owes none. A ProdRisk instance's `prepare`, `switch`, `confirm`, `move` and `rollback` are admitted owing the pattern selection's `OperatorApprovedCapability` (`gunbc.auth.authorization_pattern_selection` `select_authorization_pattern`): before any root leg runs, the move files one approval for exactly its derived legs from the host (`gunbc.live_deploy.instance_move_approval` `instance_move_acquire_capability`), waits a bounded time for the operator's decision on the enrolled device, and exits 81 while it is pending; running the same move again resumes the same request. Any other owed selection is refused at admission with `MoveApprovalUnadmissible`. `plan` and `verify` change nothing and owe no approval. `bootstrap` of a row whose move owes a witness is the one-time root step: the pattern selection over `instance_move_root_step_effect` requires the human step `instance_move_root_step`, so it runs only as the step `plan` writes, after the operator approves it. The privileged-effect registry carries the move as one site (`gunbc.auth.privileged_effect_registry`, site `instance_move_privileged_effect`).

## Inputs

- `instance_id`: the roster row.
- `revision` and `digest`: the full commit ID and the sha256 of the executable to select.
- `candidate`: an absolute path to a clean checkout of that revision on the instance's filesystem, with its executable built at `target/release/gunbc`. The release member is hard-linked from it, so it must be on the same filesystem as the instance root.

Run the move as the instance operator. Use the candidate's own executable with `--source-root dag --source-root src/v2`, under a bounded scope:

```bash
set -euo pipefail
: "${CANDIDATE:?absolute candidate checkout}" "${REV:?full commit ID}" "${DIGEST:?sha256 of the candidate executable}"
systemd-run --user --scope --quiet -pMemoryMax=17179869184 -pMemorySwapMax=0 -pRuntimeMaxSec=3600 \
  /usr/bin/env -C "$CANDIDATE" -u GUNBC_WORKSPACE_ROOT "$CANDIDATE/target/release/gunbc" \
  run --source-root dag --source-root src/v2 \
  --entry dag/gunbc/live_deploy/instance_release_move.dag --function instance_release_move_cli \
  --arg instance_id=srv1-lab-codex-feedback-v0 --arg action=move \
  --arg revision="$REV" --arg digest="$DIGEST" --arg candidate="$CANDIDATE"
```

Every mutating action runs under the deployment-execution lease (`gunbc.live_deploy.deployment_execution_lease` `deployment_execution_lease_entry_gate`), the same gate the release delivery timer uses. Exit 75 means the move deferred. Either another writer held the lease, or a unit was unsafe to restart under, and the message names those units. Run the same command again later.

## Actions

`plan` writes one systemd drop-in per release-bound unit into `--arg output=<absolute directory>`. The units are the `ReleaseBound` rows of `gunbc.live_deploy.served_ingress` `deployment_release_bound_units`: the dashboard, the agent door, the tailnet door, and the fabric endpoint when the row holds it. The approval broker has its own install route and is never restarted by a move. Each drop-in replaces `ExecStart` with the release launcher and sets `GUNBC_PAIR_LAUNCH_BASE_ROOT` and `GUNBC_PAIR_DELIVER_SERVE_BINARY`. No drop-in names a revision. Each launch admits the selected pair before executing the selected binary in its own checkout. For a fixed install it also writes `<output>/root-step`: the one-time root step that seeds the first pair, naming what was observed, every path it writes, and the exact `bootstrap` invocation pinned to the observed revision and digest. Without `revision` and `digest` arguments, `plan` takes them from the fixed install.

`plan` with `--arg candidate=<absolute checkout>` also rehearses the whole move without changing the instance (`gunbc.live_deploy.instance_release_move` `instance_move_rehearse`). Run it from the candidate checkout, with `revision` and `digest` naming the candidate. It is admitted as `move` is, except that the admitted-branch check is reported rather than enforced, because `plan` runs nothing; `prepare`, `switch` and `move` still refuse a revision off the admitted branch. It files nothing. It writes only under `output`, which must be empty and on the same filesystem as the candidate:

- the drop-ins and, for a fixed install, `root-step`, exactly as `plan` writes them;
- `approval-intent`: the intent a production move would file, naming every leg it would run;
- `release/`: the release placed the way `prepare` places it, a clean checkout and the candidate executable;
- `move-rehearsal`: one line per leg, `ok`, `owed under approval`, or the input it lacks, one line per owed precondition, and the startup rehearsal record of the placed release.

For every leg it checks the inputs the leg reads: the file a copy leg installs from, the tree and executable a helper snapshot copies, each readback (run for real, since a readback only reads), and each unit a `systemctl` leg names. For a fixed install it composes the bootstrap and then the move over the state the bootstrap declares: the fixed receipt, the first release, the serving directory and the selector. It checks the bootstrap's own inputs (the clean fixed checkout, the fixed executable and its digest, the admitted ref, the fixed receipt if one exists) and lists the bootstrap's legs before the move's.

It exits:

- 0 when every leg's inputs resolve, the startup rehearsal admits the release, and nothing is owed;
- 82 (`instance_move_preconditions_owed_exit`) when every leg composes but a precondition is owed, listing them one per line: the bootstrap (its root step written to `root-step`), a revision not yet on the admitted branch, or an ensured dependency whose fact reads as not holding (its ensure leg is listed in `approval-intent`, runs only under the approval the move holds, and is read back after; a fact that cannot be read, or that has no ensure leg, still exits 1);
- 1 when any leg lacks an input, naming the leg and the input, whatever else is owed.

`verify` checks the selection without changing anything:

- the selector and receipt;
- the fixed executable, clean checkout and admitted ref;
- every release-bound unit's running process.

`bootstrap` turns a fixed install into the first pair. It requires the fixed executable and the clean checkout to agree with the fixed release. A fixed install with no receipt is read from its detached checkout and its executable's digest, and is admitted only when `revision` and `digest` name exactly those. Bootstrap then creates the admitted ref at that revision only if it is absent, and the fixed receipt only if it is absent, and refuses rather than overwrite either when it names another release. It creates `serving/` when absent. It then places that release under `releases/<sha>`, seeds `serving/current`, and links `bin/.gunbc-tree-receipt` through `serving/current/.gunbc-pair-receipt`. It installs the launcher drop-ins and reloads systemd. It is idempotent.

`prepare` changes nothing the running instance uses. Every step reads first and reuses what already matches the target, so running `prepare` again for the same revision and digest changes nothing (`instance_move_prepare_over`):

1. **Check the candidate.** Its checkout must be clean at the revision and its executable must carry the digest. Then run `stage0 verify-compiler <candidate> <rustc>`, which must match the instance toolchain's `rustc`. On a refusal, rebuild the candidate with locked dependencies.
2. **Place the release.** If the release at `releases/<sha>` already verifies (`instance_move_ready`), it is kept. Otherwise the release source is a fresh clone at `releases/<sha>/source` and the executable is hard-linked to `releases/<sha>/gunbc`. The revision is fetched into the instance checkout only if the checkout lacks it. The attempt-worker helper snapshot under `/opt/gunbc/attempt-system-unit-helpers/<instance>/<revision>` is verified first and written only when it does not verify (`gunbc.host.host_effect_realize` `dark_helper_snapshot_over`), so a pinned worker holding it does not block a retry.
   Then run the install phase's prepare half. The install phase derives the deployment's owned-artifact legs with `gunbc.live_deploy.apply_legs` `deploy_apply_plan_legs` over the observed member plan, with the executable, the source tree and the service process kept, because the move itself moves them. Host provisioning is read back, never performed (`deploy_apply_leg_selection`). Each install-file leg is compared with the file on the host and dropped when it holds the rendered bytes (`deploy_apply_owed_legs`). Prepare runs only the legs no running unit observes: object-source and provisioned readbacks, digest checks, and directory ensures. A deployment holding the host's role singletons refuses here: the approval broker keeps its own install route.
3. **Run the gate and preparation.** The release gate runs from one call site, `gunbc.live_deploy.release_pair_activation_exec` `exec_rehearse_release`. Then `stage0 prepare-programs` runs over every entry the selected release serves. Preparation must report a `prepare-programs: ready <entry> <function> key=<key>` line for every entry, or the move stops. The entries are derived by `gunbc.live_deploy.dashboard_release_programs` `dashboard_release_program_entries`:

| Binary | Entry | Function |
| --- | --- | --- |
| `releases/<sha>/gunbc` | `dag/gunbc/roadmap/roadmap_ingress.dag` | `roadmap_ingress` |
| `releases/<sha>/gunbc` | `dag/gunbc/live_deploy/instance_release_move.dag` | `instance_release_move_cli` |
| `releases/<sha>/gunbc` | `dag/gunbc/fabric/fabric_storage_ingress.dag` (when the row holds the fabric endpoint) | `fabric_storage_ingress` |
| `bin/gunbc` | `dag/gunbc/live_deploy/release_pair_deliver_cli.dag` | `release_pair_launch_admit_cli` |
| `bin/gunbc` | `dag/gunbc/roadmap/roadmap_belt_tick_cli.dag` | `belt_observe_once_cli` |

4. **Rehearse the placed release.** `gunbc.live_deploy.startup_rehearsal` `rehearse_deployment_startup` starts every served ingress of the row from `releases/<sha>/gunbc` over `releases/<sha>/source` at the target revision. It runs inside the execution lease, as the unit's user, with an emptied environment built from the unit's own `Environment=` lines (`live_deploy_serve_environment_directives`): the user-manager runtime directory and bus point into the rehearsal directory, `HOME` and `TMPDIR` are the rehearsal directory, the launcher-only variables are dropped, and the read-only OIDC config path is kept. A variable or environment file no class covers, or a different running user, refuses the rehearsal and names the cause. Each ingress listens on a private socket and must answer. Any refusal fails `prepare`, and the running release keeps serving. The report is written beside the release in `.gunbc-move-rehearsal`. An admitted report for the same revision and digest is reused by a retry. The directory of the latest failed rehearsal is kept as `<instance root>/startup-rehearsal-failed`, older rehearsal directories are removed, and the refusal names it.

`switch` publishes the release. Its steps are one typed fold (`instance_move_switch_steps`):

1. **Pause the triggers.** The trigger set is derived from the row's emitted install plan: every `.path` and `.timer` unit it installs or starts (`instance_move_trigger_units`). The release-bound units and the delivery service are services, so they are never in it. The active ones are stopped and added to `<instance root>/.gunbc-move-paused-triggers`, which keeps any units an earlier attempt left paused.
2. **Classify workers.** With the triggers paused, every active worker is classified by `gunbc.live_deploy.instance_release_move` `instance_move_worker_safety`. A worker pinned to this instance's helper snapshot continues across the restart. Each of these defers the switch and is named in the message:
   - an unpinned worker;
   - an unattributable worker;
   - a unit in transition;
   - a reviewer;
   - another writer of the instance;
   - an unobservable manager.

   On a deferral, if the host still holds the selected release as one whole, the triggers this attempt paused are started again and the record goes back to what it was. Otherwise nothing is started again and the record stays. Either way the move exits 75. There is no per-move exemption.
3. **Install, switch half.** The step first refuses unless it runs from the candidate checkout, at the target revision and clean (`instance_move_candidate_refusal`, the same check `prepare` makes). The remaining owed install legs run: unit and path-unit files, the tree-remote unit, their reloads and restarts. When no file differs, no reload or restart runs. A restart of a release-bound unit is never run here, because the continuation restarts them. A restart of a `.path` or `.timer` unit is not run either: it is added to the paused-trigger record, so `confirm` starts it with the others. While the legs run, `.gunbc-move-install-owed` beside the release keeps the restarts owed, so an interrupted run restarts them again. Every release-bound unit whose `systemctl is-enabled` does not read `enabled` is enabled here (`instance_move_enable_legs`), so the units come back after a reboot. The units carry `[Install] WantedBy=multi-user.target`.
4. **Record the predecessor.** The predecessor is recorded in the incoming release's `.gunbc-rollback`, unless the selector already names the target. The worker classification is written beside it in `.gunbc-move-workers`. When a pinned worker continued across the restart, check that its capture completed: that is the acceptance receipt until a harness can witness it (the frontier `instance_move_mid_work_restart_frontier`).
5. **Move the fixed release.** The instance checkout, admitted ref (compare-and-swap from the predecessor) and fixed executable move to the release, and the fixed programs are prepared.
6. **Install units.** The launcher drop-ins and the attempt-drain unit for the revision are installed. A hand-era drop-in declared in `instance_move_retired_hand_drop_ins` (for the lab row, `60-lab-pair.conf`) is removed from each release-bound unit, so only `gunbc-release-pair.conf` sets `ExecStart`. Then systemd reloads.
7. **Publish and restart.** The shared continuation (`gunbc.live_deploy.release_pair_activation_exec` `exec_run_activation_continuation`) publishes the selector and restarts every release-bound unit.

`confirm` first waits for the units to answer. Each read is classified per unit (`instance_move_unit_answer_of`). A unit whose main process is still the launcher shell (`ActivationLaunching`: the executable is the resolved `release_pair_launcher_interpreter_path`) is pending. So is a unit with a port that has not yet reported a revision. A different executable, a digest mismatch or a moved invocation refuses at once and is never waited out. Pending reads repeat every `live_deploy_service_ready_poll_cadence` up to `live_deploy_service_ready_poll_bound` (`instance_move_await_verified`). Readiness still pending at the bound exits 80 (`instance_move_readiness_pending_exit`), not 1, and the triggers stay recorded; run `confirm` again. After the units answer, `confirm` restarts the recorded triggers and retires helper snapshots that no unit references. If the standings refresh timer was paused, it runs the refresh service once and waits for it to finish. It then reads readiness once through `gunbc.live_deploy.readiness` `service_readiness_with_served_roadmap_readiness`, against the candidate release observed from the checkout `confirm` runs in, and reports two verdicts in `.gunbc-move-confirmation` beside the release:

- `service accepted; publication current` exits 0.
- `service accepted; publication pending` exits 79 (`instance_move_publication_pending_exit`). The service is not failed and nothing loops; run `confirm` again after the next standings refresh.
- Readiness still pending at the bound exits 80 (`instance_move_readiness_pending_exit`).
- A refused readiness, or a service that stopped answering as the selected release, fails `confirm`.

Run `prepare`, `switch` and `confirm` from a clean checkout of the target revision: the install phase and the publication check both read the candidate release from the checkout they run in. From any other checkout they are refused before anything changes.

That checkout, and the candidate `plan` rehearses, must also hold the revision's complete object closure. Placement fetches the revision's full history from the candidate into the release checkout, and a partial clone (for example `--filter=blob:none`) cannot fetch a missing object lazily while it is serving that fetch, so placement fails on the first absent blob. Hydrate a partial clone before running: fetch the missing objects (`git rev-list --objects --missing=print <revision>` lists them), or use a full clone.

`move` first reads the instance the way `verify` does (`instance_move_route`):

- The target is already selected and verifies, its confirmation report accepts, and the record is closed (`instance_move_record_closed`: no trigger recorded as paused and no open transaction): `move` exits 0. Nothing is paused, installed, restarted or rehearsed.
- The target verifies but the record is not closed, or its confirmation report is absent, unreadable or does not accept, or the selected units are only pending readiness: `move` runs `confirm`. That waits for the units, installs, restarts or removes the piece acceptor's timer, and resumes the triggers. It restarts no release-bound unit.
- Otherwise `move` runs `prepare`, `switch` and `confirm` in order.

## Failure

A failed step names the step. If it failed before the install step ran, and the host still holds the selected release as one whole (`instance_move_as_found`), the triggers this attempt paused are started again and nothing else changed. Once the install step ran, or if `confirm`'s verify fails, this attempt resumes nothing. The triggers stay recorded and the message lists them; ones that an earlier `confirm` already resumed may be running. The record also names the release whose install began or finished. While an install has only begun, or another release's install finished, `confirm` refuses and `move` runs in full. The record is removed only after `confirm` has done everything it owes. A record that is not whole, or that names a unit that is not a trigger of this instance, refuses before anything changes. Earlier releases wrote a plain list of units; such a record refuses too, and running `move` again does not help. Before anything is started, two things must hold: `verify` exits 0 for the selected revision and digest, and every unit file the last attempt could have changed matches that release. Matching unit files alone are not enough, because the program or the source checkout may already belong to the other release. If both hold, start the listed triggers this release still has, delete the file and run `move` again. If either does not, start nothing, keep the file and ask the owner of this route. Run `move` again: it converges forward from the record.

The record also carries the open move's transaction: the predecessor and the incoming release, each as revision and digest. That transaction decides which operation a command continues (`instance_move_subject_of`), before routing, approval or any effect:

- `move`, `prepare`, `switch` or `confirm` naming the transaction's incoming release continues that same move from its recorded predecessor, even after the selector already moved. Any other target refuses and names the open move.
- `rollback` naming the transaction's predecessor returns to it. Naming any other release, the incoming one included, refuses and changes nothing; `move` to the incoming release finishes the move instead.
- `bootstrap` refuses while a transaction is open.
- While the record cannot be read, every command that changes the host refuses, `prepare` and `bootstrap` included. An absent record is not an unreadable one and refuses nothing.

A successful run leaves the deployment able to accept its next legitimate move:

- `move` to a release that verifies and was confirmed changes nothing only when the record is closed. If the record still holds a transaction, with no install begun and no trigger paused, `move` runs `confirm`, which closes it; another move is then admitted.
- Activation credits a serve unit that already runs the selected release only when every release-bound unit runs it too. Each unit is observed once and judged by the shared reactivation judgment (`gunbc.live_deploy.release_pair_activation_exec` `exec_reactivation_judgment`). Only a unit it authorizes is restarted before `confirm` verifies (`instance_move_restart_outstanding`). If any unit's invocation moved during its observation, nothing is restarted and the step fails; run `move` again once the units have settled.
- A release's `.gunbc-rollback` is written once, by the first move into it, and is never overwritten. A move into a release whose record names another predecessor, or whose record is not a regular file, refuses before triggers pause or an install is recorded, so any other move stays open. The same judgment (`instance_move_checkpoint_standing`) decides the check before the switch, the readback after writing the record, and the predecessor a rollback restores. That release is entered again only from its recorded predecessor.
- A recovery, including the restart and verification of the restored predecessor, accepts a staging link that names another release and removes only its own. A forward `verify` accepts no staging link.

What a failed move does is derived from what a restart would start, not configured per row (`gunbc.convergence_failure_disposition` `convergence_failure_disposition_of_facts`):

- A restart still starts an admitted release: `LeaveRefused`. Nothing is restored, and the refused state is kept for investigation.
- A restart would refuse and the exact predecessor the move recorded (`.gunbc-rollback` in the incoming release) is intact: `RestoreCapturedPrior`. The selection and the fixed install are put back and the predecessor's units restart only if they do not already answer as it. A readback of the exact predecessor must then agree.
- A restart would refuse and no intact predecessor exists: `FixForward`. Run `move` again.
- Either fact cannot be read: nothing is restored until it can.

Triggers are resumed only when the host holds one release as a whole (`instance_move_as_found`, or for `rollback` either end of its move, `instance_move_rollback_coherent`) and, after the install step ran, only once the units the install rewrote are settled at the release that now serves. A failure before worker safety was established on a host that is not whole resumes nothing. A recovery that resumes triggers starts every recorded trigger the release still has, the piece acceptor's timer included when its declared standing is running. `confirm` leaves that timer to the acceptor legs it runs itself. `rollback` returns success only once the predecessor is restored, those triggers run and the record is closed. Run again after an interruption, it finishes what the record still holds, and once the record is closed it changes nothing. `rollback` requires the exact `.gunbc-rollback` record, and refuses a tampered record, a foreign selection or a fixed install. Pass the predecessor's revision and digest. It needs the same approval as any other move of the deployment.

## Verify service and publication separately

- `verify` exits 0 only when the selection, the fixed release, and every release-bound unit's process (executable, digest, working directory) agree. The dashboard must also report the selected revision on its health endpoint. A side unit without an identity-bearing endpoint may report pending readiness.
- `confirm` reports the publication separately. Exit 79 means the service is accepted and the standings were published under another release or are not ready yet.
