# T2 diagnostic: where the second acquisition note is raised (scratch only, never committed)

Measured state at head `83f2a6b970f`, file `src/v1/stage0/src/cli_run/demand_acquire.rs`:
- `fn read_set_note_acquisition(kind: &str, path: &str)` is the ONLY raiser, and it has exactly ONE call site.
- `pub(crate) fn acquire_row_bytes(path, read)` has THREE call sites (the snapshot read, the keyed read inside a
  frame, and the governed-layout/census read). Ticket 1151 measured alias-first == 2 and alias-second == 1, so one
  of those three routes raises the note for a file another route already holds.

## The patch (four lines, one file, scratch only)

1. On `pub(crate) fn acquire_row_bytes(` add `#[track_caller]`, and inside it, after the key and the held lookup:
   `eprintln!("ROW-DIAG site={:?} key={key:?} hit={}", std::panic::Location::caller(), held.is_some());`
2. On `fn read_set_note_acquisition(` add `#[track_caller]` and make its first statement
   `eprintln!("ACQ-DIAG kind={kind} path={path} from={:?}", std::panic::Location::caller());`
3. On `fn read_set_record_to_with(` and `fn read_set_record_observed_with(` add `#[track_caller]` so the
   location printed above is the ROUTE, not the recorder.
4. In the control that sums the counts (the loop that does `acquisitions += facts.acquisitions("file", &key)`),
   add `eprintln!("SUM-DIAG key={key:?} n={}", facts.acquisitions("file", &key));`

## How to run it

Inside the heavy turn, in the PR checkout, AFTER T1's build: apply the four lines, then
`cargo test --release -p v1-compiler --lib -- cli_run::demand_acquire::tests::a_custom_corpus_behind_a_symlink_root_named_first_acquires_the_physical_provider_once --exact --nocapture > <lane>/t2_diag.log 2>&1`
and read the `ROW-DIAG` / `ACQ-DIAG` / `SUM-DIAG` lines. Two `ACQ-DIAG` lines with DIFFERENT `from=` locations
mean two routes acquired one file; the same location twice means one route ran twice. Then the same control with
the alias spelling second, whose count is 1, shows which arm was missing.

## Tree hygiene (why this is allowed to run on a dirty tree, and how it is undone)

This run deliberately edits the checkout, so `git status --porcelain` is non-empty and the clean-tree gate would
refuse -- and it SHOULD refuse, because nothing from this run is a citable verdict: it is a measurement of where
a note comes from, not evidence about a head. So:
- the diagnostic runs before any cited leg, or in its own turn, and its log goes to the lane (never inside the checkout);
- immediately after, restore with `git checkout -- src/v1/stage0/src/cli_run/demand_acquire.rs`, re-run
  `git status --porcelain` and require it empty before any build/verdict is cited;
- the four lines are never committed: `git diff` after the restore must be empty, and the file's `git log -1`
  must still name a commit that is not mine-with-diagnostic.

## Applied form (tested here on a COPY, never in a checkout)

`apply_diagnostic.sh <copy>` inserts three lines, each anchored on a string that must occur exactly
once (it refuses otherwise), and `strip_diagnostic.sh <copy>` removes every line carrying the token
`DIAG `. Round-trip verified on `diag_probe/demand_acquire.rs` against the scratch copy of
`83f2a6b970f`'s file: `round-trip RESTORES the original bytes`.

The three probes:
- `DIAG acquire key=[{:?}]` right after `let key = canonical_under_workspace(&workspace_root(), path);`
  in `acquire_row_bytes` -- the key that reaches `AcquiredReads.acquisitions`.
- `DIAG to_with kind=[..] path=[..] consumed=[..] yes=[..] frame=[..] collecting=[..]` at the top of
  `read_set_record_to_with`, i.e. before the guard that decides whether to raise.
- `DIAG raise kind=[..] path=[..]` as the first line of `read_set_note_acquisition`, the only function
  that raises `DemandAcquisitionError::AlreadyAcquired`.

Running the control with `--nocapture` and reading those three tells which of the four candidates in
`## What the reading can already rule out` fired: no raise at all (a wrong prediction, not a wrong
route); a raise with a key that differs from the other walk's (the identity, not the route); a raise
whose `consumed=[false]`/`yes=[true]` (the guard); or a key whose canonicalized prefix shows the root
was not re-anchored (the `OnceLock` -- which is the branch that sends me back to the manager).
