#!/bin/bash
BIN_H=/home/briansrls/.worktrees/gunbc/jolly-cat-313/ctarget/release/gunbc
WT=/home/briansrls/.worktrees/gunbc/jolly-cat-313
SHA_H=4cc57034727acd385fdd0350c058c01f8e4b89eb
cd $WT
python3 - <<'PY' > /tmp/mutate5_apply.txt 2>&1
p='/home/briansrls/.worktrees/gunbc/jolly-cat-313/src/v2/extdeps/languages/dag.dag'
s=open(p).read()
old='      ^dag_binding_pick_lit_two\n    ]'
assert old in s, 'anchor missing'
s=s.replace(old,'      ^dag_binding_pick_lit_two,\n      ^dag_pick_lit_one\n    ]',1)
open(p,'w').write(s)
print('MUTATION_APPLIED')
PY
grep -c "dag_pick_lit_one" <(grep -A8 "dag_language_model_minted_atom_map" $WT/src/v2/extdeps/languages/dag.dag | head -10) >> /tmp/mutate5_apply.txt
GITHUB_SHA=$SHA_H GUNBC_ROOT=$WT $BIN_H test //v2/test/claim/native_census/ambient_deletion_pair_refused_picklit:all > /tmp/picklit_mutate.log 2>&1; echo "EXIT=$?" >> /tmp/picklit_mutate.log
git -C $WT checkout -- src/v2/extdeps/languages/dag.dag
echo DONE > /tmp/queue5.done
