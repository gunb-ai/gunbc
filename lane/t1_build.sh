#!/usr/bin/env bash
# T1 leg: build the gunbc client from the merged PR tree into a private target, then read back
# --version so any later citation is backed by an exact sha with no -dirty suffix.
# RUN AS (queued form; the wall is OUTSIDE the launcher, heavy-fifo holds the slot):
#   heavy-fifo.sh bold-dove-139 T1_build /home/briansrls/.worktrees/gunbc/turn-wall.sh 88 -- \
#     bash <lane>/turn_launcher.sh <lane>/t1_build.sh <lane>/t1_turn.log
# START IT DETACHED FROM THE TOOL CALL (nohup ... > turn.log 2>&1 &), then poll the log: a tool-call cap that kills
# the launcher kills the wall, and nothing sweeps. If that happens, sweep by the mark= on the log's first line.
set -uo pipefail
# CARGO_TARGET_DIR is the CHECKOUT's own target/, not a sibling directory: heal_check's heal_fresh_process_command
# spawns gunbc.heal_cli's gunbc_program(), which is the RELATIVE path target/release/gunbc in the checkout -- a
# binary anywhere else is invisible to heal, and a stale one there regenerates mirrors back to its own old
# emitter (gunbc.recurring_failure_mode::a_required_regen_round_repairs_the_tree_back_to_its_own_stale_emitter).
WT=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge
# The launcher exports the private CARGO_TARGET_DIR for the whole turn; this body never changes it. It only
# asserts it is the CHECKOUT's own target/: heal_check's heal_fresh_process_command spawns gunbc.gunbc_cli_command::
# gunbc_program(), the RELATIVE path target/release/gunbc in the checkout, so a binary anywhere else is invisible
# to heal, and a stale one there repairs the tree back to its own old emitter
# (gunbc.recurring_failure_mode::a_required_regen_round_repairs_the_tree_back_to_its_own_stale_emitter).
want="$WT/target"
if [ "${CARGO_TARGET_DIR:-}" != "$want" ]; then
  echo "t1: REFUSING, CARGO_TARGET_DIR=${CARGO_TARGET_DIR:-<unset>} is not $want" >&2; exit 43
fi
if [ -n "${RUSTC_WRAPPER:-}" ]; then echo "t1: REFUSING, RUSTC_WRAPPER is set" >&2; exit 43; fi
source /home/briansrls/.worktrees/gunbc/bold-dove-139-lane/toolchain_guard.sh
clean_tree_gate /home/briansrls/.worktrees/gunbc/bold-dove-139-merge || exit 42
fifo_slot_guard bold-dove-139 T1_build || exit 41
toolchain_guard "$WT" || exit 43
echo "T1 start=$(date -u +%FT%TZ) head=$(git rev-parse HEAD) tree=$(git rev-parse HEAD^{tree}) dirty_lines=$(git status --porcelain | wc -l) target=$CARGO_TARGET_DIR"
echo "--- cargo build --release -p v1-compiler --bin gunbc"
time cargo build --release -p v1-compiler --bin gunbc 2>&1 | tail -25
rc=${PIPESTATUS[0]}
echo "build rc=$rc end=$(date -u +%FT%TZ)"
# Citing a build means citing a BINARY. Tickets 1161/1169/1175/1183 were voided for exactly this: each ran a stale
# binary after a failed build. Printing --version is a read-back; this asserts it, so a stale or dirty binary cannot
# reach a citation.
assert_binary_identity() {
  local bin="$1" head="$2" ver
  ver=$("$bin" --version 2>&1) || { echo "t1: REFUSING, --version failed: $ver" >&2; return 46; }
  case "$ver" in
    *dirty*) echo "t1: REFUSING, --version carries -dirty: $ver" >&2; return 46 ;;
  esac
  local short="${head:0:9}"
  case "$ver" in
    *"$head"*|*"$short"*) : ;;
    *) echo "t1: REFUSING, --version [$ver] names neither HEAD $head nor $short" >&2; return 46 ;;
  esac
  echo "identity ok: --version [$ver] matches HEAD ${head:0:9}, no -dirty"
}
if [ -x "$CARGO_TARGET_DIR/release/gunbc" ]; then
  echo "--- version read-back (exact sha, no -dirty) and binary sha256 for the heal rule"
  "$CARGO_TARGET_DIR/release/gunbc" --version
  sha256sum "$CARGO_TARGET_DIR/release/gunbc"
  assert_binary_identity "$CARGO_TARGET_DIR/release/gunbc" "$(git rev-parse HEAD)" || exit 46
  echo "--- gunbc test help (argv logged, no dispatch)"
  "$CARGO_TARGET_DIR/release/gunbc" test --help 2>&1 | head -40
else
  echo "t1: REFUSING, no binary at $CARGO_TARGET_DIR/release/gunbc after build rc=$rc" >&2
  exit 47
fi
# A build that dirties the tree invalidates the citation: the tree I built is not the tree I am citing.
post=$(git status --porcelain)
if [ -n "$post" ]; then
  echo "t1: REFUSING, the build dirtied the tree -- cite nothing from this binary:" >&2
  printf '%s\n' "$post" | sed 's/^/   /' >&2
  exit 45
fi
echo "t1: tree still clean after the build; head=$(git rev-parse HEAD) tree=$(git rev-parse 'HEAD^{tree}')"
exit "$rc"
