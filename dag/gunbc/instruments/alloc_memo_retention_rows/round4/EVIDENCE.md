# round 4 — two-tier store rule, entry cap 4,096 still in force

Head 2bd9ed143bf (branch session/royal-ibex-569-memo-fix). Head binary sha256
3d399c3003ec34ea57a29156f02032b3ea8cb59b74efb6fa5a59e79c1fb3450c
(/tmp/ri569-green-target/release/gunbc, built after last mirror change);
main RED binary c3d43485dde38300ad28c025a55773e1da4c9d04081d968b14d35f3caffe4f48,
tree d201926c575. Host af9628670455.

Verdicts (EXECUTED):
- g_l13_mo_v5 (head, l13_bare_wf_exit, GUNBC_EVAL_MEMO=0): FLAT —
  peak_bytes_after_l13_end constant 963,964,928 across r0..r9 (exact zero
  per-repeat retention). The main-binary twin of this leg (~53.7 MiB growth
  per repeat, r7 1,412,960,256 -> r9 1,520,431,104 under c3d43485dde3) is in
  the round-5 rows (r_l13_mo_v6).
- g_lc2_v5_stats (head, lc_route_exit, stats on): the count cap STARVED the
  memo — refused_cap 244,027 against hits 4,741 (manager msg_9c32a26a: the
  cap is the bottleneck; main has no entry cap).
- Wall pair chain8 (g_lc2_v5b 391 s vs r_lc2_v5b 331 s): 1.18x — over the
  ~1.1 band, attributable to cap-starved recomputes.
Meaning: two-tier flat is real but the 4,096 cap throttles it; round 5 stands
the cap down to insurance.
