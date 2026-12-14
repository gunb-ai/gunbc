# round 6 — purge build: FLAT and wall gate met (chain10 + chain11)

Head 686ab3655e3 (branch session/royal-ibex-569-memo-fix, purge commit on top
of cap stand-down 28ed052b940). Head binary sha256
c362f04b9b8d6d84993dc8bfeeb5cf5fb195dd374a6c51152e3fda21a80aa35c
(/tmp/ri569-green-target/release/gunbc, built after last source change);
main RED binary c3d43485dde38300ad28c025a55773e1da4c9d04081d968b14d35f3caffe4f48,
tree d201926c575. Host af9628670455. Runners ri569-amr-runner10.sh (5 legs),
ri569-amr-runner11.sh (stats overlay leg). Rows print head, binary sha,
MemAvailable and oom counter beside each verdict.

Verdicts (EXECUTED):
- FLAT pair (l13_bare_wf_exit, GUNBC_EVAL_MEMO=0), clean window 07:10-07:24Z:
  HEAD peak_bytes_after_l13_end r0..r9 = 976,257,024 / 976,789,504 /
  976,789,504 / 976,904,192 / 977,321,984 x6 — +1.02 MiB over TEN fresh
  parses, exactly zero across r4..r9. MAIN twin r_l13_mo_v6 = 1,009,008,640
  -> 1,521,762,304 = +56.9 MiB PER REPEAT (RED, ~one tree retained per
  well_formed call through the deleted keepalive). Accepted twin.
- WALL pair (lc_route_exit, GUNBC_EVAL_MEMO=1), same window: head 277 s vs
  main 269 s = 1.03x — within the manager's ~1.1x gate (was 1.18x under the
  starved cap; main twin clean this chain, r0 no longer contended).
- Counters (stats legs, same binaries): fold_node final entries=7,206
  stores=74,484 bytes=34,789,434 hits=55,821 misses=116,404
  tree_refusals=41,920 refused_budget=0 refused_cap=0 (pre-purge it carried
  60,532 entries / 268 MB of dead weight and 44,017 hits; purging dead
  entries RAISED hits ~27% and cut bytes ~7.7x). Sweep lines:
  sweep purged=19,446/4,935/1,280 entries per sweep, purged_total=189,210
  (l13 leg) and 67,278 (route leg); live map stays at 180-3,520 entries —
  dead entries never accumulate.
- Stats-overlay l13 leg (wall 1,438 s under host contention, not a wall
  row): peaks constant 1,025,204,224 r5..r8, total +8.4 MiB/10 rounds incl.
  one-time stats/arena step at r5; retention does not scale with calls.
- Unit cells: 9 passed 0 failed (allocation_keyed_memo filter, --test-threads=1).

Meaning: leaf rule met — "retains about one tree per call today (main, +57
MiB/repeat) and stays flat after (head, +0/repeat)" — and the memo now serves
(55,821 hits) at 1.03x wall. Weak-template branch not needed.
