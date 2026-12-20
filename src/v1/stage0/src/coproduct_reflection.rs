// CLIPPY ROSTER -- 16 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::disallowed_macros,  // 2
    clippy::missing_const_for_thread_local,  // 2
    clippy::question_mark,  // 1
    clippy::type_complexity,  // 2
    clippy::unnecessary_to_owned,  // 8
    unused_imports,  // 1
)]

use crate::v1_rt::VecCompat;
use im::HashMap;
use std::rc::Rc;

use crate::cli_run::{collect_dag_files_tolerant, extract_module_path, repo_rel, workspace_root};
use crate::module_path_index::parsed_dag_file::{
    dag_parse_refusal_sentence, parse_dag_content_checked, DagParseRefusal,
};
use crate::v1_compiler_infer_env::lookup_binding_by_name;
use crate::v1_compiler_infer_items::{item_kind, ItemKind};
use crate::v1_interpreter::{
    fields_get, sorted_fields, str_value, InterpContext, InterpError, InterpResult, Value,
};
use crate::v1_std_core::Cardinality;
use crate::v1_std_core::{
    authored_name_at, expr_literal_string_optional, expr_var_name_at, field_access_spine,
    field_init_node_name_at, field_node_cardinality, field_node_default_value,
    field_node_type_expr, inferred_to_node, param_node_name_at, param_node_type_expr,
    record_lit_expr_optional, source_text_at, Connective, DeclarationMarker, ExprData,
    NewlineIndex, Node, VarBindingKind,
};

type SourceIndices = Rc<HashMap<String, Rc<NewlineIndex>>>;

fn expect_symbol<'a>(value: Option<&'a Value>, what: &str) -> InterpResult<&'a str> {
    match value {
        Some(Value::Str(s)) => Ok(s.as_ref()),
        _ => Err(InterpError::TypeError {
            msg: format!("{what} requires a Symbol argument"),
        }),
    }
}

fn expect_string_lexeme(value: Option<&Value>, what: &str) -> InterpResult<String> {
    let val = value.ok_or_else(|| InterpError::TypeError {
        msg: format!("{what} requires a lexeme argument"),
    })?;
    match val {
        Value::Str(s) => Ok(s.to_string()),
        _ => {
            let items = crate::v1_interpreter::free_monoid_to_vec(val).ok_or_else(|| {
                InterpError::TypeError {
                    msg: format!("{what} requires a String lexeme"),
                }
            })?;
            let mut spelling = String::new();
            for item in items {
                match item {
                    Value::Int(c) => match u32::try_from(c).ok().and_then(char::from_u32) {
                        Some(ch) => spelling.push(ch),
                        None => {
                            return Err(InterpError::TypeError {
                                msg: format!(
                                    "{what} lexeme element {c} is not a Unicode scalar value"
                                ),
                            });
                        }
                    },
                    _ => {
                        return Err(InterpError::TypeError {
                            msg: format!("{what} lexeme contains non-Char element"),
                        });
                    }
                }
            }
            Ok(spelling)
        }
    }
}

pub fn eval_symbol_intern_lexeme(
    _ctx: &InterpContext,
    args: &[(Option<String>, Value)],
) -> InterpResult<Value> {
    let spelling = expect_string_lexeme(args.first().map(|(_, v)| v), "symbol_intern_lexeme")?;
    Ok(str_value(spelling))
}

pub fn eval_symbol_lexeme(
    _ctx: &InterpContext,
    args: &[(Option<String>, Value)],
) -> InterpResult<Value> {
    let sym = expect_symbol(args.first().map(|(_, v)| v), "symbol_lexeme")?;
    Ok(str_value(sym))
}

fn nullary_connective_variant(ctx: &InterpContext, name: &str) -> Value {
    Value::Variant {
        type_name: ctx.sym("Connective"),
        variant_name: ctx.sym(name),
        fields: Rc::new(vec![]),
    }
}

fn atom_connective_variant(ctx: &InterpContext, identity: &str) -> Value {
    Value::Variant {
        type_name: ctx.sym("Connective"),
        variant_name: ctx.sym("Atom"),
        fields: Rc::new(vec![(ctx.sym("identity"), str_value(identity.to_string()))]),
    }
}

fn node_kind_type_node(ctx: &InterpContext, connective: Value) -> Value {
    Value::Variant {
        type_name: ctx.sym("NodeKind"),
        variant_name: ctx.sym("TypeNode"),
        fields: Rc::new(vec![(ctx.sym("connective"), connective)]),
    }
}

fn synthetic_occurrence(ctx: &InterpContext) -> Value {
    Value::Variant {
        type_name: ctx.sym("NodeOccurrenceIdentity"),
        variant_name: ctx.sym("OccurrenceSynthetic"),
        fields: Rc::new(vec![]),
    }
}

fn node_record(ctx: &InterpContext, kind: Value, children: Vec<Value>) -> Value {
    Value::Record {
        type_name: ctx.sym("Node"),
        fields: Rc::new(sorted_fields(vec![
            (ctx.sym("kind"), kind),
            (
                ctx.sym("children"),
                crate::v1_interpreter::list_value(children),
            ),
            (ctx.sym("occurrence_id"), synthetic_occurrence(ctx)),
        ])),
    }
}

fn edge_named(ctx: &InterpContext, name: &str, target: Value) -> Value {
    Value::Record {
        type_name: ctx.sym("Edge"),
        fields: Rc::new(sorted_fields(vec![
            (
                ctx.sym("label"),
                Value::Variant {
                    type_name: ctx.sym("EdgeLabel"),
                    variant_name: ctx.sym("Authored"),
                    fields: Rc::new(vec![(ctx.sym("name"), str_value(name.to_string()))]),
                },
            ),
            (ctx.sym("target"), target),
        ])),
    }
}

fn unit_type_node(ctx: &InterpContext) -> Value {
    node_record(
        ctx,
        node_kind_type_node(ctx, nullary_connective_variant(ctx, "Conj")),
        vec![],
    )
}

fn type_expr_authored_name(
    si: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    type_expr: &Rc<Node>,
) -> String {
    if type_expr.connective == Connective::Conj
        && type_expr.type_annotation.is_some()
        && type_expr.children.len() == 1
    {
        return type_expr_authored_name(si, &type_expr.children[0]);
    }
    let name = authored_name_at(si.clone(), type_expr.clone());
    if !name.is_empty() {
        return name;
    }
    if !type_expr.name.is_empty() {
        return type_expr.name.clone();
    }
    if let Some(inferred) = type_expr
        .inferred
        .as_ref()
        .and_then(|inf| inferred_to_node(inf.clone()))
    {
        let inferred_name = authored_name_at(si.clone(), inferred.clone());
        if !inferred_name.is_empty() {
            return inferred_name;
        }
        if !inferred.name.is_empty() {
            return inferred.name.clone();
        }
    }
    String::new()
}

fn marshal_type_expr_ref(
    ctx: &InterpContext,
    si: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    type_expr: &Rc<Node>,
) -> InterpResult<Value> {
    let name = type_expr_authored_name(si, type_expr);
    if name.is_empty() {
        return Err(InterpError::TypeError {
            msg: "marshal_type_expr_ref: empty authored type name".to_string(),
        });
    }
    Ok(node_record(
        ctx,
        node_kind_type_node(ctx, atom_connective_variant(ctx, &name)),
        vec![],
    ))
}

fn marshal_variant_arm_target(
    ctx: &InterpContext,
    si: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    variant: &Rc<Node>,
) -> InterpResult<Value> {
    if variant.children.is_empty() {
        return Ok(unit_type_node(ctx));
    }
    let mut edges = Vec::with_capacity(variant.children.len());
    for field in variant.children.iter() {
        let field_name = authored_name_at(si.clone(), field.clone());
        let type_expr = field
            .inferred
            .as_ref()
            .and_then(|inf| inferred_to_node(inf.clone()))
            .unwrap_or_else(|| field_node_type_expr(field.clone()));
        let target = marshal_field_binder(ctx, si, field, &field_name, &type_expr)?;
        edges.push(edge_named(ctx, &field_name, target));
    }
    Ok(node_record(
        ctx,
        node_kind_type_node(ctx, nullary_connective_variant(ctx, "Conj")),
        edges,
    ))
}

fn core_edge_value(ctx: &InterpContext, marker: &str, target: Value) -> Value {
    Value::Record {
        type_name: ctx.sym("Edge"),
        fields: Rc::new(sorted_fields(vec![
            (
                ctx.sym("label"),
                Value::Variant {
                    type_name: ctx.sym("EdgeLabel"),
                    variant_name: ctx.sym("StructuralLabel"),
                    fields: Rc::new(vec![(
                        ctx.sym("label"),
                        Value::Variant {
                            type_name: ctx.sym("StructuralEdgeLabel"),
                            variant_name: ctx.sym("CoreMarker"),
                            fields: Rc::new(vec![(
                                ctx.sym("marker"),
                                Value::Variant {
                                    type_name: ctx.sym("CoreEdgeLabel"),
                                    variant_name: ctx.sym(marker),
                                    fields: Rc::new(vec![]),
                                },
                            )]),
                        },
                    )]),
                },
            ),
            (ctx.sym("target"), target),
        ])),
    }
}

// ONE std.optional LAYER over a payload: an Instantiation whose head is the declaration reference
// std.optional.Optional and whose second child is the payload, the node v2.std.optional_layers
// wrap_type_node_occupancy builds at depth one (differential claim:
// test.claim.decl_facts_field_binder_witness). The reference is the marked carrier of
// v2.std.qualified_name declaration_reference_node: a Conj whose one DeclarationReferenceEdge targets
// the segment spine v2.std.node fold_list_node builds over synthetic atoms.
fn optional_layer_node(ctx: &InterpContext, payload: Value) -> Value {
    let mut spine = node_record(
        ctx,
        node_kind_type_node(ctx, nullary_connective_variant(ctx, "Conj")),
        vec![],
    );
    for segment in ["Optional", "optional", "std"] {
        spine = node_record(
            ctx,
            node_kind_type_node(ctx, nullary_connective_variant(ctx, "Conj")),
            vec![
                edge_named(ctx, "fold_list_node_head", atom_identity_node(ctx, segment)),
                edge_named(ctx, "fold_list_node_tail", spine),
            ],
        );
    }
    let reference = node_record(
        ctx,
        node_kind_type_node(ctx, nullary_connective_variant(ctx, "Conj")),
        vec![core_edge_value(ctx, "DeclarationReferenceEdge", spine)],
    );
    node_record(
        ctx,
        node_kind_type_node(ctx, nullary_connective_variant(ctx, "Instantiation")),
        vec![
            edge_positional(ctx, reference),
            edge_positional(ctx, payload),
        ],
    )
}

// A DECLARED FIELD IS A BINDER NODE, the one shape v2.std.node_query binder_node builds and
// declared_field_list reads: a Conj of a BinderTypeEdge to the field's type and, when the field
// declares a default, a BinderDefaultEdge. An optional field (`f: T?`) targets one std.optional layer over its
// type (optional_layer_node), as declared_field_cardinality_of_target decodes. A literal default is a
// ComputationNode { Value } over the atom of its own spelling. Every non-literal default REFUSES
// (TypeError): the host cannot elaborate it, and none comes out as no default, which would be a
// silent loss of a declared fact.
fn marshal_field_binder(
    ctx: &InterpContext,
    si: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    field: &Rc<Node>,
    field_name: &str,
    type_expr: &Rc<Node>,
) -> InterpResult<Value> {
    let mut type_target = marshal_type_expr_ref(ctx, si, type_expr)?;
    if matches!(
        field_node_cardinality(field.clone()),
        Cardinality::CardOptional
    ) {
        type_target = optional_layer_node(ctx, type_target);
    }
    let mut edges = vec![core_edge_value(ctx, "BinderTypeEdge", type_target)];
    // A parsed field keeps its default in `body`; a normalized one (make_field_node) as child 1.
    if let Some(default) = field
        .body
        .clone()
        .or_else(|| field_node_default_value(field.clone()))
    {
        // A literal is an elaborated value: ComputationNode { Value } over the atom of its own
        // spelling (a string keeps its quotes, so "false" is not false). Anything else refuses.
        let spelling = literal_source_lexeme(&default, si);
        let target = match default.expr_data.as_ref() {
            ExprData::ExprLiteral { value, .. } => {
                let lexeme = spelling.or_else(|| match value.as_ref() {
                    crate::std_syntax::LiteralValue::LitStr { value: s, .. } => {
                        Some(format!("\"{s}\""))
                    }
                    crate::std_syntax::LiteralValue::LitInt { value: n, .. } => Some(n.to_string()),
                    crate::std_syntax::LiteralValue::LitBool { value: b, .. } => {
                        Some(b.to_string())
                    }
                    crate::std_syntax::LiteralValue::LitFloat { value: f, .. } => Some(f.clone()),
                    _ => None,
                });
                lexeme.map(|l| {
                    node_record(
                        ctx,
                        node_kind_computation_node(ctx, nullary_behavior_variant(ctx, "Value")),
                        vec![edge_positional(ctx, atom_identity_node(ctx, &l))],
                    )
                })
            }
            // binder_node carries an ELABORATED default. The host cannot elaborate a non-literal
            // expression, and reflecting its source text as the same BinderDefaultEdge would give
            // that edge two meanings by producer, so every non-literal default refuses below.
            _ => None,
        };
        let Some(target) = target else {
            return Err(InterpError::TypeError {
                msg: format!(
                    "marshal_field_binder: field `{field_name}` declares a default that is not a literal; the host cannot express it as binder_node's elaborated default, so it refuses rather than reflecting it as source text or as no default"
                ),
            });
        };
        edges.push(core_edge_value(ctx, "BinderDefaultEdge", target));
    }
    Ok(node_record(
        ctx,
        node_kind_type_node(ctx, nullary_connective_variant(ctx, "Conj")),
        edges,
    ))
}

pub fn marshal_disj_type_item(
    ctx: &InterpContext,
    si: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    item: &Rc<Node>,
) -> InterpResult<Value> {
    if item.connective != Connective::Disj {
        return Err(InterpError::TypeError {
            msg: "marshal_disj_type_item: type is not a closed coproduct (Disj)".to_string(),
        });
    }
    let mut edges = Vec::with_capacity(item.children.len());
    for child in item.children.iter() {
        let label = authored_name_at(si.clone(), child.clone());
        let target = marshal_variant_arm_target(ctx, si, child)?;
        edges.push(edge_named(ctx, &label, target));
    }
    Ok(node_record(
        ctx,
        node_kind_type_node(ctx, nullary_connective_variant(ctx, "Disj")),
        edges,
    ))
}

pub(crate) fn data_item_declared_type_name(
    item: &Rc<Node>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> String {
    match item.type_annotation.as_ref() {
        Some(ann) => {
            let authored = authored_name_at(source_indices.clone(), ann.clone());
            if authored.is_empty() {
                ann.name.clone()
            } else {
                authored
            }
        }
        None => String::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDeclTypeRow {
    pub module_path: String,
    pub decl_name: String,
    pub type_name: String,
    pub rel_path: String,
}

/// Every source this walk ACCOUNTED FOR, whether or not it declared any `data`.
///
/// EXISTENCE BEFORE MEANING. A consumer asking "is every declared row rostered" cannot answer
/// from the rows alone: a source that contributed no row and a source the walk never reached
/// render identically in a list of rows, and "it did not parse" is not an exclusion policy. The
/// module inventory is therefore returned beside the rows, so a caller can join it against the
/// files on disk and refuse, naming the source, for anything unaccounted.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DataDeclTypePopulation {
    pub rows: Vec<DataDeclTypeRow>,
    /// `(module_path, rel_path)` for every module this walk read, in path order.
    pub accounted_modules: Vec<(String, String)>,
}

fn edge_positional(ctx: &InterpContext, target: Value) -> Value {
    Value::Record {
        type_name: ctx.sym("Edge"),
        fields: Rc::new(sorted_fields(vec![
            (
                ctx.sym("label"),
                Value::Variant {
                    type_name: ctx.sym("EdgeLabel"),
                    variant_name: ctx.sym("Positional"),
                    fields: Rc::new(vec![]),
                },
            ),
            (ctx.sym("target"), target),
        ])),
    }
}

fn atom_identity_node(ctx: &InterpContext, identity: &str) -> Value {
    node_record(
        ctx,
        node_kind_type_node(ctx, atom_connective_variant(ctx, identity)),
        vec![],
    )
}

fn nullary_behavior_variant(ctx: &InterpContext, name: &str) -> Value {
    Value::Variant {
        type_name: ctx.sym("Behavior"),
        variant_name: ctx.sym(name),
        fields: Rc::new(vec![]),
    }
}

fn node_kind_computation_node(ctx: &InterpContext, behavior: Value) -> Value {
    Value::Variant {
        type_name: ctx.sym("NodeKind"),
        variant_name: ctx.sym("ComputationNode"),
        fields: Rc::new(vec![(ctx.sym("behavior"), behavior)]),
    }
}

fn literal_source_lexeme(
    node: &Rc<Node>,
    si: &Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> Option<String> {
    let index = si.get(&node.span.file)?;
    let text = source_text_at(index.clone(), node.span.clone());
    if text.is_empty() {
        None
    } else {
        Some(text)
    }
}

/// Locked whole-tree declaration-fact carrier (neat-fox-279 / #5966 follow-up).
#[derive(Debug, Clone)]
pub struct DeclFactRaw {
    pub qualified_name: String,
    pub name: String,
    pub kind: ItemKind,
    pub node: Rc<Node>,
    pub rel_path: String,
    pub source_indices: SourceIndices,
}

/// Qualified name for `decl_facts` / `decl_index`: the module's OWN qualified name, `v2.` included,
/// matching `v2.std.decl_index.qualified_name_from_module`. Stripping the layer prefix made
/// `v2.std.integer.Int` and `std.integer.Int` share one key (two declarations, one identity).
pub(crate) fn decl_qualified_name(module_name: &str, name: &str) -> String {
    if module_name.is_empty() {
        name.to_string()
    } else {
        format!("{module_name}.{name}")
    }
}

/// Why a declared pool root contributed no `.dag` files. THREE STATES, NOT ONE: different
/// causes, different fixes; one "contributed zero files" answer would re-commit the state-space
/// conflation this refusal exists to close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolRootDefect {
    /// The path does not exist. A typo, or a directory that moved out from under the root.
    Missing,
    /// The path exists and is a FILE. By far the likeliest mistake: an author writes a module's
    /// path without `.dag`, or means one module where a root can only be a directory.
    /// `dag/extdeps/external_authority` was exactly this, inert since written, and nothing could
    /// say so.
    NamesFile,
    /// The path is a directory and holds no `.dag` file anywhere beneath it.
    DirectoryHasNoDagFiles,
}

impl PoolRootDefect {
    fn cause(self) -> &'static str {
        match self {
            PoolRootDefect::Missing => "the path does not exist",
            PoolRootDefect::NamesFile => {
                "this names a FILE; a pool root must be a directory (a module path with `.dag`                  omitted is the usual cause -- name the directory that contains it)"
            }
            PoolRootDefect::DirectoryHasNoDagFiles => {
                "the directory exists but holds no .dag file beneath it"
            }
        }
    }
}

/// Classify one declared pool root. `None` means it contributes at least one `.dag` file.
pub fn classify_pool_root(root: &str) -> Option<PoolRootDefect> {
    let root_path = workspace_root().join(root);
    if !root_path.exists() {
        return Some(PoolRootDefect::Missing);
    }
    if !root_path.is_dir() {
        return Some(PoolRootDefect::NamesFile);
    }
    if !crate::cli_run::dag_tree_holds_any_file(&root_path) {
        return Some(PoolRootDefect::DirectoryHasNoDagFiles);
    }
    None
}

/// The refusal every parse-only pool walk takes before it walks: typed, located, counted.
///
/// LOCATED is the root string the author wrote (the thing they can fix); COUNTED is every
/// offending root in one answer, so three bad roots take one round-trip. Returns `None` when
/// every root contributes.
///
/// THE DEFECTS CROSS THE SEAM. The earlier shape returned `Option<String>`: the three states were
/// formatted into prose here and no consumer could match on them -- a carrier named for a rung it
/// did not occupy, the enum's distinction unavailable to every reader of the error. The prose is
/// now DERIVED from the defects at display time (`InterpError::PoolRootContributesNothing`), the
/// one direction that cannot lose them.
pub fn pool_root_defects(pool_roots: &[String]) -> Vec<(String, PoolRootDefect)> {
    pool_roots
        .iter()
        .filter_map(|r| classify_pool_root(r).map(|d| (r.clone(), d)))
        .collect()
}

/// Render the defects a caller collected. One row per offending root, cause included, so the
/// message names what to fix rather than that something is wrong.
pub fn pool_root_refusal_message(
    defects: &[(String, PoolRootDefect)],
    declared: usize,
    caller: &str,
) -> String {
    let rows: Vec<String> = defects
        .iter()
        .map(|(r, d)| format!("  root {:?}: {:?} -- {}", r, d, d.cause()))
        .collect();
    format!(
        "{caller} was given {declared} declared pool root(s), {bad} of which contribute no .dag files. A root that contributes nothing is not a narrower pool -- it is a pool that silently lost part of its subject, so every row over it keeps passing on a population smaller than its author declared, and nothing says so. Fix or delete each root named below.\n{rows}",
        bad = defects.len(),
        rows = rows.join("\n")
    )
}

fn corpus_dag_files_for_roots(
    roots: &[String],
) -> Vec<crate::cli_run::derived_row_roster::AcquiredDag> {
    let ws = workspace_root();
    let mut files = Vec::new();
    for root in roots {
        let root_path = ws.join(root);
        if root_path.is_dir() {
            collect_dag_files_tolerant(&root_path, &mut files)
                .unwrap_or_else(|cause| panic!("acquiring {root}: {cause}"));
        }
    }
    files.sort();
    files
}

/// Whole-tree declaration-fact walk with corpus file counters (parse-only, non-test boundary).
#[derive(Debug, Clone)]
pub struct DeclFactsCorpusWalk {
    pub facts: Vec<DeclFactRaw>,
    /// Non-test `.dag` files visited (includes unparseable and zero-decl files).
    pub files_scanned: usize,
    /// Subset of `files_scanned` that parsed successfully.
    pub files_parsed: usize,
}

// decl_facts_corpus_walk parses every .dag under every pool_root independently,
// taking module_path from each file's own module declaration. It does not consult
// dependency-pool-index / the module source index used by compile/load. Where roots
// shadow the same module path, this producer may emit facts for both the winning
// source and the shadowed stub; compile binds only the winner.
pub fn decl_facts_corpus_walk(pool_roots: &[String]) -> DeclFactsCorpusWalk {
    let mut out = Vec::new();
    let mut files_scanned = 0usize;
    let mut files_parsed = 0usize;
    for file in corpus_dag_files_for_roots(pool_roots) {
        let rel = repo_rel(file.path());
        files_scanned += 1;
        let content = file.read().ok();
        // The acquired bytes, not a second read of the path: a derived roster has no file.
        let filename = file
            .path()
            .file_name()
            .and_then(|s| s.to_str())
            .unwrap_or("?");
        let Some(rows) = decl_facts_of_source(&rel, filename, content.as_deref()) else {
            continue;
        };
        files_parsed += 1;
        out.extend(rows);
    }
    sort_decl_facts(&mut out);
    DeclFactsCorpusWalk {
        facts: out,
        files_scanned,
        files_parsed,
    }
}

/// The refusal of the KEYED declaration read when a file an asked key derives cannot be looked at.
///
/// The census may read the same failure as absence: it counts a population, and a file it cannot
/// parse is not in the population it counted. A read that answers a NAMED key has no such licence,
/// because the answer it then produces -- no rows -- is the answer an absent declaration produces,
/// and nothing above it can tell the two apart. So the keyed projection of the one per-file fold
/// carries WHY instead: the file, the module the key derives it from, and the parse's own words.
/// (Design input, not a patch: the archived keyed-read layer, PR #15607, carried this as
/// `DeclFactsKeyedRefusal`; it predates #15930's shape, where the fold is SHARED with the census,
/// and its `ModuleHeaderDisagrees` arm belongs to a lookup this shape does not have.)
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DeclFactsKeyedRefusal {
    /// The asked key derives THIS file, and it does not answer. `cause` is the parse's located
    /// diagnostic (`file:line:col: message`), or the finding that the file carries no `module`
    /// head, or that no bytes could be read -- each one a file the key names and the read did not
    /// look at.
    FileUnreadable {
        file: String,
        module: String,
        cause: String,
    },
}

/// The refusal as ONE sentence, so the wording lives in the one place that knows the variants and
/// the interpreter's error text can carry it. It says the file and the cause -- the two things a
/// reader needs to act, and precisely the two a caller that dropped the failure could not produce.
pub fn decl_facts_keyed_refusal_sentence(refusal: &DeclFactsKeyedRefusal) -> String {
    match refusal {
        DeclFactsKeyedRefusal::FileUnreadable {
            file,
            module,
            cause,
        } => format!(
            "decl_facts_at: the keyed read of `{module}` could not look at `{file}`, which is where that module is stored; it does not answer: {cause}"
        ),
    }
}

/// The declaration rows of ONE source, TYPED: `Err` with the located reason when the file cannot
/// be read or does not parse, `Ok` with every named top-level item otherwise (`qualified_name` =
/// the file's own module line + name). The ONE per-file fold: the census walk and the keyed read
/// (`keyed_decl_facts`) both project it, so a keyed row is the census row byte for byte -- and the
/// two now differ only in what they DO with the failure this reports, which neither of them invents.
pub(crate) fn decl_facts_of_source_checked(
    rel: &str,
    filename: &str,
    content: Option<&str>,
) -> Result<Vec<DeclFactRaw>, DagParseRefusal> {
    // A source with no bytes is not a file that parsed into nothing, and it is not silence either:
    // it is a refusal the census folds into its own `None` and the keyed read carries.
    let Some(content) = content else {
        return Err(DagParseRefusal::ContentAbsent {
            file: filename.to_string(),
        });
    };
    let module_path = extract_module_path(content).unwrap_or_default();
    let parsed = parse_dag_content_checked(content, filename)?;
    let si = parsed.source_indices;
    let mut out = Vec::new();
    for item in parsed.items.iter() {
        let name = authored_name_at(si.clone(), item.clone());
        if name.is_empty() {
            continue;
        }
        let kind = item_kind(item.clone());
        out.push(DeclFactRaw {
            qualified_name: decl_qualified_name(&module_path, &name),
            name,
            kind,
            node: item.clone(),
            rel_path: rel.to_string(),
            source_indices: si.clone(),
        });
    }
    Ok(out)
}

/// The census's reading of the same fold: `None` when the file cannot be looked at, so the walk
/// skips it. That disposition -- render the parse diagnostic, then absence -- is
/// `parse_dag_content`'s, restated here because the fold is shared and the census is the caller
/// for which absence IS the correct reading (it counts a population, and names its denominator).
/// The keyed read does not come through here.
fn decl_facts_of_source(
    rel: &str,
    filename: &str,
    content: Option<&str>,
) -> Option<Vec<DeclFactRaw>> {
    match decl_facts_of_source_checked(rel, filename, content) {
        Ok(rows) => Some(rows),
        Err(refusal @ DagParseRefusal::ParseDiagnostic { .. }) => {
            eprintln!("{}", dag_parse_refusal_sentence(&refusal));
            None
        }
        Err(DagParseRefusal::ModuleHeadAbsent { .. }) => None,
        Err(DagParseRefusal::ContentAbsent { .. }) => None,
    }
}

/// The census's canonical row order: (rel_path, name, kind).
fn sort_decl_facts(out: &mut [DeclFactRaw]) {
    out.sort_by(|a, b| {
        let kind_ord = |k: ItemKind| match k {
            ItemKind::FnItem => 0,
            ItemKind::TypeItem => 1,
            ItemKind::DataItem => 2,
            ItemKind::ServiceItem => 3,
            ItemKind::ResourceItem => 4,
            ItemKind::OtherItem => 5,
        };
        (a.rel_path.as_str(), a.name.as_str(), kind_ord(a.kind)).cmp(&(
            b.rel_path.as_str(),
            b.name.as_str(),
            kind_ord(b.kind),
        ))
    });
}

/// The KEYED declaration read: the census rows whose `qualified_name` is in `qualified_names`,
/// without walking the pool. A top-level item's qualified name is its module + "." + its name, so
/// the module is the name minus its last segment; each module's files are located from the NAME
/// (`cli_run::keyed_module_lookup`, `gunbc.source_layout`) and only those files are parsed. Every
/// proper dotted prefix is a candidate module, and each root answers for itself -- a governed root
/// through the layout, a custom root through that root's census keyed by the declared name -- so a
/// name the governed layout will not store (a bare namespace) is still answered where a custom root
/// holds it. Every file declaring the module contributes (two roots shadowing one module path emit
/// both copies: `DeclarationRefAmbiguous` is derived from that multiplicity). The census stays the
/// offline oracle (`keyed_reads_equal_the_whole_pool_census`) and is never a fallback.
///
/// A file the key derives that CANNOT BE LOOKED AT is a refusal, not an empty answer. The lookup
/// hands back the files that carry the asked module, so an unparseable one is not a file that
/// contributes nothing -- it is the file the answer was supposed to come from, and reading on
/// without it produced a zero exactly like the one an absent declaration produces (DESIGN:
/// fail_closed -- an absence must mean a thing; a silent miss is a wrong answer). The refusal is
/// TYPED and LOCATED: which file, under which module, and what the parse said.
pub fn keyed_decl_facts(
    pool_roots: &[String],
    qualified_names: &[String],
) -> Result<Vec<DeclFactRaw>, DeclFactsKeyedRefusal> {
    let wanted: std::collections::HashSet<&str> =
        qualified_names.iter().map(String::as_str).collect();
    // An item name may itself be dotted (`service oauth2.Google`), so the declaring module is any
    // proper dotted prefix of the qualified name; a prefix with no file costs one stat, and the
    // rows are still filtered to the wanted names.
    let mut modules: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for q in &wanted {
        let mut rest = *q;
        while let Some((module, _)) = rest.rsplit_once('.') {
            modules.insert(module);
            rest = module;
        }
    }
    let mut out = Vec::new();
    for module in modules {
        for src in crate::cli_run::keyed_module_lookup::keyed_module_sources(pool_roots, module) {
            let filename = std::path::Path::new(&src.path)
                .file_name()
                .and_then(|s| s.to_str())
                .unwrap_or("?");
            // `if let Some(rows)` here was the silent miss: a derived file that failed to parse
            // contributed nothing, and the read answered from the files it did manage to read.
            let rows = decl_facts_of_source_checked(&src.path, filename, Some(&src.content))
                .map_err(|cause| DeclFactsKeyedRefusal::FileUnreadable {
                    file: src.path.clone(),
                    module: module.to_string(),
                    cause: dag_parse_refusal_sentence(&cause),
                })?;
            out.extend(
                rows.into_iter()
                    .filter(|f| wanted.contains(f.qualified_name.as_str())),
            );
        }
    }
    sort_decl_facts(&mut out);
    Ok(out)
}

#[cfg(test)]
mod field_binder_default_tests {
    use std::rc::Rc;

    use im::{vector as im_vec, HashMap};

    use crate::std_occurrence_identity::NodeOccurrenceIdentity;
    use crate::std_syntax::LiteralValue;
    use crate::v1_compiler_infer_items::ResolvedGraph;
    use crate::v1_interpreter::{ExecutionMode, InterpContext, InterpError};
    use crate::v1_std_core::{
        build_newline_index, empty_node_list, make_field_node, make_named_expr_node, Cardinality,
        ExprData, Node, SourceSpan,
    };

    use super::{literal_source_lexeme, marshal_field_binder};

    // The fixture's one source file. Every expression's span covers its own spelling in it, so
    // `literal_source_lexeme` READS that spelling: the source-text acceptance path the refusal must
    // not take is reachable, not starved by an empty index.
    const SOURCE: &str = "default_computed false";

    fn span_of(start: i64, end: i64) -> Rc<SourceSpan> {
        Rc::new(SourceSpan {
            file: "test.dag".to_string(),
            start,
            end,
        })
    }

    fn span() -> Rc<SourceSpan> {
        span_of(0, SOURCE.len() as i64)
    }

    fn expr_at(name: &str, data: ExprData, at: Rc<SourceSpan>) -> Rc<Node> {
        make_named_expr_node(
            Rc::new(NodeOccurrenceIdentity::OccurrenceSynthetic),
            name.to_string(),
            Rc::new(data),
            empty_node_list(),
            None,
            at.clone(),
            at,
        )
    }

    fn expr(name: &str, data: ExprData) -> Rc<Node> {
        expr_at(name, data, span_of(0, 1))
    }

    fn source_indices() -> Rc<HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>> {
        let mut m = HashMap::new();
        m.insert(
            "test.dag".to_string(),
            build_newline_index("test.dag".to_string(), SOURCE.to_string()),
        );
        Rc::new(m)
    }

    fn marshal_with_default(default: Rc<Node>) -> Result<(), InterpError> {
        let graph = ResolvedGraph {
            modules: Rc::new(im_vec![]),
            item_registry: Rc::new(HashMap::new()),
            item_leaf_owner_modules: Rc::new(HashMap::new()),
            diagnostics: Rc::new(im_vec![]),
        };
        let ctx = InterpContext::new(&graph, source_indices(), ExecutionMode::Hermetic);
        let si = ctx.source_indices();
        let type_expr = expr("Int", ExprData::NoExprData);
        let field = make_field_node(
            Rc::new(NodeOccurrenceIdentity::OccurrenceSynthetic),
            "f".to_string(),
            type_expr.clone(),
            Cardinality::Required,
            Some(default),
            Rc::new(im_vec![]),
            span(),
            span(),
        );
        marshal_field_binder(&ctx, &si, &field, "f", &type_expr).map(|_| ())
    }

    // RED: a default the host cannot elaborate (a reference to a name) refuses; it is not reflected
    // as its source text under BinderDefaultEdge (review 83500).
    #[test]
    fn a_non_literal_default_refuses() {
        let reference = expr_at(
            "default_computed",
            ExprData::ExprVar { binding_kind: None },
            span_of(0, 16),
        );
        // Precondition that makes this a discriminator: the source IS readable at the default's span,
        // so restoring a source-text acceptance arm would marshal it and fail the refusal below.
        assert_eq!(
            literal_source_lexeme(&reference, &source_indices()).as_deref(),
            Some("default_computed")
        );
        match marshal_with_default(reference) {
            Err(InterpError::TypeError { msg }) => assert!(msg.contains("not a literal"), "{msg}"),
            other => panic!("expected a typed refusal, got {other:?}"),
        }
    }

    // CONTROL: the same field with a literal default marshals, so the refusal above is the default's
    // shape and not the field.
    #[test]
    fn a_literal_default_marshals() {
        let literal = expr_at(
            "false",
            ExprData::ExprLiteral {
                value: Rc::new(LiteralValue::LitBool { value: false }),
            },
            span_of(17, 22),
        );
        marshal_with_default(literal).expect("a literal default marshals");
    }
}
