#!/bin/bash
set -u
export CARGO_HOME=/session-home/snappy-heron-510/cargo-home
export HOME=/session-home/snappy-heron-510
export CARGO_TARGET_DIR=/session-home/snappy-heron-510/probe-target
EV=/session-home/snappy-heron-510/evidence
PROBE=/tmp/snappy-probe3
# 1) build probe binary (cargo honors CARGO_TARGET_DIR=/cargo-target; then refresh worktree-visible path)
cd $PROBE && cargo build --release --bin gunbc -j2 RUSTC_WRAPPER= > $EV/probe3-build.log 2>&1
echo "PROBE_BUILD_RC=$?"
sha256sum $CARGO_TARGET_DIR/release/gunbc
PB=$CARGO_TARGET_DIR/release/gunbc
# 2) emit the two probes with the probe binary (fresh output dirs)
$PB compile --source-root $PROBE/target/snappy-fx-eopt --entry $PROBE/target/snappy-fx-eopt/fx/enumopt/marked.dag --target rust --output-dir $PROBE/target/snappy-obs-p3eopt > $EV/probe3-eopt-emit.log 2>&1
echo "P3_EOPT_EMIT_RC=$?"
$PB compile --source-root $PROBE/target/snappy-fx-anr --entry $PROBE/target/snappy-fx-anr/fx/anonrec/marked.dag --target rust --output-dir $PROBE/target/snappy-obs-p3anr > $EV/probe3-anr-emit.log 2>&1
echo "P3_ANR_EMIT_RC=$?"
echo "--- probe emit: nested optional match branch ---"
grep -A3 "pub fn peek" $PROBE/target/snappy-obs-p3eopt/src/v1/stage0/src/fx_enumopt_marked.rs | head -6
echo "--- probe emit: anon literal ---"
grep -n "= Widget {\|= Rc::new(Widget {" $PROBE/target/snappy-obs-p3anr/src/v1/stage0/src/fx_anonrec_marked.rs
# 3) cargo builds of probe crates (expect rc!=0: shape defect restored)
(cd $PROBE/target/snappy-obs-p3eopt && cargo build --offline -j2) > $EV/probe3-cargo-eopt.log 2>&1
echo "P3_CARGO_EOPT_RC=$?"
grep -m2 -E "^error(\[|:)" $EV/probe3-cargo-eopt.log
(cd $PROBE/target/snappy-obs-p3anr && cargo build --offline -j2) > $EV/probe3-cargo-anr.log 2>&1
echo "P3_CARGO_ANR_RC=$?"
grep -m2 -E "^error(\[|:)" $EV/probe3-cargo-anr.log
# 4) the two new cells under the probe binary (expect DID NOT HOLD)
cd $PROBE
$PB test "//test/claim/shared_type_consistency_guard_witness:all" --source-root dag --source-root src/v2 --source-root src/v1 2>&1 | grep -E "NESTED OPTIONAL|ANONREC UNIQUE" > $EV/probe3-cells.log
echo "PROBE3 DONE"
