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

# PR 2 — THE NULLARY ROW (continuation, merry-bat-646, latest)

Branch `nullary-inhabitants-row-pr2` (upstream origin, set-upstream fixed). PR 1 merged as 3a25714b64b; branch rebased onto main.

## Build/claims that WORK here (the old commands above get StaleBinary)
- Build: `touch src/v1/stage0/build.rs && RUSTC_WRAPPER= CARGO_TARGET_DIR=$HOME/.worktrees/gunbc/merry-bat-646-target cargo build --release --bin gunbc` then `B=$(ls -t $HOME/.worktrees/gunbc/merry-bat-646-target/release/deps/gunbc-* | grep -v '\.d$' | head -1) && cp "$B" target/release/gunbc`. NEVER kill with `pkill -f "gunbc test"` (matches own cmdline, kills the container); only `pkill -9 -x gunbc`.
- Heal: `env GITHUB_SHA=$(git rev-parse HEAD) ./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair` (~40 min, report `target/heal-check/run.*/report.txt` must say FixedPoint mirrors=179).
- Claims: `env GITHUB_SHA=$(git rev-parse HEAD) ./target/release/gunbc test //test/claim/<mod>:all` (~20-30 min each; run one at a time).

## STATE (measured)
- Checker row: src/v1/04_infer.dag `compiler_realized_synthesized_items` row 2 + nullary_* helpers (~22600+). `nullary_concretize` now CARRIES the Resolved inference and STAMPS leaf resolutions from the calling env (commits 424489a929b region) — the emitter renders arrow-param results and applied-generic args off `inferred` ONLY (fabricates otherwise; see notes/handback_emitter_fallbacks.md — untracked, PR body carries it).
- Emission VERIFIED (dump target/probedump/out3/src/v1/stage0/src/nullary_row_probe.rs:27): `pub fn coproduct_nullary_inhabitants__rust_capability(type_name: std::string::String, discriminant_of: impl Fn(RustCapability) -> std::string::String + Clone) -> Rc<Outcome<Rc<Vec<RustCapability>>>>`, 16 cross-module arms in body, redirected call emitted.
- Nullary witness `//test/claim/nullary_row_realization_witness:all`: last full run 9 held/3 did-not-hold (the 3 emit-check conjuncts, since fixed+strengthened — RE-RUN pending). 12 claims listed in the module.
- Join witness 11 held at earlier head (was 9+2 unobserved on main); surface witness 19/1 (pre-existing `free_call_carries_no_shadowed_spelling` fail identical on main; my row FIXED `v4_bridge_rows_are_authored_in_roster_rather_than_transcribed`) — BOTH need re-run at final head (checker changed since).
- Clippy: 9 pre-existing lints identical to main (parsed_dag_file.rs:157 eprintln, v1_interpreter.rs:23293 as_bytes etc.); zero on my lines.
- Red control: notes/probe_prep.sh (untracked) removes the payload-arm filter (`filter(v => (v.children |> count) > 0)` -> `filter(v => false)`) in dag+mirror; branch red-control/nullary-inhabitants-is-compiler-generated (stub at 80a3de809 must be force-replaced with one commit off GREEN head). Witnesses: witness_nullary_row_refuses_a_payload_bearing_sum, witness_connective_nullary_inhabitants_fail_closed.
- Queue: heal (running) -> if heal rewrites mirror, commit heal's bytes -> rebuild binary -> nullary 12-claim suite -> surface/join re-runs -> red probe (build its binary from probe tree) -> PR (notes/pr_body_full.md skeleton; include handback sites w/ line numbers; do NOT commit notes/).
- Manager rulings live: generic-T call = located compile refusal (claim witness_nullary_row_refuses_a_type_parameter_type_argument; PR body states dropped capability + trigger); cross-module arms from RESOLVED identity (verified RustCapability 16 values by discriminant readback + UriScheme record refusal); TypeArgumentRow keyed on T's DeclarationRef.
