#!/bin/bash
cd /home/briansrls/.worktrees/gunbc/still-cat-267-runners
BIN=/home/briansrls/.worktrees/gunbc/still-cat-267-ab/target/release/gunbc
FN=$1
TAG=$2
AV=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
echo "$(date -u +%FT%TZ) launch $FN MemAvail_KB=$AV"
if [ $AV -lt 67108864 ]; then echo "GATE_FAIL"; exit 3; fi
ulimit -v 23068672
START=$(date +%s)
GUNBC_ROOT=$PWD timeout -k 30 2400 $BIN run --source-root dag --source-root src/v2 --entry dag/gunbc/instruments/sc267_slice1.dag --function $FN > tmp_slice1_$TAG.out 2>&1
RC=$?
WALL=$(($(date +%s)-START))
PEAK=$(grep -m1 peak tmp_slice1_$TAG.out 2>/dev/null)
echo "$(date -u +%FT%TZ) done  rc=$RC wall=${WALL}s tag=$TAG" >> tmp_slice1_rows.tsv
