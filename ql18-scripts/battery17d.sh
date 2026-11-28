#!/usr/bin/env bash
# battery17d.sh -- quiet-lynx-18: remaining battery17c legs at head 8e972e9f10f
# (R2 parse legs, R3 digest probes, R4 byte-exact regen control, R5 c5 K/L).
# House rules: CRITICAL_VARIABLES; ERR trap outside 0-2; operand resolve exact-once pre-launch;
# rows-gate (claim/cause/REFUSED lines; rc 0 rows=0 VOID); 3x df 20s apart gate on MIN, 50GB tier,
# retry <=12x600s then QUEUE_HELD exit 93; heavy-slot banners; PATH exported before cargo;
# stage rc propagation; du before/after with SOURCE_RUN=battery17d.
# NEW: acquisition-line verification per heavy run -- the 'acquired by quiet-lynx-18' banner must
# contain this run's expected command signature; mismatch => ACQ_MISMATCH => exit 94.
# Rationale: battery17c's parse-neg-head/parse-pos-head printed RC=1/RC=2 but their out files'
# acquisition lines ran a FOREIGN command (roadmap_authority controls); those two legs are VOID.
set -u
export PATH="$HOME/.cargo/bin:$PATH"
S=/home/briansrls/scratch/quiet-lynx-18
T=$S/gunbc
BIN=$T/target/release/gunbc
GEN=$S/gunbc-main-f2aa-git/target/release/gunbc
TOOL=$HOME/shared/node-digest/node-digest
CI=dag/gunbc/fleet/fleet_plan_apply_ci_step.dag
NEGFN=admit_apply_wet_negative
POSFN=admit_apply_wet_positive
LAB=$S/gunbc
PD=/tmp/fleet-converge-plan/plan_receipt.json
BIN_SHA=36e7573559850548
GEN_SHA=b895e572db532441
TOOL_SHA=0835b1a7f0cdec46
YML_COMMITTED=c30b728192c8f5eeb5dd5164f6c611816bf2502ac1724db81a889215a1a32f55
OWNER=quiet-lynx-18
FAILS=0; PREFLIGHT_ABNORMAL=0
CRITICAL=(S T BIN GEN TOOL CI NEGFN POSFN BIN_SHA GEN_SHA TOOL_SHA OWNER LAB PD YML_COMMITTED)
for _v in "${CRITICAL[@]}"; do
  _val=${!_v:-}
  [ -n "$_val" ] || { echo "CRITICAL_VARIABLES empty: $_v"; PREFLIGHT_ABNORMAL=1; exit 87; }
done
trap 'rc=$?; if [ "$PREFLIGHT_ABNORMAL" = 0 ] && [ $rc -gt 2 ]; then echo "PREFLIGHT_ABNORMAL_EXIT rc=$rc line=${BASH_LINENO[0]:-?} cmd=${BASH_COMMAND:0:120}"; fi' ERR
for pair in "$BIN $BIN_SHA" "$GEN $GEN_SHA" "$TOOL $TOOL_SHA"; do
  set -- $pair
  if [ ! -x "$1" ]; then echo "PREFLIGHT missing $1"; PREFLIGHT_ABNORMAL=1; exit 87; fi
  got=$(sha256sum "$1" | cut -c1-16)
  if [ "$got" != "$2" ]; then echo "PREFLIGHT sha mismatch $1 got=$got want=$2"; PREFLIGHT_ABNORMAL=1; exit 87; fi
done
command -v cargo >/dev/null || { echo "PREFLIGHT cargo missing from exported PATH"; PREFLIGHT_ABNORMAL=1; exit 87; }
cd "$T" || { echo "PREFLIGHT cd fail"; PREFLIGHT_ABNORMAL=1; exit 87; }
headsha=$(git rev-parse HEAD)
[ "$headsha" = "8e972e9f10f2a10bf0e2081b3a4ccce9ba823cc4" ] || { echo "PREFLIGHT HEAD $headsha"; PREFLIGHT_ABNORMAL=1; exit 87; }
git status --porcelain | grep . && { echo "PREFLIGHT tree dirty"; PREFLIGHT_ABNORMAL=1; exit 87; }
YMLSHA=$(sha256sum .github/workflows/fleet-converge.yml | cut -d' ' -f1)
[ "$YMLSHA" = "$YML_COMMITTED" ] || { echo "PREFLIGHT yml sha $YMLSHA want committed $YML_COMMITTED"; PREFLIGHT_ABNORMAL=1; exit 87; }
echo "PREFLIGHT_OK $(date -u +%FT%TZ) BOOT=$(cat /proc/sys/kernel/random/boot_id) HEAD=$headsha"

dfmin(){
  local a b c m
  a=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G'); sleep 20
  b=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G'); sleep 20
  c=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G')
  for v in "$a" "$b" "$c"; do case "$v" in ''|*[!0-9]*) return 2 ;; esac; done
  m=$a; [ "$b" -lt "$m" ] && m=$b; [ "$c" -lt "$m" ] && m=$c
  echo "DF_TRIPLE a=${a}GB b=${b}GB c=${c}GB MIN=${m}GB"; echo "$m" > /tmp/ql18-b17d-dfmin; return 0
}
disk_gate(){
  local label="$1" attempt=1 m
  while :; do
    if ! dfmin; then echo "DISK_GATE label=$label UNPARSEABLE refuse"; return 2; fi
    m=$(cat /tmp/ql18-b17d-dfmin)
    if [ "$m" -ge 50 ]; then echo "DISK_GATE label=$label MIN=${m}GB TIER=50GB GO attempt=$attempt"; return 0; fi
    if [ "$attempt" -ge 12 ]; then echo "DISK_GATE label=$label MIN=${m}GB BELOW_TIER queue_held attempts=$attempt"; return 1; fi
    echo "DISK_GATE label=$label MIN=${m}GB below50 sleep=600 attempt=$attempt"; sleep 600; attempt=$((attempt+1))
  done
}
slotctl(){
  local held=0 names="" n
  for n in "$HOME"/.heavy-slots/slot*.who; do
    [ -f "$n" ] || continue
    if [ "$(head -1 "$n" | tr -d '[:space:]')" = "$OWNER" ]; then held=$((held+1)); names="$names $(basename "$n" .who)"; fi
  done
  echo "SLOT_HELD_COUNT=$held HELD_SLOTS=$names"
}
slotwatch(){ while :; do slotctl; sleep 20; done; }
claim_line_count(){ grep -acE "claim |REFUSED|DidNotHold|unobserved|PASS|FAIL|cause=|error" "$1" 2>/dev/null || echo 0; }
acq_check(){ # label expect_substring...
  local label="$1"; shift
  local acq="/tmp/ql18-b17d-$label.acq"
  : > "$acq"
  grep -aE "acquired by $OWNER" "/tmp/ql18-b17d-$label.out" | tr -d '"' >> "$acq" || true
  local c
  for c in "$@"; do
    grep -qF -- "$c" "$acq" || { echo "ACQ_MISMATCH $label want='$c'"; head -c 300 "$acq"; echo; FAILS=$((FAILS+1)); return 94; }
  done
  echo "ACQ_OK $label"
}
parse_and_rc(){ # label bin entry fn arg
  local label="$1" bin="$2" entry="$3" fn="$4" arg="$5"
  local out="/tmp/ql18-b17d-$label.out" rcfile="/tmp/ql18-b17d-$label.rc"
  local t0=$(du -sb "$S" "$HOME/shared/node-digest" "$LAB" 2>/dev/null | awk '{s+=$1} END {print s}')
  local inner="cd '$T' && \"$bin\" run --source-root dag --source-root src/v2 --entry \"$entry\" --function \"$fn\""
  [ -n "$arg" ] && inner="$inner --arg \"$arg\""
  slotwatch & SWPID=$!
  HEAVY_OWNER=$OWNER ~/bin/heavy-slot bash -lc "$inner" > "$out" 2>&1
  local rc=$?
  kill "$SWPID" 2>/dev/null || true; wait "$SWPID" 2>/dev/null || true
  local t1=$(du -sb "$S" "$HOME/shared/node-digest" "$LAB" 2>/dev/null | awk '{s+=$1} END {print s}')
  echo "RC=$rc LABEL=$label DU_AFTER_BYTES=$t1 DU_DELTA_BYTES=$((t1-t0)) SOURCE_RUN=battery17d"
  echo "$rc" > "$rcfile"
  slotctl
  return $rc
}

echo "### R2 parse legs at head (rows-gated + ACQ-verified)"
disk_gate parse-neg-head-d || { echo "QUEUE_HELD"; exit 93; }
parse_and_rc parse-neg-head-d "$BIN" "$CI" "$NEGFN" "object={}"
rc=$?; out=/tmp/ql18-b17d-parse-neg-head-d.out
acq_check parse-neg-head-d "--function $NEGFN" || exit 94
lines=$(claim_line_count "$out")
if [ "$lines" -eq 0 ]; then sleep 5; lines=$(claim_line_count "$out"); fi
[ "$rc" = 1 ] && grep -qF "NoSuchFunction" "$out" && [ "$lines" -ge 1 ] || { echo "FAIL parse-neg-head-d rc=$rc lines=$lines"; FAILS=$((FAILS+1)); }
grep -aE "cause=|error" "$out" | head -2 | cut -c1-190

disk_gate parse-pos-head-d || { echo "QUEUE_HELD"; exit 93; }
parse_and_rc parse-pos-head-d "$BIN" "$CI" "$POSFN" "object={}"
rc=$?; out=/tmp/ql18-b17d-parse-pos-head-d.out
acq_check parse-pos-head-d "--function $POSFN" || exit 94
lines=$(claim_line_count "$out")
[ "$rc" = 2 ] && grep -qF "returned" "$out" && [ "$lines" -ge 1 ] || { echo "FAIL parse-pos-head-d rc=$rc lines=$lines"; FAILS=$((FAILS+1)); }
grep -aE "returned" "$out" | head -2 | cut -c1-190

echo "### R3 digest probes (tool pinned sha256/16=0835b1a7f0cdec46 at $TOOL; rc3 lock-refusal retries; determinism control)"
TOOL_PIN=$(sha256sum "$TOOL" | cut -c1-16)
echo "TOOL_PIN sha256/16=$TOOL_PIN tool=$TOOL"
[ "$TOOL_PIN" = 0835b1a7f0cdec46 ] || { echo "FAIL tool pin mismatch"; FAILS=$((FAILS+1)); }
nd_and_rc(){ # label nodeid
  local label="$1" nodeid="$2" out="/tmp/ql18-b17d-$label.out" rcfile="/tmp/ql18-b17d-$label.rc"
  local t0=$(du -sb "$S" "$HOME/shared/node-digest" "$LAB" 2>/dev/null | awk '{s+=$1} END {print s}')
  local rc attempt=1
  while :; do
    slotwatch & SWPID=$!
    HEAVY_OWNER=$OWNER ~/bin/heavy-slot bash -lc "cd '$T' && \"$TOOL\" '$nodeid'" > "$out" 2>&1
    rc=$?
    kill "$SWPID" 2>/dev/null || true; wait "$SWPID" 2>/dev/null || true
    if [ "$rc" = 3 ] && [ "$attempt" -lt 6 ]; then echo "ND_LOCK_RETRY $label attempt=$attempt rc=3 (stray file w/ LIVE pid; never deleting)"; sleep 60; attempt=$((attempt+1)); continue; fi
    break
  done
  local t1=$(du -sb "$S" "$HOME/shared/node-digest" "$LAB" 2>/dev/null | awk '{s+=$1} END {print s}')
  echo "RC=$rc LABEL=$label NODE=$nodeid ATTEMPTS=$attempt DU_AFTER_BYTES=$t1 DU_DELTA_BYTES=$((t1-t0)) SOURCE_RUN=battery17d"
  echo "$rc" > "$rcfile"
  slotctl
  return $rc
}
disk_gate probe-pos-d || { echo "QUEUE_HELD"; exit 93; }
nd_and_rc probe-pos-d fleet-converge-descending-main-admit
rc=$?; out=/tmp/ql18-b17d-probe-pos-d.out
acq_check probe-pos-d "node-digest" "fleet-converge-descending-main-admit" || exit 94
lnc=$(claim_line_count "$out")
[ "$rc" = 0 ] && [ "$lnc" -ge 1 ] || { echo "FAIL probe-pos-d rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
grep -aoE "[0-9a-f]{16,64}" "$out" | head -2
DIGEST_POS=$(grep -aoE "[0-9a-f]{64}" "$out" | head -1)

disk_gate probe-neg-d || { echo "QUEUE_HELD"; exit 93; }
nd_and_rc probe-neg-d definitely_not_a_node_id_zz
rc=$?; out=/tmp/ql18-b17d-probe-neg-d.out
acq_check probe-neg-d "node-digest" "definitely_not_a_node_id_zz" || exit 94
lnc=$(claim_line_count "$out")
[ "$rc" != 0 ] && [ "$lnc" -ge 1 ] || { echo "FAIL probe-neg-d rc=$rc lines=$lnc want refusal with rows"; FAILS=$((FAILS+1)); }
grep -aE "REFUSED|refus|unknown|not found|error" "$out" | head -2 | cut -c1-190

disk_gate probe-ctl-d || { echo "QUEUE_HELD"; exit 93; }
nd_and_rc probe-ctl-d fleet-converge-descending-main-admit
rc=$?; out=/tmp/ql18-b17d-probe-ctl-d.out
acq_check probe-ctl-d "node-digest" "fleet-converge-descending-main-admit" || exit 94
lnc=$(claim_line_count "$out")
DIGEST_CTL=$(grep -aoE "[0-9a-f]{64}" "$out" | head -1)
[ "$rc" = 0 ] && [ "$lnc" -ge 1 ] || { echo "FAIL probe-ctl-d rc=$rc lines=$lnc"; FAILS=$((FAILS+1)); }
echo "DETERMINISM pos=$DIGEST_POS ctl=$DIGEST_CTL match=$([ -n "$DIGEST_POS" ] && [ "$DIGEST_POS" = "$DIGEST_CTL" ] && echo YES || echo NO)"
{ [ -n "$DIGEST_POS" ] && [ "$DIGEST_POS" = "$DIGEST_CTL" ]; } || FAILS=$((FAILS+1))

echo "### R4 byte-exact regen control (tip-built generator b895e572; gate over head tree; restore after)"
disk_gate regen-c-d || { echo "QUEUE_HELD"; exit 93; }
parse_and_rc regen-c-d "$GEN" "dag/gunbc/instruments/generated_artifact_gate.dag" main_wet_one "path=.github/workflows/fleet-converge.yml"
rc=$?; out=/tmp/ql18-b17d-regen-c-d.out
acq_check regen-c-d "--function main_wet_one" "fleet-converge.yml" || exit 94
lines=$(claim_line_count "$out")
[ "$lines" -ge 1 ] || { echo "FAIL regen-c-d rc=$rc lines=$lines rows=0 VOID"; FAILS=$((FAILS+1)); }
grep -ac "error\[" "$out" | grep -qv "^0$" && { echo "FAIL regen-c-d error[ present"; FAILS=$((FAILS+1)); }
AFTER=$(sha256sum .github/workflows/fleet-converge.yml | cut -d' ' -f1)
git checkout -- .github/workflows/fleet-converge.yml 2>/dev/null
git status --porcelain | grep . && { echo "FAIL regen-c-d tree dirty after restore"; FAILS=$((FAILS+1)); }
echo "BYTE_EXACT regen-c-d committed_sha=$YML_COMMITTED regen_sha=$AFTER match=$([ "$AFTER" = "$YML_COMMITTED" ] && echo YES || echo NO)"
[ "$AFTER" = "$YML_COMMITTED" ] || FAILS=$((FAILS+1))

echo "### R5 c5 wet pairs (verify_descending_main_at_plan_revision; RP pinned from live receipt; VOID on receipt race)"
[ -r "$PD" ] || { echo "FAIL c5 production receipt unreadable $PD"; FAILS=$((FAILS+1)); }
sha_a=$(sha256sum "$PD" | cut -d' ' -f1)
RP=$(grep -o '"run_revision": *"[0-9a-f]\{40\}"' "$PD" | head -1 | grep -o '[0-9a-f]\{40\}')
[ -n "$RP" ] || { echo "FAIL c5 RP empty from $PD"; FAILS=$((FAILS+1)); }
MAIN=$(git rev-parse origin/main)
[ "$MAIN" = "9e1a534e7df42eb08a673e7c8f8be0b89232fe54" ] || { echo "NOTE c5 origin/main moved: $MAIN (recorded, not chased)"; }
if git cat-file -e "$RP^{commit}" 2>/dev/null; then HAVE_RP=yes; else HAVE_RP=no; git fetch origin "$RP" 2>/dev/null || true; git cat-file -e "$RP^{commit}" 2>/dev/null && HAVE_RP=yes; fi
echo "C5 receipt_pinned=$sha_a RP=$RP MAIN=$MAIN RP_objects=$HAVE_RP"
[ "$HAVE_RP" = yes ] || { echo "FAIL c5 RP objects unavailable"; FAILS=$((FAILS+1)); }
git merge-base --is-ancestor "$RP" "$MAIN" && ANC=YES || ANC=NO
echo "C5_ANCESTRY RP_descends_in_main=$ANC"
HEADREF=$(git symbolic-ref HEAD)
runleg(){ # label sha
  local label="$1" sha="$2" out="/tmp/ql18-b17d-$label.out"
  disk_gate "$label" || { echo "QUEUE_HELD"; exit 93; }
  git update-ref --no-deref HEAD "$RP" >/dev/null 2>&1
  echo "checkout_HEAD_now=$(git rev-parse HEAD) (expected == plan revision $RP)"
  slotwatch & SWPID=$!
  HEAVY_OWNER=$OWNER ~/bin/heavy-slot bash -lc "cd '$T' && GITHUB_SHA=$sha \"$BIN\" run --source-root dag --source-root src/v2 --entry dag/gunbc/fleet/fleet_converge_plan_revision.dag --function verify_descending_main_at_plan_revision" > "$out" 2>&1
  local rc=$?
  kill "$SWPID" 2>/dev/null || true; wait "$SWPID" 2>/dev/null || true
  git symbolic-ref HEAD "$HEADREF" >/dev/null 2>&1; git reset --hard "$headsha" >/dev/null 2>&1
  local sb=$(sha256sum "$PD" | cut -d' ' -f1)
  echo "RC=$rc LABEL=$label receipt_after=$sb leg_race=$([ "$sb" = "$sha_a" ] && echo NO || echo YES-VOID-EXTERNAL) SOURCE_RUN=battery17d"
  echo "$rc" > "/tmp/ql18-b17d-$label.rc"
  acq_check "$label" "verify_descending_main_at_plan_revision" "GITHUB_SHA=$sha" || exit 94
  local lnc=$(claim_line_count "$out")
  [ "$lnc" -ge 1 ] || { echo "FAIL $label rows=0 VOID rc=$rc"; FAILS=$((FAILS+1)); }
  grep -aE "cause=|error|admit|refus" "$out" | head -3 | cut -c1-190
  return $rc
}
if [ "$ANC" = YES ]; then
  runleg c5-K-descending-d "$MAIN"; rcK=$(cat /tmp/ql18-b17d-c5-K-descending-d.rc)
  [ "$rcK" = 0 ] || { echo "FAIL c5-K-descending rc=$rcK want 0"; FAILS=$((FAILS+1)); }
else
  echo "SKIP c5-K-descending-d RP not ancestor of recorded MAIN (no chase; reported)"
  FAILS=$((FAILS+1))
fi
runleg c5-L-exact-d "$RP"; rcL=$(cat /tmp/ql18-b17d-c5-L-exact-d.rc)
[ "$rcL" = 0 ] || { echo "FAIL c5-L-exact rc=$rcL want 0"; FAILS=$((FAILS+1)); }
git status --porcelain | grep . && { echo "FAIL c5 tree dirty after legs"; FAILS=$((FAILS+1)); }

echo "### FINAL"
echo "B17D_FINAL_FAILS=$FAILS"
[ "$FAILS" = 0 ] && echo "B17D_FINAL_RC=0" || echo "B17D_FINAL_RC=99"
[ "$FAILS" = 0 ]
