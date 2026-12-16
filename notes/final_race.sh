#!/usr/bin/env bash
set -uo pipefail
DEV=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-ncall
Q=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-targetQ
cd "$DEV"
REV=$(git rev-parse HEAD)
export HOME=/session-home GUNBC_HOME=/session-home GITHUB_SHA=$REV RUSTC_WRAPPER="" CARGO_TARGET_DIR=$Q
echo "HEAL begin $(date -u +%H:%M:%SZ) rev=$REV"
"$Q/release/gunbc" run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair > notes/healR2.log 2>&1
echo "HEAL exit=$? $(date -u +%H:%M:%SZ)"
git add -A src/v1 src/v2; git -c user.name=sunny-eagle-345 -c user.email=sunny-eagle-345@users.noreply.github.com commit -q -m "lzb2: heal_repair regeneration at 0d1f6f1 (final local-binding gate)" 2>/dev/null
git log --oneline -1
cargo build --release --bin gunbc -q 2>&1 | tail -3
md5sum $Q/release/gunbc
bash notes/run_claims.sh ignored $Q/release/gunbc "$(git rev-parse HEAD)" RACE 2>&1 | tail -6
echo "RACE_DONE $(date -u +%H:%M:%SZ)"
