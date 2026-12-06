#!/bin/bash
BIN_B=/home/briansrls/.worktrees/gunbc/base-n7-target/release/gunbc
B=/home/briansrls/.worktrees/gunbc/base-n7
BIN_H=/home/briansrls/.worktrees/gunbc/jolly-cat-313/ctarget/release/gunbc
WT=/home/briansrls/.worktrees/gunbc/jolly-cat-313
SHA_B=d53756e33f7
SHA_H=407edc0624a
echo "BUILD_BASE_START $(date +%T)"
cd $B && CARGO_TARGET_DIR=/home/briansrls/.worktrees/gunbc/base-n7-target cargo build --release --bin gunbc -j4 > /tmp/base_build7.log 2>&1; echo "BUILD_BASE_EXIT=$? $(date +%T)"
cd $WT && CARGO_TARGET_DIR=$WT/ctarget cargo build --release --bin gunbc -j4 > /tmp/head_build7.log 2>&1; echo "BUILD_HEAD_EXIT=$? $(date +%T)"
sha256sum $BIN_B $BIN_H
cd $B
GITHUB_SHA=$SHA_B GUNBC_ROOT=$B $BIN_B test //v2/test/claim/parse/expression_bodied_fn_decl_parse:all > /tmp/n7_base7.log 2>&1; echo "N7_BASE_EXIT=$? $(date +%T)" >> /tmp/n7_base7.log
cd $WT
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/parse/expression_bodied_fn_decl_parse:all > /tmp/n7_head7.log 2>&1; echo "N7_HEAD_EXIT=$? $(date +%T)" >> /tmp/n7_head7.log
echo DONE > /tmp/pairq7.done
