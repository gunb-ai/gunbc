cd /home/briansrls/.worktrees/gunbc/royal-badger-535
c(){ timeout 50 /home/briansrls/.worktrees/gunbc/eager-wren-249-gen0/target/release/gunbc compile --source-root target/eqprobe/maindag/dag --source-root target/eqprobe/$1 --entry target/eqprobe/$1/zz/use.dag --output-dir target/eqprobe/out8-$1 > target/eqprobe/m-$1.log 2>&1; echo "$1 rc=$?"; }
c qrz & c rown & wait
