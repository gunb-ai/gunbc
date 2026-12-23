# PREDICTED enrolment set at the LAND-TIME head (derived 2026-12-23T07:05Z)  |  deduped

Source: `enrolment_merged_tree.txt`, the extract against the PRE-deletion pushed head `83f2a6b970f`.
At land time §2 deletes the duplicated root-identity pieces FIRST, then §3 re-derives with
`git diff <merge-base> HEAD`, so a dropped item can never appear as ADDED. This file is the expected SHAPE of that
answer. Any land-time name that differs from this is a stop-and-reconcile, not a row to write.

CROSS-CHECK: all 8 of the 8 §2 delete-list names appear in the extract, so the delete-list matches what the
head actually adds. If #18368's landed form renames any of them, this list is stale and must be re-derived.

unique items: 56    kept for enrolment: 48    dropped by the delete-list: 8

## DROPPED (must NOT be enrolled at land time -- #18368's versions win)
- `fn enter_nested_cwd`
- `fn source_root_identity`
- `fn the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling`
- `fn workspace_anchored`
- `struct GovernedRootAlias`
- `struct NestedCwd`
- `struct RootIdFixtures`
- `struct ScopeFixtures`

## KEPT (enrol; one SeedGrowthJustification row per change, purpose as its reason)
- `MOD-LEVEL (enrol these):`
- `enum CountAcquisition`
- `enum RowAcquisition`
- `fn a_custom_corpus_behind_a_symlink_root_named_first_is_one_authority`
- `fn a_custom_corpus_behind_a_symlink_root_named_second_is_one_authority`
- `fn a_derived_roster_directory_acquires_every_physical_row_once`
- `fn a_file_fact_recorded_without_the_bytes_consumed_is_refused`
- `fn a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk`
- `fn a_governed_corpus_reached_through_a_symlink_alone_is_one_authority`
- `fn a_governed_corpus_reached_through_a_symlink_first_is_one_authority`
- `fn a_governed_corpus_reached_through_a_symlink_second_is_one_authority`
- `fn a_governed_corpus_spelled_relative_alone_from_a_nested_directory_is_one_authority`
- `fn a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_is_one_authority`
- `fn a_regular_file_that_cannot_be_read_still_stays_in_the_receipt`
- `fn acquire_row_bytes`
- `fn acquisitions`
- `fn canonical_under_workspace`
- `fn custom_corpus_behind_a_symlink_root_is_one_authority`
- `fn custom_corpus_with_alias`
- `fn disk_observed`
- `fn forget_acquired_row_bytes`
- `fn inside_of`
- `fn one_provider_acquired_once_through`
- `fn read_set_note_acquisition`
- `fn read_set_note_disk_observation`
- `fn read_set_record_already_acquired`
- `fn read_set_record_followed_link`
- `fn read_set_record_observed_with`
- `fn read_set_record_to_with`
- `fn successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot`
- `fn the_infer_route_owes_one_acquisition_for_a_real_two_declaration_provider`
- `fn the_same_governed_root_supplied_twice_acquires_the_provider_once`
- `static ACQUIRED_ROW_BYTES`
- `struct AcquiredRowBytes`
- `BY FILE:`
- `src/v1/stage0/src/cli_run/demand_acquire.rs`
- `src/v1/stage0/src/cli_run/provider_acquire.rs`
- `EXCLUDED (impl methods / fn-body items):`
- `fn create`
- `fn drop`
- `static NESTED_CWD_LOCK`
- `struct BytesLessFixture`
- `struct CustomFixtures`
- `struct DupRootFixtures`
- `struct LinkFixture`
- `struct RoundsFixtures`
- `struct UnreadableFixture`
- `type Acquired`

## RENAMED (enrol under the NEW name; the old name must not survive anywhere)
- the five `a_governed_corpus_*_is_one_authority` controls -> `..._acquires_the_provider_once`
- the two alias controls -> `a_custom_corpus_behind_a_symlink_root_named_{first,second}_acquires_the_physical_provider`
