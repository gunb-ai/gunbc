#!/bin/bash
# Deciding re-run of carrier_shape (manager ruling after rc=143 transient).
# Append-only rows file, inode pinned and verified, node-clear gated.
AB=/home/briansrls/.worktrees/gunbc/still-cat-267-ab
ROWS=$AB/tmp_carrier_rerun_rows.tsv
# append-only discipline: never truncate; unique file per block; refuse to start if a peer holds the path open for writing
if [ -f "$ROWS" ] && fuser "$ROWS" 2>/dev/null; then echo "rows file busy by another process"; exit 9; fi
[ -f "$ROWS" ] || echo -e "ts\thead\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload1,5,15\tdriver_sha256\thost\tinode_start\tinode_end" >> "$ROWS"
# wait for chain (H3) to finish and node clear
while [ ! -f /home/briansrls/.worktrees/gunbc/still-cat-267-part/tmp_a2_done ]; do sleep 60; done
while pgrep -x gunbc >/dev/null || pgrep -x cargo >/dev/null || pgrep -x rustc >/dev/null; do sleep 60; done
sleep 30
INODE0=$(stat -c %i "$ROWS")
TS=$(date -u +%Y-%m-%dT%H:%M:%SZ); T0=$(date +%s); PEAK=0
( ulimit -v 23068672; timeout -k 30 3000 "$AB/target/release/gunbc" "$AB/tmp_slice/second_slice.dag" carrier_shape ) > "$AB/tmp_carrier_rerun_carrier_shape.out" 2>&1 &
PID=$!
while kill -0 $PID 2>/dev/null; do
  R=$(awk '/VmRSS/{print $2}' /proc/$PID/status 2>/dev/null); [ -n "$R" ] && [ "$R" -gt "$PEAK" ] && PEAK=$R
  sleep 10
done
wait $PID; RC=$?; T1=$(date +%s)
MEM=$(awk '/MemAvailable/{print $2}' /proc/meminfo); LOAD=$(cut -d' ' -f1-3 /proc/loadavg)
DSHA=$(sha256sum "$AB/target/release/gunbc" | cut -d' ' -f1)
INODE1=$(stat -c %i "$ROWS")
echo -e "$TS\t591c6260725\tcarrier_shape_rerun\t$RC\t$((T1-T0))\t$PEAK\t$MEM\t$LOAD\t$DSHA\te4cade53fc21\t$INODE0\t$INODE1" >> "$ROWS"
touch "$AB/tmp_carrier_rerun_done"
