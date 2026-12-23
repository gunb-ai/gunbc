#!/usr/bin/env bash
# heavy-fifo.sh -- first-come-first-served turns on the node's heavy slots.
#
# Usage: heavy-fifo.sh <session-id> <step-name> <command> [args...]
#
# The host admits up to HEAVY_SLOTS heavy turns at once (operator, 2026-12-18:
# use the host's memory). Each slot is a kernel flock; slot 0 is the original
# .heavy-lock, so a caller of the older one-slot script, or a raw flock, still
# excludes against slot 0. Order is by numbered ticket: only the oldest queued
# ticket may take a slot. A slot past the first is taken only while the host
# has memory to spare (same reading as heavy-gate.sh) and not within
# HEAVY_GRANT_SPACING seconds of the previous grant, so a turn that has just
# started can reach its working size before the next is admitted.
#
# A queued ticket is the file .heavy-queue/<number>; when its turn starts the
# file becomes .heavy-queue/run-<number>, so `cat .heavy-queue/run-*` lists the
# turns running now (heavy-status.sh prints that and the queue).
#
# Liveness across containers cannot use pids, so a ticket is live while its
# file's mtime is fresh: a heartbeat touches it every 20 s. A ticket untouched
# for 300 s is dropped by the next waiter.
#
# HEAVY_FIFO_KEEP=<number> re-enters the queue at a ticket number this session
# already held (used once, to move a waiter from the one-slot script to this
# one without losing its place).
set -u
if [ $# -lt 3 ]; then
  echo "usage: $0 <session-id> <step-name> <command> [args...]" >&2
  exit 2
fi
SESSION=$1; STEP=$2; shift 2
if [ -n "${HEAVY_FIFO_TURN:-}" ]; then
  echo "heavy-fifo: refusing a nested turn: this process already runs inside heavy-fifo turn '$HEAVY_FIFO_TURN', and queueing again would wait on its own lock forever. Run the work directly inside the turn." >&2
  exit 3
fi
if ! command -v -- "$1" >/dev/null 2>&1; then
  echo "heavy-fifo: refusing before queueing: command '$1' is not executable here. Pass the command as separate words (e.g. bash /path/script.sh), not one quoted string." >&2
  exit 127
fi

DIR=$(cd "$(dirname "$0")" && pwd)
QDIR=$DIR/.heavy-queue
COUNTER=$QDIR/counter
LASTGRANT=$QDIR/last-grant
STALE=300
SLOTS=${HEAVY_SLOTS:-8}
SPACING=${HEAVY_GRANT_SPACING:-120}
MIN_AVAIL_KB=${HEAVY_MIN_AVAIL_KB:-31457280}
mkdir -p "$QDIR" 2>/dev/null; chmod 777 "$QDIR" 2>/dev/null

now() { date -u +%Y-%m-%dT%H:%M:%SZ; }
log() { echo "heavy-fifo[$SESSION/$STEP] $(now) $*" >&2; }
slot_lock()  { if [ "$1" -eq 0 ]; then echo "$DIR/.heavy-lock"; else echo "$DIR/.heavy-lock.s$1"; fi; }
slot_owner() { if [ "$1" -eq 0 ]; then echo "$DIR/.heavy-lock.owner"; else echo "$DIR/.heavy-lock.owner.s$1"; fi; }
# Age of a file in seconds; fails (prints nothing) when the file is gone, which
# happens when another waiter reaps it between the listing and this read.
age_of() { local mt; mt=$(stat -c %Y "$1" 2>/dev/null) || return 1; [ -n "$mt" ] || return 1; echo $(( $(date +%s) - mt )); }
# Fields of /proc/<pid>/stat after the command name: state is the 1st, start time the 20th.
proc_field() { sed 's/.*) //' "/proc/$1/stat" 2>/dev/null | cut -d' ' -f"$2"; }
memory_admits() {
  local f a
  f=$(sed -n 's/^full.*avg10=\([0-9.]*\).*/\1/p' /proc/pressure/memory 2>/dev/null)
  a=$(awk '/^MemAvailable:/{print $2}' /proc/meminfo 2>/dev/null)
  [ -n "$f" ] && [ -n "$a" ] && awk -v f="$f" -v a="$a" -v m="$MIN_AVAIL_KB" 'BEGIN{exit !(f < 1.0 && a >= m)}'
}

# 1. Take a ticket: the counter is advanced under its own short flock.
KEEP=${HEAVY_FIFO_KEEP:-}
exec 8>>"$COUNTER.lock"
flock -x 8
# A missing counter restarts from the highest ticket still queued or running,
# so a wiped counter can never reissue a number that is waiting.
CUR=$(cat "$COUNTER" 2>/dev/null)
if [ -z "$CUR" ]; then
  CUR=0
  for t in "$QDIR"/[0-9]* "$QDIR"/run-[0-9]*; do
    [ -e "$t" ] || continue
    n=$((10#$(basename "$t" | sed 's/^run-//')))
    [ "$n" -gt "$CUR" ] && CUR=$n
  done
fi
if [ -n "$KEEP" ]; then
  case "$KEEP" in *[!0-9]*) echo "heavy-fifo: HEAVY_FIFO_KEEP must be a ticket number" >&2; exit 2 ;; esac
  N=$((10#$KEEP))
  if [ "$N" -lt 1 ] || [ "$N" -gt "$CUR" ]; then
    echo "heavy-fifo: HEAVY_FIFO_KEEP=$KEEP is not a ticket number that was ever issued (counter is $CUR)" >&2; exit 2
  fi
  HELD=$(printf '%s/%010d' "$QDIR" "$N")
  if [ -e "$HELD" ] && [ "$(cut -d'|' -f1 "$HELD" | tr -d ' ')" != "$SESSION" ]; then
    echo "heavy-fifo: ticket $N belongs to another session: $(cat "$HELD")" >&2; exit 2
  fi
else
  N=$((CUR + 1))
  echo "$N" > "$COUNTER"
fi
TICKET=$(printf '%s/%010d' "$QDIR" "$N")
RUNFILE=$QDIR/run-$(printf '%010d' "$N")
# The trailing "| slots" marks a ticket whose waiter can take any slot. A ticket
# without it belongs to a waiter of the one-slot script, which can only ever
# take slot 0; such a waiter is never delayed by a later ticket using slots 1+.
if [ -n "$KEEP" ] && [ -e "$TICKET" ]; then
  TICKET_LINE="$(sed 's/ | slots$//' "$TICKET") | slots"
else
  TICKET_LINE="$SESSION | $STEP | queued $(now) | slots"
fi
echo "$TICKET_LINE" > "$TICKET"
flock -u 8; exec 8>&-
if [ -n "$KEEP" ]; then log "ticket $N (kept)"; else log "ticket $N"; fi

# Heartbeat keeps the ticket fresh while THIS script lives: same pid, same
# start time, not a zombie. A reused pid has a different start time.
SELF_START=$(proc_field $$ 20)
( while [ "$(proc_field $$ 20)" = "$SELF_START" ] && [ "$(proc_field $$ 1)" != Z ]; do
    touch -c "$TICKET" "$RUNFILE" 2>/dev/null; sleep 20
  done ) &
HB=$!
SLOT=""
cleanup() {
  kill "$HB" 2>/dev/null
  rm -f "$TICKET" "$RUNFILE"
  if [ -n "$SLOT" ]; then : > "$(slot_owner "$SLOT")"; fi
}
trap cleanup EXIT
trap 'log "exiting on SIGINT"; exit 130' INT
trap 'log "exiting on SIGTERM"; exit 143' TERM
trap 'log "exiting on SIGHUP"; exit 129' HUP

# 2. Wait until ours is the oldest queued ticket, then take a free slot.
LAST=""; SAID=""
while :; do
  if [ -e "$TICKET" ]; then touch -c "$TICKET" 2>/dev/null
  else echo "$TICKET_LINE" > "$TICKET"; log "ticket $N re-asserted after being reaped"; fi
  for r in "$QDIR"/run-[0-9]*; do
    [ -e "$r" ] || continue
    age=$(age_of "$r") || continue
    if [ "$age" -gt "$STALE" ]; then log "dropping stale running mark $(basename "$r") ($(cat "$r" 2>/dev/null))"; rm -f "$r"; fi
  done
  # A turn started by the one-slot script keeps its numbered ticket while it
  # runs and names itself in slot 0's owner file; it is running, not queued.
  OLDRUN=$(sed -n 's/.*| ticket \([0-9]*\) | via heavy-fifo$/\1/p' "$(slot_owner 0)" 2>/dev/null)
  HEAD=""; HEAD_ANY=""
  for t in "$QDIR"/[0-9]*; do
    [ -e "$t" ] || continue
    age=$(age_of "$t") || continue
    if [ "$age" -gt "$STALE" ]; then
      log "dropping stale ticket $(basename "$t") ($(cat "$t" 2>/dev/null)), idle ${age}s"
      rm -f "$t"; continue
    fi
    if [ -n "$OLDRUN" ] && [ "$((10#$(basename "$t")))" -eq "$OLDRUN" ] && [ "$t" != "$TICKET" ]; then continue; fi
    [ -n "$HEAD" ] || HEAD=$t
    if [ -z "$HEAD_ANY" ]; then case "$(cat "$t" 2>/dev/null)" in *"| slots") HEAD_ANY=$t ;; esac; fi
  done
  # Oldest ticket of all: any slot. Oldest multi-slot ticket behind one-slot
  # waiters: slots 1 and up only, which those waiters cannot use.
  FIRST=0
  if [ "$HEAD" != "$TICKET" ] && [ "$HEAD_ANY" = "$TICKET" ]; then FIRST=1; fi
  if [ "$HEAD" != "$TICKET" ] && [ "$HEAD_ANY" != "$TICKET" ]; then
    if [ "$HEAD" != "$LAST" ]; then
      log "waiting behind $(basename "$HEAD"): $(cat "$HEAD" 2>/dev/null)"; LAST=$HEAD
    fi
    sleep 5; continue
  fi
  if [ "$SAID" != head ]; then log "head of queue; waiting for a free slot"; SAID=head; fi
  i=$FIRST
  while [ "$i" -lt "$SLOTS" ]; do
    if [ "$i" -gt 0 ]; then
      # Past the first slot: only with memory to spare and not right after a grant.
      if since=$(age_of "$LASTGRANT") && [ "$since" -lt "$SPACING" ]; then break; fi
      if ! memory_admits; then
        if [ "$SAID" != mem ]; then log "slots free but memory does not admit another turn yet"; SAID=mem; fi
        break
      fi
    fi
    exec 9>>"$(slot_lock "$i")"
    if flock -n -x 9; then SLOT=$i; break; fi
    exec 9>&-
    i=$((i + 1))
  done
  [ -n "$SLOT" ] && break
  sleep 5
done

LINE="$SESSION | $STEP | acquired $(now) | ticket $N | slot $SLOT | via heavy-fifo"
echo "$LINE" > "$RUNFILE"
rm -f "$TICKET"
: > "$LASTGRANT" 2>/dev/null; chmod 666 "$LASTGRANT" 2>/dev/null
echo "$LINE" > "$(slot_owner "$SLOT")"; chmod 666 "$(slot_owner "$SLOT")" 2>/dev/null
log "acquired slot $SLOT"

# 3. Run with fd 9 closed in the child, so nothing it spawns holds the slot.
HEAVY_FIFO_TURN="$SESSION/$STEP" "$@" 9>&-
RC=$?

# 4. Release: clear the label while we still hold the slot, then unlock.
: > "$(slot_owner "$SLOT")"
rm -f "$RUNFILE"
flock -u 9; exec 9>&-
SLOT=""
log "released rc=$RC"
exit "$RC"
