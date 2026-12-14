#!/usr/bin/env bash
# royal-ibex-569 amr chain 6: RSS-true pair on the route leg (fresh runner, corrected sampler).
cd /home/briansrls/.worktrees/gunbc/royal-ibex-569-memo || exit 9
GREEN=/tmp/ri569-green-target/release/gunbc
RED=/tmp/ri569-red-target/release/gunbc
OUT=.scratch/amr_out6
mkdir -p $OUT
gate() {
  while true; do
    A=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
    [ "$A" -ge 64000000 ] && { echo "GATE_OK avail_kb=$A"; return 0; }
    echo "GATE_WAIT avail_kb=$A"; sleep 60
  done
}
runleg() {
  local name=$1 fn=$2 bin=$3 envc=$4 cap=$5
  gate
  echo "MEMO_BEGIN name=$name bin=$bin env=$envc $(date -u +%FT%TZ)"
  local rc=124
  for a in 1 2; do
    [ $a -eq 2 ] && echo "RETRY name=$name $(date -u +%FT%TZ)"
    : > $OUT/${name}.rss
    ( while true; do
        for P in $(pgrep -u node -x gunbc); do
          R=$(awk '/VmRSS/{print $2}' /proc/$P/status 2>/dev/null)
          [ -n "$R" ] && [ "$R" -gt 50000 ] && echo "RSS6 name=$name pid=$P rss_kb=$R $(date -u +%T)" >> $OUT/${name}.rss
        done
        sleep 5
      done ) &
    local SAM=$!
    env $envc nice -n 10 timeout $cap "$bin" run --source-root dag --source-root src/v2 --source-root src/v1 \
      --entry dag/gunbc/instruments/alloc_memo_retention.dag --function "$fn" > $OUT/${name}.txt 2>&1
    rc=$?
    kill $SAM 2>/dev/null; wait $SAM 2>/dev/null
    [ $rc -eq 0 ] && break
  done
  echo "ROW6 name=$name fn=$fn rc=$( [ $rc -eq 0 ] && echo ok || echo fail$rc ) cap=$cap sha256=$(sha256sum "$bin" | awk '{print $1}') head=$(git rev-parse HEAD) avail_kb=$A oom_host=$(awk '/oom_kill/{print $2}' /proc/vmstat) oom_cgroup=$(awk '/oom_kill/{print $2}' /sys/fs/cgroup/memory.events 2>/dev/null) $(date -u +%FT%TZ)"
}
runleg r_lc2_rss lc_route_exit "$RED" "GUNBC_EVAL_MEMO=1" 5400
runleg g_lc2_rss lc_route_exit "$GREEN" "GUNBC_EVAL_MEMO=1" 5400
runleg g_l13_mo_rss l13_bare_wf_exit "$GREEN" "GUNBC_EVAL_MEMO=0" 1800
echo "ALL_DONE6 $(date -u +%FT%TZ)"
