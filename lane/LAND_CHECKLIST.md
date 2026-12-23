# LAND-TIME CHECKLIST -- PR #18187 (piece/provider-expansion-acquires-unchanged-bytes-once)
Run ONLY after keen-otter-775 sends the go (same message that says #18368 landed) AND names a GREEN main.
Everything here happens in W=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge (branch
piece/provider-expansion-acquires-unchanged-bytes-once, currently 83f2a6b970f == origin).
Lane L=/home/briansrls/.worktrees/gunbc/bold-dove-139-lane. Heavy legs: one ticket at a time through
/home/briansrls/.worktrees/gunbc/heavy-fifo.sh, queued form:
  heavy-fifo.sh bold-dove-139 <step> /home/briansrls/.worktrees/gunbc/turn-wall.sh 88 -- bash $L/turn_launcher.sh <body.sh> <log>
Never set TURN_MARK in the body. Export a private CARGO_TARGET_DIR under $W/target for the whole turn, RUSTC_WRAPPER empty.

## 0. Gates before ANY of it
- [ ] go received from the manager, quoting the green main sha (never merge a main the manager has not called green;
      3d0ce4f54a3 is red, 05ddea727be was the last green).
- [ ] `git -C $W status --porcelain` EMPTY (refuse on any entry, name it). Keep all logs/scripts outside $W.
- [ ] `git -C $W rev-parse HEAD` == `git ls-remote origin refs/heads/piece/provider-expansion-acquires-unchanged-bytes-once`.
- [ ] re-take the judged-red snapshot: `git ls-remote origin 'refs/red-control/18187-*' > $L/red_refs_live_$(date -u +%FT%HZ).txt`
      (42 lines expected; these names are never re-cut -- $L/red_status_crosscheck.txt).
      Compare on ALIGNED PAIRS, never whole lines: `ls-remote` answers `<sha>\t<ref>` while an older
      snapshot stores `<ref> <sha>`. A raw `diff` then reports all 42 lines changed, and asking
      `ls-remote` for a ref named by a sha answers nothing -- both look like a deletion and neither is
      (this cost a false alarm at 16:35Z). The compare that means something:
      `tr '\t' ' ' < snap | awk '{print $1" "$2}' | sort` vs `awk '{print $2" "$1}' < now | sort`, then `comm -3`.

## 1. The ONE land-time merge (no rebase, no second merge)
- [ ] `bash $L/merge_main.sh <green-main-sha>` -- parks any local-only head on scratch/, fetches, merges
      `origin/main` ONCE, stops on conflict.
- [ ] Conflicts are expected in FOUR files, not two: `src/v1/stage0/src/cli_run/demand_acquire.rs` and
      `src/v1/stage0/src/cli_run/resolved_program_store.rs` (one hunk each; see $L/conflict_plan_v2.md §1, §26, §28),
      AND both carriers `dag/gunbc/run_demand_acquire_seed_growth.dag` /
      `dag/gunbc/generated_provider_acquire_seed_growth.dag` -- main added 67 and 47 lines to them since merge-base
      `b47ad4e00` while I added 17 and 2 roster rows. Resolve by taking MAIN's file and re-applying my rows; then run
      `python3 $L/test_strip_dag_imports.py`, whose my-diff check reports any row that went missing (§41).
      resolved_program_store: keep the canonicalized both-sides comparison in program_scope.
      demand_acquire: take MAIN's side where main moved a fixture path (read what the body below the hunk loads).
      Re-derive from main's current bytes -- the rehearsal resolutions are notes, not commits.
- [ ] `cargo fmt --all --check` must pass (the repo's pre-commit hook runs it anyway).
- [ ] Commit with the trailer `Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>`; `git add <paths>` only,
      never `git add -A` after any regen.
- [ ] Tier-0 check (must print nothing):
      `git diff origin/main...HEAD --stat -- .gitattributes .gitignore provisioning .github/workflows`
      Never commit regen drift there; never touch `src/v1/stage0/src/source_layout_seed_projection_generated.rs`.
- [ ] Do NOT run heal_repair / main_wet. If mirror drift appears, report it to the manager instead.
- [ ] AUTHORED-IMPORT GATE (#18562, landed in 3cfd797d485): the required gate REJECTS authored `import` lines in .dag
      files, INCLUDING in files git merged WITHOUT a conflict -- `git merge` keeps my pre-#18562 form silently. Audit
      my own footprint, capture first, never pipe into `grep -q` (SIGPIPE/pipefail fail-open, fleet trap msg_2f0f4172):
      `hits=$(git diff --name-only "$MB" HEAD -- '*.dag' | tr '\n' ' '); grep -nE '^import ' $hits` (and the same diff
      against the green main I merged). Any hit is removed or must be inside a quoted fixture string. The tool is
      `$L/strip_dag_imports.py`: removes `^import` lines and qualifies every previously-imported name by its module
      path, string-literal aware. `$L/test_strip_dag_imports.py` is an ORACLE, not a style check -- main already
      carries import-free copies of both carriers, so transforming my pre-#18562 copies must reproduce main's bytes
      apart from the rows I add, and it does (witness + both carriers; 4 import blocks, 25 + 4 + 4 names). Import-free
      Run it on the MERGED tree, never by dropping in prepared files: `$L/importfree/` holds evidence copies only
      (importfree.test passes: 0 `^import` lines, 0 bare `provider_acquisition_step`), because main's own qualified
      rewrite of these files landed in #18431 (`3d0ce4f54a3`) and the merged carriers carry main's newer rows.
      `$L/test_strip_dag_imports.py` must pass at the merged head: it replays main's own before/after pair at
      `3d0ce4f54a3` byte-for-byte, checks my copy is the merge-base plus my rows with 0 dropped, and round-trips
      un-qualification back to the original body for all three files. This gate is one more reason the (c)/#18368
      merge is load-bearing.

## 2. Same commit or one follow-on commit: the four repairs
- [ ] DELETE my duplicated root-identity pieces, keeping #18368's: `canonical_under_workspace` duplicates,
      `source_root_identity`, `workspace_anchored`, `enter_nested_cwd`, `NestedCwd`, `RootIdFixtures`,
      `ScopeFixtures`, `GovernedRootAlias`, and the control
      `the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling`.
      CONDITION: whatever replaces RootIdFixtures must keep the Drop guarantee for `pe_rootid_*` fixtures;
      if it does not, keep my guard and say so in the PR body.
- [ ] RENAME five controls `a_governed_corpus_*_is_one_authority` -> `..._acquires_the_provider_once` (assert only
      acquisitions == 1 and disk_observed == 0; provider.path equality is #18368's ground, cite it nowhere), and the
      two alias controls -> `a_custom_corpus_behind_a_symlink_root_named_{first,second}_acquires_the_physical_provider_once`.
- [ ] SOURCE-PROSE SWEEP: `python3 $L/strip_added_docs.py` (deletes explanatory doc comments in ADDED code; test
      names carry intent, rules belong in checks). It deleted 401 comment-only lines in a dry run and
      `cargo fmt --all -- --check` passed after. No red names in Rust comments (they live in $L/red_predictions.md
      and the PR body's red table only).
- [ ] (c) THE PRODUCTION CHANGE (§33 of conflict_plan_v2.md): add
        `fn acquisition_route(path: &str) -> String { canonical_under_workspace(&workspace_root(), Path::new(path)).to_string_lossy().into_owned() }`
      and use it to build the key in `read_set_note_acquisition` and `read_set_note_disk_observation` only.
      `read_set_record_acquired` keeps the SPELLED path. Controls index `reads.acquisitions` / `reads.disk_observed`
      through the same route. Governed classification untouched; no second root-identity authority.

## 3. Enrolment (seed-growth) re-derivation
- [ ] `python3 $L/enrolment_extract.py <base> HEAD $W > $L/enrolment_merged_tree.txt` where <base> is the merge base
      of the land-time head (`git merge-base origin/main HEAD`). 39 mod-level added items were predicted (37 in
      demand_acquire.rs, 2 in provider_acquire.rs); re-derive, do not reuse the prediction blind.
      BOTH enrolment artifacts in the lane are PRE-deletion (extracted against the pushed head `83f2a6b970f`, so they
      still list `RootIdFixtures`, `ScopeFixtures`, `NestedCwd`, `source_root_identity`, `workspace_anchored`,
      `enter_nested_cwd`, `GovernedRootAlias` and the program-scope control). Run this step only AFTER the §2
      deletions; the expected post-deletion shape is `$L/enrolment_predicted_postdelete.md`, and any name that differs
      from it is a stop-and-reconcile, not a row to write.
- [ ] One `SeedGrowthJustification` row PER CHANGE with that change's purpose as its reason; per-item purposes go in
      the PR body's enrolment table. Carriers: `dag/gunbc/run_demand_acquire_seed_growth.dag`,
      `dag/gunbc/generated_provider_acquire_seed_growth.dag`. Tests enroll as `...demand_acquire.tests`.
- [ ] The instrument `gunbc.instruments.seed_growth_change_population` refuses on ADDED unexplained items; its own
      witness is self-contained, so per-PR coverage is proved by its `main()` = a LOCAL WET `gunbc run` leg,
      disclosed as local in the PR body.

## 4. Push the head, then the legs (one label per client session, argv logged)
- [ ] push by literal refspec `HEAD:refs/heads/piece/provider-expansion-acquires-unchanged-bytes-once`,
      then `git ls-remote` read-back equals the pushed sha. No force.
- [ ] `--version` of the binary you cite must be the exact sha with NO `-dirty`, `git status --porcelain` empty,
      read immediately before the build and again before citing. Build with `CARGO_TARGET_DIR=$W/target` from the
      commit being cited, inside $W (outside the checkout the toolchain is 1.100.1, not the pinned 1.93.0).
- [ ] T1 build leg, T2 controls leg (15 post-merge filter names in $L/t2_controls.sh; a filter matching zero tests
      must FAIL the leg), T4 join entry -- THESE go through heavy-fifo + turn-wall.
- [ ] T3 remote claim leg: `bash $L/t3_remote.sh` -- run OUTSIDE heavy-fifo and OUTSIDE turn-wall (fleet rule
      21:4xZ: an in-turn client gets killed mid-wait by the 88-minute wall, leaving an UNKNOWN that may not be
      re-sent, and it squats a heavy slot while only queueing for a seat). The script enforces the preflight:
      shared `GUNBC_REMOTE_CLIENT_SLOT_DIR=/home/briansrls/gunbc/.git/gunbc-remote-client-slots` must exist and be
      writable (otherwise DO NOT start -- report the boot id to the manager; verified present and writable on this
      host, boot id 70eb3b4b-97d2-400a-906e-d78e66ea4e9a), MemAvailable >= 30 GB, one client per PR (never kill a
      running one), clean binary whose `--version` equals HEAD with no `-dirty`. Launch is the mandated form:
      `GUNBC_REMOTE_CLIENT_SLOT_DIR=<dir> setsid nohup timeout --kill-after=60 14400 <gunbc> test <one label> > <log> 2>&1 < /dev/null &`.
      `GUNBC_REMOTE_CLIENT_SLOTS` / `..._WORKTREE_SLOTS` are never raised.
      Classification is `$L/t3_classify.py --rc <rc> <log> <receipt>`: answer FIRST, then stdout verdict rows;
      the banner and ServeReady are printed and ignored. Re-send only on its `RESEND=` line --
      `allowed-no-cost` when the log's LAST line is `waiting for a local client slot` (nothing was sent),
      `allowed-first-extra` (ONE further run) when the receipt shows outcome UNOBSERVED with every request either
      window `not-sent-within-caller-bound`/`walk-stopped-within-caller-bound` or only capacity-full answers;
      `forbidden` otherwise. `spent`/`refused` windows, no receipt, or a client killed after
      `started ssh.Session.ExecPortableWordsFromFile` mean UNKNOWN: stop, no re-send, send log + receipt to the
      manager. Before the one further run, send the FIRST receipt verbatim (argv redacted).
      A served verdict counts only if the request list names the label's own module file, the snapshot tree equals
      the cited sha's tree, and the source_ref stamp is from that dispatch.
      `$L/t3_claim.sh` is a stub that refuses (exit 64); history in `t3_claim.sh.superseded-in-turn`.
      A served verdict counts only if the request list names the label's own module file, the snapshot tree equals
      the cited sha's tree, and the source_ref stamp is from that dispatch.
- [ ] T4 join-entry leg (LOCAL WET, disclosed): `bash $L/t4_join.sh` inside its own heavy-fifo ticket -- it runs
      `$W/target/release/gunbc run dag/gunbc/instruments/seed_growth_change_population.dag main` (argv overridable
      with `RUN_ARGS`; a refusal of that argv is reported verbatim, not re-spelled). It refuses unless the binary's
      `--version` equals HEAD with no `-dirty` and porcelain is empty at both ends, and it prints the DISCLOSURE
      block (argv, host, start/end, version) that the PR body must carry next to the roster table. Run only AFTER the
      land-time head is pushed: the instrument measures against `gunbc_merge_target_ref`. Never overlap with T1/T2.
- [ ] NO local claim leg. The 10:43Z four-part `--local` evidence rule is WITHDRAWN (21:2xZ): the
      `chain-unbounded` line is a banner printed on ordinary attempts, not a broken remote. `t3_claim.sh` has no
      local path at all (old copy kept as `t3_claim.sh.pre-2127Z`). The only local exception left is the 12-19
      build-slice ruling, which a witness-only `.dag` PR does not qualify for.

## 5. Reds (after the head is final -- each must be the sole child of the head it is judged against)
- [ ] new suffix per red, registered in $L/red_predictions.md with its PREDICTION BEFORE the cut;
      `bash $L/cut_red.sh <red-id> <patch> [suffix]` -- pushes refs/red-control/<suffix> (manager ruling),
      refuses if the name is live in refs/red-control/, refs/heads/red-control/ or refs/heads/red/, refuses a
      two-file patch, and undoes itself if the push fails. ls-remote read-back is printed; compare it yourself.
- [ ] the drop-one-roster-entry red is expected to be REFUSED as unjustified by the seed-growth join entry -- that
      refusal is itself the evidence; record it in the body.

## 6. Hand over
- [ ] PR body finalized from $L/pr_body_draft.md: fixture placement (measured), 8 corpus writers, enrolment table,
      remote leg evidence (host + start time + the four conditions), red table with ref+sha, tier-0 attestation,
      heal position (never run).
- [ ] send the green head sha to keen-otter-775. DO NOT MERGE.

## 0a. Silence rule (manager, 21:1xZ, msg_c25b4072)
Send NOTHING to keen-otter-775 until the go arrives in one message (#18368 landed AND main green). Each status
message costs the manager a read. This OVERRIDES any idle nudge that says "message your manager starting with
Blocked:" -- those nudges have been answered three times (20:58Z, 21:08Z) and the manager has explicitly asked for
no further status. If an idle nudge arrives: verify state read-only at most, do not message. No polling either.

---

## 11. Recovering the lane after a wipe or a container restart

Nothing in the lane is the only copy. `bash $L/backup_lane.sh` pushes the whole lane to
`refs/heads/session/bold-dove-139-lane-backup` (idempotent; refuses exit 66 if origin does not answer
`ls-remote` at the local head, exit 65 if the lane dir is gone). Current backup: 145 files at 0628b9d92b8.

Restore BEFORE re-running any leg script if the lane dir is missing:

    git -C /home/briansrls/gunbc worktree add --lock --reason "bold-dove-139 lane restore" \
      /home/briansrls/.worktrees/gunbc/bold-dove-139-lanebackup session/bold-dove-139-lane-backup
    cp -a /home/briansrls/.worktrees/gunbc/bold-dove-139-lanebackup/lane/. $L/

Then re-run the two fast self-tests before trusting anything:
`python3 $L/test_strip_dag_imports.py` (must end `FAILURES: none`) and `python3 $L/t3_classify.py`.

## 12a. Counting my own processes: never pgrep on prompt words

`pgrep -fa 'gunbc test'` matches **this session's own agent process**, because its command line embeds
the task prompt, which contains those words -- it reported 3 phantom remote clients at 17:12Z. Count by
exact executable instead: `ps -C gunbc --no-headers | wc -l`, `ps -C ssh`, `ps -C cargo`, `ps -C rustc`,
plus the ticket count in `heavy-fifo.d/`. Same family as the ls-remote field-order trap: a plausible
pattern over text you do not control, read as a fact.

## 12. Known shared-repo noise, do not "repair"

`git fsck --connectivity-only` on the shared repo (git 2.47.3) prints only
`error: refs/<...>: invalid reflog entry <sha>` lines, on reflogs of branches created in the last
minutes (`gunbc/witty-pike-887/...`, `evidence/stern-wolf-63-measurements`, `session/bold-dove-139-lane-backup`).
Every flagged oid exists as a commit, `git reflog show` reads them, tips resolve and push normally: format
noise, not damage. Never `gc`, `prune`, or `reflog expire` there, and never edit another session's reflog
(a corrupted live one can break that session). Report by path and count only.
