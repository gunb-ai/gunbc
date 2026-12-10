#!/bin/bash
# Probe leg runner: single heavy, launch gates, driver commit pinned (manager msg_bd89b701 A, msg_ac2c08fd).
DRV=/home/briansrls/.worktrees/gunbc/still-cat-267-runners
BIN=/home/briansrls/.worktrees/gunbc/still-cat-267-pr1/target-probe/release/gunbc
[ -x "$BIN" ] || BIN=/cargo-target/sc267-probe/release/gunbc
ROWS=$DRV/tmp_probe_rows.tsv
[ -f "$ROWS" ] || echo -e "ts\thead\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload\tbinary_sha256\tdriver_commit\thost\tinode0\tinode1" >> "$ROWS"
AVAIL=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
if [ "$AVAIL" -lt 67108864 ]; then echo "GATE memavail $AVAIL < 64G" >&2; exit 97; fi
if pgrep -x gunbc >/dev/null; then echo "GATE gunbc running" >&2; exit 98; fi
INODE0=$(stat -c %i "$ROWS"); TS=$(date -u +%Y-%m-%dT%H:%M:%SZ); T0=$(date +%s); PEAK=0
( cd $DRV && ulimit -v 23068672; GUNBC_ROOT=$DRV timeout -k 30 3600 $BIN run --source-root dag --source-root src/v2 --entry tmp_runners/barecall/probe_leg.dag --function probe_run ) > $DRV/tmp_probe.out 2>&1 &
PID=$!
while kill -0 $PID 2>/dev/null; do
  for p in $(pgrep -x gunbc); do R=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null); [ -n "$R" ] && [ "$R" -gt "$PEAK" ] && PEAK=$R; done
  sleep 10
done
wait $PID; RC=$?; T1=$(date +%s)
MEM=$(awk '/MemAvailable/{print $2}' /proc/meminfo); LOAD=$(cut -d' ' -f1-3 /proc/loadavg)
DSHA=$(sha256sum $BIN | cut -d' ' -f1); DC=$(git -C $DRV rev-parse HEAD)
INODE1=$(stat -c %i "$ROWS")
echo -e "$TS\tprobe@2cd49989dd0\tprobe_callees\t$RC\t$((T1-T0))\t$PEAK\t$MEM\t$LOAD\t$DSHA\t$DC\te4cade53fc21\t$INODE0\t$INODE1" >> "$ROWS"
