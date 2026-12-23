# Piece provider-expansion-acquires-unchanged-bytes-once — merge plan v2 (against #18368's landing)

Scratch merge 83d36c931eb (local only, never pushed) merged main 2b0b6c3f735 into 83f2a6b970f. It showed
the two textual conflicts and, more importantly, that "defined once" was an artefact of #18368 (head
069a89d2578) not being on main. This file is the plan for the REAL merge: merge the main of that moment
(no rebase), delete my copies of every first-half definition keeping #18368's, then put the ruled (c)
change on top.

## 1. Textual conflicts against main 2b0b6c3f735 (scratch measurement, `git merge-tree` and a real merge)

Exactly two files, one hunk each:

- `src/v1/stage0/src/cli_run/demand_acquire.rs` — one hunk spanning my inserted acquisition-control
  block (1262 lines) against main's one reworded doc line on
  `an_entry_compile_acquires_the_generated_provider_a_crossing_demands`. Resolution: keep my block,
  take main's doc line. main also moved that control's fixture to
  `dag/test/fixture/host_text_crossing_only.dag` (its body auto-merged); my head still spells
  `dag/test/claim/host_text_crossing_entry_witness.dag` in the doc line only. Both fixture paths exist
  on main; every fixture path my block references exists on main.
- `src/v1/stage0/src/cli_run/resolved_program_store.rs` — one hunk inside `program_scope`: main keeps
  `store_root.starts_with(workspace_root.join(root))`, my side computes
  `store_identity`/`identity` through `canonical_under_workspace` for BOTH sides of the
  store-inside-a-root refusal. Keep mine. Everything else in that file auto-merges (the two
  `AcquiredReads { disk_observed, acquisitions, .. }` test-literal sites are my additions and merge
  cleanly).

## 2. The fork list: what my branch must DELETE in the real merge (keep #18368's)

Definitions (all currently in `src/v1/stage0/src/cli_run/demand_acquire.rs`):

- `canonical_under_workspace` — #18368: `pub(crate) fn canonical_under_workspace(anchored_at, path)`
- `workspace_anchored` — #18368: `pub(crate) fn workspace_anchored(anchored_at, path)`
- `source_root_identity` — #18368: `fn source_root_identity(root: &str)`
- `enter_nested_cwd` and `NestedCwd` — #18368 has both (with `run_nested_leg`, `spawn_nested_leg`,
  `NESTED_LEG_MARKER`, `nested_leg_body_spoken_relative_{alone,and_absolute}`)
- `RootIdFixtures`, `ScopeFixtures`, `GovernedRootAlias` — #18368 has all three
- the five `..._is_one_authority` governed-corpus controls: their NAMES go to #18368 (its
  `one_provider_admitted_under_one_authority` bodies win). Mine survive under acquisition names — see
  section 10(a), which supersedes the earlier draft of this list.
- `the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling` (mine) — #18368 carries
  the store-scope pair in `v1_compiler.cli_run.load_route_tests`:
  `each_order_of_the_same_roots_is_its_own_store_scope_and_is_never_served_the_other_answer` and
  `a_provider_admitted_only_by_its_located_directory_misses_the_store_when_that_directory_moves`, plus
  `the_stored_program_scope_keys_each_root_by_its_directory_and_the_name_it_was_given`. Mine rides on my
  `ScopeFixtures`, which goes, so mine goes with it.

Roster entries to delete from `dag/gunbc/run_demand_acquire_seed_growth.dag` (my branch added these and
#18368 enrols the same names in its own row `gunbc.module_location_root_identity_seed_growth`):
`source_root_identity`, `enter_nested_cwd`, `a_governed_corpus_reached_through_a_symlink_first_is_one_authority`,
`a_governed_corpus_reached_through_a_symlink_second_is_one_authority`,
`a_governed_corpus_reached_through_a_symlink_alone_is_one_authority`,
`a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_is_one_authority`,
`a_governed_corpus_spelled_relative_alone_from_a_nested_directory_is_one_authority`.
(`canonical_under_workspace`, `workspace_anchored`, `NestedCwd`, `GovernedRootAlias`, `RootIdFixtures`,
`ScopeFixtures` were never enrolled on my side — nothing to delete, they must simply stay out.)

## 3. What survives, and what it must be rebuilt on

Piece-owned machinery (mine alone, no overlap): `RowAcquisition`, `AcquiredRowBytes`, `acquire_row_bytes`,
`forget_acquired_row_bytes`, `CountAcquisition`, `read_set_note_acquisition`,
`read_set_note_disk_observation`, `read_set_record_already_acquired`, `read_set_record_followed_link`,
`read_set_record_to_with`, `read_set_record_observed_with`, `AcquiredReads::{acquisitions, disk_observed}`,
plus the witness `dag/test/claim/provider_expansion_single_acquisition_witness.dag` and the two seed rows.

Piece-owned controls (mine, must stay, and must be rewritten onto #18368's fixtures instead of my deleted
ones — `GovernedRootAlias` for the governed-root pair, `CustomCorpus`/`cust_name` for the alias corpus
instead of my `custom_corpus_with_alias`, `enter_nested_cwd`/`NestedCwd` for the nested-directory pair):

- the five governed-corpus controls, renamed per section 10(a) to
  `a_governed_corpus_reached_through_a_symlink_{first,second,alone}_acquires_the_provider_once` and
  `a_governed_corpus_spelled_relative_{alone,and_absolute}_from_a_nested_directory_acquires_the_provider_once`,
  carrying only `acquisitions == 1` and `disk_observed == 0`
- `successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot`
- `the_same_governed_root_supplied_twice_acquires_the_provider_once`
- `one_provider_acquired_once_through` (parameter over both root orders; #18368's
  `one_provider_admitted_under_one_authority` covers ADMISSION, never an acquisition count)
- `a_derived_roster_directory_acquires_every_physical_row_once`
- `a_regular_file_that_cannot_be_read_still_stays_in_the_receipt`
- `a_file_fact_recorded_without_the_bytes_consumed_is_refused`
- `a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk`
- the alias-corpus pair, RENAMED per ruling to
  `a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once` and
  `..._named_second_acquires_the_physical_provider_once`, carrying ONLY acquisition assertions
  (`acquisitions` summed over both spellings == 1, `disk_observed` summed == 0). The provider-path /
  `same_canonical_file` and round-shape assertions belong to #18368's
  `one_custom_corpus_reached_through_a_root_spelled_as_a_link_admits_its_module_once` and
  `the_custom_census_retains_the_spelling_the_containment_route_admits_in_either_root_order`.

## 4. The ruled (c) change, on top of #18368's file

The bug the controls show: one physical row reached through two spellings of one root is read from disk
once (the byte table keys the canonical identity, `acquire_row_bytes` -> `canonical_under_workspace`) but
the ledger counts TWO acquisitions, because `read_set_note_acquisition` keys the `(kind, path)` pair by
the spelled layout path the walk reached it under. Two keying authorities, and the count then depends on
root order: alias-first reports 2 for the provider, alias-second reports 1.

(c) GOVERNED READ RECEIVES ITS ROOT:

- `read_governed_layout_module` and `read_layout_file` take the root they are answering for, instead of
  reading `workspace_root()` themselves; `read_layout_file` currently does
  `let abs = workspace_root().join(&rel)`.
- `acquire_row_bytes` takes the same anchor: `ACQUIRED_ROW_BYTES` key and the acquisition-note key are
  both produced from that one anchor, so the alias spelling and the corpus spelling of one row are one
  key, and the count and the byte reuse can never disagree.
- Call sites that have no root in hand keep the default (`workspace_root()`): `emit_host.rs`'s
  `read_source_snapshot` call keeps the default today and stays.
- No new environment variable, no fabricated locus: `spawn_workspace_root_locus` requires `dag/` plus the
  release-locus tree receipt, so a temp workspace cannot be passed as the workspace root. The root goes in
  as a parameter, exactly as ruled.
- Fixture isolation for the alias/roster controls is a temp workspace UNDER THE TEST'S ROOT (no mutex):
  a Drop guard cannot help a walker that reads while another test is mid-flight.

### What (c) must thread for a temp corpus to be a governed corpus (measured 2026-12-22T01:50Z)

The governed/custom split has exactly two authorities, and today NEITHER follows a passed root:

- `layout_root_is_governed(candidate)` (`source_layout_seed_projection_generated`) is `LAYOUT_GOVERNED_ROOTS
  .contains(candidate)` with `LAYOUT_GOVERNED_ROOTS: [&str; 2] = ["src/v2", "dag"]` -- an exact SPELLING match,
  so only the relative spellings `dag` and `src/v2` pass this arm, never an absolute temp path.
- `source_root_is_governed_layout(root)` (the second arm) canonicalises the root and compares it with
  `workspace_root().join(directory).canonicalize()`.

That split is consulted by every route chooser: `layout_modules_beneath` (skips non-governed roots),
`custom_root_census_walk` (skips GOVERNED roots, walks the rest whole-tree), and the keyed read's
`consulted_governed` loop (governed -> `read_governed_layout_module(root)`, else the census map filtered by
`under_source_roots`). So a control that passes a temp workspace root WITHOUT re-anchoring the comparison gets
the CENSUS branch: the control would stop testing the governed layout route it names. For (c) to isolate a
governed-route control, the anchor has to reach the comparison as well as the read:

- `source_root_is_governed_layout(root, anchor)` -- the canonical arm compares with `anchor.join(dag)` and
  `anchor.join(src/v2)`; the spelling arm stays as it is.
- `read_layout_file` (`let abs = workspace_root().join(&rel)`) and `read_governed_layout_module`.
- `layout_modules_beneath` and `custom_root_census_walk`'s governed skip, so the two branches agree with the
  chooser.
- `acquire_row_bytes`: the `ACQUIRED_ROW_BYTES` key and the acquisition-note key, from the one anchor.
- `workspace_relative_repo_path(rel)` at those sites: a read-set record for a temp-anchored read must be
  anchor-relative, and controls that assert record spellings assert the ANCHOR-relative spelling. This is the
  one place (c) changes what the recorder prints, so it is named in the body rather than slipped through.

Two consequences to carry into the body: an anchor becomes an input that decides governed-ness, which is no
wider than what argv already reaches (`--source-root` names any directory and `anchor_source_root` resolves it);
and a temp-anchored control's records are anchor-relative, not repo-relative. If the manager keeps the governed
comparison anchored at `workspace_root()`, then the five governed-corpus controls CANNOT move to a temp corpus:
they stay in the repo's `dag/` and go on the (d) list with the create-to-delete window disclosed.

### Chdir does NOT re-anchor `workspace_root()` -- measured 2026-12-22T01:40Z, no build

- `workspace_root()` is `CHECKOUT_ROOT.get_or_init(|| workspace_root_from(current_dir))` and
  `CHECKOUT_ROOT: OnceLock<PathBuf>`; `process_workspace_root()` is a separate `OnceLock`. So in a test
  process the FIRST caller fixes the value for the whole process, whatever the cwd becomes afterwards.
- `workspace_root_resolve(spawn, start_cwd)` with no env walks `start_cwd.ancestors()` for a `.git`, and a
  temp directory under `<ws>/target/...` is INSIDE the checkout, so the walk returns the REPO root: entering
  a nested cwd never makes a temp tree the workspace root. With an env (`GUNBC_WORKSPACE_ROOT`) the root is
  admitted only by `spawn_workspace_root_locus`, which requires `dag/` AND `RELEASE_LOCUS_TREE_RECEIPT_NAME`
  -- a fabricated locus, ruled out.
- Consequence for the controls: the governed route's root stays the repo's `dag/` (`source_root_is_governed_layout`
  compares canonical candidates against `workspace_root().join(dag)`/`.join(src/v2)`). #18368's own legs behave
  that way: they pass ABSOLUTE roots explicitly and assert only that the relative spelling `dag` fails to
  resolve from the nested cwd.
- The one way to get a private governed corpus is `bind_checkout_root(root)` (`pub(crate)`, no locus check) in a
  FRESH SINGLE-THREADED child. `CHECKOUT_ROOT.set` is best-effort (`let _ = set`), so it is silently ignored if
  another thread initialised the cell -- which is exactly the hazard manager ruled on: every such control asserts,
  before acting, that `workspace_root()` equals the temp workspace, and a red enters too late to fail on that
  assertion (`18187-nested-leg-binds-too-late-r1`, cut only if this form is chosen).
- Chosen default for the five renamed governed-corpus controls and the custom pair: NO re-anchoring. Their
  assertions are per-requested-path acquisition facts (`acquisitions == 1`, `disk_observed == 0` for the module
  they demand), never whole-tree counts, so a foreign fixture inside the corpus cannot move the verdict; the
  custom pair already walks a private absolute root, where `workspace_root()` is not consulted.

## 5. Roster enrolment gap in my own row (needs a ruling)

`dag/gunbc/seed_growth_roster_hygiene_witness` / `test.claim.seed_growth_change_population_witness`
describe a completeness join: an added mod-level item that no row names is `unjustified`. #18368's own
reason text states the rule: one entry per projected mod-level name, nothing for impl methods or for
items declared inside a function body. Measured against the scratch merge (base `b47ad4e002e`):

- production items my branch added, MOD LEVEL, not enrolled anywhere: `acquire_row_bytes`,
  `RowAcquisition`, `AcquiredRowBytes`, `CountAcquisition`, `forget_acquired_row_bytes`,
  `read_set_record_already_acquired`, `read_set_record_to_with`, `read_set_record_observed_with`
  (`inside_of` is not a mod-level item; `read_set_record_followed_link`, `read_set_note_acquisition` and
  `read_set_note_disk_observation` ARE enrolled).
- test-mod items my branch added, mod level (`col 4` inside `mod tests`), not enrolled:
  `custom_corpus_behind_a_symlink_root_is_one_authority`, `custom_corpus_with_alias`,
  `a_custom_corpus_behind_a_symlink_root_named_first_is_one_authority`,
  `a_custom_corpus_behind_a_symlink_root_named_second_is_one_authority`,
  `a_derived_roster_directory_acquires_every_physical_row_once`.
  (`CustomFixtures`, `RoundsFixtures`, `DupRootFixtures`, `LinkFixture`, `UnreadableFixture`,
  `BytesLessFixture` are declared inside function bodies — not listable by the projection, correctly
  absent.)
- the two renamed alias controls must be enrolled under their NEW names once renamed.

PR #18187's own check rollup at 83f2a6b970f shows only `v2-bootstrap` SUCCESS, `heal-generated-artifacts`
SUCCESS, `parse-verdict-audit` and `heal-fork-skipped` SKIPPED, `mergeable=CONFLICTING state=DIRTY` — the
roster join is not a PR check, so this gap would surface on the main side, not in my PR.

## 6. Auto-merge zones to read, not trust

`git merge-tree` against main 2b0b6c3f735 auto-merged these, and each carries main-side movement that
could change a call signature under my controls: `dag/gunbc/run_demand_acquire_seed_growth.dag` (main
added `layout_tree_directory_literals_match_policy_source`), `src/v1/stage0/src/cli_run.rs` (both sides
touch it), `src/v1/stage0/src/cli_run/provider_acquire.rs`, `src/v1/stage0/src/cli_run/derived_row_roster.rs`,
`src/v1/stage0/src/cli_run/native_lane_runner.rs`. After #18368 lands, `cli_run/demand_acquire.rs` and
`resolved_program_store.rs` will conflict again with different hunks — re-measure before touching anything.

## 7. Reds (from red_predictions.md, unchanged in substance)

Every red is re-cut with a fresh suffix on the green head of the real merge; none of the existing red refs
move. Registered before cutting: `18187-count-key-from-spelled-path-r1` — split the one key function into
two (count keyed by the spelled path, bytes keyed by the canonical identity); prediction: the alias-first
control fails with the summed count 2 while alias-second still reports 1, the order asymmetry being the
signature. The nine existing red names (governed-root re-read, record-before-read, snapshot-cache-bypassed,
ordinary-read-through-link-branch, link-referent-digest-from-disk, bytes-less-file-fact-guard-removed,
failed-read-records-nothing, link-observation-counted-as-acquisition, replay-counted-as-acquisition) must
each fell a DIFFERENT arm from their neighbour; `...-ordinary-read-through-link-branch-r2` is the example
of a defective cut (it felled the link arm, indistinguishable from link-referent-digest-from-disk).

## 8. Enrolment ruling (keen-otter-775, 2026-12-22T00:56Z) — procedure, not a list

ENROL, in `dag/gunbc/run_demand_acquire_seed_growth.dag`, exactly the mod-level items my diff adds:
derive the set at the real merge with `git diff <merge base with that main>...HEAD` over
`src/v1/stage0/src/cli_run/`, minus everything #18368's new row `gunbc.module_location_root_identity_seed_growth`
owns. Do NOT copy today's list: the (c) change names move — the single key-derivation function is new,
`read_set_record_to_with` / `read_set_record_observed_with` may fold back, `acquire_row_bytes` changes
signature. The two alias controls are enrolled under their ruled names
`a_custom_corpus_behind_a_symlink_root_named_{first,second}_acquires_the_physical_provider_once`. One line
of reason per entry. Excluded by the projection's own limits: impl methods (`Drop::drop`, `create`,
`roots`, `admitted_at`) and items declared inside function bodies (my `CustomFixtures`, `RoundsFixtures`,
`DupRootFixtures`, `LinkFixture`, `UnreadableFixture`, `BytesLessFixture`).

Evidence for T2: `//test/claim/seed_growth_change_population_witness:all` green at the merged head, next to
the piece's own label. Red 15 (`18187-roster-entry-dropped-r1`, registered in red_predictions.md section D)
drops one of those entries and must be refused `unjustified` naming exactly that key, with the witnesses
and the Rust controls unchanged — the join's `main` is a `gunbc run` entry, so that leg is local-wet inside
a heavy turn (the shim does not serve `gunbc run` remotely).

Mechanism read this turn (for the record, no build involved): the join lives in
`gunbc.seed_growth_admission::seed_growth_admit_change` over `added_items`, projecting through
`gunbc.rust_item_host_observation` / `gunbc.rust_item_scan` into `std.decl_ref` keys, and
`gunbc.instruments.seed_growth_change_population::roster_coverage_verdict` answers
`RosterCoverageRefused { unaddressable, uncitable, unjustified }` with `coverage_refusal_reason` naming the
keys; its `main` exits failure when the population was not observed. The admission note states the rung
honestly: "no required CI phase invokes the join yet", so an unenrolled item is a dangling red the join
refuses when it is run, not a PR check — which is why the enrolment belongs in my PR and the witness run
belongs in my evidence.

## 9. Unresolved statically: WHERE the second acquisition note is raised (T2 must instrument it)

The alias pair's assertion sums `facts.acquisitions("file", key)` over both spellings of one custom
directory and requires 1. Reading the merged code, the custom census walk (`custom_root_census_walk`) and
the layout walk (`layout_modules_beneath`) both key `ACQUIRED_ROW_BYTES` by the canonical identity, so the
second walk over the same row should answer `RowAcquisition::AlreadyAcquired` and reach
`read_set_record_already_acquired`, which raises no count — that path predicts 1 in BOTH orders. The
measured failure at 83f2a6b970f (ticket 1151) reports 2 alias-first, 1 alias-second, so a third route
raises the second note. Candidates to separate in T2 by printing `AcquiredReads::acquisitions` entries
(scratch, never pushed): `forget_acquired_row_bytes` firing between the two walks (last frame close, or a
collection beginning), `recorded: false` stored by a read made outside any frame/collection, or a
provider-demand route that reads the row through `read_source_snapshot` before either walk. The (c) patch
should not be written before that print is read: the anchor to thread is whichever route raises the note.

## 10. Ruling folded (keen-otter-775, 2026-12-22T01:06Z) — the five governed-corpus controls, and no red refs in source

(a) The five governed-corpus controls are KEPT as mine, renamed — same rule as the enrolment answer
(acquisition is piece 2's, asserted in acquisition-named controls), not an exception:
`a_governed_corpus_reached_through_a_symlink_first_acquires_the_provider_once`,
`a_governed_corpus_reached_through_a_symlink_second_acquires_the_provider_once`,
`a_governed_corpus_reached_through_a_symlink_alone_acquires_the_provider_once`,
`a_governed_corpus_spelled_relative_alone_from_a_nested_directory_acquires_the_provider_once`,
`a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_acquires_the_provider_once`.
They carry ONLY `acquisitions == 1` and `disk_observed == 0` inside `one_provider_acquired_once_through`;
the `provider.path == expected_provider_path` equality is dropped (it is #18368's identity claim). Built on
#18368's `GovernedRootAlias` and `NestedCwd`/`enter_nested_cwd`. Enrolled in my row under the new names;
the five old names leave the row. Section 2's delete list therefore covers the identity MACHINERY and
`the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling` only — not these five.

(b) Reds: my re-cuts fell ACQUISITION arms only. `18187-root-identity-containment-supplied-spelling-r1`,
`18187-root-identity-collapse-supplied-spelling-r1` and `18187-root-identity-without-*` are #18368's ground
and are cited nowhere in my diff.

(c) New rule, applies to every file I touch: NO red-ref citations in Rust doc comments at all. A red ref
lives in the PR body's red table. Measured in the scratch merge: 9 citation lines in
`src/v1/stage0/src/cli_run/demand_acquire.rs` (8 distinct names: `18187-census-duplicate-by-spelling-r1`,
`18187-custom-root-candidate-lexical-r1`, `18187-program-scope-keys-spelling-r1`,
`18187-root-identity-collapse-supplied-spelling-r1`,
`18187-root-identity-containment-supplied-spelling-r1`,
`18187-root-identity-without-canonicalization-r1`,
`18187-root-identity-without-workspace-anchoring-r2`, `18187-row-double-acquisition-r1`), and zero in
`provider_acquire.rs`, `derived_row_roster.rs`, `resolved_program_store.rs`, `cli_run.rs`. Every one of
those lines comes out in the merge, along with the "REDS, each a sole child of the head..." enumerations
inside my control doc comments, which name the same things in prose.

### Correction to the fork list, measured 2026-12-22T01:35Z

`custom_root_census_walk` is MAIN's existing census walker, not a forked name: neither PR adds it (0 added
definitions in either diff, and it is present on main). The only census-adjacent addition in #18368 is
`same_custom_census_identity`, which dedups two spellings of one file into one census entry. So this file is
NOT in the delete list; it is a call site to re-read after the merge, because a census that dedups by identity
changes what a whole-tree walk hands the acquisition path (which is exactly the surplus my alias-pair controls
measure). `custom_source_root_candidates` was a transcription error in my earlier notes -- no such function
exists anywhere in the tree.

## 11. Ruling folded (keen-otter-775, 2026-12-22T01:18Z) -- (c) does NOT thread the governed comparison

(c) stays exactly as ruled: the governed READ receives its root, and both acquisition keys derive from one
anchor. Threading the anchor into `source_root_is_governed_layout` was refused -- which roots are governed is
the module-location authority (`gunbc.source_layout`, the #18368 relation), and changing it inside an
acquisition PR makes a second authority over one question.

Consequences, all folded into the merge work:

- The (d) list -- controls that must write into the repo's walked corpus `dag/test/fixture`, with unique
  pid+counter names, cleanup on EVERY path including panic, and the create-to-delete window disclosed in the
  body, scaffold cited:
  `a_governed_corpus_reached_through_a_symlink_first_acquires_the_provider_once`,
  `..._second_acquires_the_provider_once`,
  `a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_acquires_the_provider_once`,
  `..._spelled_relative_alone_from_a_nested_directory_acquires_the_provider_once`,
  `..._reached_through_a_symlink_alone_acquires_the_provider_once`,
  `the_same_governed_root_supplied_twice_acquires_the_provider_once`, and
  `a_derived_roster_directory_acquires_every_physical_row_once` (its row directory sits in the corpus, which is
  what the control is about). The two nested-directory controls are also the only nested-leg users.
- Private (no governed split consulted): `a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once`,
  `..._named_second_acquires_the_physical_provider_once` (absolute temp roots under `target/`),
  `a_regular_file_that_cannot_be_read_still_stays_in_the_receipt`,
  `a_file_fact_recorded_without_the_bytes_consumed_is_refused` (both already fixture under `target/`), and
  `custom_corpus_with_alias`.
- Filed gap, one new row in THIS PR: `dag/gunbc/integration_concern/governed_root_classification_reads_the_process_global_workspace_root.dag`
  (draft in this lane at `integration_concern_row.dag`). `SuspectedCapabilityGap` with
  `model = gunbc.source_layout.layout_governed_roots`, `standing = RequirementEstablished { by =
  CitesDeclaration { v1_compiler.cli_run.demand_acquire source_root_is_governed_layout } }`, `affected` = the
  classification, `read_governed_layout_module` and the seven (d) controls by symbol, disposition
  `Triaged { home: ExistingHome { gunbc.source_layout layout_governed_roots }, preserve: [], next:
  climbs_when(...) }`, sighting revision `2e34f3306e11e2a2818ae70a52449297ba0e0083` (a revision the landing
  contains -- see the `a_revision_citation_that_no_landing_contains` recurring failure mode).
  No manual roster edit: `gunbc.integration_concern.roster` is a DERIVED roster
  (`DERIVED_ROW_ROSTERS` carries `GUNBC_INTEGRATION_CONCERN`, `ROSTER_BASENAME = roster.dag`), so the row
  joins by standing in the row directory -- and the derived-roster parse sweep is what proves it parses.
  This makes the PR more than witness-only: it adds a seed row, so expect `parse-verdict-audit` to run rather
  than skip, and the row's text is prose the reviewer will read.

## 12. Process state folded (2026-12-22T03:00Z)

- Emitter-input landing hold 02:50Z-07:00Z (or until #18195, #18423, #18518 land, whichever comes first;
  quiet-bear-113 announces). #18187 is HELD: it changes Rust in the build slice AND files a seed row under
  `dag/gunbc/integration_concern/`, and it holds no slot. Authoring, pushing and heal rounds are NOT held, and
  neither are the T1/T2/T3 legs -- only landing is. After the hold: merge the main of that moment (no rebase),
  run heal_check to FixedPoint (one repair round only on drift), and land only with a side-chat APPROVE at that
  final head.
- Toolchain guard in every build/test leg (`toolchain_guard.sh`): rustup picks the toolchain from the CURRENT
  DIRECTORY, not `--manifest-path`, so a build outside the checkout runs the image default (1.100.1) instead of
  the pinned channel (1.93.0 in `rust-toolchain.toml`). Measured here: inside the checkout `rustc 1.93.0`,
  outside `rustc 1.100.1`. The guard cds in, prints `rustc --version` and `cargo --version`, and exits 43 unless
  rustc equals the pinned channel. No build result is cited without that line above it.
- The wall is the shared one at `/home/briansrls/.worktrees/gunbc/turn-wall.sh`, sha256 prefix e5cd61e766e41284
  (identical to fierce-dove-781-lane's copy), boot_id 70eb3b4b-97d2-400a-906e-d78e66ea4e9a. `--self-test` in my
  container: survivors-before-sweep=[72977 72978 72980 72981] found=[72977 72978 72980 72981] left=[] -> PASS.
  My own sweep is deleted.
- The launcher is started DETACHED from any tool call (`nohup ... > turn.log 2>&1 &`) and its log is polled, so a
  tool-call cap cannot kill the wall. If a wall is ever killed by a cap, sweep by the `mark=` on the log's first
  line and report it.
- Known boundary accepted: a process that both clears its environment (`env -i`) and leaves its session
  (`setsid`) carries no mark and is outside every sweep -- check by exact pid; only a per-turn cgroup covers it.
- Credentials checked on request: boot_id 70eb3b4b..., `gh auth status` shows both accounts logged in with no
  Failed/invalid line.
- SEQUENCING DECISION from the hold: even if #18368 lands during the hold (it is dag-only, so it may), the merge
  happens against THE MAIN OF THE MOMENT THE HOLD ENDS, not the main of the moment #18368 lands. Building the
  merge early would buy a stale base that then needs a second merge. So: keep waiting; at hold-end (or when all
  three slotted PRs land) run merge_main.sh against the fresh origin/main, then merge_finalize.sh, then the legs.
- HEAL BINARY RULE, AMENDED (fierce-dove-781, 2026-12-22T04:20Z; supersedes the 04:00Z note where they differ,
  and cancels the "same --version at start and end" check, which would refuse every repair). Why the binary
  changes mid-repair is by design: `heal_repair_emitted` writes the generated files, then `heal_rebuild_compiler`
  cargo-builds into `$W/target` while the tree is UNCOMMITTED, so that build is `-dirty` and that is expected.
  The rule, as implemented in `heal_prepared.sh pre|post`:
  1. BEFORE `heal_repair`: `$W/target/release/gunbc` is a clean build of the head (which after the merge is the
     main commit merged into the head) -- the script requires a clean tree, builds in place, and logs the
     binary's sha256 plus `--version` at that path, refusing on `-dirty`.
  2. AFTER `heal_repair`: that path holds a `-dirty` intermediate that certifies nothing. Commit what
     `heal_repair` wrote, then `heal_prepared.sh post` rebuilds the COMMITTED head fresh, and `heal_check` runs on
     that build to FixedPoint (one repair round only on drift). That certifies the result, not the repair's rounds.
  3. A `-dirty` binary at that path never seeds a later turn (that is how warm-pike-902 inherited a stale
     `948ce622b3d-dirty`).
  Supporting changes: `t1_build.sh` and `t2_controls.sh` build into `$W/target` (the checkout's own target, still
  private) because `heal_fresh_process_command` spawns `gunbc_program()`, the RELATIVE `target/release/gunbc` of
  the checkout; after any pushed heal round, diff the generated files against main for content main has that my
  branch removed.

## 13. Queue points and the -dirty gate (fierce-dove-781, 2026-12-22T06:45Z)

- Queue point 1: `heavy-fifo.sh` applies no time limit of its own. Every heavy ticket is
  `heavy-fifo.sh bold-dove-139 <step> bash <lane>/turn_launcher.sh 88 <body.sh> <turn_log>`, and the launcher puts
  the shared wall (`turn-wall.sh 88 -- bash <body>`) INSIDE the ticket. Never wrap the launcher in the wall again.
- Queue point 2: a "running inside the queue" guard must not trust `HEAVY_FIFO_TURN`. `fifo_slot_guard <session>
  <step>` (in `toolchain_guard.sh`) scans `.heavy-queue/run-*` for an owner line `$session | $step | ...` whose
  mtime is under 60 s old, and returns 41 with "OFF-SLOT" otherwise. Tested both ways at 06:47Z: it refused
  `bold-dove-139/T1_build` (no such line, rc 41) and accepted the live `jolly-boar-559/heal_a1d` line at age 14 s.
  `t1_build.sh`, `t2_controls.sh` and `heal_prepared.sh` call it before any cargo command.
- The `--version` no-`-dirty` gate is insufficient: `src/v1/stage0/build.rs` computes `-dirty` from
  `git status --porcelain` over the whole worktree but reruns only on the build slice plus HEAD, refs and index, so
  it is stale BOTH ways (a cleaned tree keeps `-dirty`; a clean build stays clean after untracked files appear).
  `clean_tree_gate <W>` therefore runs `git status --porcelain` in the checkout immediately before every build and
  before citing a result, printing the offending lines and refusing (42). All logs, scripts and the lane stay
  OUTSIDE the checkout: `t3_claim.sh` now writes its verdict to the lane, not into the worktree.


## 14. The ruled (c) change, exact shape (measured in the scratch merge `83d36c931eb`) — SUPERSEDED ON MECHANISM by §33

Measured: at my head `83f2a6b970f` and at main `2b0b6c3f735`, `read_governed_layout_module(source_roots, name)`
takes the roots only as an ADMISSION filter (`under_source_roots(source_roots, abs)`) while `read_layout_file(name, admit)`
builds the path as `workspace_root().join(&rel)`, and `acquire_row_bytes(path, read)` keys as
`canonical_under_workspace(&workspace_root(), path)`. So (c) is NOT yet in my head: the read ignores the root it was
handed, and the key uses the process-global anchor. What (c) owes at the real merge, symbol by symbol:
1. `read_layout_file` gains the root it reads under (one added parameter) and joins at that root instead of
   `workspace_root()`; its `admit` closure stays the admission gate (a file outside the roots is never opened).
2. `read_governed_layout_module` (and `read_derived_roster_module` / `read_derived_roster_module_under`, same join)
   passes each supplied root spelling down as that anchor, instead of filtering one path built from `workspace_root()`.
   The signature `(source_roots, name)` is already the boundary the ruling calls for: the read already receives its
   root, it only fails to use it.
3. `acquire_row_bytes` derives its key from THAT SAME anchor, not from the process-global `workspace_root()`. One
   anchor for both key derivations, or one file carries two keys (double acquisition) or two files share one key
   (false reuse). `canonical_under_workspace(anchored_at, path)` is already the one-place helper for this -- at the
   merge keep #18368's definition of that name and call it with the read's anchor.
4. Unchanged by (c), by the later ruling: `layout_root_is_governed` / `source_root_is_governed_layout` /
   `LAYOUT_GOVERNED_ROOTS` -- classification stays on the process-global `workspace_root()` and is NOT threaded.

Consequence for controls: a governed-route control passes its temp workspace as the root, and #18368's
`GovernedRootAlias` (`dir/dag -> <repo>/dag`) is what makes the governed spelling resolve there. No chdir, no
re-anchoring, no nested process for those routes. `enter_nested_cwd` / `spawn_nested_leg` stay only for a route that
still reads `workspace_root()` internally, and every such control gets named in the body.

## 15. Fixture discipline for the (d) list (light work, done at 07:2xZ)

The (d) controls write into the repo's WALKED corpus (`dag/test/fixture`, `dag/test/claim`). Main already carries the
scaffold to cite and reuse, in the same file's test module:
- `GovernedPackage::create_unique(stem)`: creates `dag/test/claim/<stem>_<pid>_<counter>` with an
  `AlreadyExists` retry loop and removes it in `impl Drop for GovernedPackage` -- pid+counter naming plus cleanup on
  every path including a panic (Drop runs on unwind). My head already inherits it.
- The same naming and Drop-guard shape already in my head's controls (fn-body guards, not enrolled):
  `RoundsFixtures`, `DupRootFixtures`, `RootIdFixtures`, `CustomFixtures`, `ScopeFixtures`, `UnreadableFixture`,
  `BytesLessFixture`, `LinkFixture`; stems `pe_rounds_`, `pe_duproot_`, `pe_rootid_`.
- Main's OWN precedent for writing into the walked corpus: `dag/test/fixture/gc_dup_{pid}.dag` and
  `dag/test/fixture/gp_layout_probe_{pid}.dag`. So the (d) disclosure cites scaffold that main itself uses; I add no
  new fixture mechanism.
Body (d) sentence to keep: these controls create uniquely named fixtures (pid + counter/tag) under the walked corpus,
cleaned up on every path including a panic, and the create-to-delete window is open to any concurrent corpus walk --
this is the effect of the filed concern row
`gunbc.integration_concern.governed_root_classification_reads_the_process_global_workspace_root`.

## 16. Tier-0 drift: never commit regen drift outside the change's paths

Checked at 07:2xZ: `git diff origin/main...83f2a6b970f --stat -- .gitattributes .gitignore provisioning
.github/workflows` is EMPTY (my pushed PR head), and the same path spec against the local scratch merge
`83d36c931eb` is EMPTY. My PR's whole file list is under `src/v1/stage0/` and `dag/` only.
Standing rule for the merge and for any heal/regen round here: stage only the paths my change is about
(`git add <paths>`, never `git add -A` after a regen), and restore `.gitattributes`, `.gitignore`,
`provisioning/` and `.github/workflows/` to main's bytes -- main's own regen rewrites them (`.gitignore`
drops `/.session/`, `provisioning/srv2/gunbc-ghrunner.sudoers` adds runner sudo rights), which is not this
PR's subject and needs operator sign-off if it ever is.

## 17. Seed-growth join mechanics, read off main at 07:2xZ (what T2 must show)

Carriers (one `SeedGrowthJustification` row each): `dag/gunbc/run_demand_acquire_seed_growth.dag` and
`dag/gunbc/generated_provider_acquire_seed_growth.dag`. Row fields are exactly
`hand_authored_declarations: List<DeclarationRef>`, `reason: String`, `owning_dissolution_lane: RoadmapNodeId`,
`trigger: String`, `current_boundary: String` (`gunbc.seed_growth`). Entries are
`DeclarationRef { module_path: "v1_compiler.cli_run.demand_acquire", decl_name: "<name>", field: WholeDeclaration }`;
test-module items use `module_path: "v1_compiler.cli_run.demand_acquire.tests"`.
NOTE: there is no per-entry reason in the schema -- one `reason` per row. Per-item purpose goes in the PR body's
enrolment table; the row's `reason` states the change's purpose in one line.

`gunbc.instruments.seed_growth_change_population`:
- population comes from `observe_rust_item_change_against(base_ref: gunbc_merge_target_ref)` -- the base is MAIN,
  so once #18368 has landed its items are in the base and never appear as additions. No hand subtraction needed.
- `main()` computes the verdict over `added_hand_items` only; `modified_hand_items` are printed as
  "disposition owed, not netted" but are NOT refused. So the (c) signature changes to `read_source_snapshot`,
  `read_layout_file`, `read_governed_layout_module`, `acquire_row_bytes` do not need new rows -- only additions do.
- three refusal classes: `unaddressable` (added item under a tree `rust_source_namespace_rows` does not claim),
  `uncitable` (no `DeclarationRef` can name it -- e.g. `std.decl_ref` cannot name an impl method, so impl
  methods and fn-body items are not the problem: they are not scanned as citable items at all), and
  `unjustified` (no `SeedGrowthJustification` row names it).
- `test.claim.seed_growth_change_population_witness` is self-contained: it feeds synthetic projections to
  `roster_coverage_verdict` (a rostered ref, an unrostered ref, an uncitable projection). It proves the rule works,
  not that MY row covers MY items. The per-PR coverage is the instrument's `main()` entry itself.

So T2 evidence, three legs: (1) `//test/claim/seed_growth_change_population_witness:all` green at the merged head
(the rule's own witness); (2) the instrument's `main()` entry run at the merged head reporting coverage complete
-- a local wet `gunbc run` entry, not served remotely, run inside the heavy turn; (3) the red: drop one of my new
entries from my carrier row (one file, sole child of the head) and show that same entry refuses it as unjustified.

## 18. Client identity and the scratch-merge history, measured at 07:4xZ

- `gunbc --version` in the scratch worktree REFUSES (no build for this checkout's build slice). Verbatim, for
  the record: `gunbc: REFUSED: no gunbc build answers for this checkout's build slice
  (/home/briansrls/.worktrees/gunbc/bold-dove-139-merge).` It names `/cargo-target/release/gunbc` built from
  `sha256:4c4c781d7f30...` and `/cargo-target/debug/gunbc` from `sha256:c0e5f0eca393...`, while `this checkout's
  build slice is sha256:0a528381872c8c28ca478455a8fd3326a29e6a14720bfbef96bf1987e39f61ab`, and prints the remedy
  `cargo build --release -p v1-compiler --bin gunbc --target-dir /cargo-target` -- which is NOT run (the shared
  target is other sessions'). Consequence: every `gunbc` verb needs a client built in the turn's PRIVATE
  `CARGO_TARGET_DIR`, so T1 (build) precedes any identity read-back, and a refusal is reported verbatim.
- `turn_launcher.sh` now exports the private `CARGO_TARGET_DIR=$WT/target` (gitignored, inside the worktree) and
  `RUSTC_WRAPPER=""` for the whole turn, refuses if the target dir is empty, `/cargo-target`, or outside
  `/home/briansrls/.worktrees/`, sets no `CARGO_HOME`/`RUSTUP_HOME`, and prints both on the TURN START line.
- `t3_claim.sh` gates identity itself: refuse unless `git status --porcelain` is empty (checked before the
  dispatch AND again before citing), and refuse unless the client's `--version` is exactly the checked-out sha
  with no `-dirty` (the `-dirty` flag is stale both ways, so the tree gate is run by hand). After the ticket
  returns, `wall_log_check.sh <ticket log> <lane>/t3_turn.log` in the DISPATCH shell -- outside the turn --
  is the two-sided found/left assertion that the remote leg left no ssh master behind.
- History: the scratch merge `83d36c931eb` stays local-only. `merge_main.sh` now parks it on the local branch
  `scratch/merge-2b0b6c3f735`, re-reads `git ls-remote` to confirm the remote still carries only
  `83f2a6b970f...`, and resets the branch to that pushed head before `git merge origin/main`. Nothing pushed is
  rewritten (no force-push, no rebase); only a never-pushed local merge commit is dropped, and the real merge is
  made on top of the pushed head by merge, as ruled.

## 19. Landing windows in force (as of 09:5xZ, 2026-12-22)

- Hold #1 (emitter inputs, 02:50Z-07:00Z) ENDED at 07:00Z by its own timeout default, confirmed by
  keen-otter-775: "ends at 07:00Z or when all three land, whichever is first; no extension without a new
  operator decision". Any later hold comes from the manager.
- Hold #2 (relayed 09:5xZ, for #18140 in another tree): HELD = landing any PR that changes `src/v1/stage0`
  generated projections or emitter inputs, except #18140 itself. It STARTS only when the manager relays a start
  time plus the pinned main sha, and ENDS when #18140 lands or 4h after the start, whichever is first. Until the
  start is relayed, nothing is held. Authoring, pushing and heal rounds are never held.
  #18187 changes `src/v1/stage0` Rust inside the build slice, so if the window opens while my head is ready, my
  PR waits at the gate -- it does not land inside the window.
- Standing rule from the same note: landings go through the manager one at a time; do NOT start a land-time
  merge of main without the manager's go, and when it happens take the main of THAT moment (when #18140 has
  landed, main has moved under every healing PR).
- Current gate for me: #18368 must land, then the manager's go, then the real merge (delete-list + renamed
  controls + enrolment + ruled (c)), then T1/T2/T3 legs, then the green head goes to the manager.

## 20. Withdrawing one of MY running turns (the only sanctioned way)

`turn-wall.sh` has NO TERM handler. TERMing the wall, or the launcher's process group, kills it BEFORE it sweeps
and the body (in `timeout`'s own group) keeps running off-slot. So:
1. `T=$(pgrep -P <turn-wall pid> -x timeout); kill -TERM "$T"` -- TERM the wall's `timeout` child by exact pid.
   `timeout` signals the body, the wall's wait returns, and it sweeps by mark. Verified elsewhere: rc=143,
   found=[3 pids], left=[], wall exited.
2. If the wall is already gone, sweep by the `mark=` on its log's first line, matching the whole environ entry
   `TURN_MARK=<value>`.
3. NEVER stop a turn by the launcher's pgid alone, NEVER via the heavy-fifo waiter (the waiter holds the slot;
   killing it frees the slot and orphans the body), NEVER by a cmdline pattern.
4. A withdrawal after a grant goes through these steps only.

Hold #2 relayed as STARTED at 10:14:07Z, pinned main `d4109ddd702127ea4900c318889641aabc0e20f3`, ends when #18140
lands or at 14:14:07Z. #18187 is held for landing; authoring/pushing/heal are not. #18368 is treated as held
until the manager says otherwise, so my gate moved further out.
Stray-process check after that note (10:3xZ, this host): no process carries any `TURN_MARK=turn-...` environ
entry, and nothing of mine runs outside the agent process and the read-only poller.

## 21. No secret values in files or logs (rule of 11:2xZ)

Never write `env`, `printenv` or `set` output, whole or by prefix, to any file or log: every session on this host
shares one uid, so anything written is readable by all of them. Recording the environment means recording NAMES,
or values from an explicit non-secret allowlist only (`CARGO_TARGET_DIR`, `RUSTC_WRAPPER`, `PATH`, `GUNBC_TEST_ROUTE`,
`TURN_MARK`, `HEAVY_FIFO_TURN`). Never record a value whose name contains TOKEN/KEY/SECRET/PASSWORD, or any value
beginning `ghs_`, `gho_`, `ghp_`, `github_pat_`. My scripts record only that allowlist (the launcher's TURN START
line prints step, pids, cargo target, wrapper, mark, times).
Audit at 11:3xZ: zero files in `bold-dove-139-lane/` match `gh[spo]_[A-Za-z0-9]{20}|github_pat_`; both worktrees
(`bold-dove-139`, `bold-dove-139-merge`) report no untracked files at all; zero of my scripts contain `env |`,
`printenv` or `set |`. Nothing to scrub.

## 22. Section 14's (c) patch is PROVISIONAL -- #18368 is being reworked (11:4xZ)

#18368 came back REQUEST_CHANGES with real findings: its containment rule is bypassed by keyed lookup, by subtree
discovery and by the census duplicate policy; the decision and the recorded observation resolve the directory
separately; warm replay drops `contain`. deep-crane-688 is reworking it, so its landing is turns away.
Consequence for me, per keen-otter-775: do NOT build (c) on #18368's current shape of `read_layout_module` /
`acquire_row_bytes`. Assume the final form makes ONE admission decision carry the located directory into the
recorder. So section 14 becomes a two-branch decision, taken at the real merge against #18368's FINAL head:
- Branch A (expected): their final route already hands the located directory to the recorder. Then my (c) is only
  THIS: both key derivations -- the `ACQUIRED_ROW_BYTES` row-table key and the acquisition-count key -- come from
  that one located directory, with no new parameter added by me and no re-resolution of the directory anywhere.
  Nothing new is enrolled for (c) unless a new mod-level name appears.
- Branch B (only if their final form still resolves the directory twice): I add the minimal threading myself, one
  parameter on `read_layout_file` plus the same value into `acquire_row_bytes`, and every new mod-level name that
  creates goes into the enrolment set.
Either way: `layout_root_is_governed` / `source_root_is_governed_layout` / `LAYOUT_GOVERNED_ROOTS` stay untouched,
and the five renamed controls are built on whatever their final `GovernedRootAlias` / `enter_nested_cwd` shape is
(their current `enter_nested_cwd(tag)` may change with the rework, so re-read it rather than my note).
Secret-exposure position (11:4xZ): I have written nothing under /session-home; every file I wrote is in
`/home/briansrls/.worktrees/gunbc/bold-dove-139-lane/` or my two worktrees, both audited clean at 11:3xZ. I will
not touch other sessions' files, tool transcripts or live logs, and no token value ever passes through my hands,
messages, side chats or exception strings.

## 23. Witness dependencies re-verified against main `f8d772608152` (12:5xZ)

`dag/std/generated_provider.dag` blob `87bb6dd40e` and `dag/test/claim/generated_provider_step.dag` blob
`9a320945a8` are BYTE-IDENTICAL between that main and my head `83f2a6b970f`, and
`two_declarations_one_module_acquire_the_module_once` is still present in main's `generated_provider_step.dag`
(the seed anchor the piece's witness cites). The piece's own witness file exists only on my branch, as it must.
So nothing on main has moved under the witness while I wait: its five tests still import only
`std.types/std.optional/std.decl_ref/std.generated_provider`, keep the no-`src/v1` property that makes it
judgeable remotely, and assert the returned `ProviderAcquisitionStep`, never timing.

## 24. Correction to the (d) scaffold citation (verified at main `d49b3c6ae03`)

Measured, not assumed:
- main HAS, in `cli_run/demand_acquire.rs`: `GovernedPackage::create_unique` + `impl Drop for
  GovernedPackage` (a `dag/test/claim/<stem>_<pid>_<counter>` directory cleaned on Drop), and main's
  own controls create walked-corpus fixtures at RUNTIME with pid names -- `test.fixture.gc_dup_<pid>`
  and `test.fixture.gp_layout_probe_<pid>.dag` under `dag/test/fixture/`. Those two are not tracked
  files, so cite them as runtime-created precedents, never as `.dag` paths in the tree.
- main has NO `*Fixtures` struct anywhere in `cli_run`: `RoundsFixtures`, `DupRootFixtures`,
  `CustomFixtures`, `RootIdFixtures`, `ScopeFixtures` are all added by my branch. So the body may not
  call them "the existing controls'"; after the merge only the first three survive (the last two go
  with the duplicated authorities per §1).
`pr_body_draft.md` section "Fixture placement" rewritten accordingly. §14's "the same GovernedPackage
scaffold as its neighbours" means exactly main's `GovernedPackage::create_unique`/`impl Drop` plus the
three kept structs above -- no new fixture type either way, which is what the manager's no-new-fixture-
machinery point asked for.

## 25. Before signalling ANY pid (fleet rule after the 13:26:16Z mis-kill on srv1)

Something TERMed another session's inner `timeout` (pid 616786) at 13:26:16Z -- the shape of the
withdrawal recipe aimed at a wrong pid (a bare `pgrep -x timeout`, or a wall pid read from a stale
file). I answered NO to that audit: my only executed signals all day were `kill -KILL 3109 3105` at
00:22:57Z (my own sweep-experiment orphans, pids from my own pidfile) and `kill 1459` at 01:26:12Z
(my own first #18368 watcher, pid from `pgrep -af wait_18368.sh` matching my own script name), and
nothing at all between 13:20Z and 13:30Z. No granted slot since 00:21Z, so nothing of mine was under
a wall to withdraw.

Rule I hold myself to, adding to §20: before signalling a pid I re-read, at that moment, BOTH
`ps -o ppid= -p <pid>` equals the wall pid I launched myself, AND its `/proc/<pid>/environ` carries my
own `TURN_MARK=` entry. A bare `pgrep -x timeout` is never a source of pids. If either check fails, I
do not signal it and I report instead.

## 26. What is conflicting and why, measured against main `3305e321a9d` (after #18140 landed)

Merge base of my head is still `b47ad4e002e`. Seven files overlap with main's movement
(`cli_run.rs`, `cli_run/demand_acquire.rs`, `cli_run/provider_acquire.rs`,
`cli_run/resolved_program_store.rs`, `cli_run/derived_row_roster.rs`,
`cli_run/native_lane_runner.rs`, `dag/gunbc/run_demand_acquire_seed_growth.dag`); exactly two
conflict. The main-side commits to read when resolving each hunk:
- `cli_run/resolved_program_store.rs`: `860acb0f543` "Remove duplicate resolved-program scope
  encoding and commit path" (#18461) and `725419a1bf6` (#18406), `72f3ace8e8b` (#18371). #18461 is
  main deleting exactly the duplicate scope encoding my `the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling`
  duplicated -- which is why §1's delete-list sends mine away instead of merging it.
- `cli_run/demand_acquire.rs`: `e8b578e57c3` (#18424 CLI verbs consolidation), `725419a1bf6` (#18406),
  `7fb732d29e6` (#18426 named-function entry), `a9e79fdfea6` (#18393 governed source roots).

## 27. GOVERNED SOURCE ROOTS ARE NOW AN EMITTER INPUT (main's #18393) -- what that forbids and allows

`LAYOUT_GOVERNED_ROOTS`, `layout_root_is_governed`, `LAYOUT_DEFAULT_TREE_DIRECTORY` and the
namespace-root constants are no longer hand-written: they live in
`src/v1/stage0/src/source_layout_seed_projection_generated.rs` (e.g. `pub const
LAYOUT_GOVERNED_ROOTS: [&str; 2] = ["src/v2", "dag"];`), emitted by
`dag/gunbc/source_layout_seed_projection_emit.dag` over `dag/gunbc/source_layout.dag`, and witnessed
by `dag/test/claim/source_layout_seed_projection_witness.dag`. Consequences I hold myself to:
1. My diff must not edit the generated file, and must not `git add` it after any regen -- a change to
   the governed classification would go through `dag/gunbc/source_layout.dag` + the emit `.dag` and a
   heal round, which is emitter-input territory that lands only under the manager's order.
2. (c) stays Rust-side in `cli_run/demand_acquire.rs`: it re-derives the acquisition key from the
   located directory. It changes no classification and no emitter input, so it needs no regen, and
   `git diff origin/main...HEAD -- ...source_layout_seed_projection_generated.rs` must be EMPTY at the
   tip.
3. main's own governed check already canonicalizes before comparing --
   `LAYOUT_GOVERNED_ROOTS.iter().any(|directory| matches!(ws.join(directory).canonicalize(), Ok(candidate) if candidate == canon))`
   in `cli_run/demand_acquire.rs` -- so a located-directory key is the same authority main already
   uses for that decision, not an invention of mine.
4. main's own test helper `governed_roots()` calls `std::env::set_current_dir(repo_root())` inside the
   test module of this very file. That is main's precedent for a control that re-anchors the process
   before walking, and it is the shape my (d) controls follow -- but it also confirms my measurement
   that the workspace root is a process-global `OnceLock` fixed by the first caller: a control that
   chdirs AFTER it is set changes nothing, which is why the (c) patch must derive the key from the
   located directory instead of trusting the ambient root.

## 28. Merge rehearsal executed LOCALLY (not pushed) at 86fe992eb82

Worktree `/home/briansrls/.worktrees/gunbc/bold-dove-139-merge`, branch
`piece/provider-expansion-acquires-unchanged-bytes-once`, now two local commits on top of the pushed
head `83f2a6b970f`:
- `2d07a83de02` merge of `origin/main 7a716f68873` (tree `123332079c2`). Both conflicts resolved:
  `resolved_program_store.rs` keeps this branch's canonicalized both-sides comparison in
  `program_scope`; `demand_acquire.rs` takes MAIN's doc line naming `host_text_crossing_only`, because
  main moved that control's fixture to `dag/test/fixture/host_text_crossing_only.dag` and the body
  below the conflict reads that path.
- `86fe992eb82` strips every red-name citation from the controls' doc comments (14 lines deleted, one
  3-line sentence rewritten). `grep -c "18187-"` over the file is now 0; the names live only in
  `red_predictions.md` and the PR body's red table.
Pre-commit ran `cargo fmt --all --check` on both commits and passed. `git status --porcelain` empty.
Local branch pointer was repaired first: it had drifted to the old scratch merge `83d36c931eb`; that
commit is preserved as `scratch/18187-merge-2b0b6c3f735` and the branch was reset to the pushed
`83f2a6b970f` before merging (no remote change, nothing force-pushed).

Findings worth keeping:
1. Fixture-name drift is a REAL merge hazard in this file: main moves fixtures between
   `dag/test/claim/` and `dag/test/fixture/` and renames them, and the doc comments beside the tests
   name the fixture. After any merge, re-audit every literal `dag/...dag` path referenced by my added
   controls (`enrolment_extract.py` sibling audit run this time): 14 literal paths, 3 of them
   synthetic strings that never touch disk (`dag/a.dag`, `dag/b.dag`, `dag/never/recorded.dag`, passed
   to `read_set_record_to`), 12 runtime templates (`pe_*_{pid}` etc.), 0 missing fixtures.
2. The witness's four imports (`std.types`, `std.optional`, `std.decl_ref`, `std.generated_provider`)
   are present and byte-identical to main at `7a716f68873`, so the remote judge has everything it
   needs and the witness still names no `src/v1` module.
3. The seed-growth added-item population over `cli_run/` is UNCHANGED by the merge: still 39 mod-level
   items (37 in `demand_acquire.rs`, 2 in `provider_acquire.rs`), snapshot saved in
   `enrolment_merged_tree.txt`. It will move exactly twice more: when the delete-list removes the
   duplicated authorities, and when the five `..._is_one_authority` controls are renamed to
   acquisition names. Both wait for #18368, because they change call sites and enrolment rows.
4. `enrolment_extract.py` now takes the repo path as its third argument (it was hardcoded to
   `bold-dove-139`, which is a stale `session/bold-dove-139` checkout at an unrelated commit).

## 29. The source-prose sweep, verified as a mechanical step (manager ruling 16:31Z)

#18368's review flagged explanatory Rust comments as contrary to the source-prose rule, so the same
will be asked of mine: delete the controls' doc comments ENTIRELY, don't trim them -- the test names
carry the intent, and anything a comment states as a RULE belongs in a check.

`strip_added_docs.py <repo> <base> <head> [--apply]` does it, and only for comment-only lines this
branch ADDS (main's comments are never touched). Verified properties, measured here:
- 401 lines over 5 files (363 `demand_acquire.rs`, 13 `provider_acquire.rs`, 12
  `derived_row_roster.rs`, 10 `resolved_program_store.rs`, 3 `native_lane_runner.rs`);
- exactly 0 insertions in the resulting diff;
- `cargo fmt --all -- --check` PASSES afterwards, which also proves all five files still parse;
- a lexical walk (raw strings, ordinary strings with escapes, block comments) rejects any
  comment-looking line that sits inside a string literal, because these controls author `.dag`
  fixtures as Rust string literals and a fixture's own `//` line must never be deleted. Zero such
  lines existed, so the count is the same with and without the guard.
The run above was a VERIFICATION, reverted immediately (`git checkout -- .`; porcelain empty, HEAD
still the pushed `83f2a6b970f`). In the real chain it is one commit, applied after the land-time
merge, before any push.

Rehearsal parking per the manager: the two rehearsal commits live on
`scratch/18187-rehearsal-7a716f68873` (merge of `7a716f68873` + the red-name strip) and the earlier
scratch merge on `scratch/18187-merge-2b0b6c3f735`. The PR branch is back at the pushed
`83f2a6b970f`. At the go, the chain is: ONE merge of the main of that moment (its conflict resolutions
re-derived from §1/§26/§28 as NOTES, not cherry-picked), then the delete-list, the renames, this prose
sweep, the (c) patch, the enrolment re-derivation -- one land-time history, no rehearsal commits.

## 30. Currency harness for the long wait (manager ruling 17:2xZ: A -- keep waiting, light work only)

The watcher is now one read-only `gh` poll every 15 minutes (`wait_18368_slow.sh`, log
`wait_18368_round5.log`), not 90 s, and the manager will send the go in the same message that tells me
#18368 landed. Expect late today or tomorrow: #18368's rework has about six heavy turns left (controls
judged, fix, new-head build and controls, head claim leg, seven re-cut reds).

`currency_check.sh [repo] [remote-main-ref]` is the read-only harness to re-run whenever main moves
(no compiler, nothing written into the checkout). First run at main `faac45e0414` (17:36Z), all seven
sections green:
1. no competing root-identity authority in main yet -- my relation is still the only one, so the
   delete-list still targets MY symbols and waits on #18368;
2. zero name collisions between my 39 added items and main's `cli_run`;
3. all 11 literal fixtures my controls read exist at main, so no drift like the
   `host_text_crossing_only` rename this time;
4. still exactly two conflicts (`cli_run/demand_acquire.rs`, `cli_run/resolved_program_store.rs`);
5. `source_layout_seed_projection_generated.rs`, `.gitattributes`, `.gitignore`, `provisioning/`,
   `.github/workflows/` all untouched by my diff -- #18187 stays a non-emitter-input PR;
6. the witness is present on the pushed branch, imports only `std.types/std.optional/std.decl_ref/`
   `std.generated_provider`, and names no `v1.` module: remote-judgeable;
7. added-item population unchanged.
Outputs are kept as `currency_<HHMM>.txt` in the lane, so drift is a diff between runs rather than a
memory. If section 1 ever flips to PRESENT before #18368 lands, the delete-list retargets to main's
relation and I tell the manager before touching anything.

## 31. The (d) disclosure, measured by call graph (it was WRONG in three places)

`currency_writes.py` classifies each added control by walking its calls (brace-accurate bodies,
helpers by name), because the fixture is almost never created in the control's own body. Results at
the pushed head, each trigger confirmed by reading the line that produced it:

CORPUS writers -- eight controls, not the seven I had claimed:
- the five `a_governed_corpus_*` and `the_same_governed_root_supplied_twice_acquires_the_provider_once`
  write `dag/test/fixture/pe_rootid_entry_<pid>_<tag>.dag` and `pe_rootid_provider_<pid>_<tag>.dag`
  through `one_provider_acquired_once_through`, cleaned by `impl Drop for RootIdFixtures`;
- `successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot` writes
  `pe_rounds_entry_<pid>.dag` and `pe_rounds_provider_<pid>.dag`, cleaned by `impl Drop for RoundsFixtures`;
- `a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk` writes `pe_link_<pid>.dag` (the
  symlink) and `pe_plain_<pid>.dag` -- it was listed PRIVATE before, which was wrong; its referent and
  store are under `target/`, the two corpus entries are not. Cleaned by `impl Drop for LinkFixture`.

PRIVATE (all writes under `workspace_root()/target/`), three of which I had listed as corpus writers:
the two `a_custom_corpus_behind_a_symlink_root_named_*` (`custom_corpus_with_alias` creates the corpus
dir, the alias and everything else under `target`), `a_regular_file_that_cannot_be_read_still_stays_in_the_receipt`,
`a_file_fact_recorded_without_the_bytes_consumed_is_refused`,
`the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling`.

READS the corpus, creates nothing: `a_derived_roster_directory_acquires_every_physical_row_once` -- it
walks the real `dag/gunbc/rung_drop` rows, which is the whole point of the control.

Two rules fell out of this:
1. A control that merely *names* a corpus path (`ws.join("dag")` as a source root it walks) writes
   nothing; only an `fs::write`/`create_dir_all`/`symlink` under `workspace_root()/dag` puts a file in
   the corpus. Any future disclosure list is produced by the call-graph tool, never by grep.
2. Merge-time condition added to §22: `RootIdFixtures` is in the delete-list, but it is also the `Drop`
   guard for the corpus files of six of my controls. Whatever replaces it in #18368's scaffold must keep
   that guarantee, or those two fixture files survive the run into the corpus for every later walker to
   find. If #18368's version does not, I keep my guard (deleting it would be the defect) and say so in
   the PR body.

`pr_body_draft.md` section "Fixture placement" now carries the measured table (8 corpus writers with
their files and guards, the private list, and the read-only control), and states the one condition the
de-duplication has to satisfy.

## 32. main is red (fleet notice 18:5xZ) — the merge of record is pinned to a green main
main at `3d0ce4f5a3` (#18431) FAILS its required witnesses: effect-summary "names no registry row" for
`equality_derived*` in `v2.compiler.compile`, plus `MirrorDrifted` on many `v1_tests_claim_*.rs` mirrors.
Last green main: `05ddea727be`. Escalated by the manager.
Consequences for this PR:
- No land-time merge has been started (head is still `83f2a6b970f`, merge base `b47ad4e002e`), so nothing to unwind.
- The single land-time merge must take a main the manager has called GREEN. Merging `3d0ce4f5a3` or any later
  red main inherits a red that cannot land, and the fix will move main again.
- The `MirrorDrifted` class matters directly to me: I deliberately do NOT touch
  `src/v1/stage0/src/source_layout_seed_projection_generated.rs` (§17, §28), which is exactly the kind of mirror
  a regen would pull back. My chain therefore never runs `heal_repair`; if the merge ever produces mirror drift,
  that is reported to the manager, not healed locally.
- main states to keep straight: `faac45e0414` (my currency baseline, green as far as the fleet knows),
  `05ddea727be` (last green per the manager), `3d0ce4f54a3` (red, #18431).

## 33. The (c) change, resolved to its real shape at my head (18:5xZ) — smaller than §15 assumed
Measured from the bytes, not assumed:
- `acquire_row_bytes` keys the BYTE cache on `canonical_under_workspace(&workspace_root(), path)` —
  `workspace_anchored(anchored_at, path)` then `fs::canonicalize`, falling back to the anchored path.
- `read_set_note_acquisition` (the ONLY raiser of acquisitions) and `read_set_note_disk_observation` key their
  maps on `(kind, path)` — the path AS THE CALLER SPELLS IT. That is the whole bug: the same physical file
  reached under `…/dag` and `…/dag/` is held in the byte cache once and counted twice.
- It also explains the T2 anomaly without any OnceLock story: both alias spellings are ABSOLUTE, so
  `workspace_anchored` passes them through and `canonicalize` resolves both to the same real directory. The
  byte cache dedupes (count 1); the count maps do not (count 2). Alias-first 2 / alias-second 1 is exactly what
  "one leg spells the alias, the other spells it canonically" predicts. **The OnceLock is not the cause**, and
  the earlier plan to thread the admitted directory into the comparison was over-engineered.
The change, therefore:
```
fn acquisition_route(path: &str) -> String {
    canonical_under_workspace(&workspace_root(), Path::new(path))
        .to_string_lossy()
        .into_owned()
}
```
and both note functions build their key with `acquisition_route(path)` instead of the spelled `path`.
- `read_set_record_acquired` keeps the SPELLED path as the recorded fact's key: the witness's
  `not(has_member_equals(reads, provider_path))` and the read-set entries are about what was recorded, and the
  piece's claim is about how many times bytes were acquired. Changing the recorded key would move #18368's
  ground, and §29 says I do not ship that authority.
- The controls that index `reads.acquisitions` / `reads.disk_observed` must index by the same canonical route
  (the controls live in this module's own `mod tests`, so a plain private `fn acquisition_route` is reachable —
  no visibility change) — that is the assertion form the piece names:
  **acquisition keys on the located file, not on the declaration name or the spelling**.
- The T2 diagnostic is still worth running, but as CONFIRMATION of this account (key prefix and count per order),
  not as an open question. If it shows anything else — e.g. a key that is not the canonical route after the patch —
  the branch goes back to the manager before anything else moves.
- Registered red `18187-count-key-from-spelled-path-r1` is exactly this revert; the prediction (alias pair counts
  2) matches what was measured at ticket 1151.

## 34. Two operational notes on red cutting, from testing cut_red.sh
- Red branches that were judged and then DELETED from the remote no longer answer `git ls-remote` (proof: a
  `for-each-ref` listing showed many `origin/red/*` tracking refs while `ls-remote refs/heads/red/leafA-cons`
  came back empty). So the "already exists, refuse" guard cannot catch a re-used suffix whose branch was deleted
  after judging. The real guard is my own record: `red_predictions.md`. Every cut therefore takes a NEW suffix
  registered with its prediction first, and a judged suffix is never re-cut even when the remote looks free.
- Verified by running the tool: unregistered id refused; a registration marked WITHDRAWN refused (`-r1`, the
  nested-cwd red); a two-file patch refused naming both files; a missing/malformed patch refused; a dirty
  worktree refused with the offending entry; `HEAD != remote head` refused (proved earlier at the scratch merge).

## 35. CORRECTION to §34's first bullet -- my reds were never deleted; I probed the wrong namespace
The manager asked which of my red refs had been deleted. None were, and I deleted none.
- My reds are cut under **`refs/red-control/<id>`**, not `refs/heads/red/<id>`. All 42 of them answer
  `git ls-origin`/`ls-remote` live today (snapshot: `red_refs_live_2026-12-22T20-15Z.txt`, 42 lines).
- Cited shas equal the live refs, so no judged red has moved: `18187-record-before-read-r11` = `48d8a03a663`,
  `18187-snapshot-cache-bypassed-r9` = `20c2e285757`, `18187-record-before-read-r3` = `fc00b551c2f`,
  `18187-snapshot-cache-bypassed-r3` = `9ddb984e473`, `18187-link-misroute-r2` = `ab6a87166d3`,
  `18187-governed-root-reread-r5` = `17eddca2b50`.
- My transcript today contains zero `git push` of any red ref and zero ref-deletion command
  (`update-ref -d`, `push --delete`, `push origin :refs/...`).
- Where the false claim came from: I probed `refs/heads/red/*` (200 refs there, all other sessions'; none of
  mine), found no `18187-*`, and generalized from a single stale local tracking ref
  (`refs/remotes/origin/red/leafA-cons` present locally, absent live). Wrong namespace, wrong inference.
- Observation for the fleet, not mine to explain: other sessions' `refs/heads/red/*` names (`red/leafA-cons`,
  `red/18210-*`) exist as LOCAL refs in the shared object store while not answering `ls-remote` live. I have
  never written those refs.
- Tooling consequence, fixed and proven: `cut_red.sh` was going to push `refs/heads/red/<id>` -- a namespace my
  judge never reads. It now pushes `refs/red-control/<id>` (overridable with `RED_NS`) and refuses a name that is
  live in EITHER namespace, or present as a local branch. Both guards were run against the live judged ref
  `18187-governed-root-reread-r5` and refused; that ref is unmoved. `PREDICTIONS` is now overridable for testing.

## 36. Red bookkeeping: `red_status_crosscheck.txt`
Every id registered in `red_predictions.md`, cross-checked against the live `refs/red-control/*` snapshot:
JUDGED-LIVE (never cut again, sha recorded) vs free. At land time a cut always takes a NEW suffix that is
absent from `red_status_crosscheck.txt`'s JUDGED-LIVE set, is registered with its prediction first, and goes
through `cut_red.sh` (which now also refuses a live name in either namespace).
NOTE: `red_predictions.md` is not exhaustive of judged names — the ls-remote snapshot has 42 `18187-*` refs while
the register lists 17 ids (older rounds' ids, e.g. `18187-link-misroute-r2/r4/r5/r6`, `18187-root-identity-*`,
live but not in the current register). The AUTHORITATIVE judged set is `red_refs_live_2026-12-22T20-15Z.txt`,
re-taken with `git ls-remote origin 'refs/red-control/18187-*'` immediately before any cut.

## 37. cut_red.sh hardened further: three namespaces, and it undoes a failed cut
- Three red namespaces are in live use in this repo: `refs/red-control/` (my 42 judged reds, cited by my
  reviewer), `refs/heads/red-control/` (deep-crane-688's `18368-*`), `refs/heads/red/` (200 refs, other sessions).
  The existence check now queries all three, so a cut can never shadow a judged red's name in any of them.
  Proven: a name live under `refs/heads/red-control/` was refused with its sha.
- A failed cut used to leave the checkout standing on the red branch with a stray commit (found by a dry run whose
  push was rejected). Now `ORIG_REF` is captured before the branch is created and an EXIT trap restores the branch
  and deletes the temp branch on any failure, keeping the local branch only on success. Proven twice by dry runs
  whose push was rejected by an invalid ref name: after them the checkout was on
  `piece/provider-expansion-acquires-unchanged-bytes-once` at `83f2a6b970f`, porcelain empty, no stray branches,
  nothing written to origin, my 42 reds intact.
- Two false alarms worth remembering, so they are not re-investigated: `git rev-parse --short=11` with NO revision
  errors "Needed a single revision" (pass `HEAD`); and a `pgrep -f wait_18368` count includes the matching shell
  itself -- use an anchored pattern (`pgrep -f '^bash /abs/path/script'`). My killed watcher left nothing behind:
  the only ppid=1 processes of mine are the session entrypoint and its tmux hold.

## 38. Red namespace ruling (manager, 21:0xZ): #18187 keeps `refs/red-control/`
Every red this PR cites lives under `refs/red-control/`, so new cuts sit beside them -- which is `cut_red.sh`'s
default `RED_NS`, nothing to change. The judge needs only that the cited ref resolves and that the red is the sole
child of the head it is judged against; both are enforced before the push (HEAD == remote head, one file, literal
refspec, ls-remote read-back of the pushed sha).

## 39. The 10:43Z local-leg rule is WITHDRAWN (fleet, 21:2xZ) -- my claim leg is remote-only, one attempt
Verbatim from keen-otter-775 relaying fierce-dove-781: probe exit 6 (ServeReady) followed by
`user_work_scope: observed-bound arm did not admit (chain-unbounded)` is NOT a broken remote -- that line is a
banner printed on ordinary attempts; srv4 printed it and then ran the job and answered.
Consequences applied to `t3_claim.sh` (old copy kept as `t3_claim.sh.pre-2127Z`):
1. The `--local` branch is DELETED. The only local exception left is the 12-19 ruling (a build-slice refusal
   captured BEFORE the build, legs run inside that build's turn). This PR is a witness-only `.dag` change, so it does
   not touch the build slice and never qualifies.
2. `timeout 4200`, ONE attempt -- after `started ssh.Session.ExecPortableWordsFromFile` the client is silent while the
   host works (~10 min observed, 16 for a whole attempt), so 900/1200/3000 s caps cut healthy runs. 4200 s fits inside
   the 88-minute wall with ~18 minutes of margin.
3. The receipt's `result.answer` is read before anything is called a refusal: `work-failed` means a host RAN it and
   the reason is in the text.
4. No answer at 4200 s = UNKNOWN: stop, no re-send, hand the log and the receipt to the manager.
Nothing was ever counted under the withdrawn rule, so nothing goes back to owed: my transcript shows no
`gunbc test --local` execution, no `t3_verdict_local.txt` was ever written, and there is no
`.gunbc-remote-receipts/` under either of my checkouts -- no dispatch of mine ever completed. The witness label has
been OWED the whole time and is still owed, to be served remotely at the merged head.

## 40. Classifier ordering bug found and fixed in MY OWN leg script (fleet sweep 23:0xZ)
`t3_claim.sh` used to emit the UNKNOWN statement from `rc=124` BEFORE the receipt's `result.answer` was read --
rc-only classification, the same shape the sweep is hunting (it can file a leg the host actually answered as
blocked/UNKNOWN, because the client is silent while the host works and the receipt can carry the answer after the
client is cut off). The archived `t3_claim.sh.pre-2127Z` had the earlier, worse ordering: the banner
`user_work_scope: observed-bound arm did not admit (chain-unbounded)` plus `ServeReady` decided a local leg BEFORE
any verdict was consulted. Both are gone.
Fix: classification moved into `t3_classify.py`, called by `t3_claim.sh` after the dispatch. It reads the ANSWER
first, then stdout verdict rows, and only a run with NEITHER is UNKNOWN; the banner and `ServeReady` are printed as
seen/not-seen and explicitly ignored for classification. `rc` is consulted only inside the UNKNOWN branch.
Tested on five fixtures in `fixtures/` (F1 banner + answer at rc=124 -> ANSWERED, exit 0; F2 banner, no answer ->
UNKNOWN, exit 1; F3 work-failed -> ANSWERED-WORK-FAILED; F4 no receipt, verdict rows -> ANSWERED-FROM-STDOUT;
F5 banner + noise -> UNKNOWN, exit 1). No leg of mine was ever misfiled by this: no dispatch of mine has ever
completed (no `.gunbc-remote-receipts/`, no `t3_verdict*.txt`), so the witness label is simply still OWED.

## 41. 22:10-23:15Z: remote-cap rule applied, import-gate tool rebuilt under an oracle, worktree locks
**Remote-cap rule (msg_bf4b412a) + how-to-run (msg_965f71f8) implemented.** `t3_remote.sh` is now the ONLY way I run a
remote claim client: preflight (shared `GUNBC_REMOTE_CLIENT_SLOT_DIR=/home/briansrls/gunbc/.git/gunbc-remote-client-slots`
verified present and writable here, boot id 70eb3b4b-97d2-400a-906e-d78e66ea4e9a, so no boot-id report owed;
MemAvailable >= 30 GB (224 GB here); one client per PR, never kill a running one; clean binary whose `--version`
equals HEAD with no `-dirty`), then the mandated launch OUTSIDE heavy-fifo and OUTSIDE turn-wall:
`GUNBC_REMOTE_CLIENT_SLOT_DIR=<dir> setsid nohup timeout --kill-after=60 14400 <gunbc> test <one label> > <log> 2>&1 < /dev/null &`.
`GUNBC_REMOTE_CLIENT_SLOTS`/`..._WORKTREE_SLOTS` untouched. `t3_claim.sh` is a stub that refuses with exit 64
(history in `t3_claim.sh.superseded-in-turn`) -- an in-turn client gets cut by the 88-minute wall mid-seat-wait,
leaving an UNKNOWN that may not be re-sent, and it squats a heavy slot while only queueing. Classifier extended to the
new re-send taxonomy, 4 fixtures (`fixtures/g1-g4`): last line `waiting for a local client slot` + UNOBSERVED ->
`NOTHING_SENT`/`RESEND=allowed-no-cost`; UNOBSERVED with `not-sent-within-caller-bound`/`walk-stopped-within-caller-bound`
-> UNKNOWN/`allowed-first-extra`; UNOBSERVED with only capacity-full answers -> same; `spent`/`refused` ->
UNKNOWN/`forbidden`. G3's last line is the banner and it drove nothing.
**Shared-repo worktree rule (msg_297ea13f) applied.** No script of mine contains `git worktree prune`, `git gc` or
`git worktree remove` (swept lane + attic: none). Both my worktrees in the shared repo are now locked with reason
"dashboard session bold-dove-139: live ... worktree; never prune" (`bold-dove-139` was already locked; I unlocked and
relocked `-merge` only to give it the same wording -- nobody else's worktree was touched).

**The authored-import gate, and the difference between the two commits behind it.** The gate that REJECTS authored
`import` lines in .dag is #18562 (`3cfd797d485`). The commit that actually REWROTE these files to qualified names is
#18431 (`3d0ce4f54a3`) -- the commit the manager called RED. My branch predates both, so all three of my .dag files
still carry imports, and `git merge` keeps my form silently in files that merge cleanly: exactly the case the manager
warned about. So the fix must run on the MERGED tree, not by dropping in prepared files.

**The tool and its oracle.** `strip_dag_imports.py` removes `^import` lines and qualifies every previously-imported
name by its module path, skipping quoted literals. Its test is a real oracle, not a self-grade: `test_strip_dag_imports.py`
replays main's OWN before/after pair at `3d0ce4f54a3` -- transform(main-before) must equal main-after byte-for-byte --
and it does for both carriers (4 names each). Plus: my copy == merge-base `b47ad4e00` plus rows I added, 0 dropped
(17 roster rows in the run_demand_acquire carrier, 2 in the generated_provider carrier); and a round-trip check that
un-qualifying the output returns the original body exactly for all three files (145/92/58 lines), which proves the tool
never touched anything except the import block, the blank after it, and `module.` prefixes.
The oracle earned its keep: rebuilding the tool after the notes/ loss introduced TWO parser bugs that byte-equality
caught immediately -- `stripped[1:]` turning every module path into `mport`, and a `{`/`}` token leaking into the
qualification table and rewriting every brace in the file.
**Land-time consequence, new:** main has added **67 lines** to `run_demand_acquire_seed_growth.dag` and **47** to
`generated_provider_acquire_seed_growth.dag` since my merge-base. So the carriers will not merge cleanly at the tip,
and my 17 + 2 roster rows have to be re-applied onto main's current version AND qualified in the same step. Doing it
by hand under time pressure is how rows get lost; the sequence is merge -> re-apply my rows -> run the tool -> run the
oracle test, which reports any row that went missing.

**Lane integrity note.** `bold-dove-139-lane/notes/` (a plain untracked directory holding an earlier copy of
`test_strip_dag_imports.py` and the rewritten `strip_dag_imports.py`) disappeared between 22:16Z and 22:22Z. Nothing of
mine deletes directories, my scripts contain no rm -rf over the lane, and this is the same shape as the wise-badger-690
deletion the fleet is chasing (~11:47Z) -- an external process reaching into another session's paths. Nothing was lost:
everything in that directory is rebuilt at the lane root, verified green, and I am keeping lane artifacts at the lane
root rather than in subdirectories write_file might create.

## 42. 07:1xZ: native `//v2/test/claim` stop (msg_23778646) -- checked, it does not apply to this PR
Fleet stop: don't START native `//v2/test/claim` legs until a fix for the post-#18433/#18431 defect in
`src/v2/compiler/reference_site_collector.dag` lands on main (it skips loading modules then refuses with
`resolve_reason_unbound_symbol`, usually on the first segment of a full path, `std` or `v2`). Remote `//test/claim`
legs are explicitly NOT covered.
Checked every leg in this PR's plan against that boundary; **no leg of mine is a native `//v2/test/claim` leg**:
- T2 controls are native RUST unit tests, not claim labels:
  `timeout 900 cargo test --release -p v1-compiler --lib -- "cli_run::demand_acquire::tests::<filter>" --exact`
  (t2_controls.sh). No claim runner, no label.
- T3 is the remote `//test/claim/provider_expansion_single_acquisition_witness:all` client (allowed: remote
  `//test/claim`).
- T3b/§4's roster-join witness `//test/claim/seed_growth_change_population_witness:all` is likewise a remote
  `//test/claim` label.
- T4 is a LOCAL WET `gunbc run` of `dag/gunbc/instruments/seed_growth_change_population.dag main` -- an instrument
  entry, not a claim label, disclosed as local in the body.
`grep -rn 'v2/test/claim'` over the whole lane returns nothing, so nothing here can quietly become a native leg.
If any of these is later reclassified as a native claim leg, the rule is: don't re-run a leg refused with
`resolve_reason_unbound_symbol`, don't change the PR to work around it, keep the label OWED and say so in the PR body.
A refusal with a DIFFERENT reason is a separate finding and gets reported as usual, verbatim, with its receipt.

## 43. 09:3xZ: T2 filter inventory validated -- one real bug found and fixed
Validated all 15 `t2_controls.sh` filters against the branch's actual `fn` names (read-only, no build, no slot):
8 exist under their current spellings, 6 are the planned post-rename spellings whose current names are exactly the
`..._is_one_authority` forms (so the rename map in §2 is accurate and complete for the controls the leg runs), and 1
lives in a different file.
**The bug:** `the_infer_route_owes_one_acquisition_for_a_real_two_declaration_provider` is defined in
`cli_run/provider_acquire.rs`, but the script ran EVERY filter as `cli_run::demand_acquire::tests::<f>`. That filter
would have matched zero tests. My own rule says a zero-test filter FAILS the leg (it exists precisely so a deleted or
renamed control can't pass quietly), so the leg would have died -- correctly, but after a full build in a heavy slot.
**The fix:** filters may carry a module tag; `pa::<name>` routes to `cli_run::provider_acquire::tests`, untagged
entries keep `cli_run::demand_acquire::tests`. Added `DRY=1`, which prints the exact command list and executes nothing
-- it bypasses ONLY the heavy-slot guard (running nothing needs no seat) and keeps the private-target, clean-tree and
pinned-toolchain gates, and it never fakes slot ownership for a real run. Validated: `DRY=1 ... bash t2_controls.sh`
prints 15 commands with the infer-route control under `cli_run::provider_acquire::tests` and ends
`filters=15 problems=0`. The invocation must carry `CARGO_TARGET_DIR=$WT/target` and an empty `RUSTC_WRAPPER`: the
shell here inherits `CARGO_TARGET_DIR=/cargo-target`, which the script's own gate refuses.
**Two related hazards in the same sweep.** (1) `turn_launcher.sh` set `CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$WT/target}"`,
which would have KEPT the `/cargo-target` this shell inherits and handed it to every body; the bodies' own gates then
refused (fail-safe, but the land-time turn would have died at the gate). The launcher now overrides any inherited value
that is not under `/home/briansrls/.worktrees/`, logs the override, and the original refusal guards still stand behind
it. Proven with the poisoned env: `CARGO_TARGET_DIR=/cargo-target` -> `.../bold-dove-139-merge/target`.
(2) `merge_finalize.sh` exported a SIBLING target (`bold-dove-139-target`); it now exports the checkout's own
`$WT/target`, because heal spawns the RELATIVE `target/release/gunbc` and a build landing elsewhere leaves that binary
stale -- the recurring failure mode where a required regen round repairs the tree back to its own stale emitter.

## 44. 09:5xZ: T1 now ASSERTS binary identity instead of printing it
`t1_build.sh` printed `--version` but never checked it, which is the exact gap that voided tickets 1161/1169/1175/1183
(each ran a stale binary after a failed build, under `-D warnings`). Added `assert_binary_identity <bin> <head>`:
refuses (exit 46) if `--version` fails, if it carries `-dirty`, or if it names neither the full HEAD sha nor its
9-char prefix; prints `identity ok: ...` otherwise. Refuses with 47 if no binary exists after the build (previously it
only said so and exited with the build's rc). Added a post-build `git status --porcelain` check: if the build dirtied
the tree the leg refuses with 45 and prints the paths, because the tree I built is then not the tree I am citing.
Helper tested against five fake binaries: full sha pass, 9-char sha pass, `-dirty` refuse, wrong-sha refuse,
`--version` failure refuse. `t3_remote.sh` and `t4_join.sh` already gate on the same clean-build-of-HEAD condition.

## 45. The (c) patch, pinned to verified bytes (audited 17:2xZ against #18368 head 972a019851e and my 83f2a6b970f)

Verified on the real commits, not from memory:

- `canonical_under_workspace` has the SAME signature on both sides -- `pub(crate) fn
  canonical_under_workspace(anchored_at: &Path, path: &Path) -> std::path::PathBuf` (mine in
  `demand_acquire.rs`, #18368's in the same file). Its body there is
  `let anchored = workspace_anchored(anchored_at, path); std::fs::canonicalize(&anchored).unwrap_or(anchored)`.
  So deleting mine and keeping theirs changes no call shape, and after the merge BOTH the byte cache and my
  count maps resolve through THEIR one authority. The fix cannot fork an authority.
- `read_set_record_acquired(out: Option<String>, kind: &str, path: &str, listing: Option<&str>)` is
  byte-identical in signature on both sides -> no conflict there, and it stays keyed on the spelled path.
- `workspace_root()` is `pub fn workspace_root() -> PathBuf` in `cli_run.rs`, and `demand_acquire.rs` already
  calls it 37 times, so the helper needs NO new import.
- The defect, verbatim from my head: `acquire_row_bytes` keys the byte cache on
  `canonical_under_workspace(&workspace_root(), path)` while `read_set_note_acquisition` uses
  `let key = (kind.to_string(), path.to_string())` and `read_set_note_disk_observation` uses
  `let key = ("file".to_string(), path.to_string())` -- the path AS THE CALLER SPELLS IT. Same file, two
  spellings (relative vs absolute, or through a symlink) => the byte cache hits while the count map counts 2.
- Delete-list currency: all 12 machinery/fixture dependencies (`canonical_under_workspace`,
  `workspace_anchored`, `source_root_identity`, `enter_nested_cwd`, `NestedCwd`, `RootIdFixtures`,
  `ScopeFixtures`, `GovernedRootAlias`, `one_provider_admitted_under_one_authority`, `run_nested_leg`,
  `spawn_nested_leg`, `NESTED_LEG_MARKER`) and all three store-scope controls are PRESENT at #18368's current
  head, so section 2 still orphans nothing. Re-run this audit after the rework; the answer is only valid for
  the head it was run against.
- Name freedom: none of my five post-merge control names exists at #18368's head, so the renames cannot collide.

The patch, once a private helper and two key expressions:

    fn acquisition_route(path: &str) -> String {
        canonical_under_workspace(&workspace_root(), Path::new(path))
            .to_string_lossy()
            .into_owned()
    }

  `read_set_note_acquisition`:      let key = (kind.to_string(), acquisition_route(path));
  `read_set_note_disk_observation`: let key = ("file".to_string(), acquisition_route(path));
  `read_set_record_acquired`:       UNCHANGED (it records what was asked for, not the route to it).

Accept the cost knowingly: `canonicalize` is a syscall, so the note functions now pay one per observation
where they paid none. That is the point of the piece -- the count must describe the same route the cache does
-- and `acquire_row_bytes` already pays it per acquisition on the same path. Keep the `"file"` literal in the
disk-observation key: the controls read that map by it.
