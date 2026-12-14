Implements roadmap node **`emitted-shared-types-key-on-declaration-identity`** (planning PR #17938, merged as `5ed0648e466`). Rebased on `origin/main` at `6b596ec1f0c` (#17932); head `868cf359944` (emitter fix) + `5ac3b37e2ff` (its regenerated mirror). Operator decision **"Staff emitter fix"** (escalation `msg_18da8df0`), node `//adhoc-c4e9ec1b-d68`.

## The defect

Since #17663 (`emitted-container-heads-take-full-paths`), the v1 Rust emitter refuses any closure where two modules declare a type with one leaf spelling and the marking rule marks one and declines the other. `build_shared_types` (src/v1/05_emit_rust.dag) collected the leaf name into `SharedTypes.inconsistent_leaves`; `shared_type_consistency_diagnostics` turned each into a blocking `SharedTypeSharingDisagreement`, and the **whole closure** became unobservable — #17857's activation witness carried **115 unobserved claims**.

The guard is honest (fail-closed on a divergence the emitter holds). The defect was the key it guarded: sharing was decided per leaf **name**, while `gunbc.design_argument::closed_grounded_substrate` keys type identity on the declaration a position resolves to.

## The fix (production, `src/v1/05_emit_rust.dag`, plus one comment line in `src/v1/04_emit_info.dag`)

Marking and the guard now read the **same carrier that already keys on declarations** — `TypeSummaryIndex.by_key`, keyed by `type_decl_identity(owner_module, decl_name)` — and the leaf-keyed population `leaf_shared` only ever records a leaf when *every* declaration of that leaf agrees:

* `maybe_mark_shared_type` → `type_summary_is_marked_shared(summary, index, containers)`: the marking predicate is **called once per declaration** — that was the single unjustified boundary; the predicate never needed the leaf, so the leaf is no longer inserted there.
* `type_summary_declarer_is_marked` (the consumer `shared_type_consistency_diagnostics` consults, with the `Set` `identities_by_leaf` override that makes the positive control work) asks the declaration's own summary directly.
* `shared_type_declaration_is_marked_shared` (the roster arm, which must not refuse on an unannotated roster position) answers from its own summary when the roster name resolves, and consults the leaf only when it does not.
* The identity fold that decides marking for container-headed positions keys on `identity_with_containers` and asks the same predicate.
* The cross-declaration arm of `inconsistent_leaves` is **deleted**: a leaf is inconsistent only when one declaration answers marked at one position and unmarked at another (`set_contains(leaf_with_containers, leaf) && shared_leaf_route_divergent(...)`).

## Root generalization — every name-keyed site `build_shared_types` leaves

| site | shape | disposition |
| --- | --- | --- |
| `maybe_mark_shared_type` leaf insert | inserted `owner_module + "." + type_name` into `leaf_shared` as its verdict | now returns the verdict and inserts nothing |
| `maybe_mark_shared_type` roster arm | `leaf_shared \|\| shared_type_declaration_is_marked_shared(...)` — an absent roster position was silently rescued by *any* declarer | own summary first, leaf only in the `Absent` arm, and no `\|\|` |
| the identity fold | called the predicate, discarded the verdict, then asked `set_contains(leaf_shared, type_name)` | asks the predicate for its verdict |
| `inconsistent_leaves` cross-declaration arm | `leaf_shared ∧ any_served_shared ∧ any_served_bare` | deleted |
| `SharedTypes.leaf_shared` / `TypeSummaryIndex.keys_by_leaf` (`src/v1/04_emit_info.dag`) | the two leaf-keyed populations | **kept deliberately**: they are a *census* of which spellings a closure declares, consulted only through agreement (`shared_by_every_declarer`) and for diagnostic grouping. Renaming them is another lane's module and no consumer decides anything on a bare leaf once the four sites above key on declarations |

No module in another lane's ownership was renamed; no `EmitGraphInfo` index other than the `SharedTypes` census changed shape.

### The remainder is registered, not just commented

Deleting the cross-declaration arm is sound only while the leaf-keyed **readers** cannot answer for a
leaf whose declarations disagree — which the agreement gate guarantees (a disagreeing pair gets no
residual `leaf_shared` answer at all). The readers themselves are still leaf-keyed: `SharedTypes.leaf_shared`
is consulted at 17 rendering sites in `src/v1/05_emit_rust.dag` — 1847 `render_rust_shared_type_if_needed`,
4072 `type_summary_declarer_is_marked` (index-miss arm), 8897 `emit_typed_item`, 12278 `analyze_rc_pattern`,
12895 `effective_variant_parent`, 13093 `emit_typed_expr_base`, 13978/13983 `emit_rust_expr_record_lit`,
14284 `emit_discriminant_call_scrutinee_lowering`, 14888 `emit_typed_call`, 15454 `emit_rust_fold_method_call`,
15838 `emit_rust_with_method_call`, 17322 `emit_field_value_with_context`, 17561/17600/17763 `emit_typed_record_lit`,
17853 `plain_shared_struct_literal_name`. Re-keying that list is the work that would delete the guard
outright, so it is recorded as a row of the integration register:
`dag/gunbc/integration_concern/emitted_shared_type_rendering_readers_answer_the_leaf_name.dag`
(suspected capability gap, affected = those readers + `build_shared_types` + `SharedTypes`, semantic home
`build_shared_types`, sightings citing this PR and #17932, inventory revision `6b596ec1f0cb9e…`,
`RequirementEstablished` by the carrier cell). Four preserved obligations travel with it: the guard's
remaining route arm is deleted only *after* those readers answer by declaration (never before — that is the
E0308 class); `leaf_shared` grows only by agreement, never because a same-spelling partner is shared; no
homonym (`Placement`, `ServingTopology`, `TeardownRefusalCause`, `DeclarationRef`, `Cause`) is renamed to
escape a refusal; and **re-keying a reader must not narrow the arm that answers for a leaf with no declarer
at all** — that is the true reader-gap population, and a site that refuses there converts this capability gap
into a resolution regression (the condition royal-ibex-569's review asked for). The register's own witness
holds with the row enrolled: `//test/claim/integration_concern_witness:all` is **15 held / 0 did not hold /
0 unobserved**, including `every_row_renders_through_the_reading`.

### The guard's fail-open side, and why one requested change was declined

Review (royal-ibex-569, scratch `3e353b303d2` on main `6b596ec1f0c`) probed `build_shared_types` with an
index whose leaf carries **no** `TypeSummary` (`keys_by_leaf: {"Set": []}`, `by_key` empty, empty
`TypeDeclIndex`) and measured `inconsistent_leaves == []`, reading the fold's `else { acc }` arm as a leaf the
guard never reaches; the proposed fix was to insert in that arm instead of dropping. Measured here rather than
applied, because the drop is the correct verdict and the insert would be a false positive:

* `w_kernel_forced_spelling_with_no_declaration_is_served_shared_and_not_refused` — **HELD**: that carrier returns
  `leaf_shared` containing `Set` **and** `inconsistent_leaves == []`. The leaf that is dropped is served `Rc` as a
  **forced kernel spelling** (`build_shared_types` inserts `Pascal(collection_keys)` — `List`/`Map`/`Set`/… —
  unconditionally, not through the agreement gate). Inserting there mints `SharedTypeSharingDisagreement` on any
  closure that mentions a `List`: the false-positive class `msg_18da8df0` exists to retire, and the class the
  register row's fourth obligation forbids the reader census from creating.
* `w_an_unsummaried_declaration_owns_no_representation` — **HELD**: the same carrier reports
  `representation_keys == ∅`. `representation_keys` folds over `type_summary_values` alone
  (`src/v1/05_emit_rust.dag:4176-4178`), so a summary-less declaration can never be a representation owner and the
  identity arm (`identity ∈ representation_keys ∧ identity ∉ identity_shared`) is **inapplicable, not untested**: with
  no summary there is no identity route, one route serves one answer, and there is nothing to diverge from. Nor is
  `keys == []` producible from production index construction — `keys_by_leaf` is populated only by
  `type_summary_index_insert`, which always appends a key beside the leaf (`src/v1/04_emit_info.dag:81`).

Both cells stay in the PR regardless: they pin the fail-open side of a guard whose whole purpose is to be
fail-closed, so a later census cannot close the registered gap by refusing undeclared leaves. royal-ibex-569
independently parsed the same two facts and withdrew the change (`Conceding the else-insert; do NOT apply
it… your two cells are the right pins`). If a carrier can be built where an `Rc` is served for a *specific
declared type* with no summary anywhere and no forced-collection spelling involved, the insert is right and
will be taken.

## The pair (same claims, opposite verdicts)

* **Green** @ `5ac3b37e2ff` (fix `868cf359944` + regenerated mirror), measured on the binary that checkout
  builds (`target/release/gunbc`, sha256 `79b384fe5fef…`, accepted by `gunbc test` as fresh against this
  checkout's build slice `6f8553bdc2ee…`):
  * `//test/claim/shared_type_marking_key_witness:all` — **4 claim(s): 4 held, 0 did not hold, 0 unobserved**.
    Two `Placement` declarations (the corpus pair: a unit-only coproduct in one module, a fielded record in
    another) leave `inconsistent_leaves` empty; `leaf_shared` keys the marked *identity*, not the leaf; the
    positive control — one `Set` declaration answering unmarked at one position — still lands in
    `inconsistent_leaves`; plus the two fail-open cells above.
  * `//test/claim/shared_type_consistency_guard_witness:all` — **20 claim(s): 20 held, 0 did not hold, 0
    unobserved**, including the two cells that carry this boundary: `w_two_declarations_of_one_leaf_closure_compiles_clean`
    (a two-module fixture with two `Placement` declarations, one marked one not, where the unmarked one is
    imported and served through a function's parameter and return — the emission census shows **0**
    `SharedTypeSharingDisagreement` rows) and the flipped `w_homonym_marking_differs_emits_by_declaration_not_by_leaf`.
    Against the pre-heal mirror those were the file's only two DID-NOT-HOLD cells, so the pair is non-vacuous.
  * `//test/claim/live_deploy/release_pair_activation_exec_witness:all` (the closure #17857 could not observe)
    — **109 claim(s): 84 held, 0 did not hold, 25 unobserved**, measured on this head's binary (`79b384fe5fef…`,
accepted fresh) in 15 min. Every unobserved cell is `outcome=HostEffectRefused` — the frontier report names
them exactly: `2 site(s), 25 dispatch(es) undeclared: Filesystem.Read=1 shell.Exec.RunArgv=24`, i.e. git and
lease effects this host refuses (it is not srv1). **No claim is lost to the emitter any more**: the count of
`did not hold` is 0 and the 115-claim hole the escalation reported is closed. Two attempts failed before this
one produced a verdict — the first was killed (`exit=137`) at host load average 31 by another lane's build
pressure, the second was cut by my own 25-minute wrapper — and neither is a subject fact, so the number above
comes from the run that completed (`/tmp/activation_final6.log`)..
* **Red** @ `55c1ec71767` ([`emitter/shared-types-key-on-declaration-identity-red-probe`](https://github.com/gunb-ai/gunbc/tree/emitter/shared-types-key-on-declaration-identity-red-probe),
  parent = this PR's head `5ac3b37e2ff`) — **one production-only commit**, not meant to be merged: it restores
  the leaf-name key by taking `src/v1/05_emit_rust.dag` back to exactly `6b596ec1f0c`'s copy, so all four
  name-keyed sites in the table above come back together (the leaf insert, the `|| leaf_shared` roster rescue,
  the identity fold's `set_contains(leaf_shared, name)`, and the cross-declaration arm with its
  `shared_declarer_serves_shared` helper), plus the regenerated mirror folded in. **No new production function
  exists on it**: `build_shared_types` *is* the name key there, so no second answer is kept beside the real one.
  Measured on the binary that commit builds (`aeed682fd87e`, accepted fresh), with `heal_check` at
  **`heal-check: FixedPoint mirrors=181 artifacts=11`** — a red that judged a stale mirror would not be a fact
  about production code:
  * `//test/claim/shared_type_consistency_guard_witness:all` — **20 claim(s): 18 held, 2 did not hold, 0 unobserved**,
    and the two that fail are exactly `w_two_declarations_of_one_leaf_closure_compiles_clean` and
    `w_homonym_marking_differs_emits_by_declaration_not_by_leaf` — the two cross-declaration cells. Every
    single-declaration cell holds under the name key: `w_shared_type_consistency_guard_refuses_inconsistent_leaf`
    (forced `Set`), `w_route_resolution_admits_the_subject_rust_refuses`,
    `w_route_rust_emission_refuses_the_representation_disagreement`, and the other three homonym cells.
  * `//test/claim/shared_type_marking_key_witness:all` — **5 claim(s): 4 held, 1 did not hold, 0 unobserved**:
    `w_two_declarations_of_one_leaf_are_marked_by_declaration_not_by_name` fails, while
    `w_the_restored_name_key_refuses_the_pair_of_homonyms` **holds** — the emitter's own carrier answers
    `["Placement"]` for the very fixture the green head emits clean. Both fail-open pins still hold, so the
    name key has not been made to refuse things it never refused.
  That partition is what makes the pair discriminating rather than decorative: the name key and the
  declaration key differ **only** for distinct declarations, so exactly the cross-declaration cells move and
  nothing else. The activation witness is *not* re-run under the probe: its verdict would be a heavier repeat of the same distinction (the 115-claim hole is the same cross-declaration arm), the host is memory-contended and the queue agreement gave this lane one heal plus ~5 min of claims. Its green half is measured above; its red half is the mechanism, pinned cell-for-cell here.
The refusal is observable in the claim output (the census rows a witness selects), which is what makes the red
meaningful; the emitted-Rust compiles for the two-declaration fixture are the check's own emission path (the
heal check emits and rustfmt-compiles the whole roster) rather than a per-fixture row, because the hermetic
manifest acquisition used for multi-module fixtures renders no files on this host (`read_path_not_emitted`).

## Collides with #17932

#17932 (merged, `6b596ec1f0c`) **relocated** this guard — `shared_type_consistency_diagnostics(typed, shared_types)`
now runs in `emit_rust_selected` and reads the `SharedTypes` the render uses. This PR **re-keys what it reads**.
The relocation is kept verbatim (signature, call site, and the class #17932 chose to keep refusing). Two cells in
`dag/test/claim/shared_type_consistency_guard_witness.dag` had subjects that only refused because of the leaf-name
key, so they are repurposed rather than deleted — cross-posted as a comment on #17932
(<https://github.com/gunb-ai/gunbc/pull/17932#issuecomment-7668442692>):

| cell | was | now | why |
| --- | --- | --- | --- |
| `w_route_rust_emission_refuses_the_representation_disagreement` | #17932's `fx.route.cause_owner` / `cause_policy` / `entry`: **two** `Cause` declarations, one marked one not | **one** declaration: `fx/route/set_owner.dag` declares `type Set { card: Int }` (constant all-scalar record the rule declines; the spelling is a forced-collection carrier), `fx/route/set_policy.dag` imports `owner_rank`, `fx/route/entry.dag` imports `policy_rank` | under the declaration key a two-declaration pair is admitted by both routes, so the emitted-side refusal must be a genuine single-declaration two-route disagreement. Cell authority unchanged: only the Rust realization refuses, only this class, ≥1 row |
| `w_homonym_marking_differs_emits_by_declaration_not_by_leaf` | my unwrapped foreign `DeclarationRef` (no import edge — would not resolve) | #17932's resolving `DeclarationRef` subject (`import std.decl_ref { decl_ref }`, constructor spelling) with the assertion flipped to **0** `SharedTypeSharingDisagreement` rows | the subject that the leaf key refused is now the pair's green half: each declaration emits by its own declaration |

`w_route_resolution_admits_the_subject_rust_refuses` is #17932's `..._admits_two_declarations_of_one_leaf` renamed — its old
name promised a cross-declaration pair, and that subject is now admitted by both routes (held directly by
`w_two_declarations_of_one_leaf_closure_compiles_clean`), so what the cell demonstrates is resolution admitting what the
Rust realization refuses. The positive control `w_shared_type_consistency_guard_refuses_inconsistent_leaf` (forced `Set`,
one declaration, two answers) is untouched and still holds. Both changed cells carry a WHY comment citing `msg_18da8df0`
and #17932; the file header's pair paragraph now reads EMITS EACH BY ITS OWN DECLARATION.

The marking witness moved in this PR too: it was added under `src/v1/tests/claim/`, which heal rejects
(`Stage0EmittedEdgesNotCovered` — no `crate = "stage0"` row in `dag/test/claim/source_roots.dag`) and which no
discovery entry selects; `dag/test/claim/` is the tree `gunbc test` actually reads (`discover_test_module_dirs`
walks `test/claim` under each `--source-root`), and every hermetic witness in this repo lives there.

## CI, and one fact about the cancelled lane

`heal` @ `5ac3b37e2ff` **passed** (run 49091632884, 35 min). `witnesses` was **cancelled at the 90-minute cap**
(49091632912) with no step failure: the required steps took 64 min and the last one — `Walk parse-population
reusing the nearest published ancestor's receipts` — had been running 15.5 min on runner **srv3-08**. That step
prints its report only on completion, so the cancelled log has no counts; a completed PR run of the same step
(49093689097, runner srv1-09, 858 s) prints

    parse-verdict reuse: ancestor=none reused=0 miss_identity_absent=10825 miss_identity_mismatch=0 miss_entry_absent=0 miss_digest_unseen=0 miss_declared_refused=0

— zero reuse, 10,825 modules re-parsed, `ancestor=none` — while on a push to main the same step is `skipped`.
So the walk's cost is structural on PR runs and independent of this diff (the `--compiler` argument is the same
pinned sha on both runs and the cache-miss profile is identical), and the same job on srv3-08 costs ~1.35x what
it costs on srv1-09 at every step, including the two that never touch the parse population. Recorded here so the
cancellation is not read as a verdict about this PR; escalated to the operator as an infrastructure finding, and
**no CI or budget change is proposed in this PR**.

## Heal

`heal_repair` reached **FixedPoint** at the rebased head — `heal-repair: fixed point at generation 1`,
`target/heal-check/run.kRNBB3/report.txt`: `heal-check: FixedPoint mirrors=181 artifacts=11`. The only finding
was `MirrorDrifted v1_compiler_emit_rust.rs`, installed through the runbook route (`gunbc stage0
emit-generated` + `normalize-rust`, then rebuilt so the next generation judges itself clean). CI reported the
same single finding independently on the pre-rebase head (run 49071346321: `Drifted mirrors=181 artifacts=11
findings=1`). The regenerated mirror `5ac3b37e2ff` carries the same shape as the `.dag`: 4 sites of
`type_summary_is_marked_shared`, no `shared_declarer_serves_shared`, no
`name_keyed_shared_type_inconsistency_probe`, no `any_served_bare`.

**The mirror is not a formality for this fix — it is where the fixture cells execute.** A multi-module fixture
emits through the checkout binary's compiled-in stage0 mirror, not through `src/v1/*.dag`. Against a pre-heal
binary the two new fixture cells in `shared_type_consistency_guard_witness` fail on a tree whose `.dag` is
already fixed (that is exactly what happened to me: 16 held / 2 did not hold), and the carrier cells — which
interpret `build_shared_types` from source with `--source-root src/v1` — are the only pre-heal evidence.
Post-heal the two routes agree, and the witness header says so. The red-control branch gets its own
regenerated mirror for the same reason: a red that judges a stale mirror is not a fact about production code.

Binary provenance, because it bit twice and `StaleBinary` is what caught it: `/cargo-target/release/gunbc` is a
shared cargo target and was replaced by another lane's artifact mid-session (its embedded build slice
`06764959b47…` vs this checkout's `6f8553bdc2ee…`), so every number above is measured with a binary this
checkout built into its own target dir, accepted as fresh by `gunbc test`, with its sha256 re-checked after the
run.

## Emission-route evidence on the remote executor

`gunbc remote compile dag/test/claim/live_deploy/release_pair_activation_exec_witness.dag` was submitted
(serve: one `.dag` entry compile) as the independent emission-route green; two submissions, two answers, and the route is dropped rather than retried (receipts
`receipt-130321-0`, `receipt-162611-0`). `gunbc remote compile` of the witness's `.dag` came back
`"served": false`, `"answer": "work-failed"`, `exit_code: 1` after the executor built the seed clean (7m18s),
ran `compile.frontend` (31 s) and `compile.normalize` (6 s) — with **no diagnostic at all**. `gunbc remote test`
in the module form that receipt-2966-0 itself named came back `"served": false` with
`"refusal": "unit-ended-without-result"`, cause *"the unit ended with result timeout and its main process
signal(TERM), which is not an ending this route reads a result from"* and `no_result` on the module — consistent
with the serve rules, which do not serve wet claims, and this closure is wet (its 25 refused host effects).
A third submission answers the same, so the emission-route evidence here is what actually ran: the local claim
route (109 claims above), the heal check's own emission and rustfmt-compile of the whole roster at the FixedPoint
generation, and CI's green `heal` at this head..

*No CI or budget change; no srv1 (the wet pair ran locally, one heavy job at a time, coordinated with the other
lanes on this host); `src/v1/04_emit_info.dag` carries a comment only; no module in another lane's ownership is
renamed.*


## Review delta at 4e2d30ecc2a (side-chat msg_7cafee63, manager msg_a4014fa2 / msg_d4a06397 / msg_ac0316d5)

**P1-1 — routed, with cargo ground truth.** The representation-sensitive value sites that hold a resolved
reference now ask the declaration they resolved to, through the ONE existing authority
`v1.compiler.infer_emit_info.reference_is_shared_type` (or the identified variant parent via
`identity_shared`): `emit_rust_expr_record_lit` (contextual parent + ctor wrap), `plain_shared_struct_literal_name`,
the direct `with` spread (`emit_typed_call`), `emit_rust_with_method_call`'s spread, `needs_box_wrapping`,
`emit_discriminant_call_scrutinee_lowering`, `emit_rust_fold_method_call`'s accumulator unwrap,
`emit_field_value_with_context`'s nested ctor, `variant_ref_self_wraps` (+ `emit_typed_expr_base`'s
`ValueRefVariant` arm). Ground truth with the pre-fix binary (`79b384fe5fef…`): the mixed-`Placement`
fixture's emitted crate — the very subject the side chat predicted — fails `cargo build` with **E0308 x3**
at `fx_xdecl_marked.rs:24:5` (bare literal vs `Rc<Placement>` return), `:41:5` and `:41:44` (bare
`..p.clone()` spread vs the shared receiver), the constructor AND the `with(p, {..})` both; at the green
head the same crate compiles clean (row below, post-heal run).

**C fails closed at the pattern site (manager msg_d4a06397).** The 5-param `analyze_rc_pattern` overload
discards `parent_identity` (21 callers pass none) and answers leaf membership; leaf absence is a BARE
answer. So `shared_type_consistency_diagnostics` gained `shared_type_variant_pattern_disagreements`: for a
leaf with >=1 marked representation-owning declarer that `leaf_shared` lacks (`shared_type_disagreeing_leaves`),
every arm node whose variant pattern's variants are owned — per the identity-qualified `variant_name_set` —
by a MARKED declarer of that leaf refuses `SharedTypeSharingDisagreement` located at the PATTERN span.
Patterns over variants the bare declarer alone owns (the xdecl `North/South/East/West` beside the marked
record) keep the correct bare answer — the central fixture still emits. Witness:
`w_enum_twin_variant_pattern_refuses_located` pins the WHOLE blocking histogram,
(`SharedTypeSharingDisagreement`, `Choice`) x3, via `row_census` (class+subject+count; `CensusNotRunnable`
is a typed refusal, never a held row), and `w_enum_twin_unmarked_only_emits_bare` is the universal-bare
control (same module alone emits bare and completes).

**P1-2 — no green without observation.** The homonym positive cell rejects `CensusNotRunnable` explicitly
and is paired with `row_completed_emission` and per-declaration byte rows (`Rc::new(Placement {`,
`pub tag: Rc<LaneTag>,`, `..(*p).clone()` in the marked file; bare `..p.clone() }` excluded; the foreign
declaration renders bare). The "fixture renders nothing" claim is deleted — `HermeticRenderedManifest`
does render, and the byte rows are the positive emission observations.

**Register.** `emitted_shared_type_rendering_readers_answer_the_leaf_name` rewritten: the routed sites are
listed; each remaining leaf-keyed reader carries its one-line why (no declaration to ask / alias owns no
representation / bare-owner-only pattern answers / unique-shape match refuses ambiguity). The new
`emitted_variant_ownership_answers_the_leaf_name` row registers the sibling class the side-chat thread
surfaced: `derive_variant_to_enum` keys variant ownership by leaf, so a cross-module variant MATCH binds
the foreign coproduct — `cargo build` of the recorded fixture refuses **E0599** at
`fx_enumtwin_marked.rs:53:13` under binary `79b384fe5fef…` (`CitesArtifact`). Registered per manager
msg_ac0316d5; not fixed here; the enum-twin fixture keeps its in-module match so this PR carries only the
sharing class.

**CI fact (for the walk-step decision, msg_32375bd5):** the cancelled walk step shows the population
re-parsing from scratch — `ancestor=none` forces the full 10,825-module parse (~858 s on srv1-09); the
runner `srv3-08` runs ~1.35x slower, which puts the step past the 90-minute job cap; the baseline re-run
records the same shape.


## Review delta at 3f8c6a83bfa (P1-1 measured, C measured, FixedPoint)
**Emit-and-build evidence (manager msg_a4014fa2(1), msg_d4a06397 green option), all on binary `58a43d9eeb0606ab` (compiled from the regenerated mirror):**
- Mixed `Placement` closure (constructor + `with(p, { key: "next" })`) emits via `gunbc compile` and the emitted crate **cargo-builds rc=0** (23:09:49–23:10:34Z). Pre-fix ground truth for the same fixture: 3x E0308.
- Enum-twin closure (`Choice` marked+bare declarers, both matches) emits and **cargo-builds rc=0**: the marked match renders the shared branch `match (*c.clone()).clone() { Choice::Idle .. }` over its `Rc<Choice>` receiver; the bare match stays bare. Pre-fix ground truth: E0599 at `fx_enumtwin_marked.rs:53:13`.
- Guard witness 28/28 HELD (23:06–23:07Z), marking_key witness 4/4 HELD, both including the class-pinned fail-closed cell for unrecovered-parent variant patterns on a disagreeing leaf.
- The former located-refusal histogram cell ((SharedTypeSharingDisagreement,"Choice") x3) was pre-design behavior; it now asserts zero-blocking + completion — both rows flip red under the probe (name keying re-arms the cross-declaration marking refusal).
**Heal.** `heal_check` verbatim: **FixedPoint mirrors=181 artifacts=11**, rc=0 at 00:16:07Z, on the committed tree. `heal_repair`'s generation ctrl-build fails an offline `hex` resolution that succeeds by hand — the known untrustworthy-generation class (royal-ibex-569, manager msg_17bad8fb); its gen-0/1 mirror writes landed and the arbiter is heal_check.
**Activation (green side of the acceptance pair).** 109 claims: 84 held, 0 did-not-hold, 25 unobserved — all 25 HostEffectRefused wet host-bind claims, the identical exclusion set the main-side twins carry (rc=2 on both twins per royal-ibex's recorded rows). Pre-fix: 115 unobserved (whole-closure refusal). One prior attempt rc=137 at 23:33Z under transient host memory contention; the rerun completed 00:2x–00:3xZ with these tallies, peak RSS not captured by the sampler (wrong pgid) — disclosed, not claimed.
**Probe status (red side).** Production-files-only probe restored at the merge base: name keying re-installed in `build_shared_types` (.dag + mirror, two hunks: insert by leaf name; cross-declaration `any_served_shared && any_served_bare` guard arm). Red measures: guard/marking witness flips + both emitted fixture crates failing with the E0308/E0599 class. Runs in stern's leg-(3) slot after neat-pike-903's heal-done line; receipts posted here before merge.


**CI one-liner (3f8c6a83bfa):** heal-generated-artifacts pass 00:54Z; v2-bootstrap cancelled at the 90-min cap (00:20:11→01:50:32Z) at step 84 `Walk parse-population reusing the nearest published ancestor's receipts` — the already-escalated ancestor-lookup staffing decision, not a change introduced here (identical shape on the pre-heal head and both main-side twins).



## Round-2 responses (side-chat REQUEST_CHANGES at 3f8c6a83bfa; operator msg "Continue fixing")

(a) analyze_rc_pattern parent_identity — FIXED BY DELETION, NOT COMPLETION. The pattern-leaf
    guard (shared_type_variant_pattern_disagreements + 4 helpers, 7144 B) is deleted outright.
    The Pattern::Variant arm now BINDS parent_identity and the recursion CARRIES it: nested
    field-binding patterns analyze against their own resolved parent, and matches_rc_variant
    consumes the bound identity (Identified(Declaration) -> identity_shared of the resolved
    declaration; KernelType -> false; Unrecovered/BeforeInference -> leaf fallback through
    type_summary_decided only where no declarer is decided). The 21 analyze_rc_pattern callers
    need no threading: identity rides the pattern, not the wrapper signature.

(b) unique anonymous-record selection — both wrap sites (~18580, ~18620) consume `cand.key`
    (declaration identity) against identity_shared; cand.name is only the emitted type token.

New controls (guard witness now 32 cells, all HELD at 06:27:55Z, GW2_RC=0, binary
9014a4bca84976d8296e26401d5ce883d16a99ecb77144580449eb5e47725073):
  w_nested_optional_marked_match_emits_shared_branch + w_nested_optional_closure_emission_completed
    fx.enumopt.marked `peek(c: Choice?)` over marked Choice=Idle|Hot{payload:Payload} with the
    side-chat counterexample pattern Present { value: Hot { payload: _ } }, beside bare twin
    Choice=Idle|Away. Pinned rows: `pub fn peek(c: Option<Rc<Choice>>`, `c.clone().as_deref().cloned()`
    (the Rc-deref shared branch — matches_option_rc_variant now TRUE for the marked declaration),
    `Some(Choice::Hot { payload: _, .. })`, bridge `pub fn idle_remote() -> bool` ->
    `crate::fx_enumopt_unmarked::ping_idle()`. Emitted crate cargo build rc=0 (evidence/cargo-eopt.log).
  w_anonrec_unique_marked_candidate_wraps_by_identity + w_anonrec_closure_emission_completed
    fx.anonrec.marked Widget{name,tag:Tag} is the UNIQUE anonymous-literal candidate
    ({ name:"a", tag: Tag{...} }); the bare homonym Widget{name,size:String} makes `Widget`
    disagreeing => ABSENT from leaf_shared (the old code emitted the literal BARE against the
    marked declaration's Rc render). Pinned rows: `pub tag: Rc<Tag>`, `pub fn make() -> Rc<Widget>`,
    `Rc::new(Widget {`, `Rc::new(Tag {`, `pub fn read_it(w: Rc<Widget>)`, absence `= Widget {`.
    Emitted crate cargo build rc=0 (evidence/cargo-anr.log).
Fixture bridges: cross-twin VALUE FLOW stays inside the declaring module (marked modules call
`ping_idle`/`plain`, never match a foreign bare enum directly) — the emitter's match-scrutinee
expression typing is ANOTHER name-keyed reader (marking a marked-module `match ping()` emitted
`(*ping()).clone()` over the bare value; E0614 class). Registered in the census comment of
gunbc.integration_concern::emitted_shared_type_rendering_readers_answer_the_leaf_name with the
sighting receipt; not routed in this PR (root-generalization list now: marking, emitted type
names, pattern parents (a), anon-ctor selection (b), synthetic-carrier render, alias arm,
unrecoverable variant_ref_self_wraps arms, match-scrutinee expression typing).
Marking witness 4/4 HELD (MK_RC=0). Activation witness 109 claim(s): 84 held, 0 did not hold, 25 unobserved -- all 25 UNOBSERVED rows are outcome=HostEffectRefused (wet Read/RunArgv effects, the same shape as the recorded main twin), rc=2, 07:0xZ. The 115-claim name-keyed hiding that started this (escalation msg_18da8df0) is gone: zero non-wet unobserved.
Heal: mirrors regenerated by heal_repair (guard strings 0 in binary, identity_shared in mirror);
heal_check verbatim to `heal-check: FixedPoint mirrors=181 artifacts=11` (HC2_RC=0, 08:0xZ) -- arbiter path, no heal_repair loop (gotcha: heal_repair preserved mirror mtimes so cargo re-linked the SAME binary twice; fix = `touch src/v1/stage0/src/*.rs` + CARGO_TARGET_DIR=/cargo-target copy to worktree target/release/gunbc). Red probe v3 (production-only name keying restored at the
three r2 sites) rebuilt on THIS head: <PENDING rows>.


## Round-3 response: the unrecovered-parent P1 (review 6327485201 at c9dfac9b, operator continue msg_3cc9aa29)

**Trace first, as directed.** The P1 route is real on a fixture:

- `fx.unrec.bare` declares unit-only `Placement` + `PlacementAlias = Placement` + a
  match-scrutinee use of the alias. `fx.unrec.marked` declares marked `Placement` +
  alias + direct match + alias match. In one closure, the bare module's alias
  scrutinee produced `VariantParentUnrecovered` whose leaf was resolved **from the
  pattern node's type path only**. With the bare module declaring no coproduct, the
  pattern-route guard (`variant_pattern_disagreeing_unrecovered_parent`) asked
  leaf-keyed `leaf_shared` — the marked declaration's answer — saw no disagreement
  with the bare representation, and stayed silent. The emitted crate then died with
  `E0308` at the alias arm (`fx_unrec_marked.rs:46:5`) plus the located
  fail-closed `compile_error!` at `:47:5` (Free arm compiled as a catch-all
  binding — the silent half; only the unit arm got the refusal). The same
  reproduction is regenerated on every run by the production-only red probe
  (probe v4 below), which restores name keying verbatim on the fixed head:
  `evidence/probe-v4-repro.log`.
- With the bare twin **removed**, the same marked-alias position routed correctly
  (`match (*a.clone()).clone()`), because the pattern-route leaf resolution then
  consulted `type_summary_decided` — where the marked answer lives (the
  `summarize_type -> type_info -> type_name` walk carries the **authored name**;
  an alias never carries the coproduct's identity). So absence from
  `type_summary_decided` is a bare answer, exactly as the P1 said — it is not
  evidence that no declaration owns the position.
- The sibling defect (the pattern route deref-cloning when the **inferred** type
  of the match expression is a marked coproduct, `E0614`) was registered as a
  sibling, not silently fixed here: its fix site is `analyze_rc_pattern`'s
  scrutinee-type walk, and the route below closes the P1 without touching it.

**Fix, on the identity authority the P1 named.** In
`src/v1/04_infer.dag::annotate_pattern_parent_enums`, before falling to
`VariantParentUnrecovered`, the position now consults the existing authority:
`declaration_ref_of_declaration_node` -> `settled_head_of_declaration` (fuel 16)
-> `declaration_node_of_ref`, and when the target's connective is `Disj` the
position gets `VariantParentIdentified{parent_enum: authored_name_of(target),
identity: variant_parent_identity_of(target)}` — the same fields the direct
coproduct arm produces. Aliasing is now routed by the declaration it resolves to;
the emitter never guesses through the alias.

**The residual is bounded, fail-closed, and honest.** Every failure path of that
walk (absent `declaration_ref`, absent settled head, absent target node,
non-coproduct target) still answers `VariantParentUnrecovered` — the legitimate
no-declarer fallback stays (forced spellings, host-option spellings with no
declarer). Such a position is now admitted **only when its resolved leaf carries
no split marking**: the emitter asks `shared_types.disagreeing_leaves` (new field
on `SharedTypes`, populated by `build_shared_types` exactly where
`SharedTypeSharingDisagreement` is raised, so a guard can never fire on a leaf the
guard itself would refuse). `unresolved_pattern_consulted_leaf` is the single
authority for the leaf resolution (mirroring the pattern-route and
`type_summary_decided` fallback it replaces); `analyze_rc_pattern`'s
`Unrecovered/BeforeInference` arm consults the same authority through the same
`leaf_shared_answer_disagrees` predicate, so the pattern guard and the scrutinee
guard cannot disagree with each other.

**No blanket guard restored.** A unanimous leaf keeps its legitimate residual
answer (control `w_unanimous_leaf_keeps_its_legitimate_residual_answer`); a forced
spelling with no declarer is not a split and never refuses (control
`w_no_declarer_forced_spelling_is_not_a_split`); the guard still refuses a genuine
single-declaration disagreement (the r1/r2 controls are untouched and still green).

**New controls, with cargo-build ground truth:**

| control | claim | ground truth |
|---|---|---|
| `w_alias_of_marked_coproduct_emits_shared_by_declaration` | the marked alias match emits `match (*a.clone()).clone()`; no `compile_error!` | fixture pair, `fx-target` cargo rc=0 |
| `w_alias_of_bare_coproduct_stays_bare` | the bare alias match keeps `match a.clone()`; no `Rc<Placement>` anywhere in the bare file | same crate rc=0 |
| `w_split_leaf_is_carried_for_the_pattern_route` | `disagreeing_leaves` carries the split leaf | — |
| `w_unanimous_leaf_keeps_its_legitimate_residual_answer` | unanimous marking: no refusal, Rc emitted | — |
| `w_no_declarer_forced_spelling_is_not_a_split` | forced bare spelling with no declarer: emits bare | — |

**The two re-pinned byte rows, justified by the route (not fitted to the binary)** (host msg_ae1ec5b3):

- `pub fn match_alias(a: PlacementAlias)` (marked side): emitted signatures render the
  AUTHORED type spelling — that is what an alias declaration means — while the Rc-ness of
  every POSITION comes from the declaration it resolves to. The two halves are separate
  renderings of one resolved identity: the alias TYPE itself renders
  `pub type PlacementAlias = Rc<Placement>` (marking from the settled declaration, same rule
  that renders the field `site: Rc<Site>`), and the arm `match (*a.clone()).clone()` is the
  exact shape the DIRECT match over the same declaration emits.
- `pub fn is_fixed_alias(a: PlacementAlias)` with `match a.clone()` (bare side): the twin
  resolves to the unit-only Placement — no marking, no Rc anywhere, no refusal.
- Discrimination, not fitting: the probe head restores the name key on this exact closure and
  the marked alias arm flips to `match a.clone()` with rustc E0308 + the located
  `compile_error!` — the rows change only with the marking key, and both crates' cargo verdicts
  flip with them.

**Evidence rows (private-target binary; shared /cargo-target contamination retired — see host msg):**

| row | value |
|---|---|
| round-4 head | c80ebf632cc (production 4c62e8f93b6 + claims-only pin commit) |
| binary | `cargo build --release --bin gunbc -j2`, private CARGO_TARGET_DIR, sha256 4985e4ee3aabfe085e8f521ceef0c60f80f7ed200fde5e444da4c9fcd3fe19e2 |
| heal_check | `heal-check: FixedPoint mirrors=181 artifacts=11` (target/heal-check/run.pccvvP/report.txt, HC_RC=0, same binary) |
| guard witness | 35/35 held (`evidence/guard-suite-r4b.log`) |
| marking key witness | 7/7 held (`evidence/marking-suite-r4.log`) |
| fixture pair cargo | rc=0 (`fx-target`, both modules emitted from the claim path) |
| activation witness (#17857 closure) | 109 claims: 84 held, 0 did-not-hold, 25 unobserved — all 25 `outcome=HostEffectRefused` (environment class, identical shape to the accepted r2 twin 72/25; ACT_RC=2 is the claim-verdict rc). r2-recipe invocation (no source-root flags; adding them balloons the closure). `evidence/activation-r4c.log` — this is the emits-and-runs green. |
| probe v4 | head d44f9add214 (nine production files verbatim c9dfac9b7e7; controls r3), binary sha256 3a5a2c46a5e2e9ab0c88b875d59f762eb845648c230a3b587ca26b528e8ccd25. Reproduction (`evidence/probe-v4-repro.log`): the marked alias arm re-emits BARE — `match a.clone()` with no Rc handling — the guard now catches it only at the unit arm (`compile_error!` x1) while the fielded arm renders as a catch-all binding over `Rc<Placement>` (the silent half of the defect, rustc E0308 class); emitted crate cargo rc=101. Claim discrimination (`evidence/probe-claims-r4.log`): guard suite 33 held / 2 DID-NOT-HOLD — exactly the two alias controls; the other 33 rows are byte-identical verdicts to the fixed head. Marking suite 7 UNOBSERVED with `no field 'disagreeing_leaves' on type 'SharedTypes'` — the split-leaf assertions are ill-typed under name keying, which is the point. |
