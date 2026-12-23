# Draft PR body for #18187 at the post-#18368 head (drafted 2026-12-22T01:15Z; every count, receipt and
# red ref is a placeholder until the real merge and the T1-T3 legs are in hand)

provider-expansion-acquires-unchanged-bytes-once: one acquisition per unchanged file.

## Problem (unchanged in kind, re-verified at the merged head)

`run demand acquire` answers demand against generated provider text, and the same declared file can be
demanded under several module names. The dedup unit for generated provider text is the acquired
snapshot's identity (`AcquiredReads` keyed by path), not a content hash, and a file already in the
acquired set is answered from it. What was missing was the ACQUISITION half: the host route could
acquire the same physical file more than once per run, and the read-set recorder could raise an
acquisition note for a read that never happened (a cached answer, a replayed frame).

The dedup unit is an identity, never a content hash — say it in those words, because a content-hash
reading would let two distinct files with equal bytes collapse.

## What lands here (this half only)

- `acquire_row_bytes` / `RowAcquisition` / `AcquiredRowBytes` in `cli_run/demand_acquire.rs`: one
  acquisition per located file, and every read-set note for a generated provider row comes from the
  acquisition that actually happened.
- `read_set_note_acquisition`, `read_set_note_disk_observation`, `read_set_record_followed_link`:
  the recorder's acquisition/disk-observation facts, asserted where each is raised.
- `read_set_record_already_acquired` and the (c) seam: the governed read receives the root it reads
  under (ruled (c); decided with a refusal case rather than a default), so the already-acquired path
  cannot raise a second note for the same file.
- `derived_row_roster.rs` + `acquire_row_bytes`: `read_derived_roster_module` /
  `read_derived_roster_module_with` read the whole physical roster (the provider rows, not one
  declaration row) and `forget_acquired_row_bytes` answers an unacquired row by acquiring it.
- The acquisition-named controls (names below), the claim witness
  `//test/claim/provider_expansion_single_acquisition_witness:all` over
  `test.claim.generated_provider_step` (its seed anchor), and the run-demand-acquire growth items in
  `gunbc.run_demand_acquire_seed_growth`.

Where the byte-identity half lives: `<#18368 link>` landed the identity/census half (canonical root
identities, the custom census that skips a governed module's spelling, the store's scope relation).
The two halves' reds are disjoint: `<fill from red table>` — that line is the fork guard.

## Controls this half asserts (renamed per the ownership ruling)

- `<five names>_acquires_the_provider_once` — one provider acquisition per run, `acquisitions == 1`,
  `disk_observed == 0`. Identity questions (which root a module lives in) are asserted in #18368.
- `a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once`,
  `a_custom_corpus_behind_a_symlink_root_named_second_acquires_the_physical_provider_once` — the
  physical provider file under two spellings of one custom directory is acquired once, in BOTH orders;
  say which order the surplus showed in (alias-first showed 2 measured, alias-second 1).
- `the_infer_route_owes_one_acquisition_for_a_real_two_declaration_provider` — the real host route:
  two demands on one provider file, one acquisition, and the step completes.
- `successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot` — the replay claim lives
  INSIDE this control: settle rounds over bytes that did not change reuse the acquired snapshot, and a reused
  read raises no acquisition note. There is no separate replay control in this diff, so none is cited.
- Not claimed here, and deliberately not reused: #18368 carries the identity pair with the
  `_is_one_authority` spellings (`a_governed_corpus_reached_through_a_symlink_{alone,first,second}`,
  `a_governed_corpus_spelled_relative_{alone,and_absolute}_from_a_nested_directory`), its own shared helper
  `one_provider_admitted_under_one_authority`, and the custom-side admission controls
  `one_custom_corpus_reached_through_a_root_spelled_as_a_link_admits_its_module_once`,
  `a_custom_corpus_and_its_alias_admit_their_roster_in_either_root_order`,
  `a_custom_file_that_is_a_symlink_outside_its_corpus_is_admitted_with_the_{corpus,alias}_root_first`,
  `the_custom_census_retains_the_spelling_the_containment_route_admits_in_either_root_order`,
  `a_derived_roster_row_directory_behind_a_link_is_not_located_through_its_parent`,
  `the_stored_program_scope_keys_each_root_by_its_directory_and_the_name_it_was_given`. Those answer WHICH
  root a module or row is admitted under. The controls above answer HOW MANY TIMES the bytes were acquired;
  they are built on #18368's `GovernedRootAlias` and `enter_nested_cwd` and call this PR's own
  `one_provider_acquired_once_through`, never the admission helper.

## Growth

`gunbc.run_demand_acquire_seed_growth` `seed_growth_justification_roster` enrols N added mod-level
items, derived from `git diff <merge base with the merged main>...HEAD` over `src/v1/stage0/src/cli_run/`
minus what #18368 enrolled (its roster lives in the same file). `<N and the list are filled from that
command's output, never from this PR's pre-merge text.>` Items that MODIFY existing items are listed
separately and are not claimed as growth.

## Evidence

- `<head sha>`: `--version` read back as the exact sha with no `-dirty`, after the build.
- T1 build: cargo build of the binary, ticket, log.
- T2 controls: `<the run list, each with its filter, count and result>`;
  `//test/claim/seed_growth_change_population_witness:all` green at this head (the roster join's own
  witness); the diagnostic run that shows where the second acquisition note is raised.
- T3 remote claim: argv logged; the request list names
  `dag/test/claim/provider_expansion_single_acquisition_witness.dag`; snapshot tree == the head's tree;
  the `source_ref` stamp is from that dispatch; one label per client session.
- No local claim leg exists for this PR. The 12-19 build-slice exception is the only local route, and a
  witness-only `.dag` change does not touch the build slice, so it does not apply. The attempt is one remote client
  for this one label, run OUTSIDE any heavy-fifo turn under its own `timeout --kill-after=60 14400` cap (the cap is a
  safety stop: when every host is full the client waits for a seat by design, and after
  `started ssh.Session.ExecPortableWordsFromFile` it is silent while the host works, so a shorter cap cuts a healthy
  run), launched against the shared client-slot directory so the fleet cap is shared rather than per-clone. The
  receipt's `result.answer` is read before anything is called a refusal (`work-failed` means a host ran it and the
  reason is in the text); the `user_work_scope` banner and exit 6 (ServeReady) print on ordinary attempts and decide
  nothing. A re-send happens only where the receipt proves nothing ran (outcome UNOBSERVED with every request either
  windowed `not-sent-within-caller-bound`/`walk-stopped-within-caller-bound` or answered only capacity-full), and at
  most one further run per label. An UNKNOWN — no receipt, a client killed after `started
  ssh.Session.ExecPortableWordsFromFile`, or a window saying `spent`/`refused` — stops the leg: its log and receipt go
  to the manager rather than into this body as a verdict.
- T4 join entry (LOCAL WET, disclosed): `target/release/gunbc run
  dag/gunbc/instruments/seed_growth_change_population.dag main` — argv, host, start/end, the binary's `--version`
  (exact head, no `-dirty`) and `git status --porcelain` empty at both ends. It is local because the coverage claim
  lives in the instrument's `main()`, which is not a claim label and so has no remote serving path; it measures
  against `gunbc_merge_target_ref`, so it certifies the pushed head.
- `<only if the join entry refused>` the instrument's refusal reason, quoted.
- Judged reds: `<fill from red table>`, each cited by the ref it was judged on under `refs/red-control/18187-*` on
  origin (`git ls-remote origin 'refs/red-control/18187-*'`). Every red is the sole child of the head it is judged
  against, changes one file, was pushed by literal refspec with an `ls-remote` read-back, and its prediction was
  registered before the cut. Judged reds are never moved.
- The three `.dag` files in this PR carry no authored `import` lines: previously-imported names are written qualified
  by module path, the form the required gate accepts. The one remaining bare `provider_acquisition_step` token is
  inside the `expect_failure` string literal, where it must stay as written.
- Diagnostic ticket 1151 stands (valid binary). Tickets 1161, 1169, 1175, 1183 are VOID: each ran a
  stale binary after a failed build (`-D warnings` in force); every "route never entered" line after
  1151 comes from a pre-print binary. Ticket 1200 was cancelled by pid before it was granted: not run.

## Reds

Each red is the sole child of its head, one file, pushed by literal refspec with `ls-remote` read-back,
prediction registered before the cut. No red ref appears in source: this table is the only home for them.

| red ref | mutation (one line) | predicted refusal | witnessed |
|---|---|---|---|
| 18187-governed-root-reread-r6 | a governed root's located directory is not in `AcquiredReads`, so a re-issued read re-acquires | the `..._acquires_the_provider_once` control reports acquisitions == 2 | `<log>` |
| 18187-record-before-read-r12 | the recorder records the fact before the `read_at` that makes it true | the read-set acquisition/disk-observation assertions fail | `<log>` |
| 18187-snapshot-cache-bypassed-r10 | `acquire_row_bytes` skips the `are_acquired_bytes_unchanged` check | `successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot` fails | `<log>` |
| 18187-bytes-less-file-fact-guard-removed-r6 | `record_file_fact` drops the `consumed_bytes` precondition | `a_file_fact_recorded_without_the_bytes_consumed_is_refused` stops refusing | `<log>` |
| 18187-failed-read-records-nothing-r7 | `read_at` skips `record_failed_read` | `a_regular_file_that_cannot_be_read_still_stays_in_the_receipt` stops asserting the recorded read | `<log>` |
| 18187-replay-counted-as-acquisition-r12 | a replayed frame raises an acquisition note | the replay assertion fails | `<log or dropped-with-reason>` |
| 18187-row-double-acquisition-r2 | `read_derived_roster_module_under` re-acquires an already-acquired row | `a_derived_roster_directory_acquires_every_physical_row_once` reports more acquisitions than rows | `<log>` |
| 18187-roster-entry-dropped-r1 | one run_demand_acquire roster row removed from `seed_growth_justification_roster` | `gunbc run dag/gunbc/run_demand_acquire_seed_growth.dag` exits with the `unjustified` roster verdict | `<local wet run log>` |
| 18187-custom-pair-alias-renamed-r1 | `<only if the custom pair lands here>` | `<...>` | `<...>` |

Retired as history (their controls are #18368's): `18187-custom-root-candidate-lexical-r1`,
`18187-root-identity-*`, `18187-program-scope-keys-spelling-r1`, `18187-census-duplicate-by-spelling-r1`.
Cited nowhere in this diff.

## Fixture placement, and the gap this records

Measured by following each control's calls to the helper that creates its fixture, not by reading the
control's own body: name a corpus path as a root you walk and you touch nothing; call `fs::write` under
`workspace_root()/dag` and you have put a file in the corpus every walker and claim run reads.

(d) -- eight controls write into that walked corpus, because the route they test is classified governed
only against `workspace_root()`. The names, and what each leaves behind:

| control | corpus files it creates | guard that removes them |
| --- | --- | --- |
| `a_governed_corpus_reached_through_a_symlink_alone_acquires_the_provider_once` | `dag/test/fixture/pe_rootid_entry_<pid>_<tag>.dag`, `pe_rootid_provider_<pid>_<tag>.dag` (through `one_provider_acquired_once_through`) | `RootIdFixtures`, `impl Drop` |
| `a_governed_corpus_reached_through_a_symlink_first_acquires_the_provider_once` | same | same |
| `a_governed_corpus_reached_through_a_symlink_second_acquires_the_provider_once` | same | same |
| `a_governed_corpus_spelled_relative_alone_from_a_nested_directory_acquires_the_provider_once` | same | same |
| `a_governed_corpus_spelled_relative_and_absolute_from_a_nested_directory_acquires_the_provider_once` | same | same |
| `the_same_governed_root_supplied_twice_acquires_the_provider_once` | same | same |
| `successive_settle_rounds_over_unchanged_bytes_reuse_the_acquired_snapshot` | `pe_rounds_entry_<pid>.dag`, `pe_rounds_provider_<pid>.dag` | `RoundsFixtures`, `impl Drop` |
| `a_followed_link_is_the_only_file_fact_whose_digest_comes_from_disk` | `pe_link_<pid>.dag` (the symlink) and `pe_plain_<pid>.dag`; its referent and store live under `target/` | `LinkFixture`, `impl Drop` |

Each name is unique per pid and counter, and every one of them is removed by a `Drop` implementation, so a
failing assertion cleans up as well as a passing one. The window between create and delete is still open to a
concurrent whole-tree walk or claim run, and it is disclosed here rather than papered over. The naming and the
cleanup are not new machinery: main's own controls in this file already create walked-corpus fixtures at
runtime under `dag/test/fixture/` with pid-based names (`test.fixture.gc_dup_<pid>`,
`test.fixture.gp_layout_probe_<pid>.dag`), and main's `GovernedPackage::create_unique` (a
`dag/test/claim/<stem>_<pid>_<counter>` directory removed in `impl Drop for GovernedPackage`) is the same
pattern for a claim directory. Nothing here introduces a new fixture type.

One condition on the coming de-duplication: the five symlink/relative controls and the supplied-twice control
clean their corpus files through `RootIdFixtures`. When this branch's duplicated root authorities go away in
favour of the single admission decision, whatever replaces that scaffold has to carry the same `Drop`
guarantee for those two files -- a fixture that survives a control is a file left in the corpus for every
later run to find.

Private instead, with nothing of theirs entering the walked corpus -- all of their writes land under
`workspace_root()/target/`: the two `a_custom_corpus_behind_a_symlink_root_named_*` controls (through
`custom_corpus_with_alias`), `a_regular_file_that_cannot_be_read_still_stays_in_the_receipt`,
`a_file_fact_recorded_without_the_bytes_consumed_is_refused`, and
`the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling`. And
`a_derived_roster_directory_acquires_every_physical_row_once` creates nothing at all: it walks the real
`dag/gunbc/rung_drop` rows, which is the point of it.

The gap is filed as a row, not left in prose:
`gunbc.integration_concern.governed_root_classification_reads_the_process_global_workspace_root` -- a suspected
capability gap whose home is the module-location authority (`gunbc.source_layout` `layout_governed_roots`),
with the affected controls listed by symbol in the row.

## Known limits

- Nothing here closes the alias-spelling surplus by itself: `<state which half's change closed it, measured;
  if #18368's census dedup (`same_custom_census_identity`) closed it, say so and cite the combination.>`
- Ruled out in this PR and recorded in the row above: letting a passed anchor decide governed-ness.
