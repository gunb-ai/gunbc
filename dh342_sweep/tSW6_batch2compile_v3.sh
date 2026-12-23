#!/usr/bin/env bash
# tSW6 v2 batch-2 combined-tree compile WITH main control (manager msg_a36e7fb6).
# Node compiler-closure-names-homed-and-types-merged; leaf leftover-short-names-sweep.
# Four compiles, one after another, caps 1200 s each (4800 total), same binary, two clean worktrees.
#   main tree: 82b28452edc868a125611772150111ef1086868d  (worktree b2main_wt)
#   combined : main + e51544aa88cd + d3a06feb72b6 + 19f60f811659, tree a8032ba7a62edc3f7fe7b9e930c852dc19e43e0e (b2cmp_wt)
# probe (untracked in both, identical): dag/dh342/probe_entry.dag sha256 23bec23896f5362dd7ac7f329d4845ea76c97d0c2ec39aeb9424e88e6763122a
EV=/home/briansrls/.worktrees/gunbc/deep-hawk-342-evidence
MAINW="$EV/scratch/b2main_wt"
COMBW="$EV/scratch/b2cmp_wt"
BIN="$EV/target-turns/SW3-batch1-resolve_20261223T183101Z/release/gunbc"
EXPECT_MAIN=82b28452edc868a125611772150111ef1086868d
EXPECT_COMB=a8032ba7a62edc3f7fe7b9e930c852dc19e43e0e
EXPECT_BIN=f68970f9d949aad2a1acc8513e38791255bf60c0bfb5181cbfce350f2bd94ab3
EXPECT_PROBE=23bec23896f5362dd7ac7f329d4845ea76c97d0c2ec39aeb9424e88e6763122a
LOGD="$EV/logs"; TS=$(date -u +%Y%m%dT%H%M%SZ)
ENTRIES="dag/test/claim/live_deploy/release_pair_activation_exec_witness.dag dag/dh342/probe_entry.dag"
DIAG_RE='^error\['
DONE_RE='^[0-9]+ (blocking )?error\(s\)'
say(){ printf "SW6| %s\n" "$*"; }
[ -x "$BIN" ] || { say "ABORT bin_missing"; exit 31; }
[ "$(sha256sum "$BIN" | cut -d' ' -f1)" = "$EXPECT_BIN" ] || { say "ABORT bin_sha"; exit 32; }
[ "$(git -C "$MAINW" rev-parse HEAD)" = "$EXPECT_MAIN" ] || { say "ABORT main_tree"; exit 33; }
[ "$(git -C "$COMBW" rev-parse HEAD^{tree})" = "$EXPECT_COMB" ] || { say "ABORT comb_tree"; exit 33; }
for W in "$MAINW" "$COMBW"; do
  [ "$(sha256sum "$W/dag/dh342/probe_entry.dag" | cut -d' ' -f1)" = "$EXPECT_PROBE" ] || { say "ABORT probe_sha w=$W"; exit 34; }
  D=$(git -C "$W" status --porcelain --untracked-files=all | grep -vxF "?? dag/dh342/probe_entry.dag" | wc -l)
  [ "$D" = 0 ] || { say "ABORT dirty w=$W lines=$D"; exit 35; }
done
say "PRECHECKS_OK main=$EXPECT_MAIN comb_tree=$EXPECT_COMB bin=$EXPECT_BIN probe=$EXPECT_PROBE"
for TREE in main comb; do
  W=$([ $TREE = main ] && echo "$MAINW" || echo "$COMBW")
  for E in $ENTRIES; do
    TAG=$(basename "$E" .dag)
    OUTD="$EV/scratch/sw6_out_${TREE}_${TAG}_${TS}"; mkdir -p "$OUTD"
    LOG="$LOGD/SW6_${TREE}_${TAG}_${TS}.log"
    t0=$(date +%s)
    ( cd "$W" && timeout 1200 "$BIN" compile --entry "$E" --source-root dag --source-root src/v2 \
        --target dag --local --output-dir "$OUTD" ) > "$LOG" 2>&1
    RC=$?
    t1=$(date +%s)
    grep -E "$DIAG_RE" "$LOG" | sort -u > "$LOGD/SW6_${TREE}_${TAG}_diag_${TS}.txt"
    DONE=$(grep -E "$DONE_RE" "$LOG" | tail -1 | cut -c1-160)
    [ -n "$DONE" ] && DP=1 || DP=0
    say "COMPILE tree=$TREE entry=$E rc=$RC wall_s=$((t1-t0)) completion_proved=$DP done_line=\"$DONE\" log=$LOG out=$OUTD"
    eval "RC_${TREE}_${TAG}=$RC"; eval "DP_${TREE}_${TAG}=$DP"
  done
done
# places: file, name, lines from the three batch row csvs
cat "$EV/notes/dh342_SW5_rows_0.csv" "$EV/notes/dh342_SW5_rows_1.csv" "$EV/notes/dh342_SW5_rows_2.csv" > "$LOGD/SW6_places_${TS}.csv"
python3 - "$LOGD" "$TS" <<'PY'
import csv,sys,collections
LOGD,TS=sys.argv[1],sys.argv[2]
def load(tree):
    s=set()
    for tag in ("release_pair_activation_exec_witness","probe_entry"):
        try:
            for l in open(f"{LOGD}/SW6_{tree}_{tag}_diag_{TS}.txt"):
                s.add(l.rstrip("\n"))
        except FileNotFoundError: pass
    return s
def hits(s,f,ln,nm):
    key=f"[{f}:{ln}:"
    return any(key in l and (nm in l) for l in s)
M=load("main"); C=load("comb")
files=set()
for n in (1,2,3):
    for l in open("/home/briansrls/.worktrees/gunbc/deep-hawk-342-evidence/notes/b2/dh342_b2p%d_files.txt" % n):
        files.add(l.strip())
places=collections.OrderedDict()
for r in csv.reader(open(f"{LOGD}/SW6_places_{TS}.csv")):
    if not r or r[0]=="file" or r[5] not in ("CAST-QUALIFY","SVC-QUALIFY"): continue
    places.setdefault((r[0],r[1]),[]).extend(r[7].split(";"))
CONF=FAIL=UNC=0
for (f,nm),lns in places.items():
    m=any(hits(M,f,int(x),nm) for x in lns)
    c=any(hits(C,f,int(x),nm) for x in lns)
    if c: FAIL+=1; print(f"SW6| FAIL| {f} {nm} lines={';'.join(lns)}")
    elif m: CONF+=1
    else: UNC+=1; print(f"SW6| UNCONFIRMED| {f} {nm} lines={';'.join(lns)}")
print(f"SW6| PLACES total={len(places)} confirmed={CONF} fail={FAIL} unconfirmed={UNC}")
# new diagnostics in comb vs main, restricted to the 94 files
NEW=[]; KNOWN=0
for l in sorted(C-M):
    head=l.split("]")[0]
    for f in files:
        if f in head:
            NEW.append(l); break
for l in sorted(M):
    head=l.split("]")[0]
    if any(f in head for f in files): KNOWN+=1
print(f"SW6| KNOWN_IN_MAIN lines={KNOWN} (listed in logs, no verdict)")
for l in NEW: print("SW6| NEW| "+l[:200])
print(f"SW6| NEW_TOTAL lines={len(NEW)} (FAIL until read)")
open(f"{LOGD}/SW6_counters_{TS}.txt","w").write(f"{len(places)} {CONF} {FAIL} {UNC} {len(NEW)}\n")
PY
# per-case completion verdict + overall verdict
NOVERDICT=0
for TREE in main comb; do
  for E in $ENTRIES; do
    TAG=$(basename "$E" .dag)
    eval "RC=\$RC_${TREE}_${TAG}"; eval "DP=\$DP_${TREE}_${TAG}"
    if [ "$RC" = 124 ] || [ "$RC" = 137 ] || [ "$DP" = 0 ]; then
      say "NOVERDICT tree=$TREE entry=$E rc=$RC completion_proved=$DP"; NOVERDICT=1
    fi
  done
done
read TOT CONF FAIL UNC NEWN < "$LOGD/SW6_counters_${TS}.txt" || { say "NOVERDICT counters_missing"; NOVERDICT=1; }
[ "${TOT:-0}" -gt 0 ] || { say "NOVERDICT no_places"; NOVERDICT=1; }
if [ "$NOVERDICT" = 1 ]; then say "VERDICT=NOVERDICT (a compile was cut or did not reach its end)"
elif [ "$FAIL" -gt 0 ] || [ "$NEWN" -gt 0 ]; then say "VERDICT=FAIL places_fail=$FAIL new_lines=$NEWN confirmed=$CONF unconfirmed=$UNC"
elif [ "$UNC" -gt 0 ]; then say "VERDICT=PARTIAL places_confirmed=$CONF unconfirmed=$UNC new_lines=0"
else say "VERDICT=PASS places_confirmed=$CONF unconfirmed=$UNC new_lines=0 (unconfirmed places are listed above)"
fi
say "DONE ts=$TS logs_under=$LOGD"
exit 0
