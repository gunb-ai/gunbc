// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 11 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::disallowed_macros,  // 7
    dead_code,  // 4
    unused_imports,  // 0 -- pre-existing
)]
// cli_run.rs is this module's PARENT, and an `#![allow]` there reaches every module
// under it -- the same cascade this commit removed at the crate root, one level down.
// These are the names its roster carries that this module does not trip, restored to
// warn so `-D warnings` still judges them here. A name moves from this list to the
// allow list above only with a counted site, never silently.
#![warn(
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
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::io::Write;
use std::path::PathBuf;
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use crate::coproduct_reflection::{decl_facts_corpus_walk, DeclFactRaw};
use crate::module_path_index::{
    parse_module_binding, ModuleBindingOutcome, ModuleBindingRefusal, ParsedModuleBinding,
};
use crate::std_node::compiler_recursive_types;
use crate::std_syntax::LiteralValue;
use crate::std_types::{kernel_type_set, SourceSpan};
use crate::v1_compiler_compile;
use crate::v1_compiler_infer;
use crate::v1_compiler_infer_env::{
    lookup_binding_by_name, lookup_type_by_name, qualified_all_but_last, symbol_index_insert,
    symbol_index_lookup, GlobalBareLookupState, SymbolIndex, TypeEnv,
};
use crate::v1_compiler_infer_items::{item_kind, ItemInfo, ItemKind, ResolvedGraph, TypedModule};
use crate::v1_compiler_infer_lookup::global_bare_callable_node;
use crate::v1_compiler_infer_method::infer_builtin_call_type;
use crate::v1_compiler_infer_sigs::{lookup_resolved_sig, ResolvedFuncEnv, ResolvedFuncSig};
use crate::v1_compiler_normalize;
use crate::v1_compiler_parse;
use crate::v1_compiler_resolve;
use crate::v1_compiler_tokenize;
use crate::v1_interpreter;
use crate::v1_interpreter::str_value;
use crate::v1_interpreter::Value;
use crate::v1_rt;
use crate::v1_std_core::{
    arg_name_at, arg_value, arm_body, arm_pattern, authored_name_at, block_stmts,
    build_newline_index, byte_to_line_col, diagnostic_to_message, diagnostic_to_span,
    empty_intern_table, empty_node_list, expr_call_func_at, expr_method_name_at, expr_var_name_at,
    field_access_base, field_access_field_at, field_init_node_name_at, field_init_node_value,
    has_child_named, inferred_to_node, intern, is_error_diagnostic,
    is_interpreter_blocking_diagnostic, let_binding_name_at, let_value, make_error_node,
    match_arm_nodes, match_scrutinee, method_arg_nodes, method_receiver, module_items, no_span,
    param_node_name_at, param_node_type_expr, Cardinality, CompilerDiagnostic, Connective,
    ErrorNode, ExprData, ExprErrorKind, InferredNode, InternTable, MatchPattern, NewlineIndex,
    Node,
};
use serde::Serialize;

/// Project the `witness_layer_roots` `List<String>` literal out of the ci_layer_roots authority.
pub(crate) fn witness_layer_roots_from_source(content: &str) -> Vec<String> {
    string_list_data_from_ci_layer_roots_source(content, WITNESS_LAYER_ROOTS_DATA_NAME)
}

/// Project the typed `witness_exclusion_frontier` rows out of a `.dag` module's SOURCE TEXT
/// via the real front-end (`tokenize` + `parse`) — the record-literal sibling of
/// `string_list_data_from_module_source`. Fail-closed: a parse error, a missing data def,
/// a non-record element, a missing/non-literal `pattern` field, or an unrecognized
/// classification name is a loud panic, never a silent fallback.
// 🟡 dissolve-on: hand-Rust reader over the `.dag` authority — dissolves when the host
// consumes an emitted manifest of the frontier rows (rows supplied at the boundary, no
// host-side source parse), together with WITNESS_EXCLUSION_CLASSIFICATIONS above; the
// scaffold classification is carried at the model authority in
// `gunbc.roster_registry.roster_registry_visibility_note`.
pub(crate) fn witness_exclusion_rows_from_module_source(
    module_rel_path: &str,
    content: &str,
) -> Vec<WitnessExclusionRowRaw> {
    use crate::v1_std_core::{ExprData, LiteralValue};

    let parsed = parse_data_module("exclusion frontier reader", module_rel_path, content)
        .unwrap_or_else(|message| panic!("{message}"));
    let source_indices = parsed.source_indices;
    let data_name = WITNESS_EXCLUSION_FRONTIER_DATA_NAME;
    for item in parsed.items.iter() {
        if item.name != data_name
            || item.module_item_kind
                != crate::v1_std_core::ParsedModuleItemKind::ModuleItemDataValue
        {
            continue;
        }
        let body = item.body.as_ref().unwrap_or_else(|| {
            panic!("exclusion frontier reader: `data {data_name}` in {module_rel_path} has no value body")
        });
        if !matches!(body.expr_data.as_ref(), ExprData::ExprListLit) {
            panic!(
                "exclusion frontier reader: `data {data_name}` in {module_rel_path} is not a \
                 list literal"
            );
        }
        let mut rows = Vec::new();
        for el in body.children.iter() {
            if !matches!(el.expr_data.as_ref(), ExprData::ExprRecordLit { .. }) {
                panic!(
                    "exclusion frontier reader: an element of `{data_name}` in \
                     {module_rel_path} is not a record literal (refusing — rows must stay \
                     directly host-readable)"
                );
            }
            let mut pattern: Option<String> = None;
            let mut classification: Option<String> = None;
            for field in el.children.iter() {
                let fname = crate::v1_std_core::field_init_node_name_at(
                    field.clone(),
                    source_indices.clone(),
                );
                let value = crate::v1_std_core::field_init_node_value(field.clone());
                match fname.as_str() {
                    "pattern" => match value.expr_data.as_ref() {
                        ExprData::ExprLiteral { value: lit } => match lit.as_ref() {
                            LiteralValue::LitStr { value: s } => pattern = Some(s.clone()),
                            _ => panic!(
                                "exclusion frontier reader: `pattern` in a `{data_name}` row \
                                 of {module_rel_path} is not a string literal"
                            ),
                        },
                        _ => panic!(
                            "exclusion frontier reader: `pattern` in a `{data_name}` row of \
                             {module_rel_path} is not a literal"
                        ),
                    },
                    "classification" => {
                        let name = crate::v1_std_core::field_init_node_name_at(
                            value.clone(),
                            source_indices.clone(),
                        );
                        if !WITNESS_EXCLUSION_CLASSIFICATIONS.contains(&name.as_str()) {
                            panic!(
                                "exclusion frontier reader: unrecognized classification \
                                 {name:?} in a `{data_name}` row of {module_rel_path} \
                                 (recognized: {WITNESS_EXCLUSION_CLASSIFICATIONS:?})"
                            );
                        }
                        classification = Some(name);
                    }
                    _ => {}
                }
            }
            let pattern = pattern.unwrap_or_else(|| {
                panic!(
                    "exclusion frontier reader: a `{data_name}` row in {module_rel_path} has \
                     no `pattern` field"
                )
            });
            let classification = classification.unwrap_or_else(|| {
                panic!(
                    "exclusion frontier reader: row {pattern:?} in {module_rel_path} has no \
                     `classification` field"
                )
            });
            rows.push(WitnessExclusionRowRaw {
                pattern,
                classification,
            });
        }
        if rows.is_empty() {
            panic!(
                "exclusion frontier reader: `{data_name}` in {module_rel_path} is empty \
                 (fail-closed)"
            );
        }
        return rows;
    }
    panic!("exclusion frontier reader: no `data {data_name}` def in {module_rel_path}")
}

/// Project the discovery-exclusion patterns out of the typed frontier rows.
pub(crate) fn witness_exclusion_substrings_from_source(content: &str) -> Vec<String> {
    witness_exclusion_rows_from_module_source(CI_LAYER_ROOTS_AUTHORITY_REL, content)
        .into_iter()
        .map(|r| r.pattern)
        .collect()
}

/// The witness layer roots, read live from the single .dag authority and memoized.
///
/// VISIBILITY WIDENED `pub(crate)` -> `pub` by the cli-run cut, and the reason is a gunbc.design_argument::single_authority one
/// rather than a convenience. The driver seam in `main.rs` is a separate crate, so it could
/// not see this; the alternative was to spell `["dag", "src/v2"]` as a literal beside the
/// `ci` verb, which forks a live authority that is READ FROM `.dag` at runtime into a
/// hand-written constant that cannot track it. Exposing the existing single authority is
/// not new investment in the frozen engine — nothing here is re-homed, reshaped, or
/// reimplemented, and the body is untouched.
pub fn witness_layer_roots() -> Vec<String> {
    static ROOTS: OnceLock<Vec<String>> = OnceLock::new();
    ROOTS
        .get_or_init(|| witness_layer_roots_from_source(ci_layer_roots_authority_content()))
        .clone()
}

/// Floor discovery path exclusions — single authority `gunbc.ci.ci_layer_roots.witness_exclusion_substrings`.
pub fn witness_exclusion_substrings() -> Vec<String> {
    static EXCLUDES: OnceLock<Vec<String>> = OnceLock::new();
    EXCLUDES
        .get_or_init(
            || witness_exclusion_substrings_from_source(ci_layer_roots_authority_content()),
        )
        .clone()
}

pub(crate) fn witness_admission_manifest_key(entry: &str, function: &str) -> String {
    format!("{entry}::{function}")
}

/// INTERIM hand-Rust scaffold (`CLI_RUN_WITNESS_ADMISSION_SOURCE_SCAN_SCAFFOLD_MARKER` / gunbc.design_argument::self_hosting).
///
/// Fail-closed in BOTH directions (gunbc.design_argument::fail_closed): every occurrence of a recognized row head either
/// parses to a key, is a verified definition or non-literal pass-through site, or PANICS with
/// its location — a mis-parse stops the line and never silently excuses an orphan; and a
/// consumer expressed in an unrecognized form yields NO key, so its deferred row surfaces as
/// a loud orphan rather than being absorbed.
pub(crate) fn witness_admission_entry_function_keys_from_source(
    source_label: &str,
    content: &str,
) -> Vec<String> {
    // `known_red_probe(` replaced `probe_red(` and the seed-emitter wet row constructor when the
    // quarantine moved to one function-grain authority (2026-08-03): both cadences now author the
    // same row shape in `gunbc.explicit_witness_admission`, so one head reads both.
    let heads: [(&str, &str); 6] = [
        ("bin_wet(", "entry: String"),
        ("known_red_probe(", "entry: NonEmptyStr"),
        ("self_host_wet_entry(", "entry: String"),
        ("SelfHostWetReceiptBinding {", ""),
        ("RehomedBinWetRow {", ""),
        ("SubstrateLongLaneRow {", ""),
    ];
    witness_admission_keys_for_heads(source_label, content, &heads)
}

fn witness_admission_keys_for_heads(
    source_label: &str,
    content: &str,
    heads: &[(&str, &str)],
) -> Vec<String> {
    const WINDOW: usize = 400;
    let mut keys: Vec<String> = Vec::new();
    fn push_pair(keys: &mut Vec<String>, entry: &str, function: &str) {
        // U3 file-grain: empty `f: ""` means every test decl in the entry. Admission
        // keys must expand the same way `expand_explicit_entries` does for execution —
        // otherwise deferred leaf rows (entry::leaf) never match the unexpanded
        // consumer key (entry::) and Phase 0(b) falsely refuses (roadmap_belt #7273).
        if test_module_hygiene_bridge::is_file_grain_function(function) {
            let path = workspace_root().join(entry);
            let names = test_module_hygiene_bridge::enumerate_entry_test_fns(
                path.to_str().unwrap_or(entry),
            )
            .unwrap_or_else(|e| {
                panic!(
                    "witness admission: file-grain `{entry}` failed to enumerate test decls: {e}"
                )
            });
            for name in names {
                let key = witness_admission_manifest_key(entry, &name);
                if !keys.iter().any(|k| k == &key) {
                    keys.push(key);
                }
            }
            return;
        }
        let key = witness_admission_manifest_key(entry, function);
        if !keys.iter().any(|k| k == &key) {
            keys.push(key);
        }
    }
    for &(head, def_sig) in heads {
        let mut search_from = 0;
        while let Some(rel) = content[search_from..].find(head) {
            let occ = search_from + rel;
            search_from = occ + head.len();
            // Word-boundary guard: `bin_wet(` must not match inside a longer identifier
            // (`witness_exclusion_row_is_rehomed_bin_wet(row: …)` — the class that panicked
            // run 30033250697). A head preceded by an identifier char is a different name.
            if occ > 0 {
                let prev = content.as_bytes()[occ - 1];
                if prev.is_ascii_alphanumeric() || prev == b'_' {
                    continue;
                }
            }
            let after = &content[search_from..];
            // WINDOW is a BYTE budget, but `after` is UTF-8: clamping with `min` alone
            // slices mid-character whenever byte `WINDOW` lands inside a multi-byte char,
            // and the admission rows this reads are prose that routinely contains one
            // (em dash, arrow). That panicked the whole floor worker — exit 101, no
            // terminal receipt — on a row whose reason string simply happened to put an
            // em dash across byte 400. Every other slice in this function takes its
            // offset from `find`/`split_once`, which return char boundaries; this fixed
            // offset was the only unguarded one. Walk down to the nearest boundary so a
            // long row is truncated rather than fatal.
            let window_end = {
                let mut end = after.len().min(WINDOW);
                while end > 0 && !after.is_char_boundary(end) {
                    end -= 1;
                }
                end
            };
            let window = &after[..window_end];
            let trimmed = window.trim_start();
            if !def_sig.is_empty() && trimmed.starts_with(def_sig) {
                continue;
            }
            if def_sig.is_empty() && content[..occ].ends_with("type ") {
                continue;
            }
            let Some(entry_rel) = window.find("entry: \"") else {
                if window.contains("entry: ") {
                    continue;
                }
                panic!(
                    "witness admission: {source_label}: `{head}` at byte {occ} has no \
                     recognizable `entry:` argument in range — refusing; a mis-parse must \
                     stop the line, never excuse an orphan"
                );
            };
            let entry_start = entry_rel + "entry: \"".len();
            let Some((entry, after_entry)) = window[entry_start..].split_once('"') else {
                panic!(
                    "witness admission: {source_label}: unterminated entry literal after \
                     `{head}` at byte {occ} — refusing"
                );
            };
            let marker = after_entry.find("f: \"").map(|p| (p, "f: \"")).or_else(|| {
                after_entry
                    .find("function: \"")
                    .map(|p| (p, "function: \""))
            });
            let Some((fn_pos, fn_marker)) = marker else {
                panic!(
                    "witness admission: {source_label}: `{head}` row for entry {entry:?} at \
                     byte {occ} has no `f:`/`function:` literal in range — refusing"
                );
            };
            let fn_start = fn_pos + fn_marker.len();
            let Some((function, _)) = after_entry[fn_start..].split_once('"') else {
                panic!(
                    "witness admission: {source_label}: unterminated function literal after \
                     `{head}` row for entry {entry:?} at byte {occ} — refusing"
                );
            };
            push_pair(&mut keys, entry, function);
        }
    }
    keys.sort();
    keys
}

pub fn witness_admission_explicit_consumer_keys() -> Vec<String> {
    static KEYS: OnceLock<Vec<String>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let mut keys = witness_admission_entry_function_keys_from_source(
            "dag/gunbc/ci/ci_layer_roots.dag",
            ci_layer_roots_authority_content(),
        );
        let wet =
            std::fs::read_to_string(workspace_root().join(WET_RECEIPT_ENROLLMENT_AUTHORITY_REL))
                .unwrap_or_else(|e| {
                    panic!(
                        "witness admission: failed to read {}: {e}",
                        WET_RECEIPT_ENROLLMENT_AUTHORITY_REL
                    )
                });
        for key in witness_admission_entry_function_keys_from_source(
            WET_RECEIPT_ENROLLMENT_AUTHORITY_REL,
            &wet,
        ) {
            if !keys.iter().any(|k| k == &key) {
                keys.push(key);
            }
        }
        for key in explicit_witness_admission_keys().iter().cloned() {
            if !keys.iter().any(|k| k == &key) {
                keys.push(key);
            }
        }
        for key in commit_roster_witness_claim_keys().iter().cloned() {
            if !keys.iter().any(|k| k == &key) {
                keys.push(key);
            }
        }
        keys.sort();
        keys
    })
    .clone()
}

/// The occurrence's terminal outcome as a stable receipt token.
///
/// EXHAUSTIVE ON PURPOSE -- there is no `_` arm. A new `ClaimOutcome` variant must fail to
/// compile here rather than be absorbed into a plausible existing label, which is the
/// silent-widen arm gunbc.design_argument::fail_closed forbids.
pub(crate) fn witness_execution_outcome_label(outcome: &ClaimOutcome) -> &'static str {
    match outcome {
        ClaimOutcome::Pass => "pass",
        ClaimOutcome::Fail => "fail",
        ClaimOutcome::ExitFailure { .. } => "exit_failure",
        ClaimOutcome::NotBool { .. } => "not_bool",
        ClaimOutcome::RuntimeError { .. } => "runtime_error",
        // SITE 4. "timed_out" over both arms is what put `outcome=timed_out` on the over-cost
        // line of a row the same ledger reported as having completed.
        ClaimOutcome::BudgetInterrupted { .. } => "budget_interrupted",
        ClaimOutcome::CompletedOverBudget { .. } => "completed_over_budget",
        ClaimOutcome::HostToolUnresolved { .. } => "host_tool_unresolved",
        ClaimOutcome::HostEffectRefused { .. } => "host_effect_refused",
        ClaimOutcome::CacheNamespaceUnobserved { .. } => "cache_namespace_unobserved",
        // Its own token, not `host_effect_refused`: this is the fixture-row route refusing to
        // compile a fixture, and a receipt that says "the host effect was refused" about a claim
        // that never reached a host effect would be a false specific on the ledger.
        ClaimOutcome::FixtureCheckRefused { .. } => "fixture_check_refused",
        ClaimOutcome::Panicked { .. } => "panicked",
        ClaimOutcome::NotAttempted { .. } => "not_attempted",
    }
}
