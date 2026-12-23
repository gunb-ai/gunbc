#!/usr/bin/env bash
# Poll until #18368's content is actually in origin/main. Read-only (fetch + local grep).
cd /home/briansrls/.worktrees/gunbc/bold-dove-139 || exit 1
prev=""
for i in $(seq 1 200); do
  st=$(gh pr view 18368 --repo gunb-ai/gunbc --json state,mergedAt --jq '[.state,(.mergedAt//"-")]|join(" ")' 2>/dev/null || echo api-error)
  git fetch -q origin main 2>/dev/null
  inmain=$(git grep -c "canonical_under_workspace" origin/main -- src/v1/stage0/src/cli_run/demand_acquire.rs 2>/dev/null | head -1)
  line="$st | main-hits=${inmain:-none} | main=$(git rev-parse --short origin/main)"
  if [ "$line" != "$prev" ]; then echo "$(date -u +%H:%M:%S) $line"; prev="$line"; fi
  case "${inmain:-none}" in *[0-9]*) echo "IN-MAIN-DETECTED"; exit 0;; esac
  sleep 60
done
echo "poll ended: not in main yet"
