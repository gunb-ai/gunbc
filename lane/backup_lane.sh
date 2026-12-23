#!/usr/bin/env bash
# Push the whole lane off-disk onto its own session branch. Idempotent; run after any lane edit.
set -euo pipefail
lane=/home/briansrls/.worktrees/gunbc/bold-dove-139-lane
gb=/home/briansrls/gunbc
wt=/home/briansrls/.worktrees/gunbc/bold-dove-139-lanebackup
br=session/bold-dove-139-lane-backup

[ -d "$lane" ] || { echo "refuse: lane dir $lane is missing (restore from refs/heads/$br first)"; exit 65; }
if [ ! -d "$wt/.git" ] && [ ! -f "$wt/.git" ]; then
  git -C "$gb" rev-parse --verify --quiet "refs/heads/$br" >/dev/null || {
    root=$(printf 'bold-dove-139 lane backup root\n\nCo-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>\n' \
      | git -C "$gb" commit-tree "$(git -C "$gb" hash-object -t tree /dev/null)")
    git -C "$gb" update-ref "refs/heads/$br" "$root"; }
  git -C "$gb" worktree add --lock --reason "bold-dove-139 lane backup" "$wt" "$br" >/dev/null
fi
cd "$wt"
rm -rf lane
mkdir -p lane
tar -C "$lane" --exclude=./attic --exclude=.git -cf - . | tar -C lane -xf -
git add -A
if git diff --cached --quiet; then echo "lane unchanged since $br; nothing to push"; else
  git -c user.name=bold-dove-139 -c user.email=bold-dove-139@local commit -q -m "bold-dove-139: lane backup $(date -u +%Y-%m-%dT%H:%M:%SZ)

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>"
  git push origin "refs/heads/$br:refs/heads/$br" >/dev/null 2>&1 || git push origin "$br" >/dev/null 2>&1
fi
read_back=$(git ls-remote origin "refs/heads/$br" | awk '{print $1}')
head_here=$(git rev-parse HEAD)
[ -n "$read_back" ] || { echo "refuse: $br does not answer ls-remote"; exit 66; }
[ "$read_back" = "$head_here" ] || { echo "refuse: origin $br is $read_back, local head $head_here"; exit 66; }
echo "lane backed up: origin/$br = $read_back ($(git ls-tree -r --name-only HEAD | wc -l) files)"
