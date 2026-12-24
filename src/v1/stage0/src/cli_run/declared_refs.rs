// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 4 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::disallowed_macros,  // 2
    dead_code,  // 2
)]
// cli_run.rs is this module's PARENT, and an `#![allow]` there reaches every module
// under it -- the same cascade this commit removed at the crate root, one level down.
// These are the names its roster carries that this module does not trip, restored to
// warn so `-D warnings` still judges them here. A name moves from this list to the
// allow list above only with a counted site, never silently.
#![warn(
    unused_imports,
    clippy::assertions_on_constants,
    clippy::clone_on_copy,
    clippy::cloned_ref_to_slice_refs,
    clippy::collapsible_str_replace,
    clippy::doc_lazy_continuation,
    clippy::empty_line_after_doc_comments,
    clippy::enum_variant_names,
    clippy::iter_kv_map,
    clippy::manual_is_multiple_of,
    clippy::manual_strip,
    clippy::map_identity,
    clippy::missing_const_for_thread_local,
    clippy::needless_borrow,
    clippy::needless_lifetimes,
    clippy::only_used_in_recursion,
    clippy::ptr_arg,
    clippy::redundant_closure,
    clippy::single_char_add_str,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::unnecessary_to_owned,
    clippy::unneeded_struct_pattern,
    clippy::useless_vec,
    unused_mut
)]

use super::*;
use crate::v1_compiler_compile;

fn classify_unlisted_import_binding_source(
    graph: &ResolvedGraph,
    consumer: &str,
    symbol: &str,
) -> (Option<UnlistedImportBindingSource>, Option<String>) {
    use crate::v1_std_core::{module_imports, LeafOwner};
    use UnlistedImportBindingSource::*;
    let module = match definer_module_for_name(graph, symbol) {
        None => return (None, None),
        Some(LeafOwner::LeafAmbiguous) => return (Some(AmbiguousLeaf), None),
        Some(LeafOwner::SingleOwner { module }) => module,
    };
    let listed = graph
        .modules
        .iter()
        .find(|m| m.type_env.module_path == consumer)
        .is_some_and(|m| {
            module_imports(m.module.clone())
                .iter()
                .any(|imp| imp.name == module)
        });
    let source = if listed {
        ListedImport
    } else if symbol.contains('.') {
        DefinerResolvable
    } else {
        PoolCoincidence
    };
    (Some(source), Some(module))
}

/// Classify binding on an already-resolved declared-import-closure compile. `graph: None` is not
/// an observed refusal — the module never ingested — so it returns `NotRunnable` (P1(b), #7835).
/// Any hard diagnostic on the compile also refuses observation: a graph with hard errors did not
/// produce a trustworthy binding observation (#7835 producer control).
pub fn declared_import_closure_binding_observation_from_resolved(
    resolved: &v1_compiler_compile::ResolvedPipelineResult,
    consumer_module: &str,
    symbol: &str,
) -> DeclaredImportClosureBindingObservation {
    let graph = match resolved.graph.as_ref() {
        Some(g) => g.as_ref(),
        None => {
            return DeclaredImportClosureBindingObservation::NotRunnable(
                "declared-import-closure compile produced no graph (parse/frontend refusal)"
                    .to_string(),
            );
        }
    };
    let mut exempted = 0i64;
    let mut hard_count = 0i64;
    for diagnostic in resolved
        .diagnostics
        .iter()
        .filter(|d| compile_clean_diagnostic_is_hard(d))
    {
        if class_b_diagnostic_is_named_exception(diagnostic) {
            exempted += 1;
        } else {
            hard_count += 1;
        }
    }
    if exempted > 0 {
        eprintln!(
            "[class-b-accidental-coverage] {exempted} hard diagnostic(s) exempted by the \
             named roster (import-free modules binding by pool membership); \
             dissolve-on: closure-independent binding or the provable-coverage check"
        );
    }
    if hard_count > 0 {
        // NAME THE DIAGNOSTICS, do not merely count them. A bare count cannot tell a
        // consumer "all of these are the one known accidental-coverage specimen" from
        // "a new regression is hiding among them", so every downstream row had to treat
        // the two identically — the state-space conflation DESIGN names. The identities
        // are what a counted exception row must join against, so the refusal carries them.
        let mut named: Vec<String> = resolved
            .diagnostics
            .iter()
            .filter(|d| compile_clean_diagnostic_is_hard(d))
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        named.sort();
        named.dedup();
        let cause = format!(
            "declared-import-closure compile produced {hard_count} hard diagnostic(s); \
             binding observation refused; identities: {}",
            named.join(" | ")
        );
        // Stopped-line audit read: the gate's Bool collapses refused and genuinely-unlisted
        // into one false, so without this the cause is unobservable from outside.
        if std::env::var("GUNBC_CLASS_B_REFUSAL_TRACE").as_deref() == Ok("1") {
            eprintln!("[class-b-refusal] {cause}");
        }
        return DeclaredImportClosureBindingObservation::NotRunnable(cause);
    }
    let (binding_source, definer) =
        classify_unlisted_import_binding_source(graph, consumer_module, symbol);
    let symbol_resolves = binding_source.is_some();
    DeclaredImportClosureBindingObservation::Observed(DeclaredImportClosureBindingObserved {
        binding_source,
        definer_module: definer,
        symbol_resolves,
        blocking_hard_diagnostic_count: 0,
    })
}

#[test]
fn binding_lookup_distinguishes_an_ambiguous_leaf_from_an_absent_one() {
    use crate::v1_std_core::LeafOwner;
    let graph = ResolvedGraph {
        modules: Rc::new(im::Vector::new()),
        item_registry: Rc::new(im::HashMap::new()),
        diagnostics: Rc::new(im::Vector::new()),
        item_leaf_owner_modules: Rc::new(im::hashmap! {
            "shared".to_string() => Rc::new(LeafOwner::LeafAmbiguous),
            "sole".to_string() => Rc::new(LeafOwner::SingleOwner { module: "owner".into() }),
        }),
    };
    let classify = |name| classify_unlisted_import_binding_source(&graph, "consumer", name);
    use UnlistedImportBindingSource::*;
    assert_eq!(classify("missing"), (None, None));
    assert_eq!(classify("alias.shared"), (Some(AmbiguousLeaf), None));
    assert_eq!(
        classify("alias.sole"),
        (Some(DefinerResolvable), Some("owner".into()))
    );
    assert_eq!(
        classify("sole"),
        (Some(PoolCoincidence), Some("owner".into()))
    );
}
