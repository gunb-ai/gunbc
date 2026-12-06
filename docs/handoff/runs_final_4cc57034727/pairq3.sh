#!/bin/bash
BIN_B=/home/briansrls/.worktrees/gunbc/base-n7-target/release/gunbc
B=/home/briansrls/.worktrees/gunbc/base-n7
BIN_H=/home/briansrls/.worktrees/gunbc/jolly-cat-313/ctarget/release/gunbc
WT=/home/briansrls/.worktrees/gunbc/jolly-cat-313
SHA_B=87094343f51
SHA_H=5e24c450f47de886aa00c2b52ef16687282c4732
cd $B
GITHUB_SHA=$SHA_B GUNBC_ROOT=$B $BIN_B test //v2/test/claim/native_census/ambient_deletion_pair:all > /tmp/carrier_base6.log 2>&1; echo "EXIT=$?" >> /tmp/carrier_base6.log
GITHUB_SHA=$SHA_B GUNBC_ROOT=$B $BIN_B test //v2/test/claim/native_census/ambient_deletion_pair_kernel_type:all > /tmp/kerneltype_base.log 2>&1; echo "EXIT=$?" >> /tmp/kerneltype_base.log
cd $WT
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/parse/expression_bodied_fn_decl_parse:all > /tmp/n7_head6.log 2>&1; echo "EXIT=$?" >> /tmp/n7_head6.log
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair:all > /tmp/carrier_head6.log 2>&1; echo "EXIT=$?" >> /tmp/carrier_head6.log
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair_kernel_type:all > /tmp/kerneltype_head.log 2>&1; echo "EXIT=$?" >> /tmp/kerneltype_head.log
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair_refused_eighth:all > /tmp/refused8_head6.log 2>&1; echo "EXIT=$?" >> /tmp/refused8_head6.log
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair_refused:all > /tmp/refused_head6.log 2>&1; echo "EXIT=$?" >> /tmp/refused_head6.log
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair_refused_picklit:all > /tmp/picklit_head6.log 2>&1; echo "EXIT=$?" >> /tmp/picklit_head6.log
# MUTATION (fix-1 control, executed): re-add the raw pick-literal spelling to the mint map.
python3 - <<'PY'
p='/home/briansrls/.worktrees/gunbc/jolly-cat-313/src/v2/extdeps/languages/dag.dag'
s=open(p).read()
old='      ^dag_binding_pick_lit_two\n    ]'
assert old in s, 'anchor missing'
s=s.replace(old,'      ^dag_binding_pick_lit_two,\n      ^dag_pick_lit_one\n    ]',1)
open(p,'w').write(s)
print('MUTATION_APPLIED')
PY
echo "MUTATE=$?" >> /tmp/carrier_mutate.log
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair:all > /tmp/carrier_mutate.log 2>&1; echo "EXIT=$?" >> /tmp/carrier_mutate.log
git -C $WT checkout -- src/v2/extdeps/languages/dag.dag
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair:all > /tmp/carrier_restore.log 2>&1; echo "EXIT=$?" >> /tmp/carrier_restore.log
echo DONE > /tmp/pairq3.done
