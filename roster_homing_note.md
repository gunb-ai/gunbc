# Homing note for the bare roster heads — from PR 4 (#17423) door measurement

All seven roster heads (filter, fold, map, any, all, concat, count) have declared homes: the
std.algebra AlgebraFieldTemplate rows (per fierce-heron-757's measurement; correction to the
first version of this note, which said concat/count had "no fn home"). concat and count are the
roster's two RosterFreeMonoidPrimitiveCall rows and their homes are the AlgebraFieldTemplate rows
`collection_concat_shape` (dag/std/algebra.dag:462, name: "concat") and `collection_count_shape`
(name: "count") — same row-kind home as the fold-family rows for fold/any/filter/map/all. There is
no separate `fn concat` / `fn count` declaration; the row path is the home a QualifyHead rewrite
names, for all seven heads alike.

Door measurement behind this note (resolve.dag `collection_roster_template_visible`): the surviving
gated door binds a bare concat/count head to its row's path ONLY when the referencing module itself
imports or declares that row (imported_origins answers the row's leaf, or declared_in owns its
module) — an import/own-declaration visibility gate, NOT one of the four deleted arms. Nine corpus
modules already carry that provenance (std.decl_index, std.data_initializer_identity,
std.lens_verdict, std.kind, std.type_binder, std.arrow_signature, std.project_to_core_predicate,
std.compilers.body_lowering, std.compilers.lexing). For the rest, homing = give the module the row
provenance (or full-path the head to the row path).

Census of "none" sites by head (population the homing lane must clear, roster_none_sites.tsv):
fold 540, concat 207, count 91, any 40, filter 40, map 23, all 6 — 947 sites over 163 files.

## Addendum 2026-12-05 (post-rung, corrected per operator msg_64a3a11a): 'first' is primitive-authority class, not roster

An earlier version of this addendum called bare `first` @ dag/extdeps/uri_path.dag 7872..7877 a roster-table head. Wrong: main's collection roster has exactly seven rows (all, any, concat, count, filter, fold, map); there is no first row (std.algebra collection_first_shape is a template row, not a roster row; uri_path imports only collection_concat_shape/collection_count_shape). `first` is a primitive-contract name (dag/std/primitives.dag:347 first_contract, name field "first", in the contracts list :759) — on main the deleted AmbientPrimitiveAuthority arm answered it (code read). **Corrected by execution:** the like-for-like base' run (main 861afd6059b + only the list_introduction qualification, all four arms present) refuses at the IDENTICAL site dag/extdeps/uri_path.dag 7872..7877, so NO arm answered it on main — the refusal is main-side, not deletion-introduced, and it is NOT homing population.

Consequence for homing: the deleted primitive-authority arm has its OWN population, distinct from the seven roster heads. Source census (parsed, same grep method and the same n7 import-closure read set of 2134 files; limits: per-file classification, wildcard imports read as no-binding, dotted method forms skipped, comment/string hits crude) gives upper-bound "none" counts: primitive-only heads 5956 sites / 605 files — join 2053, to_string 635, split 398, string_contains 340, substring 327, starts_with 293, string_length 280, map_insert 205, flat_map 167, first 141, parse_int 104, char_at 102, empty_map 102, get 101, append 99, reverse 90, replace 82, map_get 69, ends_with 58, skip 46, and a tail to 45 heads. Upper-bound caveats: the arm answered a site only when its row carried the symbol_index primitive-contract mark and the row-name join held, and no other tier bound the head — heads main is KNOWN to have refused even with the arm (to_string @ body_lowering_fold pre-#17459, string_length @ qualified_name pre-#17452) prove the per-head answer is admission-mark dependent, so per-head real numbers need the resolver, not grep. The seven-roster-heads population above (947) is unchanged; the arm's none-counts for those seven heads on this census (concat 4237, fold 2282, filter 713, map 654, any 555, count 503, all 145) OVERLAP the roster census (visibility decided which arm answered) — read them as the roster population's superset, not extra primitive work.

Same-name module conflation caveat applies unchanged to all file-level counts.
