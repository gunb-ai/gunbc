Intention: gunbc.plans.interpreter_back_doors
Work item: applying-a-non-callable-data-value-refuses-at-its-own-occurrence (Layer 0, follow-up to gunb-ai/gunbc#18021). Sibling node layer-zero-bounded-checks-are-ported-to-the-keyed-read is ACCEPTED (#18048). Carriers: src/v1/00_core.dag, src/v1/04_lookup.dag, src/v1/04_infer.dag. 04_sigs.dag untouched: the signature authority never sees the callee identity — the refusal belongs at the application occurrence, not at signature construction (a sig-level veto broke bare data reads, measured).

## What the node asks
A data declaration applied with `()` refuses at its own occurrence, located. Before this repair: a cross-module listed-import `data_name()` was silently ADMITTED (typed as a nullary callable over the data value), same-module carried only an effects message, and the nested form `any(data_name(), p)` blamed the ENCLOSING call ("function 'any' not found"). No design_ruling covers this node; authority is the node's own text/table plus #18021's treatment (recorded plan-owner decision, manager msg_14538aae — timed-out escalation, answered by the shape this PR ships).

## The repair
1. src/v1/00_core.dag — CompilerDiagnostic::NonCallableDataValueApplied { name, span } + the four consumer arms (span, message, Severity=Error, Disposition=GateBlocking). module_item_kind (7-variant, DECLARED field) is the kind authority: item_kind() misfiles projected data as OtherItem because a data item's value IS its body.
2. src/v1/04_lookup.dag — census_data_item_decl: the census answer for "is this name a data declaration", from the SAME borrowed_census_decl authority the callable census uses (no new authority, no ambient lookup — imports_are_the_terminal_name_mechanism). Under the #18071 self-ambiguity (one declaration indexed twice: body-stripped projection + realized node), the predicate reads through the ambiguity ONLY under all three conditions — one (module_path, declared name), every candidate carries the data stamp, no candidate declares a function type — and answers Absent otherwise, including two genuinely distinct declarations (that is real ambiguity, belonging to the strict-ambiguity seam). The candidate list is first filtered to the occurrence's SELECTED chain population (global_bare_chain_candidates), so an unimported sibling cannot defeat the refusal.
3. src/v1/04_infer.dag — (a) analyze_item: a data item contributes NO signature (is_data_value on module_item_kind) — this is where the silent admission and the "0 positional parameter(s)" misattribution both lived; the #10356 zero-parameter function-signature route for bare (non-applied) data reads is untouched, so bare references keep resolving (netted by the blocking-census claims). (b) the ExprCall terminal fallback consults census_data_item_decl + data_declared_callability: the gate SPEAKS ONLY TO REFUSE. Callability is judged on the RESOLVED type — annotation resolved in the DECLARING environment, alias expanded via expand_nominal_alias_rhs, Arrow demanded (type_node_is_callable's params disjunct misjudges every parameterized type name). Non-callable data -> located refusal at the application span (semantic_expr_error_node carrier, so the effect join adds no second edge). Callable data (cb, h: Handler) -> SILENT: the application takes the pre-existing route, byte-identical to main, including the #7519 direct-call wall rows. (c) call_target_for_direct_call: the FuncSigResolved arms demote to CallableUnresolved only when the gate would refuse; arrow-typed data keeps DeclaredCallableResolved exactly as main selected it.

## Stored-callable controls vs main (manager msg_4be6512e)
Restated as ABSENCE of NonCallableDataValueApplied, not "0 blocking rows". cb(1), h(1), cb_local(1) rows at HEAD are byte-identical to main 0a98de3c45b (same binary pair method; both outputs verbatim below):

| entry | main 0a98de3c45b | head 15fa579a37e |
|---|---|---|
| cb(1) | call shape mismatch calling 'cb': too many positional arguments: 1 supplied, 0 positional parameter(s) declared (4:6); type mismatch: expected 'Primitive(Int)', got 'Callable(Primitive(Int)->Primitive(Int))' (4:3) | BYTE-IDENTICAL: same two rows, same spans |
| h(1) | call shape mismatch calling 'h': too many positional arguments: 1 supplied, 0 positional parameter(s) declared (4:5) | BYTE-IDENTICAL: same row, same span |
| cb_local(1) | call shape mismatch calling 'cb_local': too many positional arguments (4:12); type mismatch: expected 'Primitive(Int)', got 'Callable(Int->Int)' (4:3) | BYTE-IDENTICAL: same two rows, same spans |

FunctionValueCallSemantics' admission and severity are NOT changed by this PR (the gate is refuse-only). The boxed.run(2), let f = cb and nullary_answer() controls establish absence of this class; cb(1)/h(1)/cb_local(1) are not green programs — what they establish is that no row of THIS class names them.

## Witness (25 claims, one module, runner route, multi_module_compile_fixture rows — each verdict is a row count over a compiled fixture, no hand-written expectation)
dag/test/claim/non_callable_data_value_refusal_witness.dag; subjects are inline fixture modules (sanctioned runner shape, cf. kernel_method_free_call_census_skip_witness), no keyed read spent. One home declares every subject; each reader spells exactly one table form. Required-1 (refusal) rows assert selector_located(NonCallableDataValueApplied, subject, blocking) == 1; absence controls assert this class names nobody; enclosing rows are asserted UNTOUCHED (the enclosing 'any' rows come from main's own route and are never suppressed — see the nested table).

| # | claim | expected | verdict at 15fa579a37e |
|---|---|---|---|
| 1 | a_bare_application_of_a_non_callable_data_value_refuses_at_its_own_occurrence | 1 located | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 2 | the_bare_refusal_is_the_whole_blocking_census | k=1 | HELD outcome=Pass eval_steps=60 cpu_ms=4-39 |
| 3 | a_nested_application_refuses_at_the_inner_application | 1 at inner data_name | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 4 | the_enclosing_call_stays_out_of_the_blocking_census | enclosing 'any' row not in census | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 5 | the_nested_blocking_census_is_the_inner_refusal_plus_main_enclosing_rows | k=3 (inner refusal + main's untouched not-found + effect-summary rows) | HELD outcome=Pass eval_steps=60 cpu_ms=4-39 |
| 6 | a_method_selection_on_a_data_value_is_admitted | 0 of this class | HELD outcome=Pass eval_steps=60 cpu_ms=4-39 |
| 7 | a_data_value_through_the_known_method_bridge_is_admitted | 0 of this class | HELD outcome=Pass eval_steps=60 cpu_ms=4-39 |
| 8 | a_stored_callable_data_application_is_not_named_by_this_class | 0 of this class (cb) | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 9 | a_genuine_nullary_function_applied_is_admitted | 0 of this class | HELD outcome=Pass eval_steps=60 cpu_ms=4-39 |
| 10 | surplus_arguments_to_a_stored_callable_are_not_named_by_this_class | 0 of this class | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 11 | a_named_argument_to_a_stored_callable_is_not_named_by_this_class | 0 of this class | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 12 | an_incompatible_argument_to_a_stored_callable_is_not_named_by_this_class | 0 of this class | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 13 | a_non_callable_local_shadowing_a_data_spelling_is_not_named_by_this_class | 0 at f | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 14 | a_local_closure_applied_is_admitted | 0 of this class | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 15 | a_data_valued_local_alias_application_is_not_named_by_this_class | 0 of this class (let f = cb; f(1)) | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 16 | a_genuine_nullary_imported_under_a_shadowing_data_spelling_is_admitted | 0 at pick (P1-1 (a)) | HELD outcome=Pass eval_steps=67 cpu_ms=4-39 |
| 17 | an_unimported_sibling_data_value_still_refuses | 1 located (P1-2) | HELD outcome=Pass eval_steps=67 cpu_ms=4-39 |
| 18 | an_alias_typed_data_value_application_is_not_named_by_this_class | 0 of this class (h: Handler) | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 19 | a_caller_local_alias_application_is_not_named_by_this_class | 0 of this class | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |
| 20 | a_genuine_nullary_under_a_shadowing_spelling_with_a_local_marker_is_admitted | 0 at pick | HELD outcome=Pass eval_steps=67 cpu_ms=4-39 |
| 21 | a_same_module_data_application_refuses | 1 located | HELD outcome=Pass eval_steps=58 cpu_ms=4-39 |
| 22 | a_same_module_stored_callable_is_not_named_by_this_class | 0 of this class (cb_local) | HELD outcome=Pass eval_steps=58 cpu_ms=4-39 |
| 23 | a_caller_env_alias_data_application_refuses | 1 located (bad: Handler=List<String> in caller env) | HELD outcome=Pass eval_steps=58 cpu_ms=4-39 |
| 24 | a_two_provider_ambiguity_produces_no_row_of_this_class | 0 (real ambiguity -> strict-ambiguity seam) | HELD outcome=Pass eval_steps=75 cpu_ms=4-39 |
| 25 | a_caller_local_alias_homonym_does_not_defeat_callability | 0 at h (P1-1b) | HELD outcome=Pass eval_steps=68 cpu_ms=4-39 |

P1-1: the veto carries the identity of the declaration the route selected (DeclarationRef compared via decl_ref_eq through the census candidate), never a name re-lookup. P1-1b: alias expansion resolves in the DECLARING environment (caller-local Handler = List<String> cannot flip h to non-callable); the positive direction (caller-env alias refusing bad) is claim 23, so the control discriminates both ways.

## Migrated population (the refusal turns these into refusals; they are consequences of the leaf)
Seed (4): src/v1/05_emit_rust.dag — forced_algebra_carrier_declarations(), generated_partition_crate_rows() (emit_rust); src/v1/compile.dag — generated_partition_crate_rows() in emit_from_artifact_plan and emit_resolved_for_target_selected. (Reviewer table said 5; the diff carries 4 — reconciled, the fifth named site lives in dag/, below.)
Non-seed (105 sites; heal does not reach these — grep by data-decl name for sites no compiled closure covers; what it cannot see: dynamically-spelled calls (none exist), generated workflow YAML regenerates separately): dag/gunbc/fleet/fleet_converge_workflow.dag compiler_gate_emit_build_timeout() x2, dag/gunbc/witness/compiler_gate_workflow.dag, dag/gunbc/known_red_derivation.dag witness_layer_roots() x2, native_serve startup probes native_serve_startup_refused_exit_code(), dag/gunbc/google_oidc_verdict_witness.dag witness_fixture_header_segment() and sibling fixture values, plus the reported-and-confirmed remainder (full site list: git diff origin/main...HEAD -- dag/ filtered to `()` -> bare substitutions).
No rule-restating comments at any site (comment ban, main 05af3d30657): the refusal is the guard.

## Red control (executed)
red_base: 05af3d30657 (kernel + mirrors at main = no refusal authority). probe_ref: red-control/applying-a-non-callable-data-value-refuses-at-its-own-occurrence-r4, a SOLE child of the green head 15fa579a37e (reverts src/v1/00_core.dag, 04_lookup.dag, 04_infer.dag, src/v1/stage0/src/ to red_base, keeping the witness; mirrors regenerated by heal with the probe binary). r3 (495aa92debba, child of intermediate head 13f4229fe2c) already EXECUTED red as the pre-check:

red_at: b909401426e5772d3793a2c8839fe4768635a79a (probe r5, sole child of shipped head 190d159322d; probe binary md5 from targetR5 built at that commit)
prior execution of the identical construction one commit earlier: r4 @ 7bfdd1ae213166fc9fcd800c7dc27296e9725aea (probe binary md5 944f9ab5f4aa9320ffec374255ec3b16, targetR4) — same 7 Fail / 18 Pass split
green_at: 15fa579a37e (head minus mirror-byte restore, kernel-identical; binary md5 7220a9aa36f22e637e80ed6e4dbbbc07) — 25/25 outcome=Pass, 0 unobserved; the shipped head 190d159322d differs from it only in src/v1/stage0/src/compiler_tests.rs (cfg(test) test-population mirror, no kernel effect) and was re-measured there 25/25 outcome=Pass, 0 unobserved (H3 run: gunbc test //test/claim/non_callable_data_value_refusal_witness:<claim> per claim, binary md5 c6f7f6a24e72bd5e521bfd96a8fd9258 built at 190d159322d, eval_steps 58-75 — same verdict set as the F1 run at 15fa579a37e, compared by claim identity)
red_base: 05af3d30657 (kernel + mirrors reverted in the probe = no refusal authority)
probe_ref: red-control/applying-a-non-callable-data-value-refuses-at-its-own-occurrence-r4 (SOLE child of the green head; 11 files: 00_core/04_lookup/04_infer + src/v1/stage0/src/ at red_base, witness kept)
witness module: test.claim.non_callable_data_value_refusal_witness (runner route, gunbc test per claim, GITHUB_SHA set to each commit)

RED at probe (7 refusal claims, all others unchanged):
```
a_bare_application_of_a_non_callable_data_value_refuses_at_its_own_occurrence outcome=Fail UNOBS_FLAG eval_steps=68 rc=1
the_bare_refusal_is_the_whole_blocking_census outcome=Fail UNOBS_FLAG eval_steps=60 rc=1
a_nested_application_refuses_at_the_inner_application outcome=Fail UNOBS_FLAG eval_steps=68 rc=1
the_nested_blocking_census_is_the_inner_refusal_plus_main_enclosing_rows outcome=Fail UNOBS_FLAG eval_steps=60 rc=1
an_unimported_sibling_data_value_still_refuses outcome=Fail UNOBS_FLAG eval_steps=67 rc=1
a_same_module_data_application_refuses outcome=Fail UNOBS_FLAG eval_steps=58 rc=1
a_caller_env_alias_data_application_refuses outcome=Fail UNOBS_FLAG eval_steps=58 rc=1
```
GREEN at head (same 7 claims):
```
a_bare_application_of_a_non_callable_data_value_refuses_at_its_own_occurrence outcome=Pass UNOBS_FLAG eval_steps=68 rc=0
the_bare_refusal_is_the_whole_blocking_census outcome=Pass UNOBS_FLAG eval_steps=60 rc=0
a_nested_application_refuses_at_the_inner_application outcome=Pass UNOBS_FLAG eval_steps=68 rc=0
the_nested_blocking_census_is_the_inner_refusal_plus_main_enclosing_rows outcome=Pass UNOBS_FLAG eval_steps=60 rc=0
an_unimported_sibling_data_value_still_refuses outcome=Pass UNOBS_FLAG eval_steps=67 rc=0
a_same_module_data_application_refuses outcome=Pass UNOBS_FLAG eval_steps=58 rc=0
a_caller_env_alias_data_application_refuses outcome=Pass UNOBS_FLAG eval_steps=58 rc=0
```
The other 18 claims (absence/admission controls) are outcome=Pass at BOTH commits — the probe does not manufacture reds in the absence controls, and the head does not lose them.
Earlier refs stand unmoved and superseded: …-r2 at b8d484358f5, 604b8d65d31 (pre-comment-ban bases), r3 at 495aa92debba (pre-merge base; same 5-refusal red pattern observed).

## srv1-roots production entry
Measured at head 15fa579a37e (same kernel as the shipped head 190d159322d; only compiler_tests.rs mirror bytes differ, no kernel effect) with the head binary md5 7220a9aa36f22e637e80ed6e4dbbbc07, 37m:

```
resolved 1250 sources (reference-derived closure entry=dag/gunbc/roadmap/roadmap_event_cli.dag)
0 rows of class NonCallableDataValueApplied, 0 error rows of any class
gunbc compile: output write refused: could not write the emitted Rust workspace ...: EMITTED-WORKSPACE REFUSAL cause=WorkspaceNotRealized — PlanRefused: EmitterReverseEdge extdeps_pin -> gunbc_roadmap_roadmap_decomposition
exit 3
```

The exit-3 refusal is the pre-existing output-write rule (present on main; the emitted-crate-graph use-edge rule in src/v1/05_emit_rust.dag), unrelated to this class.

## Commands, revisions, populations
- green: per-claim `HOME=/session-home GITHUB_SHA=<head> <binary> test //test/claim/non_callable_data_value_refusal_witness:<claim>` at 15fa579a37e, binary md5 7220a9aa36f22e637e80ed6e4dbbbc07; verdict comparison by CLAIM IDENTITY (claim list above), population = the 25 rows.
- red: same command set with the probe binary at the probe sha.
- heal_repair to FixedPoint after merging main 05af3d30657, HEAL_EXIT=0 rounds by the post-merge binary.
- cargo clippy: dropped from this PR's required path per manager msg msg_82f66470: 'not on the required path and not owed here'. The Rust lines this PR writes are the three compile_clean.rs histogram arms; everything else is .dag.

## Cost
No keyed read, no cache, no memo, no module-scope data row. The refusal consults the existing borrowed census — the same authority the callable route it guards already uses — so per-read cost is unchanged for every other call. The 25 claims cost eval_steps 58-75, cpu_ms 4-39 (per-claim lines above), identical at every round of this round's three head generations (F1/R4/H1 runs); the head-vs-probe movement is confined to the refusal path (7 claims flip verdict, all costs unchanged).

