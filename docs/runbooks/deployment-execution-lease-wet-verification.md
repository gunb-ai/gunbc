# Deployment-execution lease: wet verification checklist (srv1)

Scope: the evidence items deferred by the A2 slices (side-chat rulings, option C). This
checklist is OPERATOR-OWNED: it runs on srv1 with the deployment's real principals and real
systemd. Worker sessions have no srv1 contact. Run everything from a checkout of the pinned
head; record every command's verbatim output. Nothing here widens a permission, changes a
mode, or adds a privileged effect: if a step would (a refusal that can only be cleared by a
new grant), STOP and record it — that is a finding, not a step to force.

Identity discipline: before any leg, record `gunbc --version` and `sha256sum` of the exact
binary file you will execute; every evidence block below carries both plus the git head the
binary's own freshness attestation names (`gunbc test: binary fresh against this checkout's
build slice: ...`). Take heads from the binary's attestation, never from an earlier
`git rev-parse`.

Paths and names are DERIVED, never typed from memory: the deployment identity (host identity,
instance id, deployment name) comes from the admitted `HostDashboardInstance` row; the lease
path is whatever the production derivation prints — take it from the run's own output
(`gunbc-deployment-execution-lease/1 host=... deployment=... instance=... base=...` binding row
and the derived lock path), and use that exact path in every `stat`/`flock` below. The service
user is the spec's `svc.service_user` (as emitted by
`gunbc.live_deploy.emit live_deploy_belt_pair_delivery_unit_file`).

## P0 — host facts (record, change nothing)

1. `systemd --version` — expect 257.9 (the calibration revision named in the pair-delivery work).
2. `ls -l /usr/bin/systemctl` — expect the real unit (the host lane where the three deferred
   identity legs become observable).
3. For the deployment's base root `<BASE>` and the derived lock's containing directory `<DIR>`:
   `stat -c '%U:%G %a %n' <BASE> <DIR>` — expect: ownership by the deployment-setup principals
   (root or the install principal), and NO group/world write bit on `<DIR>`. Record the exact
   numbers; this is lease condition D's evidence (the lock INODE'S LIFETIME: trusted principals
   can open it; untrusted principals cannot unlink/replace/redirect it because the containing
   directory is not theirs to write).
4. `getfacl <DIR>` — expect no ACL entry granting write to `svc.service_user`, the CI job
   user, or any world/other. A write grant here is a finding: exclusion can be silently split
   by a replaced inode.

## P1 — the three deferred systemctl identity legs

Run, as the CI job principal, from the checkout:

```
target/release/gunbc test --wet --source-root dag --source-root src/v2 \
  //test/claim/live_deploy/release_pair_activation_exec_witness:witness_exec_no_live_process_restarts_once_and_pends
target/release/gunbc test --wet --source-root dag --source-root src/v2 \
  //test/claim/live_deploy/release_pair_activation_exec_witness:witness_exec_ordinary_authorized_publication_runs_the_composed_leg
target/release/gunbc test --wet --source-root dag --source-root src/v2 \
  //test/claim/live_deploy/release_pair_activation_exec_witness:witness_exec_two_ticks_of_one_pending_invocation_restart_once_then_activate
```

Expect: each route ends `1 claim(s): 1 held, 0 did not hold, 0 unobserved`. These are exactly
the three claims that stay UNOBSERVED on a host without `/usr/bin/systemctl`; here they must be
observed HELD. Record the three claim lines plus the identity block. This closes the option-C
deferral: the absolute `/usr/bin/systemctl` invocation identity is now observed in the host trace.

## P2 — cross-principal acquisition of the SAME lock inode

The recorded witnesses proved same-principal binding/acquisition. These legs prove the two real
principals share one inode WITHOUT any permission widening. Before each flock, capture
`stat -c '%d:%i' <LOCK>`; the inode must be identical before and after every acquisition (same
inode, not a re-created one).

1. Baseline: `stat -c '%d:%i' <LOCK>` — the lock must already exist, published by the deployment
   setup (the apply route's create-only mint). If it is ABSENT and creation would need a
   privileged step, STOP and record — that is the operator-question, not a step to force here.
2. Apply principal acquires (this is the production route itself, run as the CI job user):
   `target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/live_deploy/apply.dag --function live_deploy_apply_prod_role_transaction_wet`
   Expect: lease acquisition in the run's output (binding row read back from the path), the
   transaction's ONE receipt published, exit as the deploy outcome dictates. Record the receipt
   document identity (`live_deploy_receipt.json` classification) and the dev:inode before/after.
3. Pair-delivery principal acquires the SAME path, exactly as its unit does:
   `sudo -u <svc.service_user> flock -x <LOCK> -c true`
   Expect exit 0. Dev:inode unchanged. This is the cross-principal half: `svc.service_user`
   opens the inode the apply side minted, with no new grant.
4. Contention refuses before mutation: hold the lease as one principal
   (`flock -x <LOCK> -c 'sleep 60'`), then, while held, run leg 2's apply transaction.
   Expect: contention refusal BEFORE any mutation (no staging write, no selector change, no
   restart effect) and the transaction still emitting its ONE refusal receipt
   (`live_deploy_transaction_refused`), never a second document. Prove "before mutation":
   `sha256sum` of the current selector and the per-revision locus files identical before/after.
5. Foreign-file and directory refusals (root may stage these; the refusals are production's):
   with the lock ABSENT, as root: `printf 'gunbc-deployment-execution-lease/1 host=X deployment=Y instance=Z base=/nonexistent\n' > <LOCK>`
   then run leg 2 — expect the bind to REFUSE (binding-row mismatch against the derived path).
   Remove it; with the path ABSENT, `mkdir <LOCK>` then run leg 2 — expect the directory-at-
   lock-path refusal. Neither staging may execute any mutation; record both refusals verbatim.
6. Never-unlink-on-release: after all legs, `stat -c '%d:%i' <LOCK>` once more — the inode from
   leg 1 must still exist (release drops the flock, it does not remove the claim).

## P3 — flip go-evidence (after retraction adoption lands; NOT before)

Run only once the retraction lease-adoption PR has merged (flip blocker per the lease module's
split obligation). Evidence that both writers address one lease by DERIVATION:

1. First PairDelivered apply: capture the derived lease path printed by the shared wrap in the
   run output.
2. Pair-delivery unit's next timer tick: capture the derived path in the unit's journal
   (`journalctl -u <pair-delivery unit>` lines naming the lease path).
3. The two strings must be BYTE-IDENTICAL (same derivation, not an agreement). Attach both lines
   verbatim.
4. Exactly one receipt per transaction leg (one-receipt contract), classification matching the
   executed outcome.

## What each block buys

- P0/P2.3: lease condition D on the real host (open-without-widening, directory protections).
- P2.2/P2.3/P2.6: the cross-principal same-inode acquisition named as a wet obligation in the
  #17731 record (P1-1 restatement) — without it the activation wall stays uncredited as exclusive.
- P2.4/P2.5: contention-before-mutation and foreign-binding refusals on srv1's real principal mix.
- P1: the absolute `/usr/bin/systemctl` identity legs, closing the option-C deferral.
- P3: the flip's go-evidence; the flip itself remains an operator decision and operator action.

Record each block as its own evidence comment (command, verbatim output, binary identity block,
git head from the binary's attestation). A leg that cannot run as written is a FINDING to report,
never a step to widen around.
