#!/usr/bin/env bash
# turn: probe_claims_est10m — READ-ONLY: A and B dag claims on probe tree with probe bin (expect flips)
set -u
R=/home/briansrls/.worktrees/gunbc/mb5-spor/.scratch/receipts
W=/home/briansrls/.worktrees/gunbc/mb5-probe
T=/session-home/.worktrees/gunbc/merry-bat-646-target-probe
BIN=$T/release/gunbc
/home/briansrls/.worktrees/gunbc/heavy-gate.sh || { echo "GATE-REFUSED-AT-START $(date -u +%H:%M:%SZ)"; exit 8; }
echo "gate-passed $(date -u +%H:%M:%SZ)"
cd "$W"
probe_rev=$(git rev-parse HEAD)
[ -z "$(git status --porcelain | grep -v '^??')" ] || { echo "DIRTY-TRACKED"; exit 9; }
export GITHUB_SHA="$probe_rev"
echo "BIN=$BIN sha=$(sha256sum "$BIN" | cut -d' ' -f1)"
for L in stage0_partition_owner_relation_witness stage0_partition_owner_boundary_witness; do
  LOG=$R/PROBE_$L.log
  if [ ! -f "dag/test/claim/$L.dag" ]; then echo "== PROBE $L SKIP (no witness at this head)"; continue; fi
  : > "$LOG"
  "$BIN" test --local "//test/claim/$L:all" >>"$LOG" 2>&1; rc=$?
  echo "== PROBE $L rc=$rc $(date -u +%H:%M:%SZ)"
  grep -E "claim route|remote-build serving host|binary fresh" "$LOG" | head -3
  echo "per-claim:"
  grep -E "HELD|DID NOT HOLD|UNOBSERVED" "$LOG" | head -14
done
echo "PROBE-CLAIMS-DONE $(date -u +%H:%M:%SZ)"
