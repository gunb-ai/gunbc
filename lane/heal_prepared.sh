#!/usr/bin/env bash
# Heal-binary identity, in the shape the amended rule requires (fierce-dove-781 via keen-otter-775,
# 2026-12-22T04:20Z). Usage: heal_prepared.sh pre|post
#
#  pre  -- immediately BEFORE heal_repair. The tree must be clean, so the binary is a clean build of the head
#         (which after a merge IS the main commit merged into the head). Records the binary's sha256 and
#         --version at $W/target/release/gunbc. Refuses if --version carries -dirty.
#  post -- immediately BEFORE heal_check, AFTER the repair has been COMMITTED. heal_repair leaves that path
#         holding a -dirty intermediate by design (heal_repair_emitted writes the generated files, then
#         heal_rebuild_compiler cargo-builds the UNCOMMITTED tree at the next generation). That intermediate
#         certifies nothing and must never seed a later turn. So: require a clean tree, rebuild the committed
#         head fresh, and run heal_check with that build until FixedPoint.
#
# A sibling CARGO_TARGET_DIR is not enough for heal at all: heal_fresh_process_command spawns gunbc_program(),
# the RELATIVE target/release/gunbc of the checkout.
set -uo pipefail
mode="${1:-}"
STEP="${2:-heal}"
case "$mode" in pre|post) : ;; *) echo "usage: heal_prepared.sh pre|post" >&2; exit 2 ;; esac
W=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge
export CARGO_TARGET_DIR="$W/target"
unset RUSTC_WRAPPER
source /home/briansrls/.worktrees/gunbc/bold-dove-139-lane/toolchain_guard.sh
clean_tree_gate "$W" || exit 41
fifo_slot_guard bold-dove-139 "$STEP" || exit 41
toolchain_guard "$W" || exit 43

head=$(git rev-parse HEAD)
dirty=$(git status --porcelain | wc -l)
echo "heal_prepared: mode=$mode head=$head dirty_lines=$dirty target=$CARGO_TARGET_DIR"
if [ "$dirty" -ne 0 ]; then
  echo "heal_prepared: $dirty uncommitted lines -- a build here would be -dirty and would certify nothing" >&2
  [ "$mode" = post ] && echo "heal_prepared: commit what heal_repair wrote before running heal_check" >&2
  exit 44
fi

time cargo build --release -p v1-compiler --bin gunbc 2>&1 | tail -15
rc=${PIPESTATUS[0]}
[ "$rc" = 0 ] || { echo "heal_prepared: build failed rc=$rc, refusing to heal" >&2; exit 45; }

bin="$W/target/release/gunbc"
[ -x "$bin" ] || { echo "heal_prepared: no binary at $bin" >&2; exit 46; }
ver="$("$bin" --version 2>&1)"
sum=$(sha256sum "$bin" | cut -d' ' -f1)
echo "heal_prepared: $bin --version -> $ver"
echo "heal_prepared: $bin sha256 -> $sum"
case "$ver" in
  *-dirty*) echo "heal_prepared: -dirty binary at the heal path, refusing (this is how a stale -dirty emitter seeds a later turn)" >&2; exit 47 ;;
esac
case "$ver" in
  *"$head"*) : ;;
  *) echo "heal_prepared: the binary does not report the head being healed, refusing" >&2; exit 48 ;;
esac
if [ "$mode" = pre ]; then
  echo "heal_prepared: ok -- heal_repair may run from $W on this binary"
else
  echo "heal_prepared: ok -- heal_check runs on THIS build of the committed head; iterate to FixedPoint, one repair round only on drift"
fi
