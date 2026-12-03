# Cold full-bundle delivery on ext4 and tmpfs

On 2026-12-03, the receiver started each run with an empty Git repository and no held snapshots. The sender used a parentless commit carrying the full tree of gunb-ai/gunbc at `51d6693f553f11a03c0bd0a5eb6a00f25b87f5ad`. The receiver had no object alternates. The fixture checked the retained commit and tree, the number of bytes transferred and staged, and removal of both private staging directories. An expired pre-seat deadline stopped each request after source verification. [Source commit](https://github.com/gunb-ai/gunbc/commit/51d6693f553f11a03c0bd0a5eb6a00f25b87f5ad)

The client ran the production capability decision, Git bundle selection and preparation, request encoding, file-backed SSH operation and staging cleanup. An instrumented local program occupied SSH's executable slot and copied its actual file descriptor to the front door through a pipe. The door staged that input and invoked its child with the production handoff. The serving fixture supplied a private instance to the production receiver. The legacy comparator uses the current door and file-backed child with a base64 wire payload. The historical whole-String implementation is recorded separately in `remote_build_payload_crosses_as_whole_text`. The capability probe was supplied locally. Evaluating SSH encryption, network latency and forced-command principal admission requires a deployed test.

## Results

For this source tree, raw delivery sent about 17.89 MB fewer bytes than the current base64 fallback, a 25% reduction from the encoded size. Git produced slightly different pack sizes for the identical tree. Each raw wire length matched its own bundle exactly, and each legacy wire length matched the padded base64 size of its own bundle. No run reached its memory limit.

| Staging mount | Wire format | Git bundle bytes | Wire bytes | Client peak GiB | Receiver peak GiB | Combined peak GiB |
|---|---|---:|---:|---:|---:|---:|
| ext4 | raw | 53,669,154 | 53,669,154 | 2.952 | 4.132 | 6.825 |
| tmpfs | raw | 53,670,123 | 53,670,123 | 2.960 | 4.133 | 6.829 |
| ext4 | legacy | 53,669,164 | 71,558,888 | 2.956 | 4.204 | 6.966 |
| tmpfs | legacy | 53,669,992 | 71,559,992 | 2.952 | 4.193 | 6.952 |

| Staging mount | Wire format | Sender shmem at send, MiB | Receiver shmem at handoff, MiB |
|---|---|---:|---:|
| ext4 | raw | 0.00 | 0.00 |
| tmpfs | raw | 51.19 | 51.19 |
| ext4 | legacy | 0.00 | 0.00 |
| tmpfs | legacy | 119.43 | 68.25 |

With tmpfs, the client still had both its Git bundle and the encoded file at legacy handoff. Both endpoints paid for their staged file on the raw route as well. The exact byte readings are in [receipts.txt](receipts.txt). Peak columns come from the cgroup v2 kernel counter `memory.peak`. The sender and receiver reside in separate child cgroups of one fresh delegated service. The combined peak is the parent counter. Its maximum can occur at a different instant from either child maximum. The receiver peak includes the door, its serving child, and Git import. The sender peak includes Git packing and the waiting client. The client-side adapter reads `memory.stat` after the client has created and opened its payload. The receiver-side adapter reads it after the door has finished writing the whole stage and before Git import. Both capture `shmem`. The legacy receiver subsequently decodes the staged base64 into a sibling file. Its allocation is within the interval covered by the kernel total peak. The `file` field already includes shmem.

The machine ran aarch64 Linux 6.8.0-151-generic and Git 2.43.0. Each run had a fresh receiver, a private network namespace, a 16 GiB combined memory limit, and zero swap allowance. The source object database and destination Git repository were on local ext4 in all runs. Only the transfer staging mount changed. The runs shared the host page cache. Each cell is one receipt and includes interpreter and Git allocations. Establishing a production memory limit requires deployed measurements across a range of bundle sizes.

## Replay with staging recovery

Both tmpfs routes also ran with the staging-recovery change at `47f7e6bdf0fc802dec335832e56340587a245869`. The source tree sent, empty destination, memory limits and assertions match the four baseline runs. Git retained the same parentless commit, and both request directories were released. Each row records one run through the recovery implementation. [Recovery revision](https://github.com/gunb-ai/gunbc/commit/47f7e6bdf0fc802dec335832e56340587a245869) · [Recovery receipts](recovery-receipts.txt)

| Wire format | Git bundle bytes | Wire bytes | Client peak GiB | Receiver peak GiB | Combined peak GiB | Sender shmem MiB | Receiver shmem MiB |
|---|---:|---:|---:|---:|---:|---:|---:|
| raw | 53,671,159 | 53,671,159 | 2.961 | 4.127 | 6.823 | 51.19 | 51.19 |
| legacy | 53,670,795 | 71,561,060 | 2.958 | 4.200 | 6.964 | 119.44 | 68.25 |

To reproduce either implementation exactly, start with a worktree at its linked revision and copy `dag/test/fixture/remote_build_receiver/cold_client.dag` and `test/remote_build_receiver/measure_cold.rs` from this measurement checkout to the same paths in that worktree. Build the seed there and use the commands below with the original source revision.

## Reproduction

From the measurement checkout, build the seed and the dependency-free Linux measurement adapter. Git must already hold the entire source tree locally. For the disk case, `PrivateTmp=yes` inherits the host backing filesystem for `/tmp`. Both the checkout and host `/tmp` were on ext4 here. The recording includes the actual mount type of each payload file.

```bash
cargo build --locked --release -p v1-compiler --bin gunbc
rustc --edition=2021 -Dwarnings -O test/remote_build_receiver/measure_cold.rs -o target/measure-cold
revision=51d6693f553f11a03c0bd0a5eb6a00f25b87f5ad
for encoding in raw legacy; do
  for mount in ext4 tmpfs; do
    staging=(-p PrivateTmp=yes)
    if [ "$mount" = tmpfs ]; then staging=(-p TemporaryFileSystem=/tmp:mode=1777); fi
    sudo systemd-run --collect --wait --pipe --quiet \
      -p "User=$(id -un)" -p "WorkingDirectory=$PWD" \
      -p PrivateNetwork=yes -p NoNewPrivileges=yes -p Delegate=memory \
      -p MemoryAccounting=yes -p MemoryMax=16G -p MemorySwapMax=0 \
      -p RuntimeMaxSec=3600 "${staging[@]}" \
      "$PWD/target/measure-cold" "$revision" "$encoding" \
      >"target/cold-$mount-$encoding.txt" || exit 1
  done
done
```

The transient unit runs with the invoking user's identity. Each unit has two accounting groups. Both source and receiver repositories are created under a private run directory. The sender borrows read-only Git object data from the source repository and creates its own refs. On tmpfs the receiver's staged payload is written inside that unit's private `/tmp`. Kernel page ownership stays with the process group that wrote the pages.
