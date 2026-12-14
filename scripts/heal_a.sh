#!/bin/bash
# #17519 PR A heal legs. stage=build: cargo build of the head, install into
# target/release/gunbc (the gate's build-slice check reads that binary).
# stage=heal_repair / heal_check: the FixedPoint legs with the head-built binary.
# Heavy legs; run only when the host queue grants it (one heavy per boot id).
cd /home/briansrls/.worktrees/gunbc/neat-pike-903
export CARGO_HOME=$HOME/.cargo
export PATH=/opt/cargo/bin:/usr/bin:/bin
export TMPDIR=/session-home/neat-pike-903/tmp
unset RUSTC_WRAPPER CARGO_TARGET_DIR
export GITHUB_SHA=$(git rev-parse HEAD)
RESET_STAGE0() {
  git checkout -- src/v1/stage0 && git clean -fdq -- src/v1/stage0
  if [ -n "$(git status --porcelain src/v1/stage0)" ]; then
    echo "DIRTY-STAGE0: refusing to run $STAGE on a torn stage0 tree"; exit 9
  fi
}
STAGE=${1:-build}
case "$STAGE" in
  build)
    RESET_STAGE0
    CARGO_TARGET_DIR=/session-home/neat-pike-903/roster-target CARGO_BUILD_JOBS=2 MALLOC_ARENA_MAX=2 \
      timeout 5400 cargo build --release --bin gunbc
    rc=$?
    if [ $rc -eq 0 ]; then
      cp /session-home/neat-pike-903/roster-target/release/gunbc target/release/gunbc
      echo "installed head binary: $(sha256sum target/release/gunbc | cut -d' ' -f1)"
    fi
    exit $rc;;
  heal_repair)
    RESET_STAGE0
    CARGO_TARGET_DIR=/session-home/neat-pike-903/roster-target CARGO_BUILD_JOBS=2 MALLOC_ARENA_MAX=2 \
      timeout 10800 ./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair
    exit $?;;
  heal_check)
    RESET_STAGE0
    CARGO_TARGET_DIR=/session-home/neat-pike-903/roster-target CARGO_BUILD_JOBS=2 MALLOC_ARENA_MAX=2 \
      timeout 7200 ./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_check
    exit $?;;
esac
