#!/usr/bin/env bash
# T4 leg: the seed-growth JOIN ENTRY, run LOCALLY and DISCLOSED as local.
#
# Why local: the instrument's per-PR coverage claim lives in its own `main()`
# (dag/gunbc/instruments/seed_growth_change_population.dag, `fn main() -> ProcessExit`), which is not a claim
# label, so nothing serves it remotely; `gunbc run` entries are run locally, one heavy process at a time. This
# must therefore be disclosed as a local wet run in the PR body, next to the roster table it certifies.
#
# What it must show: the population the branch adds is enumerated (not counted) and either coverage is complete
# or the instrument refuses with its reason. It reads its base from gunbc.instruments' `gunbc_merge_target_ref`,
# so the merge base of the pushed head is what it measures -- run it only AFTER the land-time head is pushed.
#
# RUN AS (queued form, wall OUTSIDE the launcher):
#   heavy-fifo.sh bold-dove-139 T4 /home/briansrls/.worktrees/gunbc/turn-wall.sh 88 -- \
#     bash <lane>/turn_launcher.sh <lane>/t4_join.sh <lane>/t4_turn.log
# One heavy process at a time: never overlap this with T1/T2 in the same slot.
set -uo pipefail
WT=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge
LANE=/home/briansrls/.worktrees/gunbc/bold-dove-139-lane
INSTRUMENT=dag/gunbc/instruments/seed_growth_change_population.dag
# The caller-specified run form. If the shim refuses THIS argv, the refusal is the answer: report it verbatim,
# do not improvise another spelling. The help text is captured first so one correction can be made with evidence.
RUN_ARGS=${RUN_ARGS:-"$INSTRUMENT main"}
BIN=${BIN:-$WT/target/release/gunbc}
cd "$WT" || exit 1

clean_gate() {
  local dirty
  dirty=$(git status --porcelain)
  if [ -n "$dirty" ]; then printf 'clean_tree_gate: REFUSING, the checkout is dirty:\n%s\n' "$dirty"; exit 42; fi
  printf 'clean_tree_gate: git status --porcelain is empty\n'
}
echo "== identity of the binary that runs this (must be the cited head, built from it) =="
clean_gate
head=$(git rev-parse HEAD)
if [ ! -x "$BIN" ]; then
  echo "T4: REFUSING -- no binary at $BIN. Build it from $head first (T1), then re-run T4."
  exit 43
fi
ver=$("$BIN" --version 2>&1 | tr -d '\r')
printf 'binary --version: %s\nHEAD:             %s\n' "$ver" "$head"
case "$ver" in
  *dirty*) echo "T4: REFUSING -- the binary reports -dirty; a dirty intermediate may not certify a result"; exit 43 ;;
esac
[ "$ver" = "$head" ] || { echo "T4: REFUSING -- the binary is not a clean build of the head being certified"; exit 43; }
echo "binary sha256: $(sha256sum "$BIN" | cut -c1-16)"

echo "== argv spelling, captured before use =="
echo "ARGV: $BIN run --help"
timeout 120 "$BIN" run --help > "$LANE/t4_run_help.txt" 2>&1
echo "gunbc run --help rc=$? (a refusal here is reported verbatim, never routed around)"
tail -20 "$LANE/t4_run_help.txt"

echo "== the join entry (local wet run, one heavy process, argv logged) =="
echo "local attempt: host=$(hostname) boot_id=$(cat /proc/sys/kernel/random/boot_id) start=$(date -u +%FT%TZ) pid=$$"
echo "ARGV: $BIN run $RUN_ARGS"
timeout 2400 "$BIN" run $RUN_ARGS > "$LANE/t4_join_entry.txt" 2>&1
rc=$?
echo "gunbc run rc=$rc end=$(date -u +%FT%TZ)"
echo "== entry output (this is what the PR body quotes, disclosed as LOCAL) =="
cat "$LANE/t4_join_entry.txt"
echo "== the two lines the body must carry =="
grep -nE 'ENUMERATED RATHER THAN COUNTED|HOST REFUSED|SCAN REFUSED|UNATTRIBUTED|coverage|refus' "$LANE/t4_join_entry.txt" | head -20
echo "== re-check the tree gate before citing anything =="
clean_gate
echo "DISCLOSURE (paste next to the roster table in the PR body):"
echo "  join entry run LOCALLY (not served): argv \`$BIN run $RUN_ARGS\`, host $(hostname),"
echo "  start/end above, binary --version $ver with no -dirty, git status --porcelain empty at both ends."
exit "$rc"
