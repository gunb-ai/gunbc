#!/usr/bin/env bash
LOG=/home/briansrls/.worktrees/gunbc/still-crab-611-projection/docs/measurements/namespace_reference_derived_producer_bounded/chain.log
while ! grep -q CHAIN_S4_DONE $LOG; do sleep 30; done
/tmp/sc611-proj-legs/run_sloc.sh s_loc || true
sleep 5
/tmp/sc611-proj-legs/run_sloc.sh s_loc_all || true
sleep 5
/tmp/sc611-proj-legs/run_sloc.sh s_parse_types || true
echo "PAIRING_DONE $(date -u +%FT%TZ)" >> $LOG
