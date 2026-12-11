# nullary inhabitants is compiler-generated: the nullary row of the realization pass

Intention: `gunbc.plans.interpreter_back_doors` — Work item: `nullary-inhabitants-is-compiler-generated` (layer 1).
Stacked on / continues PR 1 (gunb-ai/gunbc#17567, MERGED as `3a25714b64b`): the shared compiler realization pass with equality as its first row. This PR adds the **second row**: `v2.std.node_reflection.coproduct_nullary_inhabitants<T>`.

## What lands

- **The row.** `src/v1/04_infer.dag` realizes the nullary row as THREE functions sharing ONE admission
  criterion — `nullary_call_admits`, which admits a call only on its RESOLVED callee identity
  (`nullary_callee_identity` -> `call_target_for_direct_call`; only `DeclaredCallable*` outcomes, so a
  local or unrelated binding spelled `coproduct_nullary_inhabitants` resolves to THAT binding and is
  neither captured nor refused):
  * `compiler_nullary_rows` — key enumeration: each call site of a concrete named `Disj` `T` contributes a
    `RealizeRow::TypeArgumentRow` keyed on `T`'s resolved `DeclarationRef` only, deduplicated per (module, T);
  * `nullary_redirect_call` at `infer_expr` — redirects an admitted site to the synthesized name
    `fn coproduct_nullary_inhabitants_<T's module slug>__<T>(type_name: Symbol, discriminant_of: fn(T)->Symbol) -> Outcome<List<T>, List<Diagnostic>>`
    realized IN THE CALLING MODULE (module identity carried through synthesis and naming, keyed by
    `DeclarationRef`, never re-looked-up by leaf name). The redirected call's name span is built with
    `equality_synthetic_span`, so Python and Go read the callee's name (the PR 1 fix, applied here too);
  * `compiler_realized_nullary_refusals` — an admitted call whose shape no row can answer is refused AT
    THAT CALL (diagnostic at the call's own span). Key enumeration and refusal run as module pre-passes;
    to keep the ONE criterion honest without a lexical scope to borrow, the call walk CARRIES one: every
    `let` binder and parameter list entered extends `body_locals`, which `nullary_callee_identity`'s
    resolution consults first — exactly what the per-call redirect sees when inference hands it the real
    lexical scope. A shadowed spelling is invisible to all three consumers.
    The block dispatch PRECEDES the recursive child computations, so the block traversal and the generic
    child traversal are exclusive IN EXECUTION, not merely in their returned results (the previous shape
    ran both walks for a block and discarded one; nested blocks compounded it).
  The synthesized list is built from each arm's RESOLVED declaration identity, conserved end to end
  (ruling msg_ef0780d0 #2): the discriminant parameter's type is read as its resolved `DeclarationRef`
  FIRST (`nullary_param_type_ref`: `te.declaration`, then `type_reference_declaration_ref`; a name is
  classified a type parameter ONLY via `declaration_ref_is_type_parameter`, never via an absent lookup);
  the declaration NODE is read from that identity ALONE (`nullary_type_declaration_node` delegates to
  the ONE identity-keyed authority `declaration_node_of_ref`, consulted by the ref's module AND name:
  no qualified/leaf policy, no caller-module leaf admission, no name fallback anywhere — a miss is the
  located refusal `is not a visible closed coproduct` at the call); the concretizer substitutes that resolved node instead of
  re-looking up the replacement name (`nullary_concretize`); and each arm ExprVar is STAMPED with its
  resolved parent declaration (`nullary_arm_node`: `binding_kind = VariantValueBinding{parent_identity:
  VariantParentDeclaration{t_ref}}`), never rebound through the caller's scope. Controls: the competing
  witnesses compare the EXACT arm tag SEQUENCE in declaration order (`[^beta_idle, ^beta_busy]` vs
  `[^alpha_idle, ^alpha_busy, ^alpha_other]`), and `test.claim.nullary_row_competing_trap` binds an arm
  spelling (`Idle`) to an unrelated VALUE in the calling module — an arm emitted as an unbound ExprVar
  would prepare-refuse there; it HELD because the arm carries its stamped identity.
  A nonliteral `type_name` does NOT escape the agreement check: the generated function's body calls the
  demanded std helper `v2.std.node_reflection.coproduct_inhabitants_checked(type_name, expected,
  module_file, inhabitants)`, which compares the EVALUATED requested type against T's declaration
  identity and refuses with reason `coproduct_nullary_inhabitants_type_name_mismatch`; the residual seam
  carries a demand anchor so the helper's body is demanded. Witnessed both ways:
  `witness_nullary_row_accepts_a_computed_matching_request` and
  `witness_nullary_row_refuses_a_computed_mismatching_request` (`symbol_intern_lexeme`-computed requests).
  Callee capture is witnessed both ways too: `witness_nullary_row_captures_the_qualified_call` (a
  module-qualified `v2.std.node_reflection.coproduct_nullary_inhabitants(...)` call is realized) and
  `witness_nullary_row_does_not_capture_a_shadowed_spelling` (a local `let coproduct_nullary_inhabitants
  = fn(...) {...}` binding is called instead: executed as an ordinary function value, zero refusals).
- **Four located compile refusals** at the call, each naming the site:
  1. `T` is not a visible closed coproduct (`... is not a visible closed coproduct`);
  2. an arm carries a payload (`... arm <Name> of <T> carries a payload, so <T> has no nullary inhabitant list`);
  3. `type_name` disagrees with the typed discriminator's type — statically for a literal (`... requested type ^X does not match the typed discriminator's type Y`), and for a COMPUTED `type_name` inside the generated function via `coproduct_inhabitants_checked` (reason `coproduct_nullary_inhabitants_type_name_mismatch`);
  4. `T` is a type parameter — **located compile refusal at that call** (ruling; see "Dropped capability").
- **The back door is gone.** The interpreter's host handler `eval_coproduct_nullary_inhabitants` (+ helpers) is DELETED from `src/v1/stage0/src/coproduct_reflection.rs`, the `STD_NODE_REFLECTION_BRIDGE_FNS` family arm + accessor from `src/v1/stage0/src/v1_interpreter.rs`, and the roster arm from `dag/gunbc/v1/v1_interpreter_primitive_surface.dag`. The generated dispatch (`v1_interpreter_dispatch_generated.rs`) was REGENERATED (never hand-edited); `heal_repair` was run to FixedPoint (mirrors=179 pre-merge, 180 after merging main `3bf381baa6b`; artifacts=11; every commit of a generated file is heal's own bytes, never a hand merge). At the FINAL head the tree is heal-clean: after merging main `518c15cd4cb` the corrective checker edits drifted the stage0 mirror, so heal reported `MirrorDrifted v1_compiler_infer.rs` at generation 1, repaired it, rebuilt (candidate compiles), and a FRESH process of the rebuilt compiler reached `heal-check: FixedPoint mirrors=180 artifacts=11` — the committed bytes ARE heal's own output (commit `94b910b28d6`, report `target/heal-check/run.VhIoga/report.txt`; round-2 regeneration `8457ac5ffcf`, report `target/heal-check/run.ENJXJC/report.txt`), and CI `heal-generated-artifacts` is re-run at the head.
- **Heal-trap disclosure** (found by quiet-crane-536, same class as the StaleBinary fingerprint trap): `heal_repair`'s emit children exec the WORKTREE-LOCAL `target/release/gunbc`, not the binary you invoked heal with — a stale file there makes heal regenerate from the OLD emitter. Procedure used on this PR after every merge of main: `cargo build --release --bin gunbc` in the session `CARGO_TARGET_DIR`, install the fresh binary at `<worktree>/target/release/gunbc` (verified by `gunbc --version` echoing the head sha and the "binary fresh against this checkout's build slice" line), and only then run heal. This trap did not bite this PR (verified order: build 13:49 → install → heal 13:50); disclosed per the manager heads-up because the PR's generated commits depend on the order being right.
- **Demand plumbing** (discovered, not guessed): realized declarations are now (a) INDEXED in `symbol_index_insert_decl` so inference resolves the redirected name, (b) carried in `infer_scope`'s env through the demand cut, and (c) DEMANDED unconditionally — `declaration_demanded` exempts a synthetic item when `nullary_is_synthesized_fn_name` matches the row's OWN name authority (`nullary_synthesized_fn_prefix`), not a literal. Without (a)/(c) the interpreter refused `'coproduct_nullary_inhabitants_RustCapability' not found` / `... has no body`.

## Dropped capability and its trigger

`coproduct_nullary_inhabitants<T>` **over a generic `T` is no longer available**. The authority for the loss is the rung-drop declaration `dag/gunbc/rung_drop/nullary_generic_forwarding_unrealized.dag` (bounded population: generic forwarding of `coproduct_nullary_inhabitants<T>`; previous standing and temporary standing both `OutsideTheLadder` — no run ever observed a generic-T success, so no held rung is claimed; reason `DeletedWithoutReplacement`; **restoration trigger: the compiler can realize nullary enumeration through a declared generic bound** — the `fn_equality_bound` shape from PR 1. A production consumer arriving PRIORITIZES that work; it is not itself the restoring capability).

Executed vs unexercised, kept distinct: the EXECUTED refusal at a generic-T call (the rewritten witness `nullary_row_realization_witness::witness_nullary_row_refuses_a_type_parameter_type_argument`, old identity `coproduct_reflection_conformance::witness_coproduct_nullary_inhabitants_generic_wrapper_forwards_the_outcome`; fixture `src/v2/test/fixture/coproduct_reflection_generic_wrapper.dag` deleted) is `NullarySiteUnreadable`, REPORTED as `TypeMismatch` — the site's arguments name a `T` the route cannot statically read, and an absent declaration lookup does NOT prove a name is a type parameter. The `NullarySiteTypeParameter` arm (class `TypeParameterInValuePosition`) is implemented but UNEXERCISED — no witness produces it; no credit is claimed for it.

## Node red_control claims: rewritten identities, green AND red observed

| old identity (main) | new identity (head) | green at head | red at probe |
|---|---|---|---|
| `v2.test.claim.manual.coproduct_reflection_conformance::witness_nullary_reflection_rejects_requested_a_with_context_b` (run-time Outcome check) | `test.claim.nullary_row_realization_witness::witness_nullary_reflection_rejects_requested_a_with_context_b` (located compile refusal: `requested type ^A does not match the typed discriminator's type B`) | HELD (16/16 run below) | DID-NOT-HOLD at probe |
| payload-arm refusal: same module's `witness_...payload...` row (the connective fail-closed row carried it on main) | `test.claim.nullary_row_realization_witness::witness_nullary_row_refuses_a_payload_bearing_sum` + `witness_connective_nullary_inhabitants_fail_closed` (identity of the connective row kept) | HELD | DID-NOT-HOLD at probe |

The old identities no longer exist at head (the conformance rows they were are rewritten); each is mapped here old→new with both verdicts executed. `dag/gunbc/roadmap/roadmap_authority.dag` red_control text was updated to name the NEW witness module.

## Metadata references naming the deleted handler (updated)

- `dag/gunbc/roadmap/roadmap_authority.dag` — the node's `red_control` prose now names the moved witness homes (test.claim.nullary_row_realization_witness).
- `dag/gunbc/refusal_reason_ownership_join.dag` — the seam-row comment no longer cites the interpreter handler as the answer mechanism.
- `dag/gunbc/fleet/fleet_converge_workflow.dag` — the hand-kept roster comment records the compile-refusal reality; the DATA list is byte-identical to main's.
- (`src/v2/compiler/effect_demand.dag` seam-standing row for the handler deleted with a pointer comment; `src/v2/std/node_reflection.dag` header records the realization.)

## Claims: before/after by claim IDENTITY (main `3a25714b64b` vs head; same binary-per-tree, `env GITHUB_SHA=$(git rev-parse HEAD) ./target/release/gunbc test ...`, no --source-root)

- nullary realization row (NEW, 16 claims): `//test/claim/nullary_row_realization_witness:all` — `16 claim(s): 16 held, 0 did not hold, 0 unobserved` (`target/realization_head` at head `b28b1589d16`; on main `3a25714b64b` the module is absent — all 16 are new identities, never previously verified)
- join witness: `//test/claim/refusal_reason_ownership_join_witness:all` — BEFORE (main): 9 held, 0 did-not-hold, 2 unobserved (`witness_the_resolve_vocabulary...`, `witness_the_resolve_vocabulary_is_reflected...` — the unobservable vocabulary). AFTER (head): 11 held, 0 did not hold, 0 unobserved (`/tmp/f_join_r4.log` at the final head `8666e43822c`). The two claims are OBSERVED and hold at head; the vocabulary's `ResolveReasonGeneratedReferenceDeclarationAbsent` reason is declared (owner: `resolve_reason_ownership`) and added to the debt universe (8→9, 10→11 pins) because the now-observable seam makes its unowned state reportable.
- interpreter surface witness: `//test/claim/v1_interpreter_primitive_surface_witness:all` — BEFORE (main): 18 held, 2 did not hold. AFTER (head): `20 claim(s): 19 held, 1 did not hold, 0 unobserved`; the one did-not-hold is `free_call_carries_no_shadowed_spelling`, which fails IDENTICALLY on main `3a25714b64b` with main's own binary (unchanged by this PR; not caused by it). This PR's row turned `v4_bridge_rows_are_authored` (a nullary row surface claim) from did-not-hold to held (`/tmp/surface_r4.log` at the final head vs `/tmp/before_surface.log` at main).
- fleet roster witness (`//test/claim/fleet/fleet_converge_roster_closed_sum_witness`, 10 claims, all on the equality/keyed-read route except one): the `:all` selection is machine-killed (SIGKILL, exit 137) at ~90 min on BOTH trees — observed at main `3a25714b64b` and at this head — so per-claim singles are the observed population. BEFORE (main `3a25714b64b`, main's own binary): the nullary-route claim `witness_value_level_enumeration_covers_the_all_nullary_nested_sum` was **UNOBSERVED** `outcome=RuntimeError cause=type-error detail="type error: coproduct_nullary_inhabitants: typed discriminator argument missing"` — the host seam choked on that call form at run time (`/tmp/before_fleet_single.log`); the other nine were never observed on main. AFTER at head:
HELD, per-claim (`env GITHUB_SHA=<rev> ./target/release/gunbc test //test/claim/fleet/fleet_converge_roster_closed_sum_witness:<fn>`; singles observed at heads `163ab302d19` and `92310bfdfa5`; the two serial solos (827M/1.01B eval steps) ran at `92310bfdfa5`):
  `witness_dispatch_mode_options_are_roster_wires_without_repetition HELD outcome=Pass eval_steps=42868 cpu_ms=65`;
  `witness_nested_arm_entries_are_the_nested_sum_arms HELD outcome=Pass eval_steps=2642659 cpu_ms=7927`;
  `witness_the_wall_refuses_a_planted_roster_missing_and_duplicating_arms HELD outcome=Pass eval_steps=1401445 cpu_ms=4660`;
  `witness_the_count_idiom_this_wall_relies_on_discriminates HELD outcome=Pass eval_steps=945 cpu_ms=33`;
  `witness_value_level_enumeration_covers_the_all_nullary_nested_sum HELD outcome=Pass eval_steps=2641440 cpu_ms=8415` — **the claim UNOBSERVED (host-seam RuntimeError) on main**;
  `witness_the_run_receipt_carrier_records_this_wall_and_says_how_it_ran HELD outcome=Pass eval_steps=139 cpu_ms=30`;
  `witness_the_wall_passes_the_planted_honest_roster HELD outcome=Pass eval_steps=1401524 cpu_ms=4829`.
  `witness_fleet_converge_roster_holds_every_closed_sum_arm_exactly_once HELD outcome=Pass eval_steps=826789200 cpu_ms=1923465` (serial solo run; 827M eval steps — the roster cross-check over all arms).
  Serial solo (completed): `witness_arm_key_reflection_is_non_vacuous_over_the_fleet_converge_mode_sum HELD outcome=Pass eval_steps=1014366780 cpu_ms=2256520`.
  UNOBSERVED, named with cause (never called verified): `witness_symbol_comparison_used_by_this_wall_discriminates` — machine SIGKILL (exit 137, OOM-family) both 2-way parallel and solo. This round's serial re-run re-confirmed `witness_dispatch_mode_options_are_roster_wires_without_repetition` exit=0 at `94b910b28d6`; the OOM-named heavyweight was again machine-killed (exit 137) and the remaining singles were stopped by hand to protect the heal/probe window — per manager ruling (`msg_ef0780d0`, "no enormous fleet rerun is required") the OOM-named claim stays uncredited. STALENESS, stated honestly: `701c79ee6a3` changed only witness dag text (a module no fleet witness imports), but side-chat ROUND 2 (`28088b1d73e`) DOES change the compiler — carrier-only parameter read, keyed declaration read, exclusive block dispatch. The fleet receipts therefore PREDATE round 2. What round 2 removes are fallback paths that never fire on these fixtures (their deletion left realization 16/16 and every fast nullary-sensitive witness green at the final head) and duplicated traversal work; for the fleet population that is an ARGUMENT, not a measurement. Per the manager ruling (`msg_ef0780d0`: no enormous fleet rerun) the fleet singles stay uncredited and nothing unobserved is called verified. 9/10 observed HELD at head; none was observed on main (the `:all` population never completed there). One identity moved: `witness_value_level_enumeration_refuses_the_fleet_converge_mode_sum` (run-time refusal expectation, deleted with the host route) → rewritten as `nullary_row_realization_witness::witness_nullary_row_refuses_a_payload_bearing_sum` (compile refusal; a call that no longer compiles cannot be evaluated — mapping comment in place, green at head and red at probe both observed).
- conformance module: `src/v2/test/claim/manual/coproduct_reflection_conformance.dag` — the two nullary types + generic-wrapper claim deleted; two new value-level claims added; the module's unbound `List` (main was red-at-prepare for the nullary rows) is imported. The module is a v2-native MANUAL-lane module: the lane's qualification on this checkout REFUSED with `refused: positive_population_empty, required_native_pass_regressed` (recorded at head, /tmp/after_conf.log) — the native lane does not discover its `test fn`s here; single-label native runs take >15 min per claim on BOTH trees (900 s timeouts recorded at main `3a25714b64b` and head, /tmp/before_conf.log, /tmp/conf_one.log) because the lane re-adjudicates the whole source_root_eval closure per claim. IDENTICAL in kind before and after; the nullary evidence for this module's rows is carried by the executed 16-claim realization witness instead, and no conformance claim is called verified.

## Census oracle handback — the seven census witnesses (manager review msg_41e9e7e7 / msg_605f8073)

SCOPE: the instrument `dag/gunbc/compile_diagnostic_census.dag` is NOT touched by this PR (`git diff origin/main...HEAD --name-only | grep compile_diagnostic_census` → empty; its last main change is `855320b2cef`). The comparators used (`census_histogram_keys_all_offset` :256, `censuses_differ_by_exactly_the_target_key` :281) are main's own. All oracle edits live in `dag/test/claim/nullary_row_realization_witness.dag` — a file NEW in this PR (`git log origin/main --oneline -- dag/test/claim/nullary_row_realization_witness.dag` → empty), so the seven DID-NOT-HOLDs were branch-only, never on main.

THE SEVEN: six refuse via `refuses_at_exactly` (`witness_nullary_row_refuses_a_payload_bearing_sum`, `witness_nullary_reflection_rejects_requested_a_with_context_b`, `witness_connective_nullary_inhabitants_fail_closed`, `witness_nullary_row_refuses_a_type_that_is_not_a_coproduct`, `witness_nullary_row_refuses_a_type_parameter_type_argument`, `witness_nullary_row_refuses_an_imported_record_type`); `witness_synthesis_and_refusal_are_the_same_rows_apart` = three green zero-count assertions + `refuses_at_exactly(payload)`, its failure riding the shared helper.

**(a) OLD oracle** (per `refuses_at_exactly`): red target key count==1 && green target count==0 && `census_histogram_keys_all_offset(left=red, right=green, offset=target→+1)` — a LEFT-ONLY walk — with only the arm-advisory family filtered, && presence of one advisory per 17 names INCLUDING `None`.

**(b) NEW oracle (corrective round, ruling msg_ef0780d0 #1 — no population filters, no zero-pinning)**: red target key count==1 && `census_histogram(red)` vs `census_histogram(green)` walked in BOTH directions with `census_histogram_keys_all_offset` (the instrument's own authority, `dag/gunbc/compile_diagnostic_census.dag:256`, untouched by this PR) — the target key carries +1 forward / −1 reverse, each sanctioned advisory key carries its measured `green_delta`, EVERY other key must agree exactly on both sides — && `arm_spellings_all_present` pins the accepted control at count EXACTLY 1 per arm spelling (the old `>= 1` is gone; the reverse walk pins the refused side to 0 per arm key, so a refused probe that synthesized anyway fails there). The sanctioned table is a DIFFERENTIAL, transcribed from the census of all six probe sources dumped per key at this head: exactly twenty-one differing keys per probe — the 16 arm rows at green=1/red=0 and the four shared-subject realization keys at the conserved offsets (+1 `type_name` 12/11, +1 `expected` 8/7, +1 `module_file` 5/4, +16 `list element` 74/58). Because those four subjects are shared with the fixture's other calls, absolute-count pinning would be wrong (it demands red==0 where the measured red baseline is 58/11/7/4) and filtering is insensitive (ruling #1); the OFFSET is the conserved quantity, and any row appearing, disappearing or shifting fails the walk in both directions. **Nothing is filtered from either census; `None` is in no exempt set** — with all filters deleted there is no exempt set at all, and if a rule ever emitted a `None`-subject row the histogram equality itself would fail the witness.

**(b2) DECLARED OFFSETS ARE MANDATORY (side-chat round 2; fix `28088b1d73e`, regenerated mirror `8457ac5ffcf`)**: both observed-key walks quantify over keys some histogram SUPPORTS, so a declared nonzero offset could still evade them by vanishing from BOTH populations — an unvisited key checks nothing. `declared_offsets_all_present(hr, hg, target)` quantifies over the DECLARED key table — the refusal target plus every sanctioned advisory — and requires the measured red-minus-green differential to equal the declared offset at every declared key, whether or not the key appears anywhere (fold + `Cons`; `cons`/`all` are not in claim-module scope, fixed in `8666e43822c`). A declared advisory that disappears from both sides therefore FAILS the claim — the discriminating case the observed-key walks cannot see — and that is exactly what probe `red-control/nullary-inhabitants-is-compiler-generated-r4` induces: it suppresses ONE nonblocking `DeclaredTypeInhabitanceUnmodeled` emission (subject `direct call argument for parameter 'module_file'`) at its single emission site, authored compiler and stage0 mirror in lockstep. Under the pre-round-2 oracle the three refusal witnesses stay VACUOUSLY HELD there; at this head they are DID-NOT-HOLD while the accepted-control discriminator stays HELD. Both observed-key walks are retained; no absolute pins and no filters were restored.

Why the old one failed — ground truth kept and diffed (`/tmp/red_rows.txt` vs `/tmp/green_rows.txt`, payload probe vs accepted control, whole-corpus census): the left-only walk saw red-side keys whose count differed from green by a non-zero amount — the four realization advisories exist on BOTH sides with green +1/+1/+1/+16 — and the 17th presence row (`None`) exists in no rule's output. Verbatim diff: 16 × `UnlistedVariantValueUse | Rust* | A | 1` green-only; `DeclaredTypeInhabitanceUnmodeled | list element` 74 vs 58; `direct call argument for parameter 'type_name'` 12 vs 11; `'expected'` 8 vs 7; `'module_file'` 5 vs 4; red-only `TypeMismatch | coproduct_nullary_inhabitants: arm PayloadBearing of NullaryRowPayload carries a payload, so NullaryRowPayload has no nullary inhabitant list | B | 1`.

**(c) ADMISSIBILITY, by rule:**
- **The 16 arm advisories**: emission rule `unlisted_variant_use_diagnostics` (`src/v1/04_infer.dag:1081-1087`) — exactly one advisory per bare arm-value reference whose owner is declared in a DIFFERENT file and whose name is not author-visible. The body template is fixed (`nullary_synthesize_item` → `nullary_inhabitants_body`, `04_infer.dag:23128`): it references exactly T's arms, once each, read from T's resolved declaration; the names are declared in T's owner file and never author-imported into the calling module. Expected advisory multiset = **T's declared arm roster, each count 1** — computed from T's declaration, the same referent the interpreter-execution and emitter claims use. Corrective round (ruling msg_ef0780d0 #1): there is NO filter; each arm key is CONSERVED in the differential at count exactly 1 — `arm_spellings_all_present == 1` on the accepted control (measured: every Rust* arm key green=1 in the per-key dump) and offset +1/+0 in the two histogram walks — so a dropped/invented/renamed arm — or an arm row that merely shifts count — fails the witness.
- **`None` leaves the exempted population entirely** (ruling msg_ef0780d0 #1): the `None` in the template's `Accepted { value: ..., diagnostics: None }` is the Outcome UNIT ARM in the diagnostics slot — not an inhabitant of the synthesized list — and no rule emits a census row for it; the OLD oracle's presence requirement was the old oracle's defect. With every filter deleted there is now NO exempt set at all: if a rule ever emitted a `None` row, the histogram equality itself would fail the witness.
- **The four realization advisories — REVIEWER DECISION**: `declared_type_obligation_diags` (`04_infer.dag:6967-6988`) emits exactly one counted advisory per position whose (declared, produced) pair falls in `declared_type_inhabitance`'s TERMINAL verdict (`04_infer.dag:5691-5698`, "THE TERMINAL ARM IS NOT ACCEPTANCE", `gunbc.design_argument::fail_closed` — an unjudged pair answers a COUNTED unmodeled verdict, never silent acceptance). The template shape is fixed: three NAMED call arguments (`type_name`/`expected`/`module_file`, template constants) plus a list of |roster(T)|=16 elements; the subject strings are the checker's position vocabulary (`direct call argument for parameter '<p>'`, `list element`). The differential +1,+1,+1,+16 therefore rests for EVERY accepted control on **main's terminal unjudged class** — independent of T and of the probe; a refused probe has no synthesized body. What the run MEASURED (transcribed, not retyped) is that these six position shapes fall in that class. If the relation later judges them, the witness fails loudly. **RESOLVED by ruling msg_ef0780d0 #1: the dependency is ACCEPTED, and the oracle must EXPRESS it — the four rows are now conserved at their exact offsets (+1,+1,+1,+16) inside the differential rather than filtered away, so the witness both accepts the sanctioned rows and is sensitive to their disappearing.**
- **Presence-list independence**: the 16 names are transcribed from `extdeps.languages.rust.capabilities`' DECLARATION (declaration order), the same referent the executed witnesses use.

**(d) KEY SPELLING = DECLARED IDENTITY, not a rendering artifact**: each `CensusKey` field is a typed row field the instrument fills from the diagnostic constructor's typed fields; the constructors are filled by compiler code from RESOLVED identities — `nullary_site_reading` (`04_infer.dag:22800-22830`) builds every subject from the resolved typed-discriminator T name, the resolved T declaration node's children (`nullary_inhabitant_arms` :22854-22868; the payload arm's name is read off the resolved declaration, never call-site text), and template-fixed words; the declaration is fetched by QUALIFIED name first against the key's module (`nullary_type_declaration_node` :22845-22852), so a caller-scope homonym cannot answer (ruling (i)); `module_name` is the scope's module; class is the constructor name. `authored_name_at` reads source text only of DECLARATION nodes — the declared name itself. Nothing reads call-site text.

**TypeParameterInValuePosition — UNEXERCISED arm, trigger named**: the generic-wrapper witness's key is class `TypeMismatch` + subject `coproduct_nullary_inhabitants called with arguments the route cannot read statically` — the reader's UNREADABLE arm (`04_infer.dag:22812`, rendered :23118-23124). The probe passes the typed discriminator as a PARAMETER reference, which the route cannot read statically, so the reader never obtains T's name and the `NullarySiteTypeParameter` arm (`TypeParameterInValuePosition`, :22814) is unreachable from either probe. Both arms remain in the reader; both are located refusals AT THE CALL (the ruling). **The `TypeParameterInValuePosition` arm is exercised by no witness on this branch** — its trigger is the first generic-T consumer whose typed discriminator NAMES a type parameter; the declared-bound route (`fn_equality_bound` pattern) must exercise it when that consumer arrives.

**Finding (iii) — RESOLVED by ruling msg_ef0780d0 #2**: conservation under competition was ruled NOT enough (the competition witness cannot back the body's claim: Alpha's arms are `Idle/Busy/Other`, Beta's are `BetaIdle/BetaBusy`, and `VariantCollision` forbids duplicate spellings, so the old length+membership fold would pass two `BetaIdle` values). The surgery was then PERFORMED: the resolved `DeclarationRef` of T is conserved from the discriminant's parameter type (`nullary_param_type_ref`) through the generated signature (`nullary_type_declaration_node` keyed on the ref via `declaration_node_of_ref` alone; the name fallbacks are deleted) to the arm references (`nullary_arm_node` stamps `VariantValueBinding{parent_identity: VariantParentDeclaration{t_ref}}`) — the existing DeclarationRef representation, no new carrier. The competition witnesses (`nullary_row_competing_witness`) compare the EXACT ordered arm tag sequence; `nullary_row_competing_trap` exercises a legally expressible competing VALUE binding of an arm spelling, and its predicate is HONESTLY cardinality-plus-successful-execution — an exact-sequence check is not expressible in that module, because the competing value shadows the arm spelling even in a pattern position (a bare `Idle` pattern there is the host integer; the claim comment records this, and it is the capture the trap exists to expose).

**Red-control ref disclosure**: earlier in this PR's life, force-pushes moved `refs/heads/red-control/nullary-inhabitants-is-compiler-generated` twice, including over the earlier probe `528279d678e`; those objects are gone. The base ref now holds `6e99ce685a1` — a superseded census-bisect experiment, left unmoved since. `red-control/...-r2` holds `2e3891ebb77` — SUPERSEDED: its ancestry was misdescribed as one commit off `b28b1589d16` when in fact both are SIBLING merges of `92310bfdfa5` + `302630a8b9e`; the side chat confirmed the only differing files are `src/v1/04_infer.dag` + its stage0 mirror (the intended mutation), so its executed evidence stands, the description is corrected here, and the ref is KEPT unmoved. THE NODE'S RED CONTROL IS the newest ref `red-control/nullary-inhabitants-is-compiler-generated-r3` — ONE commit whose parent is the final green head (a NEW ref; no existing ref was moved), with red_at/red_base/green_at/probe_ref and the three node-named witnesses' verdict lines below.

## Corrective round — the five required fixes (side-chat REQUEST_CHANGES at `b28b1589d16`, operator REJECT `msg_d8276b96`)

The compiler-generated realization and the host-handler deletion were APPROVED and are unchanged. Required fixes, each with its commit and a DISCRIMINATING control, all executed at the final head:

| # | Finding | Fixing commit | Discriminating control (EXECUTED) |
|---|---|---|---|
| 1 | Advisory oracle filtered the population away (insensitive to sanctioned rows vanishing; `>= 1` on arms; `None` exempt) | `5070d14f73e` deleted every filter; the following oracle commit replaced the absolute-count pin with the MEASURED 21-key differential: two `census_histogram_keys_all_offset` directions + `arm_spellings_all_present == 1`, no zero-pinning, no exempt set | The three node-named witnesses go DID-NOT-HOLD at probe -r3 — the target row disappears and no filter can hide it — while the conserved offsets keep the head exact (oracle commit `701c79ee6a3`: `16 claim(s): 16 held, 0 did not hold, 0 unobserved`). The per-key dump behind the table: all six probes differ from the accepted control by EXACTLY twenty-one keys, identical profile (`/tmp` dumps, transcribed into the oracle comment). |
| 2 | Identity lost: authored-name extraction, caller-env re-resolve, UNQUALIFIED fallback, leaf re-lookup, unbound bare-ExprVar arms | `5070d14f73e` (`nullary_param_type_ref` / identity-checked `nullary_type_declaration_node` / `nullary_concretize` substitutes `t_node` / `nullary_arm_node` stamps `VariantValueBinding{VariantParentDeclaration{t_ref}}`) | `nullary_row_competing_witness:all` 2/2 comparing the EXACT ordered tag sequence; `nullary_row_competing_trap:all` 1/1 — a value binding of an arm spelling in the calling module: an unbound arm would prepare-refuse there. |
| 3 | Capability loss declared only in PR prose | `5070d14f73e` adds `dag/gunbc/rung_drop/nullary_generic_forwarding_unrealized.dag` (population, both rungs OutsideTheLadder, DeletedWithoutReplacement, restoration = declared generic bound) | The drop is checked as corpus code by the roster/standing machinery (`gunbc.rung_drop.roster` consumers, e.g. `//test/claim/rung_drop_standing_partition_witness:all` — `4 claim(s): 4 held, 0 did not hold, 0 unobserved` at the head) — prose is not the authority. |
| 4 | Call walk visited children under BOTH scopes in the non-let branch | `5070d14f73e` (each child visited exactly once under its applicable scope; dedup not relied on) | `nullary_probe_census_witness:all` 2/2 (`probe_shadow_param_not_captured`, `probe_shadow_let_not_captured`) — a let-bound shadow is invisible through the single scope-faithful walk. |
| 5 | Probe ancestry misdescribed | this PR's handoff + body (description corrected; -r2 KEPT unmoved) | New probe -r3 is ONE commit whose parent is the final head; `git ls-remote` shows base / -r2 / -r3 distinct. |

### Corrective round 2 (side-chat REQUEST_CHANGES msg_ef0780d0 at `701c79ee6a3`; fixes `28088b1d73e` + regenerated mirror `8457ac5ffcf` + witness commits `958f3d5dc06`, `8666e43822c`)

| # | Finding (P1) | Fix | Discriminating control |
|---|---|---|---|
| 1 | The differential did not REQUIRE the declared nonzero offsets: both walks range over OBSERVED keys, so a declared advisory vanishing from BOTH histograms checked nothing | `28088b1d73e` adds `declared_offsets_all_present` — quantified over the DECLARED table (target + every sanctioned advisory), exact required differential per key, present or not; both observed-key walks retained; no absolute pins, no filters restored | Probe `-r4`, ONE commit with parent = this head: suppresses one sanctioned shared-subject emission (`DeclaredTypeInhabitanceUnmodeled`, subject `direct call argument for parameter 'module_file'`) at its single site, authored + mirror in lockstep. Pre-round-2 oracle: the three refusal witnesses stay VACUOUSLY HELD. This head: all three DID-NOT-HOLD, accepted-control discriminator HELD (`/tmp/m_probe_results_r4.txt`) |
| 2 | Two name-based identity RECONSTRUCTIONS survived: the `nullary_param_type_ref` fallback `declaration_named_by_type_name(authored_name_at(..))` (scoped env, then global-bare) and the `nullary_type_declaration_node` leaf admission under caller-module identity | `28088b1d73e` deletes both: the carrier read alone (stamped `te.declaration`, then `type_reference_declaration_ref`; no carrier = `NullarySiteUnreadable`, a located refusal at the call); the declaration read is the ONE identity-keyed `declaration_node_of_ref` consulted by the ref's module AND name; the approved `VariantParentDeclaration` stamping preserved | Every fixture runs on conserved identity alone — realization 16/16, competing 2/2, probe census 2/2, join 11/11 at the head: had any fixture depended on the deleted name recovery it would now be `NullarySiteUnreadable` (prepare/census witnesses DID-NOT-HOLD); the probe tree mutates only the advisory emission, never restores a fallback (`git diff` of the probe shows a single-site advisory suppression) |
| 3 | `nullary_call_sites` computed `under_rest`/`under_body` BEFORE the ExprBlock dispatch — for a block BOTH the generic child walk and `nullary_block_sites` EXECUTED and one was discarded; nested blocks compounded the duplicated work | `28088b1d73e` dispatches ExprBlock FIRST; the generic child walk exists only in the non-block branch — the traversals are exclusive IN EXECUTION; stage0 mirror regenerated by heal (`8457ac5ffcf`, FixedPoint gen 1, zero drift) — never hand-edited | Generated traversal inspected: the block branch calls only `nullary_block_sites` (which re-enters this function once per statement); shadow-faithful controls unchanged — `nullary_probe_census_witness:all` 2/2 and both shadowing probes at the head |


## Caller parity

Command (re-run at the final head): `git grep -n "coproduct_nullary_inhabitants(" 8666e43822c32a88b58bf188b3b2a12451045841 -- dag src/v2 | grep -v "^[^:]*:[0-9]*: *//"`. The concrete-`T` call sites it names, and each one's realized-by evidence: `dag/gunbc/refusal_reason_ownership_join.dag:206` (ResolveRefusalReason — join witness 11/11 at the final head); `dag/test/claim/fleet/fleet_converge_roster_closed_sum_witness.dag:402` (Srv1RootMutationMode — fleet receipts); `dag/test/claim/nullary_probe_census_witness.dag:22,48` (2/2 at the final head); `dag/test/claim/nullary_row_competing_trap.dag:36` (1/1 at the final head); `dag/test/claim/nullary_row_competing_witness.dag:62,70` (2/2 at the final head); `dag/test/claim/nullary_row_realization_witness.dag:86,93,99,105,111,117,126,570,630,644,670 (the qualified dotted call),702,716,724` (the 16/16 above); `src/v2/test/claim/manual/coproduct_reflection_conformance.dag:89,145` (the module compiles — its prepare passes at the head; the v2-native lane's refusal is recorded and its claims are NOT credited). The `src/v2/std/node_reflection.dag` seam self-call is excluded by design (realization rewrites CALLS, not the declaration), and `dag/gunbc/rung_drop/nullary_generic_forwarding_unrealized.dag:33` is prose inside the population string, not a call. **A text search is not proof of absence**: call sites written inside claim probe-source STRINGS (the `concat(probe_prelude, ...)` fixtures at realization witness lines 85-540) never appear to grep as calls; those are covered by EXECUTION — every probe call in this PR's own module is compiled and adjudicated by the census-differential witnesses.

## Cross-module ruling (i) evidence

`RustCapability` (declared in `dag/extdeps/languages/rust/capabilities.dag`, used by a claim in `test.claim.nullary_row_realization_witness`) executes through the interpreter (16 values, each read back by discriminant) AND through the Rust emitter (`gunbc.compile_dag_rust_emit_check` on a probe importing it) — green. `UriScheme` (`src/v2/std/network.dag`, record) is refused at the call with "not a visible closed coproduct", through both routes. The emitter spells each arm from the arm's own module identity; no STOP condition was hit.

## Red / green pair (EXECUTED)

- **green_at** = **red_base** = head `8666e43822c32a88b58bf188b3b2a12451045841` (this PR's final head: corrective round 1 + main `518c15cd4cb` merged + heal + oracle commit `701c79ee6a3` + side-chat round 2 `28088b1d73e` + regenerated mirror `8457ac5ffcf` + witness commits `958f3d5dc06`, `8666e43822c`; `heal_repair` reaches `heal-check: FixedPoint mirrors=180 artifacts=11` at generation 1 with zero drift using a binary built from this tree and installed at `<worktree>/target/release/gunbc` before heal — `/tmp/heal_r4b.log`, `target/heal-check/run.ENJXJC/report.txt`) — `//test/claim/nullary_row_realization_witness:all` — `16 claim(s): 16 held, 0 did not hold, 0 unobserved` (`/tmp/realization_r4.log`), including the three node-named witnesses at the round-2 oracle and compiler:
  `witness_connective_nullary_inhabitants_fail_closed HELD outcome=Pass eval_steps=296682 cpu_ms=443594`;
  `witness_nullary_reflection_rejects_requested_a_with_context_b HELD outcome=Pass eval_steps=296638`;
  `witness_nullary_row_refuses_a_payload_bearing_sum HELD outcome=Pass eval_steps=296638 cpu_ms=316476`;
  and `refusal_reason_ownership_join_witness:all` 11/11, `nullary_row_competing_witness:all` 2/2 (EXACT ordered-sequence oracle), `nullary_row_competing_trap:all` 1/1 (honest predicate: cardinality plus successful execution under a competing VALUE binding of an arm spelling — see the honesty note above), `nullary_probe_census_witness:all` 2/2, `gunbc.rung_drop` standing partition 4/4 — all at the final head (`/tmp/f_join_r4.log`, `/tmp/f_competing_r4.log`, `/tmp/f_census_r4.log`, `/tmp/f_rung_r4.log`, trap re-run at `958f3d5dc06`'s tree); `v1_interpreter_primitive_surface_witness:all` 19 held / 1 did-not-hold (`free_call_carries_no_shadowed_spelling`, identical on main `3a25714b64b`) at the round-2 compiler (`/tmp/surface_r4.log`).

- **red_at** `87550bf41a85b59c14035bda6203b128a06b4757`, **red_base** = its sole parent = green head `8666e43822c`, **probe_ref** `refs/heads/red-control/nullary-inhabitants-is-compiler-generated-r4` — ONE commit off the green head on a NEW ref (no existing ref moved). Mutation: suppresses the nonblocking `DeclaredTypeInhabitanceUnmodeled` emission for subject `direct call argument for parameter 'module_file'` — a sanctioned shared-subject advisory with declared offset −1 — at its single emission site in `declared_type_obligation_diags`, identically in `src/v1/04_infer.dag` and its stage0 mirror (anchor-asserted, exactly-one occurrence each). This is the DISCRIMINATOR for corrective-round finding #1: the two observed-key walks never visit a key absent from both histograms, so a comparator that only walked them ACCEPTS this disappearance; `declared_offsets_all_present` must not. Witness module `test.claim.nullary_row_realization_witness`, fns and verdict lines EXECUTED at the probe (binary built fresh against the probe tree, own `CARGO_TARGET_DIR`, `gunbc --version` verified = probe sha):
  - `witness_nullary_row_refuses_a_payload_bearing_sum` — `{{R4_PAYLOAD}}`
  - `witness_connective_nullary_inhabitants_fail_closed` — `{{R4_CONNECTIVE}}`
  - `witness_nullary_reflection_rejects_requested_a_with_context_b` — `{{R4_REQUESTED}}`
  Discriminator of the probe itself: `witness_nullary_row_accepts_a_computed_matching_request` — `{{R4_CONTROL}}` at the probe (realization untouched by the mutation; only the differential oracle should break). Probe receipts: `/tmp/m_probe_results_r4.txt`.
  Retained evidence from the previous round (refusal-MECHANISM probe, kept unmoved): red_at `06f96aaed6e` on `-r3`, parent `701c79ee6a3` (the round-1 head), removed the `NullarySiteMismatch` refusal row; all three node-named witnesses DID-NOT-HOLD (eval_steps=32581; `/tmp/m_probe_results_r3.txt`) while the accepted control HELD (eval_steps=31) — verified independently by the reviewer. Claims run with `env GITHUB_SHA=<rev> ./target/release/gunbc test //test/claim/nullary_row_realization_witness:<fn>`, the binary built fresh against each tree's own build slice (own `CARGO_TARGET_DIR`). `git ls-remote origin 'refs/heads/red-control/*nullary*'` lists base `6e99ce685a1`, -r2 `2e3891ebb77`, -r3 `06f96aaed6e`, -r4 `87550bf41a8` — four distinct refs, none reused or moved.

## Clippy

`cargo clippy --all-targets -- -D warnings` at the merged head `94b910b28d6` (session `CARGO_TARGET_DIR`, own binary): exit 101 with 11 lint sites — `cli_run/demanded_typecheck_equivalence.rs:1602:62`, `cli_run/emit_host.rs:677:21`, `cli_run/non_fold_residue.rs:514:20`/`515:22`, `module_path_index/parsed_dag_file.rs:157:13`, `target_invocation_host.rs:5705:20`, `v1_interpreter.rs:13988:9`/`13992:13`/`24011:74`/`32675:23`/`35417:43` (`/tmp/m_clippy_r3.log`). ZERO lints on lines written by this PR, by construction: `git diff origin/main...HEAD --name-only` over Rust files yields ONLY `src/v1/stage0/src/coproduct_reflection.rs`, `src/v1/stage0/src/v1_compiler_infer.rs`, `src/v1/stage0/src/v1_interpreter.rs`, `src/v1/stage0/src/v1_interpreter_dispatch_generated.rs` — every one a generated stage0 mirror or generated dispatch — and none of the 11 sites lies in any of those files; the final head adds no Rust at all (witness dag + handoff).

## Run-time / cost change
- Deleted: the interpreter's host-side enumeration of nullary sums (one family arm, one dispatch table, ~250 lines of host code). Nullary inhabitants now exist only as compiled code: the call is a call.
- Compile cost: one synthesized function per (module, T), deduplicated per the TypeArgumentRow key; calls pay nothing at run time beyond constructing the arm values (the handler used to re-read the AST per call).
- Run-time refusals that remain: none for this door — all four refusal classes are decided at compile time at the call site.

## Handback (found here, NOT fixed by this PR — for filing)

Three emitter sites fabricate a rendering where a located refusal is owed (`gunbc.design_argument::fail_closed`). They turned this PR's producer bug (dropped `inferred` in `nullary_concretize`) into INVALID RUST instead of a compile refusal; the producer was fixed (the concretizer now carries/concretizes `Resolved` and stamps leaf resolutions from the calling environment), and the witnesses were strengthened to assert real emitted text (`fn coproduct_nullary_inhabitants__rust_capability(`, `impl Fn(RustCapability) -> std::string::String`, `Vec<RustCapability>` — measured red pre-fix, green post-fix via `gunbc compile --target rust` dumps, `target/probedump/out/.../nullary_row_probe.rs:27` pre-fix vs `out3/...:27` post-fix):

1. `src/v1/05_emit_rust.dag:375-384` — `render_rust_arrow_type_in_scope`: `match n.inferred { Present { value: Resolved { node: rt } } => ..., _ => spec.void_type }` fabricates `-> ()` when an arrow parameter carries no `inferred`. The parser always stamps arrow params (`src/v1/02_parse.dag`, param type exprs), so absence is a producer bug; the answer is a refusal naming the declaration, not `()`.
2. `src/v1/05_emit_rust.dag:11314-11320` — `emit_rust_param_type`: same shape, `_ => "()"`.
3. `src/v1/05_emit_rust.dag:1785-1803` — `render_rust_applied_type_arg` (reached from `render_rust_applied_nonpeeling_type` at `:1861`): YES, the applied-generic path has the same family: unbound type variable -> `"_ "`; `TypeVariable` in scope -> a fabricated Pascal-cased param name; otherwise an unresolved leaf is rendered through `render_rust_decl_type`, which spelled the stored `RustCapability` argument as the declaration's own parameter `T` (unbound in the emitted crate).

Any future realization row must carry exactly the resolutions an analyzed hand-written declaration carries; a candidate ruling is a located compile refusal at the declaration/position.

## Handback receipt (merry-bat-646, side-chat CORRECTIVE ROUND 2, msg_ef0780d0)
- Final head 8666e43822c32a88b58bf188b3b2a12451045841. Round-2 commits: 28088b1d73e (three P1 fixes:
  declared_offsets_all_present mandatory-declared-offset walk; carrier-only nullary_param_type_ref +
  keyed-only nullary_type_declaration_node via declaration_node_of_ref; ExprBlock dispatch precedes the
  recursive child walk), 8457ac5ffcf (heal mirror, FixedPoint gen 1 zero drift, run.ENJXJC),
  958f3d5dc06 (trap predicate honesty note; strengthened-trap REVERTED - the competing value captures
  even the bare arm pattern in that module, exact sequence lives in the sibling witnesses),
  8666e43822c (fold+Cons: cons/all not in claim-module scope).
- Executed at final head: realization 16/16 (/tmp/realization_r4.log; node-named HELD eval_steps
  296638-296682), join 11/11, competing 2/2, probe_census 2/2, rung 4/4 (/tmp/f_*_r4.log), surface
  19/1 identical-on-main (/tmp/surface_r4.log), trap 1/1 (50).
- Probe -r4 = 87550bf41a85b59c14035bda6203b128a06b4757 on NEW ref
  red-control/nullary-inhabitants-is-compiler-generated-r4, parent EXACTLY the final head. Mutation:
  suppress DeclaredTypeInhabitanceUnmodeled for subject "direct call argument for parameter
  'module_file'" at its single site in declared_type_obligation_diags (authored + mirror; anchors==1;
  notes/probe_prep_r4.py + notes/probe_r4.sh). Expect 3 refusal witnesses DNH, control HELD.
  Receipts /tmp/m_probe_results_r4.txt. -r3 kept as retained refusal-mechanism evidence (reviewer-verified).
- PR body updated for round 2 (oracle b2 paragraph, round-2 table, caller parity re-grepped at the final
  head, fleet staleness disclosure, red/green rewritten with -r4; {{R4_*}} placeholders filled after
  probe witnesses).

## Probe -r5 (LIVE red/green; supersedes the -r4 expectation above)
- The -r4 witness run was killed before completing (partial: one DID-NOT-HOLD observed for
  witness_nullary_reflection_rejects_requested_a_with_context_b). -r4 87550bf41a8 stays on its ref, SUPERSEDED.
- -r5 = 929ca96f475e1d60d9134142be03d78aa2433aed on NEW ref
  red-control/nullary-inhabitants-is-compiler-generated-r5, sole parent EXACTLY 8666e43822c
  (git rev-parse 929ca96f475e^ verified). Byte-identical mutation to -r4.
- EXECUTED at -r5 (runner merry-bat-646-probe/notes/run_witnesses_r5.sh, receipts under
  merry-bat-646-probe/notes/w5/; detached nohup so harness job churn cannot kill it):
  witness_nullary_row_refuses_a_payload_bearing_sum DID-NOT-HOLD outcome=Fail eval_steps=215237 cpu_ms=1067026;
  witness_connective_nullary_inhabitants_fail_closed DID-NOT-HOLD outcome=Fail eval_steps=215237 cpu_ms=2210119;
  witness_nullary_reflection_rejects_requested_a_with_context_b DID-NOT-HOLD outcome=Fail eval_steps=215237 cpu_ms=536147;
  control witness_nullary_row_accepts_a_computed_matching_request HELD outcome=Pass eval_steps=31 cpu_ms=1.
  At the green head 8666e43822c all four HELD (16/16, receipts_r4/realization_r4.log).
  Probe binary built from the probe tree, build-slice fresh; --version prints 87550bf41a8 because
  cargo reused build.rs from the byte-identical -r4 tree (disclosed in the evidence comment).
- PR #17640 published with round-2 body (all placeholders filled) and evidence comment
  https://github.com/gunb-ai/gunbc/pull/17640#issuecomment-7595336851. CI at head: v2-bootstrap pass,
  heal-generated-artifacts pass. HOLD request-acceptance until the side chat approves (manager instruction).
- Receipts persist under merry-bat-646/notes/receipts_r4/ (realization, join, competing, census, rung,
  surface, heal, clippy). /tmp files are NOT durable on this box (one /tmp sweep lost a witness run).

---

## ROUND 3 (merry-bat-646, 2026-12-10 evening): identity carrier ruling + reader = carrier-or-bound-node

STOP filed (msg_d2d51ba7) → ruling msg_83c1b53d: option (3) REJECTED (type_reference_declaration_reading's
first hop reconstructs from the authored QUALIFIED spelling — same name-recovery class). (B): establish the
fact by execution first. MEASURED, real route: tree module test/claim/nullary_probe_census_witness, carrier-only
head → probe_real_call_forces_synthesis UNOBSERVED, located refusal 'coproduct_nullary_inhabitants called with
arguments the route cannot read statically' at 48:9 — te is UNSTAMPED on the REAL route too (not a fixture gap).
Receipt: merry-bat-646/notes/receipts_r6/f_realroute.log. Per ruling (B)-2 the reader adds EXACTLY ONE hop.

FINAL nullary_param_type_ref (04_infer.dag, committed 9eb8f116296): signature
(te, source_indices, env); reads te.declaration Present, else te.inferred = Resolved { node: r } ->
declaration_ref_of_declaration_node(decl: r, source_indices, env); Absent both -> NullaryRefUnreadable
(located NullarySiteUnreadable). NO third read: no declaration_reading_of_type_node, no qualified arm, no
type_reference_declaration_ref/carried_declaration_ref/lookup_type_for/lookup_type_by_name anywhere in the
nullary route. nullary_concretize producer stamping (round-3 item 2) kept. Seam fn nullary_site_reading_probe
(no added logic) in 04_infer.dag for the discriminators.

COMMITTED LOCAL (origin still 8666e43822c; push only at green per manager):
  4bece2d8d11 carrier-only reader + concretize stamp + seam (WIP)
  9eb8f116296 one-hop reader per ruling (B)
  832065d0233 merge origin/main @ 62e4cfb34c2 (clean; main touched roadmap_authority.dag + v1_interpreter.rs)
  bae03a77cd0 three discriminator claims appended to dag/test/claim/nullary_row_realization_witness.dag
                (unqualified-in-scope refusal; QUALIFIED-in-scope refusal; positive hop conservation with arms
                IN DECLARATION ORDER from the bound declaration) via the seam; scratch module deleted.

BUILD TRAP FOUND (disclose in PR): plain `cargo build` from this worktree went to the SHARED /cargo-target
(env CARGO_TARGET_DIR) and sccache REPLAYED another worktree's compile error (E0061 with notes pointing at
gunbc/sunny-koi-712 files, a function shape that does not exist in my tree). Recipe that works:
  CARGO_TARGET_DIR=$HOME/.worktrees/gunbc/merry-bat-646-merge-target SCCACHE_DISABLE=1 RUSTC_WRAPPER= \
    /opt/cargo/bin/cargo build --release --bin gunbc
then INSTALL the binary at $M/target/release/gunbc (heal's emit children exec the worktree-local one —
quiet-crane-536 trap) before heal.

RECOVERY NEXT (if this session dies): from $M = /home/briansrls/.worktrees/gunbc/merry-bat-646-merge at
bae03a77cd0 — (1) build1c (above recipe; log notes/receipts_r6/build1c.log, sentinel BUILD1DONE) -> install
to $M/target/release/gunbc; (2) heal_repair to FixedPoint (regenerates stage0 mirror v1_compiler_infer.rs
for the reader hop + seam); commit regen; (3) rebuild (same recipe), install; (4) run populations:
realization module :all, probe_census both claims, join/competing/census/rung/trap/surface witnesses
(populations as in receipts_r4/), serial detached with receipts under notes/receipts_r6/; (5) -r6 probe =
ONE commit off green head, single hunk swapping the hop arm for
`Absent => type_reference_declaration_ref(n: te, source_indices: source_indices, env: env)` in authored .dag
AND mirror in lockstep (helper still imported at 04_infer.dag:146); expect the two discriminator claims DNH,
positive hop + realization suite + controls HELD; push ref red-control/nullary-inhabitants-is-compiler-generated-r6;
old refs stay put; (6) PR body round-3 sections + evidence comment; handback; request-acceptance stays ON HOLD.

ROUND-3 SECOND HALF (same evening, after first population run):
- f_claims_r6.log at d5ad4871975 showed the hop ALONE insufficient: real-route calls still refused
  (probe_real_call_forces_synthesis UNOBSERVED at the located refusal; refusal_reason_ownership_join
  corpus 206:9 refused) — the reader was handed the AUTHORED sig.params te; resolve stamps THAT node
  nowhere. Producer fix (1651ae91754): nullary_discriminant_param_type prefers the first
  DECLARATION-BOUND resolved formal's declared_type (resolver's stamped output; same field ordinary
  call typing consumes); authored node only as fallback when no resolved formals; reader unchanged.
- Discriminators MOVED to new NATIVE module test/claim/nullary_row_identity_native (NativeClaimDriver,
  phantom_alias_opacity_native pattern): interpreter test route cannot import v1.std.core /
  v1.compiler.infer_env (ClosureDiagnostics module-not-found); native claims craft Node/TypeEnv inputs.
  WATCH: native population observability in this environment was previously an uncredited limitation —
  if the three native claims come back UNOBSERVED, report them as unobserved, not verified.
- heal_r6b (regen for producer read) -> commit -> build2b -> install -> claims_r6.sh (7 populations:
  realization, identity_native, probe_census, competing, trap, join, rung). Then probe -r6 via
  notes/probe_prep_r6.py (needs green head sha arg), run at probe worktree with its own target dir,
  then PR body (notes/pr_body_r6_section.md, fill <GREEN>/<PROBE_SHA>/<VERDICTS>), evidence comment,
  handback. request-acceptance stays ON HOLD.

## Round 3 (merry-bat-646, manager round-2 REQUEST_CHANGES at 8666e43822c) — in progress
Manager (msg_02bd122e + STOP ruling msg_83c1b53d): nullary_param_type_ref must read ONLY te.declaration
OR exactly one approved hop te.inferred=Resolved{node:r} -> declaration_ref_of_declaration_node(decl:r)
(the resolver's minted identity, 04_env.dag:1817 'definition of the identity'; never a helper that can
fall back to lookup_type_by_name — its first hop itself reconstructs from the authored QUALIFIED spelling);
the PRODUCER must carry identity at its legitimate resolution boundary so no consumer needs a lookup;
discriminator: identity ABSENT but a matching type spelling IN scope (unqualified AND qualified) ->
located typed refusal, never reconstruction; NEW probe ref -r6 sole parent the new green head (old refs
stay put); heal to FixedPoint with the fresh binary installed at <worktree>/target/release/gunbc first
(quiet-crane trap); hand back head+probe+results; request-acceptance ON HOLD.

Measured facts (executed, receipts under merry-bat-646/notes/receipts_r6/):
- Carrier-only reader (te.declaration alone) is DEAD on the real route: the genuine
  dag/test/claim/nullary_probe_census_witness.dag:48 call refuses located
  (NullarySiteUnreadable -> 'arguments the route cannot read statically'), and the competing witness
  arms vanish ('expected exactly 5, got 0'). f_realroute.log.
- Hop-only (te.declaration + the approved hop) with authored-sig param fallback: probe_census and
  dag/gunbc/refusal_reason_ownership_join.dag:206 (a REAL nullary call) still refuse — the resolver does
  not stamp authored sig.params nodes; its stamped output is ResolvedFormals (04_sigs.dag:34
  {declared_type}, same field call typing at 04_infer.dag ~2853 consumes via reference_type_for),
  carried on FuncEntry.formals via func_env_declared_func_sig (04_lookup.dag:537 <- declared_func_sig,
  census_declaration_bound_formals 04_lookup.dag:713).
- So nullary_discriminant_param_type now PREFERS the first DeclarationBoundFormals resolved formal's
  declared_type (producer-stamped), reading the authored node only when no resolved formal exists, and
  stamps the leaf's declaring reference at mint; nullary_concretize still stamps t_ref on renamed
  references. That is the producer carrying identity at its boundary (manager ruling (B)).

Round-3 commits (local merge-nullary-pr2; origin PR head still 8666e43822c until green):
- 832065d0233 merge origin/main 62e4cfb34c2 (clean).
- bae03a77cd0 reader = te.declaration or the one approved hop, no helpers.
- d5ad4871975 heal_repair FixedPoint regen (run.oyRYvt: 'generation 1 repaired ... fresh process reached fixed point').
- 1651ae91754 producer read of the resolver's bound node + t_ref at mint.
- 64206dda463 mirror regen after heal_r6b (run.ofUQ1E, FixedPoint).

Native discriminators (moved to NEW module dag/test/claim/nullary_row_identity_native.dag; pattern
dag/test/claim/phantom_alias_opacity_native.dag — the interpreter test route CANNOT import
v1.std.core / v1.compiler.infer_env / v1.compiler.infer, so claims needing the reference constructors are
NativeClaimDriver-only; the earlier in-witness attempt went UNOBSERVED with ClosureDiagnostics
'unresolved import'):
- witness_nullary_row_refuses_an_unstamped_type_reference_in_scope (unqualified leaf bound in env)
- witness_nullary_row_refuses_an_unstamped_qualified_type_reference_in_scope (qualified leaf)
- witness_nullary_row_reads_the_resolvers_bound_node_in_declaration_order (positive hop + ordering; the
  only native-observability item that was a credited limitation: uncredited if UNOBSERVED)
Scratch module nullary_arrow_scratch.dag DELETED (its claims needed v1.compiler.infer seam access).

Probe -r6 (probe_prep_r6.py in merry-bat-646/notes): single hunk reverting the hop block to
`Absent => type_reference_declaration_ref(n: te, source_indices, env)` in the authored .dag AND its
generated mirror; expect the two refusal discriminators DNH (reconstruction succeeds), everything else
HELD. Ref red-control/nullary-inhabitants-is-compiler-generated-r6.

Build recipe that works here (plain cargo hits the shared /cargo-target + sccache replays from other
worktrees): cd <worktree> && export CARGO_TARGET_DIR=/home/briansrls/.worktrees/gunbc/merry-bat-646-merge-target
SCCACHE_DISABLE=1 RUSTC_WRAPPER=; /opt/cargo/bin/cargo build --release --bin gunbc. Same exports before
heal (heal children exec <worktree>/target/release/gunbc — install the fresh binary there first).

STATUS: heal_r6c running after producer-mint stamping (see below); then build -> install -> smoke
probe_census -> claims_r6.sh (6 pops; identity_native DELETED -- see finding) -> probe decision -> push.

ROUND-3 LATEST (commits 13a808d357e + heal regen pending; manager caution msg_5a87b11b answered):
- PRODUCERS STAMP AT THEIR BOUNDARIES (ruling msg_83c1b53d (B)): the two producers of
  ResolvedFormal.declared_type now stamp there via the one writer of Node.declaration,
  reference_with_declaration, in the OWNING module's declaration env:
  (a) bind_local_func_conformance, src/v1/04_infer.dag :21379 region (env = declaring module env;
      this is what build_module_context :21534 puts in ModuleContext.func_env.local);
  (b) census_declaration_bound_formals, src/v1/04_lookup.dag :713 region (declaration_env =
      census_declaration_type_env(owner_module_path)) -- used by ALL census mints incl.
      func_sig_from_global_bare :806/:816 and owner_module_leaf_callable_candidates :697.
  Consumers never re-resolve; absent stamp -> typed refusal. Named in PR body as seed-placement
  under the v2-self-host purpose test (manager ok'd).
- nullary_discriminant_param_type else-branch: realization runs BEFORE build_module_context
  (compiler_realized_synthesized_items at typecheck_module_demanded :23741 vs build_module_context
  :23777), so the InferScope there has func_env = ResolvedFuncEnv{local: empty, parents: []}
  (equality_synthesis_scope :23488). NO resolved callee identity exists at the site -- shown from
  the mints, not asserted: declared_module_owner only fires for module-QUALIFIED names;
  body_locals/locals maps are empty in that scope; func_env.local map_get always misses; parents
  empty. The bare callee spelling the call ALREADY CARRIES (ExprVar name) then goes through the
  producer-side census authority func_sig_from_global_bare (04_lookup:771): candidates come from
  the declaring-module census (lookup_binding_by_name_local -> declaring_module_for_local_binding,
  else borrowed_census_decl), stamps minted at (b). Ambiguity => BorrowedCensusDeclAmbiguous =>
  FuncSigAmbiguous => my branch `_ => none` => NullarySiteUnreadable => LOCATED typed refusal
  (never first-match); absent => BorrowedCensusDeclNotFound => FuncSigUnresolved => same refusal.
- FINDING (measured, receipts_r6/f_claims_r6.log): crafted-negative claim module has NO executing
  home: the interpreter test route refuses v1.std.core/v1.compiler.infer_env/v1.compiler.infer
  imports, and the only native-module pattern in the corpus (dag/test/claim/
  phantom_alias_opacity_native.dag) has zero consumers -- its claims execute nowhere and
  `gunbc test` reports its own claims UNOBSERVED. Module deleted; discriminator reported as OPEN
  FINDING to manager with two options (instrument-routed native runner vs. executed
  probe_census-positive + competing ordered-arm witnesses as this round's identity controls).
  -r6 will only be cut if it flips a witness; measured first, never invented.

## Round 4c (merry-bat-646, 2026-12-11): identity witness landed on the single-module fold

- The EXECUTED caller-witness shape is IMPOSSIBLE for owner-vs-caller identity: the caller
  module cannot bind both homonyms (ambiguous import, by design) and cannot see the OWNER's
  constructors (the derived-package flattening resolves constructor VALUES in the caller's
  imports -- measured: ClosureDiagnostics "undefined variable 'IdentityAlpha'"). The hermetic
  multi-module manifest renders nothing at this seam (measured: emitted 0 file(s) -- the route's
  hermetic-text arm answered from an empty emission), so the row uses the PROVEN single-module
  fold: fixtures nullary_identity_a/b/owner are TREE modules; the caller is an inline fixture
  module (nullary_identity_probe) importing B's sum and owner's fn; the oracle is the CALLER'S
  EMITTED Rust -- includes A's arms (NullaryIdentitySum::IdentityAlpha/IdentityBeta), excludes
  B's (IdentityGamma/IdentityDelta). Same instrument that carries the green RustCapability and
  same-module rows.
- Fixture-source law (measured): an inline fixture fn MUST carry its return annotation
  ("expected return type annotation (-> Type)") -- a parse error there reads as
  `did-not-hold refused=[ParseError ...]` on the row, NOT as a harness refusal.
- Binary law (measured twice): after ANY src/ change rebuild AND install at
  <worktree>/target/release/gunbc before `gunbc test` -- the checker refuses StaleBinary by
  build-slice digest (fresh mirror edits change the checkout's build slice under a
  not-yet-reinstalled binary).
- -r6 probe (notes/probe_prep_r7.py) drops the census stamp at the call site and restores the
  reader's name-repair hop (`_ => type_reference_declaration_ref(...)`): the fold's caller env
  binds NullaryIdentitySum to B, so the synthesized item emits B's arms and ONLY the identity
  row flips to DNH.
