#!/bin/bash
# phase1 gate legs (still-cat-267, node adhoc-6cb229d2-2e6). Serial, gated, per-row provenance.
set -u
TREE=${TREE:-/home/briansrls/.worktrees/gunbc/still-cat-267-phase1}
BIN=${BIN:-/tmp/sc267-target/phase1/release/gunbc}
ROWS=${ROWS:-/home/briansrls/.worktrees/gunbc/still-cat-267-phase1/tmp_ph1_rows.tsv}
TAG=${TAG:-after}
CAP=${CAP:-420}
[ -f "$ROWS" ] || printf 'ts\ttree\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload\tbinary_sha256\ttree_head\ttree_dirty\tentry_sha256\thost\n' >> "$ROWS"
fire() {
  local leg=$1 entry=$2 fn=$3
  local AVAIL DIRTY HEADSH INODE0 TS T0 PEAK PID RC T1 MEM LOAD ESHA
  AVAIL=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
  if [ "$AVAIL" -lt 67108864 ]; then echo "GATE memavail $AVAIL < 64G" >&2; return 97; fi
  if pgrep -x gunbc >/dev/null; then echo "GATE gunbc running" >&2; return 98; fi
  DIRTY=$(git -C "$TREE" status --porcelain | wc -l); HEADSH=$(git -C "$TREE" rev-parse HEAD)
  if [ "$DIRTY" != "0" ]; then echo "GATE tree dirty ($DIRTY paths)" >&2; return 95; fi
  local BSHA; BSHA=$(sha256sum "$BIN" | cut -d' ' -f1)
  ESHA=$(sha256sum "$TREE/$entry" | cut -d' ' -f1)
  INODE0=$(stat -c %i "$ROWS"); TS=$(date -u +%Y-%m-%dT%H:%M:%SZ); T0=$(date +%s); PEAK=0
  ( cd "$TREE" && ulimit -v 23068672; GUNBC_ROOT=$TREE timeout -k 30 "$CAP" "$BIN" run --source-root dag --source-root src/v2 --entry "$entry" --function "$fn" ) > /tmp/sc267-target/${TAG}_${leg}.out 2>&1 &
  PID=$!
  while kill -0 $PID 2>/dev/null; do
    for p in $(pgrep -x gunbc); do R=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null); [ -n "$R" ] && [ "$R" -gt "$PEAK" ] && PEAK=$R; done
    sleep 10
  done
  wait $PID; RC=$?; T1=$(date +%s)
  MEM=$(awk '/MemAvailable/{print $2}' /proc/meminfo); LOAD=$(cut -d' ' -f1-3 /proc/loadavg)
  INODE1=$(stat -c %i "$ROWS")
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' \
    "$TS" "$(basename $TREE)" "${TAG}_${leg}" "$RC" "$((T1-T0))" "$PEAK" "$MEM" "$LOAD" "$BSHA" "$HEADSH" "$DIRTY" "$ESHA" "$(hostname)" >> "$ROWS"
  echo "== ${TAG}_${leg} rc=$RC wall=$((T1-T0))s"; tail -8 /tmp/sc267-target/${TAG}_${leg}.out
}
fire probe_claim tmp_probe/probe_claim3.dag probe_run
fire probe_bc3   tmp_probe/probe_bc3.dag   probe_run
fire bctype      tmp_runners/barecall/measure_v2.dag bc_typefx
fire cdup        tmp_runners/barecall/measure_v2.dag census_dup
echo DONE
