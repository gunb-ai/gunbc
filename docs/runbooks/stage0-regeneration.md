# Checking and repairing the stage0 mirrors

The seed's generated files (the stage0 Rust mirrors under `src/v1/stage0/src` and the seed-build artifacts) must be the output of the compiler built from the same checkout. `gunbc.heal_check` checks that and repairs it. The rules are in `.dag`; the seed supplies only `gunbc stage0 emit-generated` (one emission into a separate directory) and `gunbc stage0 normalize-rust` (the bounded rustfmt fixed point).

## Check

```sh
cargo build --release --bin gunbc
target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_check
```

The compiler must be the one at `target/release/gunbc`; a build redirected by `CARGO_TARGET_DIR` is not the one the check runs. The check emits into `target/heal-check/emitted/`, compares the roster and bytes with the tree, and writes nothing tracked. A fixed point exits 0 and writes `target/heal-check/report.txt`. Anything else exits 1 with one line per finding and its remedy:

- `MirrorDrifted`, `MirrorAdmitted`, `ArtifactDrifted`: the tree is behind its generator. Repair installs these.
- `EmittedNotCommitted`, `CommittedNotEmitted`, `EmittedShadowsHandMaintained`, `HandMaintainedUndeclaredDivergence`, `DivergenceDeclarationDissolved`, `DivergenceDeclarationUnproduced`, `HandMaintainedUnverifiable`, `ArtifactRefused`: an author decision. Repair refuses these.
- `NotEmittable`: the checkout's compiler could not emit. Fix the reported source first.

## Repair

```sh
target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair
git diff --stat
```

Repair writes the seed-build artifacts through their producers, installs the drifted and admitted mirrors, rebuilds `target/release/gunbc` and checks again, until a fixed point or `heal_repair_max_generations`. A change to the emitter can need a second generation, because the first emission was made by the compiler from before the change.

## In CI

The `heal` workflow (`gunbc.heal_workflow`) runs the same check on same-repository pull requests that touch a generation input. It holds read access only, pushes nothing and is not a required context: a red heal reports drift and refuses no merge. Repair is the author's, locally.
