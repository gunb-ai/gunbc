#!/usr/bin/env bash
# turn2-sc611-heal.sh -- TURN 2 of the one-heal stack for #18641, per manager stern-ant-257 msg_362f8580/msg_b5800376.
# Cold build of the heal commit (cap 900 s), install, heal_check, exit code read from the FIRST wait, anchored FixedPoint
# line in report.txt, tree clean, push. The heal commit must be the child of turn 1's merged head and change a subset of the
# three mirrors that contains v1_compiler_infer.rs. #18491 is on main: the binary used for heal_check is built from exactly this checkout.
# Launch (manager's queue route (b), detached, absolute paths; turn-wall-v2 owns TURN_MARK, this script NEVER sets it):
#   cd /home/briansrls/.worktrees/gunbc && ./heavy-gate.sh && setsid nohup ./heavy-fifo.sh still-crab-611 turn2_sc611_<RUN_TAG> \
#     /home/briansrls/.worktrees/gunbc/turn-wall-v2.sh 88 -- env -u CARGO_TARGET_DIR bash /home/briansrls/.worktrees/gunbc/still-crab-611-inbox/turn2-sc611-heal.sh <HEAL_HEAD> <PARENT> <RUN_TAG>
set -euo pipefail
IDLINE="turn2-sc611-heal still-crab-611"
say(){ echo "$IDLINE $*"; }
fail(){ say "VERDICT=$1"; exit "${2:-1}"; }
trap 'say "FAIL:UNEXPECTED:rc=$?:line=$LINENO"' ERR

WT=/home/briansrls/.worktrees/gunbc/sc611-fix2b
E=/home/briansrls/.worktrees/gunbc/still-crab-611-evidence
LOCKDIR=/home/briansrls/.worktrees/gunbc
BR=session/still-crab-611-fix2-carrier-retirement
HEAL_HEAD=${1:?usage: turn2-sc611-heal.sh HEAL_HEAD PARENT RUN_TAG}
PARENT=${2:?usage: turn2-sc611-heal.sh HEAL_HEAD PARENT RUN_TAG}
RUN_TAG=${3:?usage: turn2-sc611-heal.sh HEAL_HEAD PARENT RUN_TAG}
MY_HEAL_MARK="turn2-sc611-$RUN_TAG"
T0=$(date +%s)
[[ $HEAL_HEAD =~ ^[0-9a-f]{40}$ ]] || fail "FAIL:PRE:HEAL_HEAD-NOT-HEX" 3
[[ $PARENT =~ ^[0-9a-f]{40}$ ]]    || fail "FAIL:PRE:PARENT-NOT-HEX" 3
say "HEAL_HEAD=$HEAL_HEAD PARENT=$PARENT"
LOG=$LOCKDIR/still-crab-611-legs/turn2_$RUN_TAG; mkdir -p "$LOG"
FRESH=$E/turn2-$RUN_TAG/seed-target; mkdir -p "$(dirname "$FRESH")"
[ ! -d "$FRESH" ] || fail "FAIL:PRE:FRESH-TARGET-EXISTS" 5

# --- heavy ownership guard ---
OWN=$(grep -h "still-crab-611 | turn2_sc611_$RUN_TAG" $LOCKDIR/.heavy-lock.owner* 2>/dev/null | head -1 || true)
[ -n "$OWN" ] || fail "FAIL:GUARD:OWNER-FILE-NOT-NAME-US" 7
TICK=$(printf '%s' "$OWN" | sed -n 's/.*| ticket \([0-9][0-9]*\) | slot .*/\1/p' || true)
[ -n "$TICK" ] || fail "FAIL:GUARD:OWNER-LINE-NO-TICKET" 7
RUNF=$LOCKDIR/.heavy-queue/run-$(printf '%010d' "$TICK")
[ -e "$RUNF" ] || fail "FAIL:GUARD:RUNFILE-MISSING" 7
AGE=$(( $(date +%s) - $(stat -c %Y "$RUNF") )); [ "$AGE" -le 90 ] || fail "FAIL:GUARD:RUNFILE-HEARTBEAT-STALE" 7
say "IN-QUEUE-GUARD OK ticket=$TICK age=${AGE}s"

# --- preconditions ---
[ "$(git -C $WT rev-parse "$BR")" = "$HEAL_HEAD" ] || fail "FAIL:PRE:BR-NOT-HEAL_HEAD" 4
git -C $WT checkout -q --detach "$HEAL_HEAD" || fail "FAIL:PRE:CHECKOUT" 4
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:PRE:WT-DIRTY" 4; } || true
[ "$(git -C $WT rev-parse "$HEAL_HEAD^")" = "$PARENT" ] || fail "FAIL:PRE:PARENT" 4
! git -C $WT grep -q 'keyed_import_facts:' -- src/v1/04_infer.dag || fail "FAIL:PRE:KEYED-ROW-STILL-IN-DAG" 4
! git -C $WT grep -q 'program_import_facts' -- src/v1/stage0/src/cli_run/demand_acquire.rs || fail "FAIL:PRE:HANDWRITTEN-STILL-SETS-CARRIER" 4
# the heal commit changes a SUBSET of the three mirrors and it CONTAINS v1_compiler_infer.rs (manager msg_aa4bef33 B.2)
CHANGED=$(git -C $WT diff --name-only "$PARENT" "$HEAL_HEAD" | sort)
EXPECT=

# --- STEP 1: cold build of the heal commit, private target, cap 900 s; install ---
export RUSTC_WRAPPER= CTRL_BUILD_BYPASS_SHIMS=1 CARGO_TARGET_DIR="$FRESH"
tc=$(grep -m1 '^channel' "$WT/rust-toolchain.toml" | cut -d'"' -f2)
[ "$tc" = "1.93.0" ] || fail "FAIL:SEED:CHANNEL-$tc" 6
case "$(cd "$WT" && rustc --version)" in "rustc $tc "*) ;; *) fail "FAIL:SEED:RUSTC" 6 ;; esac
say "STEP1 build heal head cold fresh-target=$FRESH cap=900s"
( cd "$WT" && GITHUB_SHA="$HEAL_HEAD" timeout 900 cargo build --release -p v1-compiler --bin gunbc ) > "$LOG/build.log" 2>&1 \
  || fail "FAIL:STEP1:BUILD-OR-CAP" 11
BIN="$FRESH/release/gunbc"; [ -x "$BIN" ] || fail "FAIL:STEP1:NO-BINARY" 12
VER=$(cd "$WT" && "$BIN" --version | head -n 1)
[ "$VER" = "gunbc $HEAL_HEAD" ] || fail "FAIL:STEP1:VERSION=$VER (must equal heal head, no -dirty)" 12
BINSHA=$(sha256sum "$BIN" | cut -d' ' -f1); say "STEP1 binary=$BINSHA version=$VER"
RUNBIN=$WT/target/release/gunbc; mkdir -p "$WT/target/release"
if [ -e "$RUNBIN" ]; then mv "$RUNBIN" "$RUNBIN.aside-$RUN_TAG"; say "installed the old target/release/gunbc aside"; fi
cp "$BIN" "$RUNBIN"
[ "$(sha256sum "$RUNBIN" | cut -d' ' -f1)" = "$BINSHA" ] || fail "FAIL:STEP1:INSTALLED-BINARY-DIFFERS" 13

# --- STEP 2: heal_check with the heal binary: exit code from the FIRST wait, anchored FixedPoint in report.txt ---
HEAL=$WT/target/heal-check; mkdir -p "$HEAL"
runs(){ find "$HEAL" -maxdepth 1 -type d -name 'run.*' | sort; }
runs > "$LOG/runs.before"
fresh(){ comm -13 "$LOG/runs.before" <(runs); }
marked(){ local d; for d in /proc/[0-9]*; do if grep -qzxF "MY_HEAL_MARK=$MY_HEAL_MARK" "$d/environ" 2>/dev/null; then echo "${d#/proc/}"; fi; done; return 0; }
stop_heal(){ local p n; for n in 1 2 3; do for p in $(marked); do kill -TERM "$p" 2>/dev/null || true; done; sleep 2; [ -n "$(marked)" ] || return 0; done; for p in $(marked); do kill -KILL "$p" 2>/dev/null || true; done; }
say "STEP2 heal_check pid-launch mark=$MY_HEAL_MARK"
( cd "$WT" && env -u CARGO_TARGET_DIR MY_HEAL_MARK="$MY_HEAL_MARK" target/release/gunbc run --source-root dag --source-root src/v2 \
    --entry dag/gunbc/heal_check.dag --function heal_check ) > "$LOG/healcheck.log" 2>&1 &
HEAL_PID=$!
RUN1=; END=
while [ -z "$END" ]; do
  sleep 10
  mapfile -t N < <(fresh)
  if [ -z "$RUN1" ] && [ "${#N[@]}" -gt 1 ]; then stop_heal; fail "FAIL:STEP2:TWO-RUN-DIRS-AT-ONCE" 15; fi
  if [ -z "$RUN1" ] && [ "${#N[@]}" = 1 ]; then RUN1=${N[0]}; say "STEP2 run dir=$RUN1"; fi
  if ! kill -0 "$HEAL_PID" 2>/dev/null; then END=HEAL-EXITED
  elif [ $(( $(date +%s) - T0 )) -ge 5000 ]; then END=DEADLINE; fi
done
set +e; wait "$HEAL_PID"; HEXIT=$?; set -e   # FIRST and only wait on this pid (manager: a second wait answers 0)
say "STEP2 end=$END exit=$HEXIT (first wait) still-marked=[$(marked | tr '\n' ' ')]"
stop_heal
[ "$END" = HEAL-EXITED ] || { tail -n 20 "$LOG/healcheck.log" | cut -c1-400; fail "FAIL:STEP2:$END" 15; }
[ "$HEXIT" = 0 ] || { tail -n 20 "$LOG/healcheck.log" | cut -c1-400; fail "FAIL:STEP2:HEAL-EXIT=$HEXIT" 15; }
[ -f "$RUN1/report.txt" ] || fail "FAIL:STEP2:NO-REPORT" 15
grep -qE '^heal-check: FixedPoint mirrors=[0-9]+ artifacts=[0-9]+$' "$RUN1/report.txt" \
  || { grep -aE 'heal-check:' "$RUN1/report.txt" | tail -10; fail "FAIL:STEP2:NO-FIXEDPOINT" 15; }
NFP=$(grep -cE '^heal-check: FixedPoint' "$RUN1/report.txt"); [ "$NFP" = 1 ] || fail "FAIL:STEP2:FIXEDPOINT-LINES=$NFP" 15
FP=$(grep -E '^heal-check: FixedPoint' "$RUN1/report.txt"); say "STEP2 FixedPoint: $FP"
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:STEP2:HEAL-DIRTYED-TREE" 14; } || true

# --- STEP 3: push, only now ---
git -C $WT checkout -q "$BR" 2>/dev/null || git -C $WT checkout -q -B "$BR" "$HEAL_HEAD"
git -C $WT show --stat --oneline "$HEAL_HEAD" | head -12
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:STEP3:DIRTY" 16; } || true
say "STEP3 push $HEAL_HEAD -> origin/$BR"
git -C $WT push origin "$BR" || fail "FAIL:STEP3:PUSH" 17
say "STEP3 origin head=$(git -C $WT rev-parse origin/$BR)"
say "VERDICT=OK-PUSHED binary=$BINSHA heal_exit=0 FixedPoint='$FP'"
src/v1/stage0/src/v1_compiler_compile.rs\nsrc/v1/stage0/src/v1_compiler_infer_lookup.rs\nsrc/v1/stage0/src/v1_compiler_infer.rs'
grep -qxF 'src/v1/stage0/src/v1_compiler_infer.rs' <<< "$CHANGED" || { echo "CHANGED: $CHANGED"; fail "FAIL:PRE:HEAL-DIFF-MISSING-INFER" 4; }
[ -n "$CHANGED" ] || fail "FAIL:PRE:HEAL-DIFF-EMPTY" 4
while IFS= read -r f; do
  [ -n "$f" ] || continue
  grep -qxF "$f" <<< "$EXPECT" || { echo "CHANGED: $CHANGED"; fail "FAIL:PRE:HEAL-DIFF-OUTSIDE-THREE: $f" 4; }
done <<< "$CHANGED"
say "PRE heal commit changes $(printf '%s\n' "$CHANGED" | grep -c .) mirror(s): $(tr '\n' ' ' <<< "$CHANGED")"

# --- STEP 1: cold build of the heal commit, private target, cap 900 s; install ---
export RUSTC_WRAPPER= CTRL_BUILD_BYPASS_SHIMS=1 CARGO_TARGET_DIR="$FRESH"
tc=$(grep -m1 '^channel' "$WT/rust-toolchain.toml" | cut -d'"' -f2)
[ "$tc" = "1.93.0" ] || fail "FAIL:SEED:CHANNEL-$tc" 6
case "$(cd "$WT" && rustc --version)" in "rustc $tc "*) ;; *) fail "FAIL:SEED:RUSTC" 6 ;; esac
say "STEP1 build heal head cold fresh-target=$FRESH cap=900s"
( cd "$WT" && GITHUB_SHA="$HEAL_HEAD" timeout 900 cargo build --release -p v1-compiler --bin gunbc ) > "$LOG/build.log" 2>&1 \
  || fail "FAIL:STEP1:BUILD-OR-CAP" 11
BIN="$FRESH/release/gunbc"; [ -x "$BIN" ] || fail "FAIL:STEP1:NO-BINARY" 12
VER=$(cd "$WT" && "$BIN" --version | head -n 1)
[ "$VER" = "gunbc $HEAL_HEAD" ] || fail "FAIL:STEP1:VERSION=$VER (must equal heal head, no -dirty)" 12
BINSHA=$(sha256sum "$BIN" | cut -d' ' -f1); say "STEP1 binary=$BINSHA version=$VER"
RUNBIN=$WT/target/release/gunbc; mkdir -p "$WT/target/release"
if [ -e "$RUNBIN" ]; then mv "$RUNBIN" "$RUNBIN.aside-$RUN_TAG"; say "installed the old target/release/gunbc aside"; fi
cp "$BIN" "$RUNBIN"
[ "$(sha256sum "$RUNBIN" | cut -d' ' -f1)" = "$BINSHA" ] || fail "FAIL:STEP1:INSTALLED-BINARY-DIFFERS" 13

# --- STEP 2: heal_check with the heal binary: exit code from the FIRST wait, anchored FixedPoint in report.txt ---
HEAL=$WT/target/heal-check; mkdir -p "$HEAL"
runs(){ find "$HEAL" -maxdepth 1 -type d -name 'run.*' | sort; }
runs > "$LOG/runs.before"
fresh(){ comm -13 "$LOG/runs.before" <(runs); }
marked(){ local d; for d in /proc/[0-9]*; do if grep -qzxF "MY_HEAL_MARK=$MY_HEAL_MARK" "$d/environ" 2>/dev/null; then echo "${d#/proc/}"; fi; done; return 0; }
stop_heal(){ local p n; for n in 1 2 3; do for p in $(marked); do kill -TERM "$p" 2>/dev/null || true; done; sleep 2; [ -n "$(marked)" ] || return 0; done; for p in $(marked); do kill -KILL "$p" 2>/dev/null || true; done; }
say "STEP2 heal_check pid-launch mark=$MY_HEAL_MARK"
( cd "$WT" && env -u CARGO_TARGET_DIR MY_HEAL_MARK="$MY_HEAL_MARK" target/release/gunbc run --source-root dag --source-root src/v2 \
    --entry dag/gunbc/heal_check.dag --function heal_check ) > "$LOG/healcheck.log" 2>&1 &
HEAL_PID=$!
RUN1=; END=
while [ -z "$END" ]; do
  sleep 10
  mapfile -t N < <(fresh)
  if [ -z "$RUN1" ] && [ "${#N[@]}" -gt 1 ]; then stop_heal; fail "FAIL:STEP2:TWO-RUN-DIRS-AT-ONCE" 15; fi
  if [ -z "$RUN1" ] && [ "${#N[@]}" = 1 ]; then RUN1=${N[0]}; say "STEP2 run dir=$RUN1"; fi
  if ! kill -0 "$HEAL_PID" 2>/dev/null; then END=HEAL-EXITED
  elif [ $(( $(date +%s) - T0 )) -ge 5000 ]; then END=DEADLINE; fi
done
set +e; wait "$HEAL_PID"; HEXIT=$?; set -e   # FIRST and only wait on this pid (manager: a second wait answers 0)
say "STEP2 end=$END exit=$HEXIT (first wait) still-marked=[$(marked | tr '\n' ' ')]"
stop_heal
[ "$END" = HEAL-EXITED ] || { tail -n 20 "$LOG/healcheck.log" | cut -c1-400; fail "FAIL:STEP2:$END" 15; }
[ "$HEXIT" = 0 ] || { tail -n 20 "$LOG/healcheck.log" | cut -c1-400; fail "FAIL:STEP2:HEAL-EXIT=$HEXIT" 15; }
[ -f "$RUN1/report.txt" ] || fail "FAIL:STEP2:NO-REPORT" 15
grep -qE '^heal-check: FixedPoint mirrors=[0-9]+ artifacts=[0-9]+$' "$RUN1/report.txt" \
  || { grep -aE 'heal-check:' "$RUN1/report.txt" | tail -10; fail "FAIL:STEP2:NO-FIXEDPOINT" 15; }
NFP=$(grep -cE '^heal-check: FixedPoint' "$RUN1/report.txt"); [ "$NFP" = 1 ] || fail "FAIL:STEP2:FIXEDPOINT-LINES=$NFP" 15
FP=$(grep -E '^heal-check: FixedPoint' "$RUN1/report.txt"); say "STEP2 FixedPoint: $FP"
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:STEP2:HEAL-DIRTYED-TREE" 14; } || true

# --- STEP 3: push, only now ---
git -C $WT checkout -q "$BR" 2>/dev/null || git -C $WT checkout -q -B "$BR" "$HEAL_HEAD"
git -C $WT show --stat --oneline "$HEAL_HEAD" | head -12
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:STEP3:DIRTY" 16; } || true
say "STEP3 push $HEAL_HEAD -> origin/$BR"
git -C $WT push origin "$BR" || fail "FAIL:STEP3:PUSH" 17
say "STEP3 origin head=$(git -C $WT rev-parse origin/$BR)"
say "VERDICT=OK-PUSHED binary=$BINSHA heal_exit=0 FixedPoint='$FP'"
