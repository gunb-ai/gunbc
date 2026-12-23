#!/usr/bin/env bash
# Inside a heavy turn. The wall is OUTSIDE this script, supplied by the queue invocation:
#
#   heavy-fifo.sh bold-dove-139 <step> /home/briansrls/.worktrees/gunbc/turn-wall.sh 88 -- \
#       bash /home/briansrls/.worktrees/gunbc/bold-dove-139-lane/turn_launcher.sh <body.sh> <turn_log> [stub_pidfile]
#
# Why outside: a launcher that exits or errors before starting its own wall would run unbounded, so the bound is
# applied by the queue before anything of mine executes. This script therefore starts NO wall and NEVER touches
# TURN_MARK (turn-wall.sh sweeps by it; a body that overwrites it blinds the sweep -- found=[] left=[] while the
# children are alive). It only: guards the turn, prints the turn's identity line, runs the body as a child, and
# reports the body's rc. The wall's found/left line lands in the same ticket log after this exits; check it with
# wall_log_check.sh (the two-sided assertion over the wall's own output lives there).
set -u
body="${1:-}"; logf="${2:-}"; pidfile="${3:-}"
[ -n "$body" ] && [ -n "$logf" ] || { echo "usage: turn_launcher.sh <body.sh> <turn_log> [stub_pidfile]" >&2; exit 2; }
LANE=/home/briansrls/.worktrees/gunbc/bold-dove-139-lane
STEP="${TURN_STEP:-$(basename "$body" .sh)}"

source "$LANE/toolchain_guard.sh"
fifo_slot_guard bold-dove-139 "$STEP" || exit 41

# Private build target for the whole turn. The gunbc shim runs only a build whose carried build slice
# matches this checkout, and the shared /cargo-target belongs to other sessions -- so the turn exports its
# own, never /cargo-target, and leaves RUSTC_WRAPPER empty (a wrapper would change what a "build" means).
# CARGO_HOME and RUSTUP_HOME stay unset here on purpose.
WT=${TURN_WT:-/home/briansrls/.worktrees/gunbc/bold-dove-139-merge}
# Never inherit a target dir that is outside the worktrees: this shell arrives with CARGO_TARGET_DIR=/cargo-target,
# and `${VAR:-default}` would have kept it and handed every body a shared target.
case "${CARGO_TARGET_DIR:-}" in
  ""|/cargo-target|/*) case "${CARGO_TARGET_DIR:-}" in
        /home/briansrls/.worktrees/*) : ;;
        *) [ -n "${CARGO_TARGET_DIR:-}" ] && echo "turn_launcher: overriding inherited CARGO_TARGET_DIR=$CARGO_TARGET_DIR" >&2
           CARGO_TARGET_DIR="$WT/target" ;;
     esac ;;
esac
export CARGO_TARGET_DIR="${CARGO_TARGET_DIR:-$WT/target}"
export RUSTC_WRAPPER=""
case "$CARGO_TARGET_DIR" in
  ""|/cargo-target|/cargo-target/*)
    echo "turn_launcher: REFUSING, CARGO_TARGET_DIR=$CARGO_TARGET_DIR is not private" >&2; exit 43 ;;
esac
case "$CARGO_TARGET_DIR" in
  /home/briansrls/.worktrees/*) ;;
  *) echo "turn_launcher: REFUSING, CARGO_TARGET_DIR=$CARGO_TARGET_DIR is outside the worktrees" >&2; exit 43 ;;
esac

cgprocs=/sys/fs/cgroup/cgroup.procs; cgmax=/sys/fs/cgroup/pids.max
[ -f "$cgprocs" ] || { cgprocs=/sys/fs/cgroup/pids/cgroup.procs; cgmax=/sys/fs/cgroup/pids.max; }
cur=$(wc -l < "$cgprocs" 2>/dev/null); max=$(cat "$cgmax" 2>/dev/null)
if [ "${cur:-0}" -gt 1000 ]; then
  echo "process guard: cgroup pids ${cur} of ${max:-?} exceeds 1000, not starting the body" >&2
  exit 42
fi

echo "TURN START step=$STEP body=$body launcher_pid=$$ cargo_target_dir=$CARGO_TARGET_DIR rustc_wrapper=${RUSTC_WRAPPER:-<empty>} cgroup_pids_current=${cur:-?} cgroup_pids_max=${max:-?} turn_mark=${TURN_MARK:-<absent: nothing will sweep>} turn_start=$(date -u +%FT%TZ) turn_start_epoch=$(date +%s)"
TURN_STUB_PIDS="$pidfile" bash "$body" >>"$logf" 2>&1
rc=$?
after=$(wc -l < "$cgprocs" 2>/dev/null)
echo "TURN BODY DONE step=$STEP rc=$rc end=$(date -u +%FT%TZ) end_epoch=$(date +%s) cgroup_pids_after=${after:-?} -- the wall sweeps now; read its line with wall_log_check.sh"
exit "$rc"
