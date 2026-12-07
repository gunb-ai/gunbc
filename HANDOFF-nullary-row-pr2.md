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
