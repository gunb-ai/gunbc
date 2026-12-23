# Predicted seed-growth enrolment set for #18187 (recompute at the real merge)

Extractor: `python3 enrolment_extract.py <merge-base> <head>` -- lists every mod-level item a diff adds
under `src/v1/stage0/src/cli_run/` (file level and test-module level), plus the excluded impl methods and
fn-body items. Proxy run at head `83f2a6b970f` against merge base `b47ad4e002e` is in
`enrolment_proxy_head.txt` (39 mod-level items, 12 excluded).

At the real merge the diff is `<that main>...HEAD`, so #18368's own additions sit in the base and drop out
automatically -- no hand subtraction. Names below are after the ruled renamings.

Carrier split, measured at head `83f2a6b970f` against `b47ad4e002e`: 37 added mod-level items come from
`src/v1/stage0/src/cli_run/demand_acquire.rs` and go in `gunbc.run_demand_acquire_seed_growth`
(`module_path: "v1_compiler.cli_run.demand_acquire"`, controls under `...demand_acquire.tests`); two come from
`src/v1/stage0/src/cli_run/provider_acquire.rs` and go in `gunbc.generated_provider_acquire_seed_growth`
(`module_path: "v1_compiler.cli_run.provider_acquire[.tests]`): the control
`the_infer_route_owes_one_acquisition_for_a_real_two_declaration_provider` and the test-mod helper `inside_of`
that builds its entry result.

## Enrol (one entry per line; reason in one line)

| item | reason |
| --- | --- |
| `enum RowAcquisition` | what one physical read yields: bytes plus the acquisition or the reuse. |
| `enum CountAcquisition` | the counted outcome a control asserts: acquired once, or refused. |
| `struct AcquiredRowBytes` | the per-run hold of a file's unchanged bytes, keyed by one anchor. |
| `static ACQUIRED_ROW_BYTES` | the thread-local store behind that hold. |
| `fn acquire_row_bytes` | the one place a row's bytes are acquired: read once, reuse while unchanged. |
| `fn forget_acquired_row_bytes` | drops a held row so a later read is a fresh acquisition again. |
| `fn read_set_note_acquisition` | records that the acquisition route ran, for the counted assertion. |
| `fn read_set_note_disk_observation` | records a disk observation, separate from an acquisition. |
| `fn read_set_record_already_acquired` | records the reuse arm, so reuse is never counted as acquisition. |
| `fn read_set_record_followed_link` | records the one file fact whose digest comes from disk. |
| `fn read_set_record_to_with` | records a read of a named path under a caller-supplied root. |
| `fn read_set_record_observed_with` | records a directory observation under a caller-supplied root. |
| `fn acquisitions` | the read-set accessor the controls count. |
| `fn disk_observed` | the read-set accessor the controls count for disk observations. |
| `fn one_provider_acquired_once_through` | the shared shape the acquisition controls drive: N demands, one acquisition. |
| `fn successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot` | control: settle rounds over unchanged bytes reuse the snapshot. |
| `fn the_same_governed_root_supplied_twice_acquires_the_provider_once` | control: a repeated root spelling acquires the provider once. |
| `fn the_infer_route_owes_one_acquisition_for_a_real_two_declaration_provider` | control: the infer route owes exactly one acquisition for a shared provider. |
| `fn a_regular_file_that_cannot_be_read_still_stays_in_the_receipt` | control: an unreadable regular file stays in the receipt, never silently dropped. |
| `fn a_file_fact_recorded_without_the_bytes_consumed_is_refused` | control: a file fact without its bytes consumed is a refusal. |
| `fn a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk` | control: only a followed link reports a digest read from disk. |
| `fn a_governed_corpus_reached_through_a_symlink_alone_acquires_the_provider_once` | control (d): a governed corpus reached only through a symlink acquires once. |
| `fn a_governed_corpus_reached_through_a_symlink_first_acquires_the_provider_once` | control (d): same corpus, symlink spelling first. |
| `fn a_governed_corpus_reached_through_a_symlink_second_acquires_the_provider_once` | control (d): same corpus, symlink spelling second. |
| `fn a_governed_corpus_spelled_relative_alone_from_a_nested_directory_acquires_the_provider_once` | control (d): a relative governed spelling, alone. |
| `fn a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_acquires_the_provider_once` | control (d): relative plus absolute governed spelling, one acquisition. |
| `fn a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once` | control: the provider behind a symlinked custom root, alias spelling named first, is acquired once. |
| `fn a_custom_corpus_behind_a_symlink_root_named_second_acquires_the_physical_provider_once` | control: the same corpus with the alias spelling named second, still one acquisition. |
| `fn a_derived_roster_directory_acquires_every_physical_row_once` | control (d): walking a derived roster directory acquires each row file once. |
| `fn custom_corpus_behind_a_symlink_root_is_one_authority` | the shared helper the two controls above call: drive N demands over one custom corpus and return the counted acquisitions. |
| `fn custom_corpus_with_alias` | the fixture builder those controls use: a corpus directory plus a symlink standing for it, under the build directory. |
| `fn inside_of` (`provider_acquire.rs`, its test module) | helper the infer-route control uses to build the entry result whose provider lives inside the same directory. |

## Dropped at the merge (kept from #18368, so my copy goes out)

`canonical_under_workspace`, `source_root_identity`, `workspace_anchored`, `enter_nested_cwd`, `NestedCwd`,
`GovernedRootAlias`, `RootIdFixtures`, `ScopeFixtures`,
`the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling`.

## Unresolved at prediction time (decide by measurement in T2, then re-derive)

- Whether the two relative-spelling governed controls still need #18368's `enter_nested_cwd` after the (c)
  change: (c) makes a supplied root the join anchor, which may remove the need for a nested cwd. If the
  control becomes a plain supplied-root control it leaves the nested leg and stays on the (d) list anyway.
- The helper and fixture builder those two controls call keep their non-test names --
  `custom_corpus_behind_a_symlink_root_is_one_authority` (the shared acquisition helper) and
  `custom_corpus_with_alias(role)` (the fixture builder). Both are mod-level items my diff adds, so they are
  ENROLLED even though they are not controls. If the identity wording in the helper's name is judged to belong
  to #18368's question, rename it to an acquisition name at the merge and re-derive this list.
