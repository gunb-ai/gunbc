#!/usr/bin/env bash
# usage: run_probe_claims_r7.sh <probe_commit>   (expects targetR7 binary; refusal claims must FAIL)
set -uo pipefail
REV="$1"
TGT=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-targetR7
PW=/session-home/pwR7
rm -rf "$PW"; git -C /home/briansrls/.worktrees/gunbc/sunny-eagle-345-ncall worktree add -q --detach "$PW" "$REV"
cd "$PW"
export HOME=/session-home GUNBC_HOME=/session-home GITHUB_SHA=$REV RUSTC_WRAPPER=""
: > /session-home/run_probe_R7.log
while read -r c; do
  out=$("$TGT/release/gunbc" test //test/claim/non_callable_data_application_refusal_witness:$c 2>&1)
  echo "=== CLAIM $c" >> /session-home/run_probe_R7.log
  echo "$out" | grep -E "outcome=|claim\(s\) complete" | head -3 >> /session-home/run_probe_R7.log
done < /session-home/claims_list.txt
echo "FAILS:"; grep -c "outcome=Fail" /session-home/run_probe_R7.log
echo "PASSES:"; grep -c "outcome=Pass" /session-home/run_probe_R7.log
echo "UNOBS:"; grep -cE "UNOBSERVED" /session-home/run_probe_R7.log || true
