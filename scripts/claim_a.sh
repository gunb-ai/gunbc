#!/bin/bash
# #17519 PR A claim set: the seven named roster identities, their controls, and
# the bare-roster admission pairs. Run from the worktree root after building the
# head binary (scripts/heal_a.sh does the build+install). Rows go to the log path
# given as $1; each cell prints RC and rows; evidence banks the log with its sha.
cd /home/briansrls/.worktrees/gunbc/neat-pike-903
export GITHUB_SHA=$(git rev-parse HEAD)
export CARGO_HOME=$HOME/.cargo
export PATH=/opt/cargo/bin:/usr/bin:/bin
export TMPDIR=/session-home/neat-pike-903/tmp
export CARGO_BUILD_JOBS=2
export MALLOC_ARENA_MAX=2
export CARGO_TARGET_DIR=/session-home/neat-pike-903/claim-fixtures-target
unset RUSTC_WRAPPER
LOG=${1:-/session-home/neat-pike-903/tmp/claim_a.log}
: > "$LOG"
for op in collection_roster_named_identity collection_concat_realization collection_count_realization kernel_op_declaration_import infer_fold_member_instance infer_arm_close_witness ambient_deletion_pair ambient_inhabittance roster_primitive_over_closure_params string_template_unlowered fold_encoding function_value_type collection_callback_realization; do
  echo "=== CLAIM $op ===" >> "$LOG"
  timeout 4800 ./target/release/gunbc test //v2/test/claim/compiler/$op:all >> "$LOG" 2>&1
  echo "RC=$? $op" >> "$LOG"
done
echo "ALL DONE" >> "$LOG"
