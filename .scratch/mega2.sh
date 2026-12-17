set -u
BIN=$HOME/.worktrees/gunbc/merry-bat-646-target-r2/release/gunbc
D=/home/briansrls/.worktrees/gunbc
REC=$D/mb5-spor/.scratch/receipts
mkdir -p $REC
MOD=stage0_partition_owner_relation_witness
LABEL=//test/claim/$MOD:all
FNFN=//test/claim/$MOD:the_unique_module_bearing_owner_is_found
SR3="--source-root dag --source-root src/v1 --source-root src/v2"
[ -x "$BIN" ] || { echo "FATAL binary missing"; exit 9; }
cd $D/mb5-spor
export CTRL_BUILD_BYPASS_SHIMS=1
mkdir -p target/release
ln -sf $BIN target/release/gunbc
echo "=== diag default-route (expect unresolved import) $(date -u +%H:%M:%SZ)"
export GITHUB_SHA=$(git rev-parse HEAD)
timeout 900 $BIN test --local $FNFN > $REC/DIAG_DEFAULT.log 2>&1; echo "diag_default rc=$?"
tail -2 $REC/DIAG_DEFAULT.log
echo "=== diag 3-root route (expect progress) $(date -u +%H:%M:%SZ)"
timeout 900 $BIN test --local $SR3 $FNFN > $REC/DIAG_3ROOT.log 2>&1; echo "diag_3root rc=$?"
tail -2 $REC/DIAG_3ROOT.log
echo "=== heal run 1 $(date -u +%H:%M:%SZ)"
timeout 3600 $BIN run $SR3 --entry dag/gunbc/heal_check.dag --function heal_repair > $REC/HEAL1.log 2>&1
echo "heal1 rc=$? $(date -u +%H:%M:%SZ)"
tail -4 $REC/HEAL1.log
git status --porcelain > $REC/HEAL1_DIRTY.txt
echo "heal1_dirty=$(wc -l < $REC/HEAL1_DIRTY.txt)"
cat $REC/HEAL1_DIRTY.txt | head -20
if [ -s $REC/HEAL1_DIRTY.txt ]; then
  echo "=== commit regenerated artifacts ==="
  git add -u
  git add src/v1/stage0 2>/dev/null
  if git diff --cached --quiet; then
    echo "no tracked regenerations to commit"
    REBUILD=0
  else
    git -c user.name=merry-bat-646 -c user.email=dev@gunbc.ai commit -q -m "stage0-partition-owner-has-one-relation: regenerate stage0 mirrors via heal_repair"
    echo "committed=$(git rev-parse --short HEAD)"
    REBUILD=1
  fi
  if [ "$REBUILD" = "1" ]; then
  echo "=== rebuild binary from regenerated tree $(date -u +%H:%M:%SZ)"
  timeout 5400 cargo build --release --bin gunbc --target-dir $HOME/.worktrees/gunbc/merry-bat-646-target-r2 -j 6 > $REC/BUILD2.log 2>&1
  echo "build2 rc=$? $(date -u +%H:%M:%SZ)"
  tail -3 $REC/BUILD2.log
  echo "=== heal run 2 (expect FixedPoint) $(date -u +%H:%M:%SZ)"
  timeout 3600 $BIN run $SR3 --entry dag/gunbc/heal_check.dag --function heal_repair > $REC/HEAL2.log 2>&1
  echo "heal2 rc=$? $(date -u +%H:%M:%SZ)"
  tail -4 $REC/HEAL2.log
  git status --porcelain > $REC/HEAL2_DIRTY.txt
  echo "heal2_dirty=$(wc -l < $REC/HEAL2_DIRTY.txt)"; head -5 $REC/HEAL2_DIRTY.txt
  fi
fi
echo "=== FINAL HEAD $(git rev-parse HEAD) BIN sha256=$(sha256sum $BIN | cut -c1-16) $(date -u +%H:%M:%SZ)"
echo "=== leg head claims ==="
export GITHUB_SHA=$(git rev-parse HEAD)
timeout 1200 $BIN test --local $SR3 $LABEL > $REC/CLAIMS_HEAD.log 2>&1
echo "head rc=$? $(date -u +%H:%M:%SZ)"
grep -i "claim route:\|HELD\|did not hold\|UNOBSERVED" $REC/CLAIMS_HEAD.log | head -20
echo "=== leg probe claims ==="
cd $D/mb5-probe
export GITHUB_SHA=$(git rev-parse HEAD)
echo "PROBE=$GITHUB_SHA"
timeout 1200 $BIN test --local $SR3 $LABEL > $REC/CLAIMS_PROBE.log 2>&1
echo "probe rc=$? $(date -u +%H:%M:%SZ)"
grep -i "claim route:\|HELD\|did not hold\|UNOBSERVED" $REC/CLAIMS_PROBE.log | head -20
echo "=== leg main claims ==="
cd $D/mb5-main
export GITHUB_SHA=$(git rev-parse HEAD)
echo "MAIN=$GITHUB_SHA"
timeout 1200 $BIN test --local $SR3 $LABEL > $REC/CLAIMS_MAIN.log 2>&1
echo "main rc=$? $(date -u +%H:%M:%SZ)"
tail -3 $REC/CLAIMS_MAIN.log
echo "MEGA2-DONE $(date -u +%H:%M:%SZ)"
