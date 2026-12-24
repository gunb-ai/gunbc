#!/usr/bin/env bash
# turn0-sc611-check.sh -- its own turn for manager msg_c885018c point 4: cargo check --tests of the crate v1-compiler
# at the merged checkpoint, private target dir, BEFORE the heal turn. Red = stop, no heal.
# Split from turn 1 by the manager's own allowance ("if the check of 4 doesn't fit, say so and it gets a turn of its own"):
# cold check + cold build + one heal generation do not fit under the 88-minute wall together.
# Launch (manager's queue route (b), detached, absolute paths; turn-wall-v2 owns TURN_MARK, this script NEVER sets it):
#   cd /home/briansrls/.worktrees/gunbc && ./heavy-gate.sh && setsid nohup ./heavy-fifo.sh still-crab-611 turn0_sc611_<RUN_TAG> \
#     /home/briansrls/.worktrees/gunbc/turn-wall-v2.sh 88 -- env -u CARGO_TARGET_DIR bash /home/briansrls/.worktrees/gunbc/still-crab-611-inbox/turn0-sc611-check.sh <CHECKPOINT> <RUN_TAG>
set -euo pipefail
IDLINE="turn0-sc611-check still-crab-611"
say(){ echo "$IDLINE $*"; }
fail(){ say "VERDICT=$1"; exit "${2:-1}"; }
trap 'say "FAIL:UNEXPECTED:rc=$?:line=$LINENO"' ERR

WT=/home/briansrls/.worktrees/gunbc/sc611-fix2b
E=/home/briansrls/.worktrees/gunbc/still-crab-611-evidence
LOCKDIR=/home/briansrls/.worktrees/gunbc
BR=session/still-crab-611-fix2-carrier-retirement
CHECKPOINT=${1:?usage: turn0-sc611-check.sh CHECKPOINT_SHA RUN_TAG}
RUN_TAG=${2:?usage: turn0-sc611-check.sh CHECKPOINT_SHA RUN_TAG}
T0=$(date +%s)
[[ $CHECKPOINT =~ ^[0-9a-f]{40}$ ]] || fail "FAIL:PRE:CHECKPOINT-NOT-HEX" 3
say "CHECKPOINT=$CHECKPOINT"
LOG=$LOCKDIR/still-crab-611-legs/turn0_$RUN_TAG; mkdir -p "$LOG"
FRESH=$E/turn0-$RUN_TAG/check-target; mkdir -p "$(dirname "$FRESH")"
[ ! -d "$FRESH" ] || fail "FAIL:PRE:FRESH-TARGET-EXISTS" 5

# --- heavy ownership guard ---
OWN=$(grep -h "still-crab-611 | turn0_sc611_$RUN_TAG" $LOCKDIR/.heavy-lock.owner* 2>/dev/null | head -1 || true)
[ -n "$OWN" ] || fail "FAIL:GUARD:OWNER-FILE-NOT-NAME-US" 7
TICK=$(printf '%s' "$OWN" | sed -n 's/.*| ticket \([0-9][0-9]*\) | slot .*/\1/p' || true)
[ -n "$TICK" ] || fail "FAIL:GUARD:OWNER-LINE-NO-TICKET" 7
RUNF=$LOCKDIR/.heavy-queue/run-$(printf '%010d' "$TICK")
[ -e "$RUNF" ] || fail "FAIL:GUARD:RUNFILE-MISSING" 7
AGE=$(( $(date +%s) - $(stat -c %Y "$RUNF") )); [ "$AGE" -le 90 ] || fail "FAIL:GUARD:RUNFILE-HEARTBEAT-STALE" 7
say "IN-QUEUE-GUARD OK ticket=$TICK age=${AGE}s"

# --- preconditions ---
git -C $WT cat-file -e "$CHECKPOINT^{commit}" || fail "FAIL:PRE:CHECKPOINT-NOT-COMMIT" 4
[ "$(git -C $WT rev-parse "$BR")" = "$CHECKPOINT" ] || fail "FAIL:PRE:BR-NOT-CHECKPOINT" 4
git -C $WT checkout -q --detach "$CHECKPOINT" || fail "FAIL:PRE:CHECKOUT" 4
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:PRE:WT-DIRTY" 4; } || true
! git -C $WT grep -q 'keyed_import_facts:' -- src/v1/04_infer.dag || fail "FAIL:PRE:KEYED-ROW-STILL-IN-DAG" 4
! git -C $WT grep -q 'program_import_facts' -- src/v1/stage0/src/cli_run/demand_acquire.rs || fail "FAIL:PRE:HANDWRITTEN-STILL-SETS-CARRIER" 4
# the four test calls must carry single trailing vectors (the carrier argument dropped), not adjacent duplicates
! grep -Pzoq 'Rc::new\(im::Vector::new\(\)\),\n\s*Rc::new\(im::Vector::new\(\)\),' \
    "$WT/src/v1/stage0/src/cli_run/demanded_typecheck_equivalence.rs" || fail "FAIL:PRE:FOUR-CALLS-NOT-DROPPED" 4

# --- the check itself: cargo check --tests of v1-compiler, cold private target, cap 4500 s ---
export RUSTC_WRAPPER= CTRL_BUILD_BYPASS_SHIMS=1 CARGO_TARGET_DIR="$FRESH"
tc=$(grep -m1 '^channel' "$WT/rust-toolchain.toml" | cut -d'"' -f2)
[ "$tc" = "1.93.0" ] || fail "FAIL:SEED:CHANNEL-$tc" 6
case "$(cd "$WT" && rustc --version)" in "rustc $tc "*) ;; *) fail "FAIL:SEED:RUSTC" 6 ;; esac
say "STEP-CHECK cargo check -p v1-compiler --tests cold fresh-target=$FRESH cap=4500s"
( cd "$WT" && timeout 4500 cargo check --tests -p v1-compiler ) > "$LOG/check.log" 2>&1 \
  && RC=0 || RC=$?
if [ "$RC" != 0 ]; then
  say "CHECK-RED rc=$RC -- errors:"; grep -E '^error' "$LOG/check.log" | head -20
  cp "$LOG/check.log" "$LOCKDIR/still-crab-611-legs/check-red-turn0-$RUN_TAG.log"
  fail "CHECK-RED (log saved; no heal; send to manager)" 11
fi
grep -qE 'Finished .*v1-compiler|check\[..*\] .*(dev|release)' "$LOG/check.log" || tail -3 "$LOG/check.log"
say "VERDICT=CHECK-OK checkpoint=$CHECKPOINT log=$LOG/check.log"
