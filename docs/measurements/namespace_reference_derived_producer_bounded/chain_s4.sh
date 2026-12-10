#!/usr/bin/env bash
set -uo pipefail
cd /home/briansrls/.worktrees/gunbc/still-crab-611-projection
RL=$PWD/docs/measurements/namespace_reference_derived_producer_bounded/runners/run_leg2.sh
INSTR=dag/gunbc/instruments/reference_derived_pool_residency.dag
PROJ=/home/briansrls/.worktrees/gunbc/still-crab-611-projection
BINP=/cargo-target/sc611-proj/release/gunbc
LOG=/home/briansrls/.worktrees/gunbc/still-crab-611-projection/docs/measurements/namespace_reference_derived_producer_bounded/chain.log
gate() { while true; do a=$(awk '/MemAvailable/{print $2}' /proc/meminfo); [ "$a" -ge 67108864 ] && break; echo "$(date -u +%FT%TZ) gate-park avail_kb=$a" >> $LOG; sleep 120; done; }
echo "$(date -u +%FT%TZ) chain_s4 start head=$(git rev-parse --short HEAD)" >> $LOG
gate; $RL s4_missing_subject $BINP $PROJ $INSTR missing_subject_refusal 900 || true
gate; $RL s4_entry_mode $BINP $PROJ $INSTR entry_mode_check 3000 || true
gate; $RL s4_parse_manifest $BINP $PROJ $INSTR parse_manifest 3000 || true
echo "$(date -u +%FT%TZ) CHAIN_S4_DONE" >> $LOG
