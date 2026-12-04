# Checking and repairing the stage0 mirrors

The seed's generated files (the stage0 Rust mirrors under `src/v1/stage0/src` and the seed-build artifacts) must be the output of the compiler built from the same checkout. `gunbc.heal_check` checks that and repairs it. The rules are in `.dag`; the seed supplies only `gunbc stage0 emit-generated` (one emission into a separate directory) and `gunbc stage0 normalize-rust` (the bounded rustfmt fixed point).

## Check

```sh
cargo build --release --bin gunbc
target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_check
```

The compiler must be the one at `target/release/gunbc`; a build redirected by `CARGO_TARGET_DIR` is not the one the check runs, so build with `--target-dir target`. Each run creates its own directory `target/heal-check/run.XXXXXX/`, emits into `emitted/` inside it (`emit-generated` refuses a directory that already exists, so it never clears one), and compares the roster and bytes with the tree. It also reads the generated partition crate roots (`lib.rs`, `Cargo.toml`) through the read-only `gunbc stage0 emit-partition-crates`. It writes nothing tracked. A fixed point exits 0 and writes `report.txt` in the run's directory. Anything else exits 1 with one line per finding and its remedy:

- `MirrorDrifted`, `MirrorAdmitted`, `ArtifactDrifted`, `PartitionCrateDrifted`: the tree is behind its generator. Repair installs these.
- `EmittedNotCommitted`, `CommittedNotEmitted`, `EmittedShadowsHandMaintained`, `HandMaintainedUndeclaredDivergence`, `DivergenceDeclarationDissolved`, `DivergenceDeclarationUnproduced`, `HandMaintainedUnverifiable`, `ArtifactRefused`, `PartitionBoundaryUnverifiable`: an author decision, or a read the check could not complete. Repair refuses these.
- `NotEmittable`: the checkout's compiler could not emit. Fix the reported source first.

## Repair

```sh
target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair
git diff --stat
```

Each generation checks, and when every finding is repairable it writes the seed-build artifacts through their producers, installs the drifted and admitted mirrors (refusing a destination that is a symbolic link, not a regular file, or, for a new mirror, already present), writes the partition crate roots with `gunbc stage0 --wet emit-partition-crates`, and rebuilds `target/release/gunbc` into `target`. The next generation then runs in a fresh process of that rebuilt binary (`heal_repair_from --arg generation=N`), so the fixed-point verdict always comes from the compiler built from the tree it judges, never the one that existed before the writes. It stops at a fixed point or after `heal_repair_max_generations`.

## In CI

The `heal` workflow (`gunbc.heal_workflow`) runs the same check on same-repository pull requests that touch a generation input. It holds read access only, pushes nothing and is not a required context: a red heal reports drift and refuses no merge. Repair is the author's, locally.
