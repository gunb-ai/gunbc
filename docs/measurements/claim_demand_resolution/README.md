# Claim resolution on srv1

The claim command resolves discovery and the selected functions with the same compiler as `gunbc run`. One invocation retains layout answers, source bytes, parsed syntax and occurrence data across entries. Each entry has its own resolved graph. Generated declarations demanded during inference enter that graph with their dependencies.

## Wall time and peak memory after qualified references landed

The baseline is `38660805f54e` on main. The combined compiler is `4603c22ab885`. Both include the qualified-reference change. Each operand ran in a fresh release process on srv1, with GNU time, the ordinary filesystem cache and a 48 GiB memory limit. All five comparisons matched on selected identities, verdicts, evaluation steps, summaries and exit status.

| Invocation | Held | Before (s) | After (s) | Before (KiB) | After (KiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| One token exchange claim | 1 | 245.14 | 48.30 | 1,887,624 | 1,178,140 |
| Token exchange module | 3 | 242.28 | 47.26 | 1,888,420 | 1,186,132 |
| Two-module batch | 5 | 250.78 | 48.54 | 1,886,640 | 1,141,720 |
| One store key claim | 1 | 6.29 | 3.22 | 119,472 | 104,840 |
| Generated-provider module | 2 | 16.73 | 6.62 | 225,728 | 170,456 |

The CLI regression also exercises a selected claim that calls an unimported sibling function by its qualified name. The previously consolidated compiler at `ca7badff5f18` reported a located closure diagnostic and exited 2. The combined test checks that the claim holds, the read set includes the sibling that defines the function, and a new malformed sibling leaves that set unchanged.

## Original controlled measurements

The baseline is the combined prerequisite tree at `83bbd49abd40`. The measured claim implementation is `d22de3509536`. Each sample is a new release-mode process on the shared srv1 host with its ordinary filesystem cache. The commands in each group ran sequentially. Peak memory is the maximum resident set reported by GNU time, in KiB. The per-claim labels, outcomes, interpreter step counts, summaries and exit statuses matched between revisions.

| Invocation | Held | Before (s) | After (s) | Before (KiB) | After (KiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| One token exchange claim | 1 | 241.48 | 54.82 | 1,879,884 | 1,174,324 |
| Token exchange module | 3 | 242.31 | 47.69 | 1,882,256 | 1,174,468 |
| Two-module batch | 5 | 245.41 | 47.34 | 1,882,372 | 1,135,480 |
| One store key claim | 1 | 5.56 | 3.06 | 118,252 | 105,324 |
| Generated-provider module | 2 | 16.65 | 6.60 | 226,292 | 171,628 |

An earlier measurement of the same production code at `e29ba6df1026` took 47.61 s for the token claim, 47.05 s for the module and 46.38 s for the batch. The final revision moved a unit-test fixture under its invocation directory. Across the two after runs, all five commands returned the same verdicts and produced identical read sets.

Run these commands in Bash from each checkout. The measurements used the default source roots and the same 96 GiB memory limit with swap disabled.

```bash
cargo build --release -p v1-compiler --bin gunbc
bin=$(realpath "${CARGO_TARGET_DIR:-target}/release/gunbc")
receipts=$(mktemp -d)
claim=//test/claim/auth/auth_store_key_witness:no_traversal_shape_is_a_store_key
token_claim=//test/claim/auth/token_exchange_cleanup_witness:a_failed_cleanup_and_exchange_reports_both
module=//test/claim/auth/token_exchange_cleanup_witness/...
other=//test/claim/auth/auth_store_key_witness/...
provider=//test/claim/host_text_crossing_entry_witness/...
measure() {
  sample=$1
  shift
  systemd-run --user --wait --pipe --collect --quiet --slice=gunbc-user-work.slice \
    -p MemoryMax=96G -p MemorySwapMax=0 -p WorkingDirectory="$PWD" \
    /usr/bin/env GUNBC_READ_SET_OUT="$receipts/$sample.reads" \
    /usr/bin/time -o "$receipts/$sample.time" -f 'wall=%e peak_rss_kib=%M exit=%x' \
    "$bin" test "$@" >"$receipts/$sample.output" 2>&1
}
measure claim "$claim"
measure module "$module"
measure batch "$module" "$other"
measure provider "$provider"
measure token-claim "$token_claim"
```

To compare the substantive output, point `before` and `after` at the receipts from the corresponding checkouts. The exit status is also recorded in each GNU time file.

```bash
verdicts() {
  awk 'index($0, "//test/") == 1 || index($0, "claim route:") == 1 {gsub(/ cpu_ms=[0-9]+/, ""); print}' "$1"
}
for sample in claim module batch provider token-claim; do
  grep -q " exit=0$" "$before/$sample.time" && grep -q " exit=0$" "$after/$sample.time" || exit 1
  diff <(verdicts "$before/$sample.output") <(verdicts "$after/$sample.output") || exit 1
done
```

## Recorded dependencies

The two tab-separated receipts give the demand, observation kind and workspace-relative path for every observation from the combined release at `4603c22ab885`. A file supplies bytes, a probe records a path whose availability can change the answer, and a directory records membership used in selection. Counts can overlap when two phases observe the same path. The read set for the token-exchange module includes a subtree operand's directory even when the module has no descendants.

| Operand | Selection | Discovery | Entry | Generated providers | Distinct observations |
| --- | ---: | ---: | ---: | ---: | ---: |
| Token exchange | 3 | 18 | 520 | 0 | 541 |
| Host text crossing | 3 | 18 | 4 | 31 | 56 |

The attribution patch labels the active call before the read recorder deduplicates observations. A cache hit reuses a previously recorded observation. To reproduce attribution, save the regular release receipts, then apply the patch in another checkout of this pull request. Rebuild the binary and repeat the module and provider measurements in that checkout.

```bash
git apply docs/measurements/claim_demand_resolution/attribute-reads.patch
cargo build --release -p v1-compiler --bin gunbc
```

For each sample, compare the attributed observations with the ordinary binary's receipt. The diff was empty in both comparisons. The TSVs preserve the phase for every row.

```bash
# regular is the release binary's receipt directory, traced is the instrumented one.
for sample in module provider; do
  awk -F '\t' '$1 == "[claim-read]" {print $3 " " $4}' "$traced/$sample.output" | LC_ALL=C sort -u > "$traced/$sample.facts"
  LC_ALL=C sort -u "$regular/$sample.reads" | diff - "$traced/$sample.facts"
done
```
