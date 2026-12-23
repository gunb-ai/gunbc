#!/bin/bash
set -u
cd /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/wt || exit 9
export CARGO_TARGET_DIR=/home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/target RUSTC_WRAPPER= CTRL_BUILD_BYPASS_SHIMS=1 CARGO_INCREMENTAL=0
export RUSTFLAGS="--force-warn dead_code"
echo "head $(git rev-parse HEAD) porcelain $(git status --porcelain | wc -l)"
cargo metadata --no-deps --format-version 1 | grep -oE '"target_directory":"[^"]*"'
cargo check --locked -p v1-compiler --lib --bins --message-format=json > /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/prod.json 2> /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/prod.err; echo "prod rc=$?"
cargo check --locked -p v1-compiler --all-targets --message-format=json > /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/test.json 2> /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/test.err; r=$?; echo "test rc=$r"
echo "ctrl-build lines $(cat /home/briansrls/.worktrees/gunbc/royal-badger-535/target/deadcode/*.err | grep -c 'ctrl-build')"
exit $r
