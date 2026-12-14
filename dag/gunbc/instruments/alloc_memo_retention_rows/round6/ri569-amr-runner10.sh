#!/usr/bin/env bash
# royal-ibex-569 chain9: two-tier, count cap stood down (byte budget binds) vs main.
# Legs: g_lc2_v6_stats (counters), g_lc2_v6 + r_lc2_v6 (paired wall), g_l13_mo_v6 (flat), r_l13_mo_v6 (main flat twin).
set -u
OUT="/home/briansrls/.worktrees/gunbc/royal-ibex-569-memo/.scratch/amr_out10"
BIN_MAIN="/tmp/ri569-red-target/release/gunbc"
BIN_GREEN="/tmp/ri569-green-target/release/gunbc"
TREE="/home/briansrls/.worktrees/gunbc/royal-ibex-569-memo"
mkdir -p "$OUT"
echo "CHAIN10 pid=$$ start=$(date -u +%FT%TZ) host=$(hostname) head=$(git -C "$TREE" rev-parse HEAD)" > "$OUT/chain.txt"
log(){ echo "$1 $(date -u +%FT%TZ)" >> "$OUT/chain.txt"; }
avail_kb(){ awk '/MemAvailable/{print $2}' /proc/meminfo; }
oom_host(){ awk '/oom_kill /{print $2}' /proc/vmstat; }
runleg(){ local name="$1" bin="$2" fn="$3" envc="$4" cap="$5"
  echo "MEMO10_BEGIN name=$name bin=$bin env=$envc sha=$(sha256sum "$bin" | cut -c1-12) $(date -u +%FT%TZ)" >> "$OUT/chain.txt"
  : > "$OUT/$name.rss"; local t0=$SECONDS
  ( while :; do
      for p in $(pgrep -u node -x gunbc 2>/dev/null); do
        rss=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null)
        [ -n "$rss" ] && [ "$rss" -gt 50000 ] 2>/dev/null && echo "$(date -u +%FT%TZ) pid=$p rss_kb=$rss" >> "$OUT/$name.rss"
      done
      sleep 5
    done ) & local samp=$!
  ( cd "$TREE" && timeout --kill-after=30 "$cap" env $envc nice -n 10 "$bin" run \
      --source-root dag --source-root src/v2 --source-root src/v1 \
      --entry dag/gunbc/instruments/alloc_memo_retention.dag \
      --function "$fn" < /dev/null > "$OUT/$name.txt" 2> "$OUT/$name.err" )
  local rc=$?
  kill "$samp" 2>/dev/null; wait "$samp" 2>/dev/null
  echo "ROW10 name=$name fn=$fn rc=$rc cap=$cap wall_s=$((SECONDS-t0)) sha256=$(sha256sum "$bin" | cut -d' ' -f1) head=$(git -C "$TREE" rev-parse HEAD) avail_kb=$(avail_kb) oom_host=$(oom_host) $(date -u +%FT%TZ)" >> "$OUT/chain.txt"
}
FLOOR_KB=64000000
while [ "$(avail_kb)" -lt "$FLOOR_KB" ]; do log "gate-park avail_kb=$(avail_kb)"; sleep 30; done
runleg g_lc2_v6_stats "$BIN_GREEN" lc_route_exit "GUNBC_EVAL_MEMO=1 GUNBC_ALLOC_MEMO_STATS=1" 5400
while [ "$(avail_kb)" -lt "$FLOOR_KB" ]; do log "gate-park avail_kb=$(avail_kb)"; sleep 30; done
runleg g_lc2_v6 "$BIN_GREEN" lc_route_exit GUNBC_EVAL_MEMO=1 5400
while [ "$(avail_kb)" -lt "$FLOOR_KB" ]; do log "gate-park avail_kb=$(avail_kb)"; sleep 30; done
runleg r_lc2_v6 "$BIN_MAIN" lc_route_exit GUNBC_EVAL_MEMO=1 5400
while [ "$(avail_kb)" -lt "$FLOOR_KB" ]; do log "gate-park avail_kb=$(avail_kb)"; sleep 30; done
runleg g_l13_mo_v6 "$BIN_GREEN" l13_bare_wf_exit GUNBC_EVAL_MEMO=0 1800
while [ "$(avail_kb)" -lt "$FLOOR_KB" ]; do log "gate-park avail_kb=$(avail_kb)"; sleep 30; done
runleg r_l13_mo_v6 "$BIN_MAIN" l13_bare_wf_exit GUNBC_EVAL_MEMO=0 1800
echo "ALL_DONE10 $(date -u +%FT%TZ)" >> "$OUT/chain.txt"
