# Bind bare `split` on the native route: one declared split authority in std.algebra

## What this clears

The N7 native route (N7 = `//v2/test/claim/parse/expression_bodied_fn_decl_parse:all`) was fatal at
`resolve_reason_unbound_symbol` on the seed-only callable builtin `split` (reading 20, main
`abb9461e876`, single located refusal at `dag/extdeps/uri_path.dag:205` bytes 7926..7931, one token past
`list_head`). The seed admits `split` silently from a compiled-in roster row with no `.dag` declaration;
the native resolve correctly refuses it. This PR gives `split` a single declared body at its authority and
routes every kernel-text site through it, and pre-emptively binds bare `skip` at the same read-set sites.

Names this PR binds: **`split`** (measured refusal) and **`skip`** (s6-predicted, design-driven).

## The authority (root generalization — one split body)

`split` is not a text operation; it is a FreeMonoid algorithm with an equality parameter, the same family
as the prefix/suffix predicates already in std.algebra. It lands as the third member of that family:

- **`std.algebra::split_on<T>(xs: FreeMonoid<T>, delimiter: FreeSemigroup<T>, eq: fn(T, T) -> Bool) -> FreeMonoid<FreeMonoid<T>>`**
  (`dag/std/algebra.dag`, beside `is_prefix_of`/`is_suffix_of`). Single-pass `fold_list`; a step whose head
  begins the delimiter closes the current field, otherwise it moves one scalar in. The delimiter is a
  `FreeSemigroup` so the empty-delimiter arm — whose answer is a host *convention*, not a grammar — has no
  inhabitant here (structurally impossible, `gunbc.design_argument::guarantee_ladder`). std.algebra is
  mirrored, so this is seed-reachable with **no new module and no seed-root / partition change**.
- **`v2.std.text::string_split`** becomes the Char instance that delegates to `split_on` (its own step and
  state **deleted**, not kept beside it — root cut, one body). `string_replace` still routes through it.
- **`std.host_text::string_split_on(s: String, delimiter: String)`** is the kernel-text adapter for the 38
  sites: it unfolds both operands through the declared crossing (`chars`), calls `std.algebra::split_on`
  with `char_eq`, and folds each piece back with `text_of_chars` — text crossings go through the declared
  unfold (`gunbc.design_ruling::text_crossings_go_through_the_unfold`). It does **not** import v2.std.text.
- **`std.types::char_eq(a: Char, b: Char)`** is homed with `Char` (the single Char-equality home); the two
  v2.std.text / lens forks are not the authority. Its former consumer list (6 files) now imports it from
  std.types. The two lens forks are left as residue (see below).

## Why std.algebra and not the algebra disposition template

`dag/gunbc/primitive_egress/dispositions_text.dag` recorded the split authority as
`std.algebra::free_monoid_scalar_templates`, which **describes a signature, not a body**. The landed body
now lives once, generically, at `std.algebra::split_on`; the disposition row is updated in this PR to
`body_at(std.algebra, split_on)` and to record the separator conventions as **modeled** by the differential
below (empty-separator a structural impossibility at the generic; empty-delimiter-*string* a loud located
refusal via `string_split_on_empty_delimiter`). The row schema could express all of it; no schema change
was needed.

## Empty delimiter — a loud, located refusal, not a fabricated default

A site passes a `String` delimiter; the generic needs a nonempty `FreeSemigroup`. The adapter matches the
unfolded delimiter: nonempty → split; empty → `string_split_on_empty_delimiter()` = `absurd(pure_dag_seam_unreachable())`.
That is a per-result-type leaf of the one divergent-seam rule (`#std.error_primitives::pure_dag_seam_unreachable_string`)
and is registered as a fourth row in `std.primitive_projection::never_projection_declarations` so the
emitter's consumer sees it and grants it `allow(unreachable_code)` at the item (rustc refuses an
uninhabited argument at a caller, so the elimination lives in this item; nothing fabricated reaches a
caller). `Optional` was considered and rejected: 38 sites would carry a match arm for a case the contract
excludes. No whole-source fallback (that is a fabricated default, a hard `fail_closed` reject, and differs
from today's host behaviour).

**RED / CONTROL, executed** (route: `gunbc run --source-root dag --source-root src/v2 --entry
dag/gunbc/tmp/split_differential_probe.dag --function <f>`, the seed interpreter route):
- CONTROL — `control_query_split` (`"a?b"` on `"?"`) returns the expected pieces (pack `22` = `["a","b"]`).
- RED — `red_empty_delim` (`"abc"` on `""`) **fails loudly**: exit 1, located `cause: TypeError { msg:
  "std.error_primitives pure_dag_seam_unreachable reached: an arm declared unreachable was evaluated" }`.

## The six-case behavioral differential (host `str::split` vs the new `.dag` split)

Both columns below are **measured**: the host column is `str::split` (the seed builtin's Rust behaviour,
`/tmp/splitdiff.rs`), the `.dag` column is `std.algebra::split_on` exercised at Char through BOTH realized
routes (`std.host_text.string_split_on` and `v2.std.text.string_split`) — they agree on every case, as they
share one body. Pack = left-fold of (piece length + 1) as decimal digits, so `["","a"]`=12 and
`["a",""]`=21 (order-distinct, empty-safe).

| case | source / delim | host `str::split` | `.dag` split_on (host route) | `.dag` split_on (structural route) | agree |
|---|---|---|---|---|---|
| empty source | `"" , ","` | `[""]` | 1 | 1 | ✓ |
| leading delim | `",a" , ","` | `["","a"]` | 12 | 12 | ✓ |
| trailing delim | `"a," , ","` | `["a",""]` | 21 | 21 | ✓ |
| consecutive | `"a,,b" , ","` | `["a","","b"]` | 212 | 212 | ✓ |
| overlapping multi-char | `"aaa" , "aa"` | `["","a"]` | 12 | 12 | ✓ |
| no occurrence | `"abc" , ","` | `["abc"]` | 4 | 4 | ✓ |
| three fields (ref) | `"a,b,c" , ","` | `["a","b","c"]` | 222 | 222 | ✓ |
| delim = source (ref) | `"aa" , "aa"` | `["",""]` | 11 | 11 | ✓ |

**No behavioural difference.** The `.dag` split matches `str::split` on all six divergent cases plus two
references, at both routes. So no site's consumer is affected by the change of implementation, and the
`refusals_unmodeled` note on the old disposition row is now discharged (the conventions are modeled).

## Variable-delimiter sites: per-site nonempty reason

Three sites pass a non-literal delimiter; each is nonempty by construction, so the loud empty arm is
unreachable at them:
- `dag/extdeps/uri.dag:98` — delimiter `prefix = uri_scheme_wire(s: scheme) as String`. `uri_scheme_wire`
  returns `NonEmptyStr` and every arm is a literal of length ≥ 8 (`"http://"`, `"mailto:"`, …). Nonempty by
  construction.
- `dag/std/unicode/scalar.dag:87` and `:91` — delimiters `p.upper` / `p.lower` from `ascii_letter_pairs`;
  every entry is a single ASCII letter pair (e.g. `AsciiLetterPair{upper:"V", lower:"v"}`). Nonempty by
  construction of the table.

## Sites rewritten

`split` → `string_split_on(s:, delimiter:)` (kernel sites, all in mirrored files), 5 files:
`dag/extdeps/uri_path.dag` (11, pipe-form converted to call form), `dag/extdeps/uri.dag` (1),
`dag/std/content_hash.dag` (2), `dag/std/unicode/scalar.dag` (2), `dag/extdeps/languages/dag/syntax.dag` (1).
`char_eq` consumer migration: the single Char-equality home is `std.types::char_eq` (declared with `Char`). Six
consumer files that imported the `v2.std.text` copy now import it from `std.types` — and all six are OUTSIDE the
N7 168-file read set (which is why the gate sees only three `char_eq` mentions there):
`dag/product/electrical/identification.dag`, `dag/product/electrical/mark_comparison.dag`,
`dag/product/electrical/reading_receipt.dag`, `src/v2/extdeps/languages/bash.dag`, `src/v2/workflow/bash_emit.dag`
and `src/v2/test/claim/provenance/occurrence_file_attribution.dag`. The three `char_eq` mentions IN the read set
are `dag/std/types.dag` (the declaration) and the two importers `dag/std/host_text.dag` (the new adapter) and
`src/v2/std/text.dag` (the delegating Char instance, which also DELETED its own `char_eq` definition). No
`v2.std.text` `char_eq` import survives anywhere.

`skip` → `skip(xs:, n:)` from std.algebra, added to each file's existing std.algebra import, at the 9
read-set pipe sites (uri_path 7, uri 1, graph 1) — **s6-predicted, design-driven, not measured**; only
where the carrier is a FreeMonoid. Compiler call-form `skip(` sites are **not** touched (they are a
different local binding; only the traversal decides demand). `src/v2/compiler/source_authority.dag` is **not in
this diff** — it is byte-identical to my base `e20b2f32df7` (option (i)); main's copy was separately qualified by
fierce in #17475 after I branched, and since the file is not in my diff the squash keeps main's qualified version
untouched. It is structural text, routed by the next measured refusal. `join` left as-is (a future measured stop).

## Ordering / the two fold-bearing split declarations (separator semantics on the record)

`std.algebra::split_on` returns its fields in **source order**: it accumulates closed fields in `fields_reversed`
(fold prepends, so reverse order) and the in-progress field in `field_reversed` (also reverse), then the final
`list_reverse(Cons{head: list_reverse(field_reversed), tail: fields_reversed})` un-reverses both — net output
`[f1, f2, …, fn]`. The host adapter `std.host_text::string_split_on` then maps each source-ordered field through
`text_of_chars` via `list_reverse(fold_list(..., cons: fn(acc,field){ Cons{text_of_chars(field), acc} }))`: the
fold prepends (reverses) and the outer `list_reverse` un-reverses, so the two reversals inside the adapter are
**exact inverses of each other** (the standard fold-map idiom; `.dag` has no `list_map` imported here). They are
NOT a reversal of `split_on`'s output order — there is exactly one split algorithm (the fold over `xs` lives only
in `split_on`; the adapter's fold maps the already-computed result). The six-case differential is order-sensitive
and matches `str::split` on leading (`["","a"]`) vs trailing (`["a",""]`), which is the empirical proof the net
order is correct; the structural check should find one split *algorithm* fold at `algebra::split_on` plus the
adapter's result-mapping fold (a reversal, not a second authority).

## Residue (not in scope, per-fork trigger)

Two `char_eq` forks remain in `src/v2` (`v2.std.text`, `v2.lens.grounding`,
`v2.lens.no_dual_representation_test.scan`); they are left because they are not consumers of the authority
route this PR establishes. Trigger to consolidate them with std.types::char_eq: when the lens equality is
next demanded by the native route.

## Verification
- Native collect-all (CI-equivalent, `compile --source-root dag --source-root src/v1 --source-root src/v2
  --entry src/v2/test/claim/parse/expression_bodied_fn_decl_parse.dag --output-dir ... --target rust`):
  **0 blocking error(s)**, 171 files emitted. 11271 advisory (main baseline 11254, **+17**). The +17 all
  fall in three classes already present thousands of times in the tree (no new diagnostic class);
  enumerated by class at the new `split_on` / `char_eq` / `string_split_on` sites:
  1. `declared-type inhabitance is UNMODELED at the direct call argument` for the generic `T` payload at the
     new `split_on<T>` call sites (the same class as every other generic in `std.algebra`; 8738 tree-wide).
  2. `text boundary unjudged at a call argument: one side is identified text ...` at the single Char
     delegation in `v2.std.text::string_split` → `split_on` (44 tree-wide).
  3. `effect summary incomplete: ... calls through a function value` — one, for the `eq` callback threaded
     through `is_prefix_of` inside `split_on_step` (the fold-step-through-a-fn-value lower bound).
  The gross count at the new sites (28) exceeds the net (+17) because the split family replaced earlier call
  sites that already carried their own generic-inhabitant advisories; the net is the true addition.
  The `string_split` structural callers (`carrier_claims`, `located_refusal`, `parse_verdict_reuse`,
  `qualified_name`, `string_join`) compile against the delegating body (in the closure that emitted at 0 blocking).

## Two-generation seed bootstrap for the divergent-seam leaf (and how it was proved heal-canonical)

The empty-delimiter leaf `std.host_text::string_split_on_empty_delimiter` is registered as a fourth row in
`std.primitive_projection::never_projection_declarations`, and the emitter grants it `#[allow(unreachable_code)]`
at the item by *looking that registry up at emit time*. Crucially the emitter (`rust_uninhabited_elim_allow_attr`,
`src/v1/stage0/src/v1_compiler_emit_rust.rs`) reads `never_projection_declarations()` from the **running
`gunbc` binary's own compiled-in mirror** (`crate::std_primitive_projection`), not from the on-disk `.dag`. So
the FIRST `heal_repair` generation — run on the pre-change seed binary — wrote the registry mirror
`std_primitive_projection.rs` *with* the new row, and every function body correctly, but emitted the leaf
mirror `std_host_text.rs` WITHOUT the allow (the running binary did not yet know the row), which fails
`-D unreachable_code` under `cargo build` (`error: unreachable call`). This is the classic seed blindness: the
seed cannot see its own next-generation registry.

Repair (no new module, no partition/root change, no stub, no fabricated body): rebuild a registry-aware seed
so its compiled-in registry contains the row, then re-emit. **Proof that the committed leaf is heal's own
output and no hand-written edit survives:** all `src/v1/stage0/src/*.rs` were reset to `origin/main` and
`heal_repair` run ONCE from the registry-aware binary regenerated `std_host_text.rs` (allow present),
`std_algebra.rs` (`split_on`), and `std_primitive_projection.rs` (the row) purely from the `.dag`; a further
`heal_repair` run produced `git diff --stat` empty on the mirrors (FixedPoint, 0 mirror writes). The committed
mirrors are byte-identical to heal's regenerated output.
- Seed builds clean: `cargo build --release -p v1-compiler --bin gunbc --locked --offline` → exit 0, 51s
  (touch-forced crate rebuild, sccache-cached deps). Under B′ **no new module** is added (`split_on` into
  already-mirrored `std.algebra`, `char_eq` into already-mirrored `std.types`, `string_split_on` into
  already-mirrored `std.host_text`), so the seed module partition and crate packaging are unchanged and no
  seed build-time growth is expected; the registry-aware seed built at exit 0 across every heal generation.
- Differential + RED/CONTROL: measured above.

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>


---

🤖 Generated with [Claude Code](https://claude.com/claude-code)
