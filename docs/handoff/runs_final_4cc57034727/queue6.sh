#!/bin/bash
BIN_H=/home/briansrls/.worktrees/gunbc/jolly-cat-313/ctarget/release/gunbc
WT=/home/briansrls/.worktrees/gunbc/jolly-cat-313
SHA_H=4cc57034727acd385fdd0350c058c01f8e4b89eb
cd $WT
# head-mutation: a carried head to an unknown name -> carrier must go RED
python3 - <<'PY' > /tmp/mutate6_apply.txt 2>&1
p='/home/briansrls/.worktrees/gunbc/jolly-cat-313/src/v2/test/claim/native_census/ambient_deletion_pair.dag'
s=open(p).read()
old='  fold([1, 2, 3], init: 0, f: fn(acc, x) { acc + x })'
assert old in s, 'anchor missing'
s=s.replace(old,'  frobnicate([1, 2, 3], init: 0, f: fn(acc, x) { acc + x })',1)
open(p,'w').write(s)
print('HEAD_MUTATION_APPLIED')
PY
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair:all > /tmp/carrier_head_mutate.log 2>&1; echo "EXIT=$?" >> /tmp/carrier_head_mutate.log
git -C $WT checkout -- src/v2/test/claim/native_census/ambient_deletion_pair.dag
echo DONE > /tmp/queue6.done
