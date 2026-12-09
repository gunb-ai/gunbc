#!/bin/bash
# Runs on srv2. Kills the load container on any abort edge, refused reading,
# new memory error on srv1, or loss of the sampling/SSH channel. Logs every decision.
R=$HOME/thermal-receipts/srv1-load-2026-12-09
LOG=$R/watchdog.log
BASE_CE=$1; BASE_MF=$2
say(){ echo "$(date -u +%Y-%m-%dT%H:%M:%SZ) $*" >> $LOG; }
kill_load(){ say "KILL: $*"; timeout 30 ssh -o BatchMode=yes srv1 'docker kill gunbc-thermal-load-srv1' >> $LOG 2>&1; say "kill rc=$?"; touch $R/KILLED; }
say "watchdog start baseline CE=$BASE_CE MF=$BASE_MF"
seen=0; last_new=$(date +%s); ssh_fail=0; killed=0
while [ ! -f $R/STOP_WATCHDOG ]; do
  n=$(ls $R/samples 2>/dev/null | grep -c '^sample-')
  now=$(date +%s)
  if [ "$n" -gt "$seen" ]; then
    for f in $(ls $R/samples | grep '^sample-' | sort | tail -n $((n-seen))); do
      line=$(cat $R/samples/$f)
      verdict=${line##*| }
      if [ "$verdict" != "within edges" ]; then
        say "sample $f verdict: $verdict"
        [ $killed = 0 ] && { kill_load "abort edge or refused reading in $f"; killed=1; }
      fi
    done
    seen=$n; last_new=$now
    say "samples=$n ok-through"
  elif [ "$seen" -gt 0 ] && [ $((now-last_new)) -gt 55 ] && [ ! -f $R/samples/summary.txt ]; then
    say "no new sample for $((now-last_new)) s"
    [ $killed = 0 ] && { kill_load "sampling channel lost >3 sample intervals"; killed=1; }
  fi
  out=$(timeout 25 ssh -o BatchMode=yes srv1 'journalctl -k -b --no-pager 2>/dev/null | grep -c "CE single-bit ECC"; journalctl -k -b --no-pager 2>/dev/null | grep -c "Memory failure"; true' 2>/dev/null)
  if [ $? -ne 0 ] || [ -z "$out" ]; then
    ssh_fail=$((ssh_fail+1)); say "ssh check failed ($ssh_fail)"
    [ $ssh_fail -gt 2 ] && [ $killed = 0 ] && { kill_load "ssh channel lost"; killed=1; }
  else
    ssh_fail=0
    ce=$(echo "$out" | sed -n 1p); mf=$(echo "$out" | sed -n 2p)
    if [ "$ce" -gt "$BASE_CE" ] || [ "$mf" -gt "$BASE_MF" ]; then
      say "memory errors CE=$ce MF=$mf (baseline $BASE_CE/$BASE_MF)"
      [ $killed = 0 ] && { kill_load "new memory error on srv1"; killed=1; }
    fi
  fi
  sleep 10
done
say "watchdog stop"
