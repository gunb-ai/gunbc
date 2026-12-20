# Full-path direct read never sees field annotations or generic-argument positions

Found while taking over #18237 (node `gunbc.plans.names_without_imports`, piece
`v1_one_type_checker`). Out of scope for that PR by manager ruling (stern-ant-257,
2026-12-19); recorded here so it can be routed as its own leaf. Same family as the
node's defect class: a name v1 answers for without reading what was authored.

## What the sweep covers

`annotation_full_path_direct_read_diagnostics`
(`src/v1/04_infer.dag:16352`, called from the diagnostics chain at `src/v1/04_infer.dag:19813`) builds the census
(`module_path + "." + item_name` -> item node) and then walks each module item:

- `annotation_node_reference_errors(item)` -> reads `item.type_annotation` only
  (`src/v1/04_infer.dag:16381-16386`);
- `item.params` -> `annotation_param_reference_errors`
  (`src/v1/04_infer.dag:16370`, and `src/v1/04_infer.dag:16395` for the reader itself);
- `item.children` -> the same two readers
  (`src/v1/04_infer.dag:16371-16373`, again only through `annotation_node_reference_errors` and the param reader);
- inside an annotation: the expression's own name, `expr.params`, and `expr.children`,
  the last two routed through `annotation_param_reference_errors`
  (`src/v1/04_infer.dag:16388-16393`: own name `:16389`, `expr.params` `:16390`, `expr.children` `:16391`).

Line numbers were re-derived against the post-merge tree at `b359bc7d449` (merge of
`origin/main` `6888b87c5a0`); the `.dag` files are the authority and heal_repair
regenerates only the `src/v1/stage0/src/` mirrors, so these stay good across a heal.

Every reader reaches `read_full_path_type` only through a node's `type_annotation`
field.

## The two blind positions

1. **Record/constructor field annotations.** `make_field_node`
   (`src/v1/00_core.dag:1172`, children built at `:1173`, `type_annotation: none` at `:1180`) stores a field's type as `children[0]`
   (`let children = match default_value { Present { value: dv } => [type_expr, dv]  Absent => [type_expr] }`)
   and sets `params: []`, `type_annotation: none`. The sweep hands a
   field item to `annotation_node_reference_errors` (which matches on
   `type_annotation`, so `Absent` -> `[]`) and to `c.params` (fields carry no params).
   The type expression at `children[0]` - where a full path actually lives - is never
   read. So `type S { f: a.b.Thing }` cannot be direct-read at all.

2. **Generic-argument positions.** `annotation_type_expr_reference_errors` recurses
   into `expr.children` (`src/v1/04_infer.dag:16391`) but calls
   `annotation_param_reference_errors` on each child, which again requires
   `type_annotation`; a `type_expr_node` child has none. So the argument of
   `optional<a.b.Thing>` (or any arity-bearing head) is never direct-read: only the
   outermost head name is.

Corroborating shape check: `type_annotation: Present` is written at exactly three
grammar sites, all in `src/v1/02_parse.dag` (`:2724`, `:4600`, `:6125`);
`00_core.dag`, `03_normalize.dag`, `04_items.dag`, `04_resolve.dag`, `04_infer.dag`
write it nowhere (`grep -rn "type_annotation: Present"` per file). Params and fields
carry their type as a child node, so "every declared position" today means: the three
`Present` sites, plus param and return type expressions reached by those readers.

## Why the six rows in #18237 do not catch it

`src/v1/tests/src/full_path_annotation_direct_read_test.rs` uses `fn pick(v: <path>)`
and item-level annotations only - head positions of a param annotation. No row puts a
full path in a field annotation or in a generic argument, so all six stay green while
both positions above remain answered by the old per-file search rather than by the
census.

## What a leaf needs

- Direct-read a field's type expression node, not its `type_annotation` (which is
  always `none` there). The accessor already exists: `field_node_type_expr`,
  `src/v1/00_core.dag:1187`, which takes `children |> first`.
- Recurse an annotation's `children` through the *type-expression* reader, not the
  param reader.
- Owed rows: a full path in a field annotation refusing `Missing` by full path, and a
  full path inside `optional<...>` refused / bound by the census rather than by the
  search.
