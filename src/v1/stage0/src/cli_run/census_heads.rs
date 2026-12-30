// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 9 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::clone_on_copy,  // 6
    clippy::type_complexity,  // 1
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
    clippy::cloned_ref_to_slice_refs,
    clippy::collapsible_str_replace,
    clippy::disallowed_macros,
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
    clippy::unnecessary_to_owned,
    clippy::unneeded_struct_pattern,
    clippy::useless_vec,
    unused_mut
)]

use crate::v1_compiler_compile;
use crate::v1_compiler_parse;
use crate::v1_compiler_tokenize;
use crate::v1_std_core::{build_newline_index, diagnostic_to_message, Node};
use std::rc::Rc;

/// One module read BOTH ways and normalized by the census, so the two readings can be
/// compared as an identity rather than described as similar.
///
/// `census_heads_module_node` is applied to both sides. That is what makes the comparison
/// meaningful rather than trivially false: the body slot is the one slot the heads reading
/// deliberately fills differently, the normalizer overwrites it on both sides, and what
/// remains is exactly the declaration heads the pool census consumes. A skip that swallowed
/// a declaration, mis-counted a brace depth, or left the token stream one token off changes
/// the head list and diverges here.
///
/// Both readings start from the SAME intern-table snapshot and neither writes back, so the
/// sides are symmetric — a difference is the reading, never the order they ran in.
pub(crate) fn census_heads_both_readings(
    table: &Rc<crate::v1_std_core::InternTable>,
    source: &Rc<v1_compiler_compile::SourceFile>,
) -> (
    (Result<Rc<Node>, String>, u128),
    (Result<Rc<Node>, String>, u128),
) {
    let tokens = v1_compiler_tokenize::tokenize_module(
        source.content.clone(),
        source.path.clone(),
        crate::extdeps_languages_dag_syntax::dag_parse_environment(),
    );
    let nl_index = build_newline_index(source.path.clone(), source.content.clone());
    let indices = Rc::new(im::hashmap! {source.path.clone() => nl_index});
    let read = |heads_only: bool| -> (Result<Rc<Node>, String>, u128) {
        let started = std::time::Instant::now();
        let parsed = if heads_only {
            v1_compiler_parse::parse_heads_with_table(
                tokens.clone(),
                indices.clone(),
                table.clone(),
            )
        } else {
            v1_compiler_parse::parse_with_table(tokens.clone(), indices.clone(), table.clone())
        };
        let nanos = started.elapsed().as_nanos();
        if let Some(err) = &parsed.result.error {
            return (Err(diagnostic_to_message(err.diagnostic.clone())), nanos);
        }
        match &parsed.result.module {
            Some(module) => (
                Ok(v1_compiler_compile::census_heads_module_node(
                    module.clone(),
                )),
                nanos,
            ),
            None => (Err("no module in parse result".to_string()), nanos),
        }
    };
    (read(false), read(true))
}

#[cfg(test)]
mod heads_reading_item_boundary_tests {
    //! A DATA VALUE ENDS WHERE AN ITEM BEGINS, and "an item begins" is the grammar's own answer:
    //! its item forms plus the test marker `parse_item` peels first. The heads reading used a
    //! hand-written keyword list with no test marker, so the test item below was consumed into the
    //! data value above it and its name vanished from every pool census on that reading. The
    //! declaration-name population of `heads_reading_differential` is this class's corpus-wide
    //! reading; this is its smallest specimen. Local diligence only: the Rust unit run is off the
    //! merge path (`gunbc.rung_drop` `rust_unit_tests_off_the_merge_path`).
    #[test]
    fn a_test_item_after_a_data_value_is_its_own_item() {
        let heads = super::super::pool_acquire::heads_reading_for(
            "dag/test/fixture/heads_after_data_provider.dag",
            include_str!("../../../../../dag/test/fixture/heads_after_data_provider.dag"),
        );
        assert!(heads.error.is_none(), "heads reading refused the specimen");
        let names: Vec<_> = heads
            .module
            .as_ref()
            .expect("module")
            .children
            .iter()
            .map(|item| item.name.clone())
            .collect();
        assert!(
            names.iter().any(|n| n == "heads_after_data_marked_probe"),
            "the test item after the data value was swallowed: {names:?}"
        );
        assert!(
            names.iter().any(|n| n == "heads_before_data_marked_probe"),
            "the control row before the data value must also be read: {names:?}"
        );
    }
}
