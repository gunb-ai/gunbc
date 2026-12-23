#!/usr/bin/env bash
# T3 remote claim leg -- the ONLY way to run a remote claim client now (fleet rules 21:4xZ, replacing the
# 4200 s in-turn rule).
#
# RUN IT OUTSIDE heavy-fifo and OUTSIDE turn-wall. A remote leg inside a turn is wrong twice over: the 88-minute
# wall kills the client mid-wait and leaves an UNKNOWN that cannot be re-sent, and it holds a heavy slot while the
# client is only queueing for a seat. Builds, heal and local control runs still go through heavy-fifo.
#
#   bash <lane>/t3_remote.sh                      # one label, the piece's witness
#   LABEL=... bash <lane>/t3_remote.sh            # a different single label
#
# Rules encoded here:
#  * GUNBC_REMOTE_CLIENT_SLOT_DIR is the SHARED slot folder, or the cap of 6 is kept per git clone. If it is not
#    present and writable from this host, DO NOT start: report the boot id to keen-otter-775 instead.
#  * GUNBC_REMOTE_CLIENT_SLOTS / GUNBC_REMOTE_CLIENT_WORKTREE_SLOTS are never raised.
#  * never start while MemAvailable is under 30 GB; never kill a client that is already running.
#  * one client per PR, one label per run; outer timeout 14400 s is a safety stop only.
#  * re-send only on the classifier's RESEND= line, at most one further run, and the first receipt goes to
#    keen-otter-775 verbatim (argv redacted) BEFORE that run.
set -uo pipefail
WT=${WT:-/home/briansrls/.worktrees/gunbc/bold-dove-139-merge}
LANE=/home/briansrls/.worktrees/gunbc/bold-dove-139-lane
LABEL=${LABEL:-'//test/claim/provider_expansion_single_acquisition_witness:all'}
SLOT_DIR=${GUNBC_REMOTE_CLIENT_SLOT_DIR:-/home/briansrls/gunbc/.git/gunbc-remote-client-slots}
BIN=${BIN:-$WT/target/release/gunbc}
STAMP=$(date -u +%Y%m%dT%H%M%SZ)
LOG=$LANE/t3_remote_$STAMP.log
mkdir -p "$LANE"

fail() { echo "t3_remote: REFUSED -- $*" >&2; exit 40; }

cd "$WT" || fail "no checkout at $WT"

echo "== preflight =="
echo "host boot_id=$(cat /proc/sys/kernel/random/boot_id) start=$(date -u +%FT%TZ)"

# shared slot folder, or the client's cap of 6 is kept per clone
[ -d "$SLOT_DIR" ] || { echo "t3_remote: the shared slot dir $SLOT_DIR does not exist on this host. DO NOT start."; echo "  report your boot id to keen-otter-775: $(cat /proc/sys/kernel/random/boot_id)"; exit 41; }
[ -w "$SLOT_DIR" ] || { echo "t3_remote: the shared slot dir $SLOT_DIR is not writable here. DO NOT start."; echo "  report your boot id to keen-otter-775: $(cat /proc/sys/kernel/random/boot_id)"; exit 41; }
echo "slot dir: $SLOT_DIR (exists, writable; $(ls -1 "$SLOT_DIR" | wc -l) entries)"

# memory gate
avail_kb=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
avail_gb=$((avail_kb / 1048576))
[ "$avail_gb" -ge 30 ] || fail "MemAvailable is ${avail_gb} GB, under the 30 GB floor"
echo "MemAvailable: ${avail_gb} GB"

# one remote client at a time per PR: look for another live client carrying MY label
others=$(pgrep -f "test $LABEL" | grep -v "^$$\$" || true)
if [ -n "$others" ]; then
  for p in $others; do
    cmd=$(tr '\0' ' ' < "/proc/$p/cmdline" 2>/dev/null || true)
    case "$cmd" in *"$LABEL"*) echo "t3_remote: a client is already running for this label (pid $p). NOT starting, NOT killing it."; exit 42;; esac
  done
fi

# identity: the client must be a clean build of the head being certified
dirty=$(git status --porcelain)
[ -z "$dirty" ] || { printf 't3_remote: the checkout is dirty:\n%s\n' "$dirty"; exit 43; }
[ -x "$BIN" ] || fail "no binary at $BIN (build it from the head first, inside a heavy-fifo turn)"
head=$(git rev-parse HEAD)
ver=$("$BIN" --version 2>&1 | tr -d '\r')
printf 'binary --version: %s\nHEAD:             %s\n' "$ver" "$head"
case "$ver" in *dirty*) fail "the binary reports -dirty; a dirty intermediate may not certify a result";; esac
[ "$ver" = "$head" ] || fail "the binary is not a clean build of the head being certified"
echo "argv (logged verbatim, one label): $BIN test $LABEL"

# the mandated launch form: detached from this session, its own timeout, no stdin
GUNBC_REMOTE_CLIENT_SLOT_DIR="$SLOT_DIR" setsid nohup timeout --kill-after=60 14400 \
  "$BIN" test "$LABEL" > "$LOG" 2>&1 < /dev/null &
client=$!
echo "launched: pid=$client log=$LOG"
echo "$client" > "$LANE/t3_remote_client.pid"

# watch by the exact pid we started. kill -0 asks, it does not signal; the client is never killed here.
watched=0
while kill -0 "$client" 2>/dev/null; do
  sleep 30
  watched=$((watched + 30))
  if [ "$watched" -ge 15000 ]; then
    echo "t3_remote: still alive past the safety stop ($watched s). Leaving it running (never kill a client);"
    echo "  classify later with: python3 $LANE/t3_classify.py $LOG <receipt>"
    exit 0
  fi
done
wait "$client" 2>/dev/null
rc=$?
echo "client finished rc=$rc after ${watched}s end=$(date -u +%FT%TZ)"

echo "== classification (answer first, banner ignored) =="
latest=$(ls -1t "$WT/.gunbc-remote-receipts/" 2>/dev/null | head -1)
receipt=""
if [ -n "$latest" ]; then receipt="$WT/.gunbc-remote-receipts/$latest"; echo "receipt: $receipt"; fi
python3 "$LANE/t3_classify.py" --rc "$rc" "$LOG" "$receipt"
crc=$?
echo "classifier rc=$crc"
if [ -n "$receipt" ]; then
  echo "== receipt copy for the manager (check for secrets before sending; argv redact per instruction) =="
  echo "  cp $receipt $LANE/ && redact the argv field, then send verbatim"
fi
exit "$crc"
