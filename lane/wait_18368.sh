#!/usr/bin/env bash
# Light wait: exit when #18368's content is actually in origin/main (the condition that unblocks the merge).
cd /home/briansrls/.worktrees/gunbc/bold-dove-139 || exit 1
for i in $(seq 1 300); do
  git fetch -q origin main 2>/dev/null
  st=$(gh pr view 18368 --repo gunb-ai/gunbc --json state --jq .state 2>/dev/null || echo api-error)
  hits=$(git grep -c "canonical_under_workspace" origin/main -- src/v1/stage0/src/cli_run/demand_acquire.rs 2>/dev/null | head -1)
  echo "$(date -u +%H:%M:%S) state=$st hits=${hits:-none} main=$(git rev-parse --short origin/main)"
  case "${hits:-none}" in *[0-9]*) echo "LANDED"; exit 0;; esac
  sleep 60
done
echo "TIMEOUT-18368-still-open"; exit 1
