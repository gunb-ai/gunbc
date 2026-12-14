#!/usr/bin/env bash
# royal-ibex-569 chain13: clean paired WALL only (head d7bda45a95eb vs current-main twin 250adb3662de).
set -u
OUT="/home/briansrls/.worktrees/gunbc/royal-ibex-569-memopr2/.scratch/amr_out14"
BIN_GREEN="/tmp/ri569-head2-target/release/gunbc"
BIN_MAIN="/tmp/ri569-main2-target/release/gunbc"
TREE="/home/briansrls/.worktrees/gunbc/royal-ibex-569-memopr2"
mkdir -p "$OUT"
echo "CHAIN14 pid=$$ start=$(date -u +%FT%TZ) head=$(git -C "$TREE" rev-parse HEAD)" > "$OUT/chain.txt"
log(){ echo "$1 $(date -u +%FT%TZ)" >> "$OUT/chain.txt"; }
avail_kb(){ awk '/MemAvailable/{print $2}' /proc/meminfo; }
load1(){ awk '{print int($1)}' /proc/loadavg; }
oom_host(){ awk '/oom_kill /{print $2}' /proc/vmstat; }
runleg(){ local name="$1" bin="$2" fn="$3" envc="$4" cap="$5"
  echo "MEMO14_BEGIN name=$name env=$envc sha=$(sha256sum "$bin" | cut -c1-12) $(date -u +%FT%TZ)" >> "$OUT/chain.txt"
  : > "$OUT/$name.rss"; local t0=$SECONDS
  ( while :; do
      for p in $(pgrep -u node -x gunbc 2>/dev/null); do
        rss=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null)
        [ -n "$rss" ] && [ "$rss" -gt 50000 ] 2>/dev/null && echo "$(date -u +%FT%TZ) pid=$p rss_kb=$rss" >> "$OUT/$name.rss"
      done
      sleep 5
    done ) & local samp=$!
  ( cd "$TREE" && timeout --kill-after=30 "$cap" env $envc nice -n 5 "$bin" run \
      --source-root dag --source-root src/v2 --source-root src/v1 \
      --entry dag/gunbc/instruments/alloc_memo_retention.dag \
      --function "$fn" < /dev/null > "$OUT/$name.txt" 2> "$OUT/$name.err" )
  local rc=$?
  kill "$samp" 2>/dev/null; wait "$samp" 2>/dev/null
  echo "ROW14 name=$name fn=$fn rc=$rc cap=$cap wall_s=$((SECONDS-t0)) sha256=$(sha256sum "$bin" | cut -d' ' -f1) head=$(git -C "$TREE" rev-parse HEAD) avail_kb=$(avail_kb) load1=$(load1) oom_host=$(oom_host) $(date -u +%FT%TZ)" >> "$OUT/chain.txt"
}
FLOOR_KB=64000000
while [ "$(avail_kb)" -lt "$FLOOR_KB" ] || [ "$(load1)" -ge 25 ]; do log "gate-park avail_kb=$(avail_kb) load1=$(load1)"; sleep 30; done
runleg g_lc2_w7b1 "$BIN_GREEN" lc_route_exit GUNBC_EVAL_MEMO=1 5400
while [ "$(avail_kb)" -lt "$FLOOR_KB" ] || [ "$(load1)" -ge 25 ]; do log "gate-park avail_kb=$(avail_kb) load1=$(load1)"; sleep 30; done
runleg r_lc2_w7b1 "$BIN_MAIN" lc_route_exit GUNBC_EVAL_MEMO=1 5400
while [ "$(avail_kb)" -lt "$FLOOR_KB" ] || [ "$(load1)" -ge 25 ]; do log "gate-park avail_kb=$(avail_kb) load1=$(load1)"; sleep 30; done
runleg g_lc2_w7b2 "$BIN_GREEN" lc_route_exit GUNBC_EVAL_MEMO=1 5400
while [ "$(avail_kb)" -lt "$FLOOR_KB" ] || [ "$(load1)" -ge 25 ]; do log "gate-park avail_kb=$(avail_kb) load1=$(load1)"; sleep 30; done
runleg r_lc2_w7b2 "$BIN_MAIN" lc_route_exit GUNBC_EVAL_MEMO=1 5400
echo "ALL_DONE14 $(date -u +%FT%TZ)" >> "$OUT/chain.txt"
