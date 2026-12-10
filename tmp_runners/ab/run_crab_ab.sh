#!/bin/bash
# Crab A/B host_route pair (manager msg_e67a6cac + msg_71e2efd0): each arm runs its OWN tree's own
# binary on its OWN tracked instrument; measurement-function byte-equality gate before firing;
# gates: MemAvailable>=64G, no gunbc running; serial BEFORE then AFTER; rows append-only, inode-pinned.
set -u
DRV=/home/briansrls/.worktrees/gunbc/still-cat-267-runners
ROWS=$DRV/tmp_crab_ab_rows.tsv
[ -f "$ROWS" ] || echo -e "ts\tarm\thead\ttree_dirty\tbinary_sha256\tinstrument_sha256\tmeas_gate_sha256\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload\tdriver_commit\thost" >> "$ROWS"
T_A=/home/briansrls/.worktrees/gunbc/still-crab-611-mainline
T_B=/home/briansrls/.worktrees/gunbc/still-crab-611-projection
B_A=/cargo-target/sc611-main/release/gunbc
B_B=/cargo-target/sc611-proj/release/gunbc
ENTRY=dag/gunbc/instruments/reference_derived_pool_residency.dag
extract() {
  awk '/^fn host_route\(/,/^}/' "$1"
  awk '/^fn edge_projection_digest\(/,/^}/' "$1"
  awk '/^fn mark\(/,/^}/' "$1"
  awk '/^fn mark_peak\(/,/^}/' "$1"
}
GATE_A=$(extract "$T_A/$ENTRY" | sha256sum | cut -d' ' -f1)
GATE_B=$(extract "$T_B/$ENTRY" | sha256sum | cut -d' ' -f1)
if [ "$GATE_A" != "$GATE_B" ]; then echo "MEAS_GATE_FAIL A=$GATE_A B=$GATE_B" >&2; exit 96; fi
GATE=$GATE_A
# AFTER arm binary admission: crab's 7723637c binary was built at 22:21Z from ceed33b08ee's Rust
# slice. The head may advance (c593082d97) only over non-Rust changes; verify the build slice is
# byte-identical between ceed33b08ee and the current AFTER head, else refuse (stale-binary class).
RS_DIFF=$(git -C "$T_B" diff ceed33b08ee30f8a01319181ed65424bfee3e890..HEAD -- '*.rs' | wc -l)
if [ "$RS_DIFF" != "0" ]; then echo "BIN_SLICE_FAIL rust-diff-lines=$RS_DIFF" >&2; exit 94; fi
run_arm() {
  local ARM=$1 TREE=$2 BIN=$3
  local AVAIL
  AVAIL=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
  if [ "$AVAIL" -lt 67108864 ]; then echo "GATE memavail $AVAIL" >&2; exit 97; fi
  if pgrep -x gunbc >/dev/null; then echo "GATE gunbc running" >&2; exit 98; fi
  local DIRTY HEAD
  DIRTY=$(git -C "$TREE" status --porcelain | wc -l)
  HEAD=$(git -C "$TREE" rev-parse HEAD)
  if [ "$DIRTY" != "0" ]; then echo "ATTEST_FAIL dirty $TREE" >&2; exit 95; fi
  local BSHA ISHA INODE0 TS T0 PEAK
  BSHA=$(sha256sum "$BIN" | cut -d' ' -f1)
  ISHA=$(sha256sum "$TREE/$ENTRY" | cut -d' ' -f1)
  INODE0=$(stat -c %i "$ROWS"); TS=$(date -u +%Y-%m-%dT%H:%M:%SZ); T0=$(date +%s); PEAK=0
  ( cd "$TREE" && ulimit -v 23068672; GUNBC_ROOT="$TREE" timeout -k 30 3000 "$BIN" run --source-root dag --source-root src/v2 --entry "$ENTRY" --function host_route ) > "$DRV/tmp_crab_ab_$ARM.out" 2>&1 &
  local PID=$!
  while kill -0 $PID 2>/dev/null; do
    for p in $(pgrep -x gunbc); do
      local RK
      RK=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null)
      [ -n "$RK" ] && [ "$RK" -gt "$PEAK" ] && PEAK=$RK
    done
    sleep 10
  done
  wait $PID; local RC=$?; local T1=$(date +%s)
  local MEM LOAD DC INODE1
  MEM=$(awk '/MemAvailable/{print $2}' /proc/meminfo); LOAD=$(cut -d' ' -f1-3 /proc/loadavg)
  DC=$(git -C "$DRV" rev-parse HEAD); INODE1=$(stat -c %i "$ROWS")
  echo -e "$TS\t$ARM\t$HEAD\t$DIRTY\t$BSHA\t$ISHA\t$GATE\thost_route\t$RC\t$((T1-T0))\t$PEAK\t$MEM\t$LOAD\t$DC\te4cade53fc21" >> "$ROWS"
}
run_arm before "$T_A" "$B_A"
run_arm after "$T_B" "$B_B"
