#!/usr/bin/env bash
# gate_rereval.sh -- quiet-lynx-18: recomputes the witness-batch rows-gate from the SAVED
# out/rc files of battery17e (no re-execution). Gate rules per B msg_661f644c: gate on ROWS;
# wrapper rc is not a verdict. PASS requires: rc file == 0 AND exactly 30 lines
# 'HELD outcome=Pass' AND 0 lines 'outcome=Fail' AND 0 'unobserved' AND ACQ_OK printed in log.
set -u
S=/home/briansrls/scratch/quiet-lynx-18
LOG=$S/battery17e.log
PREFLIGHT_ABNORMAL=0
CRITICAL=(S LOG)
for _v in "${CRITICAL[@]}"; do _val=${!_v:-}; [ -n "$_val" ] || { echo "CRITICAL_VARIABLES empty: $_v"; PREFLIGHT_ABNORMAL=1; exit 87; }; done
[ -r "$LOG" ] || { echo "LOG unreadable"; exit 87; }
for label in wit-head-1 wit-head-2; do
  out=/tmp/ql18-b17e-$label.out
  rcfile=/tmp/ql18-b17e-$label.rc
  [ -r "$out" ] && [ -r "$rcfile" ] || { echo "REREVAL $label MISSING_FILES"; continue; }
  rc=$(cat "$rcfile")
  held=$(grep -ac "HELD outcome=Pass" "$out" || true)
  fail=$(grep -ac "outcome=Fail" "$out" || true)
  unobs=$(grep -ac "outcome=Unobserved" "$out" || true)
  acq=$(grep -ac "ACQ_OK $label" "$LOG" || true)
  route=$(grep -ac "claim route:" "$out" || true)
  verdict=PASS
  { [ "$rc" = 0 ] && [ "$held" = 30 ] && [ "$fail" = 0 ] && [ "$unobs" = 0 ] && [ "$acq" = 1 ] && [ "$route" = 1 ]; } || verdict=FAIL
  echo "REREVAL $label rc=$rc HELD_30=$held FAIL_0=$fail UNOBS=$unobs ACQ_OK=$acq ROUTE_LINE=$route GATE=$verdict (rows recomputed from saved out/rc files; no re-execution)"
done
# Determinism check: claim-line sequence identical between run 1 and run 2.
o1=/tmp/ql18-b17e-wit-head-1.out; o2=/tmp/ql18-b17e-wit-head-2.out
if [ -r "$o1" ] && [ -r "$o2" ]; then
  if diff -q <(grep -a "test/claim/fleet_converge_descending_main_admit_witness:" "$o1") <(grep -a "test/claim/fleet_converge_descending_main_admit_witness:" "$o2") >/dev/null; then
    echo "DETERMINISM run1==run2 claim-line sequence identical"
  else
    echo "DETERMINISM DIVERGENCE between run1 and run2 claim lines -- investigate"
  fi
fi
# Probe digest cross-check (head binary vs release tip-built parser): template prints a 16-hex digest line.
dh=$(grep -aoE "^[0-9a-f]{16}$" /tmp/ql18-b17e-probe-pos-head.out 2>/dev/null | head -1)
dp=$(grep -aoE "^[0-9a-f]{16}$" /tmp/ql18-b17e-rp-probe-parse.out 2>/dev/null | head -1)
[ -n "$dh" ] && [ -n "$dp" ] && { [ "$dh" = "$dp" ] && echo "PROBE_DIGEST head=$dh release_parser=$dp MATCH" || echo "PROBE_DIGEST head=$dh release_parser=$dp MISS"; } || echo "PROBE_DIGEST missing (head='$dh' parse='$dp') - VOID"
# Probe negative refusal cause lines:
for L in probe-neg-head rp-probe-neg-parse; do f=/tmp/ql18-b17e-$L.out; r=/tmp/ql18-b17e-$L.rc; [ -r "$f" ] && { echo "$L RC=$(cat "$r" 2>/dev/null)"; grep -ah "no_such_node_zzz_not_a_real_id" "$f" | head -1 | sed "s/^/$L CAUSE: /" | cut -c1-220; } || echo "$L out missing"; done
f=/tmp/ql18-b17e-parse-ra-head.out; [ -r "$f" ] && { echo "parse-ra-head RC=$(cat /tmp/ql18-b17e-parse-ra-head.rc 2>/dev/null)"; grep -ah "definitely_not_a_function_name_zz" "$f" | head -1 | cut -c1-220; } || echo "parse-ra-head out missing"
echo "REREVAL_RC=0"
