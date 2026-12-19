// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 1 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::field_reassign_with_default,  // 1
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
    clippy::type_complexity,
    clippy::unnecessary_to_owned,
    clippy::unneeded_struct_pattern,
    clippy::useless_vec,
    dead_code,
    unused_mut
)]

use super::*;

pub(crate) fn frozen_path_deferral_rows_from_source(content: &str) -> Vec<(String, Vec<String>)> {
    const HEAD: &str = "FrozenPathDeferral {";
    let mut rows: Vec<(String, Vec<String>)> = Vec::new();
    let mut cursor = 0usize;
    while let Some(offset) = content[cursor..].find(HEAD) {
        let at = cursor + offset;
        cursor = at + HEAD.len();
        // `type FrozenPathDeferral {` is the declaration, not a row.
        if content[..at].trim_end().ends_with("type") {
            continue;
        }
        let rest = &content[cursor..];
        let entry = quoted_after_field(rest, "entry:").unwrap_or_else(|| {
            panic!(
                "witness deferral freeze: FrozenPathDeferral head at byte {at} of \
                 {WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL} has no parseable `entry:` literal"
            )
        });
        let list = bracket_list_after_field(rest, "functions:").unwrap_or_else(|| {
            panic!(
                "witness deferral freeze: FrozenPathDeferral row `{entry}` in \
                 {WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL} has no parseable `functions:` list"
            )
        });
        let functions = quoted_literals(&list);
        if functions.is_empty() {
            panic!(
                "witness deferral freeze: FrozenPathDeferral row `{entry}` declares an empty \
                 function list — a freeze row covering nothing is a row that should be deleted"
            );
        }
        rows.push((entry, functions));
    }
    rows
}

pub(crate) fn frozen_path_deferral_keys_from_source(content: &str) -> Vec<String> {
    let mut keys: Vec<String> = Vec::new();
    for (entry, functions) in frozen_path_deferral_rows_from_source(content) {
        for function in functions {
            let key = witness_admission_manifest_key(&entry, &function);
            if !keys.iter().any(|k| k == &key) {
                keys.push(key);
            }
        }
    }
    keys
}

/// The pure fold the gate is built from — the grain the fixture controls plant into.
pub(crate) fn frozen_path_deferral_additions_in(
    current: &[String],
    base: &[String],
) -> Vec<String> {
    current
        .iter()
        .filter(|k| !base.iter().any(|b| b == *k))
        .cloned()
        .collect()
}

// --- Fallback-arm census (W2, fallback-arm-census (plan doc deleted 2026-08-28)) ---
// Per-arm structural wildcard walk over decl_facts. Classifies each MatchPattern::Wildcard
// arm into exactly one of: refuses | completes_closed_total | declared_interim |
// answers_on_open | unknown. Completeness: class counts sum to structural wildcard-arm
// count (authority). Text `_ =>` grep is a measured over-approx, not the reconciliation
// denominator. Zero production behavior change — register only.
