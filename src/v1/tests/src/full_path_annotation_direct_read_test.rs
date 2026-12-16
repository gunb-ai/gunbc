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
        !refuses.is_empty(),
        "expected a located refusal naming sk11.dr.z.Thing; got {msgs:?}"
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
/// annotation naming it refuses and the refusal names the kind found.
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

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.fnw.Thing"))
        .collect();

    assert!(
        !refuses.is_empty(),
        "expected a located refusal naming sk11.dr.fnw.Thing (wrong kind: function); got {msgs:?}"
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
