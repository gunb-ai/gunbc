# HANDOFF — nullary row PR 2 (continued by merry-bat-646)

Spec: stern-cat-329 (first 143 lines, on `handoff/nullary-row-pr2-b` at e9cf01942bf).
Continuation map: loyal-boar-811 (appended there).
This section: merry-bat-646, the implementation state.

## Where it stands (branch `nullary-inhabitants-row-pr2`)

PR 1 (gunb-ai/gunbc#17567) MERGED to main as 3a25714b64b. This branch is rebased onto origin/main;
commits: 77353538395 (checker) + c42f203a663 (witnesses, metadata, deletions).

### DONE (in the branch)
* `src/v1/04_infer.dag` — the nullary row, complete: `RealizeRow` row 2 via the existing
  `TypeArgumentRow { key: DeclarationRef }`; `compiler_nullary_rows` (keys = distinct T refs per module),
  `nullary_synthesize_item` (item homed in the CALLING module, arms from the resolved declaration),
  `nullary_redirect_call` in `infer_expr` (name span via `equality_synthetic_span`),
  `compiler_realized_nullary_refusals` wired into `typecheck_module_demanded`.
  Four located refusals: name-vs-discriminator disagreement, payload arm (TypeMismatch); not-a-coproduct
  (TypeMismatch); T is a type parameter (TypeParameterInValuePosition).
  The seam module `v2.std.node_reflection` is excluded at all three entry points, so the declaration's own
  body call is never a site. Gate: the calling module's env binds `coproduct_nullary_inhabitants`
  (a name gate; the corpus declares that name in exactly ONE module — `git grep -n "^fn coproduct_nullary_inhabitants" <rev>`).
* Deletions: `src/v1/stage0/src/coproduct_reflection.rs` (handler + 8 helpers, 228 lines, now ~1391);
  the `STD_NODE_REFLECTION_BRIDGE_FNS` family arm in `v1_interpreter.rs` + `std_node_reflection_bridge_fn_names`;
  the `v4_bridge.coproduct_nullary_inhabitants` row in `dag/gunbc/v1/v1_interpreter_primitive_surface.dag`.
* Metadata refs updated (three): `src/v2/compiler/effect_demand.dag` SeamStanding row DELETED with the
  reason; `dag/gunbc/primitive_egress/dispositions_collection.dag:65` row rewritten to
  QueryOverAcceptedProduct naming the realization pass; `dag/gunbc/fleet/fleet_converge_workflow.dag`
  comment now points at the moved payload-refusal row. Roadmap `red_control` prose in
  `dag/gunbc/roadmap/roadmap_authority.dag:789` now names the rewritten identities.
* Witnesses: `dag/test/claim/nullary_row_realization_witness.dag` NEW on
  `gunbc.instruments.multi_module_compile_fixture` — 7 rows: the all-nullary control (also the EMITTER
  half: `resolved_rust_functions` must carry `coproduct_nullary_inhabitants_RustCapability`), the four
  refusals, the moved fleet payload refusal, and the conjunction "refuses only what asks for it".
  `src/v2/test/claim/manual/coproduct_reflection_conformance.dag` — added the `std.types { Bool, List }`
  import the module was MISSING (it was red at prepare on main: all 7 rows `refused at prepare`, cause
  `resolve_reason_unbound_symbol ... "List"`), deleted the three rows that now refuse compilation, added
  `witness_nullary_reflection_enumerates_an_imported_named_coproduct` (direct cross-module RustCapability).
  `dag/test/claim/fleet/fleet_converge_roster_closed_sum_witness.dag` — the payload-refusal row moved out
  (the mapping is in the file's comment); the all-nullary nested-sum row stays.
  `dag/test/claim/v1_interpreter_primitive_surface_witness.dag` — `v4_bridge_rows_are_authored...` filter
  fixed (it named `eval_call`/`coproduct_nullary_inhabitants`, both gone) and now asserts the row's ABSENCE.
  `src/v2/test/fixture/coproduct_reflection_generic_wrapper.dag` DELETED (its only consumer was the moved row).

### REMAINING (the order matters)
1. `cargo build --release --bin gunbc` FAILS until the generated dispatch is regenerated:
   `error: unused macro definition: eval_call_bridge__v2_std_node_reflection_arm` in
   `src/v1/stage0/src/v1_interpreter_dispatch_generated.rs:472`. REGENERATE, do not hand-edit:
   `./target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair`
   (takes ~10 min; the long step is `gunbc stage0 emit-generated`). It is NOT gated by StaleBinary, so any
   working binary seeds it — but use a binary built from the CURRENT checkout, or the emitted artifact is
   from an older emitter.
2. Then build, copy to `./target/release/gunbc`, and run the claim selections (below).
3. Red control: one commit off the green head that drops an arm (`nullary_inhabitant_arms` map, or
   delete a refusal branch), pushed to `red-control/nullary-inhabitants-is-compiler-generated`; the
   witness is `test.claim.nullary_row_realization_witness` (rows
   `witness_nullary_row_refuses_a_payload_bearing_sum`, `..._refuses_a_name_that_disagrees...`), executed
   red there and green at the head. Report red_at / red_base / green_at / probe_ref + both verdict lines.
4. clippy: `CARGO_TARGET_DIR=/home/briansrls/.worktrees/gunbc/merry-bat-646-target CTRL_BUILD_WRAP_CARGO=0 /opt/cargo/bin/cargo clippy --all-targets -- -D warnings`.
   Pre-existing on main, not mine: `parsed_dag_file.rs:157` std::eprintln, `v1_interpreter.rs:23312`
   needless as_bytes.
5. Open PR when whole; request acceptance; report to keen-otter-775.

## Concrete-T call-site census (the caller-parity population)

`git grep -n "coproduct_nullary_inhabitants(" <rev> -- dag src/v2 | grep -v "^[^:]*:[0-9]*: *//"`
at 3a25714b64b (main) and at the head. Sites: `dag/gunbc/refusal_reason_ownership_join.dag:206`
(T=ResolveRefusalReason, production, cross-module), `dag/test/claim/fleet/
fleet_converge_roster_closed_sum_witness.dag:358` (T=Srv1RootMutationMode, cross-module),
`src/v2/std/node_reflection.dag:68` (the seam's own body call, excluded by design),
the conformance module's direct calls (T=Behavior cross-module, T=RustCapability cross-module),
`dag/test/claim/nullary_row_realization_witness.dag` (T=RustCapability + FleetConvergeWorkflowMode in
fixture STRINGS, which the grep does not see — they are inside String data). A text search is not a
proof of absence: it cannot see a call reached through an alias, a pipe, or a fixture string.

## Claim selections

```
gunbc test //v2/test/claim/manual/coproduct_reflection_conformance:all
gunbc test //test/claim/nullary_row_realization_witness:all
gunbc test //test/claim/v1_interpreter_primitive_surface_witness:all
gunbc test //test/claim/fleet/fleet_converge_roster_closed_sum_witness:all
gunbc test //test/claim/refusal_reason_ownership_join_witness:all
```
No `--source-root`. `GITHUB_SHA` = the worktree commit. A native run is ~20 min per module.
`gunbc test` REFUSES with `StaleBinary` unless the binary was built from that checkout's Rust: build the
BEFORE binary in a separate worktree+target dir, and the AFTER binary from the head.
Baseline worktree: `/home/briansrls/.worktrees/gunbc/merry-bat-646-baseline` at origin/main;
targets `merry-bat-646-target` (head) and `merry-bat-646-baseline-target` (main).
