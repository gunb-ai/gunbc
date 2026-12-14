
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
