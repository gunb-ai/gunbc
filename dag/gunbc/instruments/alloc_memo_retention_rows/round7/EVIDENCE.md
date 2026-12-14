# round 7 — grafted head (post-#17774 base): FLAT perfect; wall re-measured in chain13

PR head session/royal-ibex-569-memo-v2 @ 202536b44cf (parent = main
cc9d9a901e8; src/v1/stage0/src/v1_interpreter.rs blob d38f047dd579 = main's
current file with the memo hunks grafted, git apply -3 clean). Head binary
sha256 d7bda45a95eb2d71427028abced4ddf5831ab79cef054482cfad006fdeda6b39
(/tmp/ri569-head2-target/release/gunbc, built after the graft, mirrors
unchanged); current-main RED twin sha256
250adb3662de408d1fbe295b05a6096f393185abe5fe4673a8b91c40acfd4828
(/tmp/ri569-main2-target/release/gunbc, built from cc9d9a901e8 in
royal-ibex-569-main2). Instrument run from the PR head tree
(royal-ibex-569-memopr2; instrument copied untracked, branch code-only).
Runner ri569-amr-runner12.sh. Host af9628670455. 9/9 allocation_keyed_memo
unit cells passed at this head (head build, test result ok).

Verdicts (EXECUTED, chain12 09:48-11:33Z; launches gated on MemAvailable>=64G):
- FLAT pair (l13_bare_wf_exit, GUNBC_EVAL_MEMO=0), the PR row:
  HEAD peak_bytes_after_l13_end = 1,019,940,864 for EVERY repeat r0..r9
  (bit-identical: zero retention across ten fresh parses + well_formed
  calls). MAIN twin 1,006,936,064 -> 1,519,796,224 = +56.97 MiB PER REPEAT
  (accepted RED twin; ~one tree retained per admitted call via the old
  keepalive). This is stronger than round6's flat (exact zero from r4):
  the grafted binary never grows at all on this leg.
- Counters (g_lc2_w7_stats, wall 294 s, clean window 10:03-10:08Z):
  byte-for-byte the round-6 pre-graft memo picture - fold_node
  entries=7,206 stores=74,484 bytes=34,789,434 hits=55,821
  misses=116,404 stale=0 refused_budget=0 — the graft changed no memo
  behaviour (same live set, same serves).
- Wall pair: BOTH legs hit a host-load episode (head r3=6m r4=10m r6=6m
  r7=2m; main r6=5m) -> chain12 wall NOT usable as the pair. Quiet-repeat
  means head {17,17,18,18}s vs main {15..16}x8 ~ 1.11x, at the gate edge.
  A clean paired re-measure with a load1<25 gate runs as chain13
  (g_lc2_w7b / r_lc2_w7b, rows added beside this file when printed).

Meaning: the leaf's red/green pair stands at the corrected head: main
retains ~one tree per call (+56.97 MiB/repeat), head retains zero (constant
RSS, all ten repeats), with the memo serving (55,821 hits) and dead entries
purged; cost is the chain13 wall row.
