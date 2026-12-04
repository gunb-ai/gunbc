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
use std::path::PathBuf;
use std::rc::Rc;

use crate::cli_run::{collect_dag_files_tolerant, extract_module_path, repo_rel, workspace_root};
use crate::module_path_index::parsed_dag_file::{
    dag_parse_refusal_sentence, parse_dag_content, parse_dag_content_checked, parse_dag_file,
    DagParseRefusal,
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

#[derive(Debug, Clone)]
struct ParsedTypeDecl {
    module_path: String,
    rel_path: String,
    name: String,
    item: Rc<Node>,
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
}

use std::cell::RefCell;
use std::collections::BTreeMap as StdDeclParseMemoMap;

thread_local! {
    static FLOOR_DECL_PARSE_MEMO: RefCell<
        Option<StdDeclParseMemoMap<(Vec<String>, Vec<String>, Vec<ItemKind>), (Vec<ParsedTypeDecl>, usize)>>,
    > = RefCell::new(None);
}

thread_local! {
    /// THE `decl_facts` CENSUS AS A SHARED ARTIFACT, keyed by the canonical pool-root set and
    /// alive exactly as long as the floor's prepared authority (registered and cleared beside
    /// `FLOOR_DECL_PARSE_MEMO`). Every witness that names the same roots reads one walk.
    ///
    /// WHY. The walk re-parsed every non-test file under the roots on every call, and each
    /// required-floor witness evaluates its module's `data` rows alone, so a file of four
    /// witnesses over one pool paid the same parse four times — and the FIRST evaluation of any
    /// of them paid it inside the 500ms CPU refusal. Measured on run 33311256002: the four
    /// `bmc_onboarding_quarantine_witness_test` rows, 196–225ms cpu solo on the BuildBuddy
    /// runner with the census at 138ms of that, were all BUDGET-REFUSED at 503–512ms on the CI
    /// host. The walk is a function of the roots and the prepared tree, not of the witness, so
    /// it is the floor's shared-build attribution defect at memo grain — the same class
    /// `compile_dag_diagnostic_census` used to close with its own memo (that memo is deleted;
    /// the census now avoids the recomputation by reading through process-level shared state --
    /// see its entry point's deletion story) — and it is closed the same way here:
    /// the miss is bracketed as shared-artifact fill on both clocks, which `budgeted_cpu_nanos`
    /// nets from the deadline and `run_claim_measured` reports, never drops. Same roots, same
    /// `DeclFactRaw` population (the walk sorts its output, so the key may be canonicalized),
    /// same marshaled rows; different ownership of the shared construction cost.
    ///
    /// Outside the floor the cell is `None` unless an entry point registers it for a subject of
    /// its own; `claim_batch` does, for its invocation. A caller that registers nothing walks on
    /// every call — the original behaviour, unchanged.
    ///
    /// DO NOT PROPOSE WARMING THIS CENSUS AS A CROSS-CLAIM SHARED VALUE. It was tried and it is
    /// closed by execution, not by argument. Two required-floor runs differing by exactly one
    /// roster line — 34088506991 with the producer ABSENT, 34088508298 with it PRESENT — answered:
    /// the PRESENT arm returned `PureProducerShareWarmNotStored` for the zero-arg population
    /// producer `v2.lens.common.outside_modeled_guarantee_join` then carried. That declaration no
    /// longer exists -- the keyed read left it with no consumer and this change deleted it -- and
    /// the receipt is deliberately kept, because the finding is about the VALUE (a whole
    /// witness-layer declaration population, minted to answer one keyed question) and not about
    /// the declaration that happened to build it. The producer
    /// resolved AND EVALUATED; the cross-claim store then refused the VALUE as
    /// `ByteBudgetExceeded`. The arms are verified to have varied (unrelated producers report
    /// `disposition=Stored` in both, and the refusal appears three times in PRESENT and zero times
    /// in ABSENT), so this is not a wiring failure.
    ///
    /// The reading that follows is the reason the keyed reads exist: a value too large to be a
    /// shared value is a value that should not have been built to answer one question. Sharing it
    /// harder is the wrong lever, and raising the store's byte budget to admit it would destroy the
    /// signal that produced this sentence.
    static FLOOR_DECL_FACTS_MEMO: RefCell<
        Option<StdDeclParseMemoMap<Vec<String>, Rc<Vec<DeclFactRaw>>>>,
    > = RefCell::new(None);
}

/// Open the declaration-census memo for one prepared subject, and close it with
/// `clear_decl_census_memo`.
///
/// THE NAME LOST ITS `floor_` PREFIX WHEN IT ACQUIRED A SECOND REGISTRANT, and the rename is the
/// point rather than tidying: the memo is not a floor mechanism, it is the census provider whose
/// retention has to span the demands that share it (gunbc.design_argument::demand_before_materialization — one computation identity joined to
/// a provider whose scope reaches the demands' least common ancestor). The floor was simply the
/// first caller that had a bounded subject to hang it on. Keeping `floor_` in the name while
/// `claim_batch` registered it too would be a gunbc.design_argument::single_authority nickname: one concept answering to a name that
/// says it belongs to one of its callers.
///
/// WHY A SECOND REGISTRANT EXISTS AT ALL. A keyed read (`decl_facts_at`) is one demand of one
/// census, and a fold that holds N keys asks them in ONE read (its keys are a set), so within an
/// evaluation the demands are shared at their ancestor by construction, not by this cell. What the
/// cell serves is ISOLATED demands: the claims of one `claim_batch` invocation are separate frames,
/// each reading the same roots once, and their least common ancestor is the invocation itself. With
/// the cell closed (`gunbc run` registers none) `decl_facts_for_roots_shared` returns early and each
/// such demand walks once — which is the cost of one undeclared pure demand, not a re-walk per key.
pub fn register_decl_census_memo() {
    FLOOR_DECL_PARSE_MEMO.with(|cell| {
        *cell.borrow_mut() = Some(StdDeclParseMemoMap::new());
    });
    FLOOR_DECL_FACTS_MEMO.with(|cell| {
        *cell.borrow_mut() = Some(StdDeclParseMemoMap::new());
    });
}

pub fn clear_decl_census_memo() {
    FLOOR_DECL_PARSE_MEMO.with(|cell| *cell.borrow_mut() = None);
    FLOOR_DECL_FACTS_MEMO.with(|cell| *cell.borrow_mut() = None);
}

/// The canonical pool-root MULTISET: order-free because the walk sorts its output by
/// (rel_path, name, kind), but NOT duplicate-free, because the walk visits every supplied root
/// and appends what it finds — `[r, r]` yields every declaration twice, so it is a different
/// population from `[r]` and must be a different key. A dedup here made the memo's answer a
/// function of call order (whichever spelling filled first served the other).
fn decl_facts_memo_key(pool_roots: &[String]) -> Vec<String> {
    let mut key = pool_roots.to_vec();
    key.sort();
    key
}

/// `decl_facts_for_roots` through the floor-lifetime memo: one walk per canonical root set per
/// prepared authority, the miss recorded as shared-artifact fill. See `FLOOR_DECL_FACTS_MEMO`.
pub fn decl_facts_for_roots_shared(pool_roots: &[String]) -> Rc<Vec<DeclFactRaw>> {
    let registered = FLOOR_DECL_FACTS_MEMO.with(|cell| cell.borrow().is_some());
    if !registered {
        return Rc::new(decl_facts_for_roots(pool_roots));
    }
    let key = decl_facts_memo_key(pool_roots);
    let hit = FLOOR_DECL_FACTS_MEMO.with(|cell| {
        cell.borrow()
            .as_ref()
            .and_then(|memo| memo.get(&key).cloned())
    });
    if let Some(facts) = hit {
        return facts;
    }
    // A MISS FILLS A SHARED ARTIFACT: measured on the same thread clock the claim loop enforces
    // against, recorded on both clocks so it can never be counted on one and not the other.
    let fill_started = crate::v1_interpreter::thread_cpu_nanos();
    let fill_wall_started = std::time::Instant::now();
    let facts = Rc::new(decl_facts_for_roots(pool_roots));
    crate::cli_run::record_shared_artifact_fill_cpu(
        crate::v1_interpreter::thread_cpu_nanos().saturating_sub(fill_started),
    );
    crate::cli_run::record_shared_artifact_fill_wall(fill_wall_started.elapsed().as_nanos());
    FLOOR_DECL_FACTS_MEMO.with(|cell| {
        if let Some(memo) = cell.borrow_mut().as_mut() {
            memo.insert(key, Rc::clone(&facts));
        }
    });
    facts
}

fn floor_decl_parse_memo_lookup(
    roots: &[String],
    files: &[String],
    want_kinds: &[ItemKind],
) -> Option<(Vec<ParsedTypeDecl>, usize)> {
    FLOOR_DECL_PARSE_MEMO.with(|cell| {
        let slot = cell.borrow();
        let Some(map) = slot.as_ref() else {
            return None;
        };
        map.get(&(roots.to_vec(), files.to_vec(), want_kinds.to_vec()))
            .cloned()
    })
}

fn floor_decl_parse_memo_store(
    roots: &[String],
    files: &[String],
    want_kinds: &[ItemKind],
    result: &(Vec<ParsedTypeDecl>, usize),
) {
    FLOOR_DECL_PARSE_MEMO.with(|cell| {
        let mut slot = cell.borrow_mut();
        if let Some(map) = slot.as_mut() {
            map.insert(
                (roots.to_vec(), files.to_vec(), want_kinds.to_vec()),
                result.clone(),
            );
        }
    });
}

fn decls_parse_only_from_disk(
    roots: &[String],
    files: &[String],
    want_kinds: &[ItemKind],
    caller: &str,
) -> Result<(Vec<ParsedTypeDecl>, usize), String> {
    let ws = workspace_root();
    let index = crate::cli_run::build_module_path_index(roots);
    let mut modules: Vec<(String, String)> = index.into_iter().collect();
    // DECLARED FILE-GRAIN MEMBERS, joined into the same population the directory roots produce.
    // Keyed by module path like the index is, so a file also covered by a directory root is one
    // member and not two -- naming both is a redundant declaration, never a doubled population.
    for f in files {
        let abs = ws.join(f);
        let content = std::fs::read_to_string(&abs).map_err(|e| {
            format!("{caller}: read declared pool file `{f}`: {e} (fail-closed; no silent skip)")
        })?;
        let Some(module_path) = crate::cli_run::extract_module_path(&content) else {
            return Err(format!(
                "{caller}: declared pool file `{f}` carries no module declaration, so it names no \
                 module and contributes nothing (fail-closed; no silent skip)"
            ));
        };
        let rel = f.replace('\\', "/");
        if !modules.iter().any(|(m, _)| m == &module_path) {
            modules.push((module_path, rel));
        }
    }
    modules.sort();
    let module_count = modules.len();
    // THE ACQUIRED POPULATION, so a module the index names but no file holds -- a derived ledger
    // roster, contributed in memory by `derived_row_roster::acquire_dir_files` -- is parsed from
    // the bytes acquisition contributed rather than from a path that has no file behind it.
    let mut acquired: std::collections::HashMap<
        PathBuf,
        crate::cli_run::derived_row_roster::AcquiredDag,
    > = std::collections::HashMap::new();
    for root in roots {
        let root_path = ws.join(root);
        if root_path.is_dir() {
            let mut files = Vec::new();
            collect_dag_files_tolerant(&root_path, &mut files)
                .map_err(|cause| format!("{caller}: acquiring {root}: {cause}"))?;
            for file in files {
                acquired.insert(file.path().to_path_buf(), file);
            }
        }
    }
    let mut out = Vec::new();
    for (module_path, rel_path) in modules {
        let abs = ws.join(&rel_path);
        let parsed = match acquired.get(&abs) {
            Some(source) => {
                let content = source.read().map_err(|e| {
                    format!("{caller}: read `{rel_path}`: {e} (fail-closed; no silent skip)")
                })?;
                let filename = abs.file_name().and_then(|s| s.to_str()).unwrap_or("?");
                parse_dag_content(&content, filename)
            }
            None => parse_dag_file(&abs),
        }
        .ok_or_else(|| {
            format!("{caller}: failed to parse `{rel_path}` (fail-closed; no silent skip)")
        })?;
        let si = parsed.source_indices;
        for item in parsed.items.iter() {
            if !want_kinds.contains(&item_kind(item.clone())) {
                continue;
            }
            let name = authored_name_at(si.clone(), item.clone());
            if name.is_empty() {
                continue;
            }
            out.push(ParsedTypeDecl {
                module_path: module_path.clone(),
                rel_path: rel_path.clone(),
                name,
                item: item.clone(),
                source_indices: si.clone(),
            });
        }
    }
    Ok((out, module_count))
}

/// Parse-only decl extraction over `build_module_path_index` — fail-closed on parse
/// errors (no silent skip). Shared substrate for `concept_decl_facts(pool_roots)` and
/// `data_decl_type_facts(pool_roots)`; distinct from `decl_facts_corpus_walk` which skips
fn decls_parse_only_fail_closed(
    roots: &[String],
    files: &[String],
    want_kinds: &[ItemKind],
    caller: &str,
) -> Result<(Vec<ParsedTypeDecl>, usize), String> {
    if let Some(cached) = floor_decl_parse_memo_lookup(roots, files, want_kinds) {
        return Ok(cached);
    }
    let result = decls_parse_only_from_disk(roots, files, want_kinds, caller)?;
    floor_decl_parse_memo_store(roots, files, want_kinds, &result);
    Ok(result)
}

/// The authored declared-type head name of a top-level `data` declaration.
///
/// `decl_facts` marshals a `DataItem` through the initializer projection, which drops
/// `type_annotation`, so the declared type is unreachable from that producer. This projects the
/// annotation's head name (`String`, `NonEmptyStr`, `List`, ...) only: the sole consumer asks
/// whether a declaration is still a bare string, and a second type-printer would nickname a
/// rendering the emitter already owns.
///
/// An absent annotation yields the empty string, not a guess. `data` requires an annotation, so
/// empty means the parse did not carry one; treating unknown as "not a string" would
/// under-report exactly the survivors a census exists to find.
fn data_decl_type_name(decl: &ParsedTypeDecl) -> String {
    data_item_declared_type_name(&decl.item, &decl.source_indices)
}

/// The same spelling for a data item the caller already holds, so the parse sweep can record it
/// at ingestion (`declaration_index::record_from_module`) without a second rule beside this one.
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

/// Corpus-wide top-level `data` declarations with their declared type, keyed at declaration
/// identity (`module_path` + `decl_name`).
///
/// `module_path` is the module's own authored path, UNSTRIPPED (`v2.` retained), because a
/// `DeclarationRef` names the module as authored; `decl_facts`'s stripped `qualified_name`
/// cannot be un-stripped back into a module identity.
/// One top-level `data` declaration with its declared-type spelling, keyed at declaration
/// identity — the row `data_decl_type_facts` marshals into a `DataDeclTypeFact`.
///
/// THE HOST SHAPE EXISTS SO THE BUILTIN AND ITS ONE HOST CONSUMER ARE NOT TWO PRODUCERS.
/// `v1_compiler.cli_run.rostered_row_join` runs the declared-versus-rostered identity join
/// inside required CI, where there is no `InterpContext` to marshal a `Value` into; deriving
/// the same population a second way would be exactly the second authority gunbc.design_argument::single_authority refuses,
/// agreeing today and diverging on the first amendment. So the walk, the filter and the
/// declared-type projection stay here, and the builtin is a marshaller over these rows.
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

/// The declared `data` population of the named pool roots, fail-closed on every source it reaches.
pub fn data_decl_type_rows(pool_roots: &[String]) -> Result<DataDeclTypePopulation, String> {
    let defects = pool_root_defects(pool_roots);
    if !defects.is_empty() {
        return Err(pool_root_refusal_message(
            &defects,
            pool_roots.len(),
            "data_decl_type_facts",
        ));
    }
    let ws = crate::cli_run::workspace_root();
    let abs_pool_roots: Vec<String> = pool_roots
        .iter()
        .map(|r| ws.join(r).to_string_lossy().into_owned())
        .collect();
    let (data_decls, _module_count) = decls_parse_only_fail_closed(
        &abs_pool_roots,
        &[],
        &[ItemKind::DataItem],
        "data_decl_type_facts",
    )?;
    let mut accounted: std::collections::BTreeSet<(String, String)> =
        std::collections::BTreeSet::new();
    for (module_path, rel_path) in crate::cli_run::build_module_path_index(&abs_pool_roots) {
        accounted.insert((module_path, rel_path.replace('\\', "/")));
    }
    let rows = data_decls
        .iter()
        .map(|decl| DataDeclTypeRow {
            module_path: decl.module_path.clone(),
            decl_name: decl.name.clone(),
            type_name: data_decl_type_name(decl),
            rel_path: decl.rel_path.clone(),
        })
        .collect();
    Ok(DataDeclTypePopulation {
        rows,
        accounted_modules: accounted.into_iter().collect(),
    })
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

/// Why a declared pool FILE contributed nothing. The file-grain sibling of `PoolRootDefect`, and
/// deliberately a SECOND enum rather than three more variants on that one.
///
/// GRAIN IS DECLARED, NOT INFERRED FROM THE PATH. A subject names directories in `pool_roots` and
/// single modules in `pool_files`, and which parameter the author wrote is the declaration -- so
/// `PoolRootDefect::NamesFile` keeps refusing a file in `pool_roots` exactly as it does today.
/// That refusal is load-bearing and was NOT relaxed to admit file grain: it catches the likeliest
/// authoring error, a module path written without `.dag`, and `dag/extdeps/external_authority` is
/// the receipt that the distinction finds real defects. Widening it would have deleted the ability
/// to tell "the author typo'd a directory" from "the author means one module" -- one answer for two
/// states, which is the conflation the three states above exist to close.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PoolFileDefect {
    /// The path does not exist.
    Missing,
    /// The path exists and is a DIRECTORY -- the mirror of `NamesFile`, and the same class of
    /// authoring error read from the other side.
    NamesDirectory,
    /// The path is a file but not a `.dag` source, so it contributes no declarations.
    NotDagSource,
}

impl PoolFileDefect {
    fn cause(self) -> &'static str {
        match self {
            PoolFileDefect::Missing => "the path does not exist",
            PoolFileDefect::NamesDirectory => {
                "this names a DIRECTORY; a pool file must be one .dag source (name it in pool_roots instead)"
            }
            PoolFileDefect::NotDagSource => "the file exists but is not a .dag source",
        }
    }
}

/// Classify one declared pool file. `None` means it contributes.
pub fn classify_pool_file(path: &str) -> Option<PoolFileDefect> {
    let file_path = workspace_root().join(path);
    if !file_path.exists() {
        return Some(PoolFileDefect::Missing);
    }
    if file_path.is_dir() {
        return Some(PoolFileDefect::NamesDirectory);
    }
    if file_path.extension().and_then(|e| e.to_str()) != Some("dag") {
        return Some(PoolFileDefect::NotDagSource);
    }
    None
}

pub fn pool_file_defects(pool_files: &[String]) -> Vec<(String, PoolFileDefect)> {
    pool_files
        .iter()
        .filter_map(|f| classify_pool_file(f).map(|d| (f.clone(), d)))
        .collect()
}

/// Render the file-grain defects, same shape as `pool_root_refusal_message`.
pub fn pool_file_refusal_message(
    defects: &[(String, PoolFileDefect)],
    declared: usize,
    caller: &str,
) -> String {
    let rows: Vec<String> = defects
        .iter()
        .map(|(f, d)| format!("  file {:?}: {:?} -- {}", f, d, d.cause()))
        .collect();
    format!(
        "{caller} was given {declared} declared pool file(s), {bad} of which contribute nothing. A declared file that contributes nothing is not a narrower subject -- it is a subject that silently lost part of itself, so every row over it keeps passing on a population smaller than its author declared, and nothing says so. Fix or delete each file named below.\n{rows}",
        bad = defects.len(),
        rows = rows.join("\n")
    )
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
/// file declaring the module contributes (two roots shadowing one module path emit both copies:
/// `DeclarationRefAmbiguous` is derived from that multiplicity). The census stays the offline
/// oracle (`keyed_reads_equal_the_whole_pool_census`) and is never a fallback.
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
            // A prefix with no storage path (the bare `v2` namespace) names no module.
            if crate::cli_run::source_layout_lookup::module_storage_relative(module).is_ok() {
                modules.insert(module);
            }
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

/// Declaration facts for `roots`; preserves the non-test corpus boundary (delegates to `decl_facts_corpus_walk`).
pub fn decl_facts_for_roots(pool_roots: &[String]) -> Vec<DeclFactRaw> {
    decl_facts_corpus_walk(pool_roots).facts
}

fn variant_is_nullary(variant: &Rc<Node>) -> bool {
    variant.children.is_empty()
}

fn nullary_coproduct_variant_value(
    ctx: &InterpContext,
    type_name: &str,
    variant_label: &str,
) -> Value {
    Value::Variant {
        type_name: ctx.sym(type_name),
        variant_name: ctx.sym(variant_label),
        fields: Rc::new(vec![]),
    }
}

// gunbc.design_argument::self_hosting seed-retained repair. This bridge retires with
// `coproduct_reflection` under ROADMAP "Drain the hand-maintained v1 product
// queue" (`dag/gunbc/v1/v1_deletion_plan.dag` milestone `^hand_queue_drain`).
// Checkable receipt: the imported-named-coproduct generic-wrapper witness must
// resolve, while the wrong-A/context-B and payload-bearing controls must refuse.
struct TypedNullaryCoproductWitness {
    declaration: Rc<Node>,
    resolution_owner: Rc<Node>,
}

fn typed_nullary_coproduct_item_from_call(
    ctx: &InterpContext,
    call: &Rc<Node>,
    args: &[(Option<String>, Value)],
) -> InterpResult<TypedNullaryCoproductWitness> {
    let discriminator_expr = call
        .children
        .get(1)
        .and_then(|arg| arg.children.first())
        .ok_or_else(|| InterpError::TypeError {
            msg: "coproduct_nullary_inhabitants: typed discriminator argument missing".to_string(),
        })?;
    let callable = discriminator_expr
        .inferred
        .as_ref()
        .and_then(|inferred| inferred_to_node(inferred.clone()))
        .filter(|node| node.connective == Connective::Arrow)
        .ok_or_else(|| InterpError::TypeError {
            msg: "coproduct_nullary_inhabitants: discriminator is not a typed function".to_string(),
        })?;
    let parameter = callable
        .params
        .first()
        .ok_or_else(|| InterpError::TypeError {
            msg: "coproduct_nullary_inhabitants: discriminator parameter missing".to_string(),
        })?;
    let parameter_type = param_node_type_expr(parameter.clone());
    let parameter_type_name = authored_name_at(ctx.source_indices(), parameter_type);
    match visible_coproduct_declaration_from_syntax_node(ctx, call, &parameter_type_name) {
        Ok(declaration) => Ok(TypedNullaryCoproductWitness {
            declaration,
            resolution_owner: call.clone(),
        }),
        Err(_) => {
            let runtime_discriminator = args
                .iter()
                .find(|(name, _)| name.as_deref() == Some("discriminant_of"))
                .or_else(|| args.get(1))
                .map(|(_, value)| value)
                .ok_or_else(|| InterpError::TypeError {
                    msg: "coproduct_nullary_inhabitants: runtime discriminator missing".to_string(),
                })?;
            let runtime_fn = match runtime_discriminator {
                Value::Fn { node } => node,
                _ => {
                    return Err(InterpError::TypeError {
                        msg: "coproduct_nullary_inhabitants: generic discriminator lacks a declaration-backed function witness"
                            .to_string(),
                    });
                }
            };
            let runtime_parameter =
                runtime_fn
                    .params
                    .first()
                    .ok_or_else(|| InterpError::TypeError {
                        msg:
                            "coproduct_nullary_inhabitants: runtime discriminator parameter missing"
                                .to_string(),
                    })?;
            let runtime_parameter_type = param_node_type_expr(runtime_parameter.clone());
            let runtime_parameter_type_name =
                authored_name_at(ctx.source_indices(), runtime_parameter_type);
            let declaration = visible_coproduct_declaration_from_syntax_node(
                ctx,
                runtime_fn,
                &runtime_parameter_type_name,
            )?;
            Ok(TypedNullaryCoproductWitness {
                declaration,
                resolution_owner: runtime_fn.clone(),
            })
        }
    }
}

fn syntax_tree_contains_node(root: &Rc<Node>, needle: &Rc<Node>) -> bool {
    Rc::ptr_eq(root, needle)
        || root
            .children
            .iter()
            .any(|child| syntax_tree_contains_node(child, needle))
        || root
            .body
            .as_ref()
            .is_some_and(|body| syntax_tree_contains_node(body, needle))
}

fn visible_coproduct_declaration_from_syntax_node(
    ctx: &InterpContext,
    syntax_node: &Rc<Node>,
    type_name: &str,
) -> InterpResult<Rc<Node>> {
    let module = ctx
        .modules
        .iter()
        .find(|module| {
            module
                .items
                .iter()
                .any(|item| syntax_tree_contains_node(item, syntax_node))
        })
        .ok_or_else(|| InterpError::TypeError {
            msg: "coproduct_nullary_inhabitants: typed syntax owner missing".to_string(),
        })?;
    lookup_binding_by_name(module.type_env.clone(), type_name.to_string())
        .map(|binding| binding.resolved.clone())
        .filter(|node| node.connective == Connective::Disj)
        .ok_or_else(|| InterpError::TypeError {
            msg: format!(
                "coproduct_nullary_inhabitants: `{type_name}` is not a visible closed coproduct"
            ),
        })
}

pub fn eval_coproduct_nullary_inhabitants(
    ctx: &InterpContext,
    call: &Rc<Node>,
    args: &[(Option<String>, Value)],
) -> InterpResult<Value> {
    let type_name = expect_symbol(
        args.first().map(|(_, v)| v),
        "coproduct_nullary_inhabitants",
    )?;
    let typed_witness = typed_nullary_coproduct_item_from_call(ctx, call, args)?;
    let requested_declaration = visible_coproduct_declaration_from_syntax_node(
        ctx,
        &typed_witness.resolution_owner,
        type_name,
    )?;
    if !Rc::ptr_eq(&requested_declaration, &typed_witness.declaration) {
        return Ok(outcome_rejected_value(
            ctx,
            "coproduct_nullary_inhabitants: requested type does not match typed discriminator",
        ));
    }
    if requested_declaration.connective != Connective::Disj {
        return Err(InterpError::TypeError {
            msg: "coproduct_nullary_inhabitants: not a closed coproduct".to_string(),
        });
    }
    let si = ctx.source_indices();
    let reflected_type_name = authored_name_at(si.clone(), requested_declaration.clone());
    let mut inhabitants = Vec::with_capacity(requested_declaration.children.len());
    for variant in requested_declaration.children.iter() {
        if !variant_is_nullary(variant) {
            return Ok(outcome_rejected_value(
                ctx,
                "coproduct_nullary_inhabitants: payload arm is not nullary",
            ));
        }
        let label = authored_name_at(si.clone(), variant.clone());
        let value = nullary_coproduct_variant_value(ctx, &reflected_type_name, &label);
        if discriminant_symbol(ctx, &value)? != label {
            return Ok(outcome_rejected_value(
                ctx,
                "coproduct_nullary_inhabitants: discriminant witness failed",
            ));
        }
        inhabitants.push(value);
    }
    Ok(outcome_accepted_list(ctx, inhabitants))
}

fn discriminant_symbol(ctx: &InterpContext, value: &Value) -> InterpResult<String> {
    match value {
        Value::Variant { variant_name, .. } => Ok(ctx.resolve(*variant_name).to_string()),
        Value::Record { type_name, .. } => Ok(ctx.resolve(*type_name).to_string()),
        _ => Err(InterpError::TypeError {
            msg: "discriminant: expected variant or record".to_string(),
        }),
    }
}

fn outcome_accepted_list(ctx: &InterpContext, values: Vec<Value>) -> Value {
    Value::Variant {
        type_name: ctx.sym("Outcome"),
        variant_name: ctx.sym("Accepted"),
        fields: Rc::new(sorted_fields(vec![
            (ctx.sym("value"), crate::v1_interpreter::list_value(values)),
            (
                ctx.sym("diagnostics"),
                crate::v1_interpreter::list_value(vec![]),
            ),
        ])),
    }
}

fn outcome_rejected_value(ctx: &InterpContext, reason: &str) -> Value {
    Value::Variant {
        type_name: ctx.sym("Outcome"),
        variant_name: ctx.sym("Rejected"),
        fields: Rc::new(vec![(
            ctx.sym("diagnostics"),
            crate::v1_interpreter::list_value(vec![Value::Record {
                type_name: ctx.sym("Diagnostic"),
                fields: Rc::new(vec![(ctx.sym("reason"), str_value(reason.to_string()))]),
            }]),
        )]),
    }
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
