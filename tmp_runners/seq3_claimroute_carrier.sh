#!/bin/bash
# still-cat-267 sequence: claim-route test-verb on slice-matched -h1 binary, then carrier_shape deciding re-run.
# Append-only rows, unique files, inode pinned; never measures with missing/mismatched inputs.
H1=/home/briansrls/.worktrees/gunbc/still-cat-267-h1
AB=/home/briansrls/.worktrees/gunbc/still-cat-267-ab
ROWS1=$H1/tmp_claimroute2_rows.tsv
ROWS2=$AB/tmp_carrier_rerun_rows.tsv
[ -f "$ROWS1" ] || echo -e "ts\thead\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload\tdriver_sha256\thost\tinode0\tinode1\tattempt" >> "$ROWS1"
[ -f "$ROWS2" ] || echo -e "ts\thead\tleg\trc\twall_s\tpeak_rss_kb\tmemavail_kb\tload\tdriver_sha256\thost\tinode0\tinode1\tinstrument_sha256" >> "$ROWS2"

run_leg () { # tree driver entry head rows outpre leg [extra...]
  local TREE=$1 DRIVER=$2 ENTRY=$3 HEADL=$4 ROWS=$5 OPRE=$6 L=$7; shift 7
  local INODE0=$(stat -c %i "$ROWS")
  local TS=$(date -u +%Y-%m-%dT%H:%M:%SZ); local T0=$(date +%s); local PEAK=0
  ( cd "$TREE" && ulimit -v 23068672; GUNBC_ROOT=$TREE timeout -k 30 3000 "$DRIVER" "$@" ) > "$OPRE.$L.out" 2>&1 &
  local PID=$!
  while kill -0 $PID 2>/dev/null; do
    local R=$(awk '/VmRSS/{print $2}' /proc/$PID/status 2>/dev/null); [ -n "$R" ] && [ "$R" -gt "$PEAK" ] && PEAK=$R
    sleep 10
  done
  wait $PID; local RC=$?; local T1=$(date +%s)
  local MEM=$(awk '/MemAvailable/{print $2}' /proc/meminfo); local LOAD=$(cut -d' ' -f1-3 /proc/loadavg)
  local DSHA=$(sha256sum "$DRIVER" | cut -d' ' -f1)
  local INODE1=$(stat -c %i "$ROWS")
  echo -e "$TS\t$HEADL\t$L\t$RC\t$((T1-T0))\t$PEAK\t$MEM\t$LOAD\t$DSHA\te4cade53fc21\t$INODE0\t$INODE1\t$*" >> "$ROWS"
  return $RC
}

# stage 1: wait for -h1 build to finish
while pgrep -x cargo >/dev/null || pgrep -x rustc >/dev/null; do sleep 60; done
BIN=$H1/target-claim/release/gunbc
if [ ! -x "$BIN" ]; then echo -e "$(date -u +%Y-%m-%dT%H:%M:%SZ)\t3cce3733643\tclaimroute2\t9\t0\t0\t0\t0\tNO_BINARY\te4cade53fc21\t0\t0\tbuild-failed" >> "$ROWS1"; echo BINARY_MISSING > $H1/tmp_seq3_done; exit 1; fi
DSHA=$(sha256sum $BIN | cut -d' ' -f1)

# stage 2: claim route, attempt 1 = manager target string
cd $H1
run_leg "$H1" "$BIN" "" 3cce3733643f98b8e0aa3f7dbf17b650d44fee4c "$ROWS1" "$H1/tmp_claimroute2" claimroute2 test //test/claim/occurrence_transport_clause_d_acceptance:all
RC1=$?
if [ $RC1 -ne 0 ]; then
  run_leg "$H1" "$BIN" "" 3cce3733643f98b8e0aa3f7dbf17b650d44fee4c "$ROWS1" "$H1/tmp_claimroute2" claimroute2_dag test //dag/test/claim/occurrence_transport_clause_d_acceptance:all
  RC2=$?
  [ $RC2 -ne 0 ] && echo -e "$(date -u +%Y-%m-%dT%H:%M:%SZ)\t3cce3733643\tclaimroute2\t9\t0\t0\t0\t0\t$DSHA\te4cade53fc21\t0\t0\tboth-target-strings-refused rc1=$RC1 rc2=$RC2" >> "$ROWS1"
fi

# stage 3: node clear, then carrier_shape deciding re-run on -ab with tracked instrument entry
while pgrep -x gunbc >/dev/null || pgrep -x cargo >/dev/null || pgrep -x rustc >/dev/null; do sleep 60; done
sleep 30
INST=$AB/dag/gunbc/instruments/reference_derived_pool_residency.dag
INSTSHA=$(sha256sum "$INST" | cut -d' ' -f1)
if [ "$INSTSHA" != "4a94082ec2d81897756660d6264be65c0ea21fdabc8ab07c8f97654ff8fef25e" ]; then
  echo -e "$(date -u +%Y-%m-%dT%H:%M:%SZ)\t591c6260725\tcarrier_shape_rerun\t9\t0\t0\t0\t0\t5b904d49db30\te4cade53fc21\t0\t0\tINSTRUMENT_SHA_MISMATCH_$INSTSHA" >> "$ROWS2"
  echo INSTRUMENT_MISMATCH > $H1/tmp_seq3_done; exit 1
fi
run_leg "$AB" "$AB/target/release/gunbc" "" 591c6260725df830c83ff008c6f5a3ef0596054a "$ROWS2" "$AB/tmp_carrier_rerun" carrier_shape_rerun "$INST" carrier_shape
# append instrument sha to the row's last field already holds entry+leg; add via extra row field
echo DONE > $H1/tmp_seq3_done
