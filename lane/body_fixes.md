# Body and evidence fixes for #18187 (drafted post-merge; every number to be re-derived from a fresh log)

## 1. Growth-accounting contradiction (14 vs 17)

The body reports 14 demand-acquisition growth additions while the diff carries 17 rows in
`dag/gunbc/run_demand_acquire_seed_growth.dag`. Fix method, not a number: after the merge, read the
roster in that file, count the rows this branch adds against main, and state THAT count in the body,
with the roster symbol cited (`gunbc.run_demand_acquire_seed_growth` `seed_growth_justification_roster`).
Any row that turns out to modify an existing seed item rather than enroll one moves to the
"MODIFIED ITEMS ARE NOT CLAIMED HERE" sentence -- the same wording #18368 uses for `under_source_roots`,
`read_layout_module`, `read_governed_layout_module`, `custom_root_census_walk`, the read-set recorder's
fact kinds, and `resolved_program_store`'s `program_scope` / `observe` / `observe_read_set` / manifest
parse. Those six items are touched by BOTH PRs, so this half must stop claiming them as growth once
#18368's landing makes them main's.

## 2. The standalone replay control that does not exist

The body credits a replay control that the handover says is not in the diff. Two honest resolutions,
decided from the merged text before any red is cut:
- if the replay assertion is really an assertion inside
  `successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot`, the body names THAT
  control and says the replay claim is one of its assertions; or
- if the replay claim needs its own control, this half adds `a_replayed_read_set_acquires_nothing`
  (replaying the facts a cached answer was produced from must raise no acquisition) and the body names
  the new control -- and red `18187-replay-counted-as-acquisition-r12` falls it.
No credit for a control that does not exist.

## 3. `record-before-read-r11` self-contradiction, and the failure table

The body's failure table contradicts its own `record-before-read-r11` row and reads as a tally.
Rebuild the table from each red's own log, one row per red: ref, the head it was a sole child of, the
control it fell, the assertion text it failed on, and the measured value (e.g. "acquisitions == 2 where
1 is owed"). A row is not filled until that red's log is in hand; an unfilled row says "not witnessed",
never a borrowed outcome. Four of the nine old reds were witnessed by controls that #18368 now owns
(`a_governed_corpus_reached_through_a_symlink_{first,second,alone}_is_one_authority`), so their old rows
are retired as history and re-witnessed against the surviving acquisition assertions in this PR.

## 4. Diagnostic tickets: valid vs void

Keep ticket 1151 as valid evidence (binary built from this tree, prints present, build succeeded).
Mark 1161, 1169, 1175, 1183 VOID in the body, with the reason (each ran a stale binary after a failed
build; `-D warnings` in force: borrow error in `demand_acquire.rs`, then `PathBuf` Display in
`derived_row_roster.rs`, then a redundant semicolon at the same line). Say plainly that every
"route X never entered" line after 1151 comes from a pre-print binary. Ticket 1200: cancelled by pid
when the half left the lane, never granted -- state it as not run, not as a result.

## 5. Control inventory

Drop from this PR's control list every `*_is_one_authority` name: they assert where a module lives, and
#18368 owns that property. Add the two acquisition-named controls that replace this half's pair:
`a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once` and
`..._named_second_...`, and say what each discriminates: alias-first versus alias-second ordering of
two spellings of one custom directory, the summed physical-file count == 1, and the digest not taken
from disk. Order matters in the wording: a control that passes in one order and fails in the other is
an order-dependent surplus, and the body must say which order shows it.

## 6. Fixture isolation (P2)

The exposure is wider than the bytes-less control: at head these controls write fixtures into the
walked corpus `dag/test/fixture` -- `gp_layout_probe_*`, `gc_dup_*`, `pe_rounds_*`, `pe_duproot_*`,
`pe_rootid_*`, `pe_custom_*`, `pe_link_*`, `pe_plain_*`. The window is between create and the guard's
cleanup, and another control's whole-tree census walk can meet a foreign module inside it.

RULING FOLDED (keen-otter-775): isolation is a temp workspace UNDER THE TEST'S ROOT, NOT a mutex -- a
mutex serialises the wrong population (a walker can read another test's fixtures mid-flight) and a Drop
guard cannot help a walker that reads while a foreign module still exists. `spawn_workspace_root_locus`
is not usable either: it requires `dag/` AND the release-locus tree receipt, so fabricating a temp locus
manufactures a locus the test does not have. The root is passed as a PARAMETER instead (which is the same
seam the ruled (c) change opens).

OPEN QUESTION RAISED 2026-12-22T01:10Z: `source_root_is_governed_layout` decides governed-ness by
canonical equality with `workspace_root().join(dag)` / `.join(src/v2)`, so a temp directory is never a
GOVERNED root, and the controls that must exercise the governed layout route cannot simply be re-anchored
into a temp tree -- they would answer through the custom census and stop testing the route they name.

Original reasoning kept for the record: moving the fixtures to a per-test directory under
`target/` is NOT available to the controls that exercise the GOVERNED layout route
(`read_governed_layout_module` -> `read_layout_file` -> `read_source_snapshot`), because a file outside
every governed root answers through the custom census instead -- the control would stop testing the
route it names. So:
- a tests-module-local mutex held by every control that writes into a governed root, so the corpus-
  touching controls serialise against each other (parallel cargo threads cannot interleave a create
  with another control's whole-tree walk);
- a Drop guard per fixture that removes its files on EVERY path, panic included (the pattern commit
  `cdd2bad52b5` already applied to the rounds test's sweep), so a failing assertion cannot leave a
  module in the corpus for the rest of the run;
- module paths and file names already carry pid plus the `FIXTURE` counter; keep that and say in the
  body that uniqueness of name is not the mitigation -- serialisation is, because a census walk counts
  what exists while it walks.
Where a control genuinely needs no governed root (the custom-corpus pair), its fixture goes under
`ws.join("target").join("gunbc-demand-acquire-...")` as `custom_corpus_with_alias` already does, and
the body says that control tests the custom route.

## 7. What the body must claim about the route, honestly

The witness drives the model; the model's dedup unit is the located file's module path (an identity,
never a content hash), and `acquisition_keys_on_the_located_file_not_on_the_declaration_name` is the
control that keeps it so. The host route is paired by `the_infer_route_owes_one_acquisition_for_a_real_two_declaration_provider`
in `cli_run/provider_acquire.rs` and by the acquisition-counting controls in `cli_run/demand_acquire.rs`.
If the alias-spelling surplus turns out to be closed by #18368's census skip rather than by a change in
this PR, the body says so and cites the combination, instead of presenting a mutation as this half's fix.


## 8. Final P2 form (ruling 2026-12-22T01:18Z): (c) does not thread the governed comparison

The governed/custom classification stays anchored at `workspace_root()`, so no control of this PR re-anchors
the workspace root and no too-late red is cut. Body section: list the (d) controls (they write into
`dag/test/fixture`; unique pid+counter names; cleanup on every path including panic; the create-to-delete
window disclosed; scaffold cited), list the private ones (temp roots under `target/`), and cite the new
integration-concern row `gunbc.integration_concern.governed_root_classification_reads_the_process_global_workspace_root`
beside the (d) list as the recorded gap.
