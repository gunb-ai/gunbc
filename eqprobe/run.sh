cd /home/briansrls/.worktrees/gunbc/royal-badger-535
sha256sum /home/briansrls/.worktrees/gunbc/eager-wren-249-gen0/target/release/gunbc
for c in qstrbody qstrbare qnesbody qnesbare qtwo qkern qfun; do
  timeout 60 /home/briansrls/.worktrees/gunbc/eager-wren-249-gen0/target/release/gunbc compile --source-root dag --source-root target/eqprobe/$c --entry target/eqprobe/$c/$c/use.dag --output-dir target/eqprobe/out-$c > target/eqprobe/$c.log 2>&1; echo "$c rc=$?"
done
