#!/bin/bash
cd /home/briansrls/.worktrees/gunbc/still-cat-267-runners
FN=$1; TAG=$2
AV=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
echo "$(date -u +%FT%TZ) launch $FN MemAvail_KB=$AV"
if [ $AV -lt 67108864 ]; then echo GATE_FAIL; exit 3; fi
ulimit -v 23068672
START=$(date +%s)
GUNBC_ROOT=$PWD GUNBC_EDGE_INDEX_CENSUS_TRACE=1 GUNBC_BARE_PULL_TRACE=1 timeout -k 30 1500 /home/briansrls/.worktrees/gunbc/still-cat-267-ab/target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/instruments/sc267_slice1.dag --function $FN > tmp_slice1_$TAG.out 2>&1
RC=$?
echo "$(date -u +%FT%TZ) done_fn rc=$RC wall=$(( $(date +%s)-START ))s tag=$TAG" | sed "s/done_fn/done $FN/" >> tmp_slice1_rows.tsv
