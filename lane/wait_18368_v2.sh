#!/usr/bin/env bash
# Read-only watch on #18368: state, mergedAt, head sha and review decision. Breaks when the PR leaves OPEN.
# Nothing heavy here: one gh read per interval, no cargo, no git worktree writes.
set -uo pipefail
last_head=""
for i in $(seq 1 400); do
  line=$(gh pr view 18368 --repo gunb-ai/gunbc --json state,mergedAt,headRefOid,reviewDecision,mergeable \
         --jq '[.state,.mergedAt,.headRefOid[0:11],.reviewDecision,.mergeable]|join(" ")' 2>&1)
  head=$(printf '%s' "$line" | awk '{print $3}')
  note=""
  [ -n "$last_head" ] && [ "$head" != "$last_head" ] && note=" <-- HEAD MOVED (rework pushed)"
  echo "$(date -u +%H:%M:%S) $line$note"
  case "$line" in MERGED*|CLOSED*) echo "DONE-18368-$line"; exit 0 ;; esac
  last_head="$head"
  sleep 90
done
echo "TIMEOUT-18368-still-open"
exit 1
