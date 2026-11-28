#!/usr/bin/env bash
# battery17j.sh -- quiet-lynx-18: FINAL-block prints required by A riders (msg_c110a001):
# (R1) RAW operand strings for every claim-route leg (the L0-resolved witness operands + the c5
#     run-leg acquisition banners) so the //test/claim/<module>:<fn> form is in evidence; guard
#     prints counts for bare-form or :all: forms (must be 0).
# (R3) negative-control TEXT gates: c5-K must carry the exact refusal sentence; c5-L must carry
#     its admit-path observation; probe/parse negatives matched refusal TEXT in-runner too
#     (re-printed here from saved files). Pure computation over saved files; no slot, no exec.
set -u
S=/home/briansrls/scratch/quiet-lynx-18
OPS=/tmp/ql18-b17e-operands.txt
KOUT=/tmp/ql18-b17e-c5-K.out; KRC=/tmp/ql18-b17e-c5-K.rc
LOUT=/tmp/ql18-b17e-c5-L.out; LRC=/tmp/ql18-b17e-c5-L.rc
NOUT=/tmp/ql18-b17e-probe-neg-head.out; ROUT=/tmp/ql18-b17e-parse-ra-release.out
PREFLIGHT_ABNORMAL=0
trap 'rc=$?; if [ "$PREFLIGHT_ABNORMAL" = 0 ] && [ $rc -gt 2 ]; then echo "PREFLIGHT_ABNORMAL_EXIT rc=$rc line=${BASH_LINENO[0]:-?} cmd=${BASH_COMMAND:0:120}"; fi' ERR
CRITICAL=(S OPS KOUT KRC LOUT LRC NOUT ROUT)
for _v in "${CRITICAL[@]}"; do _val=${!_v:-}; [ -n "$_val" ] || { echo "CRITICAL_VARIABLES empty: $_v"; PREFLIGHT_ABNORMAL=1; exit 87; }; done
echo "PREFLIGHT_OK $(date -u +%FT%TZ) BOOT=$(cat /proc/sys/kernel/random/boot_id)"
echo "### R1 raw operands (claim-route legs)"
n_tot=$(wc -l < "$OPS")
n_fn=$(grep -cE "^//test/claim/fleet_converge_descending_main_admit_witness:[a-z0-9_]+$" "$OPS" || true)
n_bare=$(grep -cE "^//test/claim/[a-z0-9_/]+$" "$OPS" || true)
n_dag=$(grep -cE "^//dag/" "$OPS" || true)
n_all=$(grep -c ":all:" "$OPS" || true)
echo "OPERANDS total=$n_tot wellformed_fn_form=$n_fn bare_module=$n_bare dag_prefixed=$n_dag all_form=$n_all"
[ "$n_tot" = 30 ] && [ "$n_fn" = 30 ] && [ "$n_bare" = 0 ] && [ "$n_dag" = 0 ] && [ "$n_all" = 0 ] && echo "R1_OPERAND_FORMS_OK" || { echo "R1_OPERAND_FORMS_FAIL"; exit 1; }
echo "RAW_OPERANDS_BEGIN"; cat "$OPS"; echo "RAW_OPERANDS_END"
echo "C5_LEGS_BANNERS (run-legs, not claim-route; form in evidence):"
grep -ah "acquired by quiet-lynx-18" "$KOUT" "$LOUT" | cut -c1-220
echo "### R3 negative-control refusal TEXT gates (exact sentences, not rc alone)"
grep -qF "carries no source closure; descending-main apply is not admitted for this plan" "$KOUT" \
  && echo "C5_K_TEXT_GATE PASS exact-sentence rc=$(cat "$KRC")" || echo "C5_K_TEXT_GATE FAIL"
grep -qF "cause: no_such_roadmap_node_id" "$NOUT" && grep -qF "status: refused — exiting 1 rather than printing nothing and reporting success." "$NOUT" \
  && echo "PROBE_NEG_TEXT_GATE PASS cause+status sentences rc=$(cat "${NOUT%.out}.rc")" || echo "PROBE_NEG_TEXT_GATE FAIL"
grep -qF "no function \`definitely_not_a_function_name_zz\` is declared in the loaded closure" "$ROUT" \
  && echo "PARSE_NEG_TEXT_GATE PASS declared-cause sentence rc=$(cat "${ROUT%.out}.rc")" || echo "PARSE_NEG_TEXT_GATE FAIL"
echo "C5_L admit-path observation:"
grep -aE "^fleet_converge_plan_revision" "$LOUT" | head -2 | cut -c1-190
if grep -qF "not admitted for this plan" "$LOUT"; then echo "C5_L_ABSENCE_GATE FAIL refusal sentence present in admit leg"; else echo "C5_L_ABSENCE_GATE PASS refusal sentence absent in admit leg rc=$(cat "$LRC")"; fi
echo "B17J_RC=0"
