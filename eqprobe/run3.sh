cd /home/briansrls/.worktrees/gunbc/royal-badger-535
/home/briansrls/.worktrees/gunbc/eager-wren-249-gen0/target/release/gunbc --version | head -1
r(){ timeout 30 /home/briansrls/.worktrees/gunbc/eager-wren-249-gen0/target/release/gunbc compile --source-root dag --source-root target/eqprobe/$1 --entry target/eqprobe/$1/$2 --output-dir target/eqprobe/out-$1 > target/eqprobe/$1.log 2>&1; echo "$1 rc=$?"; }
r rown zz/use.dag; r rven zz/use.dag; r rcop zz/use.dag; r rtwolate q/use.dag; r rint zz/use.dag
