# Carrier-round measurement kit (this PR)

The bc_* control fixtures and the measurement drivers/runner are NOT layout-governed
modules in this PR (the layout check rightly refused `test.claim.tmp_bc_case`). They live
tracked on branch `session/still-cat-267-gates` at commit a507da957f5c60512c0aa1b0a7bf233434ba350e
(dag/test/claim/tmp_bc_case/{bc_case,bc_case2,bc_stub,bc_type,bc_synth,bc_scc}.dag;
drivers docs/measurements/namespace_reference_derived_closure/carrier/measure_v2.dag and
measure_v2_red_arm.dag; runner carrier_leg.sh). Every row in rows.tsv was executed as a
clean checkout of that tree (its printed tree_head is the checkout's HEAD; the rows at
9b085b7e2ac predate the relocation and ran with the same bytes as untracked files of the
pr2 worktree — recorded tree_dirty values beside each row say how many).

Cited payload quotations are the kept out_<tag>.txt files (quoted completions, not raw
dumps). The three occurrence-name dump tags (pdep_o, prod_deps, red_deps) keep their
payload line in rows.tsv's out_tail column only; the full raw dumps were deleted here as
raw dumps and are readable on the gates branch.

Binary identity beside each row is the file sha256 of an own build of the printed tree;
GREEN 3205acb1994896d6fbc6eb7315575e03b3756dbcb6f3876c1cf07ec9012bad95, RED twin
4b53b00ec954c2e8 (pre-carrier revert of the same files, tree 9b085b7e2ac + driver/fixture
overlay).
