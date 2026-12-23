#!/usr/bin/env bash
# Read-only watch on #18368. Nothing heavy: two gh reads per interval, no cargo, no worktree writes.
# v3: the head comparison uses its OWN single-field gh call (full sha), so a null mergedAt or an empty
# reviewDecision can never shift awk's field number and produce a spurious or masked "HEAD MOVED".
set -uo pipefail
last_state=""; last_head=""
for i in $(seq 1 96); do
  state=$(gh pr view 18368 --repo gunb-ai/gunbc --json state --jq .state 2>&1)
  head=$(gh pr view 18368 --repo gunb-ai/gunbc --json headRefOid --jq .headRefOid 2>&1)
  rev=$(gh pr view 18368 --repo gunb-ai/gunbc --json reviewDecision --jq .reviewDecision 2>&1)
  mrg=$(gh pr view 18368 --repo gunb-ai/gunbc --json mergeable --jq .mergeable 2>&1)
  note=""
  [ -n "$last_head" ] && [ "$head" != "$last_head" ] && note=" <-- HEAD MOVED: $last_head -> $head"
  echo "$(date -u +%H:%M:%S) state=$state head=${head:0:11} review=${rev:-none} mergeable=$mrg$note"
  case "$state" in MERGED|CLOSED) echo "DONE-18368-$state head=$head"; exit 0 ;; esac
  last_state="$state"; last_head="$head"
  sleep 900
done
echo "TIMEOUT-18368-still-open head=$last_head"
exit 1
