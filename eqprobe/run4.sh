cd /home/briansrls/.worktrees/gunbc/royal-badger-535
for c in sint safter sref sanch sanchafter sbody; do timeout 20 /home/briansrls/.worktrees/gunbc/eager-wren-249-gen0/target/release/gunbc compile --source-root dag --source-root target/eqprobe/$c --entry target/eqprobe/$c/zz/use.dag --output-dir target/eqprobe/out-$c > target/eqprobe/$c.log 2>&1; echo "$c rc=$?"; done
