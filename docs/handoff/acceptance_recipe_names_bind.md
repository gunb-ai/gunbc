# Acceptance recipe — roadmap node `names-bind-to-the-unique-declaration`

Prepared by jolly-cat-313, 2026-12-06, per manager msg (landing note). PR #17423 landed as squash
`19980c596e58358608259c24e13c070ed10686b1`. The acceptance is DEFERRED by its stated trigger
(manager msg_c805325b, corrected per msg_4e5c849d): the witness's red is a PROBE — the landing main
WITH THE DELETION REVERTED — not a commit on main. Whoever records needs nothing beyond this file.

## 1. Trigger (record only after both have landed on main)

1. **#17519** (neat-pike-903): the seven collection-roster operations get declarations in
   `std.algebra` (stacked on the #17423 branch; retargeted to main before/after landing).
2. **Its seed follow-up** (the seed-only builtins homes, snappy-seal-194's lane, whichever the
   manager names): the point is that `v2:std/map_introduction.dag`'s bare roster heads (`fold`, …)
   no longer refuse in the acquisition-prepare context. Today the witness module cannot run there:
   claim-route prepare refuses at bare `fold` @ `v2:std/map_introduction.dag` bytes 4359..4363
   (`collection_roster_template_visible` gate, main's standing wall — the reason the witness was
   cited PARSED in the PR body). When that refusal is gone on landing main, proceed.

Let **M** = the landing main sha after 1+2 (40-hex).

## 2. The witness (module + fns, all in-tree since #17423)

Module: `src/v2/test/claim/native_census/ambient_deletion_assertion.dag`
(`v2.test.claim.native_census.ambient_deletion_assertion`). It resolves SUPPLIED fixture sources
through the resolver door (`v2.compiler.name_resolve.resolve_with_admission_grounded`), asserting:

- RED witness fn (the receipt's `witness_fn`): `ambient_join_head_refuses_as_unbound` — a bare
  `join` head must resolve to `resolve_reason_unbound_symbol` at its span. This is the assertion of
  the deletion; the arm main's deleted primitive-authority answered is gone.
- Companion: `ambient_flat_map_head_refuses_as_unbound` — bare `flat_map` (the eighth roster
  spelling the seven-row rung must NOT admit) likewise unbound.
- Binder side (must stay green on both trees): `keyword_constant_heads_bind_at_both_rungs`,
  `minted_measure_atom_head_binds_at_both_rungs`, `bare_kernel_name_head_binds_at_both_rungs`,
  `atom_no_authority_answers_refuses_at_both_rungs`.

## 3. How to run (executed evidence, both trees)

Per tree T (M, and the probe), build one binary and run the label — sequential, one heavy run:

```
cd <tree> && CARGO_TARGET_DIR=<tree>/ctarget cargo build --release --bin gunbc -j4
cd <tree> && GITHUB_SHA=<T-sha> GUNBC_ROOT=<tree> <tree>/ctarget/release/gunbc \
  test //v2/test/claim/native_census/ambient_deletion_assertion:all
```

GREEN = `[native-verdict] ... passed` per selected test / `every selected test passed`. RED =
`refused at prepare cause=resolve_reason_unbound_symbol` (or, for the assertion fns, a failed
assertion verdict line). Lane-level qualification of a MANUAL run reports the census lane's
admission causes (positive_population_empty, required_native_pass_regressed,
unattributed_exclusions_present) — outside the per-test witness, as on the recorded n7 readings
(see receipt https://github.com/gunb-ai/gunbc/pull/17423#issuecomment-7456951952).

Expectations: on **M** all six tests pass (deletion in force: join/flat_map unbound, binders bind).
On the **probe** `ambient_join_head_refuses_as_unbound` FAILS (the restored arm answers `join`, so
"unbound" no longer holds) — that failure IS the red. Record the binary sha256 and the per-test
lines for each side (post as a PR comment on #17423 or a fresh receipt and cite the URL).

## 4. Build the probe (main with the deletion reverted)

Start from M. Do NOT revert `src/v2/compiler/resolve.dag` wholesale — the file also carries this
PR's surviving doors (rung keys, mint door, admitted-kernel-name door) that other files reference;
a whole-file revert breaks the closure build. Instead graft back ONLY the two deleted arms whose
absence the witness asserts, from the pre-#17423 file (`git show 19980c596e5^:src/v2/compiler/resolve.dag`):

1. the primitive-authority arm: `resolve_atom_primitive_authority` and its arm in
   `resolve_atom_unbound_after_declarer` — this alone makes `ambient_join_head_refuses_as_unbound`
   go RED (bare `join` binds again);
2. (companion only) the ambient roster bind of `resolve_realized_declaration`, unkeyed — makes
   `ambient_flat_map_head_refuses_as_unbound` RED too. If the recorded receipt uses only the join
   witness fn (recommended), (1) suffices.

Build must succeed (§3). Confirm witness RED on the probe, GREEN on M. Then push the probe tree:

```
git checkout -b red-control/names-bind-to-the-unique-declaration
git commit -am "red-control(names-bind-to-the-unique-declaration): deletion reverted (ambient arms re-grafted)"
git push github red-control/names-bind-to-the-unique-declaration
```

Let **P** = the probe commit sha (40-hex), durable ref `red-control/names-bind-to-the-unique-declaration`.

## 5. Dictation route + recorder arguments

The receipt line is the operator-law line — produced by
`gunbc.roadmap.roadmap_operator_acceptance::roadmap_operator_acceptance_receipt_line`
(the same member builder the fold reads; it must pass
`roadmap_operator_acceptance_line_parse` / the line-admissible law, so build it from the template,
do not hand-type extras). Shape (member order fixed):

```json
{"variant":"acceptance_recorded","receipt":{
  "node":"names-bind-to-the-unique-declaration",
  "criteria_digest":"<lowercase hex16 of the node's acceptance criteria>",
  "red_control":{"variant":"red_control_executed",
    "witness_module":"v2.test.claim.native_census.ambient_deletion_assertion",
    "witness_fn":"ambient_join_head_refuses_as_unbound",
    "executed_on":"<date the two runs happened, e.g. 2026-12-07>",
    "red_kind":"probe","red_at":"P","red_base":"M","green_at":"M",
    "probe_ref":"red-control/names-bind-to-the-unique-declaration"},
  "handback":{"variant":"handback_delivered",
    "first_artifact":"https://github.com/gunb-ai/gunbc/pull/17423#issuecomment-7456951952",
    "further_artifacts":["<URL of the witness-red/green runs receipt posted per §3>",
      "https://github.com/gunb-ai/gunbc/pull/17423"]},
  "accepted_by":"<operator name>","accepted_on":"<date>"}}
```

The operator dictates that line; whoever runs the recorder:

```
gunbc run --entry dag/gunbc/roadmap/roadmap_event_cli.dag \
  --function roadmap_acceptance_record_cli \
  --arg repo_root=/opt/gunbc-lab/codex-provider-feedback-v0/source \
  --arg receipt_line=<the line above> \
  --arg pr_url=https://github.com/gunb-ai/gunbc/pull/17423 \
  --arg head_sha=<final accepted head; #17423 landed as 19980c596e58358608259c24e13c070ed10686b1> \
  --arg author=principal:<authority>/<namespace>/<subject> \
  --arg red_kind=probe --arg red_at=P --arg green_at=M \
  --arg red_base=M --arg probe_ref=red-control/names-bind-to-the-unique-declaration
```

(The package to the operator is the command MINUS `--arg author=`, plus the repo_root above; the
author is the operator's authenticated principal — a bare email cannot be written. The probe arm
REQUIRES red_base+probe_ref and refuses them on the on_main arm; the CLI words each refusal by
flag. `--arg pr_url`/`--arg head_sha` arrive together or neither.)

## 6. Non-blocking editorial leftovers (follow-ups, not acceptance gates)

1. `src/v2/test/claim/native_census/ambient_deletion_pair.dag` ~L93: the carried-homonym comment
   still says "identity census 6 under mutation = 6 without" — relabel to the agreed wording: the
   carrier's six SELECTED TESTS pass with and without the mint-map mutation (the count is the
   selected-test count, not a resolved-identity census).
2. The historical N7 table (first pair section) in receipt 7456951952 lists the head row as tree
   `4cc57034727`; the recorded `tested_tree` of n7_head6 is `5e24c450f47` (the paragraph below the
   table now says so; align the table row itself when the receipt is next touched).

## 7. Durability pointers

- All #17423 pair/mutation logs: this branch under `docs/handoff/runs_final_4cc57034727/` and
  `docs/handoff/runs_final_407edc0624a/`.
- Census scripts: `docs/handoff/n7_closure.py`, `docs/handoff/roster_census.py`,
  `docs/handoff/roster_none_sites.tsv`, `docs/handoff/roster_homing_note.md`.
- Dumper instrument (jolly-eagle-502's r24): `src/v2/test/claim/native_census/ambient_binding_census_dumper.dag`.
