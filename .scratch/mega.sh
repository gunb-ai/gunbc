set -u
BIN=$HOME/.worktrees/gunbc/merry-bat-646-target-r2/release/gunbc
D=/home/briansrls/.worktrees/gunbc
REC=$D/mb5-spor/.scratch/receipts
mkdir -p $REC
LABEL=//test/claim/stage0_partition_owner_relation_witness:all
[ -x "$BIN" ] || { echo "FATAL binary missing $BIN"; exit 9; }
echo "MEGA-START $(date -u +%H:%M:%SZ) bin_sha256=$(sha256sum $BIN | cut -c1-16)"
cd $D/mb5-spor
export GITHUB_SHA=$(git rev-parse HEAD)
echo "HEAD=$GITHUB_SHA"
echo "--- leg compile-failfast ---"
FAILFAST=0
for f in dag/test/claim/stage0_partition_owner_relation_witness.dag src/v1/05_emit_rust.dag src/v1/stage0_crates.dag dag/gunbc/stage0/stage0_emitted_edge_admission.dag src/v2/compiler/self_host/stage0_executable_assembly.dag; do
  timeout 900 $BIN compile --source-root dag --source-root src/v1 --source-root src/v2 --entry $f --output-dir .scratch/compile-out/$f --target rust > $REC/COMPILE_$(basename $f).log 2>&1
  rc=$?
  echo "compile $f rc=$rc $(date -u +%H:%M:%SZ)"
  if [ $rc -ne 0 ]; then FAILFAST=1; tail -20 $REC/COMPILE_$(basename $f).log; fi
done
if [ $FAILFAST -eq 1 ]; then echo "MEGA-ABORT compile failures $(date -u +%H:%M:%SZ)"; exit 5; fi
echo "--- leg heal ---"
timeout 3600 $BIN run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair > $REC/HEAL.log 2>&1
echo "heal rc=$? $(date -u +%H:%M:%SZ)"
tail -5 $REC/HEAL.log
git status --porcelain > $REC/HEAL_DIRTY.txt
echo "heal_dirty_lines=$(wc -l < $REC/HEAL_DIRTY.txt)"
echo "--- leg head claims ---"
timeout 900 $BIN test --local $LABEL > $REC/CLAIMS_HEAD.log 2>&1
echo "head rc=$? $(date -u +%H:%M:%SZ)"
grep -i "hold\|refus\|fail\|error\|HELD\|claim" $REC/CLAIMS_HEAD.log | head -30
echo "--- leg probe claims ---"
cd $D/mb5-probe
export GITHUB_SHA=$(git rev-parse HEAD)
echo "PROBE=$GITHUB_SHA"
timeout 900 $BIN test --local $LABEL > $REC/CLAIMS_PROBE.log 2>&1
echo "probe rc=$? $(date -u +%H:%M:%SZ)"
grep -i "hold\|refus\|fail\|error\|HELD\|claim" $REC/CLAIMS_PROBE.log | head -30
echo "--- leg main claims (expect refusal: module absent on main) ---"
cd $D/mb5-main
export GITHUB_SHA=$(git rev-parse HEAD)
echo "MAIN=$GITHUB_SHA"
timeout 900 $BIN test --local $LABEL > $REC/CLAIMS_MAIN.log 2>&1
echo "main rc=$? $(date -u +%H:%M:%SZ)"
grep -i "hold\|refus\|fail\|error\|HELD\|claim" $REC/CLAIMS_MAIN.log | head -10
echo "MEGA-DONE $(date -u +%H:%M:%SZ)"
