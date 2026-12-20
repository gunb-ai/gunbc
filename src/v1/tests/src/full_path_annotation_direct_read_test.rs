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

    let kind_named: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.fnw.Thing") && (m.contains("function") || m.contains("fn")))
        .collect();

    assert!(
        !kind_named.is_empty(),
        "expected a refusal naming sk11.dr.fnw.Thing AND the kind found (function); got {msgs:?}"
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

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.fnw.Thing") || m.contains("Thing"))
        .collect();

    assert!(
        refuses.is_empty(),
        "accepted twin must not be refused; got {msgs:?}"
    );
}

/// (B') generic-argument position: a full-path reference written INSIDE type
/// arguments is a full path too, so the direct read owns it. The outer path is in
/// the census; the argument is not. Exactly one diagnostic names the argument, and
/// it is the direct read's - the per-name search must not answer it a second time
/// (the pre-change tree answered it there and nowhere else).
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

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.zg.Nope"))
        .collect();

    assert!(
        refuses.len() == 1,
        "the direct read must be the ONE answerer for a missing full path in a type argument (exactly one diagnostic naming sk11.dr.zg.Nope); got {refuses:?} in {msgs:?}"
    );
    assert!(
        refuses[0].contains("refused by the declaration-census direct read"),
        "the single refusal for a type argument must be the direct read's own sentence; got {refuses:?}"
    );
}

/// (B') return-type position: `-> <full path>` is a declared type position, so the
/// direct read answers it once. Pre-change, only the search refused here.
#[test]
fn missing_full_path_return_type_refuses_once_by_the_direct_read() {
    let msgs = error_diag_messages(vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\nfn bad() -> sk11.dr.rt.Nope { 1 }\n",
    )]);
    eprintln!("[return] error messages:\n{}", msgs.join("\n"));

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.rt.Nope"))
        .collect();

    assert!(
        refuses.len() == 1,
        "the direct read must be the ONE answerer for a missing full-path return type (exactly one diagnostic naming sk11.dr.rt.Nope); got {refuses:?} in {msgs:?}"
    );
    assert!(
        refuses[0].contains("refused by the declaration-census direct read"),
        "the single refusal for a return type must be the direct read's own sentence; got {refuses:?}"
    );
}

/// (B') field position of a `type` declaration: `field: <full path>` is a declared
/// type position. Pre-change the search refused it and the sweep was silent.
#[test]
fn missing_full_path_field_refuses_once_by_the_direct_read() {
    let msgs = error_diag_messages(vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\ntype W {\n  w: sk11.dr.fld.Nope\n}\n",
    )]);
    eprintln!("[field] error messages:\n{}", msgs.join("\n"));

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.fld.Nope"))
        .collect();

    assert!(
        refuses.len() == 1,
        "the direct read must be the ONE answerer for a missing full path in a field (exactly one diagnostic naming sk11.dr.fld.Nope); got {refuses:?} in {msgs:?}"
    );
    assert!(
        refuses[0].contains("refused by the declaration-census direct read"),
        "the single refusal for a field must be the direct read's own sentence; got {refuses:?}"
    );
}

/// Accepted twin covering all three new positions at once: the return type, the field
/// type and the type argument each name a real census declaration under that exact full
/// path. Nothing may be refused - this is what pins the three witnesses above to
/// missingness rather than to qualification.
#[test]
fn found_full_paths_in_return_field_and_argument_positions_are_accepted() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_ok.dag",
            "module sk11.dr.okall\ntype Box<T> { v: T }\ntype Leaf { x: Int }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(o: sk11.dr.okall.Box<sk11.dr.okall.Leaf>) -> sk11.dr.okall.Leaf { sk11.dr.okall.Leaf { x: 1 } }\ntype W {\n  w: sk11.dr.okall.Leaf\n}\n",
        ),
    ]);
    eprintln!("[accepted-all] error messages:\n{}", msgs.join("\n"));

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| {
            m.contains("sk11.dr.okall.")
                || m.contains("refused by the declaration-census direct read")
        })
        .collect();

    assert!(
        refuses.is_empty(),
        "census-backed full paths in return, field and type-argument positions must raise nothing; got {refuses:?} in {msgs:?}"
    );
}
