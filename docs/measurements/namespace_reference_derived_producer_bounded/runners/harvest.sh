#!/usr/bin/env bash
# copy live evidence into the committed dir (run before committing; tree must otherwise be clean)
set -u
WT=/home/briansrls/.worktrees/gunbc/still-crab-611-projection
EVDIR="$WT/docs/measurements/namespace_reference_derived_producer_bounded"
mkdir -p "$EVDIR/out"
[ -f /tmp/sc611-live/rows.tsv ] && cat /tmp/sc611-live/rows.tsv >> "$EVDIR/rows.tsv"
for f in /tmp/sc611-live/*.out /tmp/sc611-live/*.err; do
  [ -e "$f" ] || continue
  cp -f "$f" "$EVDIR/out/$(basename "$f")"
done
echo harvested $(date -u +%FT%TZ)
