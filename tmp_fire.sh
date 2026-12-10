#!/bin/bash
cd /home/briansrls/.worktrees/gunbc/still-cat-267-main
FN=$1; TAG=$2
AV=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
echo "$(date -u +%FT%TZ) launch $FN MemAvail_KB=$AV bin=91c2ac7c6c20c22670692dedd850542ae4e87e80a4a6aba45c42b4edd6c33ebd tree=$(git rev-parse --short HEAD)" > tmp_leg_$TAG.log
if [ $AV -lt 67108864 ]; then echo GATE_FAIL >> tmp_leg_$TAG.log; exit 3; fi
ulimit -v 23068672
START=$(date +%s)
GUNBC_ROOT=$PWD timeout -k 30 2400 /tmp/sc267-target/main/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/instruments/sc267_slice1.dag --function $FN > tmp_slice1_$TAG.out 2>&1
RC=$?
echo "$(date -u +%FT%TZ) done $FN rc=$RC wall=$(( $(date +%s)-START ))s tag=$TAG dirty=$(git status --porcelain | wc -l)" >> tmp_leg_$TAG.log
