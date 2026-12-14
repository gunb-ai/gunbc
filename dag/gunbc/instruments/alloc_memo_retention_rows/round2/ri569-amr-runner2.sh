#!/usr/bin/env bash
# round 2: g_lc/r_lc with the tree-payload fix + counters; g_l13_memo_off twin.
set -u
OUT=/home/briansrls/.worktrees/gunbc/royal-ibex-569-memo/.scratch/amr_out2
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
    tries=$((tries+1)); if [ "$tries" -ge 60 ]; then echo "GATE_FAIL avail_kb=$avail_kb row=$1"; return 1; fi
    echo "GATE_WAIT avail_kb=$avail_kb row=$1 try=$tries"; sleep 60
  done
}
row() {
  local name="$1" bin="$2" tree="$3" fn="$4"; shift 4
  gate "$name" || { echo "SKIPPED $name"; return 1; }
  ( cd "$tree" && timeout 1800 "$bin" run --source-root dag --source-root src/v2 --source-root src/v1 --entry "$ENTRY" --function "$fn" "$@" ) > "$OUT/$name.txt" 2>&1
  echo "ROW $name rc=$? bin=$(sha256sum "$bin" | cut -c1-12) tree=$(git -C "$tree" rev-parse --short HEAD) host_oom_kill=$(awk '/^oom_kill /{print $2}' /proc/vmstat) cgroup_oom=$(awk '/oom_kill/{print $2}' /sys/fs/cgroup/memory.events 2>/dev/null || echo NA)"
}
row r_lc2  "$RED"   "$TREE_R" lc_route_exit
row g_lc2  "$GREEN" "$TREE_G" lc_route_exit
gate g_lc2_stats && { ( cd "$TREE_G" && GUNBC_ALLOC_MEMO_STATS=1 timeout 1800 "$GREEN" run --source-root dag --source-root src/v2 --source-root src/v1 --entry "$ENTRY" --function lc_route_exit ) > "$OUT/g_lc2_stats.txt" 2>&1; echo "ROW g_lc2_stats rc=$? env=GUNBC_ALLOC_MEMO_STATS=1 bin=$(sha256sum "$GREEN" | cut -c1-12) tree=$(git -C "$TREE_G" rev-parse --short HEAD)"; }
gate g_l13_memo_off_t && { ( cd "$TREE_G" && GUNBC_EVAL_MEMO=0 timeout 1800 "$GREEN" run --source-root dag --source-root src/v2 --source-root src/v1 --entry "$ENTRY" --function l13_bare_wf_exit ) > "$OUT/g_l13_memo_off_t.txt" 2>&1; echo "ROW g_l13_memo_off_t rc=$? env=GUNBC_EVAL_MEMO=0 bin=$(sha256sum "$GREEN" | cut -c1-12) tree=$(git -C "$TREE_G" rev-parse --short HEAD)"; }


echo CHAIN2_DONE_AMR
