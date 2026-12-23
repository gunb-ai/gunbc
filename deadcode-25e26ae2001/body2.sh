#!/bin/bash
set -u
cd /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/wt || exit 9
export CARGO_TARGET_DIR=/home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/target RUSTC_WRAPPER= CTRL_BUILD_BYPASS_SHIMS=1 CARGO_INCREMENTAL=0
export RUSTFLAGS="--force-warn dead_code"
echo "head $(git rev-parse HEAD) porcelain $(git status --porcelain | wc -l)"
cargo check --locked -p v1-compiler --lib --profile test --message-format=json > /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/libtest.json 2> /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/libtest.err; echo "libtest rc=$?"
cargo check --locked -p v1-compiler --all-targets --keep-going --message-format=json > /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/all.json 2> /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/all.err; echo "all rc=$?"
echo "ctrl-build lines $(cat /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/*.err | grep -c 'ctrl-build')"
