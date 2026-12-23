#!/usr/bin/env bash
# turn1-sc611.sh -- TURN 1 of the two-turn heal control for #18641, per manager stern-ant-257 msg_71d409dc point 3.
# Pattern from stern-seal-261's turn1b.sh (sha256 670e5b65e7042fe6f4ee98238aaa86476c8cbcd1303ea7bfc05a8171c1f7d913), restructured:
# the checkpoint does NOT compile (the stage0 mirror still requires the retired program_import_facts field until regenerated),
# so TURN 1 does NOT cold-build the checkpoint. It builds the EMITTER from the merged main commit, installs it, and runs heal_repair.
#   a) emitter = clean build of the merged main commit (private target, cap 900 s, --version without -dirty)
#   b) check out the checkpoint, clean
#   c) install the emitter at target/release/gunbc, sha checked
#   d) heal_repair, generation 1 only, stop when the second run dir appears (its appearance proves the regenerated tree compiled;
#      if heal ends before that, the build error is the finding: send it)
#   e) allowed changes EXACTLY: src/v1/stage0/src/v1_compiler_infer.rs, v1_compiler_infer_lookup.rs, v1_compiler_compile.rs,
#      each cmp-equal to the first run's emitted/<basename>; FEWER is a question to the manager; any other file STOP-FOR-REVIEW, nothing committed
#   f) local commit, no push
# Launch (manager's queue route (b), detached, absolute paths; turn-wall-v2 owns TURN_MARK, this script NEVER sets it):
#   cd /home/briansrls/.worktrees/gunbc && ./heavy-gate.sh && setsid nohup ./heavy-fifo.sh still-crab-611 turn1_sc611_<RUN_TAG> \
#     /home/briansrls/.worktrees/gunbc/turn-wall-v2.sh 88 -- env -u CARGO_TARGET_DIR bash /home/briansrls/.worktrees/gunbc/still-crab-611-inbox/turn1-sc611.sh <EMITTER> <CHECKPOINT> <RUN_TAG>
set -euo pipefail
IDLINE="turn1-sc611 still-crab-611"
say(){ echo "$IDLINE $*"; }
fail(){ say "VERDICT=$1"; exit "${2:-1}"; }
trap 'say "FAIL:UNEXPECTED:rc=$?:line=$LINENO"' ERR

WT=/home/briansrls/.worktrees/gunbc/sc611-fix2b
E=/home/briansrls/.worktrees/gunbc/still-crab-611-evidence
LOCKDIR=/home/briansrls/.worktrees/gunbc
BR=session/still-crab-611-fix2-carrier-retirement
EMITTER=${1:?usage: turn1-sc611.sh EMITTER_SHA CHECKPOINT_SHA RUN_TAG}
CHECKPOINT=${2:?usage: turn1-sc611.sh EMITTER_SHA CHECKPOINT_SHA RUN_TAG}
RUN_TAG=${3:?usage: turn1-sc611.sh EMITTER_SHA CHECKPOINT_SHA RUN_TAG}
MY_HEAL_MARK="turn1-sc611-$RUN_TAG"
T0=$(date +%s)
[[ $EMITTER =~ ^[0-9a-f]{40}$ ]]    || fail "FAIL:PRE:EMITTER-NOT-HEX" 3
[[ $CHECKPOINT =~ ^[0-9a-f]{40}$ ]] || fail "FAIL:PRE:CHECKPOINT-NOT-HEX" 3
PIN_18607=$(tr -d '[:space:]' < "$E/pins/18607.txt")
say "EMITTER=$EMITTER CHECKPOINT=$CHECKPOINT PIN_18607=$PIN_18607"
LOG=$LOCKDIR/still-crab-611-legs/turn1_$RUN_TAG; mkdir -p "$LOG"
FRESH=$E/turn1-$RUN_TAG/seed-target; mkdir -p "$(dirname "$FRESH")"
[ ! -d "$FRESH" ] || fail "FAIL:PRE:FRESH-TARGET-EXISTS" 5

# --- heavy ownership guard ---
OWN=$(grep -h "still-crab-611 | turn1_sc611_$RUN_TAG" $LOCKDIR/.heavy-lock.owner* 2>/dev/null | head -1 || true)
[ -n "$OWN" ] || fail "FAIL:GUARD:OWNER-FILE-NOT-NAME-US" 7
TICK=$(printf '%s' "$OWN" | sed -n 's/.*| ticket \([0-9][0-9]*\) | slot .*/\1/p' || true)
[ -n "$TICK" ] || fail "FAIL:GUARD:OWNER-LINE-NO-TICKET" 7
RUNF=$LOCKDIR/.heavy-queue/run-$(printf '%010d' "$TICK")
[ -e "$RUNF" ] || fail "FAIL:GUARD:RUNFILE-MISSING" 7
AGE=$(( $(date +%s) - $(stat -c %Y "$RUNF") )); [ "$AGE" -le 90 ] || fail "FAIL:GUARD:RUNFILE-HEARTBEAT-STALE" 7
say "IN-QUEUE-GUARD OK ticket=$TICK age=${AGE}s"

# --- preconditions ---
git -C $WT cat-file -e "$EMITTER^{commit}"    || fail "FAIL:PRE:EMITTER-NOT-COMMIT" 3
git -C $WT cat-file -e "$CHECKPOINT^{commit}" || fail "FAIL:PRE:CHECKPOINT-NOT-COMMIT" 3
[ "$(git -C $WT rev-parse "$BR")" = "$CHECKPOINT" ] || fail "FAIL:PRE:BR-NOT-CHECKPOINT" 4
git -C $WT merge-base --is-ancestor "$EMITTER"    "$CHECKPOINT" || fail "FAIL:PRE:EMITTER-NOT-ANCESTOR" 4
git -C $WT merge-base --is-ancestor "$PIN_18607"  "$CHECKPOINT" || fail "FAIL:PRE:PIN-18607-NOT-ANCESTOR" 4
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:PRE:WT-DIRTY" 4; } || true
# the emitter must be a clean main commit: it must contain the keyed carrier still (it emits the stale mirror)
git -C $WT grep -q 'keyed_import_facts:' -- src/v1/04_infer.dag "$EMITTER" || say "NOTE:emitter-dag-lacks-keyed-row (informational)"

# --- STEP a: clean build of the EMITTER commit, private target, cap 900 s ---
export RUSTC_WRAPPER= CTRL_BUILD_BYPASS_SHIMS=1 CARGO_TARGET_DIR="$FRESH"
tc=$(grep -m1 '^channel' "$WT/rust-toolchain.toml" | cut -d'"' -f2)
[ "$tc" = "1.93.0" ] || fail "FAIL:SEED:CHANNEL-$tc" 6
case "$(cd "$WT" && rustc --version)" in "rustc $tc "*) ;; *) fail "FAIL:SEED:RUSTC" 6 ;; esac
git -C $WT checkout -q --detach "$EMITTER" || fail "FAIL:STEP-A:CHECKOUT-EMITTER" 8
say "STEP-A build emitter cold fresh-target=$FRESH cap=900s"
( cd "$WT" && GITHUB_SHA="$EMITTER" timeout 900 cargo build --release -p v1-compiler --bin gunbc ) > "$LOG/build-emitter.log" 2>&1 \
  || fail "FAIL:STEP-A:EMITTER-BUILD-OR-CAP" 11
BIN="$FRESH/release/gunbc"; [ -x "$BIN" ] || fail "FAIL:STEP-A:NO-BINARY" 12
VER=$(cd "$WT" && "$BIN" --version | head -n 1)
[ "$VER" = "gunbc $EMITTER" ] || fail "FAIL:STEP-A:VERSION=$VER (must equal emitter sha, no -dirty)" 12
BINSHA=$(sha256sum "$BIN" | cut -d' ' -f1); say "STEP-A emitter binary=$BINSHA version=$VER"

# --- STEP b: check out the checkpoint, clean ---
git -C $WT checkout -q --detach "$CHECKPOINT" || fail "FAIL:STEP-B:CHECKOUT-CHECKPOINT" 8
[ "$(git -C $WT rev-parse HEAD)" = "$CHECKPOINT" ] || fail "FAIL:STEP-B:HEAD" 8
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:STEP-B:DIRTY-AFTER-CHECKOUT" 8; } || true

# --- STEP c: install the emitter at the path heal spawns (gunbc_program reads target/release/gunbc) ---
RUNBIN=$WT/target/release/gunbc; mkdir -p "$WT/target/release"
if [ -e "$RUNBIN" ]; then mv "$RUNBIN" "$RUNBIN.aside-$RUN_TAG"; say "installed the old target/release/gunbc aside"; fi
cp "$BIN" "$RUNBIN"
[ "$(sha256sum "$RUNBIN" | cut -d' ' -f1)" = "$BINSHA" ] || fail "FAIL:STEP-C:INSTALLED-EMITTER-DIFFERS" 13

# --- STEP d: heal_repair with the emitter; generation 1 only; stop when run 2 appears ---
HEAL=$WT/target/heal-check; mkdir -p "$HEAL"
runs(){ find "$HEAL" -maxdepth 1 -type d -name 'run.*' | sort; }
runs > "$LOG/runs.before"
fresh(){ comm -13 "$LOG/runs.before" <(runs); }
marked(){ local d; for d in /proc/[0-9]*; do if grep -qzxF "MY_HEAL_MARK=$MY_HEAL_MARK" "$d/environ" 2>/dev/null; then echo "${d#/proc/}"; fi; done; return 0; }
stop_heal(){ local p n; for n in 1 2 3; do for p in $(marked); do kill -TERM "$p" 2>/dev/null || true; done; sleep 2; [ -n "$(marked)" ] || return 0; done; for p in $(marked); do kill -KILL "$p" 2>/dev/null || true; done; }
say "STEP-D heal_repair with emitter mark=$MY_HEAL_MARK"
( cd "$WT" && env -u CARGO_TARGET_DIR MY_HEAL_MARK="$MY_HEAL_MARK" target/release/gunbc run --source-root dag --source-root src/v2 \
    --entry dag/gunbc/heal_check.dag --function heal_repair ) > "$LOG/healrepair.log" 2>&1 &
HEAL_PID=$!
RUN1=; RUN2=; END=
while [ -z "$END" ]; do
  sleep 10
  mapfile -t N < <(fresh)
  if [ -z "$RUN1" ] && [ "${#N[@]}" -gt 1 ]; then stop_heal; fail "FAIL:STEP-D:TWO-RUN-DIRS-AT-ONCE" 15; fi
  if [ -z "$RUN1" ] && [ "${#N[@]}" = 1 ]; then RUN1=${N[0]}; say "STEP-D generation 1 dir=$RUN1"; fi
  if [ -n "$RUN1" ]; then for d in "${N[@]}"; do [ "$d" = "$RUN1" ] || RUN2=$d; done; fi
  if [ -n "$RUN2" ]; then END=GEN2-STARTED
  elif ! kill -0 "$HEAL_PID" 2>/dev/null; then END=HEAL-EXITED
  elif [ $(( $(date +%s) - T0 )) -ge 5000 ]; then END=DEADLINE; fi
done
stop_heal
wait "$HEAL_PID" 2>/dev/null || true
say "STEP-D end=$END run1=$RUN1 run2=$RUN2 still-marked=[$(marked | tr '\n' ' ')]"
if [ "$END" = HEAL-EXITED ]; then
  # the build error is the finding: the regenerated tree failed to compile -- send the log, do not proceed
  say "HEAL-EXITED-BEFORE-GEN2: regenerated build error is the finding"; tail -n 40 "$LOG/healrepair.log" | cut -c1-400
  [ -f "$LOG/healrepair.log" ] && cp "$LOG/healrepair.log" "$LOCKDIR/still-crab-611-legs/regenerated-build-error-turn1-$RUN_TAG.log"
  fail "FAIL:STEP-D:HEAL-EXITED-BEFORE-GEN2 (log saved; send to manager)" 15
fi
[ "$END" = GEN2-STARTED ] || { tail -n 20 "$LOG/healrepair.log" | cut -c1-400; fail "FAIL:STEP-D:$END" 15; }
[ ! -e "$RUN2/partition-boundary.exit" ] || fail "DISCARD:STEP-D:RUN2-FINISHED-EMITTING" 15
[ "$(cat "$RUN1/partition-boundary.exit" 2>/dev/null || true)" = 0 ] || fail "FAIL:STEP-D:RUN1-BOUNDARY-NOT-0" 15

# --- STEP e: allowed changes EXACTLY the three mirrors, each cmp-equal to run 1's emission ---
ALLOWED=$LOG/allowed-mirrors.txt
printf '%s\n' \
  'src/v1/stage0/src/v1_compiler_infer.rs' \
  'src/v1/stage0/src/v1_compiler_infer_lookup.rs' \
  'src/v1/stage0/src/v1_compiler_compile.rs' | sort > "$ALLOWED"
git -C "$WT" status --porcelain > "$LOG/status1.txt"
say "STEP-E changed files:"; cat "$LOG/status1.txt"
CHANGED=$(awk '{print $NF}' "$LOG/status1.txt" | sort -u | grep -v '^$' || true)
[ -n "$CHANGED" ] || fail "FAIL:STEP-E:NO-MIRRORS-CHANGED (question to the manager)" 14
N_ALLOWED_CHANGED=0
while IFS= read -r f; do
  [ -n "$f" ] || continue
  grep -qxF "$f" "$ALLOWED" || fail "STOP-FOR-REVIEW:OTHER-FILES-CHANGED (nothing committed): $f" 14
  cmp "$WT/$f" "$RUN1/emitted/$(basename "$f")" || fail "FAIL:STEP-E:NOT-RUN1-OUTPUT: $f" 14
  N_ALLOWED_CHANGED=$((N_ALLOWED_CHANGED+1))
done <<< "$CHANGED"
if [ "$N_ALLOWED_CHANGED" -lt 3 ]; then
  say "FEWER-THAN-THREE-MIRRORS-CHANGED: $N_ALLOWED_CHANGED of 3 -- question to the manager before anything else"
  while IFS= read -r f; do [ -f "$WT/$f" ] && grep -qxF "$f" <<< "$CHANGED" || { echo "UNCHANGED-MIRROR: $f"; git -C $WT diff --stat -- "$f" | cat; }; done < "$ALLOWED"
  fail "QUESTION:MANAGER:FEWER-THAN-THREE-MIRRORS ($N_ALLOWED_CHANGED of 3)" 14
fi

# --- STEP f: local commit of the healed mirrors, no push ---
# shellcheck disable=SC2086
git -C $WT add -- $CHANGED || fail "FAIL:STEP-F:ADD" 18
git -C $WT -c user.name='Brian Searls' -c user.email='briansrls@gmail.com' commit -q \
  -m "heal: regenerate src/v1/stage0 mirrors from the carrier-retirement + #18607 stack (infer, infer_lookup, compile)" \
  -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>" || fail "FAIL:STEP-F:COMMIT" 19
git -C $WT checkout -q -B "$BR" HEAD || fail "FAIL:STEP-F:RESET-BR" 19
say "STEP-F heal commit=$(git -C $WT rev-parse HEAD) (branch $BR moved to it; NO push)"
say "VERDICT=OK turn1: run the emission check (turn2) before any push"
