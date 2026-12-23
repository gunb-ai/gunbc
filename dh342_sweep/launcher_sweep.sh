#!/usr/bin/env bash
# launcher_sweep.sh <STEP> <epoch_floor> [turn_mark]
# Post-turn sweep, run by the LAUNCHER only, from OUTSIDE the turn's process group,
# after `timeout --kill-after=60 88m` returned for any reason. Kills stragglers:
#  A. recorded targets: <logs>/<step>_<epoch>_pid files + <step>_turn_pgid written by
#     the turn, both mtime-floored at (epoch_floor - 5);
#  B. FINAL-FORM marker pass: every live pid whose /proc environ carries the EXACT
#     env entry TURN_MARK=<turn_mark>, matched with bash builtins only (no tr/grep/awk
#     children, which would inherit the mark and match themselves), excluding this
#     sweep's own process group and the launcher's ancestors.
# For each target: TERM its group, wait 2 s, KILL the group, then kill the exact pid.
# Never kills by pattern. No setsid, no --foreground.
# Fleet rules (2026-12-21/22, fierce-dove-781): whole-entry match NAME=value; builtins-only
# scan; read/mapfile for /proc (bash $(<file) comes back EMPTY for /proc/pid/stat);
# read-only caps elsewhere; never kill heavy-fifo waiter.
set -u
STEP="${1:-STEP}"; EPOCH_FLOOR="${2:-0}"; TURN_MARK="${3:-}"
EV="/home/briansrls/.worktrees/gunbc/deep-hawk-342-evidence"
SELF_PID=$$
SELF_PGID=$(awk '{print $5}' "/proc/$SELF_PID/stat" 2>/dev/null)
[ -z "$SELF_PGID" ] && SELF_PGID=0

anc=" "   # ancestor pids of the sweep (launcher chain): never kill them
# NOTE: after the last ") " in /proc/pid/stat, field 1=state, 2=ppid, 3=pgid.
# (Reading ppid from field 3 walks pgids forever: 2026-12-22 defect, fixed here.)
p=$SELF_PID
_anc_i=0
while [ -n "$p" ] && [ "$p" -gt 1 ] 2>/dev/null; do
  _anc_i=$((_anc_i + 1)); [ "$_anc_i" -gt 64 ] && break
  anc="$anc$p "
  _l=$(timeout -k 2 2 env -u TURN_MARK cat "/proc/$p/stat" 2>/dev/null) || break
  [ -n "$_l" ] || break
  _rest="${_l##*) }"
  set -- $_rest
  p="${2:-}"
  case "$p" in (''|*[!0-9]*) p="";; esac
done

groups=""
pids=""
add_group() { case "$groups $1 " in *" $1 "*) ;; *) groups="$groups $1 ";; esac; }
add_pid()   { case "$pids $1 "    in *" $1 "*) ;; *)   pids="$pids $1 ";;   esac; }

# ---- A. recorded targets ----
if [ -f "$EV/logs/${STEP}_turn_pgid" ]; then
  pg_mtime=$(stat -c %Y "$EV/logs/${STEP}_turn_pgid" 2>/dev/null || echo 0)
  if [ "$pg_mtime" -ge "$((EPOCH_FLOOR - 5))" ]; then
    pg=$(tr -dc '0-9' < "$EV/logs/${STEP}_turn_pgid")
    [ -n "$pg" ] && add_group "$pg"
  else
    echo "SWEEP_SKIP stale_pgidfile file=$EV/logs/${STEP}_turn_pgid mtime=$pg_mtime floor=$EPOCH_FLOOR"
  fi
fi
while IFS= read -r f; do
  [ -n "$f" ] || continue
  p=$(tr -dc '0-9' < "$f")
  case "$p" in (''|*[!0-9]*) continue;; esac
  [ "$p" -lt 100 ] && continue
  case "$anc" in *" $p "*) continue;; esac
  add_pid "$p"
  g=$(awk '{print $5}' "/proc/$p/stat" 2>/dev/null)
  [ -n "$g" ] && add_group "$g"
done < <(find "$EV/logs" -maxdepth 1 -type f -name '*_pid' -newermt "@$((EPOCH_FLOOR - 5))" 2>/dev/null)

# ---- B. marker pass (builtins only) ----
MARK_PIDS=""
if [ -n "$TURN_MARK" ]; then
  NOW_S=$(date +%s)
  MAX_AGE=$((NOW_S - EPOCH_FLOOR + 10))
  U=$(awk '{print $1}' /proc/uptime 2>/dev/null); U=${U%.*}
  [ -z "$U" ] && U=0
  for d in /proc/[0-9]*; do
    pid=${d#/proc/}
    case "$pid" in (''|*[!0-9]*) continue;; esac
    [ "$pid" -lt 100 ] && continue
    [ "$pid" -eq "$SELF_PID" ] && continue
    case "$anc" in *" $pid "*) continue;; esac
    read -r _l < "$d/stat" 2>/dev/null || continue
    _rest="${_l##*) }"
    set -- $_rest
    st_pg="${3:-}"
    case "$st_pg" in (''|*[!0-9]*) continue;; esac
    # NOTE: do NOT skip SELF_PGID here: a marked group must die even if the sweep
    # accidentally shares it; the launcher always starts the turn in its own group
    # and invokes this sweep from `env -u TURN_MARK`, so that never happens.
    st_start="${21:-}"
    case "$st_start" in (''|*[!0-9]*) st_start=99999999;; esac
    start_s=$((st_start / 100))
    age=$((U - start_s))
    [ "$age" -gt "$MAX_AGE" ] && continue
    mapfile -d '' -t _env < "$d/environ" 2>/dev/null || continue
    hit=0
    for e in "${_env[@]}"; do
      [ "$e" = "TURN_MARK=$TURN_MARK" ] && { hit=1; break; }
    done
    [ "$hit" -eq 1 ] || continue
    MARK_PIDS="$MARK_PIDS $pid"
    add_pid "$pid"
    add_group "$st_pg"
  done
fi
echo "SWEEP_MARK_LIST step=$STEP mark=$TURN_MARK pids=[$MARK_PIDS ]"

# ---- kill: group TERM -> 2 s -> group KILL -> exact pid ----
for g in $groups; do
  case " $anc " in *" $g "*) echo "SWEEP_SKIP ancestor_group g=$g"; continue;; esac
  [ "$g" -eq "$SELF_PGID" ] && { echo "SWEEP_SKIP own_group g=$g"; continue; }
  kill -TERM -- "-$g" 2>/dev/null || kill -TERM "$g" 2>/dev/null
  echo "SWEEP_TERM step=$STEP pgid=$g"
done
[ -n "$groups" ] && sleep 2
for g in $groups; do
  case " $anc " in *" $g "*) continue;; esac
  [ "$g" -eq "$SELF_PGID" ] && continue
  kill -KILL -- "-$g" 2>/dev/null
done
LEFT=""
for p in $pids; do
  kill -0 "$p" 2>/dev/null || continue
  read -r _l < "/proc/$p/stat" 2>/dev/null || continue
  _rest="${_l##*) }"
  set -- $_rest
  st_pg="${3:-}"
  [ "$st_pg" = "$SELF_PGID" ] && continue
  case " $anc " in *" $p "*) continue;; esac
  kill -KILL "$p" 2>/dev/null && LEFT="$LEFT $p"
done
[ -n "$LEFT" ] && echo "SWEEP_KILL step=$STEP pids=[$LEFT ]"
REMAIN=""
if [ -n "$TURN_MARK" ]; then
  for p in $MARK_PIDS; do
    kill -0 "$p" 2>/dev/null && REMAIN="$REMAIN $p"
  done
  echo "SWEEP_MARK_LEFT step=$STEP remain=[$REMAIN ]"
fi
if [ -z "$LEFT" ] && [ -z "$REMAIN" ] && [ -z "$groups" ]; then echo "SWEEP_CLEAN step=$STEP"; fi
echo "SWEEP_DONE step=$STEP epoch_floor=$EPOCH_FLOOR"
