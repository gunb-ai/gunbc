
## Checkpoint 10 (merry-bat-646, post-review fixes)
- be876f0a849: THREE real fixes since 9d789604d02:
  1. nullary_callee_identity consults carried body_locals FIRST (call_target_for_direct_call's
     declared-owner branch resolves the corpus symbol index before locals -- a let-bound shadow of
     the callee spelling was still admitted; this was the ROOT CAUSE of the shadowed-spelling witness
     UNOBSERVED: 581:56 TypeParameterInValuePosition, fired by MY refusal classifying the shadowed
     site Absent-type-argument -> NullarySiteTypeParameter).
  2. nullary_call_sites: let VALUE read under OUTER scope, BODY under binder (non-recursive let).
  3. competing fixtures: BetaSum=BetaIdle|BetaBusy -- corpus VariantCollision enforces GLOBAL arm-name
     uniqueness, so competing spellings cannot coexist compiled; witness header records that and pins
     per-sum arm lists through the caller's view (wildcard -> competing_identity_mismatch).
- Census probe: dag/test/claim/nullary_probe_census_witness.dag (data claim CompileFixtureRow,
  CensusExpected rows=[nullary_call_refusal_error, test.dag, 1] over inline fixture requesting
  NullaryReflectionRequestedA with discriminant NullaryReflectionContextB). Runner fold =
  emit_host::compile_dag_diagnostic_census prints observed histogram on DidNotHold -> tells whether
  the refusal reaches census population at all.
- OPEN after heal12+build+batch4 (/tmp/nb4_progress, /tmp/nb4_summary):
  * rejects_a DID-NOT-HOLD (Fail): RefusalExpected set-equality likely sees an extra or wrong row --
    probe census will name it; adjust expectation or fix duplicate diagnostic.
  * fleet 10 singles (notes/fleet_singles2.sh) still 9/10 + symbol_comparison unobserved.
  * clippy diff at final head; probe rebase; PR body facts; CI watch.
- Phase script: /tmp/phase_next.sh (heal12 -> build -> batch4 incl probe+competing+join+surface).

## Checkpoint 11 (merry-bat-646) — batch4b at be876f0a849 + heal12 + build15 (ef2fbd9ed14)
- HELD: qualified, compmatch, commismatch, competing_all 2/2, join 11/11, surface 19/1(known).
- STILL BAD: shadowed UNOBSERVED (581:56 TypeParameterInValuePosition(coproduct_nullary_inhabitants)
  from PRE-EXISTING name_is_enclosing_declared_type_parameter check — NOT my pass; my body_locals
  fix did not stop it; bisect probes added: probe_shadow_alone / probe_shadow_imported in
  nullary_probe_census_witness). Root-cause candidate: fn_type_param_names heuristic
  (param name == authored name of its type expr) + something in the shadow shape declaring the
  callee name as a type param — bisect will say.
- rejects_a/payload/connective/typeparam DID-NOT-HOLD: they go through probe_rows=census_rows_for=
  compile_dag_diagnostic_census — SAME fold as the runner census arm. Class/subject constants read:
  class "TypeMismatch" (payload/rejects/not-coproduct), subject = the `got` text
  "coproduct_nullary_inhabitants: <cause>"; typeparam class TypeParameterInValuePosition subject
  "coproduct_nullary_inhabitants". Probe runner-census row expectation now matches that shape —
  its verdict tells whether the fold carries the refusal at all (nb5: probe + shadow bisect + typeparam).
- NB the old 'nullary_call_refusal_error' class never exists — my pass emits TypeMismatch /
  TypeParameterInValuePosition (handoff wording stale on that name).

## Checkpoint 10 (merry-bat-646) — shadow-capture ROOT CAUSE FOUND AND FIXED
Experiment matrix (all via gunbc compile --source-root target/<m> --entry target/<m>/min.dag, binary at head):
- sm1 let-shadow exact spelling + import  -> 2x TypeParameterInValuePosition at the call (MISFIRE)
- sm2 neutral binder + import             -> clean (no type-param error; only an effect-summary hard on
         outcome_accepted inside the closure body, a PRE-EXISTING main defect family, not mine)
- sm5 neutral binder + import             -> clean
- sm6 let-shadow exact spelling, NO import-> clean  => my import-gated row was emitting the misfire
- param-form shadow (fn param bound to a fn value, exact spelling) -> HELD as witness
ROOT CAUSE: parsed `let x = v` is children:[v], body:none — following statements are SIBLING children
of the enclosing ExprBlock, and real inference threads the binder via scope_after_stmt_node in
infer_block_stmts. My nullary_call_sites descended all block children with ONE scope -> the let binder
never reached the sibling call -> map_get(body_locals, spelling) missed -> call_target resolved the
IMPORT (symbol index before locals) -> admitted -> site reading found no readable T -> mislabeled
NullarySiteTypeParameter{subject: callee name} -> refusal.
FIX (commit d5c542d0e69): (a) ExprBlock threaded via nullary_block_sites (mirrors infer_block_stmts:
value-only let statement extends scope for FOLLOWING siblings); (b) new NullarySiteUnreadable variant
for "arguments not the declared named arguments" — refused, located, honest reason, never reaches the
residual seam; generic-T refusal still via NullarySiteTypeParameter{subject: t_name} (second arm).
WITNESS FILE dag/test/claim/nullary_probe_census_witness.dag rewritten: probe_shadow_param_not_captured
(HELD), probe_shadow_let_not_captured (was the misfire's red probe; expect HELD at new head),
probe_real_call_forces_synthesis (HELD). The old census row was written against fields
ExpectedCensusRow never had ({arm, expected}) — deleted; do not resurrect that shape:
ExpectedCensusRow = {diagnostic_class: NonEmptyStr, subject_name: String, count: Int}.
STILL TO DO at new head: full witness batch (realization_all, competing pair, join_all, surface_all,
3 node-named witnesses, fleet 10), heal, probe rebase, clippy, PR body, acceptance.

## Checkpoint 16 (merry-bat-646) — FINAL EVIDENCE COMPLETE, PR BODY PUBLISHED
- Final head b28b1589d16. Matrix re-run AT HEAD: realization 16/16 HELD (target/realization_head), join 11/11, competing 2/2, probe_census 2/2, surface 19/20 (main-identical failure) (target/fast_head).
- RED/green pair EXECUTED: probe 2e3891ebb77 on NEW ref red-control/...-r2, ONE commit off b28b1589d16 (python probe notes/probe_prep_r2.py; drops NullarySiteMismatch arm = agreement+payload refusals, dag+stage0). Probe verdicts: rejects/payload/fail_closed all DID-NOT-HOLD eval_steps=5004; accepts_computed_matching_request HELD (discriminator). Head verdicts in PR body/evidence comment. ls-remote: base ref 6e99ce685a1 UNMOVED, -r2 = 2e3891ebb77.
- NOTE: earlier chain used two hallucinated witness names (witness_nullary_row_realizes_requested_a, ..._helper_honors_type_name) -> OperandSelectedNothing UNOBSERVED, exit 2. Real 16 names = grep -oE "witness_[a-z0-9_]+" target/realization_head | sort -u. Never cite names not in that list.
- PR body = /home/briansrls/.worktrees/gunbc/merry-bat-646/notes/pr_body_full.md (published via gh pr edit; all SHAs final; reviewer-decision flags x2 intact; fleet 9/10+1 unobserved). Evidence comment: PR #issuecomment-7566427540.
- REMAINING: watch CI (heal-generated-artifacts, v2-bootstrap pending at b28b1589d16); then dashboard-ops work-item request-acceptance --pr https://github.com/gunb-ai/gunbc/pull/17640 + parent report (PRs #17567+#17640, before/after by claim identity, red/green pair, clippy, run-time change, caller-parity grep).

## Checkpoint 17 (merry-bat-646) — HANDED BACK
- CI at final head b28b1589d16: heal-generated-artifacts PASS (run 48409386608), v2-bootstrap PASS (run 48409386701).
- request-acceptance filed: escalation msg_dd21e3e4-877e-4420-97e2-06bc65702538 (evidence links executed comment 7566427540; 420-char cap — receipt pointer). Full report msg_e4eebf62 (READ).
- Session idle awaiting manager decision / side-chat ruling on the two REVIEWER DECISIONS. Do not re-run anything unless asked; probes: base 6e99ce685a1 + -r2 2e3891ebb77 (both on origin, neither to be moved).

## Checkpoint 18 (merry-bat-646) — CORRECTIVE ROUND (side-chat REQUEST_CHANGES at b28b1589d16, operator REJECT msg_d8276b96)
FIVE OWED FIXES (manager ruled; do not reopen):
1 ADVISORIES: oracle must CONSERVE +1 type_name/+1 expected/+1 module_file/+16 list-element via census_histogram_keys_all_offset, exact once-per-arm, None out of exempt set. DONE in dag/test/claim/nullary_row_realization_witness.dag (sanctioned_route_advisories() = 16 Rust* arm rows green_count 1 + 4 realization keys; refuses_at_exactly = two census_histogram_keys_all_offset directions target +/-1 + sanctioned_counts_exact + arm_spellings_all_present==1; all population filters deleted).
2 IDENTITY: resolved DeclarationRef conserved param-type->signature->arm refs. DONE in src/v1/04_infer.dag: nullary_param_type_ref (reads te.declaration then type_reference_declaration_ref; type-parameter ONLY via declaration_ref_is_type_parameter), nullary_type_declaration_node(t_ref,...) identity-checks candidates, NO unqualified fallback (leaf admitted only if identity==t_ref or module_path==caller module, else NullaryDeclIdentityNotConserved located refusal), nullary_concretize substitutes t_node (no leaf re-lookup), nullary_arm_node stamps ExprVar binding_kind=VariantValueBinding{parent_identity:VariantParentDeclaration{t_ref}}. Controls: competing_witness compares EXACT ordered tag sequence; competing_trap.dag binds arm spelling Idle to a value in caller module (prepares; would refuse if arms were unbound ExprVars).
3 RUNG DROP: dag/gunbc/rung_drop/nullary_generic_forwarding_unrealized.dag (previous=OutsideTheLadder, temporary=OutsideTheLadder, DeletedWithoutReplacement, restoration=declared generic bound; executed refusal = NullarySiteUnreadable/TypeMismatch; NullarySiteTypeParameter/TypeParameterInValuePosition UNEXERCISED — never credit).
4 CALL WALK: each child visited exactly once (value expr under pre-let scope; rest under extended). DONE.
5 PROBE: ancestry of 2e3891ebb77 corrected in PR prose (sibling merge, files differ only 04_infer.dag+mirror, kept). NEW probe -r3 via notes/probe_prep_r3.py (anchors verified on merged tree: dag 23185/23186, rs 42324-42328; removes NullarySiteMismatch refusal -> dag arm body [], mirror arm body Rc::new(vec![])).
STATE: branch merge-nullary-pr2 in merry-bat-646-merge worktree; corrective commit then MERGE origin/main 518c15cd4cb = de0db39e897 (9 commits: v2 infer naming d3641c9f9c9, kind index 320cd932b36 — census-sensitive, re-run everything post-merge). Binary rebuilt+INSTALLED at worktree target/release/gunbc BEFORE heal (quiet-crane stale-binary trap). Heal launched: /tmp/heal_r3.log (command: GITHUB_SHA=$(git rev-parse HEAD) ./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair; root is src/v2 NOT v2).
TODO after heal FixedPoint: commit heal's bytes (never hand-edit); re-run matrix at new head: realization:all (16 names per grep of target/realization_head; ~50-90min), competing_witness:all (2), competing_trap (1), probe_census (2), join_all, surface (expect 19/20, 1 main-identical: witness_nullary_row_realizes_uri_scheme_list_head — verify still main-identical on main commit), fleet 9/10 + 1 OOM-unobserved (witness_symbol_comparison_used_by_this_wall_discriminates); clippy (expect only the 10 pre-existing sites incl. emit_host.rs:677 from #17595); probe -r3 = ONE commit off final head, push red-control/nullary-inhabitants-is-compiler-generated-r3, run 3 node-named witnesses RED there + green at head, ls-remote all three refs; PR body update (three findings -> fixing commits + discriminating controls, rung_drop cite, probe ancestry, decisions RESOLVED per ruling, limitations intact); re-request acceptance; do NOT merge.
NEVER: move existing red-control refs; invent witness names (OperandSelectedNothing exit 2); call unobserved verified; hand-merge generated files.

## Checkpoint 19 (merry-bat-646, post-REJECT census-oracle fix)

Census-dump ground truth (EXECUTED, this head 94b910b28d6): all six probe sources differ from the
accepted control by EXACTLY twenty-one keys — 16 UnlistedVariantValueUse arm rows (green=1 red=0),
four DeclaredTypeInhabitanceUnmodeled shared-subject rows (type_name 12/11, expected 8/7, module_file
5/4, list element 74/58 — the deltas are +1/+1/+1/+16; baselines nonzero because other fixture calls
name the same subjects), one target refusal row (0/1). That is the whole differential; no other key
moves. The seven DID-NOT-HOLD census witnesses were caused by my own sanctioned_counts_exact pinning
the four SHARED subjects to red==0/green==absolute — an over-pin, the old filter's error mirrored.

Oracle now: refuses_at_exactly = target red==1 + TWO census_histogram_keys_all_offset directions with
route_differential_offset (target ±1, sanctioned key → measured green_delta, else 0) +
arm_spellings_all_present (== 1 per arm on the green side; red zero forced by the reverse walk). No
filters, no zero-pinning, no exempt set, None absent. sanctioned_route_advisories is a MEASURED
differential table (comment cites the per-key dump). The dump module was scratch (untracked, deleted).

DONE so far this round: 4-dump re-measure (record/connective/type_parameter/uri_scheme added), oracle
rewrite, PR body oracle sections (b)/arms/corrective-row-1 rewritten to match.
STILL TODO: 16/16 realization at oracle head -> commit+push -> heal FixedPoint check (no compiler
change; expect zero diff, disclose stale-binary guards) -> probe -r3 via notes/probe_r3.sh <head>
(refuses if ref exists; result in /tmp/m_probe_results_r3.txt) -> fill PR body placeholders
(MATRIX_REALIZATION_LINE, PROBE_SHA, PROBE_*, HEAD_LINES, RUNGDROP_LINE) -> gh pr edit 17640 ->
request-acceptance + parent report. conf lane refused (positive_population_empty,
required_native_pass_regressed) — identical in kind to main, stays uncredited per ruling. fleet rerun
in flight (bonus; manager said not required).

## Checkpoint 20 (merry-bat-646, final-head state)

HEAD = 701c79ee6a3 (oracle commit; compiler byte-identical to heal head 94b910b28d6; tree clean;
pushed to nullary-inhabitants-row-pr2). heal_repair: FixedPoint mirrors=180 artifacts=11 at
generation 1, zero drift (/tmp/heal_r3b.log; report target/heal-check/run.qwVWES/report.txt) —
heal ran with the worktree-local binary installed from this tree (quiet-crane-536 trap avoided).

EXECUTED AT HEAD: realization 16/16 (/tmp/realization_r3b.log, incl. the three node-named
witnesses, verdict lines captured); competing 2/2, trap 1/1, probe-census 2/2, join 11/11 (re-run
at 701c79ee6a3 into /tmp/f_*.log); surface 19/1 at 94b910b28d6 (target/surface_r3, identical
compiler, pre-existing free_call failure identical on main); rung_drop partition 4/4;
conf lane REFUSED positive_population_empty/required_native_pass_regressed (identical in kind to
main; uncredited); fleet per ruling (9/10 receipts at prior heads, OOM-named claim uncredited).

PROBE -r3: pushed to refs/heads/red-control/nullary-inhabitants-is-compiler-generated-r3 =
06f96aaed6e360591188ca90e5f591b4375d477a, parent = 701c79ee6a3 exactly (git ls-remote verified
distinct from base 6e99ce685a1 and -r2 2e3891ebb77, neither moved). Mutation: NullarySiteMismatch
arm of compiler_realized_nullary_refusals emptied in 04_infer.dag + mirror (anchors count==1).
NOTE: probe_r3.sh's cp step aborted because ctrl-build wrote the fresh binary to shared
/cargo-target (disclosure candidate); fresh binary (gunbc 06f96aaed6e...) was copied manually to
$P/target/release/gunbc and the four witnesses relaunched.
TODO: fill PROBE_* verdict lines (probe + head), gh pr edit 17640 --body-file notes/pr_body_full.md
from /home/briansrls/.worktrees/gunbc/merry-bat-646, post evidence comment (v3), request-acceptance
(--evidence <=420 chars, --pr url), parent report. Watch CI at pushed head.
