#!/usr/bin/env bash
set -uo pipefail
DEV=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-ncall
Q=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-targetQ
cd "$DEV"
export HOME=/session-home GUNBC_HOME=/session-home RUSTC_WRAPPER="" CARGO_TARGET_DIR=$Q
echo "BUILD1 begin $(date -u +%H:%M:%SZ)"
cargo build --release --bin gunbc -q 2>&1 | tail -5
echo "BUILD1 exit=$? $(date -u +%H:%M:%SZ)"
REV=$(git rev-parse HEAD)
export GITHUB_SHA=$REV
echo "HEAL begin $(date -u +%H:%M:%SZ) rev=$REV"
"$Q/release/gunbc" run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair > notes/healW.log 2>&1
echo "HEAL exit=$? $(date -u +%H:%M:%SZ)"
git add -A src/v1 src/v2 dag
git -c user.name=sunny-eagle-345 -c user.email=sunny-eagle-345@users.noreply.github.com commit -q -m "lzb2: heal_repair regeneration at merged head (SelectedCalleeKind + merge main f7261eb13b8)" 2>/dev/null
git log --oneline -1
echo "BUILD2 begin $(date -u +%H:%M:%SZ)"
cargo build --release --bin gunbc -q 2>&1 | tail -3
md5sum $Q/release/gunbc
HEAD_REV=$(git rev-parse HEAD)
cd /session-home/pwP && git reset -q --hard "$HEAD_REV"; git clean -q -fd
cd "$DEV"
bash notes/run_claims.sh ignored $Q/release/gunbc "$HEAD_REV" WINDOW 2>&1 | tail -6
echo "WINDOW_DONE $(date -u +%H:%M:%SZ)"
