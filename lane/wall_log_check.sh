#!/usr/bin/env bash
# The two-sided assertion over the SHARED wall's own output, run after the turn ends.
# Usage: wall_log_check.sh <ticket_log> [body_log] [stub_pidfile]
# "left=[]" alone cannot tell a working sweep from a sweep that matched nothing, so the found set must also
# contain every pid the body recorded (the stub's escapees put themselves in their own process group, and one
# is a nested timeout that starts its own group; a group signal cannot reach either).
set -u
ticket="$1"; bodylog="${2:-$1}"; pidfile="${3:-}"
last=$(grep '^turn-wall:' "$ticket" | tail -1)
start=$(grep '^turn-wall: wall=' "$ticket" | head -1)
[ -n "$last" ] || { echo "wall_log_check: no turn-wall: line in $ticket -- the wall never ran" >&2; exit 50; }
found=$(printf '%s' "$last" | sed -n 's/.*found=\[\([^]]*\)\].*/\1/p')
left=$(printf '%s' "$last" | sed -n 's/.*left=\[\([^]]*\)\].*/\1/p')
mark=$(printf '%s' "$start" | sed -n 's/.*mark=\([^ ]*\).*/\1/p')
wrc=$(printf '%s' "$last" | sed -n 's/^turn-wall: rc=\([0-9]*\).*/\1/p')
echo "wall_log_check: mark=$mark rc=$wrc found=[$found] left=[$left]"
verdict=ok
[ -n "$mark" ] || verdict=no-mark
[ -z "${left// /}" ] || verdict=sweep-left-processes
if [ -n "$pidfile" ] && [ -r "$pidfile" ]; then
  fs=" $found "
  for p in $(awk '$1=="escapee"{print $2}' "$pidfile"); do
    case "$fs" in *" $p "*) ;; *) verdict=escapee-not-in-found-set ;; esac
  done
  for p in $(awk '{print $2}' "$pidfile"); do
    kill -0 "$p" 2>/dev/null && verdict=started-pid-alive-after-sweep
  done
  [ -n "${found// /}" ] || verdict=found-set-empty
fi
echo "wall_log_check: verdict=$verdict"
[ "$verdict" = ok ] || exit 51
