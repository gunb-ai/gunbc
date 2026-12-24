#!/usr/bin/env bash
# Phase 4 (heavy, inside a heavy-fifo turn): royal-badger-535's measurement for question 1.
# The scratch tree's generated Rust carries an eprintln probe (ks546_probe) in
# applied_type_argument_marker_conflict, gated on KS546_PROBE so the binary is otherwise the
# (b) binary. Incremental rebuild in the same target folder; then the alias programs with the
# probe on, then the whole table from the logs.
set -uo pipefail
T=/home/briansrls/.worktrees/gunbc/keen-stag-546-eqtrial
cd $T
echo "== memory and queue at start $(date -u +%FT%TZ)"
free -g | head -2
/home/briansrls/.worktrees/gunbc/heavy-status.sh | tail -4
export CARGO_TARGET_DIR=$T/target/trial
export RUSTC_WRAPPER=
echo "== probe build start $(date -u +%FT%TZ)"
time ctrl-build -- cargo build --release -p v1-compiler --bin gunbc
echo "BUILD_EXIT=$?"
sha256sum $T/target/trial/release/gunbc
for p in alias_against_own_marker_a alias_against_own_marker_swapped_a two_markers_a tagged_shared_last_name_a hard_alias_soft; do
  echo "== probe run $p $(date -u +%FT%TZ)"
  KS546_PROBE=1 $T/target/trial/release/gunbc compile \
    --source-root trial_programs/$p --entry trial_programs/$p/eqh_marker/case_$p.dag \
    --target rust --output-dir $T/trial_runs/probe_out/$p > $T/trial_runs/probe_$p.log 2>&1
  echo "exit=$? ks546_lines=$(grep -c '^KS546' $T/trial_runs/probe_$p.log)"
done
python3 /tmp/trial_table.py $T/target/trial/release/gunbc probe
echo "PHASE4_DONE $(date -u +%FT%TZ)"
