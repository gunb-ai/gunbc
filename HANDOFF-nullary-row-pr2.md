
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
