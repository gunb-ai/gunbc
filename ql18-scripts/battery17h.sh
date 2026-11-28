#!/usr/bin/env bash
# battery17h.sh -- quiet-lynx-18 RESUME-2 (from battery17f, which died at L5 rowgate on a set -u same-statement local expansion bug (line 111: label unbound); L5 had ALREADY executed with rc=1 typed refusal before the death and is re-evaluated from saved files, not re-run) at head 8e972e9f10f2a10bf0e2081b3a4ccce9ba823cc4.
# Runner 17e was killed by me (its own pid, my launch) while PARKED below-tier at probe-neg-head;
# legs L1-L4 completed there (witness x2, parse control, probe positive) and their saved out/rc
# files are re-evaluated here, never re-executed. This script runs L5-L11 with CORRECTED row-gates
# for run legs (rows = printed observation/causal lines + total lines >= 10; the claim-line gate
# from 17e only applies to claim-batch legs -- misapplied there, restated in the final block), and
# B-ruling inheritance (msg_8e46680d): L5-L8 take the 25GB tier citing measured 50GB-tier deltas of
# the SAME run_slot body (byte-identical script body; legs differ only in call/operand lines --
# printed below). L9/L10/L11 stay 50GB tier as agreed. NO gh on srv1. NO writes outside
# ~/scratch/quiet-lynx-18. Delete nothing.
set -u
export PATH="$HOME/.cargo/bin:$PATH"
S=/home/briansrls/scratch/quiet-lynx-18
T=$S/gunbc
BIN=$T/target/release/gunbc
PARSER=$S/gunbc-main-f2aa-git/target/release/gunbc
RA=dag/gunbc/roadmap/roadmap_authority.dag
TEMPLATE=$HOME/shared/node-digest/probe_template.dag
PROBE=$T/probe_ql18_17e.dag
ROWID=fleet-converge-descending-main-admit
BIN_SHA=36e7573559850548
PARSER_SHA=b895e572db532441
YML_COMMITTED=c30b728192c8f5eeb5dd5164f6c611816bf2502ac1724db81a889215a1a32f55
PROBE_SHA=6d19a593c45f32142cfdeba4e711a5d230438ce13184151f7a2fcb5d5a8bb4cb
WITOUT1=/tmp/ql18-b17e-wit-head-1.out
WITOUT2=/tmp/ql18-b17e-wit-head-2.out
OWNER=quiet-lynx-18
SCRIPT=/home/briansrls/scratch/quiet-lynx-18/battery17h.sh
FAILS=0; PREFLIGHT_ABNORMAL=0
CRITICAL=(S T BIN PARSER RA TEMPLATE PROBE ROWID BIN_SHA PARSER_SHA OWNER YML_COMMITTED PROBE_SHA WITOUT1 WITOUT2 SCRIPT)
for _v in "${CRITICAL[@]}"; do
  _val=${!_v:-}
  [ -n "$_val" ] || { echo "CRITICAL_VARIABLES empty: $_v"; PREFLIGHT_ABNORMAL=1; exit 87; }
done
trap 'rc=$?; if [ "$PREFLIGHT_ABNORMAL" = 0 ] && [ $rc -gt 2 ]; then echo "PREFLIGHT_ABNORMAL_EXIT rc=$rc line=${BASH_LINENO[0]:-?} cmd=${BASH_COMMAND:0:120}"; fi' ERR
for pair in "$BIN $BIN_SHA" "$PARSER $PARSER_SHA"; do
  set -- $pair
  [ -x "$1" ] || { echo "PREFLIGHT missing $1"; PREFLIGHT_ABNORMAL=1; exit 87; }
  got=$(sha256sum "$1" | cut -c1-16)
  [ "$got" = "$2" ] || { echo "PREFLIGHT sha mismatch $1 got=$got want=$2"; PREFLIGHT_ABNORMAL=1; exit 87; }
done
command -v cargo >/dev/null || { echo "PREFLIGHT cargo missing"; PREFLIGHT_ABNORMAL=1; exit 87; }
[ -r "$TEMPLATE" ] || { echo "PREFLIGHT template unreadable"; PREFLIGHT_ABNORMAL=1; exit 87; }
[ -r "$WITOUT1" ] && [ -r "$WITOUT2" ] || { echo "PREFLIGHT saved witness out files missing"; PREFLIGHT_ABNORMAL=1; exit 87; }
cd "$T" || { echo "PREFLIGHT cd fail"; PREFLIGHT_ABNORMAL=1; exit 87; }
headsha=$(git rev-parse HEAD)
[ "$headsha" = "8e972e9f10f2a10bf0e2081b3a4ccce9ba823cc4" ] || { echo "PREFLIGHT HEAD $headsha"; PREFLIGHT_ABNORMAL=1; exit 87; }
if [ -f "$PROBE" ]; then
  got=$(sha256sum "$PROBE" | cut -d' ' -f1)
  [ "$got" = "$PROBE_SHA" ] || { echo "PREFLIGHT stray probe sha $got != $PROBE_SHA"; PREFLIGHT_ABNORMAL=1; exit 87; }
  echo "PREFLIGHT probe reused sha=$got"
else
  echo "PREFLIGHT probe absent -- will rebuild identically at L4-echo step"
fi
echo "PREFLIGHT_OK $(date -u +%FT%TZ) BOOT=$(cat /proc/sys/kernel/random/boot_id) HEAD=$headsha"

dfmin(){
  local a b c m
  a=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G'); sleep 20
  b=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G'); sleep 20
  c=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G')
  for v in "$a" "$b" "$c"; do case "$v" in ''|*[!0-9]*) return 2 ;; esac; done
  m=$a; [ "$b" -lt "$m" ] && m=$b; [ "$c" -lt "$m" ] && m=$c
  echo "DF_TRIPLE a=${a}GB b=${b}GB c=${c}GB MIN=${m}GB"; echo "$m" > /tmp/ql18-b17e-dfmin; return 0
}
disk_gate(){ # label [tier=50] [cite]
  local label="$1" tier="${2:-50}" cite="${3:-}" attempt=0 m
  while :; do
    attempt=$((attempt+1))
    dfmin || { echo "DISK_GATE label=$label UNPARSEABLE refuse"; return 2; }
    m=$(cat /tmp/ql18-b17e-dfmin)
    if [ "$m" -ge "$tier" ]; then echo "DISK_GATE label=$label MIN=${m}GB TIER=${tier}GB GO attempt=$attempt ${cite:+CITE=$cite}"; return 0; fi
    if [ "$attempt" -ge 12 ]; then echo "DISK_GATE label=$label MIN=${m}GB BELOW_TIER queue_held attempts=$attempt"; return 1; fi
    echo "DISK_GATE label=$label MIN=${m}GB below$tier sleep=600 attempt=$attempt"; sleep 600
  done
}
slotwatch(){ while :; do
  local n=0 held=() names=""
  for w in "$HOME"/.heavy-slots/*.who; do [ -r "$w" ] || continue; n=$((n+1))
    if awk -v o="$OWNER" '$1==o{f=1} END{exit !f}' "$w"; then held+=("$n"); names="$names $(basename "$w" .who)"; fi
  done
  echo "SLOT_HELD_COUNT=${#held[@]} HELD_SLOTS=$names"; sleep 30
done; }
acq_check(){ # label needle...  (17e-proven: reads THIS run's acquisition banner from its own out file, quotes stripped)
  local label="$1"; shift
  local acq="/tmp/ql18-b17e-$label.acq"
  : > "$acq"
  grep -aE "acquired by $OWNER" "/tmp/ql18-b17e-$label.out" | tr -d '"' >> "$acq" || true
  local c
  for c in "$@"; do
    grep -qF -- "$c" "$acq" || { echo "ACQ_MISMATCH $label want='$c'"; head -c 300 "$acq"; echo; return 94; }
  done
  echo "ACQ_OK $label"
  return 0
}
run_slot(){ # label bin inner...
  local label="$1" bin="$2"; shift 2
  local out="/tmp/ql18-b17e-$label.out" rcfile="/tmp/ql18-b17e-$label.rc"
  local t0=$(du -sb "$S" "$HOME/shared/node-digest" 2>/dev/null | awk '{s+=$1} END {print s}')
  slotwatch & local SWPID=$!
  HEAVY_OWNER=$OWNER ~/bin/heavy-slot bash -lc "cd '$T' && $*" > "$out" 2>&1
  local rc=$?
  kill "$SWPID" 2>/dev/null || true; wait "$SWPID" 2>/dev/null || true
  local t1=$(du -sb "$S" "$HOME/shared/node-digest" 2>/dev/null | awk '{s+=$1} END {print s}')
  echo "RC=$rc LABEL=$label DU_AFTER_BYTES=$t1 DU_DELTA_BYTES=$((t1-t0)) SOURCE_RUN=battery17h"
  echo "$rc" > "$rcfile"
  return $rc
}
rowgate(){ # label minlines -- anti-VOID for run legs: total output lines >= min
  local label="$1" min="$2"
  local out="/tmp/ql18-b17e-$label.out"
  local n; n=$(wc -l < "$out")
  [ "$n" -ge "$min" ] || { echo "ROWGATE $label lines=$n < $min VOID"; return 1; }
  echo "ROWGATE $label lines=$n OK"; return 0
}
echo "### inheritance proof: run_slot body sha (all L5-L8 legs share this byte-identical body; only call/operand lines differ)"
[ -r "$SCRIPT" ] || { echo "PREFLIGHT script unreadable: $SCRIPT"; PREFLIGHT_ABNORMAL=1; exit 87; }
echo "SCRIPT=$SCRIPT SCRIPT_SHA256=$(sha256sum "$SCRIPT" | cut -d' ' -f1)"
SHA_17H=$(sed -n '/^run_slot()/,/^}/p' "$SCRIPT" | sha256sum | cut -d' ' -f1)
SHA_17E=$(sed -n '/^run_slot()/,/^}/p' "$S/battery17e.sh" | sha256sum | cut -d' ' -f1)
echo "RUN_SLOT_BODY_SHA256_17H=$SHA_17H"
echo "RUN_SLOT_BODY_SHA256_17E=$SHA_17E"
echo "INHERITANCE_BODY_DIFF (restricted; only SOURCE_RUN label line may differ):"
diff <(sed -n '/^run_slot()/,/^}/p' "$S/battery17e.sh") <(sed -n '/^run_slot()/,/^}/p' "$SCRIPT") || true
echo "CALL_LINES_DIFFERING:"; grep -n "run_slot \|### L" "$SCRIPT" | head -20 | cut -c1-150

echo "### L4-echo rebuild probe if absent (same recipe, same sha as battery17e PROBE_SHA)"
if [ ! -f "$PROBE" ]; then
  { sed "s/^module probe_node_digest_batch/module probe_ql18_17e/" "$TEMPLATE"
    echo "fn n_mine() -> CliWireResponse { probe(id: \"$ROWID\") }"
    echo 'fn n_missing() -> CliWireResponse { probe(id: "no_such_node_zzz_not_a_real_id") }'
  } > "$PROBE" || { echo "PROBE_BUILD_FAIL"; exit 88; }
  got=$(sha256sum "$PROBE" | cut -d' ' -f1)
  [ "$got" = "$PROBE_SHA" ] || { echo "PROBE_REBUILD_SHA $got != $PROBE_SHA"; exit 88; }
  echo "PROBE_REBUILT sha=$got"
fi
echo "L4_REEVAL (from saved battery17e files, no re-execution): rc=$(cat /tmp/ql18-b17e-probe-pos-head.rc 2>/dev/null) digest=$(grep -aoE '^[0-9a-f]{16}$' /tmp/ql18-b17e-probe-pos-head.out 2>/dev/null | head -1) lines=$(wc -l < /tmp/ql18-b17e-probe-pos-head.out)"
DIGEST_HEAD=$(grep -aoE "^[0-9a-f]{16}$" /tmp/ql18-b17e-probe-pos-head.out | head -1)
[ -n "$DIGEST_HEAD" ] || { echo "FAIL L4 digest missing in saved out"; FAILS=$((FAILS+1)); }

echo "### L5 probe negative at head: RE-EVAL from saved battery17f execution (typed refusal captured; no re-run)"
rc=$(cat /tmp/ql18-b17e-probe-neg-head.rc); out=/tmp/ql18-b17e-probe-neg-head.out
echo "L5_REEVAL rc=$rc SOURCE_RUN=battery17f (executed 12:0xZ leg; ACQ_OK probe-neg-head printed in battery17f.log)"
rowgate probe-neg-head 10 || FAILS=$((FAILS+1))
{ [ "$rc" != 0 ] && grep -qF "cause: no_such_roadmap_node_id" "$out" && grep -qF "exiting 1 rather than printing nothing" "$out"; } || { echo "FAIL L5-reeval rc=$rc"; FAILS=$((FAILS+1)); }
grep -aE "no_such_roadmap_node_id|exiting 1 rather" "$out" | head -3 | cut -c1-200

echo "### L6 parse control via RELEASED parser (b895e572, main lineage 9e1a534e)"
disk_gate parse-ra-release 25 "B msg_8e46680d inheritance: body byte-identical to measured leg battery17e/parse-ra-head (50GB-tier measured DU_DELTA_BYTES=252, SOURCE_RUN=battery17e); diff restricted to operand lines (binary path only; entry/function identical)" || { echo "QUEUE_HELD"; exit 93; }
run_slot parse-ra-release "$PARSER" "\"$PARSER\" run --source-root dag --source-root src/v2 --entry $RA --function definitely_not_a_function_name_zz"
rc=$?
acq_check parse-ra-release "--function definitely_not_a_function_name_zz" || exit 94
rowgate parse-ra-release 10 || FAILS=$((FAILS+1))
{ [ "$rc" = 1 ] && grep -qF "definitely_not_a_function_name_zz" "/tmp/ql18-b17e-parse-ra-release.out"; } || { echo "FAIL parse-ra-release rc=$rc"; FAILS=$((FAILS+1)); }
grep -ah "definitely_not_a_function_name_zz" /tmp/ql18-b17e-parse-ra-release.out | head -1 | cut -c1-220

echo "### L7 probe positive via RELEASED parser (digest cross-check vs L4)"
disk_gate probe-pos-release 25 "B msg_8e46680d inheritance: body byte-identical to measured leg battery17e/probe-pos-head (DU_DELTA_BYTES=288, SOURCE_RUN=battery17e); diff restricted to operand lines (binary path; label; out path)" || { echo "QUEUE_HELD"; exit 93; }
run_slot probe-pos-release "$PARSER" "\"$PARSER\" run --source-root dag --source-root src/v2 --entry probe_ql18_17e.dag --function n_mine"
rc=$?
acq_check probe-pos-release "--function n_mine" || exit 94
rowgate probe-pos-release 10 || FAILS=$((FAILS+1))
DIGEST_REL=$(grep -aoE "^[0-9a-f]{16}$" /tmp/ql18-b17e-probe-pos-release.out | head -1)
{ { [ "$rc" = 0 ] || [ "$rc" = 2 ]; } && [ -n "$DIGEST_REL" ]; } || { echo "FAIL probe-pos-release rc=$rc digest_empty=$([ -z "$DIGEST_REL" ] && echo yes || echo no)"; FAILS=$((FAILS+1)); }
echo "DIGESTS head=$DIGEST_HEAD release=$DIGEST_REL cross_binary_match=$([ -n "$DIGEST_HEAD" ] && [ "$DIGEST_HEAD" = "$DIGEST_REL" ] && echo YES || echo NO)"

echo "### L8 probe negative via RELEASED parser"
disk_gate probe-neg-release 25 "B msg_8e46680d inheritance: body byte-identical to measured legs battery17e/probe-pos-head + battery17f/probe-neg-head (288B class, SOURCE_RUN named in each RC line); diff restricted to operand lines (binary path; function; label)" || { echo "QUEUE_HELD"; exit 93; }
run_slot probe-neg-release "$PARSER" "\"$PARSER\" run --source-root dag --source-root src/v2 --entry probe_ql18_17e.dag --function n_missing"
rc=$?
acq_check probe-neg-release "--function n_missing" || exit 94
rowgate probe-neg-release 10 || FAILS=$((FAILS+1))
{ [ "$rc" != 0 ] && grep -qF "cause: no_such_roadmap_node_id" "/tmp/ql18-b17e-probe-neg-release.out" && grep -qF "exiting 1 rather than printing nothing" "/tmp/ql18-b17e-probe-neg-release.out"; } || { echo "FAIL probe-neg-release rc=$rc"; FAILS=$((FAILS+1)); }
grep -aE "no_such_roadmap_node_id|exiting 1 rather" /tmp/ql18-b17e-probe-neg-release.out | head -3 | cut -c1-200
rm -f "$PROBE"
git status --porcelain | grep . && { echo "FAIL tree dirty at end (probe not cleaned)"; FAILS=$((FAILS+1)); }

echo "### L9 byte-exact regen control (tip-built generator b895e572 over head tree; restore after) 50GB tier"
disk_gate regen-e 50 || { echo "QUEUE_HELD"; exit 93; }
YMLSHA0=$(sha256sum .github/workflows/fleet-converge.yml | cut -d' ' -f1)
[ "$YMLSHA0" = "$YML_COMMITTED" ] || { echo "FAIL regen-e yml-before $YMLSHA0 != committed $YML_COMMITTED"; FAILS=$((FAILS+1)); }
run_slot regen-e "$PARSER" "\"$PARSER\" run --source-root dag --source-root src/v2 --entry dag/gunbc/instruments/generated_artifact_gate.dag --function main_wet_one --arg path=.github/workflows/fleet-converge.yml"
rc=$?
acq_check regen-e "--function main_wet_one" "fleet-converge.yml" || exit 94
rowgate regen-e 20 || FAILS=$((FAILS+1))
if grep -q "error\[" /tmp/ql18-b17e-regen-e.out; then echo "FAIL regen-e error[ present"; FAILS=$((FAILS+1)); fi
AFTER=$(sha256sum .github/workflows/fleet-converge.yml | cut -d' ' -f1)
git checkout -- .github/workflows/fleet-converge.yml 2>/dev/null
echo "BYTE_EXACT regen-e committed_sha=$YML_COMMITTED regen_sha=$AFTER match=$([ "$AFTER" = "$YML_COMMITTED" ] && echo YES || echo NO)"
[ "$AFTER" = "$YML_COMMITTED" ] || FAILS=$((FAILS+1))

echo "### L10/L11 c5 wet pairs (RP pinned from live receipt; VOID on race) 50GB tier"
PD=/tmp/fleet-converge-plan/plan_receipt.json
[ -r "$PD" ] || { echo "FAIL c5 production receipt unreadable $PD"; FAILS=$((FAILS+1)); }
sha_a=$(sha256sum "$PD" | cut -d' ' -f1)
RP=$(grep -o '"run_revision": *"[0-9a-f]\{40\}"' "$PD" | head -1 | grep -o '[0-9a-f]\{40\}')
[ -n "$RP" ] || { echo "FAIL c5 RP empty from $PD"; FAILS=$((FAILS+1)); }
git fetch origin main >/dev/null 2>&1 || echo "NOTE c5 fetch origin main rc=$?"
MAIN=$(git rev-parse refs/remotes/origin/main)
git cat-file -e "$RP^{commit}" 2>/dev/null || git fetch origin "$RP" 2>/dev/null || true
ANC=$(git merge-base --is-ancestor "$RP" "$MAIN" && echo YES || echo NO)
echo "C5_PIN receipt_sha=$sha_a RP=$RP MAIN=$MAIN ancestry_RP_in_main=$ANC"
HEADREF=$(git symbolic-ref HEAD)
runleg(){ # label sha   (c5 legs: GITHUB_SHA env; HEAD temporarily at RP; restored after)
  local label="$1" sha="$2"
  local out="/tmp/ql18-b17e-$label.out" rcfile="/tmp/ql18-b17e-$label.rc"
  disk_gate "$label" 50 || { echo "QUEUE_HELD"; exit 93; }
  git update-ref --no-deref HEAD "$RP" >/dev/null 2>&1
  echo "checkout_HEAD_now=$(git rev-parse HEAD) (expected == plan revision $RP)"
  local t0=$(du -sb "$S" "$HOME/shared/node-digest" 2>/dev/null | awk '{s+=$1} END {print s}')
  slotwatch & local SWPID=$!
  HEAVY_OWNER=$OWNER ~/bin/heavy-slot bash -lc "cd '$T' && GITHUB_SHA=$sha \"$BIN\" run --source-root dag --source-root src/v2 --entry dag/gunbc/fleet/fleet_converge_plan_revision.dag --function verify_descending_main_at_plan_revision" > "$out" 2>&1
  local rc=$?
  kill "$SWPID" 2>/dev/null || true; wait "$SWPID" 2>/dev/null || true
  git symbolic-ref HEAD "$HEADREF" >/dev/null 2>&1; git reset --hard "$headsha" >/dev/null 2>&1
  local t1=$(du -sb "$S" "$HOME/shared/node-digest" 2>/dev/null | awk '{s+=$1} END {print s}')
  local sb; sb=$(sha256sum "$PD" | cut -d' ' -f1)
  echo "RC=$rc LABEL=$label DU_AFTER_BYTES=$t1 DU_DELTA_BYTES=$((t1-t0)) receipt_after=$sb leg_race=$([ "$sb" = "$sha_a" ] && echo NO || echo YES-VOID-EXTERNAL) SOURCE_RUN=battery17h"
  echo "$rc" > "$rcfile"
  acq_check "$label" "verify_descending_main_at_plan_revision" "GITHUB_SHA=$sha" || exit 94
  local n; n=$(wc -l < "$out")
  [ "$n" -ge 10 ] || { echo "ROWGATE $label lines=$n < 10 VOID"; return 1; }
  echo "ROWGATE $label lines=$n OK"
  grep -aE "cause:|error|admit|refus|descending" "$out" | head -3 | cut -c1-190
  return $rc
}
runleg c5-K "$MAIN"; rcK=$?
[ "$rcK" = 0 ] || { echo "FAIL c5-K rc=$rcK"; FAILS=$((FAILS+1)); }
runleg c5-L "$RP"; rcL=$?
[ "$rcL" = 0 ] || { echo "FAIL c5-L rc=$rcL"; FAILS=$((FAILS+1)); }

echo "### FINAL restatements (from saved battery17e files; no re-execution)"
for pair in "wit-head-1 $WITOUT1" "wit-head-2 $WITOUT2"; do
  set -- $pair; lbl=$1; f=$2
  held=$(grep -ac "HELD outcome=Pass" "$f"); fail=$(grep -ac "outcome=Fail" "$f"); unobs=$(grep -ac "outcome=Unobserved" "$f")
  rc=$(cat "/tmp/ql18-b17e-$lbl.rc" 2>/dev/null)
  echo "WITNESS_ROWS $lbl rc=$rc HELD_30=$held FAIL_0=$fail UNOBS_0=$unobs"
  [ "$rc" = 0 ] && [ "$held" = 30 ] && [ "$fail" = 0 ] && [ "$unobs" = 0 ] || FAILS=$((FAILS+1))
done
if diff -q <(grep -a "test/claim/fleet_converge_descending_main_admit_witness:" "$WITOUT1") <(grep -a "test/claim/fleet_converge_descending_main_admit_witness:" "$WITOUT2") >/dev/null; then
  echo "DETERMINISM run1==run2 claim-line sequence identical"
else
  echo "DETERMINISM DIVERGENCE between run1 and run2 -- investigate"; FAILS=$((FAILS+1))
fi
git status --porcelain | grep . && { echo "FAIL tree dirty at finish"; FAILS=$((FAILS+1)); }
echo "B17H_FINAL FAILS=$FAILS $(date -u +%FT%TZ)"
[ "$FAILS" = 0 ] && exit 0 || exit 1
