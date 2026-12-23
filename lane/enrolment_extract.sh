#!/usr/bin/env bash
# Extract the mod-level items a diff ADDS under src/v1/stage0/src/cli_run/ (the seed-growth
# enrolment set: one entry per projected mod-level name added; impl methods and fn-body items
# are excluded, so only column-0 (file-level) and 4-space (test-mod-level) definitions count).
# usage: enrolment_extract.sh <base> <head>
set -uo pipefail
base="$1"; head="$2"
git -C /home/briansrls/.worktrees/gunbc/bold-dove-139 diff "$base...$head" -- src/v1/stage0/src/cli_run/ \
| grep -E '^\+(pub |pub\([a-z]+\) )?(unsafe )?(fn|struct|enum|union|trait|type|static|const|mod) ' \
| sed -E 's/^\+//' \
| sed -E 's/^(\s*)(pub(\([a-z]+\))? )?(unsafe )?(fn|struct|enum|union|trait|type|static|const|mod)\s+([A-Za-z0-9_]+).*/\1 \5 \7/' \
| sort -u
