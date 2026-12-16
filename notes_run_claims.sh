#!/usr/bin/env bash
set -uo pipefail
DEV=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-ncall
PW=/session-home/pwP
GUNBC="$2"; REV="$3"; TAG="$4"
LOG=/session-home/run_claims_${TAG}.log
: > "$LOG"
cd "$PW"; git reset -q --hard "$REV" 2>/dev/null; git clean -q -fd 2>/dev/null
export HOME=/session-home GUNBC_HOME=/session-home GITHUB_SHA=$REV RUSTC_WRAPPER=""
while read -r c; do
  [ -z "$c" ] && continue
  out=$("$GUNBC" test //test/claim/non_callable_data_application_refusal_witness:$c 2>&1)
  echo "=== CLAIM $c" >> "$LOG"
  echo "$out" | grep -E "outcome=|claim\(s\) complete" | head -3 >> "$LOG"
done < /session-home/claims_list.txt
echo "===== ${TAG} SUMMARY ====="
grep -c "outcome=Pass" "$LOG" || echo 0
echo "did_not_hold:"; grep -E "outcome=Fail" "$LOG" || true
echo "unobserved_flag:"; grep -c "UNOBS_FLAG" "$LOG" || true
