#!/bin/bash
# phase1 gate legs (still-cat-267): one leg per invocation, tag + entry + function.
TAG=$1; ENTRY=$2; FN=$3
TREE=/home/briansrls/.worktrees/gunbc/still-cat-267-phase1
BIN=${PH1BIN:-/tmp/sc267-target/phase1/release/gunbc}
ROWS=/home/briansrls/.worktrees/gunbc/still-cat-267-phase1/tmp_ph1_rows.tsv
[ -f "$ROWS" ] || echo -e "ts\ttag\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload\tbinary_sha256\ttree_head\ttree_dirty\thost" >> "$ROWS"
AVAIL=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
if [ "$AVAIL" -lt 67108864 ]; then echo "GATE memavail $AVAIL < 64G" >&2; exit 97; fi
DIRTY=$(git -C $TREE status --porcelain | wc -l); HEADSHA=$(git -C $TREE rev-parse HEAD)
DSHA=$(sha256sum $BIN | cut -d' ' -f1)
INSTR=$(sha256sum $TREE/$ENTRY | cut -d' ' -f1)
TS=$(date -u +%Y-%m-%dT%H:%M:%SZ); T0=$(date +%s); PEAK=0
( cd $TREE && ulimit -v 23068672; timeout -k 30 600 $BIN run --source-root dag --source-root src/v2 --entry $ENTRY --function $FN ) > /tmp/sc267-ph1-$TAG.out 2>&1 &
PID=$!
while kill -0 $PID 2>/dev/null; do
  for p in $(pgrep -x gunbc); do R=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null); [ -n "$R" ] && [ "$R" -gt "$PEAK" ] && PEAK=$R; done
  sleep 5
done
wait $PID; RC=$?; T1=$(date +%s)
MEM=$(awk '/MemAvailable/{print $2}' /proc/meminfo); LOAD=$(cut -d' ' -f1-3 /proc/loadavg)
DIRTY1=$(git -C $TREE status --porcelain | wc -l)
echo -e "$TS\t$TAG\t$FN\t$RC\t$((T1-T0))\t$PEAK\t$MEM\t$LOAD\t$DSHA\t$HEADSHA\tdirty=$DIRTY1\tinstr=$INSTR\te4cade53fc21" >> "$ROWS"
grep -E "OCCX|PROBE|BCTYPE|BCFX|CDUP|cause:" /tmp/sc267-ph1-$TAG.out | head -8
