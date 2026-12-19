# Prepare the lab dashboard before a restart

The lab runs the dashboard and the standings refresh through the interpreter. Its release gate exercises the dashboard once. Preparation then resolves the actual unit entry points without starting a listener or running a belt step. The two native emission checks belong in compiler verification. The dashboard gate makes no claim about native emission.

[The command plan](../../dag/gunbc/live_deploy/dashboard_release_programs.dag) is shared by [the in-place installation](../../dag/gunbc/roadmap/roadmap_dashboard_instance_apply.dag) and [release-pair publication](../../dag/gunbc/live_deploy/release_pair_activation_exec.dag). The [deployment roster](../../dag/gunbc/live_deploy/desired.dag) selects the route. This change leaves that selection alone.

## Replace the probes and compile loop

For an operator-driven move, replace the four missing-function probes, the bundle return-value check and the two compile checks with the gate below. Use a candidate containing the gate and the new seed. A script with a hardcoded entry list ignores `CHECK_ENTRIES`. Running the old loops as well would retain their cost.

The gate can also run in a rehearsal checkout. Preparation must use the **actual directory and root spellings the unit will use**. A successful rehearsal in another worktree does not prewarm the installed unit. An in-place move needs the admitted checkout in position first. Keep the existing idle and writer protections around any change to a shared checkout.

Run as the service owner. Supply the absolute path to the verified staged binary beside the installed binary as `CANDIDATE` and the absolute unit working directory as `SOURCE`. The [lab directory plan](../../dag/gunbc/roadmap/roadmap_dashboard_instance.dag) provisions `resolved-programs` (0711) beside the binary and `resolved-programs/service` (0700) inside it, both owned by the service. A separate account invoking the shared binary can run without using that private store. The release-pair path creates a private store beside its dedicated executable.

```bash
set -euo pipefail
: "${CANDIDATE:?verified staged binary}" "${SOURCE:?unit working directory}"
systemd-run --user --scope --quiet -pMemoryMax=17179869184 -pMemorySwapMax=0 -pRuntimeMaxSec=1800 \
  /usr/bin/env -C "$SOURCE" -u GUNBC_WORKSPACE_ROOT "$CANDIDATE" \
  run --source-root dag --source-root src/v2 \
  --entry dag/gunbc/live_deploy/dashboard_release_gate.dag --function dashboard_release_gate_cli

systemd-run --user --scope --quiet -pMemoryMax=17179869184 -pMemorySwapMax=0 -pRuntimeMaxSec=3600 \
  /usr/bin/env -C "$SOURCE" -u GUNBC_WORKSPACE_ROOT "$CANDIDATE" \
  stage0 prepare-programs --source-root dag --source-root src/v2 \
  dag/gunbc/roadmap/roadmap_ingress.dag roadmap_ingress \
  dag/gunbc/roadmap/roadmap_belt_tick_cli.dag belt_observe_once_cli
```

The gate checks declared entry paths, ingress handlers, the belt pass bound and the route table. It requires a successful planning projection and nonempty daily, dispatch, JavaScript and health responses. A nonzero exit stops the move. No error text counts as success.

The fixed-binary route prepares both programs. The selected release pair prepares ingress in its own release directory. The standings unit still runs from the fixed checkout. Warming it in a release directory would produce a different key.

## Verify the switch

1. Require successful exits and a `prepare-programs: ready` line for each requested entry. Preparation reopens every program after all writes and any budget eviction. A missing store, a missed readback, a missing function or an unreadable program stops preparation.
2. Retain the deployment lease, idle check, revision and digest checks, previous binary and receipt handling. If the lab stays busy, defer the switch and repeat preparation on retry. Never force a restart through active work.
3. Verify that the launched program reports `[resolved-program] reuse key=` with the prepared key, `resolve 0 modules, typing 0 functions` and a `stored_program_load` phase. A changed compiler, input, entry, function, workspace or source root can require a fresh resolve. Treat a corrupt or inaccessible service store as a failure.
4. Check the running revision, health, roadmap and dispatch responses. Confirm a successful standings refresh for the new release. Preparation saves resolution time. The refresh still has to compute and publish its data.

These commands only evaluate the gate and prepare programs. They leave admission, switching, service control and dashboard acceptance to the existing deployment process.
