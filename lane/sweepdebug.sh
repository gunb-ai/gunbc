#!/usr/bin/env bash
export TURN_MARK="turn-bold-dove-139-dbg-$$"
echo "mark=$TURN_MARK"
( exec setsid sleep 300 ) & child=$!
echo "child=$child pgid=$(ps -o pgid= -p $child | tr -d ' ')"
sleep 1
marked() {
  local p pid
  for p in /proc/[0-9]*; do
    pid=${p#/proc/}
    [ "$pid" = "$$" ] && continue
    env_text=$(tr '\0' '\n' < "$p/environ" 2>/dev/null || true)
    if grep -qxF "TURN_MARK=$TURN_MARK" <<<"$env_text"; then echo "$pid"; fi
  done
}
echo "marked pids: [$(marked | tr '\n' ' ')]"
echo "environ of child:"; tr '\0' '\n' < /proc/$child/environ 2>/dev/null | grep -c TURN_MARK || true
tr '\0' '\n' < /proc/$child/environ 2>/dev/null | grep TURN_MARK || echo "(no TURN_MARK in child environ)"
kill -KILL $child 2>/dev/null; kill -KILL -- -"$(ps -o pgid= -p $child | tr -d ' ')" 2>/dev/null
