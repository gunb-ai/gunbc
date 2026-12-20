# Evidence — #17857 (sudo per-command grant probes; witness isolation + sudo-stub Write fix)

Head under test: `c7fd4c3d14a25cb2fef5738be05b1ece28d87f4f` (branch `session/wise-seal-85-retract-lease`).
Judge binary: `/tmp/ws85-lease-target/release/gunbc` (sha256:b14a9bab0e19d0ac04572a7ad4392ea35a45c441d913b4031f5069090ca917ac); CLI binary `/home/briansrls/.worktrees/gunbc/wise-seal-85-cargo-a2-checkout/release/gunbc`, `gunbc --version` = `gunbc c7fd4c3d14a25cb2fef5738be05b1ece28d87f4f` (head taken from the binary that executed, quoted per run).
Freshness: each run printed `gunbc test: binary fresh against this checkout's build slice: /tmp/ws85-lease-target/release/gunbc (sha256:b14a9bab…)`.
Red probe: branch `red-control/pr17857-rootshape-admit-all` @ `26f14688221105cdab02b407fd31e7ec94d6d5fe`, single commit whose parent is exactly the green head (red_base = green_at = c7fd4c3d14a…). It changes only the witness stub generator (`w_lease_adopt_rooted_rules` mk rule → admit-all at the claim root); production files untouched.

## Witness 1 — //test/claim/live_deploy/release_pair_activation_exec_witness:all (GREEN by execution)

Wet, granted turn (heavy-fifo `wetTrioI_est30m`, released 22:38:32Z):

```
claim route: //test/claim/live_deploy/release_pair_activation_exec_witness:all — 130 claim(s): 127 held, 0 did not hold, 3 unobserved
```

The 3 unobserved are the systemctl-bound trio from main (#17656), cause `shell-spawn-refused: '/usr/bin/systemctl' … No such file or directory` — grouped as main-side environment, not cited as held.

Isolation contract (this PR's witness change): every adoption claim asserts its root ABSENT at start and creates it itself; a leftover root makes the claim did-not-hold. Discriminating runs:

```
witness_lease_adoption_real_two_acquisitions_take_the_one_inode — 1 claim(s): 1 held, 0 did not hold, 0 unobserved  (run 1, root cleared before; L4a-exit:0)
witness_lease_adoption_real_two_acquisitions_take_the_one_inode — 1 claim(s): 0 held, 1 did not hold, 0 unobserved  (run 2, same state, no clear between; L4b-exit:1)
ISO-PROOF-OK
```

## Witness 1 (RED leg) — admit-all root rule (the discriminating red)

Same claim (`witness_lease_adoption_stub_roots_are_not_admit_all_wrong_shaped_stage_is_refused`) run wet against the red stub branch:

```
witness_lease_adoption_stub_roots_are_not_admit_all_wrong_shaped_stage_is_refused — 1 claim(s): 0 held, 1 did not hold, 0 unobserved  (at red stub 26f14688221; RED-TREE line in turn log; L3-exit:1)
green side, same binary, same session (granted turn redIso_est60m, L0): 1 claim(s): 1 held, 0 did not hold, 0 unobserved — `HELD outcome=Pass eval_steps=1631 cpu_ms=56`
```

Rootshape verdicts at the green head (T1 run): the production-shaped LOCK-stage operand `…/.gunbc-deployment-execution/adopt-rootshape.lock.stage.7781` is admitted (stub exit 0, stage dir created); the wrong-shape operand `/tmp/ws85-lease-control/.gunbc-wrong-lock-prefix.lock.stage.7781` (breaks the literal `.gunbc-deployment-execution.` prefix; a `.stage.NNNN` suffix alone is admitted by production by design) is refused with exit 8 and `REFUSED-MKDIR-SHAPE` in the stub log. At the red stub the wrong-shape operand is admitted → claim does not hold, and `REFUSED-MKDIR-SHAPE` is absent from the red stub log:

```
Red-run stub log (from /tmp/ws85-lease-control/adopt-rootshape/sudo.log, copied to the durable steps tree at green-evidence/red-rootshape-sudo.log): both operands executed as plain mkdir rows:
-n mkdir -- /tmp/ws85-lease-control/.gunbc-deployment-execution.adopt-rootshape.lock.stage.7781
-n mkdir -- /tmp/ws85-lease-control/.gunbc-wrong-lock-prefix.lock.stage.7781
```

`REFUSED-MKDIR-SHAPE` count in the red log: 0 (the admit-all rule let the wrong shape through — the wrong-prefixed stage dir exists on disk afterwards, which the claim asserts against). The green-side stub sudo.log line was not re-captured after the earlier leg-init error; the green verdict stands from the granted turn redIso_est60m (1 held, outcome=Pass, eval_steps=1631, quoted above), and the red pair above already discriminates: the same claim holds at the green head and does not hold at the admit-all stub, same binary, same session.

## Witness 2 — //test/claim/typed_argv_exec_realization_witness:all

Wet, granted turn (heavy-fifo `t2Retry_est55m`):

```
claim route: //test/claim/typed_argv_exec_realization_witness:all — 23 claim(s): 13 held, 6 did not hold, 4 unobserved
```

Per-claim verdicts and the environment labels per manager ruling (verbatim run line required for any environment-unobserved label):

Verbatim, granted turn `t2Retry_est55m` (slot acquired 03:55:10Z, released 04:16Z), binary `gunbc c7fd4c3d14a25cb2fef5738be05b1ece28d87f4f`, fresh-slice line `binary fresh against this checkout's build slice: /tmp/ws85-lease-target/release/gunbc (sha256:b14a9bab…ca917ac)`:

```
claim route: //test/claim/typed_argv_exec_realization_witness:all — 23 claim(s): 13 held, 6 did not hold, 4 unobserved
```

Environment-unobserved (verbatim spawn-refusal line from the run; host has no /usr/bin/sudo):

```
witness_sudo_nopasswd_grant_list_probe_typed_argv_holds UNOBSERVED outcome=RuntimeError cause=shell-spawn-refused detail="shell spawn refused: 'sudo' could not be executed: No such file or directory (os error 2) (no process ran, so no exit status exists; declare an extdeps.transports.shell ShellOutcome output field to receive this as ShellSpawnRefused)"
witness_sudo_nopasswd_probe_typed_argv_holds UNOBSERVED outcome=RuntimeError cause=shell-spawn-refused detail="shell spawn refused: 'sudo' could not be executed: No such file or directory (os error 2) …"
witness_sudo_probe_host_effect_apply_typed_argv_holds UNOBSERVED outcome=RuntimeError cause=shell-spawn-refused detail="shell spawn refused: 'sudo' could not be executed: No such file or directory (os error 2) …"
witness_tailscale_grant_list_host_effect_apply_typed_argv_holds UNOBSERVED outcome=RuntimeError cause=shell-spawn-refused detail="shell spawn refused: 'sudo' could not be executed: No such file or directory (os error 2) …"
```

(claims my PR edits are the first two; they compile at this head — the earlier ClosureDiagnostics on the nominal cast is fixed — and are listed here, not cited as held.)

Did-not-hold, untouched by this PR, each with diagnosis (no spawn-refusal line in the run, so per the environment-label ruling they stay did-not-hold):

```
witness_posix_effective_principal_read_typed_argv_holds DID-NOT-HOLD outcome=Fail eval_steps=11 cpu_ms=28
witness_read_principal_host_effect_apply_typed_argv_holds DID-NOT-HOLD outcome=Fail eval_steps=418 cpu_ms=24
witness_ssh_argv_exec_clean_token_holds DID-NOT-HOLD outcome=Fail eval_steps=349 cpu_ms=2
witness_ssh_sudo_grant_list_argv_shape_matches_local_authority DID-NOT-HOLD outcome=Fail eval_steps=506 cpu_ms=2
witness_ssh_sudo_probe_argv_shape_matches_local_authority DID-NOT-HOLD outcome=Fail eval_steps=1182 cpu_ms=3
witness_sudo_all_grant_under_all_runas_admits_any_command DID-NOT-HOLD outcome=Fail eval_steps=112 cpu_ms=0
```

Diagnoses (source-verified; none of these lines is touched by this PR):
- rows 1–2 assert the HERMETIC refusal text `hermetic effective-principal observation unavailable`; under `--wet` the read is genuinely observed, so the hermetic-designed assertion is false. Their lane is the hermetic run, not wet.
- rows 3–5 drive `typed_argv_exec_over_ssh` to `operator_host_srv1`; the wet claim host has no ssh authority there, so the arm is non-Converged and the claim returns false. Host-environment; their lane is a host with the ssh authority.
- row 6 is a PURE MODEL claim (no effects; `cpu_ms=0`): `sudo_nopasswd_grant_list_admits_probe` returns false for the `(ALL : ALL) ALL` + `(ALL) NOPASSWD: ALL` listing. Deterministic on any host; unchanged in the file since #13783; a pre-existing model-level disagreement on main, reported for routing, not masked here.

Claims my PR edits (`witness_sudo_nopasswd_probe_typed_argv_holds`, `witness_sudo_nopasswd_grant_list_probe_typed_argv_holds`): compile fixed at this head (nominal-cast); their wet verdicts are environment-bound — they spawn `/usr/bin/sudo` via `extdeps.sudo.elevation::sudo_program()` and the wet host has no `/usr/bin/sudo`. **parses + required lane** (hermetic/CI lane); not cited as held.

## T3 //test/claim/grounded_principal_witness:all — owed-unobservable (main-side, routed)

All 23 claims UNOBSERVED outcome=ClosureDiagnostics at this head; verbatim: `dag/test/claim/grounded_principal_witness.dag:8:49: error: unresolved type 'NonEmptyStr'` (also :9:62, :92:54, :170:42, :171:66, :190:83; `unresolved type 'DeployTargetHostObservation'` at :103:31). The module imports only `std.algebra`; #17857 touches neither it nor its dependencies; last edits #18084/#16302/#15881. Broken on main independent of this PR (routed via manager to fierce-dove). Not cited as held.

## Host-environment group (this host: no /usr/bin/sudo, no systemctl)

| group | claims | verbatim cause |
|---|---|---|
| no /usr/bin/sudo | 4 typed_argv UNOBSERVED above | `shell spawn refused: 'sudo' could not be executed: No such file or directory (os error 2)` |
| no /usr/bin/systemctl | 3 release_pair_activation_exec UNOBSERVED (the #17656 trio: `no_live_process_restarts_once_and_pends`, `ordinary_authorized_publication_runs_the_composed_leg`, `two_ticks_of_one_pending_invocation_restart_once_then_activate`) | `shell-spawn-refused: '/usr/bin/systemctl' … No such file or directory` |
| host-environment did-not-hold | 5 typed_argv rows (hermetic-designed ×2, ssh-authority ×3) | see per-row diagnoses |

## Two-tick hermetic experiment (corrected reading — not cited as a finding)

Per fierce-dove-781's re-read of the turn log (my first report misattributed the daemon; corrected here):
- run1 (Hermetic, `.gunbc` cleared) and run2 (Hermetic, state kept): both UNOBSERVED — ended inside compile (frontend ~30 s, normalize ~5 s, no evaluation started) at the 900 s bound on a throttled host. They say nothing about the two-tick claim; recorded as unobserved for lack of time in compile.
- wet leg: UNOBSERVED `cause=shell-spawn-refused` (`/usr/bin/systemctl` missing, same host-environment group as the systemctl trio). CLEANUP FINDING: it left an un-reaped gunbc process — pid 3680565, cwd `/tmp/ws85-2tick/base/releases/bbbb…/source` — alive in the post-wet scan and again at the run2 scan (same pid; run2 found it, did not start it). Killed by exact pid. This is a wet-claim cleanup defect, not a hermetic spawn; it joins the post-merge follow-up record with the systemctl trio and the unenrolled-claim enrolment fix.

## Non-observations (disclosed, never cited)

- Combined turn released 02:00:34Z under srv1 load average 47–77 (srv3 down): typed_argv :all, red leg, and both isolation legs timed out (124) in the module-compile phase; no verdicts produced. All legs re-executed in later granted turns; only those runs are cited.
- An earlier T2 attempt granted before the failure mode was known was let finish and is not cited.
- Leg-init once ran `rm -rf /tmp/ws85-lease-control` after T1 (my v6 script error), destroying T1's rootshape sudo.log after the fact; T1 verdicts/summary survive in the run log. Rootshape log evidence now comes from the dedicated red/green legs, whose logs are copied to the durable steps tree, not only /tmp.

## Disclosures

- One off-turn parse-gate probe earlier in this lane ran outside a granted turn (disclosed and passed to fierce-dove; not repeated).
- `pgrep`/kill used only with split-string patterns and exact pids of my own processes; no other session's pid or ticket touched.
- provisioning/ bytes untouched by this PR; no CI enrollment; no budgets raised.
- All pushes are branch-named (`git push origin <branch>`); no `--all`/`--mirror`; remote heads read back after push.
