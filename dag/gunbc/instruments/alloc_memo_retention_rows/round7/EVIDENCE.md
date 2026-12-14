# round 7 — grafted head (post-#17774 base): FLAT perfect; wall re-measured clean in chain14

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
- Wall pair, min-of-2 alternating (chain14 11:51-12:31Z, launch gate
  MemAvailable>=64G AND load1<25): the second pair ran clean -
  HEAD g_lc2_w7b2 wall 287 s vs MAIN r_lc2_w7b2 wall 283 s = **1.014x**.
  First pair (chain14 b1) hit the same host-load episode on both sides
  (head 569 s, main 930 s incl. one 9-minute repeat) - discarded, kept for
  the record; chain13 (b) head 539 s (one 4-minute repeat) / main 272 s
  likewise contaminated. Quiet per-repeat means across all five head legs
  and four main legs: head 16-18 s, main 15-17 s - consistent with the
  clean 287/283 total. The wall gate (~1.1x) is met by the clean pair.

Meaning: the leaf's red/green pair stands at the corrected head: main
retains ~one tree per call (+56.97 MiB/repeat), head retains zero (constant
RSS, all ten repeats), with the memo serving (55,821 hits) and dead entries
purged; cost on the route is 1.014x wall (clean pair).
