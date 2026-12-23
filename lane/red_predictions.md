# Red predictions, registered before any cut

Registered here (and to be repeated in the first line of the turn that cuts each one) BEFORE the
mutation is made. Every new red is the sole child of the merged head (origin/main with #18368 in it,
merged into `piece/provider-expansion-acquires-unchanged-bytes-once`), changes ONE file, and is pushed
by literal refspec with an `ls-remote` read-back. The nine existing refs
(`18187-governed-root-reread-r5`, `-record-before-read-r11`, `-snapshot-cache-bypassed-r9`,
`-ordinary-read-through-link-branch-r5`, `-link-referent-digest-from-disk-r5`,
`-bytes-less-file-fact-guard-removed-r5`, `-failed-read-records-nothing-r6`,
`-link-observation-counted-as-acquisition-r5`, `-replay-counted-as-acquisition-r5`) stay where they are
as history; each new cut takes a fresh suffix.

## A. Rust-route reds (one file: src/v1/stage0/src/cli_run/demand_acquire.rs)

1. `18187-snapshot-cache-bypassed-r12` -- in `acquire_row_bytes`, skip the `ACQUIRED_ROW_BYTES`
   lookup so every call reads. PREDICT:
   `successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot` fails on its
   one-`Rc`-allocation-per-path assertion (the second settle hands a fresh `SourceFile` for a path the
   run already acquired). It must NOT first fail the digest-not-from-disk assertion; if it does, the
   mutation is in the wrong place and the red is discarded, not re-scoped.
2. `18187-governed-root-reread-r12` -- in `read_layout_module`, drop the `consulted_governed` collapse
   so a governed root listed twice is asked twice. PREDICT:
   `the_same_governed_root_supplied_twice_acquires_the_provider_once` fails with the provider file's
   acquisition count == 2 where 1 is owed.
3. `18187-bytes-less-file-fact-guard-removed-r12` -- in `read_set_record_observed_with`, delete the
   `!(kind == "file" && consumed.is_none())` exemption so any recorded file fact raises a count.
   PREDICT: `a_derived_roster_directory_acquires_every_physical_row_once` fails on a row counted twice,
   and `a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk` fails. Both must name the
   same cause (a counted observation nobody read), not two different failures.
4. `18187-record-before-read-r12` -- move a record point so a file fact is recorded before its bytes
   are in hand (`consumed: None` where the route does hold bytes). PREDICT:
   `a_file_fact_recorded_without_the_bytes_consumed_is_refused` stops refusing; and the same run's
   disk-observed counter rises, which is the second half of the same assertion pair.
5. `18187-link-referent-digest-from-disk-r12` -- in the followed-link record, pass `consumed: None` so
   the referent's digest is taken from disk. PREDICT:
   `a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk` fails on the LINK arm's
   `disk_observed == 0` assertion only; the ordinary-file assertion must still pass.
6. `18187-ordinary-read-through-link-branch-r12` -- route the ordinary governed read's file fact
   through the followed-link constructor. PREDICT: the same control fails on the ORDINARY-file
   assertion, which is the distinction its `-r2` cut missed (that one failed the link assertion, the
   same failure as #5, and so could not tell the two routes apart).
7. `18187-failed-read-records-nothing-r12` -- remove the probe that records a fact for a path that
   could not be read. PREDICT: `a_regular_file_that_cannot_be_read_still_stays_in_the_receipt` fails --
   the row disappears from the receipt rather than staying in it with no bytes.
8. `18187-replay-counted-as-acquisition-r12` -- make `read_set_replay` call `read_set_note_acquisition`.
   PREDICT: the replay assertion fails, i.e. a replay of the facts a cached answer was produced from
   raises acquisitions > 0. NOTE: the body credits a standalone replay control that the handover says
   does not exist. Either the replay assertion lives inside
   `successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot`, or this half adds
   `a_replayed_read_set_acquires_nothing` and this red falls THAT. Decided at the merge, from the
   merged text, before the cut.
9. `18187-link-observation-counted-as-acquisition-r12` -- `read_set_record_followed_link` counts
   itself as a fresh acquisition instead of an observation of bytes already held. PREDICT:
   `a_derived_roster_directory_acquires_every_physical_row_once` fails (a directory and its rows
   charged twice), or the followed-link control fails, depending on which route the mutation reaches --
   the cut is rejected if it does not fall a named acquisition assertion.
10. NEW, the piece's own open property -- the merged head must make
    `a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once` (and the
    alias-second twin) pass with the summed count == 1. If it already passes at the merged head,
    because #18368's census same-file skip closed it, then the piece's route claim at main is true
    only in combination and I report that rather than inventing a mutation to look like a fix. The
    red that pairs with it is the census skip relaxed to compare path spellings lexically: PREDICT the
    alias-first control reports 2 and the alias-second control reports 1 -- the order dependence is
    the point.

## B. Model-side reds (one file: dag/std/generated_provider.dag), judged remotely

These fell the OWED WITNESS itself, and are the reason the witness is not a decoration. Each is a
`.dag`-only red, so its claim leg goes remote at that red sha; the request list must name
`dag/test/claim/provider_expansion_single_acquisition_witness.dag`.
11. `18187-witness-dedup-keys-declaration-name-r1` -- in the model's acquisition step, dedup demanded
    modules by declaration name instead of by the located module path. PREDICT
    `acquisition_keys_on_the_located_file_not_on_the_declaration_name` fails: two acquisitions collapse
    to one.
12. `18187-witness-dedup-removed-r1` -- emit one owed entry per demand instead of per located file.
    PREDICT `five_demands_over_two_files_acquire_each_file_once` fails (3 entries for std.coercion),
    and `three_sites_of_one_declaration_acquire_the_file_once_and_keep_their_sites` fails its
    `times_acquired == 1` while its site count still says 3.
13. `18187-witness-closure-fact-ignored-r1` -- ignore the closure membership fact so a module already
    in the closure is owed again. PREDICT `bytes_already_in_the_closure_are_never_acquired_again` fails
    (count 1, and no `AcquisitionMadeNoProgress`), and
    `one_acquisition_of_a_file_serves_every_demand_on_it_and_the_step_then_completes` fails its
    `AcquisitionComplete` leg.

## C. Registered after keen-otter-775's ruling (c) -- the new seam

Ruling recorded: "governed read receives its root (keen-otter-775, choice (c))". Thread the root a read
is under through `read_layout_file`, `read_governed_layout_module` and `acquire_row_bytes`, and derive
BOTH keys -- the `ACQUIRED_ROW_BYTES` row-table key and the `read_set_note_acquisition` count key -- from
that one anchor through ONE function. `workspace_root()` stays the default for callers that name no root;
the declared scaffold and its dissolution trigger are untouched and cited. No new env var, no new
once-cell, no fabricated receipt, no caller changed outside the acquisition route except to pass the
default.

14. `18187-count-key-from-spelled-path-r1` (file: src/v1/stage0/src/cli_run/demand_acquire.rs) -- derive
    the acquisition-COUNT key from the spelled path again while the row-table key stays canonical, i.e.
    split the one function back into the two authorities the piece names as the defect.
    PREDICT: `a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once`
    fails with the summed physical-file count == 2 (one recorded under the alias spelling, one under the
    directory's own), while `..._named_second_...` still reports 1 -- the order asymmetry is the
    signature, and a cut that makes BOTH orders fail is not this red.
    Registered here, before the mutation, per the red rule.

## D. Registered after keen-otter-775's enrolment ruling (2026-12-22T00:56Z)

Ruling recorded: enrol in `gunbc.run_demand_acquire_seed_growth` EXACTLY the mod-level items my diff adds,
derived at the real merge as `git diff <merge base with that main>...HEAD` over `src/v1/stage0/src/cli_run/`
MINUS everything #18368's row `gunbc.module_location_root_identity_seed_growth` owns, with the two alias
controls under their ruled names `..._acquires_the_physical_provider_once`; one line of reason per entry.
Impl methods and items declared inside function bodies are excluded (the projection cannot name them).
`test.claim.seed_growth_change_population_witness` green at the merged head belongs in T2's evidence.

15. `18187-roster-entry-dropped-r1` (file: dag/gunbc/run_demand_acquire_seed_growth.dag) -- delete the one
    entry that enrols the new single key-derivation function introduced by the ruled (c) change, leaving
    every other entry and all Rust untouched.
    PREDICT: the completeness join over the real added population refuses, exit non-zero, naming exactly
    that `v1_compiler.cli_run.demand_acquire` key in its `unjustified` set (via
    `gunbc.instruments.seed_growth_change_population`'s `main` -> `roster_coverage_verdict` /
    `gunbc.seed_growth_admission`'s `seed_growth_admit_change`), and NOTHING ELSE changes: the two seed
    witnesses (`test.claim.seed_growth_change_population_witness`,
    `test.claim.seed_growth_admission_witness`) and every Rust control stay green. The refusal is the
    discriminator; a cut that also reddens a witness is not this red.
    Leg shape: the join's `main` is a `gunbc run` entry, which the shim does NOT serve remotely, so this
    red's run is a local wet leg inside a heavy-fifo turn, from the built client.
    Registered here, before the mutation, per the red rule.

## E. Conditional: the nested-leg binding red (cut only if a control re-anchors the workspace root)

- `18187-nested-leg-binds-too-late-r1` -- prediction, registered 2026-12-22T01:42Z: in a control that re-anchors
  the workspace root for a private governed corpus, make the leg touch a route that reads `workspace_root()`
  BEFORE `bind_checkout_root`/`enter_nested_cwd` runs. Predicted refusal: the control's own guard fires --
  "workspace_root() equals the temp workspace" fails, naming the repo root as the value found -- so the control
  reports that it was about to test the repo's `dag/`, not a refusal from the route. If the mutation instead
  passes, the guard is decorative and the control is not evidence of the corpus it names. Cut only for controls
  written in that form; if the final design keeps the repo's governed corpus and per-path assertions, no
  nested-leg re-anchoring exists here and this red is not cut (stated in the body, not silently dropped).

## F. Registered 2026-12-22T07:2xZ, after the no-re-anchoring and (d)-list rulings

- WITHDRAWN, not cut: `18187-nested-leg-binds-too-late-r1` (section E). Ruled out by keen-otter-775
  (msg msg_7459e481 and the (c)-does-not-thread-the-governed-comparison ruling): nothing re-anchors the
  workspace root, no `bind_checkout_root` appears in this PR, and the measured fact stands -- `workspace_root()`
  resolves to the checkout root from any cwd inside it, so a control cannot make it name a temp tree. The
  prediction stays on the record; the body says it was registered and not cut, with that reason.

16. `18187-acquisition-key-anchor-split-from-the-reads-r1`
    (file: src/v1/stage0/src/cli_run/demand_acquire.rs) -- keep the ruled (c) parameter but derive
    `ACQUIRED_ROW_BYTES`'s key from the process-global `workspace_root()` again, while the READ anchors at the
    root it was handed. One file, one mutation: the two key derivations come apart, which is the exact defect the
    piece names.
    PREDICT: the control whose route reads a file under a root that is NOT the checkout root -- the derived-roster
    control reading its rows under the temp workspace it passes (`a_derived_roster_directory_acquires_every_
    physical_row_once`) -- reports acquisitions == 2 instead of 1 for one physical row: the directory walk keys the
    file relative to the temp anchor (`target/<...>/dag/...`) and the row read keys it relative to the checkout root,
    so the unchanged bytes are acquired twice. `disk_observed` is unchanged by this mutation, and the governed-corpus
    controls that pass the repo root as their anchor keep reporting 1 -- that selectivity is the signature. If, at
    the merged head, no control reads under a non-checkout anchor, this red is not cut and the body says so: the
    claim would then rest on the count-key red 14 alone.
    Registered here, before the mutation, per the red rule.

17. NOT a red, recorded so it is not mistaken for one: removing the (c) threading altogether (the read keeps
    joining at `workspace_root()` whatever root it is handed) is NOT felled by any control in this PR, because by
    ruling every governed-corpus control reads the REPO's corpus, where the two anchors coincide. That is precisely
    the capability gap filed as
    `gunbc.integration_concern.governed_root_classification_reads_the_process_global_workspace_root`, not a
    mutation this PR can be shown to refuse. It is named in the body beside the (d) list.
