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

## Clean-checkout re-runs (rows_g2_clean_checkout.tsv) — the canonical rows

The rows.tsv rows above were executed with the driver and fixtures as untracked files of the
pr2 worktree. The same legs were then RE-EXECUTED on fresh detached checkouts, and those rows
are canonical:

- GREEN arms: checkout of session/still-cat-267-gates @ a507da957f5c60512c0aa1b0a7bf233434ba350e
  (worktree still-cat-267-gates2, tracked_dirty=0), own build, binary file sha256
  d0d87c123b5261db494b06b7ca18785d16280fd578de9477bb6698d6c90b3e0d.
  Legs: prod_rows2_g2 (PROW2 payload, out_prod_rows2_g2.txt — rec_a![rec_b]|BLOCKED, rec_b=[rec_a]|BLOCKED,
  dep_c=[rec_a]|BLOCKED propagated, free_d clean, bc_ll=[std.algebra.FreeMonoid] clean,
  synth_ll=[std.algebra.FreeMonoid] clean, the BrokenT/OkT type rows); roots3_g2 (ROOTS3 over the six
  bc_* modules + std.algebra, std.types, v2.std.optional_layers); g_supp8_g2 (supplied-tree synthetic
  control, internal asserts, rc=0 IS the verdict); g_suppP4_g2 (same leg with payload printed:
  SUPP|GREEN carrier=[std.algebra.FreeMonoid] entries=[] names[]); odiag2_g2 (optional_layers
  ODIAG walked rows=0 trees=0).
- RED twin arms: same checkout PLUS git checkout 12a4371e577^ -- src/v2/compiler/{resolve,name_resolve,source_root_eval}.dag
  (three tracked modifications, tree_dirty=3 as printed), own build, binary file sha256
  aa1899adcefc84e9078c87625faeab265e83449c4561dff705daa6a73c96cc60 (build 17:31:47Z, later than the
  17:17Z revert checkout — the red build postdates the revert).
  Legs: g_supp4_g2 (RED_MEASURED entries=[] names[] — with the carrier removed, the supplied
  synthetic reference binds nothing); red_rows_g2 (the pre-carrier marks-based prod_rows2 driver,
  PROW2 payload kept in out_red_rows_g2.txt).
- Entry files for these legs are the tracked drivers under this directory AT THE GATES COMMIT
  (measure_v2.dag, measure_v2_red_arm.dag); the gates-red legs loaded the red-arm driver. The
  drivers are data, not layout-governed modules; the governed tree was untouched (tracked_dirty
  beside each row).
- Print-verb note: legs whose function only PRINTS answer rc=1 from the run verb; the printed
  marker line in out_<tag>.txt is the evidence for those rows (assert legs keep rc=0 semantics).
  Process CPU (user_ms, from the instrument's own [pre-entry] process_cpu line) is printed beside
  wall on every row per the recognition rule in
  gunbc.recurring_failure_mode.a_bounded_wall_timeout_is_reported_as_input_non_termination_under_host_contention.
