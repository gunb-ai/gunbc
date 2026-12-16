#!/usr/bin/env bash
# usage: cut_probe_r7.sh <final_head> <suffix>
set -uo pipefail
HEAD_REV="$1"; SUF="$2"
DEV=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-ncall
BASE=05af3d30657   # red_base: main without any refusal authority for this class
WT=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-probeR7
TGT=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-targetR7
REF=red-control/applying-a-non-callable-data-value-refuses-at-its-own-occurrence-${SUF}
rm -rf "$WT"
cd "$DEV"
git worktree add -q --detach "$WT" "$HEAD_REV" || exit 1
cd "$WT"
git checkout "$BASE" -- src/v1/00_core.dag src/v1/04_infer.dag src/v1/04_lookup.dag src/v1/04_sigs.dag src/v1/stage0/src || exit 1
git -c user.name=sunny-eagle-345 -c user.email=sunny-eagle-345@users.noreply.github.com commit -q -am "lzb2 red probe r7: kernel+mirrors at ${BASE} (no refusal authority), witness kept at ${HEAD_REV:0:9}" || exit 1
export HOME=/session-home GUNBC_HOME=/session-home RUSTC_WRAPPER="" CARGO_TARGET_DIR=$TGT GITHUB_SHA=$(git rev-parse HEAD)
cargo build --release --bin gunbc -q 2>&1 | tail -3
"$TGT/release/gunbc" run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair > notes_probe_r7_heal.log 2>&1
echo "probe heal exit=$?"
git add -A src/v1 && git -c user.name=sunny-eagle-345 -c user.email=sunny-eagle-345@users.noreply.github.com commit -q -m "lzb2 red probe r7: regenerate mirrors with probe binary" 2>/dev/null
md5sum "$TGT/release/gunbc"
git push -f origin "HEAD:$REF" && echo "PUSHED $REF $(git rev-parse HEAD)"
