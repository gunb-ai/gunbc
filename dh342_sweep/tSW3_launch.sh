#!/usr/bin/env bash
# Launcher SW3 (batch-1 resolve turn). Usage: tSW3_launch.sh <SW3>. Pattern mirrors the
# GO'd tSW1_launch.sh: sha-verified leg vs published table, one gate attempt, fifo turn
# under turn-wall 88m, launcher-side sweep, comm-only pgid readback, no survivors block.
EV=/home/briansrls/.worktrees/gunbc/deep-hawk-342-evidence
SHAS="$EV/dh342_tSW3_shas.txt"
echo "TURN_WALL step=${1:-unknown} wall=88m kill_after=60s turn_start=$(date -u +%Y-%m-%dT%H:%M:%SZ)"
TW_SHA=$(awk '$2=="turn-wall.sh" {print $1}' "$SHAS")
TW_ACT=$(timeout 10 sha256sum /home/briansrls/.worktrees/gunbc/turn-wall.sh 2>/dev/null | cut -d' ' -f1) || TW_ACT=""
if [ -n "$TW_SHA" ] && [ "$TW_ACT" != "$TW_SHA" ]; then echo "TW_ABORT sha_mismatch actual=$TW_ACT expected=$TW_SHA"; exit 29; fi
echo "TW_VERIFIED sha256=$TW_ACT"
STEP=$1
case "$STEP" in
  SW3) SCRIPT=tSW3_batch1.sh; LABEL=SW3-batch1-resolve ;;
  *) echo "LAUNCH_ABORT unknown_step=$STEP"; exit 2 ;;
esac
SW3_W="$EV/scratch/resolve_wt"
SW3_PIN="$EV/dh342_SW3_pin.txt"
[ -s "$SW3_PIN" ] || { echo "LAUNCH_ABORT pin_file_missing_or_empty path=$SW3_PIN"; exit 4; }
EXPECTED_HEAD=$(head -1 "$SW3_PIN" | tr -d '[:space:]')
case "$EXPECTED_HEAD" in
  *[!0-9a-f]*|"") echo "LAUNCH_ABORT pin_not_40hex value=$EXPECTED_HEAD"; exit 4 ;;
esac
[ ${#EXPECTED_HEAD} -eq 40 ] || { echo "LAUNCH_ABORT pin_length_ne_40 len=${#EXPECTED_HEAD} value=$EXPECTED_HEAD"; exit 4; }
[ -d "$SW3_W" ] || { echo "LAUNCH_ABORT worktree_missing path=$SW3_W (hand-create locked worktree first)"; exit 4; }
export STEP_LABEL="$LABEL" EXPECTED_HEAD W="$SW3_W" EV
echo "LAUNCHER_ENV step_label=$STEP_LABEL expected_head=$EXPECTED_HEAD pin=$SW3_PIN w=$SW3_W ev=$EV"
EXPECT=$(awk -v s="$SCRIPT" '$2==s {print $1}' "$SHAS")
[ -n "$EXPECT" ] || { echo "LAUNCH_ABORT no_published_sha for=$SCRIPT"; exit 3; }
unset CARGO_TARGET_DIR  # poisoned container default; leg exports its own private TD
echo "LAUNCHER_CARGO_TARGET_DIR step=$STEP value=${CARGO_TARGET_DIR:-<unset>} $(date -u +%H:%M:%SZ)"
actual=$(sha256sum "$EV/$SCRIPT" | cut -d' ' -f1)
if [[ "$actual" != "$EXPECT" ]]; then echo "LAUNCH_ABORT sha_mismatch actual=$actual expected=$EXPECT"; exit 25; fi
echo "LAUNCH_SCRIPT_VERIFIED step=$STEP sha256=$actual $(date -u +%H:%M:%SZ)"
/home/briansrls/.worktrees/gunbc/heavy-gate.sh || { rc=$?; echo "GATE_REFUSED rc=$rc $(date -u +%H:%M:%SZ)"; exit "$rc"; }
echo "GATE_PASSED $(date -u +%H:%M:%SZ)"
TURN_START_EPOCH=$(date +%s)
export TURN_MARK="turn-deep-hawk-342-${STEP:-step}-$TURN_START_EPOCH-$$"
echo "TURN_MARK_EXPORTED value=$TURN_MARK $(date -u +%H:%M:%SZ)"
bash /home/briansrls/.worktrees/gunbc/heavy-fifo.sh deep-hawk-342 "$LABEL" bash /home/briansrls/.worktrees/gunbc/turn-wall.sh 88 -- bash "$EV/$SCRIPT" > "$EV/logs/leg_tSW3.part" 2>&1
rc=$?
cat "$EV/logs/leg_tSW3.part" >> "$EV/logs/leg_tSW3.out" 2>/dev/null || true
echo "TURN_RETURNED rc=$rc $(date -u +%H:%M:%SZ)"
SWEEP_SHA=$(awk '$2=="launcher_sweep.sh" {print $1}' "$SHAS")
SWEEP_ACT=$(timeout 10 sha256sum "$EV/launcher_sweep.sh" 2>/dev/null | cut -d' ' -f1) || SWEEP_ACT=""
if [ -z "$SWEEP_ACT" ]; then echo "SWEEP_HASH_SKIPPED busy_or_missing sweep still runs; verify before the turn"; fi
if [ -n "$SWEEP_SHA" ] && [ "$SWEEP_ACT" != "$SWEEP_SHA" ]; then
  echo "SWEEP_ABORT sha_mismatch actual=$SWEEP_ACT expected=$SWEEP_SHA"
else
  env -u TURN_MARK timeout --kill-after=10 120 bash "$EV/launcher_sweep.sh" "$STEP" "$TURN_START_EPOCH" "${TURN_MARK:-}" 2>&1 </dev/null | sed 's/^/SWEEP| /'
fi
pg=$(ps -o pgid= -p $$ 2>/dev/null | tr -d " " || echo none)
echo "LAUNCHER_PGID_RECORDED=$pg"
[[ "$pg" =~ ^[0-9]+$ ]] && {
  left=$(ps -eo pid,pgid,comm | awk -v p="$pg" '$2==p' | head -10)
  echo "LAUNCHER_PG_READBACK pgid=$pg left_lines=$(printf '%s' "$left" | grep -c . || true)"
  [[ -n "$left" ]] && printf '%s\n' "$left"
}
say(){ printf "LAUNCHER| %s\n" "$*"; }
say "SURVIVORS_BLOCK_REMOVED per manager rule: other processes cmdlines are never printed on the shared uid"
exit "$rc"
