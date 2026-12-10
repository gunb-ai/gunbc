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
