Runner scripts for still-cat-267 measurement blocks (node adhoc-6cb229d2-2e6, series names_without_imports).
- chain_h1_h4_h3.sh: serial leg runner (ulimit 22G, timeout 3000, VmRSS 10s poll, append-only inode-checked rows).
  Blocks: H1 cat37 file-verb (UNPOLICED per manager ruling msg_bd89b701(B)), H4 once on -ab @591c6260725, b71e-add, H3 @cecb889536ae.
  Entries are TRACKED instrument files in each tree (dag/gunbc/instruments/reference_derived_pool_residency.dag; H1 used the tracked claim file).
- seq3_claimroute_carrier.sh: claim-route test-verb on slice-matched -h1 own-tree binary, then carrier_shape deciding re-run
  (manager rulings msg_fdec2231 + msg_bd89b701). Rows: -h1/tmp_claimroute2_rows.tsv, -ab/tmp_carrier_rerun_rows.tsv.
Acceptance rule for re-runs: ordered [rdpr] key=value lines byte-identical to retained originals (volatile timing excluded), rc equal.
