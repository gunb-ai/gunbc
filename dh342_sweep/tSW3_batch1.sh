#!/usr/bin/env bash
# tSW3_batch1.sh v2 - batch-1 executed RED->GREEN resolve turn (deep-hawk-342).
# v2 per stern msg_f8f35713: fixed subshell/timeout form; binary = gunbc (same as sunny-
# crane's recorded runs: his method msg said `gunbc compile --entry <E> --source-root dag
# --source-root src/v2 --target dag --output-dir <dir>`; the log line "gunbc compile:
# refused at emit: compile of <E> [dag] produced 130 hard diagnostic(s)" is the binary's
# own render, /home/briansrls/.worktrees/gunbc/sunny-crane-282-demand/target/scratch/
# probe2_20261223T093633Z_pin_artifact_production.log:10); executed BEFORE (clean tree)
# then apply then AFTER; rc agreement per entry (124 = STOP); caps: build 2400 +
# 4 x 540 = 4560 s, plus ~120 s setup/gates, under the 88m=5280 s wall.
# Env from launcher: STEP_LABEL EXPECTED_HEAD W EV.
set -uo pipefail
: "${STEP_LABEL:?}"; : "${EXPECTED_HEAD:?}"; : "${W:?}"; : "${EV:?}"
TS=$(date -u +%Y%m%dT%H%M%SZ)
LOGD="$EV/logs"; mkdir -p "$LOGD"
echo "TURN_MARK=${TURN_MARK:-unset}"
TD="$EV/target-turns/${STEP_LABEL}_${TS}"
test -e "$TD" && { echo "REFUSE td exists: $TD"; exit 21; }
mkdir -p "$TD"
export CARGO_TARGET_DIR="$TD"

export RUSTC_WRAPPER= CTRL_BUILD_BYPASS_SHIMS=1
PIN=$(grep -m1 '^channel' "$W/rust-toolchain.toml" || true)
echo "TOOLCHAIN_PIN=$PIN"
echo "$PIN" | grep -q 'channel *= *"1\.93\.0"' || { echo "REFUSE toolchain pin"; exit 22; }
RV=$(cd "$W" && rustc --version 2>&1); echo "RUSTC_VERSION=$RV"
echo "$RV" | grep -q '1\.93\.0' || { echo "REFUSE rustc version"; exit 23; }

HEAD=$(git -C "$W" rev-parse HEAD) || { echo "REFUSE head read"; exit 24; }
echo "HEAD=$HEAD"
[ "$HEAD" = "$EXPECTED_HEAD" ] || { echo "REFUSE head mismatch want=$EXPECTED_HEAD"; exit 25; }
DIRTY=$(git -C "$W" status --porcelain | wc -l)
echo "PRE_DIRTY=$DIRTY"
[ "$DIRTY" = 0 ] || { echo "REFUSE worktree not clean"; exit 26; }

NAMES="$EV/notes/dh342_SW3_batch1_names.txt"
CSV="$EV/notes/dh342_SW_reader_v2_full.csv"
SKIP="$EV/notes/sweep_skip.txt"
FILES="$EV/notes/dh342_SW3_batch1_files.txt"
EXPECTED="$EV/notes/dh342_SW3_expected_before.txt"
DIFFD="$EV/scratch/batch1_resolve_diffs_${TS}"
for f in "$NAMES" "$CSV" "$SKIP" "$FILES" "$EXPECTED"; do
  test -f "$f" || { echo "REFUSE missing input $f"; exit 27; }
done
test -e "$DIFFD" && { echo "REFUSE diffdir exists"; exit 28; }

timeout 2400 cargo build --manifest-path "$W/Cargo.toml" \
  -p gunbc --bin gunbc > "$LOGD/${STEP_LABEL}_build_${TS}.log" 2>&1
BUILD_RC=$?
echo "BUILD_RC=$BUILD_RC"
tail -12 "$LOGD/${STEP_LABEL}_build_${TS}.log"
[ "$BUILD_RC" = 0 ] || { echo "VERDICT=STOP_BUILD"; exit 31; }
BIN="$CARGO_TARGET_DIR/debug/gunbc"
test -f "$BIN" || { echo "VERDICT=STOP_BIN_ABSENT"; exit 32; }
sha256sum "$BIN" | tee "$LOGD/${STEP_LABEL}_binsha_${TS}.txt"

DIAG_RE="unresolved type '|type mismatch: |value does not inhabit|cannot be judged|cannot be resolved|not found in scope|effect summary incomplete"
ENTRIES="dag/gunbc/generated_artifact_production.dag dag/gunbc/whole_corpus_compile_demand_projection.dag"

run_compile() { # $1=phase(PRE|POST) $2=entry ; echoes rc
  local PH=$1 E=$2 TAG RC
  TAG=$(basename "$E" .dag)
  local OUTD="$TD/${PH}_${TAG}"
  mkdir -p "$OUTD"
  ( cd "$W" && timeout 540 "$BIN" compile --entry "$E" --source-root dag \
      --source-root src/v2 --target dag --output-dir "$OUTD" ) \
      > "$LOGD/${STEP_LABEL}_${PH}_${TAG}_${TS}.log" 2>&1
  RC=$?
  grep -E "$DIAG_RE" "$LOGD/${STEP_LABEL}_${PH}_${TAG}_${TS}.log" | sort -u \
    > "$LOGD/${STEP_LABEL}_${PH}_diag_${TAG}_${TS}.txt"
  echo "${PH}_RC entry=$E rc=$RC diag=$(wc -l < "$LOGD/${STEP_LABEL}_${PH}_diag_${TAG}_${TS}.txt")"
  return $RC
}

declare -A RC_PRE RC_POST
for E in $ENTRIES; do
  run_compile PRE "$E"; RC_PRE[$E]=$?
  [ "${RC_PRE[$E]}" = 124 ] && { echo "VERDICT=STOP_TIMEOUT_PRE entry=$E"; exit 35; }
done

# NO_RED: every batch name must appear in BOTH BEFORE sets (recorded runs show all eight
# at both entries; expected file lists them, one per line, format: ENTRY<space>NAME)
FAIL_NO_RED=0
for E in $ENTRIES; do
  TAG=$(basename "$E" .dag)
  BF="$LOGD/${STEP_LABEL}_PRE_diag_${TAG}_${TS}.txt"
  while read -r EXE ENAME; do
    [ "$EXE" = "$E" ] || continue
    if ! grep -q "unresolved type '$ENAME'" "$BF"; then
      echo "NO_RED entry=$E name=$ENAME absent from BEFORE"
      FAIL_NO_RED=1
    fi
  done < "$EXPECTED"
done
[ "$FAIL_NO_RED" = 0 ] || { echo "VERDICT=NO_RED"; exit 33; }

python3 "$EV/sw_qualify_edits.py" --repo "$W" --csv "$CSV" --names "$NAMES" \
  --skip "$SKIP" --diffdir "$DIFFD" --apply > "$LOGD/${STEP_LABEL}_apply_${TS}.log" 2>&1
APPLY_RC=$?
echo "APPLY_RC=$APPLY_RC"
tail -4 "$LOGD/${STEP_LABEL}_apply_${TS}.log"
[ "$APPLY_RC" = 0 ] || { echo "VERDICT=STOP_APPLY"; exit 29; }
git -C "$W" status --porcelain > "$LOGD/${STEP_LABEL}_porcelain_${TS}.txt"
echo "PORCELAIN_LINES=$(wc -l < "$LOGD/${STEP_LABEL}_porcelain_${TS}.txt")"
BAD=$(awk '{print $2}' "$LOGD/${STEP_LABEL}_porcelain_${TS}.txt" | grep -v -F -x -f "$FILES" || true)
if [ -n "$BAD" ]; then echo "REFUSE dirt outside batch file list:"; echo "$BAD"; exit 30; fi

for E in $ENTRIES; do
  run_compile POST "$E"; RC_POST[$E]=$?
  [ "${RC_POST[$E]}" = 124 ] && { echo "VERDICT=STOP_TIMEOUT_POST entry=$E"; exit 36; }
done

for E in $ENTRIES; do
  echo "RC_AGREE entry=$E pre=${RC_PRE[$E]} post=${RC_POST[$E]}"
  [ "${RC_PRE[$E]}" = "${RC_POST[$E]}" ] || { echo "VERDICT=STOP_RC_DIFF entry=$E"; exit 34; }
done

BATCH_RE=$(paste -sd'|' "$NAMES")
for E in $ENTRIES; do
  TAG=$(basename "$E" .dag)
  PF="$LOGD/${STEP_LABEL}_POST_diag_${TAG}_${TS}.txt"
  LEFT=$(grep -cE "unresolved type '($BATCH_RE)'" "$PF" || true)
  echo "POST_BATCH entry=$E batch_unresolved_left=$LEFT"
  [ "$LEFT" = 0 ] || { echo "VERDICT=RED_BATCH_PERSISTS entry=$E"; exit 37; }
done

cat "$LOGD"/${STEP_LABEL}_PRE_diag_*_${TS}.txt | sort -u > "$TD/before_set"
cat "$LOGD"/${STEP_LABEL}_POST_diag_*_${TS}.txt | sort -u > "$TD/after_set"
NEW=$(comm -13 "$TD/before_set" "$TD/after_set" | wc -l)
GONE=$(comm -23 "$TD/before_set" "$TD/after_set" | wc -l)
echo "DIAG_SETS before=$(wc -l < "$TD/before_set") after=$(wc -l < "$TD/after_set") new=$NEW resolved=$GONE"
comm -13 "$TD/before_set" "$TD/after_set" | head -10
if [ "$NEW" = 0 ]; then echo "VERDICT=GREEN"; else echo "VERDICT=RED_NEW_DIAG"; exit 38; fi
exit 0
