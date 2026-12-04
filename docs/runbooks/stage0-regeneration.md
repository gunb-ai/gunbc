# Regenerating the stage0 mirrors

Use a release build of the compiler from the checkout you want to check. Run one regeneration at a time per worktree. The candidate, receipt and transaction journal have workspace-relative paths.

```sh
cargo build --release --bin gunbc
target/release/gunbc heal --dry-run
```

A plain `gunbc heal` does the same check. The command compiles the seed sources, emits candidate Rust, normalizes it and compares it with the tracked mirrors. A drift verdict exits unsuccessfully and leaves the generated candidate under `target/stage0-regen-candidate/`. Inspect the named differences and `target/stage0-regen-receipt.json`. A compiler refusal means emission could not finish. Fix the reported source or bootstrap incompatibility before trying again.

To install a repair, use the wet mode in a worktree dedicated to the change.

```sh
target/release/gunbc heal --wet
git diff --stat
```

The repair journals the tracked files it needs to change, installs a candidate, rebuilds the seed and uses that compiler for the next emission. It checks whether the compiler reproduces its own mirrors. Changing an emitter can require another generation because the first candidate was produced by the preceding compiler. The transaction receipt is `target/regen-convergence-transaction.json`. Review the resulting diff along with the receipt. Publishing a repair belongs to the CI workflow.

## Scope and cost

Add `--affected-scope` to check or repair the mirrors selected for a **committed** change. A successful `no_affected_mirrors` receipt means the change selected no mirrors. A whole-population check that reaches equality reports `first_generation_equal=true`. These observations answer different questions. The CI base-mirror mode also requires `--wet` and the PR base commit in `HEAL_BASE_MIRROR_COMMIT`. It bootstraps from the fork point, so that checkout must already support the command that will be re-executed. This mode needs the start receipt that `gunbc.heal_round_start heal_round_start_wet` writes, and it completes one generation and stops. Heal publishes every unconverged generation as a commit titled `heal generation N of an unconverged fixed point`, and the run that commit triggers starts from its mirrors. Heal reports `converged` only when a seed built from the head's mirrors reproduces them.

On the recorded final local check for #17308, the full comparison covered 176 mirrors and took 33m56s. The check resolves and typechecks the seed, emits Rust and normalizes the result. Rustfmt has a persistent on-disk cache under `target/stage0-regen-rustfmt-cache/`, and Cargo reuses compiled artifacts. Each newly launched compiler still builds its in-memory resolved program. A formatter cache hit therefore saves only the formatting part. A repair may also pay for one or more seed rebuilds. Timings depend on the change, scope, machine and load.

A separate instrumented check at the #17308 revision passed in 38m39s, compared 176 mirrors and peaked at 9.6 GiB RSS. Partition-model reconciliation ran twice, taking 325.8 and 330.5 seconds. Of that, 318.6 seconds elapsed inside the module realization loop, where the compiler typechecks modules and their dependencies. This is one model load on one machine. It identifies a cost that can be avoided when the same generation already holds the partition. It does not establish that typed modules from an older compiler can be reused safely.

On the same #17308 compiler, adding just a comment to `dag/std/measure.dag` and running the scoped check took 54m46s and peaked at 15.0 GiB RSS. The receipt reported `planned=176 executed=176 adjudicated=84`. The scope narrowed the final comparison, while the compiler emitted the entire population. The host's generation timer reported 34m25s. About 20m21s of command wall time fell outside that timer, including scope selection. Scope is particularly valuable when it can establish that zero mirrors are affected and skip emission.

After the CLI cutover, a clean full `gunbc heal --dry-run` took 31m01s. It loaded the partition model once and reported `first_generation_equal=true planned=176 executed=176 adjudicated=176`. This was a different revision and machine load from the #17308 benchmark. The trace directly verifies the avoided model load.

A CI-shaped local wet run on the cutover detected the same two stale mirrors as the dry check. The partition-move check then stalled under shared-host memory pressure. After 2h30m the supervisor reported `MemoryStallRefusedPageThrash`, the checkpoint was restored and `git status --porcelain` was empty. With the same checkout and base, the isolated partition-move check subsequently returned `explained` in 13m18s. For a memory-stall refusal, keep the diagnostic and compare it with the host and slot memory observations before scheduling another full run.

The emission-scope child and the partition-move child each load dependency information. Their decisions use different inputs. The scope can include the generator delta at the PR base, while the partition-move proof reads the floor diff. A cross-process cache could reuse a content-identified dependency index. Reusing one child's verdict as the other's would require proving that both observed the same inputs.

A second wet run reached the next-generation memory guard after rebuilding the seed. The parent had grown by 3.47 GiB from its generation-zero baseline, above the 3 GiB bound. The candidate partition reader only consumes three model declarations. Asking the resolver for those declarations and what they reach reduced its typechecked items from 14,405 to 107. On the same checkout, the standalone partition comparison matched all 14 files in both runs. Its elapsed time fell from 6m45s to 1m23s and peak RSS from 2.65 GiB to 1.54 GiB.

With the narrower partition lookup, a full dry run took 26m25s. It emitted and compared all 176 mirrors and reported `first_generation_equal=true`.

A local run of the CI repair command with the narrower lookup took 2h27m44s from launch through verification. The fixture started with two stale Rust mirrors and seven stale generated crate headers. The first emission found the mirror drift. After installation and rebuild, the second emission reproduced all 176 mirrors, and the crate-boundary check found the seven headers. The repair installed the headers and rebuilt once more. The third emission reproduced all 176 mirrors, the transaction recorded `fixed_point_verdict=Reached`, and all nine repaired files matched the independently checked cutover tree byte for byte.

## Where the process lives

- [CLI schema](../../dag/gunbc/cli_dispatch_surface.dag) declares the commands and flags.
- [Heal workflow](../../dag/gunbc/heal_workflow.dag) owns the CI job that bootstraps and publishes a PR repair.
- [Regeneration model](../../src/v2/workflow/required_regen.dag) and [convergence transaction](../../src/v2/workflow/regen_convergence_transaction.dag) describe scope, generations and the evidence for an install.
- [Seed host](../../src/v1/stage0/src/required_regen_host.rs) performs filesystem, Cargo, compiler-subprocess and comparison operations.
