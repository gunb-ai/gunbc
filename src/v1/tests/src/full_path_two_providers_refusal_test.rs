//! red_control witness for `full-path-direct-read` (gunbc.plans.names_without_imports,
//! PR 2 of the import-cut series; full-path-direct-read / v1-one-type-checker /
//! declaration-identity-switchover land together).
//!
//! Contract row, first clause: "Two providers for one path refuse, naming both." The
//! provider census (v1.compiler.infer) folds every module node's items keyed by the full
//! authored path (module path + item name) and refuses a path with two DISTINCT providers
//! (different authoring sites) BEFORE the index is read. A path is keyed by the `module`
//! header path, so two files that both declare `module dup.a` and each declare `type Thing`
//! are two providers of `dup.a.Thing`. `check_duplicate_declarations` (v1.compiler.resolve)
//! is per-module-node and does NOT see this cross-file case, so the refusal is isolable to
//! the census and is emitted once per provider (both authoring sites are named).
//!
//! Accepted twin: distinct module paths (`ok.a.Thing`, `ok.b.Thing`) give one provider each
//! and are accepted (no census refusal), so the refusal is keyed by the full path and not by
//! the bare item name.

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

/// The refusal arm: two files share one module header path and one item name. The census
/// must refuse, naming BOTH provider authoring sites.
#[test]
fn two_providers_for_one_full_path_refuse_naming_both() {
    let msgs = error_diag_messages(vec![
        src(
            "dup_a_one.dag",
            "module dup.a\ntype Thing { x: Int }\nfn use_a(v: Thing) -> Thing { v }\n",
        ),
        src("dup_a_two.dag", "module dup.a\ntype Thing { y: Int }\n"),
    ]);
    eprintln!("[two_providers] error messages:\n{}", msgs.join("\n"));

    let named: Vec<&String> = msgs
        .iter()
        .filter(|m| {
            m.contains("duplicate declaration") && m.contains("Thing") && m.contains("dup.a")
        })
        .collect();

    assert!(
        !named.is_empty(),
        "expected a census refusal naming dup.a.Thing for the two-provider path; got {msgs:?}"
    );
    assert!(
        named.len() >= 2,
        "expected BOTH providers named (>=2 located refusals), got {} in {msgs:?}",
        named.len()
    );
}

/// The accepted twin: the SAME shape, but one provider per full path (distinct module
/// header paths), so nothing is refused. This pins that the census keys the FULL path, not
/// the bare item name.
#[test]
fn one_provider_per_full_path_is_accepted() {
    let msgs = error_diag_messages(vec![
        src(
            "ok_a.dag",
            "module ok.a\ntype Thing { x: Int }\nfn use_a(v: Thing) -> Thing { v }\n",
        ),
        src(
            "ok_b.dag",
            "module ok.b\ntype Thing { y: Int }\nfn use_b(v: Thing) -> Thing { v }\n",
        ),
    ]);
    eprintln!("[one_provider] error messages:\n{}", msgs.join("\n"));

    let named: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("duplicate declaration") && m.contains("Thing"))
        .collect();

    assert!(
        named.is_empty(),
        "accepted twin must not be refused by the census; got {msgs:?}"
    );
}

/// The intra-module case, now owned by the SAME census authority after the root cutover:
/// the former per-module `check_duplicate_declarations` (03_resolve) handled two items of one
/// name in ONE module; it is deleted so the census is the single authority for one fact. This
/// case pins that the census still refuses it (one module, two `type Thing`, distinct spans ->
/// two providers of `dup.c.Thing`), naming both. Without the census subsuming it, the deletion
/// would silently reopen the intra-module duplicate hole.
#[test]
fn intra_module_two_declarations_of_one_name_are_refused_by_the_census() {
    let msgs = error_diag_messages(vec![src(
        "dup_c.dag",
        "module dup.c\ntype Thing { x: Int }\ntype Thing { y: Int }\n",
    )]);
    eprintln!("[intra_module] error messages:\n{}", msgs.join("\n"));

    let named: Vec<&String> = msgs
        .iter()
        .filter(|m| {
            m.contains("duplicate declaration") && m.contains("Thing") && m.contains("dup.c")
        })
        .collect();

    assert!(
        !named.is_empty(),
        "the census must refuse the intra-module duplicate after the cutover; got {msgs:?}"
    );
}
