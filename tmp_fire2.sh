#!/bin/bash
cd /home/briansrls/.worktrees/gunbc/still-cat-267-main
ENTRY=$1; FN=$2; TAG=$3; TMO=${4:-2400}
AV=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
echo "$(date -u +%FT%TZ) launch $FN MemAvail_KB=$AV bin=91c2ac7c6c20c22670692dedd850542ae4e87e80a4a6aba45c42b4edd6c33ebd tree=$(git rev-parse --short HEAD) dirty=$(git status --porcelain | wc -l)" > tmp_leg_$TAG.log
if [ $AV -lt 67108864 ]; then echo GATE_FAIL >> tmp_leg_$TAG.log; exit 3; fi
ulimit -v 23068672
START=$(date +%s)
GUNBC_ROOT=$PWD timeout -k 30 $TMO /tmp/sc267-target/main/release/gunbc run --source-root dag --source-root src/v2 --entry $ENTRY --function $FN > tmp_slice1_$TAG.out 2>&1
RC=$?
echo "$(date -u +%FT%TZ) done $FN rc=$RC wall=$(( $(date +%s)-START ))s tag=$TAG dirty=$(git status --porcelain | wc -l)" >> tmp_leg_$TAG.log
