#!/usr/bin/env bash
# turn1-sc611-heal.sh -- TURN 1 of the one-heal stack for #18641, per manager stern-ant-257 msg_b5800376/msg_362f8580.
# Stack (pinned; manager msg_aa4bef33): MAIN_SHA passed at launch, PIN = 014dacce1735784cffd035892bf7ee46dac68350, which must be an
# ancestor of origin/main at run time; #18668 head ca556b007017 (already in the checkpoint, verified);
# #18652 and gentle-wolf-614 NOT riding (side chat requested changes on #18652 at 1d34aa498e3; manager: don't wait).
# #18491 is on main: heal refuses a gunbc binary whose build slice isn't the checkout's, so the EMITTER IS BUILT FROM EXACTLY THE MERGED TREE, in this turn.
# Steps: guard; preconditions; STEP-M merge main (only allowed conflict: v1_compiler_infer.rs, kept OURS -- the manager's
#   starting mirror for #18641; main's side still carries the 41 keyed lines #18641 retires); STEP-A cold build of the merged
#   head (cap 900 s, --version == merged head, no -dirty); STEP-B install at target/release/gunbc; STEP-C heal_repair
#   generation 1 only, stop when the second run dir appears (its appearance proves the regenerated tree compiled; if heal
#   exits before that, the build error is the finding: send it); STEP-D allowed changes a SUBSET of the three mirrors that
#   CONTAINS v1_compiler_infer.rs, each cmp-equal to the first run's emitted/src/<basename>; anything outside the three
#   stops as STOP-FOR-REVIEW, nothing committed; STEP-E local commit, NO push (message names the files that really changed).
# Launch (manager's queue route (b), detached, absolute paths; turn-wall-v2 owns TURN_MARK, this script NEVER sets it):
#   cd /home/briansrls/.worktrees/gunbc && ./heavy-gate.sh && setsid nohup ./heavy-fifo.sh still-crab-611 turn1_sc611_<RUN_TAG> \
#     /home/briansrls/.worktrees/gunbc/turn-wall-v2.sh 88 -- env -u CARGO_TARGET_DIR bash /home/briansrls/.worktrees/gunbc/still-crab-611-inbox/turn1-sc611-heal.sh <MAIN_SHA> <CHECKPOINT> <RUN_TAG>
set -euo pipefail
IDLINE="turn1-sc611-heal still-crab-611"
say(){ echo "$IDLINE $*"; }
fail(){ say "VERDICT=$1"; exit "${2:-1}"; }
trap 'say "FAIL:UNEXPECTED:rc=$?:line=$LINENO"' ERR

WT=/home/briansrls/.worktrees/gunbc/sc611-fix2b
E=/home/briansrls/.worktrees/gunbc/still-crab-611-evidence
LOCKDIR=/home/briansrls/.worktrees/gunbc
BR=session/still-crab-611-fix2-carrier-retirement
MAIN_SHA=${1:?usage: turn1-sc611-heal.sh MAIN_SHA CHECKPOINT RUN_TAG}
CHECKPOINT=${2:?usage: turn1-sc611-heal.sh MAIN_SHA CHECKPOINT RUN_TAG}
RUN_TAG=${3:?usage: turn1-sc611-heal.sh MAIN_SHA CHECKPOINT RUN_TAG}
MY_HEAL_MARK="turn1-sc611-$RUN_TAG"
T0=$(date +%s)
[[ $MAIN_SHA =~ ^[0-9a-f]{40}$ ]]    || fail "FAIL:PRE:MAIN-NOT-HEX" 3
[[ $CHECKPOINT =~ ^[0-9a-f]{40}$ ]] || fail "FAIL:PRE:CHECKPOINT-NOT-HEX" 3
PIN_18668=ca556b007017e5110258ec801f0258555e6bca44
say "MAIN=$MAIN_SHA CHECKPOINT=$CHECKPOINT PIN_18668=$PIN_18668"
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
git -C $WT cat-file -e "$CHECKPOINT^{commit}" || fail "FAIL:PRE:CHECKPOINT-NOT-COMMIT" 4
git -C $WT cat-file -e "$MAIN_SHA^{commit}"    || fail "FAIL:PRE:MAIN-NOT-COMMIT" 4
[ "$(git -C $WT rev-parse "$BR")" = "$CHECKPOINT" ] || fail "FAIL:PRE:BR-NOT-CHECKPOINT" 4
git -C $WT checkout -q --detach "$CHECKPOINT" || fail "FAIL:PRE:CHECKOUT" 4
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:PRE:WT-DIRTY" 4; } || true
git -C $WT merge-base --is-ancestor "$PIN_18668" "$CHECKPOINT" || fail "FAIL:PRE:PIN-18668-NOT-ANCESTOR" 4
! git -C $WT grep -q 'keyed_import_facts:' -- src/v1/04_infer.dag || fail "FAIL:PRE:KEYED-ROW-STILL-IN-DAG" 4
! git -C $WT grep -q 'program_import_facts' -- src/v1/stage0/src/cli_run/demand_acquire.rs || fail "FAIL:PRE:HANDWRITTEN-STILL-SETS-CARRIER" 4
[ "$(git -C $WT show "$CHECKPOINT:src/v1/stage0/src/v1_compiler_infer.rs" | grep -c 'keyed_import_facts' || true)" = "0" ] \
  || fail "FAIL:PRE:STARTING-MIRROR-NOT-OURS" 4

# --- STEP-M: merge main at MAIN_SHA; the only allowed conflict is the infer mirror, kept OURS ---
# (manager msg_aa4bef33 B.1: main may move while we wait in the queue -- MAIN_SHA must be an ANCESTOR of origin/main, not equal it)
git -C $WT fetch -q origin main || fail "FAIL:STEP-M:FETCH" 9
git -C $WT merge-base --is-ancestor "$MAIN_SHA" origin/main \
  || fail "FAIL:STEP-M:MAIN-NOT-ANCESTOR-OF origin/main=$(git -C $WT rev-parse origin/main)" 9
if git -C $WT merge-base --is-ancestor "$MAIN_SHA" HEAD; then
  say "STEP-M main already contained ($MAIN_SHA), nothing to merge"
else
  git -C $WT merge --no-edit "$MAIN_SHA" -m "Merge main $MAIN_SHA into the #18641 heal stack" > "$LOG/merge.log" 2>&1 \
    || { UNM=$(git -C $WT diff --name-only --diff-filter=U | sort)
         if [ "$UNM" = "src/v1/stage0/src/v1_compiler_infer.rs" ]; then
           say "STEP-M conflict in the infer mirror only: keeping OURS (starting mirror from #18641, heal rewrites it)"
           git -C $WT checkout --ours -- src/v1/stage0/src/v1_compiler_infer.rs || fail "FAIL:STEP-M:OURS" 9
           git -C $WT add -- src/v1/stage0/src/v1_compiler_infer.rs || fail "FAIL:STEP-M:ADD" 9
           git -C $WT -c user.name='Brian Searls' -c user.email='briansrls@gmail.com' commit --no-edit -q || fail "FAIL:STEP-M:COMMIT" 9
         else
           git -C $WT merge --abort || true
           echo "UNMERGED: $UNM"; fail "STOP-FOR-REVIEW:MERGE-CONFLICTS (nothing merged)" 10
         fi; }
fi
MERGED=$(git -C $WT rev-parse HEAD)
say "STEP-M merged head=$MERGED"
git -C $WT status --porcelain | grep . && { echo "$(git -C $WT status --porcelain)"; fail "FAIL:STEP-M:DIRTY-AFTER-MERGE" 9; } || true
[ "$(git -C $WT show "$MERGED:src/v1/stage0/src/v1_compiler_infer.rs" | grep -c 'keyed_import_facts' || true)" = "0" ] \
  || fail "FAIL:STEP-M:MIRROR-GOT-THEIRS" 9

# --- STEP-A: cold build of the EMITTER from exactly the merged tree (the #18491 build-slice gate), cap 900 s ---
export RUSTC_WRAPPER= CTRL_BUILD_BYPASS_SHIMS=1 CARGO_TARGET_DIR="$FRESH"
tc=$(grep -m1 '^channel' "$WT/rust-toolchain.toml" | cut -d'"' -f2)
[ "$tc" = "1.93.0" ] || fail "FAIL:SEED:CHANNEL-$tc" 6
case "$(cd "$WT" && rustc --version)" in "rustc $tc "*) ;; *) fail "FAIL:SEED:RUSTC" 6 ;; esac
say "STEP-A build emitter from merged head, cold, fresh-target=$FRESH cap=900s"
( cd "$WT" && GITHUB_SHA="$MERGED" timeout 900 cargo build --release -p v1-compiler --bin gunbc ) > "$LOG/build-emitter.log" 2>&1 \
  || fail "FAIL:STEP-A:EMITTER-BUILD-OR-CAP" 11
BIN="$FRESH/release/gunbc"; [ -x "$BIN" ] || fail "FAIL:STEP-A:NO-BINARY" 12
VER=$(cd "$WT" && "$BIN" --version | head -n 1)
[ "$VER" = "gunbc $MERGED" ] || fail "FAIL:STEP-A:VERSION=$VER (must equal merged head, no -dirty)" 12
BINSHA=$(sha256sum "$BIN" | cut -d' ' -f1); say "STEP-A emitter binary=$BINSHA version=$VER"

# --- STEP-B: install the emitter at the path heal spawns ---
RUNBIN=$WT/target/release/gunbc; mkdir -p "$WT/target/release"
if [ -e "$RUNBIN" ]; then mv "$RUNBIN" "$RUNBIN.aside-$RUN_TAG"; say "installed the old target/release/gunbc aside"; fi
cp "$BIN" "$RUNBIN"
[ "$(sha256sum "$RUNBIN" | cut -d' ' -f1)" = "$BINSHA" ] || fail "FAIL:STEP-B:INSTALLED-EMITTER-DIFFERS" 13

# --- STEP-C: heal_repair with the emitter; generation 1 only; stop when run 2 appears ---
HEAL=$WT/target/heal-check; mkdir -p "$HEAL"
runs(){ find "$HEAL" -maxdepth 1 -type d -name 'run.*' | sort; }
runs > "$LOG/runs.before"
fresh(){ comm -13 "$LOG/runs.before" <(runs); }
marked(){ local d; for d in /proc/[0-9]*; do if grep -qzxF "MY_HEAL_MARK=$MY_HEAL_MARK" "$d/environ" 2>/dev/null; then echo "${d#/proc/}"; fi; done; return 0; }
stop_heal(){ local p n; for n in 1 2 3; do for p in $(marked); do kill -TERM "$p" 2>/dev/null || true; done; sleep 2; [ -n "$(marked)" ] || return 0; done; for p in $(marked); do kill -KILL "$p" 2>/dev/null || true; done; }
say "STEP-C heal_repair with emitter mark=$MY_HEAL_MARK"
( cd "$WT" && env -u CARGO_TARGET_DIR MY_HEAL_MARK="$MY_HEAL_MARK" target/release/gunbc run --source-root dag --source-root src/v2 \
    --entry dag/gunbc/heal_check.dag --function heal_repair ) > "$LOG/healrepair.log" 2>&1 &
HEAL_PID=$!
RUN1=; RUN2=; END=
while [ -z "$END" ]; do
  sleep 10
  mapfile -t N < <(fresh)
  if [ -z "$RUN1" ] && [ "${#N[@]}" -gt 1 ]; then stop_heal; fail "FAIL:STEP-C:TWO-RUN-DIRS-AT-ONCE" 15; fi
  if [ -z "$RUN1" ] && [ "${#N[@]}" = 1 ]; then RUN1=${N[0]}; say "STEP-C generation 1 dir=$RUN1"; fi
  if [ -n "$RUN1" ]; then for d in "${N[@]}"; do [ "$d" = "$RUN1" ] || RUN2=$d; done; fi
  if [ -n "$RUN2" ]; then END=GEN2-STARTED
  elif ! kill -0 "$HEAL_PID" 2>/dev/null; then END=HEAL-EXITED
  elif [ $(( $(date +%s) - T0 )) -ge 5000 ]; then END=DEADLINE; fi
done
stop_heal
wait "$HEAL_PID" 2>/dev/null || true
say "STEP-C end=$END run1=$RUN1 run2=$RUN2 still-marked=[$(marked | tr '\n' ' ')]"
if [ "$END" = HEAL-EXITED ]; then
  say "HEAL-EXITED-BEFORE-GEN2: regenerated build error is the finding"; tail -n 40 "$LOG/healrepair.log" | cut -c1-400
  [ -f "$LOG/healrepair.log" ] && cp "$LOG/healrepair.log" "$LOCKDIR/still-crab-611-legs/regenerated-build-error-turn1-$RUN_TAG.log"
  fail "FAIL:STEP-C:HEAL-EXITED-BEFORE-GEN2 (log saved; send to manager)" 15
fi
[ "$END" = GEN2-STARTED ] || { tail -n 20 "$LOG/healrepair.log" | cut -c1-400; fail "FAIL:STEP-C:$END" 15; }
[ ! -e "$RUN2/partition-boundary.exit" ] || fail "DISCARD:STEP-C:RUN2-FINISHED-EMITTING" 15
[ "$(cat "$RUN1/partition-boundary.exit" 2>/dev/null || true)" = 0 ] || fail "FAIL:STEP-C:RUN1-BOUNDARY-NOT-0" 15

# --- STEP-D: allowed changes EXACTLY the three mirrors, each cmp-equal to run 1's emitted/src ---
ALLOWED=$LOG/allowed-mirrors.txt
printf '%s\n' \
  'src/v1/stage0/src/v1_compiler_infer.rs' \
  'src/v1/stage0/src/v1_compiler_infer_lookup.rs' \
  'src/v1/stage0/src/v1_compiler_compile.rs' | sort > "$ALLOWED"
git -C "$WT" status --porcelain > "$LOG/status1.txt"
say "STEP-D changed files:"; cat "$LOG/status1.txt"
CHANGED=$(awk '{print $NF}' "$LOG/status1.txt" | sort -u | grep -v '^$' || true)
[ -n "$CHANGED" ] || fail "FAIL:STEP-D:NO-MIRRORS-CHANGED (question to the manager)" 14
N_ALLOWED_CHANGED=0
while IFS= read -r f; do
  [ -n "$f" ] || continue
  grep -qxF "$f" "$ALLOWED" || fail "STOP-FOR-REVIEW:OTHER-FILES-CHANGED (nothing committed): $f" 14
  cmp "$WT/$f" "$RUN1/emitted/src/$(basename "$f")" || fail "FAIL:STEP-D:NOT-RUN1-OUTPUT: $f" 14
  N_ALLOWED_CHANGED=$((N_ALLOWED_CHANGED+1))
done <<< "$CHANGED"
# (manager msg_aa4bef33 B.2: the expected changed set CONTAINS v1_compiler_infer.rs and is a SUBSET of the three --
#  infer_lookup.rs and compile.rs were healed in 0ce9641bfac and nothing of theirs changed since; the loop above already
#  stops anything outside the three; every changed file was cmp-equal to run 1's emitted/src)
grep -qxF 'src/v1/stage0/src/v1_compiler_infer.rs' <<< "$CHANGED" \
  || fail "FAIL:STEP-D:INFER-MIRROR-UNCHANGED (this heal must rewrite infer.rs)" 14
say "STEP-D OK: $N_ALLOWED_CHANGED mirror(s) changed, infer.rs among them, all cmp-equal to run 1"

# --- STEP-E: local commit of the healed mirrors, no push; the message names the files that really changed (manager msg_aa4bef33 B.3) ---
FILES=$(awk -F/ '{print $NF}' <<< "$CHANGED" | tr '\n' ',' | sed 's/,$//')
# shellcheck disable=SC2086
git -C $WT add -- $CHANGED || fail "FAIL:STEP-E:ADD" 18
git -C $WT -c user.name='Brian Searls' -c user.email='briansrls@gmail.com' commit -q \
  -m "heal: regenerate src/v1/stage0 mirrors from the carrier-retirement + main + #18668 stack (changed: $FILES)" \
  -m "Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>" || fail "FAIL:STEP-E:COMMIT" 19
git -C $WT checkout -q -B "$BR" HEAD || fail "FAIL:STEP-E:RESET-BR" 19
say "STEP-E heal commit=$(git -C $WT rev-parse HEAD) parent=$MERGED (branch $BR moved to it; NO push)"
say "VERDICT=OK turn1: run the emission check (turn2) before any push"
