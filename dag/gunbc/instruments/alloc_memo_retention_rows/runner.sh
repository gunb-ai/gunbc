#!/usr/bin/env bash
# royal-ibex-569 #17984 RED/GREEN legs. Serial, gated, one process per leg.
set -u
OUT=/home/briansrls/.worktrees/gunbc/royal-ibex-569-memo/.scratch/amr_out
mkdir -p "$OUT"
RED=/tmp/ri569-red-target/release/gunbc
GREEN=/tmp/ri569-green-target/release/gunbc
TREE_R=/home/briansrls/.worktrees/gunbc/royal-ibex-569-redctrl
TREE_G=/home/briansrls/.worktrees/gunbc/royal-ibex-569-memo
ENTRY=dag/gunbc/instruments/alloc_memo_retention.dag
export HOME=/tmp/ri569-home
gate() {
  local avail_kb tries=0
  while :; do
    avail_kb=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
    if [ "$avail_kb" -ge 64000000 ]; then
      echo "GATE_OK avail_kb=$avail_kb row=$1 host_oom_kill=$(awk '/^oom_kill /{print $2}' /proc/vmstat) cgroup_mem_events=$(tr '\n' ' ' < /sys/fs/cgroup/memory.events | head -c 200)"
      return 0
    fi
    tries=$((tries+1))
    if [ "$tries" -ge 30 ]; then echo "GATE_FAIL avail_kb=$avail_kb row=$1"; return 1; fi
    echo "GATE_WAIT avail_kb=$avail_kb row=$1 try=$tries"; sleep 60
  done
}
run_leg() {
  local row="$1" bin="$2" tree="$3" fn="$4"; shift 4
  gate "$row" || { echo "SKIPPED $row"; return 1; }
  ( cd "$tree" && timeout 1800 "$bin" run --source-root dag --source-root src/v2 --source-root src/v1 --entry "$ENTRY" --function "$fn" "$@" ) > "$OUT/$row.txt" 2>&1
  echo "ROW $row rc=$? bin=$(sha256sum "$bin" | cut -c1-12) tree=$(git -C "$tree" rev-parse --short HEAD) host_oom_kill=$(awk '/^oom_kill /{print $2}' /proc/vmstat) cgroup_oom=$(awk '/oom_kill /{print $2}' <(grep -E '^oom_kill ' /sys/fs/cgroup/memory.events 2>/dev/null || echo 'oom_kill NA'))"
}
run_leg r_la   "$RED"   "$TREE_R" la_control_exit
run_leg r_l13  "$RED"   "$TREE_R" l13_bare_wf_exit
gate r_l13_memo_off && { ( cd "$TREE_R" && GUNBC_EVAL_MEMO=0 timeout 1800 "$RED" run --source-root dag --source-root src/v2 --source-root src/v1 --entry "$ENTRY" --function l13_bare_wf_exit ) > "$OUT/r_l13_memo_off.txt" 2>&1; echo "ROW r_l13_memo_off rc=$? env=GUNBC_EVAL_MEMO=0 bin=$(sha256sum "$RED" | cut -c1-12) tree=$(git -C "$TREE_R" rev-parse --short HEAD) host_oom_kill=$(awk '/^oom_kill /{print $2}' /proc/vmstat)"; }
run_leg r_lc   "$RED"   "$TREE_R" lc_route_exit
run_leg g_la   "$GREEN" "$TREE_G" la_control_exit
run_leg g_l13  "$GREEN" "$TREE_G" l13_bare_wf_exit
run_leg g_lc   "$GREEN" "$TREE_G" lc_route_exit
echo CHAIN_DONE_AMR
