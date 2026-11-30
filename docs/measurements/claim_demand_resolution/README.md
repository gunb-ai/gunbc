# Claim resolution on srv1

The claim command resolves discovery and the selected functions with the same compiler as `gunbc run`. One invocation retains layout answers, source bytes, parsed syntax and occurrence data across entries. Each entry has its own resolved graph. Generated declarations demanded during inference enter that graph with their dependencies.

## Wall time and peak memory

The baseline is the combined prerequisite tree at `a55347311a73`. The measured claim implementation is `384b2eea26e6`. Each sample is a new release-mode process on the shared srv1 host with its ordinary filesystem cache. The commands in each group ran sequentially. Peak memory is the maximum resident set reported by GNU time, in KiB. The per-claim labels, outcomes, interpreter step counts, summaries and exit statuses matched between revisions.

| Invocation | Held | Before (s) | After (s) | Before (KiB) | After (KiB) |
| --- | ---: | ---: | ---: | ---: | ---: |
| One token exchange claim | 1 | 238.48 | 47.99 | 1,880,080 | 1,173,256 |
| Token exchange module | 3 | 234.93 | 47.02 | 1,883,020 | 1,176,860 |
| Two-module batch | 5 | 208.69 | 48.66 | 1,882,480 | 1,135,200 |
| One store key claim | 1 | 6.20 | 3.24 | 119,660 | 105,324 |
| Generated-provider module | 2 | 16.44 | 6.40 | 226,300 | 170,856 |

Run these commands from each checkout. The measurements used the default source roots and the same 96 GiB memory limit with swap disabled.

```sh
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

## Recorded dependencies

The two tab-separated receipts give the demand, observation kind and workspace-relative path for every observation from the release binary. A file supplies bytes, a probe records a path whose availability can change the answer, and a directory records membership used in selection. Counts can overlap when two phases observe the same path. The read set for the token-exchange module includes a subtree operand's directory even when the module has no descendants.

| Operand | Selection | Discovery | Entry | Generated providers | Distinct observations |
| --- | ---: | ---: | ---: | ---: | ---: |
| Token exchange | 3 | 18 | 381 | 0 | 402 |
| Host text crossing | 3 | 18 | 4 | 30 | 55 |

The attribution patch labels the active call before the read recorder deduplicates observations. A cache hit reuses a previously recorded observation. To reproduce attribution, save the regular release receipts, then apply the patch in another checkout of this pull request. Rebuild the binary and repeat the module and provider measurements in that checkout.

```sh
git apply --unidiff-zero docs/measurements/claim_demand_resolution/attribute-reads.patch
cargo build --release -p v1-compiler --bin gunbc
```

For each sample, compare the attributed observations with the ordinary binary's receipt. The diff was empty in both comparisons. The TSVs preserve the phase for every row.

```sh
# regular is the release binary's receipt directory, traced is the instrumented one.
for sample in module provider; do
  awk -F '\t' '$1 == "[claim-read]" {print $3 " " $4}' "$traced/$sample.output" | LC_ALL=C sort -u > "$traced/$sample.facts"
  LC_ALL=C sort -u "$regular/$sample.reads" | diff - "$traced/$sample.facts"
done
```
