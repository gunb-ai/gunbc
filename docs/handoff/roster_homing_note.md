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
