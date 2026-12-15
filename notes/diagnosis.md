# Diagnosis draft — [] fold-accumulator element gap (reland of #17982 / "[] reads as Unit")

Ad hoc item `node://adhoc-ef848be7-b10` (reland of gunb-ai/gunbc#17982, reverted in #18032).
Context node: `generic-casts-in-host-effect-realize-closure-realize` (ACCEPTED; owner nominal-typing; plan `gunbc.plans.derived_types_keep_their_name`). Do not edit that row.
Author: jolly-boar-559. Status: root fix NOT landed; controls preserved on branch `adhoc-ef848be7-empty-fold-controls`.

## One-sentence root

A `[]` used as a fold accumulator (bare, or as a record field seeded `[]`) never has its element
**established** by the cons's grow (concat/snoc with a concrete element), so every read of that element —
inner membership-fold binders and head/`Cons` patterns — reads a never-grounded variable and refuses.

## Earliest unjustified boundary (by symbol)

1. `is_never_constrained_enclosing_generic_base` — `src/v1/04_infer.dag:13566-13574`.
   On a field access whose base is a `TypeVariable` whose id is `empty_list_element`, this returns **true**
   ("never constrained"), which routes the field access to a hard refusal instead of the deferral the guard
   otherwise grants every other unsolved variable (via `is_deferred_field_access_base` →
   `field_of_type_var`). Its own comment states the justification:
   *"empty_list_element is the unsolved element of an empty list literal; no callee generic carries that
   spelling, so no later argument round can bind it. Deferring a read of it would accept a field of a type
   nobody established."*
   That justification is **unjustified in the fold case**: the cons's grow establishes the element. So the
   boundary is real — the fix must narrow the refusal to the no-grow case, not remove it.

   Supporting symbols: `[]` literal element is created as `type_variable_node(id: "empty_list_element")` at
   `src/v1/04_infer.dag:12927/12929/12930`; the deferral gate is `is_deferred_field_access_base`
   (`04_infer.dag:13579`); the shared "unsolved variable" predicate is `is_unsolved_type_variable`
   (`src/v1/04_env.dag:2484`, see the 04_env note re the adhoc-b5f23a5d-052 ten-site regression).

2. `refine_fold_acc_from_step_return` — `src/v1/04_infer.dag:10421-10432` (generated mirror
   `src/v1/stage0/src/v1_compiler_infer.rs:16127`), with `fold_accumulator_is_unapplied_generic`
   (`04_infer.dag:10406`, `params>0 && (Disj||Conj)`).
   For the roster the fold accumulator is the algebra carrier `FreeMonoid<T>` produced by `list_snoc_item`;
   `is_fully_resolved` answers **true** for it (T is a bound carrier param name, not an unsolved `TypeVariable`),
   and `fold_accumulator_is_unapplied_generic` does not match its connective, so refine is a no-op and the
   element stays `T`. This is the `gunbc.recurring_failure_mode.unapplied_generic_accumulator_types_element_as_container`
   shape. The step-return it would refine from is the cons body `if (membership) { acc } else { snoc(acc, item) }`,
   whose value the if/match join takes from the **first** live branch (`first_live_branch_value_type`,
   `04_infer.dag:8391`) = the bare accumulator, not the grown one.

## The unsound-blanket-guard proof (why NOT to just defer)

Tempting single-line change: make `is_never_constrained_enclosing_generic_base` **not** refuse
`empty_list_element` (return the deferral path). Measured on a private target (`/session-home/target-rule`,
clean main `5a67ea6fd8e` + this one guard line; `gunbc --version` = `5a67ea6fd8e...-dirty`, sha256
`6e90ace4c80aa6a9f6211eacd3c50d4efb410497b61ac4a8a280fb7ec140038d`, printed before every run):

- Positives green: `dag/test/claim/bare_empty_list_fold_wire` (bare `[]` accumulator, main-now RED
  "no field 'at' on type 'empty_list_element'"; relaxed → HELD outcome=Pass) and the reverted-crash control
  `dag/test/claim/fold_record_empty_list_field_witness:an_untyped_...` GREEN (no Unit crash).
- **NEGATIVE control fails**: `dag/test/claim/empty_list_element_soundness_negative` reads a field on a
  `[]` element that is **never** grown. On clean main it is correctly REFUSED
  (UNOBSERVED, "no field 'nonexistent_field_xyz' on type 'empty_list_element'"). On the relaxed binary it
  **compiles** (claim route "1 did not hold" → the read was accepted). That is a fabricated success — exactly
  the fail-open the guard exists to prevent. The blanket deferral is therefore **unsound** and must not ship.

Conclusion: the rule must **establish** the element from a concrete grow (and stay fail-closed when there is
no grow), not defer unconditionally.

## Roster bisect (premise correction)

The task states "binaries built before the revert pass" the roster wires. That is **incorrect**. Measured with
per-binary `--version` + sha256:

- `roster_import_sweep_controls_wire` / `roster_qualify_controls_wire` refuse at
  `src/v2/workflow/roster_import_sweep.dag:5695` — "no field 'at' on type 'T'" (`:5695:56`) and
  "no field 'lex' on type 'T'" (`:5695:92`) — on **every** binary tried:
  - main-now `5a67ea6fd8e` (target-5a67ea6fd8e),
  - the original #17982 `3c9fa9eb0fe` (target-17982),
  - pre-revert `153db6f6d72` = #17982 + #18019 (target-prerevert), on its own sources too.
- The failing fold is `roster_tag_ctx_bare_name` (`src/v2/workflow/roster_import_sweep.dag:5674`), introduced
  by **`ad37ce3ceb2` (gunb-ai/gunbc#17864, "roster sweep: companion-tag decision …", neat-pike-903)** and it
  has never resolved. It reads `a2` (accumulator seeded `[]`, grown by `list_snoc_item(xs:a2, item:
  RosterAtomPair{at,lex})`) in an inner membership fold (`p.at`, `:5656/:5685`) and a head/`Cons` pattern
  (`p.at`/`p.lex`, `:5695`).
- Note the element there is `'T'` (the `FreeMonoid<T>` carrier param from `list_snoc_item`), **not**
  `empty_list_element` — a different representation of the same "unsolved fold-accumulator element." The
  blanket `empty_list_element` deferral does **not** green the roster either.

So the two lanes blocked on the roster (neat-pike-903 #18085; warm-stag-880 L3 concat) should not expect a
revert-shaped fix; the roster was red since #17864.

## What the correct fix is (scope for the separate leaf)

One generalization — "a fold accumulator's element is established by the cons's concrete grow" — enforced at
both places the element is consumed/finalized, in `src/v1/04_infer.dag` (fold typing / deferral, NOT
`04_types.dag` `unify_template` — that is quiet-crab-872's #18052 area and the locus that crashed records):

1. At read time (`is_never_constrained_enclosing_generic_base`), defer the `empty_list_element` read **only
   where the fold grow has established the element**; refuse when it has not (keeps the negative control refused).
2. At fold-finalize (`refine_fold_acc_from_step_return` + a corrected `fold_accumulator_is_unapplied_generic`
   that also catches the algebra carrier `FreeMonoid<T>` with an unsolved element), refine the accumulator to
   the **grown** branch (the branch whose collection element is concrete), and unify the accumulator's element
   from the grow so inner-fold binders and head patterns see it.

**Guard (the reason #17982 was reverted):** a **record**-shaped accumulator must never be rebuilt as a
collection. #17982's `04_types.dag` `unify_template` arity-1 `__element__` recovery rebuilt the record
accumulator in `gunbc.roadmap.roadmap_emit::nodes_to_blocks` as a list → "cannot access field 'tbuf' on Unit"
→ srv1 crash-loop at a49bc2908c4. Reproduced on a faithful port: `fold_record_empty_list_field_witness:an_untyped_...`
goes UNOBSERVED RuntimeError "cannot access field 'buf' on Unit" under that recovery, and is green without it.

## Evidence inventory (private, under /session-home)

Targets (each `--version` + `sha256sum` printed before runs):
- `target-5a67ea6fd8e` — clean main-now baseline.
- `target-17982` — #17982 `3c9fa9eb0fe`.
- `target-prerevert` — `153db6f6d72` (#17982 + #18019).
- `target-rule` — clean main + candidate changes (blanket relax = unsound; refine-grown-branch = roster still red).
Logs: `roster-controls-main-now.log`, `roster-{17982,prerevert,reland}.log`, `r-bare.log`, `r-rec.log`, `r2-import.log`,
`bare-ctrl-*.log`, `reg-*.log`.
Controls: `dag/test/claim/{bare_empty_list_fold_wire, empty_list_element_soundness_negative, fold_record_empty_list_field_witness}.dag`
(pushed on branch `adhoc-ef848be7-empty-fold-controls`; the bare + negative are authored here, the record-crash
control is the #18032 revert's, already on main).

## Note on the reland of #17982 itself

#17982's real purpose was the generic-cast leaf (realize `as` casts in `gunbc.roadmap`-style host effects,
e.g. the two `router_dev_policy` cast refusals) via "unify List/Set receiver-self templates by element." Its
concat `__element__` recovery did ground the concat accumulator but crashed the record accumulator. Relanding
it needs the same record-guard above. If the receiver-self element unification is redone **guarded** against
record accumulators, it both re-realizes the cast leaf and (with the fold-grow establishment) greens the roster.
