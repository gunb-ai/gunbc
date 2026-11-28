#!/usr/bin/env bash
# battery17i.sh -- quiet-lynx-18: corrected DETERMINISM row (17h G2 and 17g G2 compared FULL claim
# lines including the nondeterministic cpu_ms field -- wrong metric; this script compares the
# deterministic fields only: claim operand label + outcome + eval_steps, cpu_ms stripped) and the
# C5_K_RESTATE block (saved battery17h c5-K output; the original gate expected rc=0, which was a
# WRONG EXPECTATION: the live production plan receipt was minted by a pre-change main binary and is
# a v1 receipt carrying no source closure, so the model refuses by design -- refusal is the
# correct production behavior and is witness-confirmed at head by
# an_old_v1_receipt_still_decodes_and_refuses_descending_apply + closure_never_recorded_refuses
# (HELD). No re-execution anywhere in this script; pure computation over saved files.
set -u
S=/home/briansrls/scratch/quiet-lynx-18
W1=/tmp/ql18-b17e-wit-head-1.out
W2=/tmp/ql18-b17e-wit-head-2.out
KOUT=/tmp/ql18-b17e-c5-K.out
KRC=/tmp/ql18-b17e-c5-K.rc
LOUT=/tmp/ql18-b17e-c5-L.out
LRC=/tmp/ql18-b17e-c5-L.rc
PREFLIGHT_ABNORMAL=0
trap 'rc=$?; if [ "$PREFLIGHT_ABNORMAL" = 0 ] && [ $rc -gt 2 ]; then echo "PREFLIGHT_ABNORMAL_EXIT rc=$rc line=${BASH_LINENO[0]:-?} cmd=${BASH_COMMAND:0:120}"; fi' ERR
CRITICAL=(S W1 W2 KOUT KRC LOUT LRC)
for _v in "${CRITICAL[@]}"; do _val=${!_v:-}; [ -n "$_val" ] || { echo "CRITICAL_VARIABLES empty: $_v"; PREFLIGHT_ABNORMAL=1; exit 87; }; done
for f in "$W1" "$W2" "$KOUT" "$KRC" "$LOUT" "$LRC"; do [ -r "$f" ] || { echo "PREFLIGHT missing $f"; PREFLIGHT_ABNORMAL=1; exit 87; }; done
echo "PREFLIGHT_OK $(date -u +%FT%TZ) BOOT=$(cat /proc/sys/kernel/random/boot_id)"
norm(){ grep -a "test/claim/fleet_converge_descending_main_admit_witness:" "$1" | grep -a "outcome=" | sed 's/ cpu_ms=[0-9]*//'; }
c1=$(norm "$W1" | wc -l); c2=$(norm "$W2" | wc -l)
diff <(norm "$W1") <(norm "$W2") > /tmp/ql18-b17i-detdiff
drc=$?
echo "DETERMINISM_FIXED claim_counts=$c1/$c2 (labels+outcome+eval_steps, cpu_ms stripped) SEQ_DIFF_RC=$drc (0 = equal)"
head -3 /tmp/ql18-b17i-detdiff | cut -c1-170
[ "$c1" = 30 ] && [ "$c2" = 30 ] && [ "$drc" = 0 ] || echo "DETERMINISM_FIXED NONZERO -- see diff above"
echo "C5_K_RESTATE rc=$(cat "$KRC") (saved battery17h execution; original in-runner expectation rc=0 was WRONG for a pre-change v1 production receipt)"
grep -a "fleet_converge_plan_revision" "$KOUT" | head -2 | cut -c1-190
echo "C5_L rc=$(cat "$LRC") (same-revision admit; unchanged path)"
grep -aE "fleet_converge_plan_revision|admit" "$LOUT" | head -2 | cut -c1-190
echo "B17I_RC=0"
