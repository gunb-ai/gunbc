# Conflict-resolution plan for #18187 after #18368 lands

Measured today (read-only, `git merge-tree --write-tree origin/main 83f2a6b970f` = tree c97d354d967):
two files conflict, ONE hunk each. Everything else auto-merges, including
`dag/test/claim/provider_expansion_single_acquisition_witness.dag` and both seed-growth dags.
The merge to be run is `origin/main` (with #18368 in it) into `piece/provider-expansion-acquires-unchanged-bytes-once`.

## Fork risk, enumerated by name

Items that BOTH #18187's branch and #18368 add (intersection of added item names; everything here is
first-half content that #18368 owns):
`canonical_under_workspace`, `source_root_identity`, `workspace_anchored`, `enter_nested_cwd`,
`NestedCwd`, `RootIdFixtures`, `ScopeFixtures`, `GovernedRootAlias` (with its `create` / `drop` / `Drop`),
`a_governed_corpus_reached_through_a_symlink_{first,second,alone}_is_one_authority`,
`a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_is_one_authority`,
`a_governed_corpus_spelled_relative_alone_from_a_nested_directory_is_one_authority`.
Decision for every one of them at the merge: **delete mine, keep main's** (= #18368's as merged).
Where one of my surviving controls needs such a helper, it reuses main's copy -- `GovernedRootAlias`
for an alias root -- rather than carrying a second one.

## src/v1/stage0/src/cli_run/resolved_program_store.rs -- one conflict hunk, three added hunks

- HPS-1 (conflict, in `program_scope`, the store-inside-a-source-root refusal): mine routes both sides
  through `canonical_under_workspace`; #18368 defines that relation and modifies the same function.
  **Take main's, delete mine.** Post-merge read-back: the refusal text ("the store root ... lies inside
  the source root ...") must still be reached through an alias spelling; if #18368's merged text does
  not canonicalise both sides, that is a gap in #18368 and I report it rather than re-adding my copy.
- HPS-2 (`program_scope` doc comment stating the key is the directory a root names) and
  HPS-3 (the hash loop: `field(&mut h, canonical_under_workspace(...))` instead of `field(&mut h, root)`)
  -- first-half content. **Delete mine, keep main's.**
- HPS-4/HPS-5 (`key_algebra_tests::facts` and the `binary_slice_tests` helper constructing
  `AcquiredReads` with the two fields this half adds: `disk_observed`, `acquisitions`) -- **keep mine**,
  re-checked against main's `AcquiredReads` shape, since these are construction sites that must name
  every field.

## src/v1/stage0/src/cli_run/demand_acquire.rs -- one conflict hunk, and four auto-merge zones that must be read, not trusted

- HDA-1 (conflict, inside `mod tests`): main's side is a single doc-comment line for the pre-existing
  `an_entry_compile_acquires_the_generated_provider_a_crossing_demands` (main reworded it to name
  `host_text_crossing_only`); my side is this half's ~1.26k-line inserted test block, ending in the older
  wording of that same comment. **Keep main's line in place, keep my inserted block**, and inside that block:
  - delete the five `*_is_one_authority` controls #18368 adds (keep its copies, arriving from main);
  - delete my `a_custom_corpus_behind_a_symlink_root_named_{first,second}_is_one_authority` pair and
    replace it with two acquisition-named controls --
    `a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once` and
    `..._named_second_...` -- carrying ONLY the acquisition assertions (the summed-acquisition == 1 and
    digest-not-from-disk assertions), with the path-identity assertions dropped as #18368's property;
  - delete my first-half helpers listed above and re-point my controls at main's.
- Auto-merged, must be read top to bottom after the merge (both PRs edit these seed items):
  - `read_layout_module`: my ONE CONSULT PER GOVERNED ROOT collapse (`consulted_governed`, keyed by
    `source_root_identity`) sits on top of #18368's root-identity gating. Both changes must survive as
    one code path: identity decides WHICH root is asked, the collapse decides it is asked ONCE.
  - `custom_root_census_walk`: both modify it (#18368 adds the same-file skip, I add the row-table
    consult). Text-level auto-merge here can silently produce a walk that both skips and re-reads.
  - the `read_set_record_*` family: #18368 edits `read_set_record_to` / `read_set_record_acquired`; I
    split the record points (`read_set_record_chain`, `read_set_record_observed_with`,
    `read_set_note_acquisition`). The invariant to re-assert after merging: the acquisition counter has
    exactly ONE incrementer, `read_set_note_acquisition`.
  - `read_derived_roster_module_under`: both touch it; keep #18368's identity gating and my
    directory-fact-plus-rows-are-one-acquisition change, and check the P1-3 point the handover names
    (a directory whose observation already reads its row files, then `acquire_dir_files` again).
- Auto-merged and unshared (keep mine as is, verify only that they still compile against main's edits):
  `cli_run.rs` (4 lines, the entry source recorded with the bytes in hand),
  `derived_row_roster.rs` (46), `native_lane_runner.rs` (7), `provider_acquire.rs` (99, the
  infer-route pairing control `the_infer_route_owes_one_acquisition_for_a_real_two_declaration_provider`).

## Static lead on the open double acquisition (no build, read-only)

At head every read route goes through the one table: `read_source_snapshot` -> `acquire_row_bytes`,
and both corpus walks call `acquire_row_bytes` too, keyed by `canonical_under_workspace`. So a second
count is NOT a second read through that table -- it is a route that records an acquisition outside it.
Note the asymmetry: the byte table is keyed by the CANONICAL path while `read_set_note_acquisition`
keys its counts by the SPELLED path string. Two candidates, in order:
1. `read_layout_module`'s custom branch: under roots `[dag, alias, corpus]`, `alias` and `corpus` are
   CUSTOM roots, so the governed collapse does not apply to them; `custom.get(name)` is asked per root
   and can hand the same census entry back twice, recording once per spelling. #18368's census
   same-file skip may close this as a side effect -- that is exactly what the two renamed controls will
   measure at the merged head.
2. `read_derived_roster_module_under` recording the `dir` fact and then calling `acquire_dir_files`.
If it is still 2 at the merged head: one instrumented run, a `Backtrace::force_capture` print inside
`read_set_note_acquisition` filtered on the acquisition's OWN path (`a.path.contains(...)`), never on
the backtrace text.

## The seam this half now owns (ruling (c), keen-otter-775)

Call-site census for threading the root, measured read-only on main:
- `read_governed_layout_module` -- 2 callers: `keyed_module_lookup.rs` and `demand_acquire.rs` (the
  governed branch of `read_layout_module`).
- `read_layout_file` -- 1 caller: the governed whole-tree read in `demand_acquire.rs`.
- `acquire_row_bytes` -- 3 callers: `read_source_snapshot`, and the two corpus walks (the keyed whole-tree
  read and `custom_root_census_walk`).
- `read_source_snapshot` -- one caller OUTSIDE the acquisition route: `emit_host.rs`, which keeps the
  default (`workspace_root()`), unchanged.
So the threading is four call sites plus the one key-derivation function; nothing widens.
Open feasibility question for T2, flagged not guessed: whether a temp locus needs anything beyond
`<ws>/dag/test/fixture/*.dag`. The two fixtures in
`successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot` declare only `Int`-typed
items, and the frontend is handed exactly the files it is given, so the first temp-workspace control
settles whether the compile pulls any std file; if it does, that control is one of the ones named under
(d)'s disclosure rather than one that copies std into a temp tree.
