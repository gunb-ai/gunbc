#!/usr/bin/env bash
# battery17e.sh -- quiet-lynx-18 FINAL battery+parse block at head 8e972e9f10f2a10bf0e2081b3a4ccce9ba823cc4
# Legs: L1 witness batch (30 labels, fleet_converge_descending_main_admit_witness), L2 repeat
# (determinism), L3 parse control roadmap-authority undeclared-fn refusal, L4/L5 probe positive/
# negative (corpus node digest via pinned shared template), L6-L8 = L3/L4/L5 with the RELEASED
# parser (tip-built b895e572, main lineage 9e1a534e).
# House rules: CRITICAL_VARIABLES; ERR trap outside 0-2 (exit 88 path); operand resolve BEFORE
# launch (file exists + label hits EXACTLY ONCE; double-prefix refused; OK_COUNT/BAD_COUNT);
# rows-gate (claim lines + 'N claim(s): H held...' tally; rc0 rows=0 = VOID); 3x df 20s apart,
# gate on MIN >=50GB (retry <=12x600s); heavy-slot banners; exported PATH before cargo; stage rc
# propagation; du before/after + SOURCE_RUN; per-run ACQ verification of the acquisition banner
# (quote-insensitive); slot positive control printed DURING each run via watcher over
# ~/.heavy-slots/slotN.who first field. NO gh on srv1. NO writes outside ~/scratch/quiet-lynx-18.
set -u
export PATH="$HOME/.cargo/bin:$PATH"
S=/home/briansrls/scratch/quiet-lynx-18
T=$S/gunbc
BIN=$T/target/release/gunbc
PARSER=$S/gunbc-main-f2aa-git/target/release/gunbc
WITMOD=test/claim/fleet_converge_descending_main_admit_witness
WITFILE=$T/dag/$WITMOD.dag
RA=dag/gunbc/roadmap/roadmap_authority.dag
TEMPLATE=$HOME/shared/node-digest/probe_template.dag
PROBE=$T/probe_ql18_17e.dag
ROWID=fleet-converge-descending-main-admit
BIN_SHA=36e7573559850548
PARSER_SHA=b895e572db532441
YML_COMMITTED=c30b728192c8f5eeb5dd5164f6c611816bf2502ac1724db81a889215a1a32f55
OWNER=quiet-lynx-18
FAILS=0; PREFLIGHT_ABNORMAL=0
CRITICAL=(S T BIN PARSER WITMOD WITFILE RA TEMPLATE PROBE ROWID BIN_SHA PARSER_SHA OWNER YML_COMMITTED)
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
cd "$T" || { echo "PREFLIGHT cd fail"; PREFLIGHT_ABNORMAL=1; exit 87; }
headsha=$(git rev-parse HEAD)
[ "$headsha" = "8e972e9f10f2a10bf0e2081b3a4ccce9ba823cc4" ] || { echo "PREFLIGHT HEAD $headsha"; PREFLIGHT_ABNORMAL=1; exit 87; }
git status --porcelain | grep . && { echo "PREFLIGHT tree dirty"; PREFLIGHT_ABNORMAL=1; exit 87; }
[ "$(grep -c '^test fn ' "$WITFILE")" = 30 ] || { echo "PREFLIGHT witness label count != 30"; PREFLIGHT_ABNORMAL=1; exit 87; }
echo "PREFLIGHT_OK $(date -u +%FT%TZ) BOOT=$(cat /proc/sys/kernel/random/boot_id) HEAD=$headsha WITFILE=$(sha256sum "$WITFILE" | cut -d' ' -f1)"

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
  local label="$1" tier="${2:-50}" cite="${3:-}" attempt=1 m
  while :; do
    if ! dfmin; then echo "DISK_GATE label=$label UNPARSEABLE refuse"; return 2; fi
    m=$(cat /tmp/ql18-b17e-dfmin)
    if [ "$m" -ge "$tier" ]; then echo "DISK_GATE label=$label MIN=${m}GB TIER=${tier}GB GO attempt=$attempt ${cite:+CITE=$cite}"; return 0; fi
    if [ "$attempt" -ge 12 ]; then echo "DISK_GATE label=$label MIN=${m}GB BELOW_TIER queue_held attempts=$attempt"; return 1; fi
    echo "DISK_GATE label=$label MIN=${m}GB below${tier} sleep=600 attempt=$attempt"; sleep 600; attempt=$((attempt+1))
  done
}
slotctl(){
  local held=0 names="" n
  for n in "$HOME"/.heavy-slots/slot*.who; do
    [ -f "$n" ] || continue
    if [ "$(head -1 "$n" | awk '{print $1}')" = "$OWNER" ]; then held=$((held+1)); names="$names $(basename "$n" .who)"; fi
  done
  echo "SLOT_HELD_COUNT=$held HELD_SLOTS=$names"
}
slotwatch(){ while :; do slotctl; sleep 20; done; }
claim_line_count(){ grep -acE "claim |REFUSED|DidNotHold|unobserved|PASS|FAIL|cause:|error" "$1" 2>/dev/null || echo 0; }
acq_check(){ # label expect... (compares banner with double-quotes stripped)
  local label="$1"; shift
  local acq="/tmp/ql18-b17e-$label.acq"
  : > "$acq"
  grep -aE "acquired by $OWNER" "/tmp/ql18-b17e-$label.out" | tr -d '"' >> "$acq" || true
  local c
  for c in "$@"; do
    grep -qF -- "$c" "$acq" || { echo "ACQ_MISMATCH $label want='$c'"; head -c 300 "$acq"; echo; FAILS=$((FAILS+1)); return 94; }
  done
  echo "ACQ_OK $label"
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
  echo "RC=$rc LABEL=$label DU_AFTER_BYTES=$t1 DU_DELTA_BYTES=$((t1-t0)) SOURCE_RUN=battery17e"
  echo "$rc" > "$rcfile"
  return $rc
}
# ---- operand resolve (house rule 4) ----
resolve_witness(){
  local ok=0 bad=0 f file hits out=()
  mapfile -t LABELS < <(grep -oP '^test fn \K[a-z0-9_]+' "$WITFILE")
  [ "${#LABELS[@]}" = 30 ] || { echo "LABEL_COUNT=${#LABELS[@]} != 30"; return 1; }
  for f in "${LABELS[@]}"; do
    local op="//$WITMOD:$f"
    case "$op" in //test/claim/test/claim/*) echo "BAD_OPERAND double-prefix $op"; bad=$((bad+1)); continue;; esac
    file="$WITFILE"
    [ -f "$file" ] || { echo "NO_FILE $op"; bad=$((bad+1)); continue; }
    hits=$(grep -cE "^test fn ${f}\b" "$file")
    [ "$hits" = 1 ] || { echo "LABEL_HITS=$hits $op"; bad=$((bad+1)); continue; }
    out+=("$op"); ok=$((ok+1))
  done
  echo "OK_COUNT=$ok BAD_COUNT=$bad DECLARED=30 SELECTED=${#out[@]}"
  [ "$bad" = 0 ] && [ "${#out[@]}" = 30 ] || return 1
  printf '%s\n' "${out[@]}" > /tmp/ql18-b17e-operands.txt
}
witness_batch(){ # label
  local label="$1" operands=()
  mapfile -t operands < /tmp/ql18-b17e-operands.txt
  run_slot "$label" "$BIN" "\"$BIN\" test ${operands[*]}"
}

echo "### L0 operand resolve (exact-once per file; print OK/BAD before launch)"
resolve_witness || { echo "OPERAND_RESOLVE_REFUSE"; exit 86; }

echo "### L1 witness batch at head (30 labels; rows-gated on tally)"
disk_gate wit-head-1 25 "B-ruled 25GB tier per msg_8e46680d; measured delta SOURCE_RUN=battery17c label=parse-neg-head-d DU_DELTA_BYTES=150 (witness batch writes only target/ + logs; same launcher family)" || { echo "QUEUE_HELD"; exit 93; }
witness_batch wit-head-1; rc=$?
acq_check wit-head-1 "test //$WITMOD:" || exit 94
out=/tmp/ql18-b17e-wit-head-1.out; lnc=$(claim_line_count "$out")
grep -qE "30 claim\(s\): 30 held, 0 did not hold, 0 unobserved" "$out" && [ "$rc" = 0 ] && [ "$lnc" -ge 30 ] || { echo "FAIL wit-head-1 rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
grep -aE "claim\(s\):" "$out" | tail -1 | cut -c1-160

echo "### L2 witness batch REPEAT (determinism)"
disk_gate wit-head-2 25 "B-ruled 25GB tier per msg_8e46680d; measured delta SOURCE_RUN=battery17c label=parse-neg-head-d DU_DELTA_BYTES=150 (repeat leg, identical script/operands to wit-head-1)" || { echo "QUEUE_HELD"; exit 93; }
witness_batch wit-head-2; rc=$?
acq_check wit-head-2 "test //$WITMOD:" || exit 94
out=/tmp/ql18-b17e-wit-head-2.out; lnc=$(claim_line_count "$out")
grep -qE "30 claim\(s\): 30 held, 0 did not hold, 0 unobserved" "$out" && [ "$rc" = 0 ] && [ "$lnc" -ge 30 ] || { echo "FAIL wit-head-2 rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
grep -aE "claim\(s\):" "$out" | tail -1 | cut -c1-160

echo "### L3 parse control at head: undeclared fn refuses by name"
disk_gate parse-ra-head || { echo "QUEUE_HELD"; exit 93; }
run_slot parse-ra-head "$BIN" "\"$BIN\" run --source-root dag --source-root src/v2 --entry $RA --function definitely_not_a_function_name_zz"
rc=$?; out=/tmp/ql18-b17e-parse-ra-head.out
acq_check parse-ra-head "--function definitely_not_a_function_name_zz" || exit 94
lnc=$(claim_line_count "$out")
[ "$rc" = 1 ] && grep -qF "no function \`definitely_not_a_function_name_zz\`" "$out" && grep -qF "is declared in the loaded closure" "$out" && [ "$lnc" -ge 1 ] || { echo "FAIL parse-ra-head rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
grep -a "cause:" "$out" | head -1 | cut -c1-190

echo "### L4/L5 probe positive/negative at head (pinned shared template; unique module probe_ql18_17e)"
{ sed "s/^module probe_node_digest_batch/module probe_ql18_17e/" "$TEMPLATE"
  echo "fn n_mine() -> CliWireResponse { probe(id: \"$ROWID\") }"
  echo 'fn n_missing() -> CliWireResponse { probe(id: "no_such_node_zzz_not_a_real_id") }'
} > "$PROBE" || { echo "PROBE_BUILD_FAIL"; exit 88; }
[ -s "$PROBE" ] || { echo "PROBE_EMPTY"; exit 88; }
echo "PROBE_SHA256=$(sha256sum "$PROBE" | cut -d' ' -f1)"
disk_gate probe-pos-head || { echo "QUEUE_HELD"; exit 93; }
run_slot probe-pos-head "$BIN" "\"$BIN\" run --source-root dag --source-root src/v2 --entry probe_ql18_17e.dag --function n_mine"
rc=$?; out=/tmp/ql18-b17e-probe-pos-head.out
acq_check probe-pos-head "--function n_mine" || exit 94
lnc=$(claim_line_count "$out")
{ [ "$rc" = 0 ] || [ "$rc" = 2 ]; } && [ -n "$(grep -aoE "[0-9a-f]{64}" "$out" | head -1)" ] && [ "$lnc" -ge 1 ] || { echo "FAIL probe-pos-head rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
grep -aoE "[0-9a-f]{64}" "$out" | head -2
DIGEST_HEAD=$(grep -aoE "[0-9a-f]{64}" "$out" | head -1)

disk_gate probe-neg-head || { echo "QUEUE_HELD"; exit 93; }
run_slot probe-neg-head "$BIN" "\"$BIN\" run --source-root dag --source-root src/v2 --entry probe_ql18_17e.dag --function n_missing"
rc=$?; out=/tmp/ql18-b17e-probe-neg-head.out
acq_check probe-neg-head "--function n_missing" || exit 94
lnc=$(claim_line_count "$out")
[ "$rc" != 0 ] && grep -qF "no_such_node_zzz_not_a_real_id" "$out" && [ "$lnc" -ge 1 ] || { echo "FAIL probe-neg-head rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
grep -a "cause:" "$out" | head -1 | cut -c1-190

echo "### L6-L8 RELEASED-parser controls (tip-built parser $PARSER_SHA, main lineage 9e1a534e)"
disk_gate parse-ra-release || { echo "QUEUE_HELD"; exit 93; }
run_slot parse-ra-release "$PARSER" "\"$PARSER\" run --source-root dag --source-root src/v2 --entry $RA --function definitely_not_a_function_name_zz"
rc=$?; out=/tmp/ql18-b17e-parse-ra-release.out
acq_check parse-ra-release "--function definitely_not_a_function_name_zz" || exit 94
lnc=$(claim_line_count "$out")
[ "$rc" = 1 ] && grep -qF "definitely_not_a_function_name_zz" "$out" && [ "$lnc" -ge 1 ] || { echo "FAIL parse-ra-release rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
grep -a "cause:" "$out" | head -1 | cut -c1-190

disk_gate probe-pos-release || { echo "QUEUE_HELD"; exit 93; }
run_slot probe-pos-release "$PARSER" "\"$PARSER\" run --source-root dag --source-root src/v2 --entry probe_ql18_17e.dag --function n_mine"
rc=$?; out=/tmp/ql18-b17e-probe-pos-release.out
acq_check probe-pos-release "--function n_mine" || exit 94
lnc=$(claim_line_count "$out")
{ [ "$rc" = 0 ] || [ "$rc" = 2 ]; } && [ -n "$(grep -aoE "[0-9a-f]{64}" "$out" | head -1)" ] && [ "$lnc" -ge 1 ] || { echo "FAIL probe-pos-release rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
DIGEST_REL=$(grep -aoE "[0-9a-f]{64}" "$out" | head -1)

disk_gate probe-neg-release || { echo "QUEUE_HELD"; exit 93; }
run_slot probe-neg-release "$PARSER" "\"$PARSER\" run --source-root dag --source-root src/v2 --entry probe_ql18_17e.dag --function n_missing"
rc=$?; out=/tmp/ql18-b17e-probe-neg-release.out
acq_check probe-neg-release "--function n_missing" || exit 94
lnc=$(claim_line_count "$out")
[ "$rc" != 0 ] && grep -qF "no_such_node_zzz_not_a_real_id" "$out" && [ "$lnc" -ge 1 ] || { echo "FAIL probe-neg-release rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
grep -a "cause:" "$out" | head -1 | cut -c1-190
rm -f "$PROBE"
echo "DIGESTS head=$DIGEST_HEAD release=$DIGEST_REL cross_binary_match=$([ -n "$DIGEST_HEAD" ] && [ "$DIGEST_HEAD" = "$DIGEST_REL" ] && echo YES || echo NO)"
git status --porcelain | grep . && { echo "FAIL tree dirty at end (probe not cleaned)"; FAILS=$((FAILS+1)); }

echo "### L9 byte-exact regen control (tip-built generator b895e572 over head tree; restore after)"
disk_gate regen-e || { echo "QUEUE_HELD"; exit 93; }
YMLSHA0=$(sha256sum .github/workflows/fleet-converge.yml | cut -d' ' -f1)
[ "$YMLSHA0" = "$YML_COMMITTED" ] || { echo "FAIL regen-e yml-before $YMLSHA0 != committed $YML_COMMITTED"; FAILS=$((FAILS+1)); }
run_slot regen-e "$PARSER" "\"$PARSER\" run --source-root dag --source-root src/v2 --entry dag/gunbc/instruments/generated_artifact_gate.dag --function main_wet_one --arg path=.github/workflows/fleet-converge.yml"
rc=$?; out=/tmp/ql18-b17e-regen-e.out
acq_check regen-e "--function main_wet_one" "fleet-converge.yml" || exit 94
lnc=$(claim_line_count "$out")
[ "$lnc" -ge 1 ] || { echo "FAIL regen-e rc=$rc lines=$lnc rows=0 VOID"; FAILS=$((FAILS+1)); }
if grep -q "error\[" "$out"; then echo "FAIL regen-e error[ present"; FAILS=$((FAILS+1)); fi
AFTER=$(sha256sum .github/workflows/fleet-converge.yml | cut -d' ' -f1)
git checkout -- .github/workflows/fleet-converge.yml 2>/dev/null
echo "BYTE_EXACT regen-e committed_sha=$YML_COMMITTED regen_sha=$AFTER match=$([ "$AFTER" = "$YML_COMMITTED" ] && echo YES || echo NO)"
[ "$AFTER" = "$YML_COMMITTED" ] || FAILS=$((FAILS+1))

echo "### L10/L11 c5 wet pairs: verify_descending_main_at_plan_revision (RP pinned from live receipt; VOID on race)"
PD=/tmp/fleet-converge-plan/plan_receipt.json
[ -r "$PD" ] || { echo "FAIL c5 production receipt unreadable $PD"; FAILS=$((FAILS+1)); }
sha_a=$(sha256sum "$PD" | cut -d' ' -f1)
RP=$(grep -o '"run_revision": *"[0-9a-f]\{40\}"' "$PD" | head -1 | grep -o '[0-9a-f]\{40\}')
[ -n "$RP" ] || { echo "FAIL c5 RP empty from $PD"; FAILS=$((FAILS+1)); }
git fetch origin main >/dev/null 2>&1 || echo "NOTE c5 fetch origin main rc=$?"
MAIN=$(git rev-parse refs/remotes/origin/main)
git cat-file -e "$RP^{commit}" 2>/dev/null || git fetch origin "$RP" 2>/dev/null || true
git cat-file -e "$RP^{commit}" 2>/dev/null || { echo "FAIL c5 RP objects unavailable"; FAILS=$((FAILS+1)); }
git merge-base --is-ancestor "$RP" "$MAIN" && ANC=YES || ANC=NO
echo "C5 receipt_pinned=$sha_a RP=$RP MAIN=$MAIN ancestry_RP_in_main=$ANC"
HEADREF=$(git symbolic-ref HEAD)
runleg(){ # label sha
  local label="$1"
  local sha="$2"
  local out="/tmp/ql18-b17e-$label.out"
  local rcfile="/tmp/ql18-b17e-$label.rc"
  disk_gate "$label" || { echo "QUEUE_HELD"; exit 93; }
  git update-ref --no-deref HEAD "$RP" >/dev/null 2>&1
  echo "checkout_HEAD_now=$(git rev-parse HEAD) (expected == plan revision $RP)"
  slotwatch & local SWPID=$!
  HEAVY_OWNER=$OWNER ~/bin/heavy-slot bash -lc "cd '$T' && GITHUB_SHA=$sha \"$BIN\" run --source-root dag --source-root src/v2 --entry dag/gunbc/fleet/fleet_converge_plan_revision.dag --function verify_descending_main_at_plan_revision" > "$out" 2>&1
  local rc=$?
  kill "$SWPID" 2>/dev/null || true; wait "$SWPID" 2>/dev/null || true
  git symbolic-ref HEAD "$HEADREF" >/dev/null 2>&1; git reset --hard "$headsha" >/dev/null 2>&1
  local sb
  sb=$(sha256sum "$PD" | cut -d' ' -f1)
  echo "RC=$rc LABEL=$label receipt_after=$sb leg_race=$([ "$sb" = "$sha_a" ] && echo NO || echo YES-VOID-EXTERNAL) SOURCE_RUN=battery17e"
  echo "$rc" > "$rcfile"
  acq_check "$label" "verify_descending_main_at_plan_revision" "GITHUB_SHA=$sha" || exit 94
  local lnc
  lnc=$(claim_line_count "$out")
  [ "$lnc" -ge 1 ] || { echo "FAIL $label rows=0 VOID rc=$rc"; FAILS=$((FAILS+1)); }
  grep -aE "cause:|error|admit|refus" "$out" | head -3 | cut -c1-190
  return $rc
}
if [ "$ANC" = YES ]; then
  runleg c5-K-descending-e "$MAIN"; rcK=$(cat /tmp/ql18-b17e-c5-K-descending-e.rc)
  [ "$rcK" = 0 ] || { echo "FAIL c5-K-descending-e rc=$rcK want 0"; FAILS=$((FAILS+1)); }
else
  echo "FAIL c5-K-descending-e skipped: RP not ancestor of recorded MAIN"
  FAILS=$((FAILS+1))
fi
runleg c5-L-exact-e "$RP"; rcL=$(cat /tmp/ql18-b17e-c5-L-exact-e.rc)
[ "$rcL" = 0 ] || { echo "FAIL c5-L-exact-e rc=$rcL want 0"; FAILS=$((FAILS+1)); }
git status --porcelain | grep . && { echo "FAIL tree dirty after c5 legs"; FAILS=$((FAILS+1)); }

echo "### FINAL"
echo "B17E_FINAL_FAILS=$FAILS"
[ "$FAILS" = 0 ] && echo "B17E_FINAL_RC=0" || echo "B17E_FINAL_RC=99"
[ "$FAILS" = 0 ]
