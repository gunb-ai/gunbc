#!/usr/bin/env bash
# usage: cut_probe_r7.sh <final_head> <suffix>
# Probe = sole child of final head; ENTIRE src/v1 (kernel authorities + stage0 projection) at red_base
# 05af3d30657 = main before this item = no refusal authority (self-consistent pre-item generation);
# witness + fixtures + instruments kept at final head so claims still run.
set -uo pipefail
HEAD_REV="$1"; SUF="$2"
DEV=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-ncall
BASE=05af3d30657
WT=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-probeR7
TGT=/home/briansrls/.worktrees/gunbc/sunny-eagle-345-targetR7
REF=red-control/applying-a-non-callable-data-value-refuses-at-its-own-occurrence-${SUF}
rm -rf "$WT"
cd "$DEV"
git worktree add -q --detach "$WT" "$HEAD_REV" || exit 1
cd "$WT"
git checkout "$BASE" -- src/v1 || exit 1
git -c user.name=sunny-eagle-345 -c user.email=sunny-eagle-345@users.noreply.github.com commit -q -am "lzb2 red probe r7: whole src/v1 (authorities + projection) at ${BASE} = pre-item red; witness kept at ${HEAD_REV:0:9}" || exit 1
export HOME=/session-home GUNBC_HOME=/session-home RUSTC_WRAPPER="" CARGO_TARGET_DIR=$TGT GITHUB_SHA=$(git rev-parse HEAD)
cargo build --release --bin gunbc -q 2>&1 | tail -3
md5sum "$TGT/release/gunbc"
git push -f origin "HEAD:$REF" && echo "PUSHED $REF $(git rev-parse HEAD)"
