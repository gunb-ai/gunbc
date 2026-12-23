#!/usr/bin/env bash
# Stub body that also exercises the on-slot guard, for the FIXTURE queue only (never the shared one).
# It never touches TURN_MARK -- the outer wall sweeps by that entry.
pf="${TURN_STUB_PIDS:-/dev/null}"
source /home/briansrls/.worktrees/gunbc/bold-dove-139-lane/toolchain_guard.sh
fifo_slot_guard bold-dove-139 "${TURN_STEP:-stub_step}" || { echo "guard refused (expected off-queue)"; exit 41; }
echo "guard accepted inside the fixture queue"
( trap '' TERM; sleep 400 ) & echo "ingroup-ignorer $!" > "$pf"
sleep 400 & echo "ingroup $!" >> "$pf"
set -m
( trap '' TERM; sleep 400 ) & echo "escapee $!" >> "$pf"
timeout 600 sleep 500 & echo "escapee $!" >> "$pf"
set +m
sleep 400
