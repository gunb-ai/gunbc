#!/usr/bin/env bash
# battery17k.sh -- quiet-lynx-18: RED-side legs RE-RUN with the rc-file convention (original red
# runs predate it; same failure modes, same tree sha 25f66b6a844dad438b1a3dcbaabf3619fb85026d,
# binary = evidence/bin/gunbc-red__gunbc c88030593f43a1f6... re-hashed at copy). Pure reads; no
# host mutation; 50GB tier (unmeasured leg class). Text gates, not rc alone.
set -u
S=/home/briansrls/scratch/quiet-lynx-18
T=$S/gunbc-red
BIN=$S/evidence/bin/gunbc-red__gunbc
BIN_SHA=c88030593f43a1f6
OWNER=quiet-lynx-18
FAILS=0; PREFLIGHT_ABNORMAL=0
CRITICAL=(S T BIN BIN_SHA OWNER)
for _v in "${CRITICAL[@]}"; do _val=${!_v:-}; [ -n "$_val" ] || { echo "CRITICAL_VARIABLES empty: $_v"; PREFLIGHT_ABNORMAL=1; exit 87; }; done
trap 'rc=$?; if [ "$PREFLIGHT_ABNORMAL" = 0 ] && [ $rc -gt 2 ]; then echo "PREFLIGHT_ABNORMAL_EXIT rc=$rc line=${BASH_LINENO[0]:-?} cmd=${BASH_COMMAND:0:120}"; fi' ERR
[ -x "$BIN" ] || { echo "PREFLIGHT missing binary"; PREFLIGHT_ABNORMAL=1; exit 87; }
got=$(sha256sum "$BIN" | cut -c1-16); [ "$got" = "$BIN_SHA" ] || { echo "PREFLIGHT sha got=$got want=$BIN_SHA"; PREFLIGHT_ABNORMAL=1; exit 87; }
cd "$T" || { echo "PREFLIGHT cd fail"; PREFLIGHT_ABNORMAL=1; exit 87; }
hd=$(git rev-parse HEAD)
[ "$hd" = "25f66b6a844dad438b1a3dcbaabf3619fb85026d" ] || { echo "PREFLIGHT HEAD $hd"; PREFLIGHT_ABNORMAL=1; exit 87; }
git status --porcelain | grep . && { echo "PREFLIGHT tree dirty"; PREFLIGHT_ABNORMAL=1; exit 87; }
echo "PREFLIGHT_OK $(date -u +%FT%TZ) BOOT=$(cat /proc/sys/kernel/random/boot_id) RED_HEAD=$hd BIN_SHA=$got"
dfmin(){
  local a b c m
  a=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G'); sleep 20
  b=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G'); sleep 20
  c=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G')
  for v in "$a" "$b" "$c"; do case "$v" in ''|*[!0-9]*) return 2 ;; esac; done
  m=$a; [ "$b" -lt "$m" ] && m=$b; [ "$c" -lt "$m" ] && m=$c
  echo "DF_TRIPLE a=${a}GB b=${b}GB c=${c}GB MIN=${m}GB"; echo "$m" > /tmp/ql18-b17k-dfmin; return 0
}
slotwatch(){ while :; do
  local names=""
  for w in "$HOME"/.heavy-slots/*.who; do [ -r "$w" ] || continue
    awk -v o="$OWNER" '$1==o{f=1} END{exit !f}' "$w" && names="$names $(basename "$w" .who)"
  done
  echo "SLOT_HELD_COUNT=$(echo $names | wc -w) HELD_SLOTS=$names"; sleep 30
done; }
redleg(){ # label -- entry fn textneedle
  local label="$1" entry="$2" fn="$3" needle="$4"
  local out="/tmp/ql18-b17k-$label.out" rcfile="/tmp/ql18-b17k-$label.rc"
  local tier=50 attempt=0 m
  while :; do
    attempt=$((attempt+1)); dfmin || { echo "DISK_GATE label=$label UNPARSEABLE"; exit 87; }
    m=$(cat /tmp/ql18-b17k-dfmin)
    if [ "$m" -ge "$tier" ]; then echo "DISK_GATE label=$label MIN=${m}GB TIER=${tier}GB GO attempt=$attempt CITE=unmeasured-red-leg-50GB-per-B-msg_8e46680d"; break; fi
    [ "$attempt" -ge 12 ] && { echo "DISK_GATE label=$label QUEUE_HELD"; exit 93; }
    echo "DISK_GATE label=$label MIN=${m}GB below50 sleep=600 attempt=$attempt"; sleep 600
  done
  local t0=$(du -sb "$S" 2>/dev/null | awk '{s+=$1} END {print s}')
  slotwatch & local SWPID=$!
  HEAVY_OWNER=$OWNER ~/bin/heavy-slot bash -lc "cd '$T' && \"$BIN\" run --source-root dag --source-root src/v2 --entry $entry --function $fn" > "$out" 2>&1
  local rc=$?
  kill "$SWPID" 2>/dev/null || true; wait "$SWPID" 2>/dev/null || true
  local t1=$(du -sb "$S" 2>/dev/null | awk '{s+=$1} END {print s}')
  echo "RC=$rc LABEL=$label DU_AFTER_BYTES=$t1 DU_DELTA_BYTES=$((t1-t0)) SOURCE_RUN=battery17k"
  echo "$rc" > "$rcfile"
  : > "/tmp/ql18-b17k-$label.acq"
  grep -aE "acquired by $OWNER" "$out" | tr -d '"' >> "/tmp/ql18-b17k-$label.acq" || true
  grep -qF -- "--function $fn" "/tmp/ql18-b17k-$label.acq" || { echo "ACQ_MISMATCH $label"; exit 94; }
  echo "ACQ_OK $label"
  local n; n=$(wc -l < "$out"); [ "$n" -ge 5 ] || { echo "ROWGATE $label lines=$n VOID"; FAILS=$((FAILS+1)); }
  { [ "$rc" != 0 ] && grep -qF "$needle" "$out"; } || { echo "FAIL $label rc=$rc needle-missing"; FAILS=$((FAILS+1)); }
  grep -a "^error\|cause:" "$out" | head -2 | cut -c1-220
}
echo "### K1 red entry: verify_descending_main_at_plan_revision absent at main (NoSuchFunction, by text)"
redleg red-step "dag/gunbc/fleet/fleet_converge_plan_revision.dag" "verify_descending_main_at_plan_revision" "NoSuchFunction { name: \"verify_descending_main_at_plan_revision\" }"
echo "### K2 red witness module resolve fails at main (missing closure model element, by text)"
redleg red-fn "dag/test/claim/fleet_converge_descending_main_admit_witness.dag" "descending_main_admitted_when_diff_misses_closure" "FleetConvergePlanSourceClosure' not found in module 'gunbc.fleet.fleet_converge_receipt'"
echo "B17K_FINAL FAILS=$FAILS $(date -u +%FT%TZ)"
[ "$FAILS" = 0 ] && exit 0 || exit 1
