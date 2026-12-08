# Handoff — nullary-equality-row-redirect (part of nullary-inhabitants-is-compiler-generated, gunbc.plans.interpreter_back_doors layer 1)

Branch: `nullary-equality-row-redirect` (pushed to origin). Head `4454129c18e`.
Base: `3e8a88ce05d` (the shared realization-pass foundation, itself on main `6c7405c6ef8`, which contains layer-0 #17517).

## What is DONE, validated, committed
1. **Checker redirect** (`src/v1/04_infer.dag` ~12785): when `eq_admission.derived` is `Present`
   (only Eq/Ne reach it — verified the Eq/Ne path is the SOLE producer of `derived`), the binop
   node is replaced with an ORDINARY positional `ExprCall` to `equality_derived_<T>`, keyed by
   `SourceDeclarationCall{owner_module_path, decl_name}` in `call_semantics`; `Ne` is wrapped in
   `ExprUnaryOp{Not}`. eval resolves it via the qualified recorded target (`v1_interpreter.rs:391`
   `recorded_target_fn`); emit via the same target — both run an ordinary function.
2. **Deleted the eval intercept**: `derived_equality_call` (fn), the `(Eq|Ne, Some(fn))` arm in the
   `ExprBinOp` eval arm (now `{ op, .. }` → `_ => eval_binop`), and the `ExprBinOp{derived}` purity-
   census arm (`DemandShareReach`) — the redirected `ExprCall` is covered by the ordinary call census.
3. **Deleted the emitter derived branch**: `emit_typed_bin_op`'s `else if derived != none && (Eq|Ne)`
   branch (05_emit_rust.dag) and its `derived` param + the call-site destructure (13560).
4. **Removed `ExprBinOp.derived`** from the `ExprBinOp` node variant (00_core.dag:303) and all its
   sites (02_parse:5535,6292; 04_infer:21787,21801,22645; 04_resolve:1206,1210). `EqualityAdmission`
   (the checker decision record, 04_infer:4576/4779) KEEPS its `derived` — it feeds the redirect.
5. **Regenerated to FixedPoint** (`heal_repair`, gen1; report `target/heal-check/run.*/report.txt`:
   "heal-repair: fixed point at generation 2 / heal-check: FixedPoint mirrors=179 artifacts=11").
   5 mirrors changed: v1_std_core.rs, v1_compiler_emit_rust.rs, v1_compiler_infer.rs,
   v1_compiler_infer_resolve.rs, v1_compiler_parse.rs.
6. **AFTER binary builds clean** with `-D warnings`: `target/release/gunbc` = `4454129c18e`.

## BEFORE / AFTER by claim identity (interpreter route, `gunbc test //test/claim/...:all`, GITHUB_SHA=<head>)
- BEFORE = private binary `6c7405c6ef8` (main-only), logs `/tmp/baseline/*`, snapshots `/tmp/before_equality/*`.
- AFTER  = head binary `4454129c18e`, logs `/tmp/after_equality/*.log`.
- `host_standup_assimilation_deduction_witness` — 13 held — **IDENTICAL by identity**.
- `optional_equality_by_representation` — 2 unobserved (pre-existing ClosureDiagnostics: std.optional
  not resolvable in closure) — **IDENTICAL by identity**.
- `fn_equality_bound_witness` — 5 held / 2 did-not-hold (the 2 are PRE-EXISTING red on main) — **IDENTICAL by identity**.
- `self_host_equality_admission_witness` — BEFORE 80 held / 0 did-not-hold; AFTER **79 held / 1 DID NOT HOLD**:
  `a_planned_equality_call_has_its_definition_in_the_emitted_module` (dag/test/claim/self_host_equality_admission_witness.dag:359).

## THE ONE RED (needs fixing — real, not obsolete)
`a_planned_equality_call_has_its_definition_in_the_emitted_module` is an EMIT-route check
(`compile_dag_rust_emit_check`) on `type DeqRouteWrap { n: Node }; fn same(a,b)=a==b`. It asserts the
emitted Rust contains BOTH `"equality_derived_deq_route_wrap(a.clone(), b.clone())"` (the call) AND
`"fn equality_derived_deq_route_wrap("` (the definition). It HELD on main and DID NOT HOLD on head
(outcome=Fail, eval_steps=7). Hypothesis: after deleting the emitter's `ExprBinOp.derived` read, the
synthesized `equality_derived_<T>` definition is no longer PULLED INTO the emitted module by the
redirected `ExprCall`. The CALL side is likely fine (ordinary call emitter is well-tested); the
DEFINITION side is the suspect (dependency-resolution of a synthesized fn reached only via the
redirected call target).

### NEXT COMMANDS to diagnose/fix
1. Determine WHICH must-contain string is absent (call vs definition) — run the two substrings as
   separate `compile_dag_rust_emit_check` calls on that one source, or emit the module and grep
   `src/test_claim_deq_route_node_probe.rs` for `fn equality_derived_deq_route_wrap(`.
2. If the definition is absent: the emitter's dependency/reachability scan must ADD a declaration
   reached by an `ExprCall{call_semantics=SourceDeclarationCall{equality_derived_<T>}}` — i.e. ensure
   the synthesized fns in `items` are emitted when referenced by a redirected call. Compare against
   how the deleted emitter derived branch registered the definition (git show 9c50c12851a^:src/v1/05_emit_rust.dag,
   the branch at ~17312-17350) — the fix is to make the ordinary call path pull the definition the
   way that branch did, WITHOUT re-introducing the `derived` field (the redirect's call target is the key).
3. Re-run the regen (`heal_repair`, ~46 min) after any 04_infer/05_emit edit, then re-run the 4 equality
   claims; confirm self_host is back to 80 held and the other 3 stay identical by identity.

## STILL REQUIRED for the (B) PR (not started; each needs a regen)
- **(A) equality as a ROW of the pass** (manager msg_32a5acfd / msg_b8fd7814): delete the direct
  `equality_synthesized_items` call at the merge site and route it through `compiler_realized_synthesized_items`
  via `compiler_realization_rows()` + `synthesize_realization`. DESIGN QUESTION FOR MANAGER: the pass's
  `RealizeOutcome.Synthesized{item: Node}` is SINGLE-item, but equality synthesis is MODULE-BULK (it
  emits one `equality_derived_<T>` per eligible type in a module) and is NOT gated on a single resolved
  callee. Either `Synthesized` must carry `List<Node>`, or equality needs a distinct row kind returning
  a list, and the per-callee resolved-gate does not apply to it. Needs a schema ruling before implementing.
- **(B) executed red control** (manager msg_32a5acfd): a one-change probe off head that disables the
  redirect (force the `Absent` branch in 04_infer.dag:12785) → an equality claim flips to did-not-hold;
  push to `red-control/nullary-inhabitants-is-compiler-generated`. Because the redirect lives in
  generated code, this probe needs one more `heal_repair` regen. Report red_at/green_at/red_base/probe_ref,
  witness module+function, verdict lines both commits.
- clippy `--all-targets -- -D warnings`: run in progress (`/tmp/clippy-after.log`); confirm no lint on my lines.
- Open PR naming intention gunbc.plans.interpreter_back_doors + this work item; body = "part of
  nullary-inhabitants-is-compiler-generated (gunbc.plans.interpreter_back_doors layer 1): the shared
  realization pass, equality as its first row", naming quiet-crane-536's ArgumentFreeRow as next consumer.
  Do NOT request acceptance on (B); acceptance is when the nullary PR lands.

## Coordination state
- quiet-crane-536 holds all their 04_infer.dag hunks (RealizeScope `program_source_closure` field +
  entry/pool_roots threading + their ArgumentFreeRow + arm) until this equality PR hits FixedPoint and
  they merge it. Their host work (program_source_closure in cli_run.rs) is independent. They add the
  RealizeScope field in THEIR commit (not mine — no unpopulated field in my PR).
- valiant-gull-642 (#17528 host-seams-realize-by-identity) touches 05_emit_rust.dag emit_fn_def/
  emit_typed_call_expr + eval_transform_node — DISJOINT from my edits (I did NOT touch emit_fn_def;
  my eval work is in hand-written v1_interpreter.rs, not eval_transform_node). Sequence, don't merge two rewrites.

## Commands (verbatim, for the resumer)
- Build AFTER: `CARGO_TARGET_DIR=target CTRL_BUILD_WRAP_CARGO=0 /opt/cargo/bin/cargo build --release -p v1-compiler --bin gunbc`
- Regen after .dag edit: `./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair` (report at `target/heal-check/run.*/report.txt`, expect "FixedPoint mirrors=179")
- Claims: `GITHUB_SHA=$(git rev-parse HEAD) ./target/release/gunbc test //test/claim/<x>:all`
- Clippy: `CARGO_TARGET_DIR=target CTRL_BUILD_WRAP_CARGO=0 /opt/cargo/bin/cargo clippy --all-targets -- -D warnings`

# PR 2 — THE NULLARY ROW (continuation, merry-bat-646, final state)

Branch `nullary-inhabitants-row-pr2` @ origin. Stacked on main (PR 1 merged 3a25714b64b; merged main 3bf381baa6b at ba08fc6c1a5). Green head for evidence: 163ab302d19; final doc-only commits after it change no behavior (roadmap red_control text, this section).

## Build/claims/heal that WORK here
- Build: `touch src/v1/stage0/build.rs && RUSTC_WRAPPER= CARGO_TARGET_DIR=$HOME/.worktrees/gunbc/merry-bat-646-target cargo build --release --bin gunbc` then copy newest `release/deps/gunbc-*` to `target/release/gunbc`. Rebuild BEFORE heal after any merge (fleet note: stale generator deletes fresh main's generated content). NEVER `pkill -f "gunbc test"` (kills own container); only `pkill -9 -x gunbc`.
- Heal: `env GITHUB_SHA=$(git rev-parse HEAD) ./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair` (~30-45 min; report `target/heal-check/run.*/report.txt` FixedPoint mirrors=180 artifacts=11). Commit ONLY heal's bytes for generated files.
- Claims: `env GITHUB_SHA=<rev> ./target/release/gunbc test //test/claim/<mod>:<fn|all>` (dag claims under dag/, no --source-root). Fleet `:all` never completes here (machine SIGKILL ~90min, both trees): run singles, <=2 parallel (OOM at 5).

## FINAL measured state
- Checker row: src/v1/04_infer.dag `compiler_realized_synthesized_items` row 2 + nullary_* helpers; `nullary_concretize` carries Resolved inference + stamps leaf resolutions (NoConnective) from the CALLING env — emitter renders only what `inferred` carries (fabricates otherwise; handback sites in PR body, notes/handback_emitter_fallbacks.md untracked).
- Emission verified by dump (target/probedump/out3/src/v1/stage0/src/nullary_row_probe.rs:27): `pub fn coproduct_nullary_inhabitants__rust_capability(type_name: std::string::String, discriminant_of: impl Fn(RustCapability) -> std::string::String + Clone) -> Rc<Outcome<Rc<Vec<RustCapability>>>>` + 16 cross-module arms + redirected call. Emit-check witnesses assert this text (double-underscore name, impl Fn, Vec<RustCapability>, excludes `-> ()`).
- `//test/claim/nullary_row_realization_witness:all` = 12/12 HELD at 163ab302d19 (/tmp/m_nullary.log, 51 min) incl node-named witness_nullary_reflection_rejects_requested_a_with_context_b, witness_connective_nullary_inhabitants_fail_closed, witness_nullary_row_refuses_a_payload_bearing_sum.
- Red control EXECUTED: probe 528279d678e (parent 163ab302d19, branch red-control/nullary-inhabitants-is-compiler-generated; removes payload-arm detection AND type_name-mismatch refusal, dag+mirror identically) — the 3 witnesses DID-NOT-HOLD outcome=Fail (/tmp/probe_run3.log); all HELD at head. Notes/probe_prep.sh reproduces the probe edits.
- Join 11/11 HELD (/tmp/m_join.log 34s); surface 19 held/1 did-not-hold (`free_call_carries_no_shadowed_spelling`, identical fail on main 3bf381baa6b). Clippy head vs main: identical 9-site lint set, zero on written lines (/tmp/m_clippy.log, /tmp/before_clippy.log).
- Fleet roster witness: main baseline `witness_value_level_enumeration_covers_the_all_nullary_nested_sum` UNOBSERVED RuntimeError "typed discriminator argument missing"; at head: dispatch_mode_options/nested_arm_entries/planted_roster_missing HELD (+ p2 batch in /tmp/m_fleet_p2.status — fill PR body from it).
- Conformance v2-native lane: refused positive_population_empty at head; per-claim native >15min — documented, not verified.

## Queue
Fleet p2 singles -> fill notes/pr_body_full.md AFTER line -> `gh pr create --repo gunb-ai/gunbc --base main --head nullary-inhabitants-row-pr2` (body = notes/pr_body_full.md; names intention gunbc.plans.interpreter_back_doors + work item) -> evidence comment (verdict lines) -> `dashboard-ops work-item request-acceptance nullary-inhabitants-is-compiler-generated --evidence ... --pr <url>` -> message parent (PR, before/after by claim identity, red/green pair red_at 528279d678e / green_at 163ab302d19 / red_base 163ab302d19 / probe_ref origin/red-control/..., clippy, cost change). Do NOT merge.
