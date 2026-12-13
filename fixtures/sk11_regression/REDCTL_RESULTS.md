# redctl results — co-landing first slices (executed)

Executed 2026-12-10 on binary sha256 `af66a3baf5c39a3c9a5498a70e7fc9b8b39d8c25ab0c756f5c253a53dfa48ed6`
(cargo release build of tree head `c57b6cd4f74a43c5ecaf3570f8de4036df27904b`, base merge 186f267a458),
from inside the tree with `GUNBC_ROOT=$PWD`, command form:
`gunbc compile --output-dir <out> --source-root dag --source-root src/v2 --source-root fixtures/sk11_regression --entry <file> --target rust`.

## full-path-direct-read — callable kind (the kind chosen at approval)

| fixture | expect | result | diagnostic (verbatim, located) |
| --- | --- | --- | --- |
| fx_redctl_rightkind.dag | ACCEPT | rc=0 ACCEPT | (full path std.algebra.list_head is the only mention of std.algebra in the file) |
| fx_redctl_missing.dag | REFUSE (missing path, same last segment exists at std.algebra.list_head) | rc=1 REFUSE | `unresolved qualified reference 'std.nonexistent.list_head': nothing in scope binds its root and no loaded module declares the path (…:7:24)` |
| fx_redctl_wrongkind.dag | REFUSE (wrong kind: non-generic callable path in a type position) | rc=1 REFUSE | `type std.algebra.ordering_is_less expects 1 type arguments, got 0 (…:6:21)` — refuses, but the message names type-arity, not "wrong kind"; naming weakness recorded, not a misverdict |
| fx_redctl_dup.dag | REFUSE (two providers for one path, naming both) | rc=1 REFUSE | `duplicate declaration 'dup' in module 'fixtures.sk11_regression.fx_redctl_dup' … (…:7:1)` AND `(…:8:1)` — both sites named. This is the existing duplicate check (record out_of_scope keeps duplicate checks until the index refuses duplicates itself); row records the current answer honestly. |
| fx_redctl_probe_home.dag + fx_redctl_probe_caller.dag | ACCEPT (cross-module full path, no import) | rc=0 ACCEPT | caller path `fixtures.sk11_regression.fx_redctl_probe_home.probe` binds with no import |
| (transient) same caller after moving probe to module …fx_redctl_probe_moved | REFUSE old path / ACCEPT new path | rc=1 / rc=0 | old path: `unresolved qualified reference 'fixtures.sk11_regression.fx_redctl_probe_home.probe': nothing in scope binds its root and no loaded module declares the path (…:5:77)`; new path accepts — the path reads the declaration's home, not the file text. The moved file was transient in the probe run and is not committed; the refusal text and the accepted pre-move twin are the witnesses. |
| (transient) two files declaring module fixtures.sk11_regression.fx_redctl_dup each with `fn dup` | REFUSE, naming both files | rc=1 REFUSE | `module fixtures.sk11_regression.fx_redctl_dup is declared in both fixtures/sk11_regression/fx_redctl_dup.dag and fixtures/sk11_regression/fx_redctl_dup_a.dag` (demand-acquire). Transient probe files, not committed. |

## v1-one-type-checker — declared return position (first slice position)

Recorded type facts at the position, saved with the exact version (head c57b6cd4f74 + binary af66a3baf5c3 above):
the qualified call `std.algebra.list_head(xs: hits)` at the declared-return position of
`fn bad_position(hits: List<Int>) -> Int` carries produced type `Node(Optional<Primitive(Int)>)`
against declared `Primitive(Int)`.

| fixture | expect | result | diagnostic (verbatim, located) |
| --- | --- | --- | --- |
| fx_redctl_invalidpos.dag | REFUSE (invalid program through the normal compiler) | rc=1 REFUSE | `value does not inhabit its declared type at the declared return: declared 'Primitive(Int)', produced 'Node(Optional<Primitive(Int)>)' (…:7:14)` |
| fx_redctl_rightkind.dag (valid twin, same call shape) | ACCEPT | rc=0 ACCEPT | match arms bind the instantiated Optional<Int> result with no import |

The refusal above is the saved record of v1's recorded type facts at this position (its diagnostic
prints both sides); the accepted twin shows the same facts bind when they agree. This is the
first-slice snapshot only: the item's handback (every declared position uses the one checker,
name recovery / value-type reconstruction / per-position rules deleted, no undecided required
check accepted) is not met by this PR and no acceptance is requested for it.

## Qualified non-callable controls (side-chat P2, #17701)

`qualified_owner_callable_candidates` admits a qualified declaration by "has params or an
inferred type". These two controls call a qualified NON-callable declaration with otherwise
compatible actuals, beside the accepted callable twin `fx_redctl_rightkind.dag`. Both are
refused by EXISTING downstream authorities, so no new wall is added:

| fixture | expect | result | diagnostic (verbatim, located) |
| --- | --- | --- | --- |
| fx_redctl_noncallable_type.dag (calls the qualified record type `fixtures.sk11_regression.fx_gen_mod.Sk11Box` as if callable) | REFUSE | rc=1 REFUSE | `effect summary incomplete: call to 'fixtures.sk11_regression.fx_gen_mod.Sk11Box' in fixtures.sk11_regression.fx_redctl_noncallable_type.call_the_type has no established callee identity, so its effects cannot be joined (…:6:64)` |
| fx_redctl_noncallable_row.dag (calls the qualified variant row `std.optional.Present` with a named argument its declared parameter list does not carry) | REFUSE | rc=1 REFUSE | `call shape mismatch calling 'std.optional.Present': no parameter named 'value' (declared: [T]) (…:6:30)` |

Executed on the candidate binary for this head (sha256 in the PR comment); the accepted
callable twin above shows the same call shape accepted when the target is callable.

## P2 callable-kind rows (manager msg_2f63eac8), measured 2026-01-20

Pre-gate RED, executed on a release build of pre-gate head 909053beea7
(/tmp/sk11-pregate-bin, sha256 603f735e991fdcd5...): the qualified DATA ROW is
ADMITTED as a callable by the candidate gate. Proof, from the refusal causes the
checker then raises downstream of admission:
  fx_redctl_noncallable_row  (std.optional.Present(value: 1))  rc=1
    "call shape mismatch calling 'std.optional.Present': no parameter named 'value'
     (declared: [T])" - the row's TYPE-parameter list was used as its PARAMETER list.
  fx_redctl_noncallable_row_named (std.optional.Present(T: 1)) rc=1
    "effect summary incomplete: ... calls std.optional.Present, whose identity is
     established but names no registry row" - admitted; dies at the effects join.
  fx_redctl_noncallable_row_pos (std.optional.Present(1))      rc=1
    "call shape mismatch: too many positional arguments: 1 supplied, 0 positional
     parameter(s) declared" - admitted, shape-checked against an empty param list.
  fx_redctl_noncallable_type (fx_gen_mod.Sk11Box(value: 1))    rc=1
    "no established callee identity" - the TYPE was never admitted pre-gate either;
    this control pins the behaviour, it shows no pre/post flip.
An earlier observation "Present(T: 1) ACCEPT rc=0" on the 11a1632f1eeccf22 binary
was lost with that /tmp binary and is NOT reproducible on the current fixture form;
it is retracted. The admission defect shows as the shape/registry causes above.

At the gate head (own-tree binary 99175e1bbaa756d8..., earlier equal-behaviour build
8276158a770ea41b): all four refuse with "effect summary incomplete: call to '...' has
no established callee identity" - refused AT ADMISSION by declaration kind, the
shape-cause population is gone. Accepted twins unchanged: fx_redctl_rightkind rc=0,
fx_data_home rc=0, fx_data_caller rc=0 (data VALUE calls, census arm of the one
predicate).

## Import-gate trim (manager msg_6a20bbb0), head 46b7f928ded

The four fx_gen_mod { Sk11Box } imports (row/_named/_pos/_type) were vestigial from the
let-form drafts and deleted. All four controls re-executed WITHOUT the import:
head binary 99175e1bbaa756d8... (tree 46b7f928ded, dirty 0): all four refuse at admission
("no established callee identity", kind cause); accepted twins fx_redctl_rightkind and
fx_redctl_probe_caller rc=0. Pre-gate binary 603f735e991fdcd5...: three row forms still
carry the admission proof (shape/registry causes); type control refuses both sides (pin).
No finding: the type control's full-path callee still resolves without the import
(refusal is at callee identity, not resolution). Import gate now TOTAL=3, exactly the
admitted control subjects: fx_r1c_import (+std.algebra.list_head), fx_txt_bare_use
(+v2.std.text.String), fx_data_caller (+fixtures.sk11_regression.fx_data_home.sk11_rows).

## Caret specimen (owner: #17683, tidy-wren-636)

fx_caret_local.dag: REFUSE (rc=1) on main-built - "call shape mismatch calling function value
'discriminant': named argument 'v' is not supported" at fx_caret_local.dag:6:5 (their RED on
main dc9c6d2d, tree b0a71133c95, binary 2a485bec; and my twin rows: verdict unmoved across
the #17701 arms). GREEN on #17683 head 18874817f7f (tree 157f1b23a14, binary 719e43bc, rc=0,
0 blocking) with the discriminating leg: the emitted body keeps the local discriminant
shadower un-called and lowers the caret to the canonical std.reflection.discriminant.
Executed by tidy-wren-636: https://github.com/gunb-ai/gunbc/pull/17683#issuecomment-7598243654
This PR keeps the dotted-form pins (fx_dotted_local/_2, accept) and cites #17683 as caret owner.

## Catch-up merge of origin/main d2de35b59df (2026-12-12)

Single merge per manager msg_0122821a. All 11 conflicted .dag auto-merged clean; stage0
mirrors taken from main then regenerated by the heal loop with the fresh in-tree binary
(sha256 66158a9879bbd99ded86540ba554c74f979bff472318966caa1e82fadab894e8), landing at
heal-check: FixedPoint mirrors=181 artifacts=11. Three earlier heal invocations died
silently (exit 1, no output); the cgroup memory.events shows oom 9 oom_kill 3 — memory,
not repair logic (stern-ant ruling 4). Import gate TOTAL=3 at the merge; see the gate
section below for how each of the three is resolved.

### txt rows: ledger-vs-main correction (stern-ant ruling 3)

Both txt fixtures were added on THIS branch; the earlier "BEFORE (main d2de35b59df)
accepted" rows were never true on main. Verified by execution: a main-only build
(d2de35b59df, binary 4f9fd014117ee94e...) refuses fx_txt_bare_use (rc=1, 2 blocking)
and fx_txt_kernel_use (rc=1) — and both already refuse at ed6f033cbc3^ (9aed02c7ffc)
and at 39ee17ca031^ (7d30a1b1843), so #17840 is ruled out: the refusals are main's
state across the whole range, and by the fixtures' own comments (fx_txt_kernel_use
"must refuse BEFORE and AFTER") main refusing is CORRECT. The branch supplied the
AFTER accept via its own checker repairs; the merge keeps those repairs, so the AFTER
rows below hold at the head, not on main.

### Import gate: three to zero (stern-ant ruling 2)

- fx_r1c_import.dag — deleted; the qualified twin fx_r1c_noimp.dag (refuse) and
  fx_data_qualified.dag (accept) carry both sides.
- fx_data_caller.dag — deleted; fx_data_qualified.dag carries the accepted twin.
- fx_txt_bare_use.dag — deleted as a NEW FILE; the imported-bare-String shape is the
  in-tree consumer src/v2/std/text.dag (the drift-watch match in
  emit_orchestration.dag), which compiles clean at the head; plus the tree row
  fx_txt_kernel_use documents the kernel/non-kernel fork still refusing.
Import gate TOTAL=0 after this commit (was 3; the ledger paragraph above that says
"TOTAL=3, exactly the admitted control subjects" is superseded).

### Witness arm payload: use-site instantiation (stern-ant ruling 1)

The imported-producer shape (producer's bare `Witness<Bool>` return annotation naming an
imported container) reached the `:418`-style fallback in 04_patterns.dag::lookup_variant_in_type's
qualified Disj branch — expanded_scrut not Disj, name matched, child returned
un-instantiated — so the arm payload bound the declaration's type parameter, not the
use-site argument. Fixed at the root: when the resolved head is a parameterised
declaration and the scrutinee node carries exactly that many type children, instantiate
the declaration under the scrutinee's use-site type arguments (expand_scrut_from_decl)
and find the arm there; no fallback to the un-instantiated declaration child.
Rows at head binary (below):
- n3_negative (imported producer)  REFUSE rc=1 naming Primitive(Bool) @ no carrier
  (was Primitive(C) — the misbinding; manager ruling 1 fix target).
- qn3_negative (qualified producer) REFUSE rc=1 naming Primitive(Bool).
- n3_positive / q18 / pE / pG  ACCEPT rc=0.
- n1/qn1 (arm names nothing the path declares) REFUSE rc=1; n2 (foreign coproduct
  spelled Witness under std's qualified arms) REFUSE rc=1 — owner identity, not spelling.
Pre-existing widening, NOT fixed here (recorded as a sighting on
dag/gunbc/recurring_failure_mode/declared_type_wall_keyed_on_the_value_being_a_kernel.dag):
the condition position accepts a bare unbound type parameter (`fn c<T>(x: T) -> Bool { if x ... }`
compiles rc=0 on a main-only build); it surfaced because the instantiation fix makes the
imported shape's arms reach the checker with the use-site type.
