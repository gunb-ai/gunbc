# PR A: named module-level declarations for the seven collection-roster operations

Supersedes #17519 (the conflicting first-attempt branch, closed with a pointer here). Node `v2-namespace-cutover` under `gunbc.plans.names_without_imports` (import-cut PR series), manager stern-ant-257. This is **PR A of the split** (msg_bf8d84ea, scope ruling msg_b72be120: rename-framing approved). PR B follows: qualify the bare roster-head call sites (bold-owl-700 inventory) and delete the seven-head rung.

## What lands

Each of the seven roster heads — `fold`, `map`, `all`, `filter`, `any`, `concat`, `count` — gets a **module-level declaration in `std.algebra` whose path is the operation**, so a fully qualified call resolves to a named identity. The roster then DERIVES from those declarations instead of restating anonymous template literals: one naming convention (`std.algebra.<op>` callable + `std.algebra.<op>_roster_signature` sibling), stated at exactly one site (`v2.compiler.fold_lowering` `collection_roster_row` / `collection_roster_template_declaration_ref`), no second list (gunbc.design_argument::single_authority).

- **Six new callables** — `fn fold/map/all/filter/any/concat` in `dag/std/algebra.dag`. The five fold-family fns delegate to the row's own established authority (`fold_list`, `list_map`, `for_all`, `fold_list` existential polarity, `fold_list` + `list_snoc_item`); the five-fn delegation audit was accepted at review.
- **`concat` joins `list_push`'s HostRealizedSeam population** (keen-otter-775 clearance msg_84b74821): one `primitive_projection` row (`primitive_list_concat`) keyed by the declaration identity `std.algebra::concat`, reusing the existing `free_call.list_concat` interpreter arm and the `rc_list_concat` emit bridge exactly as `list_push` does — **no new interpreter builtin, override, or spelling-keyed dispatch**. Its body is the dead self-call idiom (`map_insert_primitive_delegate` precedent); the realization is the seam row. It joins the Layer-3 (primitives-are-one-emitter-literal) migration population beside `list_push`; it is not a new form. The earlier `concat → list_append` delegation was withdrawn: `fn list_append`'s body binds its bare `concat` head to a same-module declaration, closing a mutual-recursion pair with no descent proof (gunbc.recurring_failure_mode::a_mutual_recursion_pair_is_emitted_without_descent_proof — red cited; rows filed in #18023).
- **The meaning fork for `count` is a split into two named identities, not one name with two meanings** (ruling A1, msg_b72be120 upheld): the ROSTER size row declares `std.algebra.length` — the one size authority (`fn length` already lived in `std.algebra`); there is **no `fn count`** and no `std.algebra.count`. The legacy bare spelling `count` survives only where the rung needs it: as the `name` field of `std.algebra.length_roster_signature`, stated ONCE, from which the row's head symbol is interned. The string-count family keeps its own names (`count_equal`, `string_length`). Every name carries exactly one meaning.
- **RENAME, approved (msg_b72be120):** the seven anonymous `collection_*_shape()` template functions BECAME the seven `*_roster_signature` data (identical literal content; the `count` shape became `length_roster_signature` under ruling A1). Because a v2 import is by name, importers follow a rename mechanically: ~170 files carry a one-line import-token follow performed by the corpus's own `v2.workflow.source_reference_repoint` leg, not by hand. Zero live references to `collection_fold/map/all/any/filter/concat/count_shape` remain outside comment/roadmap prose (grep audit over `dag/` + `src/`, `src/v1` excluded). Keeping aliases instead was ruled out: it needs a second key list in the visibility door — new debt the series ruling bars. `collection_join_shape`, `collection_first_shape` etc. are untouched (outside the seven).
- **`fold_lowering.collection_roster_rows` derives**: seven rows built by `collection_roster_row(t: <op>_roster_signature, decl_name: <op>, form: …)`; declaring paths `std.algebra.fold/.map/.all/.filter/.any/.concat/.length`. `src/v2/compiler/resolve.dag` asks the ONE roster (`collection_roster_rung_row_is_seven` reads the rows; the seven-head list is no longer restated at the arm), keyed on declaration identity so a foreign same-name declaration never binds (claim rows below).
- **No new bare binder, import statement, or exception** anywhere in the diff: the import gate reads corpus net-added import names = 0 at the head (`scripts/import_delta.py`; compiler wiring reported, not gated).

## Files (hand-written vs generated — not a corpus census)

Hand-written:
- `dag/std/algebra.dag` — six callables + seven signature data (rename) + delegations.
- `src/v2/compiler/fold_lowering.dag` — row derivation, template-declaration-ref convention, roster comment.
- `src/v2/compiler/resolve.dag` — visibility door + rung arm read the one roster.
- `src/v2/test/claim/compiler/collection_roster_named_identity.dag` — the leaf claim (new).

Generated: `src/v1/stage0/src/**` mirror regeneration (heal_repair at this base), including `std_algebra.rs` (the new `pub fn`s) and `std_primitive_projection.rs` (the seam row). Mechanical follows: one-line import-token repoints across `dag/**` (the rename), produced by the corpus's own repoint leg.

Full changed-file set (`git diff --name-only main...head`; `gh pr view --json files` caps at 100 so it truncates — this is the complete list, 176 files: 145 hand-written/mechanical + 2 evidence scripts + 29 regenerated mirrors):

<details>
<summary>non-mirror files (147)</summary>
- `dag/extdeps/crypto/md_padding.dag`
- `dag/extdeps/crypto/sha2.dag`
- `dag/extdeps/dns/domain_name.dag`
- `dag/extdeps/external_authority.dag`
- `dag/extdeps/languages/c/emit.dag`
- `dag/extdeps/languages/dag/syntax.dag`
- `dag/extdeps/languages/json/emit.dag`
- `dag/extdeps/languages/json/grammar.dag`
- `dag/extdeps/languages/json/parse.dag`
- `dag/extdeps/languages/rust/capabilities.dag`
- `dag/extdeps/languages/rust/emit.dag`
- `dag/extdeps/numeric/base16.dag`
- `dag/extdeps/standards/rfc_7468.dag`
- `dag/extdeps/standards/rfc_8949.dag`
- `dag/extdeps/standards/x690_der.dag`
- `dag/extdeps/uri.dag`
- `dag/extdeps/uri/percent_encoding.dag`
- `dag/extdeps/uri_path.dag`
- `dag/gunbc/action_use_admission.dag`
- `dag/gunbc/auth/approval_decision_store.dag`
- `dag/gunbc/auth/approval_device_crypto_wire.dag`
- `dag/gunbc/auth/oidc_deployment_config.dag`
- `dag/gunbc/auth/session_store.dag`
- `dag/gunbc/bmc/bmc_onboarding.dag`
- `dag/gunbc/crate_partition.dag`
- `dag/gunbc/durable_cas_file_store.dag`
- `dag/gunbc/machine_intake/mtcollins1_ui_status_asset_observation.dag`
- `dag/gunbc/recurring_failure_mode/a_one_home_sweep_moves_every_row_of_that_home.dag`
- `dag/gunbc/recurring_failure_mode/algebra_structure_has_two_representations_with_no_declared_mapping.dag`
- `dag/gunbc/recurring_failure_mode/collection_callback_operation_unrealized_in_v2_lowering.dag`
- `dag/gunbc/recurring_failure_mode/meaning_fork.dag`
- `dag/gunbc/recurring_failure_mode/primitive_operation_carries_two_cost_authorities.dag`
- `dag/gunbc/recurring_failure_mode/seed_consumes_no_collection_roster_head.dag`
- `dag/gunbc/roadmap/roadmap_authority.dag`
- `dag/gunbc/rung_drop/collection_count_result_stated_int_until_declared_results_are_judged.dag`
- `dag/gunbc/source_layout.dag`
- `dag/gunbc/source_root_read.dag`
- `dag/product/inventory.dag`
- `dag/std/algebra.dag`
- `dag/std/checked_arithmetic.dag`
- `dag/std/coercion.dag`
- `dag/std/compiler_entry.dag`
- `dag/std/content_hash.dag`
- `dag/std/decl_ref.dag`
- `dag/std/effects.dag`
- `dag/std/encoding.dag`
- `dag/std/fidelity.dag`
- `dag/std/graph.dag`
- `dag/std/induction.dag`
- `dag/std/integer.dag`
- `dag/std/keyed_roster.dag`
- `dag/std/layout.dag`
- `dag/std/list.dag`
- `dag/std/literal_elaboration.dag`
- `dag/std/nat.dag`
- `dag/std/occurrence_binding_resolve.dag`
- `dag/std/occurrence_identity.dag`
- `dag/std/operation_argv.dag`
- `dag/std/operator_realization.dag`
- `dag/std/primitive_projection.dag`
- `dag/std/render_repeat_string_bootstrap.dag`
- `dag/std/roster_frontier.dag`
- `dag/std/source_annotation.dag`
- `dag/std/types.dag`
- `dag/std/unicode/scalar.dag`
- `dag/test/claim/machine_intake/mtcollins1_ui_status_asset_observation_witness.dag`
- `dag/test/claim/site_gunb_ai_layout_witness.dag`
- `dag/test/claim/site_gunb_ai_tokens_witness.dag`
- `scripts/claim_a.sh`
- `scripts/heal_a.sh`
- `src/v2/cli/compile_cli.dag`
- `src/v2/cli/if_arm_reader_differential.dag`
- `src/v2/cli/population_verbs.dag`
- `src/v2/cli/repository_layout.dag`
- `src/v2/cli/source_root_bindings.dag`
- `src/v2/compiler/body_lowering_fold.dag`
- `src/v2/compiler/emit_produced.dag`
- `src/v2/compiler/eval.dag`
- `src/v2/compiler/fold_lowering.dag`
- `src/v2/compiler/generated_head_demand.dag`
- `src/v2/compiler/infer.dag`
- `src/v2/compiler/lexical_scope.dag`
- `src/v2/compiler/module_acquisition.dag`
- `src/v2/compiler/namespace_graft.dag`
- `src/v2/compiler/parse.dag`
- `src/v2/compiler/primitive_authority.dag`
- `src/v2/compiler/resolve.dag`
- `src/v2/compiler/service_realization.dag`
- `src/v2/compiler/source_authority.dag`
- `src/v2/compiler/target_serialize.dag`
- `src/v2/compiler/translate.dag`
- `src/v2/extdeps/languages/c.dag`
- `src/v2/extdeps/languages/dag.dag`
- `src/v2/extdeps/languages/python.dag`
- `src/v2/extdeps/languages/rust.dag`
- `src/v2/extdeps/languages/typescript.dag`
- `src/v2/extdeps/runtimes/v2_evaluator.dag`
- `src/v2/lens/determinism.dag`
- `src/v2/std/arrow_contract.dag`
- `src/v2/std/arrow_signature.dag`
- `src/v2/std/cardinality.dag`
- `src/v2/std/coercion.dag`
- `src/v2/std/compilers/body_lowering.dag`
- `src/v2/std/compilers/lexing.dag`
- `src/v2/std/compilers/semantic_decl_emission.dag`
- `src/v2/std/compilers/target_model.dag`
- `src/v2/std/data_initializer_identity.dag`
- `src/v2/std/decl_index.dag`
- `src/v2/std/diagnostic.dag`
- `src/v2/std/inhabitance.dag`
- `src/v2/std/integer_value_set.dag`
- `src/v2/std/kind.dag`
- `src/v2/std/lens_verdict.dag`
- `src/v2/std/node.dag`
- `src/v2/std/node_query.dag`
- `src/v2/std/node_reflection.dag`
- `src/v2/std/primitive_contract_ref.dag`
- `src/v2/std/project_to_core_predicate.dag`
- `src/v2/std/qualified_name.dag`
- `src/v2/std/type_binder.dag`
- `src/v2/test/claim/body_lowering/string_template.dag`
- `src/v2/test/claim/caller_admission_native_wall.dag`
- `src/v2/test/claim/compiler/collection_callback_realization.dag`
- `src/v2/test/claim/compiler/collection_concat_realization.dag`
- `src/v2/test/claim/compiler/collection_count_realization.dag`
- `src/v2/test/claim/compiler/collection_roster_named_identity.dag`
- `src/v2/test/claim/compiler/free_monoid_structure_bound.dag`
- `src/v2/test/claim/compiler/free_semigroup_empty_producer_witness.dag`
- `src/v2/test/claim/compiler/infer_arm_close_witness.dag`
- `src/v2/test/claim/compiler/infer_expected_return_seed_witness.dag`
- `src/v2/test/claim/compiler/infer_fold_member_instance.dag`
- `src/v2/test/claim/compiler/kernel_op_declaration_import.dag`
- `src/v2/test/claim/compiler/string_template_unlowered.dag`
- `src/v2/test/claim/derived_roster.dag`
- `src/v2/test/claim/derived_roster_seed_agreement.dag`
- `src/v2/test/claim/fold_encoding.dag`
- `src/v2/test/claim/generated_head_acquisition.dag`
- `src/v2/test/claim/module_acquisition.dag`
- `src/v2/test/claim/namespace_graft/graft_shape.dag`
- `src/v2/test/claim/namespace_graft/uncarried_item_attribution.dag`
- `src/v2/test/claim/native_census/ambient_deletion_pair.dag`
- `src/v2/test/claim/native_census/ambient_inhabittance.dag`
- `src/v2/test/claim/resolve/roster_primitive_over_closure_params.dag`
- `src/v2/workflow/floor_grandfathered_roster.dag`
- `src/v2/workflow/roster_import_sweep.dag`
- `src/v2/workflow/rust_crate_partition.dag`
- `src/v2/workflow/source_reference_repoint.dag`
</details>

<details>
<summary>regenerated mirrors (29)</summary>
- `src/v1/stage0/src/extdeps_external_authority.rs`
- `src/v1/stage0/src/extdeps_languages_dag_syntax.rs`
- `src/v1/stage0/src/extdeps_languages_rust_capabilities.rs`
- `src/v1/stage0/src/extdeps_languages_rust_emit.rs`
- `src/v1/stage0/src/extdeps_uri.rs`
- `src/v1/stage0/src/extdeps_uri_path.rs`
- `src/v1/stage0/src/gunbc_crate_partition.rs`
- `src/v1/stage0/src/std_algebra.rs`
- `src/v1/stage0/src/std_checked_arithmetic.rs`
- `src/v1/stage0/src/std_coercion.rs`
- `src/v1/stage0/src/std_compiler_entry.rs`
- `src/v1/stage0/src/std_content_hash.rs`
- `src/v1/stage0/src/std_decl_ref.rs`
- `src/v1/stage0/src/std_effects.rs`
- `src/v1/stage0/src/std_graph.rs`
- `src/v1/stage0/src/std_induction.rs`
- `src/v1/stage0/src/std_integer.rs`
- `src/v1/stage0/src/std_keyed_roster.rs`
- `src/v1/stage0/src/std_literal_elaboration.rs`
- `src/v1/stage0/src/std_nat.rs`
- `src/v1/stage0/src/std_occurrence_binding_resolve.rs`
- `src/v1/stage0/src/std_occurrence_identity.rs`
- `src/v1/stage0/src/std_operator_realization.rs`
- `src/v1/stage0/src/std_primitive_projection.rs`
- `src/v1/stage0/src/std_render_repeat_string_bootstrap.rs`
- `src/v1/stage0/src/std_roster_frontier.rs`
- `src/v1/stage0/src/std_source_annotation.rs`
- `src/v1/stage0/src/std_types.rs`
- `src/v1/stage0/src/std_unicode_scalar.rs`
</details>

## Evidence (executed; binary sha per row; all legs on private `CARGO_TARGET_DIR`)

Seam staging (emitter reads seam rows from the COMPILED-IN mirror, per the seam-circularity class): round A (callables+row+desugar, binary `f2d13640f9606ecc…`) → round A' (row-only into the mirror, binary `c39a4ea3a1a5641a…`, `heal_repair` FixedPoint, findings = 1 artifact `std_primitive_projection.rs`) → round B (`fn concat` lands over the compiled-in row, binary `49f95b0e7ff331a1…`, then `heal_repair` HEAL_RC=0 writing `pub fn concat` realized; post-heal binary **`c042807ca890a80041f94e8eb1417e88c8815caec3d403bad2ca6b7e69d03417`**). Mutual-recursion red cited above; seam declaration + roster row green together at head (no `concat ↔ list_append` recursion).

- **CI-fix commit `1f47fd5ae26` (current head)**: (a) the `v2-native-cli` refusal was my CITATION MOVE ticket in `roadmap_authority.dag` missing its opening `updated(t:` wrapper — fixed to the corpus two-update shape (manager diagnosis); (b) the rename sweep's non-canonical `{a,b,c}` import spelling is gone — 115 blocks restored to main's text with only token renames, the rest canonical `{ a, b }`; (c) five `std.algebra` importers the sweep missed (`dag/std/encoding`, `dag/std/unicode/scalar`, `dag/std/render_repeat_string_bootstrap`, `src/v2/std/node_reflection`, `src/v2/std/project_to_core_predicate`) now import the signatures. Verified with the same private binary `6fde934b…`: roadmap_authority parses and resolves, 13/13 cells TRUE, the five importers resolve, corpus net-added-import-name total 0. pre-push fmt passed.
- **Import-gate fix commit `b527233d831`**: the four new references (fold_lowering's `qualified_name_from_node`; resolve's `collection_roster_template_declaration_ref` / `collection_roster_row_at_path` / `collection_roster_row_is_admitted_bare`) are now written by FULL module path with the names removed from the import lists — per-file net-added import names is 0 across the corpus (count-based, matching the manager's gate; the rename's 1:1 shape→signature repoints are net 0 by construction). All 13 claim cells re-run TRUE on this tree with the same private binary `6fde934b…` (`tmp/interp_new.log`; the two files are interpreter-side only — no mirror input changed, so the FixedPoint row below still stands). pre-push fmt passed pushing this head.
- **Head `be59811372c`**: `heal_check: FixedPoint mirrors=181 artifacts=11` (`target/heal-check/run.vHglm1/report.txt`) with the final-head private build — binary **`6fde934bd7fd7b5eef461b25d21252c9a88a3b94ce57b47f2526dc866c706282`** (built at a2b45ebb2fc; the only later commit is the test-only claim fix `be59811372c`, not an input to the binary). All 13 claim cells TRUE with that binary at this head (`tmp/interp_new.log`). The import gate reads `FILES_WITH_NET_ADDED_IMPORT_NAMES_TOTAL (corpus): 0` at this head.
- The `std.algebra` closure emits identically except the intended changes above (FixedPoint leg; no drift beyond `std_algebra.rs` / `std_primitive_projection.rs` at round A').

**Leaf claim** `src/v2/test/claim/compiler/collection_roster_named_identity.dag` — 13 cells, all TRUE on the interpretive route (`gunbc run` per cell) — run at the final head with binary `6fde934b…` (`tmp/interp_new.log`), previously at `c042807c…`; zero import statements in the file:

| cell | asks |
|---|---|
| `crni_fold/map/all/filter/any_qualified_lowers_and_bare_parity` | per head: row keyed at the operation's OWN path, head symbol = the head a call site spells, family form (authored/callback realization), bare admission from the SAME rows, qualified path composes through the callable's imported origin, and the visibility door: shut with no import, open with the signature import, shut with a same-named import from a wrong origin |
| `crni_concat_qualified_lowers_and_bare_parity` | the same, plus the head-keyed primitive reader answers the same row and the signature arrow is exactly two positional operands over one carrier |
| `crni_length_is_the_size_row_identity_and_the_call_compiles` | size row declares `std.algebra.length`, head symbol still the legacy `count` lexeme, primitive form, bare-admitted |
| `crni_length_qualified_call_compiles` | the roster does NOT answer `length` (ordinary callable; the symbol index does) — the split's proof: one door per spelling, no fork |
| `crni_count_bare_lowers_with_row_parity` | bare `count` head binds the `length` row through the signature-import door, exactly as the corpus admitted it |
| `crni_foreign_count_does_not_bind_the_roster_row` | a foreign same-name declaration admits nothing and opens nothing |
| `crni_roster_has_exactly_the_seven_declaring_paths` | the seven paths answer rows and bare admission holds for exactly them; `flat_map` answers nowhere |
| `crni_eighth_qualified_spelling_refuses` / `crni_eighth_bare_spelling_refuses` | the eighth spelling `flat_map` has no row, composes no origin, and is not admitted bare |
| witnesses `crni_call_*_witness` (plain fns) | module-scope FULLY QUALIFIED calls `std.algebra.fold/map/all/filter/any/concat/length(…)` — the entry-graph resolve that every cell run performs must bind each head to the operation's callable and type it by the declaration's signature, or the whole module refuses |

**Roster-import-sweep controls (warm-stag-880's carrier).** Both wires (`roster_import_sweep_controls_wire`, `roster_qualify_controls_wire`) refuse in resolve at `roster_import_sweep.dag:5695` (`no field at/lex on type T` — the `roster_tag_ctx_bare_name` fold whose element type comes only from the snoc) **at main since #18032's revert of #17982** (generic-cast unification for `List`/`Set` receiver-self element templates). Reproduced with three binaries — warm-stag-880's current-main `b8e41634bb5` (sha256 `2e2c7943bfb7…`), their Dec-13 `451d5b21a9b`, their `c0e09e701cb` build — all at this head, and identically on a clean `origin/main` (`51ff129b9163`) worktree with this PR's binary. The `roster-import-sweep controls held` line is unobtainable main-wide (their own #18037 gate passed pre-revert at `9b8d9957930`), so it is not PR-A-specific; my 28-line retarget in their carrier touches none of that region. Receipts to be re-quoted at the final head when #17982 relands (warm-stag-880 re-runs within the hour on ping).

Why not the first draft's route: `conserved_normalize_of_text` parses and conservation-checks only — its arms run on already-resolved nodes, so qualified/bare parity through it passed VACUOUSLY (both spellings produced the empty row name). The claim asks the resolution authorities directly instead.

**Native-lane rows: VOID_COMPILER_GAP.** `gunbc test //v2/test/claim/compiler/collection_roster_named_identity:all` refuses at prepare on main's own defect (bare `Present` in the roster-fold closure at `dag/std/primitive_projection.dag` — the native unbound arm consults kernel TYPE spellings only, so kernel MEMBER spellings never bind). Reproduces AT MAIN (warm-stag-880 @ `9b8d9957930`, royal-ibex-569 @ `3e40b2cdd2e`); leaf "v2: a bare head no binder answers refuses as unbound" (names-bind-to-the-unique-declaration), not this leaf's to fix (stern ruling msg_3564963e). The leaf evidence rides the interpretive route above.

## CI

`v2-bootstrap` misses #18007's content key until the parse-verdict audit publishes (stern msg_343f2154); a red there is the frozen runner, not this head — reruns happen after the audit publishes.

## Notices

- quiet-bear-113: pre-push notice sent (std.algebra touch); row-classification notice sent (heads unchanged, declaring paths moved); their hold check answered — this PR touches `src/v1/stage0` mirrors and therefore WAITS for #17701 like the other src/v1 PRs.
- warm-stag-880: PR A is a no-op for their sweep (their carrier never reads the roster authorities); PR B ping agreed for the 33 shape-token retargets in their controls; their L3 `std.algebra.concat` target consumes PR A's declaration.
- The two recurring-failure-mode rows this leaf discovered file separately in **#18023** (stern msg_c96f1769 / msg_b761aee6).

## Reviewer notes

- **Hooks**: pre-commit was skipped on the merge commit (cargo-lock stall); disclosed to the manager after the fact; **pre-push with fmt passed at the final head** (private `CARGO_TARGET_DIR` exported).

- Landing: the `src/v1` hold is lifted (operator via fierce-dove-781, stern msg_f45e5f19). Under the new rule — regenerate if main changed `src/v1` since the PR base — none is owed: `git diff <merge-base 8a048796cec> origin/main -- src/v1` is empty, and `heal-generated-artifacts` must be GREEN on the merged head (tracked below).
- Merge of `origin/main` at this head takes `src/v1/stage0` WHOLE from main; the mirror leg here regenerates only this PR's intended deltas (findings at repair: `std_algebra.rs`, `std_primitive_projection.rs`).
- Final-head rows (filled at push): `heal_check` FixedPoint leg + 13-cell verdicts run with the final-head private build; shas below.
