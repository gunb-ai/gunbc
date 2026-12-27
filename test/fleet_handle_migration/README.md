# Fleet handle source rehearsal

Run from the root of a clean checkout of the revision under review. Only committed DAG files are inputs. Use a fresh directory outside the checkout.

```sh
work=$(mktemp -d)
rustc --edition 2021 --test test/fleet_handle_migration/rehearse.rs -o "$work/tests"
"$work/tests"
rustc --edition 2021 test/fleet_handle_migration/rehearse.rs -o "$work/rehearse"
"$work/rehearse" "$work/review"
```

When all registered handles are opaque and the proposal is empty, the tool reports that state and exits without making a patch. For a revision with pending changes, inspect `review/inputs` for the pinned revision and candidate paths, `review/candidate.patch` for the edit and `review/scratch` for the restored subset. The tool reads the proposed replacements for all remaining legacy handles, checks the 19 declarations, edits exact identifiers and current declaration links, consumes the proposal and compares bytes after inverse, forward and inverse application. The scratch tree contains only affected files. The scan assumes the current declaration syntax and keeps quoted prose, wire labels and historical evidence.

This is a source review artifact. Do not apply it to a live checkout. In particular the legacy migration witnesses assume the pre-cutover registry. Before switching, replace those fixtures with a frozen historical input, review any residual string references and generated workflow routes, validate the candidate claims and verify the complete state inventory. The patch cannot establish whether keys were used outside this revision. Check the external key history and the operator's inventory before accepting the proposal.
