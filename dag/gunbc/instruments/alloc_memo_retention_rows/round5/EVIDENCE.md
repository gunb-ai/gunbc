# round 5 — entry cap stood down to 1,000,000; byte budget binds (pre-purge)

Head 28ed052b940 (branch session/royal-ibex-569-memo-fix). Head binary sha256
19c2b5caba859dfccf03d5069eb0460195a9bdd1ad267e5c9729e75d5871e2d1; main RED
binary c3d43485dde38300ad28c025a55773e1da4c9d04081d968b14d35f3caffe4f48, tree
d201926c575. Chain9b, runner ri569-amr-runner9.sh (attempt-2; attempt-1 legs
VOID: env "$envc" glued two vars, stats never printed — discarded rows kept
for the record). Host af9628670455.

Verdicts (EXECUTED):
- Stats leg g_lc2_v6_stats (wall 299 s): entries=60,532 stores=60,532
  bytes=268,435,282 refused_budget=8 hits=44,017 misses=92,673 stale=0
  tree_refusals=32,085; by_qn fold_node (46,514 entries, 264,326,658 B),
  fold_node_content_hash (8,739, 2,796,480), locally_well_formed (5,229,
  1,296,792), content_hash (41, 13,120), well_formed (9, 2,232). The byte
  budget binds (refused_budget=8) with ~85% hit ratio.
- Wall: g_lc2_v6 290 s steady 17–18 s/repeat; main twin r_lc2_v6 wall 1,320 s
  CONTENDED (r0 took ~15 min under other sessions' load; r1–r9 16–17 s) →
  per-repeat ratio ~1.05–1.07x; clean paired wall re-run is round 6.
- g_l13_mo_v6 (head, GUNBC_EVAL_MEMO=0): NOT FLAT — peak_bytes_after_l13_end
  climbs ~14.3 MiB/repeat (r7 1,148,633,088 → r8 1,163,108,352 →
  r9 1,177,829,376, capped near the 256 MiB budget). Dead-witness entries
  lingered until ctx death: capped is not flat (manager msg_a83aa876).
  Main twin r_l13_mo_v6 grows ~53.7 MiB/repeat (r7 1,412,960,256 →
  r9 1,520,431,104).
Meaning: with the cap down the memo serves (44,017 hits vs 4,741 starved) and
wall approaches main, but retention of DEAD entries needs the purge (commit
686ab3655e3): stale refusal removes the entry; periodic sweep every 1,024
inserts. Round 6 re-measures flat + paired wall on the purge build.
