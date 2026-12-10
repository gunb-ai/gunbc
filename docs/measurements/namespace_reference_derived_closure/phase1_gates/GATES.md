# phase1 gates (node adhoc-6cb229d2-2e6, series gunbc.plans.names_without_imports)

Binaries (own-tree builds, host e4cade53fc21):
- AFTER (patched): /tmp/sc267-target/phase1/release/gunbc sha256 93c0cd850c9418d5ac03830dc0d334566ab9a10513d9c2d5028d0adcd0607682 (tree sc267-phase1-bindings)
- RED (production hunks reverted): /tmp/sc267-target/red/release/gunbc (tree still-cat-267-red @ af726c47fcb + scratch sync, production at 3e3bc2139de~1; RED_BUILD_RC=0)

Executed legs (gunbc run verb, ulimit -v 23068672, 420s cap; per-row binary sha + head + dirty + entry sha + host in rows.tsv):

| gate | leg | verdict |
|---|---|---|
| RED twin 7 (claim3 population) | after_probe_claim / red_probe_claim | rows=13 refused=8 refused_nonempty=19 mismatches=7; ALL mismatches FOLD[std.algebra.FreeMonoid...] DERIVED-missing; byte-identical across arms; bc_ll NOT a mismatch |
| RED twin 10 (bc3 population, matches accepted 16/10 row) | after_probe_bc3 / red_probe_bc3 | rows=16 refused=4 refused_nonempty=12 mismatches=10; byte-identical across arms and to the historical row text |
| BROKENT (f() -> BrokenT stays blocked) | after_bctype / red_bctype | OBS strings byte-identical (1304 B each): bc_type.f refused resolve_reason_unbound_symbol@node (signature type reference to the refused BrokenT declaration); g available; BrokenT refused |
| bc_ll identical | in bctype OBS | identical across arms: refused resolve_reason_generated_reference_declaration_absent@node (this ctx carries no std.algebra declaration - population deliberately excludes dag/std after the filed types.dag seeded-parse hang, PR #17736) |
| census + duplicates at row grain, before/after | after3_cdup / red_cdup | CDUP|bc_case:18\|0\|fm:0;bc_case2:32\|0\|fm:0;bc_stub:4\|0\|fm:0;bc_type:10\|0\|fm:0 - identical across arms (patch changes no occurrence-log observation) |
| blocked-row identity join unchanged | bctype OBS diff empty | no row added/removed/renamed by the patch |

Findings (reported, not fixed here, per manager msg_682ad8a7):
- The probe population prints a phase1 row per module for the depth-7 graft scaffolding:
  test.tmp_bc_case.bc_stub.grammar_production_captured_node_projection / grammar_production_identity_node_projection
  appear as declaration rows (module_outcomes OBS +/- lines). Whether the graft projection node should be a
  phase1 row at all is a separate question; not fixed in this PR.
- The 7 mismatches are the scaffold artifact edge (manager msg_7c823d98 receipt): the marks-fold reads the graft
  forest head (std.algebra.FreeMonoid) on declarations with no list literal; the bindings log does not, and must not.

Artifacts: rows.tsv (13-col provenance), per-leg .out files. Duplicate after2_* re-runs (runner accident) live in
/tmp/sc267-target/ and corroborate repeatability; not committed.

## Production-discriminator pair (manager msg_6fa5998c item 2) — the RED and the green, on PRODUCTION rows

Leg prod_rows calls PRODUCTION v2.compiler.name_resolve::closure_phase1_walk_module(acc,nt,module_qn) directly
over the located Roots of an explicit-path population (4 fixtures dag/test/claim/tmp_bc_case/*.{dag} +
dag/std/algebra.dag, pool_roots ["dag"]), printing each DeclPhase1Row's callees (pathfact recipe; std.algebra is
pool-only, the walk is filtered to test.claim.tmp_bc_case modules; see the ruled-out note below). Driver:
tmp_runners/barecall/measure_v2.dag (scratch), test fn prod_rows. Cap 900s, ulimit -v 23068672.
Rows after5_prod_rows (AFTER) / red5_prod_rows (RED); first firing red_prod_rows was discarded (it parsed an
entry file mid-edit — parse-failed; recorded honestly, superseded; both kept arms share the same entry sha256).

| row | RED arm | PATCHED arm |
|---|---|---|
| bc_case.bc_z | [std.algebra.FreeMonoid] | [] |
| bc_case.bc_x | [std.algebra.FreeMonoid; ...bc_y] | [...bc_y] |
| bc_case2.bc_ll (real list literal) | [FreeMonoid; FreeMonoid] | [std.algebra.FreeMonoid] (real carrier kept) |
| bc_stub.stub_ok | [std.algebra.FreeMonoid] | [] |
| bc_type.f | [BrokenT; BrokenT; FreeMonoid] | [BrokenT; BrokenT] (signature type refs kept) |
| bc_type.g | [OkT; OkT; FreeMonoid] | [OkT; OkT] |
| refused bc_case.bc_y! | [std.algebra.FreeMonoid] | [] |
| refused bc_case.bc_xq! | [std.algebra.FreeMonoid] | [] |
| refused bc_case2.bc_xq!/bc_xq2!/bc_y2! | [FreeMonoid] each | [] |

The pair is the discriminator: production phase1 rows lose exactly the scaffold FreeMonoid edges under the patch
and keep exactly the real bindings; bc_ll keeps FreeMonoid on both arms (manager expectation). The refused arm's
partial bindings are kept where real: bc_case2.grammar_production_captured_node_projection! RED =
[FreeMonoid x8] (scaffold), PATCHED = [bc_z2; bc_y2; std.algebra.FreeMonoid] — bindings logged before the first
refusal, including the real list-literal carrier.

Diagnosis legs (honesty, both arms): diag_ctxA_ctx_only / diag_ctxR_ctx_only (240s caps) were killed by the cap;
the same construction completes at 420-480s walls (after4/after5/red5 rows) — this population is SLOW near the
cap, not non-terminating: earlier rc=124@420s firings were cap artifacts, resolved by raising the cap to 900s.
algA_alg_only: the SINGLE file dag/std/algebra.dag alone through the located fold RETURNS (ALG witness reached;
user_ms 78s) — algebra is slow, not a second hang; the #17736 single-named-file claim (dag/std/types.dag) stands
and was NOT widened.

Import gate (operator rule, manager msg_6fa5998c item 1): shared-scan over the PR diff vs origin/main at
9b085b7e2ac prints FILES_WITH_NET_ADDED_IMPORT_NAMES_TOTAL=0 (name_resolve.dag adds no import names; the
resolve binding variants are written as full paths v2.compiler.resolve.<Variant> at every use site and in the fn
signatures). Seed-route check EXECUTED: release build of the qualified head (binary sha256
3a0453d210dc16b9ffb43c4331a99990cfb3246985fc7ca506aef3b8eb021ce6) compiled src/v2/compiler/name_resolve.dag as
entry over dag + src/v2: 0 blocking errors, 136 files emitted, rc=0 (248s) — qualified use sites do not refuse
on the seed route.

Ruled out (why not closure_declarations_demand): its declarations field is a SymbolIndex, not List<DeclPhase1Row>;
the public fold is driven directly instead. Phase1-WALKING dag/std/algebra.dag (unfiltered) does not return within
420s — hence the filter; algebra enters the pool via located roots only.
