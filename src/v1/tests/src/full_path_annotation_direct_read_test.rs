//! red_control witnesses for `full-path-direct-read` slice 1
//! (gunbc.plans.names_without_imports, PR 2 of the import-cut series; lands with
//! full-path-direct-read / v1-one-type-checker / the v1 part of
//! declaration-identity-switchover).
//!
//! The kind (manager-approved, msg_5f15b4c4): full-path type references in ANNOTATION
//! positions. The rule: the annotation's full path is read from the declaration census
//! DIRECTLY - one provider, one answer - and nothing else answers it. Three verdicts:
//! Found (the census has exactly one declaration under this full path and it is a type),
//! Missing (no declaration under this full path - refused even when some OTHER module
//! declares a name with the same last segment; the chain fallback that could answer from
//! a bare-name search is the hole), and WrongKind (the census has a declaration under
//! this path but it is not a type - e.g. a function; naming the kind found).
//!
//! Accepted twins carry the SAME shape with the annotation pointing at a real type
//! declaration under that exact full path, compiled beside the same decoys, so each
//! refusal is pinned to the missing/wrong-kind fact and not to qualification itself.

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_std_core::{diagnostic_to_message, is_error_diagnostic};

fn src(path: &str, content: &str) -> Rc<SourceFile> {
    Rc::new(SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    })
}

fn error_diag_messages(sources: Vec<Rc<SourceFile>>) -> Vec<String> {
    let resolved = compile_to_resolved(Rc::new(sources.into()));
    resolved
        .diagnostics
        .iter()
        .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect()
}

/// Missing arm (record clause: "A missing path refuses even if another declaration has
/// the same last segment."): the annotation names `sk11.dr.z.Thing`, no census entry has
/// that full path; a decoy module `sk11.dr.q` declares a `Thing` of its own and the real
/// type lives at `sk11.dr.a.Thing`. The direct read must refuse - it may NOT answer from
/// the decoy (last-segment) or from `sk11.dr.a.Thing`.
#[test]
fn missing_full_path_annotation_refuses_despite_same_last_segment_elsewhere() {
    let msgs = error_diag_messages(vec![
        src("dr_a.dag", "module sk11.dr.a\ntype Thing { x: Int }\n"),
        src("dr_q.dag", "module sk11.dr.q\ntype Thing { y: Int }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.z.Thing) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[missing] error messages:\n{}", msgs.join("\n"));

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.z.Thing"))
        .collect();

    assert!(
        refuses.len() == 1,
        "the direct read must be the ONE answerer for a missing full path (exactly one diagnostic naming sk11.dr.z.Thing); got {refuses:?} in {msgs:?}"
    );
}

/// Census-blessed arity (ratified condition on the root cut-over): the census HAS
/// `sk11.dr.g.Box` and it IS a type with one parameter, but the annotation uses it with
/// ZERO type arguments. The direct read finds the declaration; the arity complaint
/// survives - now answered by the census declaration itself, not by search. If the cut
/// had thrown the arity path away, this refusal would disappear.
#[test]
fn found_generic_full_path_with_zero_args_still_yields_arity_mismatch() {
    let msgs = error_diag_messages(vec![
        src("dr_g.dag", "module sk11.dr.g\ntype Box<T> { v: Int }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.g.Box) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[arity-found] error messages:\n{}", msgs.join("\n"));

    let arity: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.g.Box") && m.contains("type arguments"))
        .collect();

    assert!(
        !arity.is_empty(),
        "a full-path generic type used with zero type arguments must still be refused with an arity message; got {msgs:?}"
    );
}

/// Accepted twin of the missing arm: the identical source set, but the annotation names
/// the full path that IS in the census (`sk11.dr.a.Thing`), with the decoy `sk11.dr.q.Thing`
/// still present. The direct read answers Found and nothing is refused.
#[test]
fn found_full_path_annotation_beside_decoy_is_accepted() {
    let msgs = error_diag_messages(vec![
        src("dr_a.dag", "module sk11.dr.a\ntype Thing { x: Int }\n"),
        src("dr_q.dag", "module sk11.dr.q\ntype Thing { y: Int }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.a.Thing) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[found-twin] error messages:\n{}", msgs.join("\n"));

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.a.Thing") || m.contains("Thing"))
        .collect();

    assert!(
        refuses.is_empty(),
        "accepted twin must not be refused; got {msgs:?}"
    );
}

/// WrongKind arm: the census HAS `sk11.dr.fnw.Thing`, but it is a FUNCTION. A type
/// annotation naming it must refuse NAMING THE KIND FOUND. Before the direct-read
/// cut-over the probe showed the old path answering with a generic-arity message
/// ("expects 1 type arguments, got 0" for a one-parameter fn) - a refusal whose words
/// describe a TYPE, i.e. the search answering as if the function were a type. The
/// refusal is only correct once it says what `sk11.dr.fnw.Thing` actually is.
#[test]
fn wrong_kind_full_path_annotation_refuses_naming_the_kind() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_fnw.dag",
            "module sk11.dr.fnw\nfn Thing(x: Int) -> Int { x }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.fnw.Thing) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[wrong-kind] error messages:\n{}", msgs.join("\n"));

    // the specimen module is named `fnw`, so a bare "fn" substring is satisfied by the path itself:
    // require the census kind label the direct read renders.
    let kind_named: Vec<&String> = msgs
        .iter()
        .filter(|m| {
            m.contains("sk11.dr.fnw.Thing") && m.contains("it names a function, not a type")
        })
        .collect();

    assert!(
        !kind_named.is_empty(),
        "expected a refusal naming sk11.dr.fnw.Thing AND the census kind label 'it names a function, not a type'; got {msgs:?}"
    );
    let arity_words: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("type arguments"))
        .collect();
    assert!(
        arity_words.is_empty(),
        "the search answered the function as if it were a generic type ({arity_words:?}); the direct read must classify by census kind instead"
    );
}

/// Cut-over control (the shadow case): a CONSUMER module declares its own `Thing` with a
/// different shape; the annotation names the full path `sk11.dr.a.Thing`. The direct read
/// binds the one census declaration under that full path - the consumer's local `Thing`
/// must not answer, so passing an `a.Thing` value conforms and NOTHING is refused. If the
/// old per-file search answered for the qualified name, the wrong `Thing` binds and a
/// mismatch appears.
#[test]
fn qualified_annotation_binds_the_census_not_the_local_same_name() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_a.dag",
            "module sk11.dr.a\ntype Thing { x: Int }\nfn make() -> Thing { Thing { x: 1 } }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\ntype Thing { wrong: Bool }\nfn pick(v: sk11.dr.a.Thing) -> Int { v.x }\n",
        ),
    ]);
    eprintln!("[shadow] error messages:\n{}", msgs.join("\n"));

    assert!(
        msgs.is_empty(),
        "qualified annotation must bind sk11.dr.a.Thing (census), not the consumer's local Thing; got {msgs:?}"
    );
}

/// (P1a) the second argument of a NESTED application is a declared type position: the outer
/// path resolves, the nested path resolves, and the innermost missing full path must still be
/// refused exactly once by the direct read with the search silent. This is the side chat's
/// counterexample `Box<Pair<Int, missing.mod.Nope>>`, measured red at c341c975305 (turn R:
/// zero refusals anywhere, the compile reported clean).
#[test]
fn missing_full_path_in_a_nested_generic_argument_refuses_exactly_once() {
    let msgs = error_diag_messages(vec![src(
        "dr_narg.dag",
        "module sk11.dr.narg\ntype Box<T> { v: T }\ntype Pair<A, B> { a: A, b: B }\nfn f(v: sk11.dr.narg.Box<sk11.dr.narg.Pair<Int, sk11.dr.z.Nope>>) -> Int { 1 }\n",
    )]);
    eprintln!("[nested-arg] error messages:\n{}", msgs.join("\n"));

    let direct = direct_read_refusals(&msgs, "sk11.dr.z.Nope");
    assert_eq!(
        direct.len(),
        1,
        "the second argument of a nested type application must be refused exactly once by the direct read; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.z.Nope").is_empty(),
        "the per-name search must answer nothing once the direct read owns the position; got {msgs:?}"
    );
}

/// (P1b pin) the arity of a full-path generic use comes from the census declaration, not from a
/// same-named declaration in the consumer module: the correct-arity use is accepted with zero errors.
#[test]
fn full_path_generic_arity_comes_from_the_census_not_the_local_shadow() {
    let msgs = error_diag_messages(vec![
        src("dr_nb.dag", "module sk11.dr.nb\ntype Box<T> { v: T }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_nb\ntype Box<A, B> { a: A, b: B }\nfn ok(v: sk11.dr.nb.Box<Int>) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[census-arity-accept] error messages:\n{}", msgs.join("\n"));
    assert!(
        msgs.is_empty(),
        "the census Box<T> has arity 1, so sk11.dr.nb.Box<Int> must be accepted with zero errors regardless of the consumer's local Box<A, B>; got {msgs:?}"
    );
}

/// (P1b pin) and the mismatch names the CENSUS arity (1), never the consumer's local arity (2).
#[test]
fn full_path_generic_arity_mismatch_names_the_census_arity() {
    let msgs = error_diag_messages(vec![
        src("dr_nb.dag", "module sk11.dr.nb\ntype Box<T> { v: T }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_nb\ntype Box<A, B> { a: A, b: B }\nfn bad(v: sk11.dr.nb.Box<Int, Bool>) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[census-arity-refuse] error messages:\n{}", msgs.join("\n"));

    let census_arity: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.nb.Box") && m.contains("expects 1 type arguments, got 2"))
        .collect();
    assert!(
        !census_arity.is_empty(),
        "the refusal must name the census arity (expects 1 type arguments, got 2); got {msgs:?}"
    );
    let local_arity: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.nb.Box") && m.contains("expects 2 type arguments"))
        .collect();
    assert!(
        local_arity.is_empty(),
        "the consumer's local Box<A, B> must not be the declaration the answer came from; got {msgs:?}"
    );
}

/// (P1a red-control, royal-ibex-569's shape) a FIELD annotated with a full path that names a
/// function must be refused exactly once by the direct read, naming the kind, with the search silent.
#[test]
fn field_full_path_alias_refuses_by_kind() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_al.dag",
            "module sk11.dr.al\nfn Alias(x: Int) -> Int { x }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\ntype Holder { h: sk11.dr.al.Alias }\n",
        ),
    ]);
    eprintln!("[field-alias] error messages:\n{}", msgs.join("\n"));

    let direct = direct_read_refusals(&msgs, "sk11.dr.al.Alias");
    assert_eq!(
        direct.len(),
        1,
        "a field annotated with a full path that names a function must be refused exactly once by the direct read; got {msgs:?}"
    );
    assert!(
        direct[0].contains("it names a function, not a type"),
        "the refusal must name the kind found; got {direct:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.al.Alias").is_empty(),
        "the per-name search must answer nothing in a field position; got {msgs:?}"
    );
}

/// Accepted twin of the wrong-kind arm: same module shape, but `Thing` is a type.
#[test]
fn right_kind_full_path_annotation_is_accepted() {
    let msgs = error_diag_messages(vec![
        src("dr_fnw.dag", "module sk11.dr.fnw\ntype Thing { x: Int }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.fnw.Thing) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[right-kind-twin] error messages:\n{}", msgs.join("\n"));

    assert!(
        msgs.is_empty(),
        "accepted twin must produce ZERO errors, not merely no message naming the type; got {msgs:?}"
    );
}
/// Helpers for the (B') position witnesses: the swept positions must be answered by
/// ONE answerer - the direct read - and the per-name search must add nothing there.
fn direct_read_refusals<'a>(msgs: &'a [String], path: &str) -> Vec<&'a String> {
    msgs.iter()
        .filter(|m| m.contains(path) && m.contains("refused by the declaration-census direct read"))
        .collect()
}

fn search_refusals<'a>(msgs: &'a [String], path: &str) -> Vec<&'a String> {
    msgs.iter()
        .filter(|m| m.contains(&format!("unresolved type '{}'", path)))
        .collect()
}

/// (B') type-argument position. The outer path is in the census; the argument is not.
#[test]
fn missing_full_path_inside_type_arguments_refuses_once_by_the_direct_read() {
    let msgs = error_diag_messages(vec![
        src("dr_garg.dag", "module sk11.dr.garg\ntype Box<T> { v: T }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(o: sk11.dr.garg.Box<sk11.dr.zg.Nope>) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[arg] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.zg.Nope").len(),
        1,
        "the direct read must refuse a missing full path in a type argument exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.zg.Nope").is_empty(),
        "the per-name search must not answer a type argument a second time; got {msgs:?}"
    );
}

/// (B') nested type argument: the outer argument is itself an application, so the
/// walker classifies its own name AND descends into it. If both routes reported, the
/// innermost name would be refused twice.
#[test]
fn missing_full_path_in_a_nested_type_argument_refuses_exactly_once() {
    let msgs = error_diag_messages(vec![
        src("dr_garg.dag", "module sk11.dr.garg\ntype Box<T> { v: T }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(o: sk11.dr.garg.Box<sk11.dr.garg.Box<sk11.dr.zg.Nope>>) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[nested arg] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.zg.Nope").len(),
        1,
        "a full path two argument levels deep must be refused exactly once, not once per descent; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.zg.Nope").is_empty(),
        "the per-name search must not answer a nested type argument; got {msgs:?}"
    );
}

/// (B') return-type position (`fn bad() -> <full path>`).
#[test]
fn missing_full_path_return_type_refuses_once_by_the_direct_read() {
    let msgs = error_diag_messages(vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\nfn bad() -> sk11.dr.rt.Nope { 1 }\n",
    )]);
    eprintln!("[return] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.rt.Nope").len(),
        1,
        "the direct read must refuse a missing full-path return type exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.rt.Nope").is_empty(),
        "the per-name search must not answer a return type a second time; got {msgs:?}"
    );
}

/// (B') field position of a `type` declaration.
#[test]
fn missing_full_path_field_refuses_once_by_the_direct_read() {
    let msgs = error_diag_messages(vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\ntype W {\n  w: sk11.dr.fld.Nope\n}\n",
    )]);
    eprintln!("[field] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.fld.Nope").len(),
        1,
        "the direct read must refuse a missing full path in a field exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.fld.Nope").is_empty(),
        "the per-name search must not answer a field a second time; got {msgs:?}"
    );
}

/// (B') annotation inside a declaration body. Measured before the walk was extended:
/// the per-name search refused it (04_resolve.dag:794) and the sweep was silent, so
/// gating that miss site without extending the walk made this position refuse nowhere.
#[test]
fn missing_full_path_in_a_body_annotation_refuses_once_by_the_direct_read() {
    let msgs = error_diag_messages(vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\nfn f() -> Int {\n  let x: sk11.dr.b.Nope = 1\n  1\n}\n",
    )]);
    eprintln!("[body annotation] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.b.Nope").len(),
        1,
        "the direct read must refuse a missing full path in a body annotation exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.b.Nope").is_empty(),
        "the gated search site must not answer a body annotation a second time; got {msgs:?}"
    );
}

/// The record-literal head stays with the search: the head is a NAME STRING on the
/// literal node (02_parse.dag:6204 make_named_expr_node(name: name, children: r.fields)),
/// never a node handed to resolve_node_bounded, so infer_record_lit_structural owns it.
/// Pinned here so gating that site without extending the walk shows up as silence.
#[test]
fn record_literal_head_full_path_is_refused_exactly_once_by_the_search() {
    let msgs = error_diag_messages(vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\nfn h() -> Int {\n  sk11.dr.rl.P { x: 1 }.x\n}\n",
    )]);
    eprintln!("[record-lit head] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        search_refusals(&msgs, "sk11.dr.rl.P").len(),
        1,
        "the record-literal head must keep exactly one answerer (the use-site check); got {msgs:?}"
    );
    assert!(
        direct_read_refusals(&msgs, "sk11.dr.rl.P").is_empty(),
        "the direct read does not own record-literal heads and must not answer one; got {msgs:?}"
    );
}

/// Accepted twin: census-backed full paths in every new position raise nothing, pinning
/// the witnesses above to missingness rather than to qualification.
#[test]
fn found_full_paths_in_the_new_positions_are_accepted() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_ok.dag",
            "module sk11.dr.okall\ntype Box<T> { v: T }\ntype Leaf { x: Int }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(o: sk11.dr.okall.Box<sk11.dr.okall.Leaf>) -> sk11.dr.okall.Leaf { sk11.dr.okall.Leaf { x: 1 } }\ntype W {\n  w: sk11.dr.okall.Leaf\n}\nfn g() -> Int {\n  let y: sk11.dr.okall.Leaf = sk11.dr.okall.Leaf { x: 1 }\n  y.x\n}\n",
        ),
    ]);
    eprintln!("[accepted-new] error messages:\n{}", msgs.join("\n"));
    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("refused by the declaration-census direct read"))
        .collect();
    assert!(
        refuses.is_empty(),
        "census-backed full paths in the new positions must raise nothing from the direct read; got {refuses:?} in {msgs:?}"
    );
}
