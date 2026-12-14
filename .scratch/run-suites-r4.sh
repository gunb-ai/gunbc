#!/usr/bin/env bash
# gunbc#17945 round-4 evidence runner (private-target binary; cite binary sha beside rows).
# Usage: bash .scratch/run-suites-r4.sh   (from worktree root)
set -u
cd "$(git rev-parse --show-toplevel)"
BIN=target/release/gunbc
E=/session-home/snappy-heron-510/evidence
sha256sum "$BIN" | tee "$E/binary-r4.sha"

# 1. guard witness suite (35 cells incl. 3 round-3 controls)
timeout 1800 "$BIN" test "//test/claim/shared_type_consistency_guard_witness:all" \
  --source-root dag --source-root src/v2 --source-root src/v1 \
  > "$E/guard-suite-r4.log" 2>&1
echo "GUARD_RC=$?" | tee -a "$E/guard-suite-r4.log"

# 2. marking key suite (7 cells incl. 3 round-3 controls)
timeout 1800 "$BIN" test "//test/claim/shared_type_marking_key_witness:all" \
  --source-root dag --source-root src/v2 --source-root src/v1 \
  > "$E/marking-suite-r4.log" 2>&1
echo "MARKING_RC=$?" | tee -a "$E/marking-suite-r4.log"

# 3. heal_check verbatim with the same binary (FixedPoint row: binary sha + head)
git rev-parse HEAD | tee "$E/head-r4.txt"
timeout 3600 "$BIN" run --source-root dag --source-root src/v2 \
  --entry dag/gunbc/heal_check.dag --function heal_check \
  > "$E/healcheck-r4.log" 2>&1
echo "HC_RC=$?" | tee -a "$E/healcheck-r4.log"
grep -i "heal-check:" "$E/healcheck-r4.log" | tail -2
