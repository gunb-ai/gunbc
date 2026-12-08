# sc611 repro a-f: executed run tables

## T1 - pre-final d0c6687208c (binary f13234046bb64ef410b280fee50748f79334c55be7ffe3074545e0374f3e25a0, tree_dirty=0,
## head d0c6687208c26cb36c09f24f089588efe280fb60). Executed; per-row values grepped from pf_sc611_repro_*.err logs.
a=8946 b=8946 c=8946 d=8946 e=0 f=8946  (variant diags 0 on all six; all EXECUTED, rc=2)

## T2 - 03f925df2c6, in-sequence a..f (binary 1f07e14312eb6655b109ac9d9d9cbc2ed77e0036213e9e2d50fb472929156eff,
## tree_dirty=0, head 03f925df2c6f019b31c492d4726094f1b530c845). Pre-hold; VOID as batch evidence, valid as data.
a=8954 b=8954 c=8954 d=8954 e=0 f=8954  (variant diags 0 on all six; all EXECUTED, rc=2)

## T3 - CONTAMINATION CONTROL: f alone, fresh invocation, no prior repro in the process, same binary 1f07e143,
## same tree 03f925df2c6 -> returned 8954, zero diags. Identical to T2-f: shared-default-output-dir contamination
## hypothesis is DEAD.

## T4 - CROSS TEST (the decisive one): same binary 1f07e143 (03f9 carry) over the d0c6687208c TREE (detached
## worktree, tree_dirty=0) -> f returned **8946**, zero diags. Same binary, two trees, two values: the +8 delta
## is CORPUS-driven (tree content), not carry-driven. Corpus diff between the trees: 15 added .dag
## (tailscale_tailnet_converge*, extdeps isc/tailscale, sk11 fixtures...), 2 deleted, 42 modified.

## Harness notes
- Separate ENTRY file per repro; no shared fixture module between a-f; harness copies the .dag into
  dag/gunbc/instruments/, runs `gunbc run --source-root dag --source-root src/v2 --entry <file> --function main`,
  then deletes it (tree_dirty back to 0 after each run; verified).
- No --output-dir passed (shared default); T3/T4 show it does not matter here.
- ulimit -v 12 GiB per run; host mem guard >= 64G at batch start (87G at run time).
