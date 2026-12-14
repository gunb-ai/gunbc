#!/usr/bin/env bash
# royal-ibex-569 amr chain 3: head legs after scalar-store rule. Boot 4c3519c4.
cd /home/briansrls/.worktrees/gunbc/royal-ibex-569-memo || exit 9
GREEN=/tmp/ri569-green-target/release/gunbc
OUT=.scratch/amr_out2
mkdir -p $OUT
gate() {
  while true; do
    A=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
    if [ "$A" -ge 64000000 ]; then echo "GATE_OK avail_kb=$A"; return 0; fi
    echo "GATE_WAIT avail_kb=$A"
    sleep 60
  done
}
runleg() { # name fn binary envcap cap
  local name=$1 fn=$2 bin=$3 envc=$4 cap=$5
  gate
  echo "MEMO_BEGIN name=$name bin=$bin $(date -u +%FT%TZ)"
  local rc=124
  for a in 1 2; do
    [ $a -eq 2 ] && echo "RETRY name=$name $(date -u +%FT%TZ)"
    env $envc nice -n 10 timeout $cap "$bin" run --source-root dag --source-root src/v2 --source-root src/v1 \
      --entry dag/gunbc/instruments/alloc_memo_retention.dag --function "$fn" > $OUT/${name}.txt 2>&1
    rc=$?
    [ $rc -eq 0 ] && break
  done
  echo "ROW name=$name fn=$fn rc=$( [ $rc -eq 0 ] && echo ok || echo fail$rc ) cap=$cap sha256=$(sha256sum "$bin" | awk '{print $1}') head=$(git rev-parse HEAD) avail_kb=$A oom_host=$(awk '/oom_kill/{print $2}' /proc/vmstat) oom_cgroup=$(awk '/oom_kill/{print $2}' /sys/fs/cgroup/memory.events 2>/dev/null) $(date -u +%FT%TZ)"
}
runleg g_lc2 lc_route_exit "$GREEN" "GUNBC_EVAL_MEMO=1" 5400
runleg g_lc2_stats lc_route_exit "$GREEN GUNBC_ALLOC_MEMO_STATS=1" 5400
runleg g_l13_memo_off_t l13_bare_wf_exit "$GREEN GUNBC_EVAL_MEMO=0" 1800
echo "ALL_DONE $(date -u +%FT%TZ)"
