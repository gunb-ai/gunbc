#!/bin/bash
# probe leg (still-cat-267): 591c own-tree binary over the probe-branch TREE (resolve.dag probe head).
TREE=/home/briansrls/.worktrees/gunbc/still-cat-267-pr1
BIN=/home/briansrls/.worktrees/gunbc/still-cat-267-ab/target/release/gunbc
ROWS=/home/briansrls/.worktrees/gunbc/still-cat-267-runners/tmp_probe2_rows.tsv
[ -f "$ROWS" ] || echo -e "ts\thead\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload\tbinary_sha256\ttree_head\ttree_dirty\thost\tinode0\tinode1" >> "$ROWS"
AVAIL=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
if [ "$AVAIL" -lt 67108864 ]; then echo "GATE memavail $AVAIL < 64G" >&2; exit 97; fi
if pgrep -x gunbc >/dev/null; then echo "GATE gunbc running" >&2; exit 98; fi
DIRTY=$(git -C $TREE status --porcelain | wc -l); HEADSHA=$(git -C $TREE rev-parse HEAD)
if [ "$DIRTY" != "0" ]; then echo "GATE tree dirty ($DIRTY paths)" >&2; exit 95; fi
INODE0=$(stat -c %i "$ROWS"); TS=$(date -u +%Y-%m-%dT%H:%M:%SZ); T0=$(date +%s); PEAK=0
( cd $TREE && ulimit -v 23068672; GUNBC_ROOT=$TREE timeout -k 30 2400 $BIN run --source-root dag --source-root src/v2 --entry tmp_probe/probe_entry.dag --function probe_run ) > /home/briansrls/.worktrees/gunbc/still-cat-267-runners/tmp_probe2.out 2>&1 &
PID=$!
while kill -0 $PID 2>/dev/null; do
  for p in $(pgrep -x gunbc); do R=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null); [ -n "$R" ] && [ "$R" -gt "$PEAK" ] && PEAK=$R; done
  sleep 10
done
wait $PID; RC=$?; T1=$(date +%s)
MEM=$(awk '/MemAvailable/{print $2}' /proc/meminfo); LOAD=$(cut -d' ' -f1-3 /proc/loadavg)
DSHA=$(sha256sum $BIN | cut -d' ' -f1)
DIRTY1=$(git -C $TREE status --porcelain | wc -l)
INODE1=$(stat -c %i "$ROWS")
echo -e "$TS\t591c6260725\tprobe2\t$RC\t$((T1-T0))\t$PEAK\t$MEM\t$LOAD\t$DSHA\t$HEADSHA\t$DIRTY1\te4cade53fc21\t$INODE0\t$INODE1" >> "$ROWS"
