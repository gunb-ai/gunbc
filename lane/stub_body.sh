#!/usr/bin/env bash
# Stub body for the wall/sweep check. Records every pid it starts in $TURN_STUB_PIDS as `<label> <pid>`.
#  - `ingroup` children stay in the body's process group (the wall's group signal reaches them).
#  - `escapee` children are their own process group leader (job control, no setsid), so the wall's
#    group signal cannot reach them: only the marker sweep can.
pf="${TURN_STUB_PIDS:-/dev/null}"
trap '' TERM
( trap '' TERM; sleep 400 ) & echo "ingroup-ignorer $!" > "$pf"
sleep 400 & echo "ingroup $!" >> "$pf"
set -m
( trap '' TERM; sleep 400 ) & echo "escapee $!" >> "$pf"
timeout 600 sleep 500 & echo "escapee $!" >> "$pf"
set +m
echo "stub body pid=$$ pgid=$(ps -o pgid= -p $$ | tr -d ' ')"
for j in $(jobs -p); do echo "  job $j pgid=$(ps -o pgid= -p $j 2>/dev/null | tr -d ' ')"; done
sleep 400
