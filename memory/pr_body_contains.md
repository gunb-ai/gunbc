## What

Binds the last bare pipe-form substring `contains` in the N7 (native-seven) closure to its declared authority, clearing reading-22's located native refusal.

**Measured N7 stop (before, reading 22 @ `1ba3ddd0a30`):** first located refusal for all 8 identities — `resolve_reason_unbound_symbol @ dag:extdeps/uri_path.dag` bytes 2250..2258, anchor `"contains"` (line 84, `if !(seg |> contains("{"))`). The v1 seed answers `X |> contains(STR)` from a compiled-in roster method template (the `(Self,Self)` substring arm) with **no `.dag` declaration**, so the native route correctly refuses it. Third bare-head stop inside the same file by the same mechanism (r19 `first` → r20 `split` → r22 `contains`).

**After:** the 6 substring call sites are **fully-qualified calls** `std.algebra.string_contains(s:, pattern:)` (`dag/std/algebra.dag:1273`). Per the no-more-debt ruling (stern-ant-257), new homes are written as full paths at the call site, **not** as new imports — so each file's existing `std.algebra` import line is **byte-identical to base** (nothing added for the later import-sweep PR to remove).

## Names cleared
- **`contains` (substring form only)** — 6 sites in the 2 N7-closure files:
  - `dag/extdeps/uri_path.dag`: lines 84, 85, 105, 125 (×2 — `{` and `}`)
  - `dag/extdeps/uri.dag`: line 124

## Home / meaning decision (per-site)
- Meaning: substring test `String.contains(String) -> Bool`. Declared authority `std.algebra::string_contains(s: String, pattern: String) -> Bool` (`dag/std/algebra.dag:1273`), labels exactly `(s:, pattern:)` — the call sites map the pipe LHS to `s:` and the argument to `pattern:`. No label/type reconciliation needed (both args are `String`; no Nat/Int position; no cast).
- **Deliberately left:** element-form `contains(xs:, item:, eq:)` binds a **different, declared** function `std.algebra::contains<T>` (`dag/std/algebra.dag:1584`, arity 3, `FreeMonoid<T>, T, fn(T,T)->Bool`) — a list-membership test — already imported by its owners. Those sites are untouched and NOT imported here; importing the bare `contains` would bind the wrong declaration and move the wall to a type/arity error.

## Root generalization (whole read set, native-measured)
Repo-wide there are further substring `|> contains(` sites (`dag/extdeps/npm.dag:288`, `dag/gunbc/machine_intake/oob_boot_handoff.dag:227–235`, `contains(s:,p:)` in `dag/gunbc/instruments/router_proxy_falsifier.dag`), but by **N7-closure membership** (the compile resolves 167 sources; membership checked against the emitted closure, not grep) those files are **outside the N7 closure**, so they are not this round's located stops and are left for their own drivers. Within the closure the only substring `contains` sites were these 6.

## Verification
- **collect-all (native route):** `0 blocking`, `11270 advisory` (one **below** the clean baseline 11271 — the qualified form emits one fewer inhabitance advisory; no new class), `171 files emitted`, closure `167 sources`. No `unbound` at any `std.algebra.string_contains` site — the qualified call resolves.
- **heal_repair (seed route):** `HEALEXIT=0`; the two mirrors regenerate to `v1_rt::string_contains` and reach FixedPoint (a second run writes 0 mirrors); `pub use crate::std_algebra::{…}` name-sets are **unchanged** and equal each file's `.dag` import name-set (no `string_contains` added).
- **seed build:** `cargo build --release -p v1-compiler --bin gunbc` → rc=0 (29s).

## Landing note (files & names touched)
- Files: `dag/extdeps/uri_path.dag`, `dag/extdeps/uri.dag`, and their two stage0 mirrors `src/v1/stage0/src/extdeps_uri_path.rs`, `src/v1/stage0/src/extdeps_uri.rs`.
- Names touched: bare `contains` (substring) → declared `string_contains`, written as `std.algebra.string_contains(...)` at the call site.
- **Import added: NONE.** Container import added: **none.** The `std.algebra` import lines are byte-identical to base.

## Coordination
- neat-pike-903's 140-file PR renames `collection_*_shape` on the same import lines; with **no import added** here the overlap is now zero on the import lines — this PR is 6 call-site edits + 2 mirror call lines. Lands first; theirs rebases.
- r23 to fire on the merge commit the manager names (jolly runs pre-merge gates M/N/O/P/Q on this head first).

🤖 Generated with [Claude Code](https://claude.com/claude-code)

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
