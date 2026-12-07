# HANDOFF — PR 2, nullary row (nullary-inhabitants-is-compiler-generated)

Stacked on PR 1 (gunb-ai/gunbc#17567, branch `nullary-equality-row-redirect`, head `a24cf91d45c`).
PR 1 delivered the shared realization pass with **equality as its first row** (eager, per-module, one
item per key; `RealizeRow::EqualityRow`, `RealizeScope { module_name, entry, pool_roots, env }`). PR 1 is
GREEN/ready/mergeable; its red-control probe `80a3de809ac` is preserved in the PR 1 body. **Do not request
acceptance on PR 1.** Acceptance is requested only after PR 2 lands.

This PR 2 adds the **nullary row** so `v2.std.node_reflection.coproduct_nullary_inhabitants<T>` is answered
by the compiler from T's resolved declaration, and the interpreter's Rust handler is deleted.

## Build & regenerate (rules)
- Own binary: `CARGO_TARGET_DIR=$HOME/.worktrees/gunbc/<session>-target` (do NOT use root-owned `/cargo-target`).
- After any `.dag` edit, regenerate with heal (NEVER hand-edit generated `src/v1/stage0/src/*.rs` mirrors):
  `./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair`
  (~45 min; report at `target/heal-check/run.*/report.txt`, expect `FixedPoint mirrors=179 artifacts=11 findings=0`).
- The red tree needs a seed binary at `./target/release/gunbc` BEFORE heal_repair will spawn a candidate
  (`cp <a working gunbc binary> <red worktree>/target/release/gunbc`).
- Claims: `GITHUB_SHA=$(git rev-parse HEAD) ./target/release/gunbc test //test/claim/<name>:all` (no `--source-root`).
- v2 native: `gunbc test //v2/...:label` (no `--source-root`, `GITHUB_SHA` = worktree commit).
- Clippy: `CARGO_TARGET_DIR=<own> CTRL_BUILD_WRAP_CARGO=0 /opt/cargo/bin/cargo clippy --all-targets -- -D warnings`.
  Baseline has 2 PRE-EXISTING `-D` errors NOT yours: `parsed_dag_file.rs:157` (`std::eprintln` disallowed),
  `v1_interpreter.rs:23312` (needless `as_bytes`). You must add ZERO new lints on your written lines.

## Locked design decisions (manager rulings — do NOT re-litigate)
- The nullary row is the EXISTING `RealizeRow::TypeArgumentRow` variant — author its arm. Do NOT add a new
  row kind; do NOT widen `Synthesized` to `List<Node>`.
- **Key on T's `DeclarationRef`** (manager (ii)): the callee (`coproduct_nullary_inhabitants`) is fixed for
  this row's call sites, so the callee ref carries no information; T is what varies and what dedup needs —
  same as the equality row (key = T). Carry ONLY T. `TypeArgumentRow { key: DeclarationRef }` already exists;
  populate `key` with T's resolved `DeclarationRef` and dedup keys per (module, T). (No need to also thread
  the callee ref.)
- **Nameability is spelling, not privacy** (manager (i)): on main, `.dag` types and their arms carry no
  visibility modifier (no `pub type` under dag/std; RustCapability at `dag/extdeps/languages/rust/capabilities.dag`,
  UriScheme at `dag/extdeps/uri.dag`). So privacy is not the gate — spelling is. **Build the synthesized list
  from the resolved DECLARATION IDENTITY of each arm, never from the caller's lexical import scope**, so a
  caller that only *infers* T (and never imports it) still gets correct nodes. The cross-module callers
  (RustCapability, UriScheme) are the TEST: run them through BOTH the interpreter AND the Rust emitter.
  If the emitter cannot spell an arm from the calling module, that is a **located refusal at synthesis** —
  STOP and report to the manager. It must NOT move the item into the declaring module on its own initiative.

## Key facts (rev a24cf91d45c)
Declaration: `src/v2/std/node_reflection.dag:64`
`fn coproduct_nullary_inhabitants<T>(type_name: Symbol, discriminant_of: fn(T) -> Symbol) -> Outcome<List<T>> { coproduct_nullary_inhabitants(...) }` — body is a self-call (host seam). Keep this signature; callers keep their call sites.

T is statically readable at a call `coproduct_nullary_inhabitants(type_name: ^X, discriminant_of: f)`:
**T = the FIRST PARAMETER TYPE of `f`** (`f : fn(T) -> Symbol`). `type_name` is a Symbol literal `^X`; compare
its lexeme to T's declaration name for the disagreement refusal.

Nullary constructor VALUE AST (crux, de-risked): there is no dedicated Constructor `ExprData`; a nullary arm
is an ordinary bare-name node resolving to the coproduct **unit variant** — emitter `v1_compiler_emit_rust.rs`
`rust_variant_path(parent, name)` -> `Parent::Arm`; interpreter -> `Value::Variant { type_name, variant_name, fields: [] }`.
Same path any `.dag` uses for `Absent`/`Empty`. Build each arm node from the arm's resolved declaration identity.

Driver runs pre-body-inference: `typecheck_module_demanded` (04_infer.dag:22753) calls
`compiler_realized_synthesized_items(items: realized_items, module_name, env)` at 04_infer.dag:22831; the
returned synthesized items merge into the module BEFORE its context is built (so they are inferred, interpreted
and emitted as ordinary declarations). `realized_items` are the module's declarations WITH bodies → the driver
can statically walk bodies for call sites.

Item builder template: `equality_synthetic_fn(module_name, name, params, return_type, body)` (04_infer.dag:22724);
`equality_synthetic_type` (22719); `equality_synthetic_span` (22715); synthesis-scope `equality_synthesis_scope(env, module_name)` (22578).
Refusal node: `make_error_node(diagnostic: <CompilerDiagnostic at the call span>, module_name)`.
Redirect template: the equality redirect at 04_infer.dag:12796-12808 builds
`ExprCall { call_semantics: Present { PlainCallSemantics { SourceDeclarationCall { owner_module_path, decl_name } } } }`.

## Build order (keep the self-host whole — open PR 2 ONLY when complete + green)
1. `compiler_realized_synthesized_items` (04_infer.dag:22492): besides the equality keys, walk `items` bodies,
   find `ExprCall` nodes whose callee resolves to `v2.std.node_reflection.coproduct_nullary_inhabitants`; for
   each read the `discriminant_of` arg → resolve `f` in `env` → its first param type T; **dedup by resolved T**;
   emit one `TypeArgumentRow { key: <T's DeclarationRef> }` per distinct T. (Equality keys stay as they are.)
2. Author `synthesize_realization`'s `TypeArgumentRow { key }` arm (currently returns "pending author" at
   04_infer.dag:22573): resolve T's declaration from `scope.env`; LOCATED `Refused` (compile-time, at synthesis)
   for: `T.connective != Disj` ("not a closed coproduct"); any arm not nullary ("payload arm is not nullary");
   `type_name` literal disagreeing with T's name ("requested type does not match typed discriminator"). On
   success build
   `fn coproduct_nullary_inhabitants_<T>(type_name: Symbol, discriminant_of: fn(T)->Symbol) -> Outcome<List<T>> { Outcome.Accepted { value: [<T::Arm1>, <T::Arm2>, ... in DECLARATION order], diagnostics: [] } }`
   via `equality_synthetic_fn`; each arm node built from the arm's resolved declaration identity (NOT caller
   lexical scope). Return `Synthesized { item, realized_ref }`. Item lives in the CALLING module, dedup per (module, T).
3. Redirect in the checker: in `infer_expr`'s `ExprCall` arm, when the callee resolves to
   `v2.std.node_reflection.coproduct_nullary_inhabitants`, rewrite to an ordinary `ExprCall` to
   `coproduct_nullary_inhabitants_<T>` in the CALLING module (`SourceDeclarationCall { owner_module_path: <calling module>, decl_name: "coproduct_nullary_inhabitants_<T>" }`),
   mirroring 04_infer.dag:12796. On a statically-known bad T, raise the located refusal as `make_error_node` at
   the call span (same three refusals as step 2). Never add a node field. The redirect target name must match
   EXACTLY what the driver registers (incl. module path).
4. heal_repair to FixedPoint (~45 min). Confirm the production caller still green: `refusal_reason_ownership_join`
   (T = `ResolveRefusalReason`) via its claim route; assert the realized list equals its nullary arms.
5. THEN delete + heal again:
   - `eval_coproduct_nullary_inhabitants` (`src/v1/stage0/src/coproduct_reflection.rs:1416`) + helpers with no
     other caller (verify each: `typed_nullary_coproduct_item_from_call`, `visible_coproduct_declaration_from_syntax_node`,
     `nullary_coproduct_variant_value`, `discriminant_symbol`, `outcome_accepted_list`, `outcome_rejected_value`).
   - the v4_bridge arm: `src/v1/stage0/src/v1_interpreter.rs:13022-13023`
     (`arm "v4_bridge.coproduct_nullary_inhabitants" { "coproduct_nullary_inhabitants" } => ... eval_coproduct_nullary_inhabitants`).
   - the generated dispatch entry: `src/v1/stage0/src/v1_interpreter_dispatch_generated.rs:466,473`
     (REGENERATE via heal, do not hand-edit) + the enum variant `V4BridgeCoproductNullaryInhabitants`.
   - the primitive-surface arm: `dag/gunbc/v1/v1_interpreter_primitive_surface.dag:1525`
     (`InterpreterPrimitiveArmId { identity: "v4_bridge.coproduct_nullary_inhabitants" }`).
6. Update/remove the three metadata references that still name the deleted handler (replacement_migration):
   - `src/v2/compiler/effect_demand.dag:1138` — the `SeamStanding` record for `coproduct_nullary_inhabitants`
     (seam_module `v2.std.node_query`) is no longer a seam.
   - `dag/gunbc/primitive_egress/dispositions_collection.dag:65` — the `evidence_row` (says "realized by
     coproduct_reflection::eval_coproduct_nullary_inhabitants" — now compiler-synthesized).
   - `dag/gunbc/fleet/fleet_converge_workflow.dag:699` — the comment.
7. Witnesses:
   (a) NEW compile fixture `gunbc.instruments.multi_module_compile_fixture` on the **interpreter route** with
       REWRITTEN refusal claims (map old identity → new; run GREEN and RED). These are named in the node's
       red_control so they MUST be OBSERVED on head, NEVER listed unobserved:
       - `v2.test.claim.manual.coproduct_reflection_conformance:witness_nullary_reflection_rejects_requested_a_with_context_b`
         (type_name `^NullaryReflectionRequestedA` vs T=NullaryReflectionContextB → disagreement refusal).
       - `v2.test.claim.manual.coproduct_reflection_conformance:witness_connective_nullary_inhabitants_fail_closed`
         (Connective has a payload-carrying arm → payload refusal).
   (b) NEW caller-parity witness (interpreter route): for EVERY concrete-T call site, assert the realized list
       equals T's nullary arms in DECLARATION ORDER written out as literal data; run on main `6c7405c6ef8` AND
       head, identical by identity. T set + provenance (run this exact grep at your base and paste output):
       `grep -rnE 'coproduct_nullary_inhabitants\(' src/v2/ dag/ | grep -vE 'declaration:|evidence_row|computation:|located:|next:|// '`
       Concrete T's found: `ResolveRefusalReason` (`dag/gunbc/refusal_reason_ownership_join.dag:206`, production);
       `Behavior`, `RustCapability`, `UriScheme` (conformance witness, Accepted cases); the generic_wrapper
       fixture T (`src/v2/test/fixture/coproduct_reflection_generic_wrapper.dag:10`);
       `fleet_converge_roster_closed_sum_witness`'s T (`dag/test/claim/fleet/fleet_converge_roster_closed_sum_witness.dag:358,392`).
       **STATE that a text search is not proof of absence.** For fleet_converge_roster_closed_sum: try a route
       that OBSERVES it first; only list it unobserved if truly unobservable, with the named cause.
   (c) UNOBSERVED list (both trees, with named causes): the conformance witness's Accepted rows (they MOVE into
       (b)); plus fleet_converge_roster_closed_sum only if (b) cannot observe it.
8. Red probe: ONE commit off PR 2 head that breaks the nullary route (drop an arm from a synthesized list, or
   remove one located refusal) on branch `red-control/nullary-inhabitants-is-compiler-generated` (REPOINTS the
   ref; PR-1's red `80a3de809ac` is already preserved in PR 1's body). It must turn RED through (a) the
   compile-fixture refusal claim AND/OR (b) a caller-parity row getting a different list. Report `red_at`,
   `red_base`, `green_at`, the witness module and fn, and the verdict lines. Heal FixedPoint. No new clippy lint.
9. `dashboard-ops work-item request-acceptance nullary-inhabitants-is-compiler-generated --evidence "<...>" --pr <url>`
   with the PR, the before/after comparisons, the red/green pair, clippy, and the run-time change.

## Stop-and-report blockers (do NOT fake or work around)
- If the emitter cannot spell an arm from the calling module (cross-module T), that is a located refusal at
  synthesis — STOP and report to keen-otter-775; do NOT move the item into the declaring module on your own.
- If emit and interpreter disagree on the constructor-value list, STOP and report.
- If demand coordination fails (the redirect's target name ≠ what the driver registers), STOP and report.

## Coordination
- quiet-crane-536 will merge #17567 then build their `ArgumentFreeRow` on it; they add `program_source_closure:
  List<String>` to `RealizeScope` (name agreed). The `RealizeScope` construction line (04_infer.dag:22493) is the
  agreed three-way merge point; per-row key enumeration stays in each row. Your nullary work touches the
  `TypeArgumentRow` arm + the driver's nullary enumeration — do not collide with `EqualityRow`/`ArgumentFreeRow`.
- Do NOT merge; the operator lands PRs.

---

## APPENDED (loyal-boar-811) — continuation map after PR 1 fix, @ fb5e110094c

PR 1 fix is DONE and pushed (head fb5e110094c): 04_infer.dag derived-equality redirect now uses
`name_span: equality_synthetic_span(module_name: eq_fn.module_path, name: eq_fn.decl_name)`; the
generated v1_compiler_infer.rs mirror is regenerated (heal to FixedPoint). Executed RED @ a24cf91d45c
(`==(a, b)` / `not !=(a, b)`) vs GREEN @ head (`equality_derived_deq_route_wrap(a, b)`), and the four
equality claims hold by identity. `nullary-row-pr2` branch is still at fb5e110094c (no PR 2 code yet —
committed nothing beyond PR 1, per manager). This section is the ready-to-execute PR 2 map so a fresh
worker does not re-derive.

STATE / BINARIES: fixed gunbc (head mirror, sha256 f9663621) built via
`CARGO_TARGET_DIR=$HOME/.worktrees/gunbc/loyal-boar-811-target cargo build --release --bin gunbc`;
buggy a24cf91 mirror binary kept at /tmp/gunbc_buggy_a24cf91. Heal cmd:
`./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair`
(~45 min to FixedPoint, single-file drift expected on the file you edit). Claims:
`GITHUB_SHA=$(git rev-parse HEAD) $BIN test //test/claim/<name>:all` (dag) or
`$BIN test //v2/...:<label>` (v2, NO --source-root). Rebase PR 2 onto main ONLY when #17567 merges;
until then it stacks on fb5e110094c (== a24cf91d45c + the fix commit).

CONFIRMED READY (realization pass, src/v1/04_infer.dag) — the seam exists, nothing re-derived needed:
- compiler_realized_synthesized_items @22502: rows = concat(equality_rows, compiler_realization_rows());
  flat_map synthesize_realization -> [item]; refused rows -> located compile refusal.
- RealizeRow @22532 has TypeArgumentRow{key:DeclarationRef}; synthesize_realization @22569 routes its arm
  to Refused{...pending author} @22583; compiler_realization_rows() @22562 returns []. RealizeScope @22551
  = {module_name:String, entry:String, pool_roots:List<String>, env:TypeEnv}.
- Builders: equality_synthetic_fn @22746 (fn with params/return_type/body), equality_synthetic_type @22731,
  equality_synthetic_span(m,name) @22727 -> SourceSpan{file:"<derived:"+m+">",start:0,end:len}, equality_synth_param @22721,
  make_named_expr_node @00_core:1372, make_variant_node @00_core:1658, make_expr_node @00_core:1358,
  SourceDeclarationCall{owner_module_path,decl_name} redirect shape @04_infer 12798-12807 (the eq redirect).

REMAINING WORK (handoff build order):
1. Driver @22502: walk `items` bodies for ExprCall whose callee resolves to
   v2.std.node_reflection.coproduct_nullary_inhabitants; T = that fn's discriminant_of first-param type
   resolved in env; DEDUP by T's DeclarationRef; emit TypeArgumentRow{key}. (PR 1 collects equality_rows
   here already — add alongside, do not collide.)
2. synthesize_realization TypeArgumentRow arm @22583: resolve T decl from scope.env; three LOCATED refusals
   (connective != Disj / any non-nullary payload arm / reflected-type-name disagreement) on the requesting
   call's span; else build the list fn.
3. MISSING TEMPLATE (feasibility crux): the body must be
   `Outcome.Accepted{value:[ per-arm Variant{type_name:reflected_t, variant_name:label, fields:[]}, ... in
   DECL ORDER ], diagnostics:[]}` built from each arm's RESOLVED DECLARATION IDENTITY (RULING (i): never the
   caller's import scope). equality_synth_body @22810 returns [] — there is NO equality analogue for the
   nested List/Variant/Outcome.Accepted ExprData construction. ExprData variants live in 00_core.dag:289+
   (NoExprData @290 and the rest — enumerate them to find the record-literal / list-literal / variant-value
   cases and build the body with make_expr_node/make_variant_node). Verify which ExprData cases the
   interpreter + Rust emitter actually consume for a list-of-records-of-enum-values so the emitted module
   compiles.
4. Redirect @infer_expr ExprCall arm ~11653: if callee resolves to coproduct_nullary_inhabitants, rewrite
   to coproduct_nullary_inhabitants_<Tsnake> in the CALLING module via SourceDeclarationCall +
   equality_synthetic_span name span (exactly like the eq redirect — synthetic span, expression span kept
   for diagnostics). GENERIC-T RULING (manager msg_abdb3e88): a call whose T is a TYPE PARAMETER (not a
   concrete declaration) is a LOCATED COMPILE REFUSAL at the call, naming T as unresolved at the call site
   — do NOT home the item in the declaring module (per-module would emit a list fn for every all-nullary
   coproduct; only consumer today is test/fixture/coproduct_reflection_generic_wrapper.dag).
5. heal_repair to FixedPoint.
6. DELETE handler: coproduct_reflection.rs eval_coproduct_nullary_inhabitants @1416 + helpers
   typed_nullary_coproduct_item_from_call @1301, visible_coproduct_declaration_from_syntax_node @1389,
   nullary_coproduct_variant_value @1279, discriminant_symbol @1465, outcome_accepted_list @1475,
   outcome_rejected_value @1489; v4_bridge arm v1_interpreter.rs:13022-13023; dispatch generated
   v1_interpreter_dispatch_generated.rs:466,473 + enum V4BridgeCoproductNullaryInhabitants; primitive-surface
   arm v1_interpreter_primitive_surface.dag:1525. RE-HEAL after deletion.
7. Metadata naming the deleted handler: effect_demand.dag:1138, dispositions_collection.dag:65,
   fleet_converge_workflow.dag:699, and dag/test/claim/v1_interpreter_primitive_surface_witness.dag:75
   (asserts the surface row exists — update with the deletion).
8. Witnesses (multi_module_compile_fixture is names-only, so interpreter-route green/red only; it never
   builds a call node or reads source text): rewrite witness_nullary_reflection_rejects_requested_a_with_context_b
   and the payload-arm refusal as refusal claims (list old->new, green+red); rewrite generic_wrapper claim as
   refusal (per generic-T ruling); caller-parity per concrete T; cross-module emitter coverage via a DIRECT
   call at T=RustCapability from a caller module. CONCRETE-T CALL SITES at a24cf91d45c:
   ResolveRefusalReason (prod, dag/.../refusal_reason_ownership_join.dag:206), Behavior, Connective,
   RustCapability (conformance), UriScheme, plus fleet roster. **UriScheme IS NOT ACTUALLY NULLARY** — it
   uses coproduct_arm_keys_at, not nullary reflection; do not build its witness assuming nullary arms.
   Grep for the full set: `git grep -n coproduct_nullary_inhabitants <rev> -- dag src/v2` (a text search is
   not proof of absence — record the command + revision, never claim it proves no callers exist).
9. Red probe: one commit off green head breaking the nullary route (drop an arm / remove a refusal), push to
   red-control/nullary-inhabitants-is-compiler-generated, executed red via the node's witness; report
   red_at/red_base/green_at/probe_ref + witness module/fn + both verdict lines.
10. clippy --all-targets -- -D warnings (pre-existing -D NOT yours: parsed_dag_file.rs:157 std::eprintln,
    v1_interpreter.rs:23312 needless as_bytes). Then open PR + request-acceptance: claim-by-identity table
    (main vs head incl rewritten refusal claims old->new), deletions + git grep + revision, cost before/after.

STOP-AND-REPORT (RULING (i)): if the Rust emitter cannot spell a synthesized arm from a cross-module caller,
STOP and report to keen-otter-775.

NOT-VERIFIED / FRONTIER (do not call these verified): end-to-end Python-text emit for the equality fix was
executed only at the `gunbc compile --target python` CLI door, not in a claim (the per-target Python/Go
emit-check door at claim level is the named frontier; multi_module_compile_fixture is names-only so cannot
assert emitted callee text). The `native_route_refuses_a_demanded_kernel_callable_intrinsic_the_host_binds`
recurring_failure_mode (bare `discriminant` in the native resolver) is why the model_core Python native route
stays red — leave it; the fix belongs to primitive layers 3-5.
