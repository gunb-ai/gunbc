#!/usr/bin/env bash
# still-crab-611 pairing block: still-cat-267's sc267_slice1 legs on a MAIN-lineage tree, own build, my host.
# Usage: run_sloc.sh <fn-name>   (from origin tip 9d254e856d of session/still-cat-267-drivers-b591c)
set -u
FN="${1:?fn required}"
W=/home/briansrls/.worktrees/gunbc/still-crab-611-mainline
G=/cargo-target/sc611-main/release/gunbc
ROWS=/home/briansrls/.worktrees/gunbc/still-crab-611-projection/docs/measurements/namespace_reference_derived_producer_bounded/rows.tsv
SRC=/home/briansrls/.worktrees/gunbc/still-crab-611-projection
DRV_COMMIT=$(git -C "$SRC" rev-parse --short origin/session/still-cat-267-drivers-b591c)
git -C "$SRC" show origin/session/still-cat-267-drivers-b591c:dag/gunbc/instruments/sc267_slice1.dag > /tmp/sc267_slice1.dag || { echo EXTRACT_FAILED; exit 1; }
ISHA=$(sha256sum /tmp/sc267_slice1.dag | cut -d' ' -f1)
mkdir -p "$W/dag/test/tmp_sc611"
cp /tmp/sc267_slice1.dag "$W/dag/test/tmp_sc611/sc267_slice1.dag"
cd "$W" || exit 1
DIRTY=$(git status --porcelain | grep -v '^??' | wc -l)
HEAD=$(git rev-parse HEAD)
BSHA=$(sha256sum "$G" | cut -d' ' -f1)
AVAIL=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
LOAD=$(cut -d' ' -f1-3 /proc/loadavg)
if [ "$DIRTY" != "0" ]; then echo "REFUSED tracked_dirty=$DIRTY"; exit 1; fi
if [ "$AVAIL" -lt 67108864 ]; then echo "REFUSED memavail=$AVAIL"; exit 1; fi
if pgrep -x gunbc >/dev/null; then echo REFUSED gunbc-busy; exit 1; fi
T0=$(date +%s)
( ulimit -v 23068672; timeout 420 "$G" run --entry dag/test/tmp_sc611/sc267_slice1.dag --function "$FN" ) > /tmp/sc611-live/pair_$FN.out 2>/tmp/sc611-live/pair_$FN.err
RC=$?
T1=$(date +%s)
PEAK=$(grep -ho "max_rss_kib=[0-9]*" /tmp/sc611-live/pair_$FN.err /tmp/sc611-live/pair_$FN.out 2>/dev/null | tail -1 | cut -d= -f2)
MARKERS=$(grep -h "^[A-Z]|" /tmp/sc611-live/pair_$FN.out /tmp/sc611-live/pair_$FN.err /tmp/sc267-target/locf_markers.log 2>/dev/null | tr '\n' ';' | tr '\t' ' ')
printf "pair_%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n" "$FN" "$RC" "$((T1-T0))" "${PEAK:-NA}" "$AVAIL" "$LOAD" "$BSHA" "$HEAD" "$DIRTY" "$ISHA" "drv=$DRV_COMMIT markers='$MARKERS'" >> "$ROWS"
echo "pair_$FN rc=$RC wall=$((T1-T0)) peak=${PEAK:-NA} bin=${BSHA:0:12} head=${HEAD:0:11} dirty=$DIRTY instr=${ISHA:0:16} markers='$MARKERS'"
rm -f "$W/dag/test/tmp_sc611/sc267_slice1.dag"
