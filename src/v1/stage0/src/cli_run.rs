#![allow(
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
    unused_imports,
    unused_mut,
)]

use im::HashMap;
use std::cell::{Cell, RefCell};
use std::collections::{BTreeMap, BTreeSet, HashSet, VecDeque};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock, RwLock};

use crate::coproduct_reflection::{decl_facts_corpus_walk, DeclFactRaw};
use crate::module_path_index::{
    parse_module_binding, ModuleBindingOutcome, ModuleBindingRefusal, ParsedModuleBinding,
};
use crate::std_node::compiler_recursive_types;
use crate::std_syntax::LiteralValue;
use crate::std_types::{is_kernel_type, kernel_type_set, SourceSpan};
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
use crate::v1_compiler_infer_types::node_declaration_identity;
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
    param_node_name_at, param_node_type_expr, type_reference_identity, Cardinality,
    CompilerDiagnostic, Connective, ErrorNode, ExprData, ExprErrorKind, InferredNode, InternTable,
    LeafOwner, MatchPattern, NewlineIndex, Node, TypeDeclarationProvenance, TypeReferenceIdentity,
};
use serde::Serialize;

mod census_heads;
mod checker_dependency;
pub use checker_dependency::write_checker_inputs_record;
mod claim_execution;
#[path = "declaration_index.rs"]
pub mod declaration_index;
pub mod derived_row_roster;
mod emission;
mod emitted_crate_workspace_host;
mod materialization_shadow;
mod native_lane_runner;
mod native_product_cache;
pub mod reach_base_standings;
pub mod required_ci_measurement;
pub mod stage0_command;
pub use claim_execution::*;
pub mod fixture_row_route;
pub mod http_ingress_host;
mod native_cache_namespace;
mod required_floor_runner;
pub(super) mod resolved_program_store;
pub mod rostered_row_join;
pub mod scope_rank_view;
mod serve_budget_refusal;
pub use emitted_crate_workspace_host::{run_emitted_crate_workspace, EmittedCrateWorkspaceHeld};
pub use emitted_crate_workspace_host::{write_emitted_workspace, EmittedWorkspace};
pub use native_lane_runner::{
    emitted_build_not_clean_cause, run_native_claim_program, run_native_serve_program,
    run_required_v2_native, run_self_host, run_self_host_frontier, run_v2_native_cli,
    run_v2_native_cli_emit, run_v2_native_frontier, NativeClaimProgramAttempt,
    NativeClaimProgramRun, NativeFrontierRun, NativeMemberTermination, NativeRouteOutcome,
    NativeServeContention, NativeServeLaunches, NativeServePhases, NativeServeProgramRun,
    PreparationCause, PreparationRefusal, SelfHostHeld, V2NativeCliHeld,
};
pub(crate) use required_floor_runner::*;
mod entry_resolve;
pub mod pre_entry_phase;
pub use entry_resolve::resolve_virtual_entry_compile_closure;
pub(crate) use entry_resolve::*;

pub fn required_lane_judged_module_identities_for_ci() -> Vec<String> {
    entry_resolve::required_lane_judged_module_identities()
}

pub use entry_resolve::{
    process_shared_index_or_refuse, resolve_entry_graph, resolve_entry_with_index,
    resolve_entry_with_index_typed, resolve_seeded_compile_closure, resolve_stage_totals,
    whole_tree_resolved_ctx, EntryResolveRefusal,
};
mod p1_cohort;
pub(crate) use census_heads::*;
pub(crate) use p1_cohort::*;
mod declared_refs;
pub use declared_refs::declared_import_closure_binding_observation_from_resolved;
pub(crate) use declared_refs::*;
mod complexity_gates;
pub(crate) use complexity_gates::*;
mod emit_host;
pub use emit_host::compile_dag_multi_module_fixture;
pub(crate) use emit_host::*;
pub use emit_host::{
    compile_dag_diagnostic_census, compile_dag_diagnostic_census_cost_counts,
    reset_compile_dag_diagnostic_census_cost_counts,
};
pub use emit_host::{
    emit_resolved_for_target_counting, every_module_render_calls, non_empty_selected_render_calls,
};
mod witness_gates;
pub use witness_gates::witness_exclusion_substrings;
pub use witness_gates::witness_layer_roots;
pub(crate) use witness_gates::*;
mod class_b_census;
mod transport_word;
pub(crate) use class_b_census::*;
#[cfg(test)]
mod non_fold_residue;
#[cfg(test)]
pub(crate) use non_fold_residue::*;
mod compile_clean;
pub use compile_clean::compile_clean_diagnostic_is_hard;
pub(crate) use compile_clean::*;
mod test_marker;
mod demand_acquire;
#[cfg(test)]
mod load_route_tests;
use demand_acquire::DemandAcquisition;
pub(crate) mod keyed_module_lookup;
#[path = "namespace_baseline.rs"]
pub mod namespace_baseline;
pub(crate) mod pool_acquire;
mod provider_acquire;
pub(crate) mod source_layout_lookup;
pub use demand_acquire::{
    resolve_entry_graph_demand_acquired, resolve_entry_graph_demand_acquired_scoped,
};
#[path = "required_regen_host.rs"]
mod required_regen_host;
pub mod cgroup_memory;
pub mod user_work_scope;
pub mod build_slice_identity;

#[path = "target_invocation_host.rs"]
pub mod target_invocation_host;

#[path = "generated_artifact_boundary_host.rs"]
pub(crate) mod generated_artifact_boundary_host;
#[path = "partition_crate_boundary_host.rs"]
mod partition_crate_boundary_host;

#[path = "emitted_closure_compile_host.rs"]
mod emitted_closure_compile_host;

pub(crate) mod claim_call_site_demand;
#[cfg(test)]
#[path = "evaluation_budget_consequence_falsifier_host.rs"]
mod evaluation_budget_consequence_falsifier_host;
#[cfg(test)]
pub(crate) mod test_module_hygiene_bridge;

use crate::closure_identity::{subject_digest_for_closure, transform_content_digest};
use crate::std_content_hash::fnv1a64_structural_hex_digest;
use crate::std_interface_summary::{module_key, typed_module_key};
use crate::std_keyed_roster::{keyed_roster_build, KeyedRosterBuild};
use crate::std_keyed_row::KeyedRow;

#[cfg(test)]
mod generated_cli_dispatch_allocator_integration_tests {
    use std::rc::Rc;

    use crate::gunbc_cli_dispatch_surface::{
        CliArmRealization, CliOptionArity, CliOptionRow, CliOptionValue, CliSubcommandRow,
        CliSurfaceEmission,
    };

    #[test]
    fn generated_dispatch_consumes_shifted_executor_name_at_definition_and_use() {
        let collision = "__gunbc_dispatch_executor_0".to_string();
        let shifted = "__gunbc_dispatch_executor_1";
        let rows = Rc::new(
            vec![Rc::new(CliSubcommandRow {
                verb: "fixture".to_string(),
                variant: "Fixture".to_string(),
                doc: Rc::new(Vec::new().into()),
                operands: Rc::new(Vec::new().into()),
                options: Rc::new(
                    vec![Rc::new(CliOptionRow {
                        field: collision.clone(),
                        long: collision,
                        value: Rc::new(CliOptionValue::CliToggleValue),
                        arity: CliOptionArity::CliAtMostOne,
                        doc: Rc::new(Vec::new().into()),
                        emission: CliSurfaceEmission::CarriedByGeneratedDispatch,
                    })]
                    .into(),
                ),
                realization: Rc::new(CliArmRealization::CliRetainedHostKernel),
                emission: CliSurfaceEmission::CarriedByGeneratedDispatch,
            })]
            .into(),
        );

        let emitted = crate::v1_compiler_emit_rust::emit_gunbc_cli_dispatch_generated_for_rows(
            "fixture_crate".to_string(),
            rows,
        )
        .content
        .clone();
        assert_eq!(
            emitted.matches(&format!("{shifted}: &H")).count(),
            1,
            "shifted executor must be the generated dispatch parameter: {emitted}"
        );
        assert_eq!(
            emitted
                .matches(&format!("=> {shifted}.retained_host_kernel"))
                .count(),
            1,
            "shifted executor must be used at the retained-host call site: {emitted}"
        );
    }
}

pub(crate) fn is_cargo_target_output_dir(
    parent: &std::path::Path,
    child: &std::path::Path,
) -> bool {
    child.file_name().and_then(|n| n.to_str()) == Some("target")
        && parent.join("Cargo.toml").is_file()
}

pub(crate) enum DagCollectError {
    Unreadable(String),
    DirectoryNamedDag(PathBuf),
}

impl DagCollectError {
    fn rendered(&self) -> String {
        match self {
            Self::Unreadable(m) => m.clone(),
            Self::DirectoryNamedDag(p) => format!(
                "{}: a directory named like a .dag source; a source path is a file",
                p.display()
            ),
        }
    }
}

impl From<DagCollectError> for String {
    fn from(e: DagCollectError) -> String {
        e.rendered()
    }
}

pub(crate) fn collect_dag_files_typed(
    dir: &std::path::Path,
    files: &mut Vec<derived_row_roster::AcquiredDag>,
) -> Result<(), DagCollectError> {
    let mut entries: Vec<_> = std::fs::read_dir(dir)
        .map_err(|e| DagCollectError::Unreadable(format!("failed to read dir {:?}: {}", dir, e)))?
        .map(|e| {
            e.map_err(|e| {
                DagCollectError::Unreadable(format!("failed to read dir entry in {:?}: {}", dir, e))
            })
        })
        .collect::<Result<Vec<_>, DagCollectError>>()?;
    entries.sort_by_key(|e| e.file_name());
    let mut here = Vec::new();
    for entry in entries {
        let path = entry.path();
        let named_dag = path.extension().map(|e| e == "dag").unwrap_or(false);
        if !named_dag
            && entry.file_type().is_ok_and(|kind| kind.is_symlink())
            && demand_acquire::read_set_recording()
        {
            demand_acquire::read_set_record("dir", &module_index_path_key(&path));
        }
        if path.is_dir() {
            if named_dag {
                return Err(DagCollectError::DirectoryNamedDag(path));
            }
            if is_cargo_target_output_dir(dir, &path) {
                continue;
            }
            collect_dag_files_typed(&path, files)?;
        } else if named_dag {
            here.push(path);
        }
    }
    files.extend(
        derived_row_roster::acquire_dir_files(dir, here).map_err(DagCollectError::Unreadable)?,
    );
    Ok(())
}

pub(crate) fn collect_dag_files_result(
    dir: &std::path::Path,
    files: &mut Vec<derived_row_roster::AcquiredDag>,
) -> Result<(), String> {
    collect_dag_files_typed(dir, files).map_err(String::from)
}

pub(crate) fn extract_module_path(content: &str) -> Option<String> {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("module ") {
            return Some(trimmed["module ".len()..].trim().to_string());
        }
        if !trimmed.is_empty() && !trimmed.starts_with("//") {
            break;
        }
    }
    None
}

pub fn report_moduleless_dag_entry_skips(skipped_paths: &[String]) {
    if skipped_paths.is_empty() {
        return;
    }
    eprintln!(
        "skipped {} module-less .dag file(s) from compile entry set (no `module` declaration):",
        skipped_paths.len()
    );
    for path in skipped_paths {
        eprintln!("  {path}");
    }
}

fn moduleless_dag_entry_paths_under_root(root_prefix: &str) -> Result<Vec<String>, String> {
    let root_abs = process_workspace_root().join(root_prefix);
    let mut paths = Vec::new();
    collect_dag_files_result(&root_abs, &mut paths).map_err(|cause| {
        format!("cannot walk {root_prefix} while taking the module-less population: {cause}")
    })?;
    let mut entry_files: Vec<(String, String)> = Vec::new();
    for source in paths {
        let path = source.path();
        let content = source.read().map_err(|error| {
            format!(
                "cannot read {} while taking the module-less population under {root_prefix}: \
                 {error} (the population exists to report which files were dropped from the \
                 subject, so a file it cannot read is a refusal, not a silent omission)",
                path.display()
            )
        })?;
        entry_files.push((
            workspace_relative_entry_path(&path.to_string_lossy()),
            content,
        ));
    }
    let mut out = moduleless_dag_entry_paths(&entry_files);
    out.sort();
    Ok(out)
}

pub fn moduleless_dag_entry_paths(entry_files: &[(String, String)]) -> Vec<String> {
    entry_files
        .iter()
        .filter(|(_, content)| extract_module_path(content).is_none())
        .map(|(path, _)| path.clone())
        .collect()
}

pub(crate) fn explicit_import_member_names(content: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut in_block = false;
    for line in content.lines() {
        let trimmed = line.trim();
        let mut rest = if in_block {
            trimmed
        } else if trimmed.starts_with("import ") {
            match trimmed.find('{') {
                Some(open) => {
                    in_block = true;
                    &trimmed[open + 1..]
                }
                None => continue,
            }
        } else {
            continue;
        };
        if let Some(close) = rest.find('}') {
            rest = &rest[..close];
            in_block = false;
        }
        for member in rest.split(',') {
            let member = member.trim();
            let bound = member
                .rsplit_once(" as ")
                .map(|(_, alias)| alias.trim())
                .unwrap_or(member);
            if !bound.is_empty() {
                names.insert(bound.to_string());
            }
        }
    }
    names
}

pub(crate) fn extract_import_paths(content: &str) -> Vec<String> {
    let mut imports = Vec::new();
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("import ") {
            let rest = trimmed["import ".len()..].trim();
            let module_path = rest.split('{').next().unwrap_or(rest).trim();
            if !module_path.is_empty() {
                imports.push(module_path.to_string());
            }
        }
    }
    imports
}

pub(crate) fn workspace_root_from(start_cwd: &Path) -> PathBuf {
    workspace_root_resolve(spawn_workspace_root_env().as_deref(), start_cwd)
}

pub(crate) use crate::release_locus_seed_constants_generated::{
    GUNBC_WORKSPACE_ROOT_ENV, RELEASE_LOCUS_TREE_RECEIPT_NAME,
};

fn spawn_workspace_root_env() -> Option<String> {
    std::env::var(GUNBC_WORKSPACE_ROOT_ENV)
        .ok()
        .filter(|v| !v.trim().is_empty())
}

pub(crate) fn workspace_root_resolve(spawn: Option<&str>, start_cwd: &Path) -> PathBuf {
    if let Some(named) = spawn {
        return spawn_workspace_root_admitted(Path::new(named));
    }
    for dir in start_cwd.ancestors() {
        if dir.join(".git").exists() {
            return dir.to_path_buf();
        }
    }
    panic!(
        "workspace_root: {} is not inside a git checkout; run from \
         the workspace (the compile-time CARGO_MANIFEST_DIR fallback was removed: \
         binaries are shared across runner workspaces and the compiling checkout's \
         path is not a runtime fact)",
        start_cwd.display()
    )
}

fn spawn_workspace_root_admitted(named: &Path) -> PathBuf {
    spawn_workspace_root_locus(named).unwrap_or_else(|refusal| panic!("{refusal}"))
}

fn spawn_workspace_root_locus(named: &Path) -> Result<PathBuf, String> {
    if !named.join("dag").is_dir() {
        return Err(format!(
            "workspace_root: {}={} names no release locus: missing member dag/ (the walk is not \
             consulted when the root is received at spawn)",
            GUNBC_WORKSPACE_ROOT_ENV,
            named.display()
        ));
    }
    if !named.join(RELEASE_LOCUS_TREE_RECEIPT_NAME).is_file() {
        return Err(format!(
            "workspace_root: {}={} names no release locus: missing member {} (the tree receipt \
             the locus install writes last; a locus without one was interrupted)",
            GUNBC_WORKSPACE_ROOT_ENV,
            named.display(),
            RELEASE_LOCUS_TREE_RECEIPT_NAME
        ));
    }
    Ok(named.to_path_buf())
}

#[cfg(test)]
mod demanded_typecheck_equivalence;

#[cfg(test)]
mod fleet_roster_entry_resolve_witness;

#[cfg(test)]
fn test_sig_or_none(
    lookup: Rc<crate::v1_compiler_infer_sigs::FuncSigLookup>,
) -> Option<Rc<crate::v1_compiler_infer_sigs::ResolvedFuncSig>> {
    match (*crate::v1_compiler_infer_sigs::func_sig_for_derivation(lookup)).clone() {
        crate::v1_compiler_infer_sigs::DerivedCalleeSig::DerivedFromSig { sig, .. } => Some(sig),
        crate::v1_compiler_infer_sigs::DerivedCalleeSig::NoDerivableSig { .. } => None,
    }
}

#[cfg(test)]
pub(crate) mod bare_reference_scanner_tests {
    use super::{bare_candidates_from_source, explicit_import_member_names, BareCandidates};

    fn module_self_declared_names(src: &str) -> std::collections::BTreeSet<String> {
        let src = if src.starts_with("module ") {
            src.to_string()
        } else {
            format!("module t\n{src}")
        };
        super::entry_resolve::parsed_file_references(
            "fixture/self_declared.dag",
            &src,
            "t",
            &std::collections::HashSet::new(),
        )
        .unwrap_or_else(|cause| panic!("fixture must parse and reconcile: {cause}"))
        .self_declared
    }

    fn parsed(src: &str) -> BareCandidates {
        bare_candidates_from_source(
            "fixture/bare_candidates.dag",
            src,
            "t",
            &std::collections::HashSet::new(),
        )
        .unwrap_or_else(|cause| panic!("fixture must parse and reconcile: {cause}"))
    }

    pub(super) const SERVICE_SPECIMEN: &str = "module ext.svc\n\
        service ext.Stats {\n\
          config {\n\
            endpoint: \"http:
          }\n\
          operation GetStats {\n\
            input {\n\
              container_id: String\n\
            }\n\
            output {\n\
              stats: StatsBody\n\
            }\n\
            readonly\n\
            transport rest {\n\
              method: GET,\n\
              path: \"/stats\"\n\
            }\n\
            response {\n\
              200 => StatsBody\n\
              404 => String\n\
            }\n\
          }\n\
        }\n";

    #[test]
    fn a_service_response_block_is_not_a_reference_to_response() {
        let c = parsed(SERVICE_SPECIMEN);
        assert!(!c.names.contains("response"), "{:?}", c.names);
        assert!(!c.call_position.contains("response"));
        assert!(!c.dotted_heads.contains("response"));
        let calling = parsed(&format!(
            "{SERVICE_SPECIMEN}fn use_it() -> String {{ response(result: \"x\") }}\n"
        ));
        assert!(
            calling.call_position.contains("response"),
            "{:?}",
            calling.call_position
        );
    }

    #[test]
    fn a_named_argument_label_is_not_a_reference() {
        let c = parsed("module t\nfn f() -> Int { g(label_arg: 1) }\n");
        assert!(!c.names.contains("label_arg"), "{:?}", c.names);
        assert!(
            c.call_position.contains("g"),
            "positive control: the callee is collected"
        );
    }

    #[test]
    fn a_field_after_a_dot_is_not_a_reference() {
        let c = parsed("module t\nfn f(row: Row) -> Int { row.field_name + other_row.width }\n");
        for field in ["field_name", "width"] {
            assert!(!c.names.contains(field), "{field}: {:?}", c.names);
            assert!(!c.dotted_heads.contains(field));
        }
        assert!(!c.names.contains("row"), "a parameter receiver is bound");
        assert!(!c.dotted_heads.contains("row"));
        assert!(
            c.dotted_heads.contains("other_row"),
            "a free receiver is a dotted head"
        );
        assert!(!c.names.contains("other_row"), "and only a dotted head");
        assert!(
            c.names.contains("Row"),
            "positive control: the parameter type is a reference"
        );
        let typed = parsed(
            "module t\nfn f(xs: List<Item>) -> Out { 1 }\ndata d: DataTy = 1\ntype R { fld: FieldTy }\n",
        );
        for ty in ["Item", "Out", "DataTy", "FieldTy"] {
            assert!(
                typed.names.contains(ty),
                "{ty} at an authored type position: {:?}",
                typed.names
            );
        }
        assert!(
            !typed.names.contains("fld"),
            "a record field label is not a reference"
        );
        let op = parsed(
            "module t\nservice ext.B {\n  operation Launch {\n    input { headless: String = \"false\" }\n    output { context: BrowserContext from \"stdout\" }\n    transport shell { argv: [\"run\", \"{headless}\"] }\n  }\n}\ntype S = Unknown { raw: String } | Known\n",
        );
        for label in ["context", "headless", "raw"] {
            assert!(
                !op.names.contains(label),
                "{label} is a field label: {:?}",
                op.names
            );
        }
        assert!(
            op.names.contains("BrowserContext"),
            "an output field's TYPE is a reference: {:?}",
            op.names
        );
    }

    #[test]
    fn a_record_literal_key_is_not_a_reference() {
        let c = parsed("module t\nfn f() -> Point { Point { xcoord: 1, ycoord: seed } }\n");
        assert!(!c.names.contains("xcoord"), "{:?}", c.names);
        assert!(!c.names.contains("ycoord"));
        assert!(
            c.names.contains("Point"),
            "positive control: the record type is a reference"
        );
        assert!(
            c.names.contains("seed"),
            "positive control: a field VALUE is a reference"
        );
    }

    #[test]
    fn a_local_binder_and_its_reads_are_not_references() {
        let c = parsed("module t\nfn f() -> Int {\n  let local_total = seed()\n  local_total\n}\n");
        assert!(!c.names.contains("local_total"), "{:?}", c.names);
        assert!(
            c.call_position.contains("seed"),
            "positive control: the bound value's call"
        );
    }

    #[test]
    fn a_caret_symbol_literal_is_not_an_identifier_reference() {
        let c = parsed(
            "module t\nfn f() -> Int { match tokenize(text: \"x\", file: ^probe) { _ => 1 } }\n",
        );
        assert!(!c.names.contains("probe"), "{:?}", c.names);
        assert!(c.call_position.contains("tokenize"));
    }

    #[test]
    fn a_comparison_operand_is_a_reference() {
        let c = parsed(
            "module t\nfn f(xs: List<Int>) -> Bool { total == 1 && any(xs, f: e => e > 0) }\n",
        );
        assert!(c.names.contains("total"), "{:?}", c.names);
        assert!(
            c.call_position.contains("any"),
            "a callee is a call position: {:?}",
            c.call_position
        );
        let piped = parsed(
            "module t\nfn f(xs: List<Int>) -> Int { xs |> filter(e => e > 0) |> length() }\nfn g(xs: List<Int>) -> Int { xs.length() }\n",
        );
        for method in ["filter", "length"] {
            assert!(
                !piped.names.contains(method) && !piped.call_position.contains(method),
                "a method name resolves through its receiver's type, never as a bare reference: \
                 {method} in {:?} / {:?}",
                piped.names,
                piped.call_position
            );
        }
        assert!(!c.names.contains("e"), "the lambda parameter is bound");
        assert!(
            !c.names.contains("f"),
            "the named-argument label is not a reference"
        );
    }

    #[test]
    fn lambda_parameters_and_pattern_leaves_bind_but_constructors_do_not() {
        let src = "module std.probe\n\
                   fn f(xs: List<Row>) -> Bool {\n\
                     xs |> any(t => t.name == name)\n\
                   }\n\
                   fn g(o: Optional<Int>) -> Int {\n\
                     match o {\n\
                       Absent => 0\n\
                       Present { value: v } => v\n\
                     }\n\
                   }\n\
                   fn h(xs: List<Int>) -> Int {\n\
                     fold(xs, init: 0, f: (acc, step) => merge(left: acc, right: step))\n\
                   }\n";
        let c = parsed(src);
        for bound in ["t", "v", "acc", "step", "xs", "o"] {
            assert!(!c.names.contains(bound), "{bound} is bound: {:?}", c.names);
            assert!(!c.dotted_heads.contains(bound), "{bound} is bound");
        }
        for reference in ["Absent", "Present", "name", "merge"] {
            assert!(
                c.names.contains(reference),
                "{reference} is a reference: {:?}",
                c.names
            );
        }
    }

    #[test]
    fn annotation_prose_is_not_a_reference_but_code_is() {
        let annotated =
            parsed("module m\n// the identity edge is a tag\nfn f() -> Bool { true }\n");
        assert!(!annotated.names.contains("edge"));
        assert!(!annotated.names.contains("identity"));
        let code = parsed("module m\nfn f() -> Bool { edge }\n");
        assert!(code.names.contains("edge"));
    }

    #[test]
    fn explicit_import_members_are_read_including_the_alias_binder() {
        let names = explicit_import_member_names(
            "module t\nimport std.types { Bool, True as Yes }\nimport v2.std.logic\n",
        );
        assert!(names.contains("Bool"), "a plain member is named");
        assert!(
            names.contains("Yes"),
            "`True as Yes` binds Yes locally — Yes is what a bare reference names"
        );
        assert!(
            !names.contains("True"),
            "the aliased-away original is not the local binder"
        );
        assert!(
            !names.contains("v2.std.logic"),
            "a memberless import names no members, and the module path is not a member"
        );
    }

    #[test]
    fn a_multi_line_import_block_names_its_members() {
        let names = explicit_import_member_names(concat!(
            "module std.computation\n",
            "import std.termination {\n",
            "  DescentEvidence, DescentUnknown, RankingDimension,\n",
            "  descent_evidence_meet\n",
            "}\n",
            "import std.algebra { FreeMonoid }\n",
            "fn f() -> Int { 1 }\n",
        ));
        for expected in [
            "DescentEvidence",
            "DescentUnknown",
            "RankingDimension",
            "descent_evidence_meet",
            "FreeMonoid",
        ] {
            assert!(
                names.contains(expected),
                "{expected} is imported explicitly"
            );
        }
        assert!(
            !names.contains("f"),
            "the block ends at `}}` — a later declaration is not swept in as a member"
        );
        assert!(
            !names.contains("module std.computation"),
            "nor is anything before the first import"
        );
    }

    #[test]
    fn self_declared_names_collect_every_coproduct_form() {
        let src = "module std.probe\n\
                   type VisibilityScope = Repo | Org | Network | World\n\
                   type FrameExtent\n\
                     = ExtentInFrame { length: FrameLength }\n\
                     | ExtentFrameUnregistered { identity: Id }\n\
                   type CostBasis\n\
                     = Predicted\n\
                     | Measured\n\
                   type CostAccount<S> {\n\
                     time: Measure<Time, S>\n\
                   }\n\
                   type Result<ok, err> = Ok { value: ok } | Err { value: err }\n\
                   data volume_row: Int = 3\n\
                   fn trim_one(s: String) -> String { s }\n\
                   fn id<t>(x: t) -> t { x }\n";
        let names = module_self_declared_names(src);
        for expected in [
            "VisibilityScope",
            "Repo",
            "Org",
            "Network",
            "World",
            "FrameExtent",
            "ExtentInFrame",
            "ExtentFrameUnregistered",
            "CostBasis",
            "Predicted",
            "Measured",
            "CostAccount",
            "S",
            "Result",
            "ok",
            "err",
            "Ok",
            "Err",
            "volume_row",
            "trim_one",
            "id",
            "t",
        ] {
            assert!(
                names.contains(expected),
                "missing self-declared name {expected}"
            );
        }
        assert!(
            !names.contains("x") && !names.contains("s"),
            "a function's VALUE parameter is a local binder, not a module-wide declaration"
        );
    }

    #[test]
    fn blank_lines_do_not_end_a_coproduct_block() {
        let src = "module std.measure\n\
                   type Dimension\n\
                     = Length\n\
                     | Mass\n\
                   \n\
                     | Area\n\
                     | Volume\n\
                   \n\
                   type Scale =\n\
                     | Nano\n";
        let names = module_self_declared_names(src);
        for expected in [
            "Dimension",
            "Length",
            "Mass",
            "Area",
            "Volume",
            "Scale",
            "Nano",
        ] {
            assert!(
                names.contains(expected),
                "missing {expected} across a blank line"
            );
        }
    }

    #[test]
    fn an_alias_target_is_a_reference_out_not_a_declared_variant() {
        let names = module_self_declared_names(
            "type List<element> = FreeMonoid<element>\ntype Bit = Bool\n",
        );
        assert!(names.contains("List"), "the alias itself is declared here");
        assert!(
            names.contains("element"),
            "its type parameter is bound here"
        );
        assert!(
            !names.contains("FreeMonoid"),
            "an alias TARGET is a reference out — collecting it suppresses a real closure edge"
        );
        assert!(
            !names.contains("Bool"),
            "same for a non-generic alias target"
        );
    }

    #[test]
    fn a_single_variant_coproduct_with_a_payload_is_still_a_declaration() {
        let names =
            module_self_declared_names("type FrameExtent = ExtentInFrame { length: Int }\n");
        assert!(
            names.contains("ExtentInFrame"),
            "a record payload marks a variant, not an alias — the brace is the discriminator"
        );
    }

    #[test]
    fn record_field_labels_are_not_self_declared() {
        let src = "module std.probe\n\
                   type CostAccount {\n\
                     observation: Observation\n\
                   }\n";
        let names = module_self_declared_names(src);
        assert!(names.contains("CostAccount"));
        assert!(
            !names.contains("observation"),
            "field label collected as a declaration"
        );
    }
}

#[cfg(test)]
mod wire_body_encoding_tests {
    use crate::v1_compiler_infer_items::ResolvedGraph;
    use crate::v1_interpreter;
    use crate::v1_interpreter::{ExecutionMode, InterpContext};
    use im::HashMap;
    use std::rc::Rc;

    fn empty_ctx() -> InterpContext {
        let graph = ResolvedGraph {
            modules: Rc::new(im::Vector::new()),
            item_registry: Rc::new(HashMap::new()),
            item_leaf_owner_modules: Rc::new(HashMap::new()),
            diagnostics: Rc::new(im::Vector::new()),
        };
        InterpContext::new(&graph, Rc::new(HashMap::new()), ExecutionMode::Hermetic)
    }

    #[test]
    fn wire_body_omits_absent_optional_record_fields() {
        let ctx = empty_ctx();
        let absent = v1_interpreter::Value::Record {
            type_name: ctx.sym("RuleParameters"),
            fields: Rc::new(vec![
                (ctx.sym("strict"), v1_interpreter::Value::Bool(false)),
                (ctx.sym("grouping_strategy"), v1_interpreter::Value::Null),
            ]),
        };
        let json = super::value_to_wire_json(&absent, &ctx).expect("serialize absent");
        let obj = json.as_object().expect("object body");
        assert!(
            !obj.contains_key("grouping_strategy"),
            "an absent optional must not reach the wire at all, as a null or otherwise: {json}"
        );
        assert_eq!(obj.get("strict"), Some(&serde_json::Value::Bool(false)));
        assert_eq!(obj.len(), 1, "only the present field is sent: {json}");

        let present = v1_interpreter::Value::Record {
            type_name: ctx.sym("RuleParameters"),
            fields: Rc::new(vec![
                (ctx.sym("strict"), v1_interpreter::Value::Bool(false)),
                (
                    ctx.sym("grouping_strategy"),
                    v1_interpreter::str_value("ALLGREEN".to_string()),
                ),
            ]),
        };
        let json = super::value_to_wire_json(&present, &ctx).expect("serialize present");
        assert_eq!(
            json.get("grouping_strategy"),
            Some(&serde_json::Value::String("ALLGREEN".to_string())),
            "the control must send the field it carries: {json}"
        );
    }

    #[test]
    fn wire_body_encodes_optional_as_its_payload_or_omits_it() {
        let ctx = empty_ctx();
        let s = |t: &str| v1_interpreter::str_value(t.to_string());
        let variant = |v: &str, fields: Vec<(v1_interpreter::Symbol, v1_interpreter::Value)>| {
            v1_interpreter::Value::Variant {
                type_name: ctx.sym("Optional"),
                variant_name: ctx.sym(v),
                fields: Rc::new(fields),
            }
        };
        let binding = |role: &str, member: &str, condition: v1_interpreter::Value| {
            v1_interpreter::Value::Record {
                type_name: ctx.sym("GcpBinding"),
                fields: Rc::new(vec![
                    (ctx.sym("role"), s(role)),
                    (
                        ctx.sym("members"),
                        v1_interpreter::list_value(vec![s(member)]),
                    ),
                    (ctx.sym("condition"), condition),
                ]),
            }
        };
        let expr = v1_interpreter::Value::Record {
            type_name: ctx.sym("IamCondition"),
            fields: Rc::new(vec![
                (ctx.sym("title"), s("expires")),
                (
                    ctx.sym("expression"),
                    s("request.time < timestamp(\"2027-01-01T00:00:00Z\")"),
                ),
                (ctx.sym("description"), variant("Absent", vec![])),
            ]),
        };
        let policy = v1_interpreter::Value::Record {
            type_name: ctx.sym("GcpPolicy"),
            fields: Rc::new(vec![
                (
                    ctx.sym("bindings"),
                    v1_interpreter::list_value(vec![
                        binding(
                            "roles/secretmanager.secretAccessor",
                            "principalSet://iam.googleapis.com/x",
                            variant("Absent", vec![]),
                        ),
                        binding(
                            "roles/secretmanager.viewer",
                            "user:a@example.com",
                            variant("Present", vec![(ctx.sym("value"), expr)]),
                        ),
                    ]),
                ),
                (ctx.sym("etag"), s("BwYAAAAAAAA=")),
                (ctx.sym("version"), v1_interpreter::Value::Int(3)),
            ]),
        };
        let json = super::value_to_wire_json(&policy, &ctx).expect("serialize policy");
        assert_eq!(
            json,
            serde_json::json!({
                "bindings": [
                    {
                        "role": "roles/secretmanager.secretAccessor",
                        "members": ["principalSet://iam.googleapis.com/x"]
                    },
                    {
                        "role": "roles/secretmanager.viewer",
                        "members": ["user:a@example.com"],
                        "condition": {
                            "title": "expires",
                            "expression": "request.time < timestamp(\"2027-01-01T00:00:00Z\")"
                        }
                    }
                ],
                "etag": "BwYAAAAAAAA=",
                "version": 3
            })
        );
    }
}

pub fn workspace_root() -> PathBuf {
    CHECKOUT_ROOT
        .get_or_init(|| {
            let cwd = std::env::current_dir()
                .expect("workspace_root: process working directory unavailable");
            workspace_root_from(&cwd)
        })
        .clone()
}

static CHECKOUT_ROOT: std::sync::OnceLock<PathBuf> = std::sync::OnceLock::new();

pub(crate) fn bind_checkout_root(root: PathBuf) {
    let _ = CHECKOUT_ROOT.set(root);
}

#[cfg(test)]
mod process_cwd_mutation_reachability_gate {
    use std::collections::{BTreeMap, BTreeSet};

    const MUTATOR_CALL: &str = concat!("set_", "current_dir");
    const LIB_SRC_REL: &str = "src/v1/stage0/src";

    #[derive(Debug, Clone)]
    struct FnDecl {
        name: String,
        id: String,
        start: usize,
        end: usize,
        is_test: bool,
        is_ignored: bool,
    }

    fn code_projection(text: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut in_block_comment = false;
        let mut in_raw: Option<usize> = None;
        let mut in_string = false;
        for line in text.split('\n') {
            let chars: Vec<char> = line.chars().collect();
            let mut kept = String::with_capacity(line.len());
            let mut i = 0usize;
            let mut in_char = false;
            while i < chars.len() {
                let c = chars[i];
                if let Some(hashes) = in_raw {
                    let closes = i + 1 + hashes <= chars.len()
                        && chars[i + 1..i + 1 + hashes].iter().all(|h| *h == '#');
                    if c == '"' && closes {
                        i += 1 + hashes;
                        in_raw = None;
                        kept.push('"');
                        continue;
                    }
                    i += 1;
                    continue;
                }
                if in_block_comment {
                    if c == '*' && chars.get(i + 1) == Some(&'/') {
                        i += 2;
                        in_block_comment = false;
                        continue;
                    }
                    i += 1;
                    continue;
                }
                if in_string {
                    if c == '\\' {
                        i += 2;
                        continue;
                    }
                    if c == '"' {
                        in_string = false;
                        kept.push('"');
                    }
                    i += 1;
                    continue;
                }
                if in_char {
                    if c == '\\' {
                        i += 2;
                        continue;
                    }
                    if c == '\'' {
                        in_char = false;
                    }
                    i += 1;
                    continue;
                }
                if c == 'r'
                    && i.checked_sub(1).is_none_or(|prev| {
                        !(chars[prev].is_ascii_alphanumeric() || chars[prev] == '_')
                    })
                {
                    let hashes = chars[i + 1..].iter().take_while(|h| **h == '#').count();
                    if chars.get(i + 1 + hashes) == Some(&'"') {
                        in_raw = Some(hashes);
                        i += 2 + hashes;
                        kept.push('"');
                        continue;
                    }
                }
                match c {
                    '/' if chars.get(i + 1) == Some(&'/') => break,
                    '/' if chars.get(i + 1) == Some(&'*') => {
                        in_block_comment = true;
                        i += 2;
                        continue;
                    }
                    '"' => {
                        in_string = true;
                        kept.push('"');
                    }
                    '\'' => {
                        let opens_char =
                            chars.get(i + 1) == Some(&'\\') || chars.get(i + 2) == Some(&'\'');
                        if opens_char {
                            in_char = true;
                        } else {
                            kept.push(c);
                        }
                    }
                    _ => kept.push(c),
                }
                i += 1;
            }
            out.push(kept);
        }
        out
    }

    fn depth_at_line_start(code: &[String]) -> Vec<i64> {
        let mut depths = Vec::with_capacity(code.len());
        let mut depth: i64 = 0;
        for line in code {
            depths.push(depth);
            for c in line.chars() {
                match c {
                    '{' => depth += 1,
                    '}' => depth -= 1,
                    _ => {}
                }
            }
        }
        depths
    }

    fn declarations(raw: &[&str], code: &[String], depths: &[i64]) -> Vec<FnDecl> {
        let mut decls: Vec<FnDecl> = Vec::new();
        for (i, line) in code.iter().enumerate() {
            let mut rest = line.trim_start();
            for prefix in [
                "pub(crate) ",
                "pub(super) ",
                "pub ",
                "async ",
                "const ",
                "unsafe ",
                "extern ",
            ] {
                if let Some(stripped) = rest.strip_prefix(prefix) {
                    rest = stripped;
                }
            }
            let Some(after) = rest.strip_prefix("fn ") else {
                continue;
            };
            let name: String = after
                .chars()
                .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                .collect();
            if name.is_empty() {
                continue;
            }
            let name = if name == "drop" {
                (0..i)
                    .rev()
                    .take(4)
                    .find_map(|j| {
                        code[j]
                            .trim_start()
                            .strip_prefix("impl Drop for ")
                            .map(|t| {
                                t.chars()
                                    .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
                                    .collect::<String>()
                            })
                    })
                    .filter(|t| !t.is_empty())
                    .unwrap_or(name)
            } else {
                name
            };
            let Some(open) = (i..code.len().min(i + 12)).find(|j| code[*j].contains('{')) else {
                continue;
            };
            let base = depths[open];
            let end = (open + 1..code.len())
                .find(|j| depths[*j] <= base)
                .unwrap_or(code.len());
            let mut is_test = false;
            let mut is_ignored = false;
            let mut k = i;
            while k > 0 {
                let above = raw[k - 1].trim();
                if above.starts_with("#[") {
                    if above.starts_with("#[test]") {
                        is_test = true;
                    }
                    if above.starts_with("#[ignore") {
                        is_ignored = true;
                    }
                } else if !(above.is_empty() || above.starts_with("//")) {
                    break;
                }
                k -= 1;
            }
            decls.push(FnDecl {
                id: name.clone(),
                name,
                start: i,
                end,
                is_test,
                is_ignored,
            });
        }
        decls
    }

    fn owner_per_line(len: usize, decls: &[FnDecl]) -> Vec<Option<usize>> {
        let mut owner: Vec<Option<usize>> = vec![None; len];
        let mut width: Vec<usize> = vec![usize::MAX; len];
        for (d_index, d) in decls.iter().enumerate() {
            let w = d.end.saturating_sub(d.start);
            for line in d.start..d.end.min(len) {
                if w <= width[line] {
                    width[line] = w;
                    owner[line] = Some(d_index);
                }
            }
        }
        owner
    }

    fn called_names(line: &str) -> Vec<&str> {
        let bytes = line.as_bytes();
        let mut out: Vec<&str> = Vec::new();
        let mut i = 0usize;
        while i < bytes.len() {
            let c = bytes[i] as char;
            if c.is_ascii_alphabetic() || c == '_' {
                let start = i;
                while i < bytes.len() {
                    let b = bytes[i] as char;
                    if b.is_ascii_alphanumeric() || b == '_' {
                        i += 1;
                    } else {
                        break;
                    }
                }
                if line[i..].trim_start().starts_with('(') {
                    out.push(&line[start..i]);
                }
            } else {
                i += 1;
            }
        }
        out
    }

    fn close_over_callers(
        mut reaching: BTreeSet<String>,
        callers_of: &BTreeMap<String, BTreeSet<String>>,
    ) -> BTreeSet<String> {
        loop {
            let mut grew = false;
            for callee in reaching.clone() {
                if let Some(callers) = callers_of.get(&callee) {
                    for c in callers {
                        grew |= reaching.insert(c.clone());
                    }
                }
            }
            if !grew {
                return reaching;
            }
        }
    }

    fn edges_in_file(
        code: &[String],
        decls: &[FnDecl],
        local: &BTreeMap<String, String>,
        unique_crate_wide: &BTreeSet<String>,
        seeds: &mut BTreeSet<String>,
        callers_of: &mut BTreeMap<String, BTreeSet<String>>,
        callers_of_ambiguous: &mut BTreeMap<String, BTreeSet<String>>,
    ) {
        let owner = owner_per_line(code.len(), decls);
        for (i, line) in code.iter().enumerate() {
            let Some(d) = owner[i] else { continue };
            let caller = decls[d].id.as_str();
            for callee in called_names(line) {
                if callee == MUTATOR_CALL {
                    seeds.insert(caller.to_string());
                } else if callee == decls[d].name {
                    continue;
                } else if let Some(callee_id) = local.get(callee) {
                    callers_of
                        .entry(callee_id.clone())
                        .or_default()
                        .insert(caller.to_string());
                } else if unique_crate_wide.contains(callee) {
                    callers_of
                        .entry(callee.to_string())
                        .or_default()
                        .insert(caller.to_string());
                } else {
                    callers_of_ambiguous
                        .entry(callee.to_string())
                        .or_default()
                        .insert(caller.to_string());
                }
            }
        }
    }

    fn mutator_reaching(code: &[String], decls: &[FnDecl]) -> BTreeSet<String> {
        let names: BTreeSet<String> = decls.iter().map(|d| d.name.clone()).collect();
        let local: BTreeMap<String, String> = decls
            .iter()
            .map(|d| (d.name.clone(), d.id.clone()))
            .collect();
        let mut seeds = BTreeSet::new();
        let mut callers_of = BTreeMap::new();
        let mut ambiguous_edges = BTreeMap::new();
        edges_in_file(
            code,
            decls,
            &local,
            &names,
            &mut seeds,
            &mut callers_of,
            &mut ambiguous_edges,
        );
        close_over_callers(seeds, &callers_of)
    }

    fn lib_source_files(root: &std::path::Path) -> Vec<std::path::PathBuf> {
        let mut out: Vec<std::path::PathBuf> = Vec::new();
        let mut stack = vec![root.to_path_buf()];
        while let Some(dir) = stack.pop() {
            let entries = std::fs::read_dir(&dir).unwrap_or_else(|e| {
                panic!("read {} for the cwd-mutation gate: {e}", dir.display())
            });
            for entry in entries {
                let path = entry
                    .unwrap_or_else(|e| panic!("entry under {}: {e}", dir.display()))
                    .path();
                if path.is_dir() {
                    stack.push(path);
                } else if path.extension().and_then(|e| e.to_str()) == Some("rs") {
                    out.push(path);
                }
            }
        }
        out.sort();
        out
    }

    fn closure_over_lib_sources() -> (Vec<FnDecl>, BTreeSet<String>, BTreeSet<String>) {
        let root = super::workspace_root().join(LIB_SRC_REL);
        let files = lib_source_files(&root);
        assert!(
            files.len() > 100,
            "the library source scan found only {} file(s) under {} — the wall would be scoped to \
             a population it did not read",
            files.len(),
            root.display()
        );
        let mut projected: Vec<(Vec<String>, Vec<FnDecl>)> = Vec::new();
        for file in &files {
            let text = std::fs::read_to_string(file).unwrap_or_else(|e| {
                panic!("read {} for the cwd-mutation gate: {e}", file.display())
            });
            let raw: Vec<&str> = text.split('\n').collect();
            let code = code_projection(&text);
            let depths = depth_at_line_start(&code);
            let file_decls = declarations(&raw, &code, &depths);
            projected.push((code, file_decls));
        }
        let mut declared_in: BTreeMap<String, usize> = BTreeMap::new();
        for (f, (_, file_decls)) in projected.iter().enumerate() {
            for name in file_decls
                .iter()
                .map(|d| d.name.clone())
                .collect::<BTreeSet<_>>()
            {
                declared_in
                    .entry(name)
                    .and_modify(|seen| {
                        if *seen != f {
                            *seen = usize::MAX;
                        }
                    })
                    .or_insert(f);
            }
        }
        let unique_crate_wide: BTreeSet<String> = declared_in
            .iter()
            .filter(|(_, f)| **f != usize::MAX)
            .map(|(n, _)| n.clone())
            .collect();
        let mut seeds: BTreeSet<String> = BTreeSet::new();
        let mut callers_of: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        let mut callers_of_ambiguous: BTreeMap<String, BTreeSet<String>> = BTreeMap::new();
        for (f, (_, file_decls)) in projected.iter_mut().enumerate() {
            for d in file_decls.iter_mut() {
                if !unique_crate_wide.contains(&d.name) {
                    d.id = format!("{}@{f}", d.name);
                }
            }
        }
        let decls: Vec<FnDecl> = projected
            .iter()
            .flat_map(|(_, ds)| ds.iter().cloned())
            .collect();
        for (code, file_decls) in &projected {
            let local: BTreeMap<String, String> = file_decls
                .iter()
                .map(|d| (d.name.clone(), d.id.clone()))
                .collect();
            edges_in_file(
                code,
                file_decls,
                &local,
                &unique_crate_wide,
                &mut seeds,
                &mut callers_of,
                &mut callers_of_ambiguous,
            );
        }
        let reaching = close_over_callers(seeds, &callers_of);
        let undecided: BTreeSet<String> = decls
            .iter()
            .filter(|d| d.id != d.name && reaching.contains(&d.id))
            .map(|d| d.name.clone())
            .collect();
        (decls, reaching, undecided)
    }

    #[test]
    fn a_multi_line_string_does_not_shift_brace_depth() {
        let wrapped = concat!(
            "fn outer() {\n",
            "    let s = format!(\"head {} \\\n",
            "         tail }} {}\", a, b);\n",
            "}\n",
            "fn later() {\n",
            "}\n"
        );
        let code = code_projection(wrapped);
        let depths = depth_at_line_start(&code);
        assert_eq!(
            depths.last().copied().unwrap_or(-1),
            0,
            "a brace on a string's continuation line must not leak into the depth array: {depths:?}"
        );
        let decls = declarations(&wrapped.split('\n').collect::<Vec<_>>(), &code, &depths);
        let outer = decls
            .iter()
            .find(|d| d.name == "outer")
            .expect("outer declared");
        assert_eq!(
            outer.end, 4,
            "outer's body must close at its own brace: {depths:?}"
        );
    }

    #[test]
    fn a_raw_string_neither_shifts_brace_depth_nor_seeds_a_call_edge() {
        let unbalanced = concat!(
            "fn outer() {\n",
            "    let fixture = r#\"module probe\nfn broken() {\n\"#;\n",
            "}\n",
            "fn later() {\n",
            "}\n"
        );
        let code = code_projection(unbalanced);
        let depths = depth_at_line_start(&code);
        assert_eq!(
            depths.last().copied().unwrap_or(-1),
            0,
            "an unbalanced brace inside a raw string must not leak into the depth array: {depths:?}"
        );
        let decls = declarations(&unbalanced.split('\n').collect::<Vec<_>>(), &code, &depths);
        let later = decls
            .iter()
            .find(|d| d.name == "later")
            .expect("the declaration after the raw string must still be found");
        assert!(
            later.start < later.end,
            "the declaration after the raw string got an empty extent, so it owns no lines"
        );

        let with_callee = concat!(
            "fn quiet() {\n",
            "    let src = r##\"call std::env::set_",
            "current_dir(p) inside a fixture\"##;\n",
            "}\n"
        );
        let code = code_projection(with_callee);
        let depths = depth_at_line_start(&code);
        let decls = declarations(&with_callee.split('\n').collect::<Vec<_>>(), &code, &depths);
        assert!(
            mutator_reaching(&code, &decls).is_empty(),
            "a mutator name quoted inside a raw string is data, not a call"
        );

        let quote_at_eol = concat!(
            "fn holder() {\n",
            "    let fixture = r##\"a fixture line ending in a quote \"\n",
            "still inside the raw string {\n",
            "\"##;\n",
            "}\n",
            "fn after() {\n",
            "}\n"
        );
        let code = code_projection(quote_at_eol);
        let depths = depth_at_line_start(&code);
        assert_eq!(
            depths.last().copied().unwrap_or(-1),
            0,
            "a quote at end-of-line must not close a `##`-delimited raw string: {depths:?}"
        );

        let guard = concat!(
            "fn guarded() {\n",
            "    struct RestoreDirectory(u8);\n",
            "    impl Drop for RestoreDirectory {\n",
            "        fn drop(&mut self) {\n",
            "            std::env::set_",
            "current_dir(p);\n",
            "        }\n",
            "    }\n",
            "    let _r = RestoreDirectory(0);\n",
            "}\n",
            "fn unrelated(x: u8) {\n",
            "    drop(x);\n",
            "}\n"
        );
        let code = code_projection(guard);
        let depths = depth_at_line_start(&code);
        let decls = declarations(&guard.split('\n').collect::<Vec<_>>(), &code, &depths);
        let reached = mutator_reaching(&code, &decls);
        assert!(
            reached.contains("guarded") && !reached.contains("unrelated"),
            "a cwd-restoring destructor is reached through its type's construction, not through \
             `mem::drop`: {reached:?}"
        );

        let real = concat!(
            "fn loud() {\n",
            "    std::env::set_",
            "current_dir(p);\n",
            "}\n"
        );
        let code = code_projection(real);
        let depths = depth_at_line_start(&code);
        let decls = declarations(&real.split('\n').collect::<Vec<_>>(), &code, &depths);
        assert!(
            mutator_reaching(&code, &decls).contains("loud"),
            "the seed must still fire on a real call"
        );
    }
}

pub(crate) const CLI_RUN_RUNTIME_WORKSPACE_ROOT_SCAFFOLD_MARKER: &str =
    "cli_run_runtime_workspace_root_plumbing";

fn process_workspace_root() -> PathBuf {
    PROCESS_WORKSPACE_ROOT
        .get_or_init(resolve_process_workspace_root)
        .0
        .clone()
}

static PROCESS_WORKSPACE_ROOT: OnceLock<(PathBuf, WorkspaceRootBasis)> = OnceLock::new();

pub(crate) enum DeclaredBase {
    Named(PathBuf),
    NotNamed,
    RootAbsent { root: String },
}

pub(crate) fn declared_workspace_root_from(cwd: &Path, source_roots: &[String]) -> DeclaredBase {
    if source_roots.is_empty() {
        return DeclaredBase::NotNamed;
    }
    for root in source_roots {
        let spelled = Path::new(root);
        if spelled.is_absolute() {
            return DeclaredBase::NotNamed;
        }
        if spelled
            .components()
            .any(|c| !matches!(c, std::path::Component::Normal(_)))
        {
            return DeclaredBase::NotNamed;
        }
    }
    for root in source_roots {
        if !cwd.join(Path::new(root)).is_dir() {
            return DeclaredBase::RootAbsent { root: root.clone() };
        }
    }
    DeclaredBase::Named(cwd.to_path_buf())
}

pub(crate) fn absolute_argument_outside_workspace(
    base: &Path,
    flag: &str,
    given: &str,
) -> Option<String> {
    let spelled = Path::new(given);
    if !spelled.is_absolute() || spelled.starts_with(base) {
        return None;
    }
    Some(format!(
        "{flag} {given} is outside the workspace root {}.\n  \
         cause: every module the run reads is keyed by its path relative to the workspace root, \
         and an absolute path outside it has no such key.\n  \
         remedy: name a path under {}, or run from the checkout that contains {given}.",
        base.display(),
        base.display()
    ))
}

fn source_roots_admitted_under(base: &Path, source_roots: &[String]) -> Result<(), String> {
    for root in source_roots {
        let spelled = Path::new(root);
        if spelled.is_absolute() {
            if let Some(refusal) = absolute_argument_outside_workspace(base, "--source-root", root)
            {
                return Err(refusal);
            }
            continue;
        }
        if !base.join(spelled).is_dir() {
            return Err(format!(
                "source root {root} does not resolve under the workspace root {}.\n  \
                 cause: a declared root is the subject of the run, so a root that is not there is \
                 a refusal rather than a smaller corpus.\n  \
                 remedy: correct the spelling, or run from the directory the roots are named \
                 relative to.",
                base.display()
            ));
        }
    }
    Ok(())
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkspaceRootBasis {
    Declared,
    Discovered,
    Spawned,
    /// A bootstrap operation whose sources are the running binary's bound it to the slice exported
    /// for its resolve (`bind_process_workspace_root_to_binary_slice`); no other rule is consulted.
    BinarySourceSlice,
}

impl WorkspaceRootBasis {
    pub fn wire(&self) -> &'static str {
        match self {
            WorkspaceRootBasis::Declared => "declared",
            WorkspaceRootBasis::Discovered => "discovered",
            WorkspaceRootBasis::Spawned => "spawned",
            WorkspaceRootBasis::BinarySourceSlice => "binary-slice",
        }
    }
}

pub fn bind_process_workspace_root(
    source_roots: &[String],
) -> Result<(PathBuf, WorkspaceRootBasis), String> {
    user_work_scope::reexec_into_user_work_slice_if_owed();
    if let Some((root, basis)) = PROCESS_WORKSPACE_ROOT.get() {
        return Ok((root.clone(), *basis));
    }
    let cwd = std::env::current_dir().map_err(|e| {
        format!("no workspace root: the process working directory is unavailable ({e})")
    })?;
    let spawned = match spawn_workspace_root_env() {
        Some(named) => Some(spawn_workspace_root_locus(Path::new(&named))?),
        None => None,
    };
    let (root, basis) = match spawned {
        Some(locus) => (locus, WorkspaceRootBasis::Spawned),
        None => match try_resolve_process_workspace_root() {
            Some(discovered) => (discovered, WorkspaceRootBasis::Discovered),
            None => match declared_workspace_root_from(&cwd, source_roots) {
                DeclaredBase::Named(declared) => (declared, WorkspaceRootBasis::Declared),
                DeclaredBase::RootAbsent { root } => {
                    return Err(format!(
                        "no workspace root: there is no checkout to discover one from, and the \
                     declared source root {root} does not resolve under the current directory \
                     {}.\n  cause: with no checkout, the request is the only thing that can name \
                     a base, and a root that is not there cannot name one.\n  remedy: correct the \
                     spelling, or run from the directory the roots are named relative to.",
                        cwd.display()
                    ));
                }
                DeclaredBase::NotNamed => {
                    return Err(format!(
                        "no workspace root: none of the current directory {}'s ancestors is a git \
                     checkout carrying Cargo.toml beside dag/, and the request names no base \
                     either -- every --source-root would have to be a relative path of ordinary \
                     components.\n  cause: the root is the base every repo-relative module key is \
                     spelled against, so a run without one would key its module graph and its \
                     content indices differently.\n  remedy: name the source roots relative to the \
                     directory the run starts in.",
                        cwd.display()
                    ));
                }
            },
        },
    };
    source_roots_admitted_under(&root, source_roots)?;
    let _ = PROCESS_WORKSPACE_ROOT.set((root.clone(), basis));
    bind_checkout_root(root.clone());
    Ok((root, basis))
}

/// Bind the process workspace root to the slice exported for a resolve of the running binary's own
/// sources (`load_entry_from_binary_slice`). Every module the resolve reads is keyed relative to this
/// root, so the slice's keys are the checkout's own spellings (`dag/...`, `src/v2/...`) and the stored
/// program names no temporary path. REFUSES when either root cell was already bound to another
/// directory: a process that has keyed anything against one root cannot resolve against another.
pub(crate) fn bind_process_workspace_root_to_binary_slice(
    slice_root: &Path,
    source_roots: &[String],
) -> Result<(), String> {
    source_roots_admitted_under(slice_root, source_roots)?;
    let _ = PROCESS_WORKSPACE_ROOT.set((
        slice_root.to_path_buf(),
        WorkspaceRootBasis::BinarySourceSlice,
    ));
    bind_checkout_root(slice_root.to_path_buf());
    let process_bound = PROCESS_WORKSPACE_ROOT.get().map(|(root, _)| root.as_path());
    let checkout_bound = CHECKOUT_ROOT.get().map(PathBuf::as_path);
    if process_bound != Some(slice_root) || checkout_bound != Some(slice_root) {
        return Err(format!(
            "the workspace root was already bound ({} / {}) before the running binary's source \
             slice at {} could be bound; nothing was resolved",
            process_bound.map_or("unbound".to_string(), |p| p.display().to_string()),
            checkout_bound.map_or("unbound".to_string(), |p| p.display().to_string()),
            slice_root.display()
        ));
    }
    Ok(())
}

/// The discovery half of [`resolve_process_workspace_root`], without the panic, so the boundary
/// above can turn its absence into a typed refusal rather than an abort.
fn try_resolve_process_workspace_root() -> Option<PathBuf> {
    if let Ok(output) = std::process::Command::new("git")
        .args(["rev-parse", "--show-toplevel"])
        .output()
    {
        if output.status.success() {
            let root = String::from_utf8_lossy(&output.stdout).trim().to_string();
            if !root.is_empty() {
                let candidate = PathBuf::from(&root);
                if candidate.join("Cargo.toml").is_file() && candidate.join("dag").is_dir() {
                    return Some(candidate);
                }
            }
        }
    }
    let mut dir = std::env::current_dir().ok()?;
    loop {
        if dir.join("Cargo.toml").is_file() && dir.join("dag").is_dir() {
            return Some(dir);
        }
        if !dir.pop() {
            return None;
        }
    }
}

fn resolve_process_workspace_root() -> (PathBuf, WorkspaceRootBasis) {
    if let Some(named) = spawn_workspace_root_env() {
        return (
            spawn_workspace_root_admitted(Path::new(&named)),
            WorkspaceRootBasis::Spawned,
        );
    }
    let discovered = try_resolve_process_workspace_root().unwrap_or_else(|| {
        let cwd = std::env::current_dir()
            .map(|d| d.display().to_string())
            .unwrap_or_else(|_| "<unavailable>".into());
        panic!(
            "process_workspace_root: cannot locate workspace — git rev-parse did not name \
             a Cargo.toml+dag/ tree and no such ancestor of cwd {cwd}; compiled-in root \
             was {}",
            workspace_root().display()
        )
    });
    (discovered, WorkspaceRootBasis::Discovered)
}

fn repo_relative_path(path: &Path) -> Result<String, String> {
    let ws = process_workspace_root();
    path.strip_prefix(&ws)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .map_err(|_| {
            format!(
                "repo_relative_path: path {} is not under process workspace root {} \
                 (compiled-in root was {})",
                path.display(),
                ws.display(),
                workspace_root().display()
            )
        })
}

fn repo_relative_path_normalized(path: &Path) -> String {
    try_repo_relative_path_normalized(path).unwrap_or_else(|| {
        panic!(
            "repo_relative_path_normalized: path {} is not under process workspace \
             root {} or compiled-in root {}",
            path.display(),
            process_workspace_root().display(),
            workspace_root().display()
        )
    })
}

fn try_repo_relative_path_normalized(path: &Path) -> Option<String> {
    if path.is_relative() && process_workspace_root().join(path).exists() {
        return Some(path.to_string_lossy().replace('\\', "/"));
    }
    if let Ok(rel) = repo_relative_path(path) {
        return Some(rel);
    }
    let baked = workspace_root();
    path.strip_prefix(&baked)
        .map(|p| p.to_string_lossy().replace('\\', "/"))
        .ok()
}

fn module_index_path_key(path: &Path) -> String {
    match try_repo_relative_path_normalized(path) {
        Some(rel) => rel,
        None if path.is_absolute() => path.to_string_lossy().replace('\\', "/"),
        None => repo_relative_path_normalized(path),
    }
}

fn try_anchor_source_root(root: &str) -> Option<String> {
    anchor_source_root_typed(root).ok()
}

fn anchor_source_root(root: &str) -> String {
    anchor_source_root_typed(root).unwrap_or_else(|cause| panic!("anchor_source_root: {cause}"))
}

fn anchor_source_root_typed(root: &str) -> Result<String, String> {
    let p = Path::new(root);
    let ws = process_workspace_root();
    if p.is_absolute() {
        if p.is_dir() {
            return Ok(root.to_string());
        }
        if p.exists() {
            return Err(format!(
                "source root is not a directory: {root} -- --source-root names a directory to \
                 walk, not a file"
            ));
        }
        let baked = workspace_root();
        if let Ok(rel) = p.strip_prefix(&baked) {
            let reanchored = ws.join(rel);
            if reanchored.is_dir() {
                return Ok(reanchored.to_string_lossy().into_owned());
            }
        }
        if let Ok(rel) = repo_relative_path(p) {
            let reanchored = ws.join(&rel);
            if reanchored.is_dir() {
                return Ok(reanchored.to_string_lossy().into_owned());
            }
        }
        return Err(format!(
            "source root does not exist: {root} (not re-anchorable under process workspace {}; \
             compiled-in root was {})",
            ws.display(),
            baked.display()
        ));
    }
    let anchored = ws.join(p);
    if !anchored.exists() {
        return Err(format!(
            "source root does not exist: {root} (anchored to {})",
            anchored.display()
        ));
    }
    if !anchored.is_dir() {
        return Err(format!(
            "source root is not a directory: {root} (anchored to {}) -- --source-root names a \
             directory to walk, not a file",
            anchored.display()
        ));
    }
    Ok(anchored.to_string_lossy().into_owned())
}

pub fn resolve_cli_path_arg(bin: &str, flag: &str, given: &str) -> Result<String, String> {
    if Path::new(given).is_absolute() {
        return resolve_cli_path_arg_against(bin, flag, given, Path::new("/"));
    }
    let cwd = std::env::current_dir().map_err(|e| {
        format!(
            "{bin}: {flag} {given}: cannot resolve a relative CLI path — the process \
             working directory is unavailable: {e}"
        )
    })?;
    resolve_cli_path_arg_against(bin, flag, given, &cwd)
}

fn resolve_cli_path_arg_against(
    bin: &str,
    flag: &str,
    given: &str,
    base: &Path,
) -> Result<String, String> {
    let given_path = Path::new(given);
    if given_path.is_absolute() {
        if !given_path.exists() {
            return Err(format!(
                "{bin}: {flag} {given}: absolute path does not exist; refusing (no \
                 fallback to the compiled-in workspace root {})",
                workspace_root().display()
            ));
        }
        return Ok(given.to_string());
    }
    let resolved = base.join(given_path);
    if !resolved.exists() {
        return Err(format!(
            "{bin}: {flag} {given}: resolved against the process working directory {} \
             to {}, which does not exist; refusing — relative CLI paths resolve against \
             the process cwd, never the compiled-in workspace root {} — run from the \
             tree you meant or pass an absolute path",
            base.display(),
            resolved.display(),
            workspace_root().display()
        ));
    }
    let ws = workspace_root();
    if same_canonical_file(&base.to_string_lossy(), &ws.to_string_lossy()) {
        return Ok(given.to_string());
    }
    Ok(resolved.to_string_lossy().into_owned())
}

#[cfg(test)]
mod cli_path_arg_resolution_tests {
    use super::{resolve_cli_path_arg_against, workspace_root};

    fn fixture_base(tag: &str) -> std::path::PathBuf {
        std::env::temp_dir().join(format!("gunbc-cli-path-arg-{tag}-{}", std::process::id()))
    }

    #[test]
    fn relative_arg_at_workspace_root_passes_through_unchanged() {
        let ws = workspace_root();
        let resolved = resolve_cli_path_arg_against("claim_executor", "--source-root", "dag", &ws)
            .expect("`dag` exists under the workspace root");
        assert_eq!(resolved, "dag");
    }

    #[test]
    fn relative_arg_from_other_cwd_resolves_against_that_cwd() {
        let base = fixture_base("other-cwd");
        std::fs::create_dir_all(base.join("dag")).expect("create fixture tree");
        std::fs::write(base.join("dag/mini.dag"), "module mini\n").expect("write fixture module");

        let root = resolve_cli_path_arg_against("claim_executor", "--source-root", "dag", &base)
            .expect("fixture tree exists under the fixture cwd");
        assert_eq!(root, base.join("dag").to_string_lossy());
        assert_ne!(
            root, "dag",
            "must absolutize away from the baked-root anchor"
        );

        let entry =
            resolve_cli_path_arg_against("claim_executor", "--entry", "dag/mini.dag", &base)
                .expect("fixture entry exists under the fixture cwd");
        assert_eq!(entry, base.join("dag/mini.dag").to_string_lossy());

        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn nonexistent_relative_arg_refuses_naming_flag_value_and_base() {
        let base = fixture_base("refusal");
        std::fs::create_dir_all(&base).expect("create empty fixture cwd");
        let err = resolve_cli_path_arg_against("claim_executor", "--source-root", "dag", &base)
            .expect_err("missing path must refuse, never fall back to the baked root");
        assert!(err.contains("claim_executor"), "names the binary: {err}");
        assert!(err.contains("--source-root"), "names the argument: {err}");
        assert!(err.contains("dag"), "names the given value: {err}");
        assert!(
            err.contains(&base.display().to_string()),
            "names the resolution base: {err}"
        );
        let _ = std::fs::remove_dir_all(&base);
    }

    #[test]
    fn nonexistent_absolute_arg_refuses() {
        let missing = fixture_base("absolute-missing").join("no/such/entry.dag");
        let missing_str = missing.to_string_lossy().into_owned();
        let err = resolve_cli_path_arg_against(
            "claim_executor",
            "--plan-entry",
            &missing_str,
            std::path::Path::new("/"),
        )
        .expect_err("missing absolute path must refuse");
        assert!(err.contains("--plan-entry"), "names the argument: {err}");
        assert!(err.contains(&missing_str), "names the given value: {err}");
    }
}

#[cfg(test)]
mod process_workspace_root_tests {
    use super::{
        anchor_source_root, process_workspace_root, repo_relative_path,
        repo_relative_path_normalized, try_anchor_source_root, workspace_relative_repo_path,
        workspace_root,
    };
    use std::path::Path;

    #[test]
    fn declared_workspace_root_names_cwd_when_every_root_is_under_it() {
        let ws = super::workspace_root();
        match super::declared_workspace_root_from(&ws, &["dag".to_string(), "src/v2".to_string()]) {
            super::DeclaredBase::Named(named) => assert_eq!(named, ws),
            _ => panic!("two ordinary roots under the base must name it"),
        }
    }

    #[test]
    fn declared_workspace_root_refuses_a_root_that_escapes_cwd() {
        let src = super::workspace_root().join("src");
        assert!(
            src.join("../dag").is_dir(),
            "the input must be one an is_dir() guard admits"
        );
        for spelling in ["../dag", "./v2", "/tmp"] {
            assert!(
                matches!(
                    super::declared_workspace_root_from(&src, &[spelling.to_string()]),
                    super::DeclaredBase::NotNamed
                ),
                "{spelling} must leave the request naming no base"
            );
        }
        assert!(matches!(
            super::declared_workspace_root_from(&src, &[]),
            super::DeclaredBase::NotNamed
        ));
        assert!(matches!(
            super::declared_workspace_root_from(
                &super::workspace_root(),
                &["no-such-root".to_string()]
            ),
            super::DeclaredBase::RootAbsent { .. }
        ));
    }

    #[test]
    fn process_workspace_root_locates_cargo_and_dag() {
        let root = process_workspace_root();
        assert!(root.join("Cargo.toml").is_file());
        assert!(root.join("dag").is_dir());
    }

    #[test]
    fn repo_relative_path_normalizes_under_process_root() {
        let root = process_workspace_root();
        let abs = root.join("dag/gunbc/ci/ci_layer_roots.dag");
        let rel = repo_relative_path(&abs).expect("under process root");
        assert_eq!(rel, "dag/gunbc/ci/ci_layer_roots.dag");
        assert_eq!(
            workspace_relative_repo_path(&abs.to_string_lossy()),
            "dag/gunbc/ci/ci_layer_roots.dag"
        );
    }

    #[test]
    fn anchor_source_root_resolves_relative_dag() {
        let anchored = anchor_source_root("dag");
        assert!(Path::new(&anchored)
            .join("gunbc/ci/ci_layer_roots.dag")
            .is_file());
    }

    #[test]
    fn try_anchor_source_root_resolves_declared_present_root() {
        let anchored = try_anchor_source_root("dag").expect("dag exists in every checkout");
        assert!(Path::new(&anchored)
            .join("gunbc/ci/ci_layer_roots.dag")
            .is_file());
    }

    #[test]
    fn try_anchor_source_root_skips_declared_absent_root() {
        assert_eq!(
            try_anchor_source_root("dag/declared-but-not-yet-implemented-root"),
            None
        );
    }

    #[test]
    fn runtime_workspace_root_scaffold_marker_is_declared() {
        assert_eq!(
            super::CLI_RUN_RUNTIME_WORKSPACE_ROOT_SCAFFOLD_MARKER,
            "cli_run_runtime_workspace_root_plumbing"
        );
    }

    #[test]
    fn exclusive_cost_partition_scaffold_marker_is_declared() {
        assert_eq!(
            super::CLI_RUN_EXCLUSIVE_COST_PARTITION_SCAFFOLD_MARKER,
            "cli_run_exclusive_cost_partition_probe"
        );
    }

    #[test]
    fn compile_clean_diagnostic_histogram_scaffold_marker_is_declared() {
        assert_eq!(
            super::CLI_RUN_COMPILE_CLEAN_DIAGNOSTIC_HISTOGRAM_SCAFFOLD_MARKER,
            "cli_run_compile_clean_diagnostic_histogram"
        );
    }

    #[test]
    fn compile_clean_unlisted_import_census_scaffold_marker_is_declared() {
        assert_eq!(
            super::CLI_RUN_COMPILE_CLEAN_UNLISTED_IMPORT_CENSUS_SCAFFOLD_MARKER,
            "cli_run_compile_clean_unlisted_import_census"
        );
    }

    #[test]
    fn effect_reach_inference_bridge_scaffold_marker_is_declared() {
        assert_eq!(
            super::CLI_RUN_EFFECT_REACH_INFERENCE_BRIDGE_SCAFFOLD_MARKER,
            "cli_run_effect_reach_inference_bridge"
        );
    }

    #[test]
    fn witness_admission_source_scan_scaffold_marker_is_declared() {
        assert_eq!(
            super::CLI_RUN_WITNESS_ADMISSION_SOURCE_SCAN_SCAFFOLD_MARKER,
            "cli_run_witness_admission_source_scan"
        );
    }

    #[test]
    fn affected_set_stop_line_bridge_scaffold_marker_is_declared() {
        assert_eq!(
            super::CLI_RUN_AFFECTED_SET_STOP_LINE_BRIDGE_MARKER,
            "cli_run_affected_set_stop_line_bridge"
        );
    }

    #[test]
    fn truncate_histogram_label_respects_utf8_boundaries() {
        let max = 80;
        let s = "é".repeat(50);
        let out = super::truncate_histogram_label(&s, max);
        assert!(out.ends_with('…'));
        assert!(out.is_char_boundary(out.len()));
        assert!(out.len() <= max);
    }

    #[test]
    fn repo_relative_path_normalized_reanchors_baked_absolute_file() {
        let ws = process_workspace_root();
        let baked = workspace_root();
        let abs = baked.join("dag/gunbc/ci/ci_layer_roots.dag");
        if !abs.is_file() {
            return;
        }
        let rel = repo_relative_path_normalized(&abs);
        assert_eq!(rel, "dag/gunbc/ci/ci_layer_roots.dag");
        assert_eq!(workspace_relative_repo_path(&abs.to_string_lossy()), rel);
        assert!(ws.join(&rel).is_file());
    }

    #[test]
    fn repo_relative_path_normalized_accepts_relative_spelling_under_root() {
        let rel_in = Path::new("dag/gunbc/ci/ci_layer_roots.dag");
        if !process_workspace_root().join(rel_in).is_file() {
            return;
        }
        assert_eq!(
            repo_relative_path_normalized(rel_in),
            "dag/gunbc/ci/ci_layer_roots.dag"
        );
    }

    #[test]
    #[should_panic(expected = "repo_relative_path_normalized")]
    fn repo_relative_path_normalized_refuses_relative_spelling_not_under_root() {
        let _ = repo_relative_path_normalized(Path::new(
            "no-such-dir/no-such-file-gunbc-red-control.dag",
        ));
    }
}

#[cfg(test)]
mod cli_run_arg_channel_tests {
    use super::{
        bind_run_arg_specs_against_admissions, bind_run_args_for_entry, parse_run_arg_specs,
        CliArgAdmission,
    };
    use crate::v1_compiler_compile::{compile_to_resolved, SourceFile};
    use crate::v1_interpreter::{run_in_context_with_args, ExecutionMode, InterpContext, Value};
    use std::rc::Rc;

    fn spec(items: &[&str]) -> Vec<String> {
        items.iter().map(|s| s.to_string()).collect()
    }

    fn admission(label: &str) -> CliArgAdmission {
        match label {
            "String" => CliArgAdmission::String,
            "Int" => CliArgAdmission::Int,
            "Bool" => CliArgAdmission::Bool,
            "NonEmptyStr" => CliArgAdmission::RefinedString {
                display: "NonEmptyStr".to_string(),
                predicates: vec!["string_non_empty".to_string()],
            },
            other => CliArgAdmission::Unsupported {
                display: other.to_string(),
            },
        }
    }

    fn declared(pairs: &[(&str, &str)]) -> Vec<(String, CliArgAdmission)> {
        pairs
            .iter()
            .map(|(n, t)| (n.to_string(), admission(t)))
            .collect()
    }

    fn bind(
        function: &str,
        declared: &[(String, CliArgAdmission)],
        specs: &[(String, String)],
    ) -> Result<Vec<(Option<String>, Value)>, String> {
        bind_run_arg_specs_against_admissions(function, declared, specs)
    }

    #[test]
    fn named_arg_parses_to_a_named_string_value() {
        let specs = parse_run_arg_specs(&spec(&["node_id=roadmap-7"])).expect("well-formed --arg");
        let got = bind("entry", &declared(&[("node_id", "String")]), &specs).expect("String bind");
        assert_eq!(got.len(), 1);
        assert_eq!(got[0].0.as_deref(), Some("node_id"));
        assert!(matches!(&got[0].1, Value::Str(s) if s.as_ref() == "roadmap-7"));
    }

    #[test]
    fn value_may_contain_further_equals_signs() {
        let specs =
            parse_run_arg_specs(&spec(&["diff=a=b=c"])).expect("split on the first `=` only");
        let got = bind("entry", &declared(&[("diff", "String")]), &specs).expect("String bind");
        assert!(matches!(&got[0].1, Value::Str(s) if s.as_ref() == "a=b=c"));
    }

    #[test]
    fn empty_value_is_admitted_and_distinct_from_absent() {
        let specs = parse_run_arg_specs(&spec(&["flag="])).expect("empty value is a value");
        let got = bind("entry", &declared(&[("flag", "String")]), &specs).expect("String bind");
        assert!(matches!(&got[0].1, Value::Str(s) if s.is_empty()));
    }

    #[test]
    fn bare_token_without_equals_refuses() {
        let err = parse_run_arg_specs(&spec(&["node_id"])).expect_err("no `=` must refuse");
        assert!(
            err.contains("name=value"),
            "diagnostic names the form: {err}"
        );
    }

    #[test]
    fn empty_parameter_name_refuses() {
        let err = parse_run_arg_specs(&spec(&["=orphan"])).expect_err("empty name must refuse");
        assert!(
            err.contains("empty parameter name"),
            "diagnostic locates the fault: {err}"
        );
    }

    #[test]
    fn one_malformed_spec_refuses_the_whole_list() {
        assert!(
            parse_run_arg_specs(&spec(&["ok=1", "broken", "also_ok=2"])).is_err(),
            "a partial parse would silently drop a caller's argument"
        );
    }

    #[test]
    fn int_parameter_given_non_numeric_refuses() {
        let err = bind(
            "belt_scm_corrective_integrate_cli",
            &declared(&[("supersedes", "Int")]),
            &[("supersedes".into(), "stale".into())],
        )
        .expect_err("non-numeric Int must refuse");
        assert!(
            err.contains("supersedes") && err.contains("Int") && err.contains("stale"),
            "diagnostic names parameter, type, and value: {err}"
        );
    }

    #[test]
    fn int_parameter_given_decimal_two_is_int_two() {
        let got = bind(
            "belt_scm_corrective_integrate_cli",
            &declared(&[("supersedes", "Int")]),
            &[("supersedes".into(), "2".into())],
        )
        .expect("decimal Int");
        assert!(
            matches!(got[0].1, Value::Int(2)),
            "specimen: `--arg supersedes=2` must inhabit Int 2, not Str(\"2\")"
        );
    }

    #[test]
    fn unsupported_declared_type_refuses() {
        let err = bind(
            "entry",
            &declared(&[("source", "List<String>")]),
            &[("source".into(), "a".into())],
        )
        .expect_err("unsupported type must refuse");
        assert!(
            err.contains("List<String>") && err.contains("cannot inhabit"),
            "diagnostic names the unsupported type: {err}"
        );
    }

    #[test]
    fn qualified_or_branded_int_label_refuses_rather_than_matching_the_leaf() {
        for label in ["foo.Int", "std.integer.Int"] {
            let err = bind(
                "entry",
                &declared(&[("source", label)]),
                &[("source".into(), "2".into())],
            )
            .expect_err("leaf-name agreement must not inhabit a different type");
            assert!(
                err.contains(label) && err.contains("cannot inhabit"),
                "diagnostic names the authored type {label}: {err}"
            );
        }
    }

    #[test]
    fn nonemptystr_non_empty_binds_as_string() {
        let got = bind(
            "fci1_assert_checkpoint_token",
            &declared(&[("token", "NonEmptyStr")]),
            &[("token".into(), "none".into())],
        )
        .expect("non-empty NonEmptyStr inhabits");
        assert!(matches!(&got[0].1, Value::Str(s) if s.as_ref() == "none"));
    }

    #[test]
    fn nonemptystr_empty_refuses_naming_the_parameter() {
        let err = bind(
            "fci1_assert_checkpoint_token",
            &declared(&[("token", "NonEmptyStr")]),
            &[("token".into(), "".into())],
        )
        .expect_err("empty NonEmptyStr must refuse");
        assert!(
            err.contains("token")
                && err.contains("NonEmptyStr")
                && err.contains("string_non_empty"),
            "diagnostic names parameter, type, and admission: {err}"
        );
    }

    #[test]
    fn bool_parameter_accepts_true_false_only() {
        let got = bind(
            "entry",
            &declared(&[("flag", "Bool")]),
            &[("flag".into(), "true".into())],
        )
        .expect("Bool true");
        assert!(matches!(got[0].1, Value::Bool(true)));
        let err = bind(
            "entry",
            &declared(&[("flag", "Bool")]),
            &[("flag".into(), "yes".into())],
        )
        .expect_err("non-canonical Bool must refuse");
        assert!(err.contains("true") && err.contains("false"), "{err}");
    }

    fn compile_ctx(files: Vec<Rc<SourceFile>>) -> InterpContext {
        let result = compile_to_resolved(Rc::new(files.into()));
        let graph = result
            .graph
            .as_ref()
            .unwrap_or_else(|| panic!("fixture must resolve: {:?}", result.diagnostics));
        InterpContext::new(
            graph,
            result.source_indices.clone(),
            ExecutionMode::Hermetic,
        )
    }

    fn source(path: &str, content: &str) -> Rc<SourceFile> {
        Rc::new(SourceFile {
            path: path.to_string(),
            content: content.to_string(),
        })
    }

    fn kernel_int_entry_ctx() -> InterpContext {
        compile_ctx(vec![source(
            "probe_cli_arg_int.dag",
            "module probe.cli_arg_int\nfn bind_probe(n: Int) -> Int { n }\n",
        )])
    }

    fn std_types_nonempty_entry_ctx() -> InterpContext {
        compile_ctx(vec![
            source(
                "std_types.dag",
                "module std.types\n\
                 type NonEmptyStr = String where string_non_empty\n\
                 fn string_non_empty(value: String) -> Bool { value.length() > 0 }\n",
            ),
            source(
                "probe_cli_arg_nes.dag",
                "module probe.cli_arg_nes\n\
                 import std.types { NonEmptyStr }\n\
                 fn bind_token(token: NonEmptyStr) -> String { token }\n",
            ),
        ])
    }

    #[test]
    fn bind_run_args_for_entry_int_executes_as_int_two() {
        let ctx = kernel_int_entry_ctx();
        let bound =
            bind_run_args_for_entry(&ctx, "bind_probe", &[("n".to_string(), "2".to_string())])
                .expect("kernel Int --arg n=2 must bind");
        let got =
            run_in_context_with_args(&ctx, "bind_probe", &bound).expect("bound Int 2 must execute");
        assert!(
            matches!(got, Value::Int(2)),
            "specimen: execute bind_probe after --arg n=2 must yield Int 2, got {got:?}"
        );
    }

    #[test]
    fn bind_run_args_for_entry_std_types_nonemptystr_inhabits_and_empty_refuses() {
        let ctx = std_types_nonempty_entry_ctx();
        let got = bind_run_args_for_entry(
            &ctx,
            "bind_token",
            &[("token".to_string(), "none".to_string())],
        )
        .expect("std.types NonEmptyStr must inhabit through its declaration");
        assert!(matches!(&got[0].1, Value::Str(s) if s.as_ref() == "none"));
        let err =
            bind_run_args_for_entry(&ctx, "bind_token", &[("token".to_string(), "".to_string())])
                .expect_err("empty std.types NonEmptyStr must refuse");
        assert!(
            err.contains("token")
                && err.contains("NonEmptyStr")
                && err.contains("string_non_empty"),
            "diagnostic names parameter, std.types alias, and declared predicate: {err}"
        );
    }

    #[test]
    fn isolated_std_types_nonemptystr_whose_string_is_int_refuses() {
        let ctx = compile_ctx(vec![source(
            "std_types.dag",
            "module std.types\n\
             type String = Int\n\
             fn string_non_empty(value: String) -> Bool { true }\n\
             type NonEmptyStr = String where string_non_empty\n\
             fn bind_probe(n: NonEmptyStr) -> Int { n }\n",
        )]);
        let err = bind_run_args_for_entry(
            &ctx,
            "bind_probe",
            &[("n".to_string(), "2".to_string())],
        )
        .expect_err(
            "std.types NonEmptyStr whose ground is not kernel String must refuse, not Str(\"2\")",
        );
        assert!(
            err.contains("cannot inhabit"),
            "isolated std.types with type String = Int must refuse inhabitance: {err}"
        );
    }

    #[test]
    fn same_spelling_user_int_or_nonemptystr_refuses() {
        let int_ctx = compile_ctx(vec![source(
            "probe_shadow_int.dag",
            "module probe.shadow_int\n\
             type Int = String\n\
             fn shadow_int(n: Int) -> String { n }\n",
        )]);
        let int_err = bind_run_args_for_entry(
            &int_ctx,
            "shadow_int",
            &[("n".to_string(), "2".to_string())],
        )
        .expect_err("a user type spelled Int must not bind as kernel Int");
        assert!(
            int_err.contains("cannot inhabit"),
            "user Int must refuse inhabitance: {int_err}"
        );

        let nes_ctx = compile_ctx(vec![source(
            "probe_shadow_nes.dag",
            "module probe.shadow_nes\n\
             type NonEmptyStr = String where string_non_empty\n\
             fn shadow_nes(token: NonEmptyStr) -> String { token }\n",
        )]);
        let nes_err = bind_run_args_for_entry(
            &nes_ctx,
            "shadow_nes",
            &[("token".to_string(), "none".to_string())],
        )
        .expect_err("a user type spelled NonEmptyStr must not bind as std.types");
        assert!(
            nes_err.contains("cannot inhabit"),
            "user NonEmptyStr must refuse inhabitance: {nes_err}"
        );
    }

    #[test]
    fn bind_run_args_for_entry_duplicate_or_unknown_name_refuses() {
        let ctx = kernel_int_entry_ctx();
        let dup = bind_run_args_for_entry(
            &ctx,
            "bind_probe",
            &[
                ("n".to_string(), "1".to_string()),
                ("n".to_string(), "2".to_string()),
            ],
        )
        .expect_err("duplicate --arg name must refuse on the production loop");
        assert!(dup.contains("more than once"), "{dup}");
        let unknown =
            bind_run_args_for_entry(&ctx, "bind_probe", &[("nope".to_string(), "1".to_string())])
                .expect_err("unknown --arg name must refuse on the production loop");
        assert!(
            unknown.contains("nope") && unknown.contains("declared:"),
            "{unknown}"
        );
    }
}

#[cfg(test)]
mod cli_run_repo_grant_equivalence_tests {
    use super::{process_workspace_root, repo_relative_path};
    use std::path::Path;

    #[test]
    fn cli_run_repo_grant_equivalence_contained_admits() {
        let root = process_workspace_root();
        let rel = Path::new("dag/std/effect_grant.dag");
        let abs = root.join(rel);
        let got = repo_relative_path(&abs).expect("contained path under workspace");
        assert_eq!(got, "dag/std/effect_grant.dag");
    }

    #[test]
    fn cli_run_repo_grant_equivalence_absolute_outside_refuses() {
        assert!(repo_relative_path(Path::new("/etc/passwd")).is_err());
    }

    #[test]
    fn cli_run_repo_grant_equivalence_parent_segment_refuses() {
        assert!(
            repo_relative_path(Path::new("../outside.dag")).is_err(),
            "parent-segment relative spelling must refuse"
        );
    }
}

#[cfg(test)]
mod workspace_root_discovery_tests {
    use super::workspace_root_from;
    use std::path::{Path, PathBuf};
    use std::process::Command;

    fn fixture_root(tag: &str) -> PathBuf {
        std::env::temp_dir().join(format!("gunbc-ws-root-{tag}-{}", std::process::id()))
    }

    fn canonical(p: &Path) -> PathBuf {
        std::fs::canonicalize(p).unwrap_or_else(|_| p.to_path_buf())
    }

    #[test]
    fn from_subdirectory_matches_git_toplevel() {
        let top = Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .expect("git rev-parse");
        assert!(top.status.success(), "must run inside a git checkout");
        let top = PathBuf::from(String::from_utf8(top.stdout).unwrap().trim());
        let sub = top.join("dag");
        assert!(sub.is_dir(), "dag/ must exist under checkout");
        let got = workspace_root_from(&sub);
        assert_eq!(canonical(&got), canonical(&top));
    }

    #[test]
    fn spawn_root_is_authority_and_the_walk_is_not_consulted() {
        let top = Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .expect("git rev-parse");
        assert!(top.status.success(), "must run inside a git checkout");
        let top = PathBuf::from(String::from_utf8(top.stdout).unwrap().trim());
        let locus = fixture_root("locus");
        std::fs::create_dir_all(locus.join("dag")).expect("dag dir");
        std::fs::write(
            locus.join(super::RELEASE_LOCUS_TREE_RECEIPT_NAME),
            "candidate_revision=x\n",
        )
        .expect("receipt");
        let got = super::workspace_root_resolve(Some(locus.to_str().unwrap()), &top.join("dag"));
        let _ = std::fs::remove_dir_all(&locus);
        assert_eq!(canonical(&got), canonical(&locus));
        assert_ne!(canonical(&got), canonical(&top));
    }

    #[test]
    fn spawn_root_without_receipt_refuses_instead_of_walking() {
        let top = Command::new("git")
            .args(["rev-parse", "--show-toplevel"])
            .output()
            .expect("git rev-parse");
        let top = PathBuf::from(String::from_utf8(top.stdout).unwrap().trim());
        let locus = fixture_root("locus-no-receipt");
        std::fs::create_dir_all(locus.join("dag")).expect("dag dir");
        let result = std::panic::catch_unwind(|| {
            super::workspace_root_resolve(Some(locus.to_str().unwrap()), &top.join("dag"))
        });
        let _ = std::fs::remove_dir_all(&locus);
        assert!(
            result.is_err(),
            "a spawn root without the tree receipt must refuse, not walk"
        );
    }

    #[test]
    fn refuses_path_outside_git_checkout() {
        let root = fixture_root("no-git");
        std::fs::create_dir_all(root.join("dag")).expect("dag dir");
        std::fs::write(root.join("Cargo.toml"), "[workspace]\n").expect("Cargo.toml");
        let nested = root.join("nested/deep");
        std::fs::create_dir_all(&nested).expect("nested");
        let result = std::panic::catch_unwind(|| workspace_root_from(&nested));
        let _ = std::fs::remove_dir_all(&root);
        assert!(result.is_err(), "must panic outside a git checkout");
    }
}

fn module_path_collision_panic_message(
    declaring_module: &str,
    existing_path: &str,
    candidate_path: &str,
) -> String {
    format!(
        "module-path collision: module '{declaring_module}' is declared by both '{existing_path}' and '{candidate_path}' — one module, one authority (gunbc.design_argument::single_authority); silent last-root-wins shadowing broke the floor (extdeps.shell, 2026-07-01) — de-fork or rename one side"
    )
}

fn for_each_parsed_module_binding(
    source_roots: &[String],
    mut visit: impl FnMut(usize, &Path, ParsedModuleBinding),
) -> Vec<ModuleIndexRefusal> {
    let mut refusals: Vec<ModuleIndexRefusal> = Vec::new();
    for (root_idx, root) in source_roots.iter().enumerate() {
        let anchored_root = anchor_source_root(root);
        let root_path = Path::new(&anchored_root);
        let mut dag_files = Vec::new();
        match collect_dag_files_typed(root_path, &mut dag_files) {
            Ok(()) => {}
            Err(DagCollectError::DirectoryNamedDag(dir)) => {
                refusals.push(ModuleIndexRefusal::DirectoryNamedDag {
                    path: claim_source_location(&dir),
                });
                continue;
            }
            Err(DagCollectError::Unreadable(reason)) => {
                refusals.push(ModuleIndexRefusal::RootUnreadable {
                    path: anchored_root.clone(),
                    reason,
                });
                continue;
            }
        }
        for source in dag_files {
            let path = source.path();
            let content = match source.read() {
                Ok(c) => c,
                Err(e) => {
                    refusals.push(ModuleIndexRefusal::Unreadable {
                        path: claim_source_location(path),
                        reason: e.to_string(),
                    });
                    continue;
                }
            };
            let binding = match parse_module_binding(path, &content) {
                Ok(ModuleBindingOutcome::Bound(binding)) => binding,
                Ok(ModuleBindingOutcome::ModuleBindingUnclassified) => {
                    if path.starts_with(claim_root_of(&anchored_root)) {
                        refusals.push(ModuleIndexRefusal::HeaderAbsent {
                            path: claim_source_location(path),
                        });
                    }
                    continue;
                }
                Err(refusal) => {
                    refusals.push(ModuleIndexRefusal::Unparseable(refusal));
                    continue;
                }
            };
            visit(root_idx, path, binding);
        }
    }
    refusals
}

pub(crate) enum ModuleIndexRefusal {
    Unparseable(ModuleBindingRefusal),
    HeaderAbsent { path: String },
    Unreadable { path: String, reason: String },
    RootUnreadable { path: String, reason: String },
    DirectoryNamedDag { path: String },
    ModuleCollision { path: String, other: String },
}

impl ModuleIndexRefusal {
    pub(crate) fn rendered(&self) -> String {
        match self {
            Self::Unparseable(r) => claim_source_refusal_rendered(
                &r.source_path,
                &ClaimSourceRefusalCause::Unparseable {
                    diagnostic: r.rendered(),
                },
            ),
            Self::HeaderAbsent { path } => {
                claim_source_refusal_rendered(path, &ClaimSourceRefusalCause::ModuleHeaderAbsent)
            }
            Self::Unreadable { path, reason } => claim_source_refusal_rendered(
                path,
                &ClaimSourceRefusalCause::Unreadable {
                    reason: reason.clone(),
                },
            ),
            Self::DirectoryNamedDag { path } => {
                claim_source_refusal_rendered(path, &ClaimSourceRefusalCause::DirectoryNamedDag)
            }
            Self::ModuleCollision { path, other } => claim_source_refusal_rendered(
                path,
                &ClaimSourceRefusalCause::ModuleCollision {
                    other: other.clone(),
                },
            ),
            Self::RootUnreadable { path, reason } => claim_source_refusal_rendered(
                path,
                &ClaimSourceRefusalCause::RootUnreadable {
                    reason: reason.clone(),
                },
            ),
        }
    }
}

fn refuse_module_index(refusals: &[ModuleIndexRefusal]) {
    if refusals.is_empty() {
        return;
    }
    let unparseable: Vec<&ModuleBindingRefusal> = refusals
        .iter()
        .filter_map(|r| match r {
            ModuleIndexRefusal::Unparseable(u) => Some(u),
            _ => None,
        })
        .collect();
    if !unparseable.is_empty() {
        eprintln!(
            "module index refused: {} unparseable .dag source(s)",
            unparseable.len()
        );
        for refusal in &unparseable {
            eprintln!("  {}", refusal.rendered());
        }
    }
    let others: Vec<&ModuleIndexRefusal> = refusals
        .iter()
        .filter(|r| !matches!(r, ModuleIndexRefusal::Unparseable(_)))
        .collect();
    if !others.is_empty() {
        eprintln!(
            "module index refused: {} unreadable or module-less claim-root .dag source(s)",
            others.len()
        );
        for refusal in others {
            eprintln!("  {}", refusal.rendered());
        }
    }
    std::process::exit(1);
}

#[cfg(test)]
fn fixture_module_provider_path(
    ws: &Path,
    module_path: &str,
    module_index: &HashMap<String, String>,
) -> Option<String> {
    if let Some(rel_path) = module_index.get(module_path) {
        return Some(rel_path.clone());
    }
    let rest = module_path.strip_prefix("fixture.closure.rustc_")?;
    let rel_path = format!("fixtures/fixture_closure_rustc/{rest}.dag");
    ws.join(&rel_path).is_file().then_some(rel_path)
}

#[cfg(test)]
fn fixture_demanded_module_paths(
    content: &str,
    ws: &Path,
    module_index: &HashMap<String, String>,
    known: &HashSet<String>,
) -> Vec<String> {
    let mut names: BTreeSet<String> = extract_import_paths(content).into_iter().collect();
    let self_module = extract_module_path(content).unwrap_or_default();
    if let Ok(refs) = entry_resolve::parsed_file_references(
        FIXTURE_DEMAND_SOURCE_PATH,
        content,
        &self_module,
        known,
    ) {
        names.extend(refs.imports.iter().cloned());
        names.extend(qualified_reference_module_paths(&refs, |name| {
            fixture_module_provider_path(ws, name, module_index).is_some()
        }));
    }
    names.into_iter().collect()
}

const FIXTURE_DEMAND_SOURCE_PATH: &str = "fixture_demand.dag";

#[cfg(test)]
fn fixture_imported_corpus_sources(
    entry_content: &str,
    module_index: &HashMap<String, String>,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let ws = process_workspace_root();
    let known: HashSet<String> = module_index.keys().cloned().collect();
    let mut seen: HashMap<String, Rc<v1_compiler_compile::SourceFile>> = HashMap::new();
    let mut queue: Vec<String> = vec![entry_content.to_string()];
    while let Some(content) = queue.pop() {
        for module_path in fixture_demanded_module_paths(&content, &ws, module_index, &known) {
            if seen.contains_key(&module_path) {
                continue;
            }
            let Some(rel_path) = fixture_module_provider_path(&ws, &module_path, module_index)
            else {
                continue;
            };
            let file_content =
                match demand_acquire::read_derived_roster_module_under(&ws, &module_path, |_| true)? {
                    Some(derived) => derived.content.clone(),
                    None => std::fs::read_to_string(ws.join(&rel_path)).map_err(|e| {
                        format!("fixture closure: module {module_path} at {rel_path} could not be read: {e}")
                    })?,
                };
            CENSUS_COST_DISK_READS.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
            CENSUS_COST_DISK_READ_BYTES.fetch_add(
                file_content.len() as u64,
                std::sync::atomic::Ordering::Relaxed,
            );
            seen.insert(
                module_path,
                Rc::new(v1_compiler_compile::SourceFile {
                    path: rel_path,
                    content: file_content.clone(),
                }),
            );
            queue.push(file_content);
        }
    }
    Ok(seen.into_iter().map(|(_, v)| v).collect())
}

#[cfg(test)]
fn close_fixture_imported_corpus(
    imported: Vec<Rc<v1_compiler_compile::SourceFile>>,
    index: &MultiEntryIndex,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    if imported.is_empty() {
        return Ok(imported);
    }
    Ok(extend_sources_to_both_closure_fixpoint(imported, index)?
        .into_iter()
        .map(|source| {
            let rel = workspace_relative_repo_path(&source.path);
            if rel == source.path {
                source
            } else {
                Rc::new(v1_compiler_compile::SourceFile {
                    path: rel,
                    content: source.content.clone(),
                })
            }
        })
        .collect())
}

#[cfg(test)]
pub(crate) fn extend_fixture_imports_on_process_shared_index(
    entry_content: &str,
    module_index: &HashMap<String, String>,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let imported = fixture_imported_corpus_sources(entry_content, module_index)?;
    let layers = witness_layer_roots();
    let index = entry_resolve::try_index_for_run_or_owned_pool(&layers)?;
    close_fixture_imported_corpus(imported, &index)
}

#[cfg(test)]
mod fixture_demand_closure_tests {
    use super::{build_module_path_index_from_witness_roots, resolve_virtual_source_with_imports};
    use im::HashMap;

    #[test]
    fn a_fixture_demand_on_an_unreadable_indexed_module_refuses_naming_it() {
        let mut module_index: HashMap<String, String> = HashMap::new();
        module_index.insert(
            "qp.ghostfile".to_string(),
            "target/fixture-demand-absent/ghostfile.dag".to_string(),
        );
        let outcome = resolve_virtual_source_with_imports(
            "fixture.dag",
            "module fixture_ghost\n\nfn main() -> Int { qp.ghostfile.thing }\n",
            &module_index,
        );
        match outcome {
            Err(cause) => assert!(
                cause.contains("qp.ghostfile") && cause.contains("ghostfile.dag"),
                "the refusal names the module and its path: {cause}"
            ),
            Ok(sources) => panic!(
                "an indexed module whose bytes cannot be read was dropped from the closure: {:?}",
                sources.iter().map(|s| s.path.clone()).collect::<Vec<_>>()
            ),
        }
    }

    #[test]
    fn a_fixture_closure_provider_loads_the_same_bytes_imported_or_qualified() {
        let provider = "fixture.closure.rustc_argv_collision_list_alias";
        let provider_path = "fixtures/fixture_closure_rustc/argv_collision_list_alias.dag";
        let on_disk = std::fs::read_to_string(super::process_workspace_root().join(provider_path))
            .expect("the provider fixture reads");
        let module_index: HashMap<String, String> = HashMap::new();
        let imported = format!(
            "module fixture_provider\n\nimport {provider} {{ ListCollisionKeep }}\n\nfn keep(xs: ListCollisionKeep) -> ListCollisionKeep {{ xs }}\n"
        );
        let qualified = format!(
            "module fixture_provider\n\nfn keep(xs: {provider}.ListCollisionKeep) -> {provider}.ListCollisionKeep {{ xs }}\n"
        );
        for (spelling, entry) in [("imported", imported), ("qualified", qualified)] {
            let sources = super::fixture_imported_corpus_sources(&entry, &module_index)
                .unwrap_or_else(|e| panic!("the {spelling} closure reads: {e}"));
            let held: Vec<_> = sources
                .iter()
                .map(|s| (s.path.clone(), s.content == on_disk))
                .collect();
            assert_eq!(
                held,
                vec![(provider_path.to_string(), true)],
                "the {spelling} spelling loads the provider once, from its fixture path, with its bytes"
            );
        }
    }

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn a_fixture_reference_to_a_derived_roster_acquires_it_from_its_authority() {
        let roster = "gunbc.layout_namespace_row.roster";
        let authority = super::demand_acquire::read_derived_roster_module_under(
            &super::process_workspace_root(),
            roster,
            |_| true,
        )
        .expect("roster authority reads")
        .expect("roster authority holds the roster");
        let module_index = build_module_path_index_from_witness_roots();
        assert!(
            module_index.contains_key(roster),
            "the module index names the roster"
        );
        let sources = resolve_virtual_source_with_imports(
            "fixture.dag",
            "module fixture_roster\n\nfn size() -> Int { gunbc.layout_namespace_row.roster.layout_namespace_row_roster |> count }\n",
            &module_index,
        )
        .unwrap_or_else(|e| panic!("the fixture closure closes: {e}"));
        let held: Vec<_> = sources
            .iter()
            .filter(|s| s.content == authority.content)
            .map(|s| s.path.clone())
            .collect();
        assert_eq!(
            held.len(),
            1,
            "the roster joins the closure once, with its authority's bytes: {:?}",
            sources.iter().map(|s| s.path.clone()).collect::<Vec<_>>()
        );
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderedPair {
    Uniform { expected: String, got: String },
    Varied { distinct_pair_count: i64 },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileDiagnosticCensusRow {
    pub diagnostic_class: String,
    pub subject_name: String,
    pub blocking: bool,
    pub count: i64,
    pub rendered_pair: Option<RenderedPair>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileDiagnosticCensus {
    Observed(Vec<CompileDiagnosticCensusRow>),
    NotRunnable(String),
}

pub static CENSUS_COST_INDEX_CLONES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_INDEX_CLONED_ENTRIES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_SHARED_VEC_CLONES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_SHARED_VEC_LEN: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_DISK_READS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_DISK_READ_BYTES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_IDENTITY_REFUSALS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiModuleFixtureSource {
    pub path: String,
    pub content: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedRustFnSignature {
    pub owner_module: String,
    pub declaration_name: String,
    pub ordered_parameter_names: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MultiModuleCompileFixtureOutcome {
    InstrumentRefused {
        cause: String,
    },
    CompileRefused {
        module_count: i64,
        diagnostics: Vec<CompileDiagnosticCensusRow>,
        source_digest: String,
        compiler_digest: String,
    },
    CompileCompleted {
        module_count: i64,
        emitted_files: Vec<String>,
        emitted_file_contents: Vec<(String, String)>,
        resolved_rust_functions: Vec<ResolvedRustFnSignature>,
        diagnostics: Vec<CompileDiagnosticCensusRow>,
        source_digest: String,
        compiler_digest: String,
    },
}

/// Structural digest of the supplied manifest — path and content of every module, in the order
/// the caller supplied them, so a reordering is a different subject and a whitespace edit is a
/// different subject. Same fnv1a64 authority every other identity key in the seed consumes
/// (`v1_rt::atom_identity_hash` / `hash_combine`; `std.content_hash` is the modeled surface).
fn multi_module_fixture_source_digest(sources: &[MultiModuleFixtureSource], entry: &str) -> String {
    use crate::v1_rt::{atom_identity_hash, hash_combine};
    let mut h = atom_identity_hash("multi-module-compile-fixture-v1".to_string());
    h = hash_combine(h, atom_identity_hash(entry.to_string()));
    for s in sources {
        h = hash_combine(h, atom_identity_hash(s.path.clone()));
        h = hash_combine(h, atom_identity_hash(s.content.clone()));
    }
    h
}

fn compile_diagnostic_census_rows(
    diagnostics: &im::Vector<Rc<ErrorNode>>,
) -> Vec<CompileDiagnosticCensusRow> {
    let mut order: Vec<(String, String, bool)> = Vec::new();
    let mut counts: HashMap<(String, String, bool), i64> = HashMap::new();
    let mut pairs: HashMap<(String, String, bool), Vec<(String, String)>> = HashMap::new();
    for d in diagnostics.iter() {
        let (class, name) = compile_clean_diagnostic_histogram_key(d);
        let blocking = compile_clean_diagnostic_is_hard(d);
        let key = (class, name, blocking);
        let entry = counts.entry(key.clone()).or_insert(0);
        if *entry == 0 {
            order.push(key.clone());
        }
        *entry += 1;
        if let Some(pair) = compile_clean_diagnostic_rendered_pair(d) {
            let seen = pairs.entry(key).or_default();
            if !seen.contains(&pair) {
                seen.push(pair);
            }
        }
    }
    order
        .into_iter()
        .map(|key| {
            let rendered_pair = match pairs.get(&key) {
                None => None,
                Some(seen) => match seen.as_slice() {
                    [only] => Some(RenderedPair::Uniform {
                        expected: only.0.clone(),
                        got: only.1.clone(),
                    }),
                    many => Some(RenderedPair::Varied {
                        distinct_pair_count: many.len() as i64,
                    }),
                },
            };
            CompileDiagnosticCensusRow {
                diagnostic_class: key.0.clone(),
                subject_name: key.1.clone(),
                blocking: key.2,
                count: counts.get(&key).copied().unwrap_or(0),
                rendered_pair,
            }
        })
        .collect()
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredImportClosureBindingObserved {
    pub binding_source: Option<UnlistedImportBindingSource>,
    pub definer_module: Option<String>,
    pub symbol_resolves: bool,
    pub blocking_hard_diagnostic_count: i64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclaredImportClosureBindingObservation {
    Observed(DeclaredImportClosureBindingObserved),
    NotRunnable(String),
}

const CLASS_B_ACCIDENTAL_COVERAGE_EXCEPTIONS: &[(&str, &str)] = &[
    (
        "src/v2/std/grounding.dag",
        "v2.std.host_run.EmitHostRunReceipt",
    ),
    ("src/v2/std/grounding.dag", "v2.std.verdict.VerdictTally"),
];

thread_local! {

    static SHARED_ARTIFACT_FILL_WALL_NANOS: std::cell::Cell<u128> =
        const { std::cell::Cell::new(0) };
}

pub(crate) fn record_shared_artifact_fill_cpu(nanos: u128) {
    v1_interpreter::record_shared_artifact_fill_cpu_nanos(nanos);
}

pub(crate) fn record_shared_artifact_fill_wall(nanos: u128) {
    SHARED_ARTIFACT_FILL_WALL_NANOS.with(|c| c.set(c.get().saturating_add(nanos)));
}

pub fn shared_artifact_fill_cpu_nanos() -> u128 {
    v1_interpreter::shared_artifact_fill_cpu_nanos()
}

pub fn shared_artifact_fill_wall_nanos() -> u128 {
    SHARED_ARTIFACT_FILL_WALL_NANOS.with(|c| c.get())
}

const CI_LAYER_ROOTS_AUTHORITY_REL: &str = "dag/gunbc/ci/ci_layer_roots.dag";
/// The function-grain exact witness admission authority (`gunbc.explicit_witness_admission`).
/// Separate from the path-policy carrier above on purpose: an admission names one witness and
/// its executing cadence, a path policy names a place, and fusing them into one substring
/// representation is what made the old reconciliation weaker than its name.
#[cfg(test)]
const EXPLICIT_WITNESS_ADMISSION_AUTHORITY_REL: &str = "dag/gunbc/explicit_witness_admission.dag";
const WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL: &str = "dag/gunbc/witness/witness_deferral_freeze.dag";
#[cfg(test)]
const COMMIT_WORKFLOW_AUTHORITY_REL: &str = "dag/gunbc/commit_workflow.dag";
const WITNESS_LAYER_ROOTS_DATA_NAME: &str = "witness_layer_roots";
const NON_EXECUTING_WITNESS_MODULE_PREFIXES_DATA_NAME: &str =
    "non_executing_witness_module_prefixes";
const WITNESS_EXCLUSION_FRONTIER_DATA_NAME: &str = "witness_exclusion_frontier";
const REQUIRED_V2_EMISSION_ENTRIES_DATA_NAME: &str = "required_v2_emission_entries";
const WITNESS_EXCLUSION_CLASSIFICATIONS: [&str; 9] = [
    "LocalRepoWetLane",
    "OfflineLocalRecipe",
    "FixtureExplicitRoster",
    "BinWitnessWet",
    "QuarantineProbeExpectRed",
    "FalsifierSelfHostWet",
    "FalsifierRehomedBinWet",
    "FalsifierSubstrateLongLane",
    "NoConsumer",
];
fn ci_layer_roots_authority_content() -> &'static str {
    static CONTENT: OnceLock<String> = OnceLock::new();
    CONTENT
        .get_or_init(|| {
            let path = process_workspace_root().join(CI_LAYER_ROOTS_AUTHORITY_REL);
            std::fs::read_to_string(&path).unwrap_or_else(|e| {
                panic!(
                    "ci_layer_roots authority: failed to read {}: {e}",
                    path.display()
                )
            })
        })
        .as_str()
}

fn parse_data_module(
    reader: &str,
    path: &str,
    content: &str,
) -> Result<crate::module_path_index::parsed_dag_file::ParsedDagFile, String> {
    use crate::module_path_index::parsed_dag_file::{parse_dag_content_checked, DagParseRefusal};

    parse_dag_content_checked(content, path).map_err(|cause| match cause {
        DagParseRefusal::ParseDiagnostic { message, .. } => {
            format!("{reader}: parse error in {path}: {message}")
        }
        DagParseRefusal::ModuleHeadAbsent { .. } => format!("{reader}: {path} parsed to no module"),
        DagParseRefusal::ContentAbsent { .. } => format!("{reader}: no source for {path}"),
    })
}

pub(crate) fn string_list_data_from_module_source(
    module_rel_path: &str,
    content: &str,
    data_name: &str,
    allow_empty: bool,
) -> Vec<String> {
    use crate::v1_std_core::{ExprData, LiteralValue};

    let parsed = parse_data_module("lens table reader", module_rel_path, content)
        .unwrap_or_else(|message| panic!("{message}"));
    for item in parsed.items.iter() {
        if item.name != data_name
            || item.module_item_kind
                != crate::v1_std_core::ParsedModuleItemKind::ModuleItemDataValue
        {
            continue;
        }
        let body = item.body.as_ref().unwrap_or_else(|| {
            panic!("lens table reader: `data {data_name}` in {module_rel_path} has no value body")
        });
        if !matches!(body.expr_data.as_ref(), ExprData::ExprListLit) {
            panic!(
                "lens table reader: `data {data_name}` in {module_rel_path} is not a \
                 `List<String>` literal"
            );
        }
        let mut values = Vec::new();
        for el in body.children.iter() {
            match el.expr_data.as_ref() {
                ExprData::ExprLiteral { value } => match value.as_ref() {
                    LiteralValue::LitStr { value } => values.push(value.clone()),
                    _ => panic!(
                        "lens table reader: an element of `{data_name}` in {module_rel_path} is not \
                         a string literal"
                    ),
                },
                _ => panic!(
                    "lens table reader: an element of `{data_name}` in {module_rel_path} is not a \
                     literal"
                ),
            }
        }
        if values.is_empty() && !allow_empty {
            panic!("lens table reader: `{data_name}` in {module_rel_path} is empty (fail-closed)");
        }
        return values;
    }
    panic!("lens table reader: no `data {data_name}` def in {module_rel_path}")
}

pub(crate) fn string_list_data_from_ci_layer_roots_source(
    content: &str,
    data_name: &str,
) -> Vec<String> {
    string_list_data_from_module_source(CI_LAYER_ROOTS_AUTHORITY_REL, content, data_name, false)
}

/// Project the `non_executing_witness_module_prefixes` `List<String>` literal out of the ci_layer_roots
/// authority.
pub(crate) fn non_executing_witness_module_prefixes_from_source(content: &str) -> Vec<String> {
    string_list_data_from_ci_layer_roots_source(
        content,
        NON_EXECUTING_WITNESS_MODULE_PREFIXES_DATA_NAME,
    )
}

pub fn non_executing_witness_module_prefixes() -> Vec<String> {
    static ROOTS: OnceLock<Vec<String>> = OnceLock::new();
    ROOTS
        .get_or_init(|| {
            non_executing_witness_module_prefixes_from_source(ci_layer_roots_authority_content())
        })
        .clone()
}

pub(crate) struct WitnessExclusionRowRaw {
    pub pattern: String,
    pub classification: String,
}

pub(crate) fn default_source_roots() -> Vec<String> {
    let ws = workspace_root();
    witness_layer_roots()
        .iter()
        .map(|r| ws.join(r).to_string_lossy().into_owned())
        .collect()
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegenSourceRoot {
    SeedV1,
    DagCorpus,
}

impl RegenSourceRoot {
    pub fn repo_relative_path(self) -> &'static str {
        match self {
            RegenSourceRoot::SeedV1 => "src/v1",
            RegenSourceRoot::DagCorpus => "dag",
        }
    }
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RegenSourceRoots {
    entry: RegenSourceRoot,
    imported: RegenSourceRoot,
}

impl RegenSourceRoots {
    pub fn entry(self) -> RegenSourceRoot {
        self.entry
    }

    pub fn all(self) -> [RegenSourceRoot; 2] {
        [self.entry, self.imported]
    }

    pub fn repo_relative_paths(self) -> Vec<String> {
        self.all()
            .iter()
            .map(|root| root.repo_relative_path().to_string())
            .collect()
    }
}

#[cfg(test)]
mod regen_source_root_tests {
    use super::{regen_source_roots, RegenSourceRoot};

    #[test]
    fn root_set_is_the_two_seed_admissible_roots_with_the_seed_as_entry() {
        let roots = regen_source_roots();
        assert_eq!(roots.entry(), RegenSourceRoot::SeedV1);
        assert_eq!(
            roots.all(),
            [RegenSourceRoot::SeedV1, RegenSourceRoot::DagCorpus]
        );
        assert_eq!(roots.repo_relative_paths(), vec!["src/v1", "dag"]);
    }
}

pub fn regen_source_roots() -> RegenSourceRoots {
    RegenSourceRoots {
        entry: RegenSourceRoot::SeedV1,
        imported: RegenSourceRoot::DagCorpus,
    }
}

pub fn regen_input_sources(workspace: &Path) -> Result<Vec<(String, String)>, String> {
    let roots = regen_source_roots();
    let abs_roots: Vec<String> = roots
        .all()
        .iter()
        .map(|root| {
            workspace
                .join(root.repo_relative_path())
                .to_string_lossy()
                .into_owned()
        })
        .collect();
    let entry_root = workspace.join(roots.entry().repo_relative_path());
    let session =
        DemandAcquisition::for_entry(&abs_roots, demand_acquire::CustomRootDuplicate::Refuse)?;
    let closure = session.seed_root_closure(&entry_root)?;
    let mut result: Vec<(String, String)> = closure
        .into_iter()
        .map(|s| (s.path.clone(), s.content.clone()))
        .collect();
    result.sort_by(|a, b| a.0.cmp(&b.0));
    result.dedup_by(|a, b| a.0 == b.0);
    Ok(result)
}

pub fn free_monoid_symbol_value_to_dotted_string(value: &v1_interpreter::Value) -> String {
    crate::v1_interpreter::value_depth_guarded(|| {
        v1_interpreter::free_monoid_symbol_value_to_dotted_string(value)
    })
}

pub(crate) fn repo_rel(path: &Path) -> String {
    module_index_path_key(path)
}

pub(crate) fn strip_line_comment(line: &str) -> String {
    let bytes = line.as_bytes();
    let mut out = Vec::with_capacity(bytes.len());
    let mut in_string = false;
    let mut escaped = false;
    let mut i = 0;
    while i < bytes.len() {
        let b = bytes[i];
        if in_string {
            if escaped {
                out.push(b' ');
                escaped = false;
            } else if b == b'\\' {
                out.push(b' ');
                escaped = true;
            } else if b == b'"' {
                out.push(b'"');
                in_string = false;
            } else {
                out.push(b' ');
            }
        } else if b == b'"' {
            in_string = true;
            out.push(b'"');
        } else if b == b'/' && i + 1 < bytes.len() && bytes[i + 1] == b'/' {
            break;
        } else {
            out.push(b);
        }
        i += 1;
    }
    String::from_utf8(out).expect("strip_line_comment output is valid UTF-8")
}

pub(crate) fn brace_delta(line: &str) -> i32 {
    let c = strip_line_comment(line);
    c.matches('{').count() as i32 - c.matches('}').count() as i32
}

pub(crate) type ModuleSourceIndex = HashMap<String, Rc<v1_compiler_compile::SourceFile>>;

pub(crate) fn admit_source_root(root: &str) -> Result<String, String> {
    anchor_source_root_typed(root)
}

pub(crate) fn try_build_module_index(source_roots: &[String]) -> Result<ModuleSourceIndex, String> {
    let mut index = ModuleSourceIndex::new();
    for root in source_roots.iter() {
        let anchored_root = admit_source_root(root)?;
        let root_path = std::path::Path::new(&anchored_root);
        let mut dag_files = Vec::new();
        collect_dag_files_result(root_path, &mut dag_files)?;
        for source in dag_files {
            let path = source.path();
            let content = source
                .read()
                .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
            if let Some(module_path) = extract_module_path(&content) {
                let rel_path = module_index_path_key(path);
                if let Some(existing) = index.get(&module_path) {
                    if existing.path != rel_path && !same_canonical_file(&existing.path, &rel_path)
                    {
                        return Err(module_path_collision_panic_message(
                            &module_path,
                            &existing.path,
                            &rel_path,
                        ));
                    }
                    continue;
                }
                index.insert(
                    module_path,
                    Rc::new(v1_compiler_compile::SourceFile {
                        path: rel_path,
                        content,
                    }),
                );
            }
        }
    }
    Ok(index)
}

pub(crate) fn try_build_module_index_primary_precedence(
    source_roots: &[String],
) -> Result<ModuleSourceIndex, String> {
    let mut index = ModuleSourceIndex::new();
    if source_roots.is_empty() {
        return Ok(index);
    }
    try_index_source_root_into_module_index(&source_roots[0], &mut index, false)?;
    for root in &source_roots[1..] {
        try_index_source_root_into_module_index(root, &mut index, true)?;
    }
    Ok(index)
}

fn try_index_source_root_into_module_index(
    root: &str,
    index: &mut ModuleSourceIndex,
    pool_fill_only: bool,
) -> Result<(), String> {
    let anchored = try_anchor_source_root(root);
    let root = anchored.as_deref().unwrap_or(root);
    let resolved = {
        let p = std::path::Path::new(root);
        if p.is_absolute() {
            p.to_path_buf()
        } else {
            process_workspace_root().join(p)
        }
    };
    let root_path = resolved.as_path();
    if !root_path.exists() {
        return Err(format!("source root does not exist: {root}"));
    }
    if !root_path.is_dir() {
        return Err(format!(
            "source root is not a directory: {root} -- --source-root names a directory to \
             walk, not a file"
        ));
    }
    let mut dag_files = Vec::new();
    collect_dag_files_result(root_path, &mut dag_files)?;
    let mut within_root: HashMap<String, String> = HashMap::new();
    for source in dag_files {
        let path = source.path();
        let content = source
            .read()
            .map_err(|e| format!("failed to read {}: {e}", path.display()))?;
        if let Some(module_path) = extract_module_path(&content) {
            let rel_path = module_index_path_key(path);
            if pool_fill_only {
                if index.contains_key(&module_path) {
                    continue;
                }
            } else if let Some(existing) = index.get(&module_path) {
                if existing.path != rel_path {
                    return Err(format!(
                        "module-path collision: module '{}' is declared by both '{}' and '{}' — one module, one authority (gunbc.design_argument::single_authority); silent last-root-wins shadowing broke the floor (extdeps.shell, 2026-07-01) — de-fork or rename one side",
                        module_path, existing.path, rel_path
                    ));
                }
            }
            if let Some(existing_path) = within_root.get(&module_path) {
                return Err(format!(
                    "duplicate module path '{}' within source root '{}': declared in both '{}' and '{}'",
                    module_path, root, existing_path, rel_path
                ));
            }
            within_root.insert(module_path.clone(), rel_path.clone());
            index.insert(
                module_path,
                Rc::new(v1_compiler_compile::SourceFile {
                    path: rel_path,
                    content,
                }),
            );
        }
    }
    Ok(())
}

fn extend_with_reference_closure(
    sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    mei: &MultiEntryIndex,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    extend_sources_via_demanded_edges(sources, &pool_path_lookup(mei), |source| {
        let scan_started = std::time::Instant::now();
        let pulled = reference_pull_paths_for_source(source, mei).map(|paths| {
            paths
                .iter()
                .map(|path| path.to_string())
                .collect::<Vec<String>>()
        });
        resolve_stage_slot_add(|s| {
            s.load_reference_scan += scan_started.elapsed().as_nanos();
            s.load_reference_scan_bytes += source.content.len() as u128;
            s.load_reference_scan_calls += 1;
        });
        pulled
    })
}

fn extend_with_reference_closure_for_pool(
    sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    mei: &MultiEntryIndex,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    extend_sources_via_demanded_edges(sources, &pool_path_lookup(mei), |source| {
        let edges = build_both_closure_edge_index(mei, source)?;
        let file = workspace_relative_repo_path(&source.path);
        edges
            .ref_out
            .get(&file)
            .cloned()
            .map(|row| {
                row.iter()
                    .map(|path| path.to_string())
                    .collect::<Vec<String>>()
            })
            .ok_or_else(|| {
                format!("closure_edge_demand: reference edges absent after production for '{file}'")
            })
    })
}

#[cfg(test)]
fn referenced_module_paths_of_source(
    path: &str,
    content: &str,
    module_names: &HashSet<String>,
) -> Result<Vec<String>, String> {
    let file_rel = workspace_relative_repo_path(path);
    let self_module = extract_module_path(content).unwrap_or_default();
    let refs = entry_resolve::parsed_file_references(path, content, &self_module, module_names)
        .map_err(|cause| {
            format!(
                "reference_closure: '{file_rel}' has no readable reference set (cause={cause}); \
                 its module-path references cannot be followed (fail-closed)"
            )
        })?;
    Ok(module_paths_of_references(&refs, module_names))
}

fn module_paths_of_references(
    refs: &entry_resolve::ParsedFileReferences,
    module_names: &HashSet<String>,
) -> Vec<String> {
    let mut out: BTreeSet<String> = refs
        .imports
        .iter()
        .filter(|path| module_names.contains(path.as_str()))
        .cloned()
        .collect();
    out.extend(qualified_reference_module_paths(refs, |name| {
        module_names.contains(name)
    }));
    out.into_iter().collect()
}

pub(crate) fn qualified_reference_module_paths(
    refs: &entry_resolve::ParsedFileReferences,
    holds: impl Fn(&str) -> bool,
) -> BTreeSet<String> {
    let dotted_names = refs
        .bare
        .iter()
        .chain(refs.authored_types.iter())
        .chain(refs.positions.undotted.iter())
        .filter(|name| name.contains('.'))
        .map(|name| name.split('.').map(str::to_string).collect::<Vec<_>>());
    refs.positions
        .free_chains
        .iter()
        .filter(|chain| !refs.module_declared.contains(&chain[0]))
        .cloned()
        .chain(dotted_names)
        .filter_map(|chain| longest_module_prefix(&chain, &holds))
        .collect()
}

fn longest_module_prefix(chain: &[String], holds: &impl Fn(&str) -> bool) -> Option<String> {
    (2..=chain.len())
        .rev()
        .map(|len| chain[..len].join("."))
        .find(|name| holds(name))
}

/// Module-path -> source-file index over a set of `.dag` source roots.
///
/// Named for what it computes, not its first caller: previously
/// `selection_control_module_index`, homed with the affected-set selection-control suite, while
/// the Class B import-closure gate below already depended on it across that seam. The suite is
/// deleted; the index stays, because which file declares a module is what any import walk needs.
fn dag_module_index(
    roots: &[PathBuf],
) -> Result<std::collections::HashMap<String, Vec<derived_row_roster::AcquiredDag>>, String> {
    let mut index: std::collections::HashMap<String, Vec<derived_row_roster::AcquiredDag>> =
        std::collections::HashMap::new();
    for root in roots {
        if !root.exists() {
            return Err(format!("source root does not exist: {}", root.display()));
        }
        let mut dag_paths = Vec::new();
        collect_dag_files_result(root, &mut dag_paths)?;
        for source in dag_paths {
            let content = source
                .read()
                .map_err(|e| format!("read {}: {e}", source.path().display()))?;
            if let Some(module_path) = extract_module_path(&content) {
                index.entry(module_path).or_default().push(source);
            }
        }
    }
    Ok(index)
}

pub(crate) const CLI_RUN_COMPILE_CLEAN_DIAGNOSTIC_HISTOGRAM_SCAFFOLD_MARKER: &str =
    "cli_run_compile_clean_diagnostic_histogram";

// DELETE WHEN dissolved: UnlistedImportBindingSource and its classifier support binding observations.
// Receipt: the marker const below is itself the receipt -- present until deletion, gone with the
// scaffold (a count receipt over the marker STRING counts this comment and the marker test too,
// so the count form can never read what it claims).
// namespace-only lane (docs/plans/namespace-resolution-design.md).
pub(crate) const CLI_RUN_COMPILE_CLEAN_UNLISTED_IMPORT_CENSUS_SCAFFOLD_MARKER: &str =
    "cli_run_compile_clean_unlisted_import_census";


#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnlistedImportBindingSource {
    ListedImport,
    PoolCoincidence,
    DefinerResolvable,
    AmbiguousLeaf,
}

impl UnlistedImportBindingSource {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::ListedImport => "listed-import",
            Self::PoolCoincidence => "pool-coincidence",
            Self::DefinerResolvable => "definer-resolvable",
            Self::AmbiguousLeaf => "ambiguous-leaf",
        }
    }
}

fn import_module_paths_for_typed_module(tm: &Rc<TypedModule>) -> HashSet<String> {
    use crate::v1_std_core::module_imports;
    module_imports(tm.module.clone())
        .iter()
        .map(|imp: &Rc<Node>| imp.name.clone())
        .collect()
}

enum DefinerLookup {
    Definer(String),
    AmbiguousLeaf,
    Unresolved,
}

fn definer_lookup_for_name(graph: &ResolvedGraph, name: &str) -> DefinerLookup {
    if let Some(info) = graph.item_registry.get(name) {
        return DefinerLookup::Definer(info.module_name.clone());
    }
    let leaf = name.rsplit('.').next().unwrap_or(name);
    match graph.item_leaf_owner_modules.get(leaf) {
        None => DefinerLookup::Unresolved,
        Some(owner) => match &**owner {
            LeafOwner::LeafAmbiguous => DefinerLookup::AmbiguousLeaf,
            LeafOwner::SingleOwner { module, .. } => DefinerLookup::Definer(module.clone()),
        },
    }
}

fn definer_module_for_name(graph: &ResolvedGraph, name: &str) -> Option<String> {
    match definer_lookup_for_name(graph, name) {
        DefinerLookup::Definer(m) => Some(m),
        DefinerLookup::AmbiguousLeaf => None,
        DefinerLookup::Unresolved => None,
    }
}

fn symbol_resolves_for_name(graph: &ResolvedGraph, name: &str) -> bool {
    !matches!(
        definer_lookup_for_name(graph, name),
        DefinerLookup::Unresolved
    )
}

pub fn classify_unlisted_import_binding_source(
    graph: &ResolvedGraph,
    referencing_module: &str,
    referenced_name: &str,
) -> (UnlistedImportBindingSource, Option<String>) {
    let lookup = definer_lookup_for_name(graph, referenced_name);
    if matches!(lookup, DefinerLookup::AmbiguousLeaf) {
        return (UnlistedImportBindingSource::AmbiguousLeaf, None);
    }
    let definer = definer_module_for_name(graph, referenced_name);
    let tm = graph
        .modules
        .iter()
        .find(|m| m.type_env.module_path == referencing_module);
    let imports: HashSet<String> = tm
        .map(import_module_paths_for_typed_module)
        .unwrap_or_default();
    if let Some(ref def_mod) = definer {
        if imports.contains(def_mod) {
            return (UnlistedImportBindingSource::ListedImport, definer);
        }
    }
    if referenced_name.contains('.') {
        return (UnlistedImportBindingSource::DefinerResolvable, definer);
    }
    (UnlistedImportBindingSource::PoolCoincidence, definer)
}

fn truncate_histogram_label(s: &str, max: usize) -> String {
    if s.len() <= max {
        s.to_string()
    } else {
        let ellipsis = '…';
        let budget = max.saturating_sub(ellipsis.len_utf8());
        let end = s
            .char_indices()
            .map(|(i, c)| i + c.len_utf8())
            .take_while(|&end| end <= budget)
            .last()
            .unwrap_or(0);
        format!("{s_prefix}{ellipsis}", s_prefix = &s[..end])
    }
}

fn workspace_relative_repo_path(path: &str) -> String {
    let norm = path.strip_prefix("./").unwrap_or(path).replace('\\', "/");
    let p = Path::new(&norm);
    if p.is_absolute() {
        repo_relative_path_normalized(p)
    } else {
        norm
    }
}

fn workspace_relative_entry_path(path: &str) -> String {
    let norm = path.strip_prefix("./").unwrap_or(path).replace('\\', "/");
    let p = Path::new(&norm);
    if p.is_relative() {
        return norm;
    }
    if let Ok(rel) = repo_relative_path(p) {
        return rel;
    }
    if let Ok(stripped) = p.strip_prefix(workspace_root()) {
        return stripped.to_string_lossy().replace('\\', "/");
    }
    norm
}

pub(crate) fn next_facts_build_id() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[derive(Clone)]
pub struct ModuleGraphFactsLive {
    pub(crate) build_id: u64,
    pub(crate) nodes: Vec<ModuleDeclarationFactRaw>,
    pub(crate) adjacency: HashMap<String, Vec<String>>,
    pub(crate) declared_paths: HashSet<String>,
    pub(crate) selection: Rc<ReferenceSelectionTier>,
    pub(crate) path_to_module: HashMap<String, String>,
    pub(crate) read_refusals: Vec<(String, String)>,
}

#[cfg(test)]
static MODULE_GRAPH_FACTS_BUILD_COUNT: std::sync::atomic::AtomicUsize =
    std::sync::atomic::AtomicUsize::new(0);

#[cfg(test)]
pub(crate) fn reset_module_graph_facts_build_count_for_test() {
    MODULE_GRAPH_FACTS_BUILD_COUNT.store(0, std::sync::atomic::Ordering::SeqCst);
}

#[cfg(test)]
pub(crate) fn module_graph_facts_build_count_for_test() -> usize {
    MODULE_GRAPH_FACTS_BUILD_COUNT.load(std::sync::atomic::Ordering::SeqCst)
}

#[cfg(test)]
mod shared_cache_collision_guard_tests {
    use super::check_module_source_identity_map;

    #[test]
    fn source_identity_flags_coresidence_collision_but_allows_reexport() {
        let mut reg = std::collections::HashMap::new();
        assert!(check_module_source_identity_map(&mut reg, "std.foo", "dag/std/foo.dag").is_ok());
        assert!(check_module_source_identity_map(&mut reg, "std.foo", "dag/std/foo.dag").is_ok());
        assert!(check_module_source_identity_map(&mut reg, "std.bar", "dag/std/bar.dag").is_ok());
        let err = check_module_source_identity_map(&mut reg, "std.foo", "src/v2/std/foo.dag")
            .expect_err("a colliding module name from a second file must fail closed");
        assert!(
            err.contains("co-residence collision") && err.contains("std.foo"),
            "collision error must name the module and the seam: {err}"
        );
    }
}

thread_local! {
    static MODULE_PATH_INDEX_CACHE: RefCell<HashMap<String, HashMap<String, String>>> =
        RefCell::new(HashMap::new());
}

thread_local! {
    static MODULE_GRAPH_FACTS_CACHE: RefCell<HashMap<String, ModuleGraphFactsLive>> =
        RefCell::new(HashMap::new());
}

impl ModuleGraphFactsLive {
    pub fn declared_repo_paths(&self) -> HashSet<String> {
        self.declared_paths.clone()
    }

    pub(crate) fn declares_repo_path(&self, rel: &str) -> bool {
        self.declared_paths.contains(rel)
    }

    pub(crate) fn reference_only_direct_import_paths(
        &self,
        importer_repo_path: &str,
    ) -> Vec<String> {
        let import_targets: HashSet<&str> = self
            .adjacency
            .get(importer_repo_path)
            .into_iter()
            .flatten()
            .map(|s| s.as_str())
            .collect();
        let mut out: Vec<String> = self
            .selection
            .strict_reference_targets(importer_repo_path)
            .into_iter()
            .filter(|p| !import_targets.contains(p.as_str()))
            .collect();
        out.sort();
        out.dedup();
        out
    }
}

/// The closure-node definition SHARED by the falsifier/floor calibration emission and the
/// space-lens memory predictor (THIS function is the single authority — the predictor binds to
/// it, never re-derives; predictor design in flight on PR #6442, landed parent-lane authority
/// docs/plans/input-envelope-roadmap.md
/// (admission)): the deduped transitive import-closure of every roster row plus the given
/// prefix-context entries, counted at authored-module-name grain via the LOADER's both-closure
/// source set (`load_sources_for_entry_with_pool`) — the exact set
/// `resolve_entry_with_parse_cache` starts from — so equality with the post-resolve union
/// (`collect_typed_module_names` over what resolve loaded) holds by construction WITHOUT
/// resolving: no parse, no typecheck, nothing installed into `resolved_graph_memo`. The #6938
/// form ran the full `resolve_entry_with_index` per entry, so every floor
/// run resolved the ENTIRE roster on the width-1 pump thread and retained every resolved graph
/// in the uncapped memo (~17 GB scoped runs became ~38 GB whole-corpus retention — the
/// 2026-07-21 exit-137 floor kills).
fn collect_both_closure_module_names_for_entry(
    index: &MultiEntryIndex,
    entry_path: &str,
    out: &mut HashSet<String>,
) -> Result<(), String> {
    for source in load_sources_for_entry_with_pool(index, entry_path)? {
        match extract_module_path(&source.content) {
            Some(name) => {
                out.insert(name);
            }
            None => {
                return Err(format!(
                    "calibration closure: source '{}' in entry '{}' closure declares no \
                     module header — the loader-grain module-name count cannot include it \
                     (fail-closed; a headerless source in the pool is an indexing defect)",
                    source.path, entry_path
                ));
            }
        }
    }
    Ok(())
}

fn resolve_transitively_bfs_legacy(
    entry_sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    index: &ModuleSourceIndex,
    mut seen: HashMap<String, Rc<v1_compiler_compile::SourceFile>>,
) -> Vec<Rc<v1_compiler_compile::SourceFile>> {
    let mut queue = entry_sources;
    while let Some(source) = queue.pop() {
        for module_path in extract_import_paths(&source.content) {
            if seen.contains_key(&module_path) {
                continue;
            }
            if let Some(imported) = index.get(&module_path) {
                seen.insert(module_path, imported.clone());
                queue.push(imported.clone());
            }
        }
    }
    let mut result: Vec<_> = seen.into_iter().map(|(_, v)| v).collect();
    result.sort_by(|a, b| a.path.cmp(&b.path));
    result
}

fn resolve_transitively(
    entry_sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    index: &ModuleSourceIndex,
    facts: &ModuleGraphFactsLive,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let mut path_lookup = path_to_source_lookup(index);
    for entry in &entry_sources {
        let rel = workspace_relative_entry_path(&entry.path);
        path_lookup.entry(rel).or_insert_with(|| entry.clone());
        path_lookup
            .entry(entry.path.clone())
            .or_insert_with(|| entry.clone());
    }

    let mut all_paths: BTreeSet<String> = BTreeSet::new();
    for entry in &entry_sources {
        let entry_rel = workspace_relative_entry_path(&entry.path);
        if !facts.declares_repo_path(&entry_rel) {
            return Err(format!(
                "import_closure_live: entry '{entry_rel}' has no provenance in the \
                 module-graph facts pool (outside every source root, or missing a \
                 module declaration), so its import closure cannot be derived \
                 (fail-closed); pass a --source-root that covers the entry — the \
                 module universe is workspace-anchored"
            ));
        }
        for path in import_closure_live_paths_with_facts(&entry_rel, facts) {
            all_paths.insert(workspace_relative_repo_path(&path));
        }
    }

    let mut result = Vec::with_capacity(all_paths.len());
    for path in all_paths {
        let sf = path_lookup.get(&path).cloned().ok_or_else(|| {
            format!(
                "import_closure_live: closure path '{path}' has no provenance in module index (fail-closed)"
            )
        })?;
        result.push(sf);
    }
    result.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(result)
}

pub fn required_v2_emission_entries() -> Vec<String> {
    static ENTRIES: OnceLock<Vec<String>> = OnceLock::new();
    ENTRIES
        .get_or_init(|| {
            string_list_data_from_ci_layer_roots_source(
                ci_layer_roots_authority_content(),
                REQUIRED_V2_EMISSION_ENTRIES_DATA_NAME,
            )
        })
        .clone()
}

#[derive(Debug, Clone)]
pub enum CompileDisposition {
    Completed { emitted_count: usize },
    Refused { phase: String, cause: String },
    NotExecuted {
        earlier_phase: String,
        cause: String,
    },
}

impl CompileDisposition {
    pub fn tag(&self) -> &'static str {
        match self {
            CompileDisposition::Completed { .. } => "EmissionCompleted",
            CompileDisposition::Refused { .. } => "EmissionRefused",
            CompileDisposition::NotExecuted { .. } => "EmissionNotExecuted",
        }
    }

    pub fn is_completed(&self) -> bool {
        matches!(self, CompileDisposition::Completed { .. })
    }
}

#[derive(Debug, Clone)]
pub struct TargetEmission {
    pub target_name: String,
    pub result: Rc<v1_compiler_compile::PipelineResult>,
}

#[derive(Debug, Clone)]
pub struct CompileRun {
    pub subject: CompileSubject,
    pub closure_modules: usize,
    pub closure_source_bytes: u64,
    pub blocking_diagnostics: usize,
    pub advisory_diagnostics: usize,
    pub wall_ms: u128,
    pub disposition: CompileDisposition,
    pub emissions: Vec<TargetEmission>,
}

impl CompileRun {
    pub fn measurement_line(&self, prefix: &str) -> String {
        format!(
            "{prefix}: {} subject={} closure={} emitted={} blocking={} advisory={} wall_ms={}",
            self.disposition.tag(),
            self.subject.receipt(),
            self.closure_modules,
            match &self.disposition {
                CompileDisposition::Completed { emitted_count } => emitted_count.to_string(),
                CompileDisposition::Refused { .. } if self.emissions.is_empty() =>
                    "n/a".to_string(),
                CompileDisposition::Refused { .. } => self
                    .emissions
                    .iter()
                    .map(|emission| emission.result.files.len())
                    .sum::<usize>()
                    .to_string(),
                CompileDisposition::NotExecuted { .. } => "n/a".to_string(),
            },
            match self.disposition {
                CompileDisposition::NotExecuted { .. } => "n/a".to_string(),
                _ => self.blocking_diagnostics.to_string(),
            },
            match self.disposition {
                CompileDisposition::NotExecuted { .. } => "n/a".to_string(),
                _ => self.advisory_diagnostics.to_string(),
            },
            self.wall_ms,
        )
    }
}

#[cfg(test)]
mod entry_admission_tests {
    use super::*;

    fn ws(rel: &str) -> String {
        workspace_root().join(rel).to_string_lossy().to_string()
    }

    fn cause_of(run: &CompileRun) -> (String, String) {
        match &run.disposition {
            CompileDisposition::NotExecuted {
                earlier_phase,
                cause,
            } => (earlier_phase.clone(), cause.clone()),
            other => panic!("expected NotExecuted, got {other:?}"),
        }
    }

    #[test]
    fn an_entry_outside_the_workspace_root_refuses_instead_of_panicking() {
        let outside = std::env::temp_dir().join(format!(
            "gunbc_entry_admission_probe_{}.dag",
            std::process::id()
        ));
        std::fs::write(
            &outside,
            "module probe
",
        )
        .expect("fixture write");
        let run = compile_entry_emission(
            &["dag".to_string()],
            outside.to_str().expect("utf8 fixture path"),
            false,
            crate::v1_compiler_artifact::RenderTarget::Rust,
            // Pre-emission admission refusal: never reaches rendering; states the form explicitly.
            crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
        );
        let (phase, cause) = cause_of(&run);
        assert_eq!(phase, "entry-admission");
        assert!(
            cause.contains("outside the workspace root"),
            "the refusal must say WHY, not merely that it refused: {cause}"
        );
        assert!(
            cause.contains(&process_workspace_root().display().to_string()),
            "the refusal must name the root it resolved, or it is unactionable: {cause}"
        );
        let _ = std::fs::remove_file(&outside);
    }

    #[test]
    fn the_entry_predicate_anchors_on_the_process_root_only() {
        let outside = std::env::temp_dir().join(format!(
            "gunbc_entry_predicate_probe_{}.dag",
            std::process::id()
        ));
        std::fs::write(&outside, "module probe\n").expect("fixture write");
        assert!(
            repo_relative_path(&outside).is_err(),
            "the process-root anchor must refuse a path outside the repository"
        );
        assert!(
            repo_relative_path(&process_workspace_root().join("dag")).is_ok(),
            "and must admit one inside it, or it refuses everything"
        );
        let _ = std::fs::remove_file(&outside);
    }

    #[test]
    fn a_missing_source_root_refuses_at_source_discovery_instead_of_panicking() {
        let run = compile_emission(&CompileRequest {
            subject: CompileSubject::Entry(ws("fixtures/v2_emission_gate/green/subject.dag")),
            root_demand: RootDemandDeclaration::default(),
            source_roots: vec![ws("fixtures/definitely-not-a-real-root")],
            primary_precedence: true,
            render_targets: vec![crate::v1_compiler_artifact::RenderTarget::Rust],
            output_form: crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
        });
        let (phase, cause) = match &run.disposition {
            CompileDisposition::NotExecuted {
                earlier_phase,
                cause,
            } => (earlier_phase.clone(), cause.clone()),
            other => panic!("expected NotExecuted, got {other:?}"),
        };
        assert_eq!(phase, "source-discovery", "cause: {cause}");
        assert!(
            cause.contains("source root does not exist"),
            "the refusal must name the condition, not merely fail: {cause}"
        );
    }

    #[test]
    fn a_file_named_as_a_source_root_refuses_and_says_it_is_not_a_directory() {
        let run = compile_emission(&CompileRequest {
            subject: CompileSubject::Entry(ws("fixtures/v2_emission_gate/green/subject.dag")),
            root_demand: RootDemandDeclaration::default(),
            source_roots: vec![ws("fixtures/v2_emission_gate/green/subject.dag")],
            primary_precedence: true,
            render_targets: vec![crate::v1_compiler_artifact::RenderTarget::Rust],
            output_form: crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
        });
        let (phase, cause) = match &run.disposition {
            CompileDisposition::NotExecuted {
                earlier_phase,
                cause,
            } => (earlier_phase.clone(), cause.clone()),
            other => panic!("expected NotExecuted, got {other:?}"),
        };
        assert_eq!(phase, "source-discovery", "cause: {cause}");
        assert!(
            cause.contains("not a directory"),
            "a file root must be distinguished from a missing one: {cause}"
        );
    }

    #[test]
    fn a_request_naming_no_target_refuses_before_it_resolves() {
        let run = compile_emission(&CompileRequest {
            subject: CompileSubject::Entry(ws("fixtures/v2_emission_gate/green/subject.dag")),
            root_demand: RootDemandDeclaration::default(),
            source_roots: vec![ws("fixtures/v2_emission_gate/green")],
            primary_precedence: true,
            render_targets: Vec::new(),
            output_form: crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
        });
        let (phase, cause) = cause_of(&run);
        assert_eq!(phase, "target-admission");
        assert!(
            cause.contains("names no render target"),
            "the refusal must say what was missing: {cause}"
        );
    }

    #[test]
    fn the_scope_receipt_marks_the_entry_arm_and_only_the_entry_arm() {
        let entry = CompileSubject::Entry("dag/std/logic.dag".to_string()).scope_receipt();
        assert!(
            entry.render().contains(EMIT_ENTRY_SCOPE_MARKER),
            "the entry arm must carry the marker the .dag decoder matches on: {}",
            entry.render()
        );
        assert!(
            entry.render().contains("dag/std/logic.dag"),
            "and must name the entry it measured: {}",
            entry.render()
        );
        let root = CompileSubject::PrimaryRoot("src/v2".to_string()).scope_receipt();
        assert!(
            !root.render().contains(EMIT_ENTRY_SCOPE_MARKER),
            "a whole-root compile must NOT claim an entry-scoped closure: {}",
            root.render()
        );
        assert!(
            root.render().contains("src/v2"),
            "but must still state what it measured: {}",
            root.render()
        );
    }

    #[test]
    fn a_duplicate_target_refuses_before_the_subject_is_even_read() {
        let run = compile_emission(&CompileRequest {
            subject: CompileSubject::Entry("dag/definitely_not_a_real_entry_file.dag".to_string()),
            root_demand: RootDemandDeclaration::default(),
            source_roots: vec!["dag".to_string()],
            primary_precedence: false,
            render_targets: vec![
                crate::v1_compiler_artifact::RenderTarget::Rust,
                crate::v1_compiler_artifact::RenderTarget::Rust,
            ],
            output_form: crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
        });
        let (phase, cause) = cause_of(&run);
        assert_eq!(
            phase, "target-admission",
            "a duplicate target must refuse before subject discovery, not after"
        );
        assert!(
            cause.contains("rust") && cause.contains("more than once"),
            "the refusal must name the duplicated target: {cause}"
        );
    }

    #[test]
    fn a_missing_entry_keeps_its_own_distinct_refusal() {
        let run = compile_entry_emission(
            &["dag".to_string()],
            "dag/definitely_not_a_real_entry_file.dag",
            false,
            crate::v1_compiler_artifact::RenderTarget::Rust,
            // Pre-emission entry-read refusal: never reaches rendering; states the form explicitly.
            crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
        );
        let (phase, cause) = cause_of(&run);
        assert_eq!(
            phase, "entry-read",
            "an absent file and a file outside the root are different facts"
        );
        assert!(cause.contains("does not exist"), "{cause}");
    }

    #[test]
    fn a_dependency_root_in_another_tree_refuses_at_root_admission() {
        let outside = std::env::temp_dir().join(format!(
            "gunbc_dependency_root_admission_probe_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&outside).expect("fixture dir");
        std::fs::write(outside.join("probe.dag"), "module probe\n").expect("fixture write");
        let outside_root = outside.to_string_lossy().into_owned();
        let run = compile_entry_emission(
            &["dag".to_string(), outside_root.clone()],
            &ws("fixtures/v2_emission_gate/green/subject.dag"),
            false,
            crate::v1_compiler_artifact::RenderTarget::Rust,
            // Pre-emission root-admission refusal: never reaches rendering; states the form explicitly.
            crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
        );
        let _ = std::fs::remove_dir_all(&outside);
        let (phase, cause) = cause_of(&run);
        assert_eq!(phase, "root-admission", "cause: {cause}");
        assert!(
            cause.contains(&outside_root)
                && cause.contains(&process_workspace_root().display().to_string()),
            "the refusal must name the root and the workspace root: {cause}"
        );
    }
}

#[cfg(test)]
mod run_route_path_admission_tests {
    use super::*;

    fn outside_tree(tag: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "gunbc_run_route_admission_{tag}_{}",
            std::process::id()
        ));
        std::fs::create_dir_all(&dir).expect("fixture dir");
        std::fs::write(
            dir.join("probe.dag"),
            "module run_route_admission_probe\n\nfn probe() -> Bool {\n  true\n}\n",
        )
        .expect("fixture write");
        dir
    }

    fn refusal_of(source_roots: &[String], entry: &str) -> String {
        match load_entry_for_functions(
            source_roots,
            entry,
            &["probe"],
            v1_interpreter::ExecutionMode::Hermetic,
            None,
        ) {
            Ok(_) => panic!("a path in another tree must not load"),
            Err(cause) => cause.to_string(),
        }
    }

    #[test]
    fn the_run_route_refuses_a_root_and_an_entry_in_another_tree_instead_of_panicking() {
        let outside = outside_tree("root");
        let root = outside.to_string_lossy().into_owned();
        let entry = outside.join("probe.dag").to_string_lossy().into_owned();
        let workspace = process_workspace_root().display().to_string();

        let by_root = refusal_of(&["dag".to_string(), root.clone()], &entry);
        assert!(
            by_root.starts_with(&format!(
                "--source-root {root} is outside the workspace root"
            )) && by_root.contains(&workspace),
            "the root must be refused by name, against the root it was measured from: {by_root}"
        );

        let by_entry = refusal_of(&["dag".to_string()], &entry);
        let _ = std::fs::remove_dir_all(&outside);
        assert!(
            by_entry.starts_with(&format!("--entry {entry} is outside the workspace root"))
                && by_entry.contains(&workspace),
            "the entry must be refused by name: {by_entry}"
        );
    }

    #[test]
    fn source_root_admission_holds_absolute_roots_to_the_bound_root() {
        let base = process_workspace_root();
        let outside = outside_tree("bind");
        let root = outside.to_string_lossy().into_owned();
        let refused = source_roots_admitted_under(&base, &["dag".to_string(), root.clone()])
            .expect_err("an absolute root in another tree must refuse at the bind");
        let _ = std::fs::remove_dir_all(&outside);
        assert!(
            refused.starts_with(&format!(
                "--source-root {root} is outside the workspace root"
            )),
            "{refused}"
        );
        let in_tree = base.join("dag").to_string_lossy().into_owned();
        source_roots_admitted_under(&base, &[in_tree, "src/v2".to_string()])
            .expect("an absolute root under the bound root admits");
        assert!(
            absolute_argument_outside_workspace(&base, "--entry", "dag/x.dag").is_none(),
            "a relative entry is keyed against the root it is joined to, not judged here"
        );
    }
}

pub struct PrimaryRootSubjectRefusal {
    pub phase: &'static str,
    pub cause: String,
}

pub fn primary_root_subject_closure(
    index: &MultiEntryIndex,
    root: &str,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, PrimaryRootSubjectRefusal> {
    let root_prefix = workspace_relative_entry_path(root);
    let mut seen: HashMap<String, Rc<v1_compiler_compile::SourceFile>> = HashMap::new();
    let mut entry_sources: Vec<Rc<v1_compiler_compile::SourceFile>> = Vec::new();
    for (module_path, source) in index.source_files.iter() {
        let rel = workspace_relative_entry_path(&source.path);
        if rel == root_prefix || rel.starts_with(&format!("{root_prefix}/")) {
            seen.insert(module_path.clone(), source.clone());
            entry_sources.push(source.clone());
        }
    }
    let moduleless = match moduleless_dag_entry_paths_under_root(&root_prefix) {
        Ok(paths) => paths,
        Err(cause) => {
            return Err(PrimaryRootSubjectRefusal {
                phase: "subject-read",
                cause,
            })
        }
    };
    report_moduleless_dag_entry_skips(&moduleless);
    if entry_sources.is_empty() {
        return Err(PrimaryRootSubjectRefusal {
            phase: "subject-discovery",
            cause: format!(
                "no indexed module has a source file under the primary root '{root}' \
                 -- the compile has no subject (pass a --source-root that covers it)"
            ),
        });
    }
    entry_sources.sort_by(|a, b| a.path.cmp(&b.path));
    let import_closure = resolve_transitively_bfs_legacy(entry_sources, &index.source_files, seen);
    extend_sources_to_both_closure_fixpoint(import_closure, index).map_err(|e| {
        PrimaryRootSubjectRefusal {
            phase: "closure-load",
            cause: format!("reference-derived closure load failed: {e}"),
        }
    })
}

fn compile_not_executed(
    subject: &CompileSubject,
    started: std::time::Instant,
    earlier_phase: &str,
    cause: String,
) -> CompileRun {
    CompileRun {
        subject: subject.clone(),
        closure_modules: 0,
        closure_source_bytes: 0,
        blocking_diagnostics: 0,
        advisory_diagnostics: 0,
        wall_ms: started.elapsed().as_millis(),
        disposition: CompileDisposition::NotExecuted {
            earlier_phase: earlier_phase.to_string(),
            cause,
        },
        emissions: Vec::new(),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileSubject {
    Entry(String),
    PrimaryRoot(String),
}

pub const EMIT_ENTRY_SCOPE_MARKER: &str = "reference-derived closure";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileScopeReceipt {
    EntryReferenceClosure { entry: String },
    PrimaryRootPopulation { root: String },
}

impl CompileScopeReceipt {
    pub fn render(&self) -> String {
        match self {
            CompileScopeReceipt::EntryReferenceClosure { entry } => {
                format!("{EMIT_ENTRY_SCOPE_MARKER} entry={entry}")
            }
            CompileScopeReceipt::PrimaryRootPopulation { root } => {
                format!("primary-root population root={root}")
            }
        }
    }
}

impl CompileSubject {
    pub fn population_root(&self) -> Option<&str> {
        match self {
            CompileSubject::Entry(_) => None,
            CompileSubject::PrimaryRoot(root) => Some(root.as_str()),
        }
    }

    pub fn scope_receipt(&self) -> CompileScopeReceipt {
        match self {
            CompileSubject::Entry(path) => CompileScopeReceipt::EntryReferenceClosure {
                entry: path.clone(),
            },
            CompileSubject::PrimaryRoot(root) => {
                CompileScopeReceipt::PrimaryRootPopulation { root: root.clone() }
            }
        }
    }

    pub fn label(&self) -> String {
        match self {
            CompileSubject::Entry(path) => path.clone(),
            CompileSubject::PrimaryRoot(root) => format!("{root} (whole root)"),
        }
    }

    pub fn receipt(&self) -> String {
        match self {
            CompileSubject::Entry(path) => format!("entry:{path}"),
            CompileSubject::PrimaryRoot(root) => format!("primary-root:{root}"),
        }
    }
}

#[derive(Debug, Clone)]
pub struct CompileRequest {
    pub subject: CompileSubject,
    pub root_demand: RootDemandDeclaration,
    pub source_roots: Vec<String>,
    pub primary_precedence: bool,
    pub render_targets: Vec<crate::v1_compiler_artifact::RenderTarget>,
    /// WHICH FINAL ARTIFACT THIS RUN CONSTRUCTS, and a STATED request, never a default a caller
    /// silently inherits (gunbc.design_argument::declared_intent). The single-package routes that read the
    /// emission as a whole population -- `compile_entry_emission`, the required-v2-emission phase, and the
    /// refusal tests -- say `StandaloneAssembly`, which renders the crate root and population manifest
    /// they read. The partitioned-workspace route -- the two native entries, emitted and built through
    /// `write_probe_crate` and `cli_run::emitted_crate_workspace_host` `write_emitted_workspace` -- says
    /// `WorkspaceFinalFiles`, where v1.compiler.emitted_workspace emitted_file_placement supersedes both
    /// bodies by path, so the emitter does not render them (gunbc.recurring_failure_mode
    /// a_producer_renders_an_output_its_consumer_discards). A request naming no form is not constructible:
    /// the field has no default and every literal and constructor supplies it.
    pub output_form: crate::v1_compiler_artifact::RustEmitOutputForm,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct RootDemandDeclaration {
    pub repository: Option<String>,
    pub measured_root_demands: Option<String>,
}

impl CompileRequest {
    fn entry(
        source_roots: &[String],
        entry_path: &str,
        primary_precedence: bool,
        render_target: crate::v1_compiler_artifact::RenderTarget,
        output_form: crate::v1_compiler_artifact::RustEmitOutputForm,
    ) -> Self {
        CompileRequest {
            subject: CompileSubject::Entry(entry_path.to_string()),
            root_demand: RootDemandDeclaration::default(),
            source_roots: source_roots.to_vec(),
            primary_precedence,
            render_targets: vec![render_target],
            output_form,
        }
    }

    fn names_at_least_one_target(&self) -> Result<(), String> {
        if self.render_targets.is_empty() {
            return Err(
                "the request names no render target -- a resolution with nothing to emit is a \
                 run that never reached emission, not an empty compile"
                    .to_string(),
            );
        }
        Ok(())
    }

    fn names_each_target_at_most_once(&self) -> Result<(), String> {
        for (index, target) in self.render_targets.iter().enumerate() {
            if self.render_targets[..index].contains(target) {
                return Err(format!(
                    "render target {} is named more than once -- each target's emission is \
                     written to a directory derived from the target, so the second would \
                     overwrite the first while the run reported both as completed",
                    render_target_name(target)
                ));
            }
        }
        Ok(())
    }

    fn primary_root_agrees_with_precedence(&self) -> Result<(), String> {
        match self.subject.population_root() {
            None => Ok(()),
            Some(root) => match self.source_roots.first() {
                Some(first) if first == root => Ok(()),
                Some(first) => Err(format!(
                    "subject is primary-root:{root} but the first --source-root is {first}, \
                     which is the root that takes precedence in the module index -- the \
                     request names one program and would compile another (order the roots so \
                     {root} comes first, or name {first} as the subject)"
                )),
                None => Err(format!(
                    "subject is primary-root:{root} but no --source-root was supplied, so \
                     there is no module index to compile it from"
                )),
            },
        }
    }
}


pub fn render_target_name(target: &crate::v1_compiler_artifact::RenderTarget) -> String {
    match target {
        crate::v1_compiler_artifact::RenderTarget::Rust => "rust",
        crate::v1_compiler_artifact::RenderTarget::Python => "python",
        crate::v1_compiler_artifact::RenderTarget::Go => "go",
        crate::v1_compiler_artifact::RenderTarget::Dag => "dag",
    }
    .to_string()
}

pub fn compile_entry_emission(
    source_roots: &[String],
    entry_path: &str,
    primary_precedence: bool,
    render_target: crate::v1_compiler_artifact::RenderTarget,
    // THE OUTPUT DEMAND IS THE CALLER'S, NOT THE PRODUCER'S. This one transaction serves both a
    // consumer that DROPS the tree and reads only the disposition (required-v2-emission) and consumers
    // that REALIZE the emission as a partitioned workspace (the emitted-crate-workspace route, the
    // generated candidate). A producer that picked one form for all of them renders bodies its
    // workspace-writing consumers discard -- gunbc.recurring_failure_mode
    // a_producer_renders_an_output_its_consumer_discards. So the form is a stated request
    // (gunbc.design_argument::declared_intent), passed in by each caller by what it does with the tree.
    output_form: crate::v1_compiler_artifact::RustEmitOutputForm,
) -> CompileRun {
    compile_emission(&CompileRequest::entry(
        source_roots,
        entry_path,
        primary_precedence,
        render_target,
        output_form,
    ))
}

pub fn compile_emission(request: &CompileRequest) -> CompileRun {
    compile_emission_over(request, IndexResidency::SharedProcessPool)
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexResidency {
    SharedProcessPool,
    OwnedByThisCompile,
}

pub fn compile_emission_over(request: &CompileRequest, residency: IndexResidency) -> CompileRun {
    match emission::prepare(request, residency) {
        Ok(prepared) => prepared.emit(),
        Err(stopped) => stopped.into_run(),
    }
}

pub fn run_required_v2_emission(source_roots: &[String]) -> Result<Vec<CompileRun>, String> {
    let entries = required_v2_emission_entries();
    if entries.is_empty() {
        return Err(
            "gunbc.ci.ci_layer_roots required_v2_emission_entries is empty — the phase has no subject"
                .to_string(),
        );
    }
    Ok(entries
        .iter()
        .map(|entry| {
            compile_entry_emission(
                source_roots,
                entry,
                true,
                crate::v1_compiler_artifact::RenderTarget::Rust,
                // This phase DROPS the emitted tree and reads only the disposition ("did the entry
                // compile and emit"), so the crate root / population manifest are not consumed here as
                // workspace files; it keeps the standalone form and no workspace writer is fed.
                crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
            )
        })
        .collect())
}

fn load_declared_import_closure_sources(
    index: &MultiEntryIndex,
    entry_path: &str,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let entry_source = entry_source_from_index_or_disk(&index.source_files, entry_path)?;
    let rel_path = entry_source.path.clone();
    let mut sources = resolve_transitively(
        vec![entry_source.clone()],
        &index.source_files,
        &index.module_graph_facts,
    )?;
    if !sources
        .iter()
        .any(|s| s.path == rel_path || same_canonical_file(&s.path, &rel_path))
    {
        sources.push(entry_source);
    }
    sources.sort_by(|a, b| a.path.cmp(&b.path));
    sources.dedup_by(|a, b| a.path == b.path);
    Ok(sources)
}

/// Pool-scoped variant: builds the module index from `pool_roots` but compiles only
/// the entry's declared import-edge closure. Use a tmp-root overlay (primary-precedence
/// root[0]) when simulating a stripped entry so pool membership can affect resolution
/// while the import closure stays entry-only; `entry_content_override` skips the pool
/// entirely and is only for fast isolated negative controls without ambient pressure.
pub fn compile_declared_import_closure_only_with_pool(
    pool_roots: &[String],
    entry_path: &str,
    entry_content_override: Option<&str>,
) -> Result<Rc<v1_compiler_compile::ResolvedPipelineResult>, String> {
    let index = build_multi_entry_index_primary_precedence(pool_roots);
    let sources = if let Some(content) = entry_content_override {
        vec![Rc::new(v1_compiler_compile::SourceFile {
            path: entry_path.to_string(),
            content: content.to_string(),
        })]
    } else {
        load_declared_import_closure_sources(&index, entry_path)?
    };
    Ok(v1_compiler_compile::compile_to_resolved(Rc::new(
        sources.into(),
    )))
}

/// A file's bare-reference candidates for the bare-provider gate, read from the file's FULL
/// parse by the one structural reference walk (`entry_resolve::parsed_file_references` over
/// `collect_node_refs`) -- never from its bytes.
///
/// WHY NOT A SCANNER: a byte scanner has no grammar, so it cannot tell a reference from a
/// keyword-like production head, a label, a field, a record key or a binder. It read every
/// service operation's `response { .. }` block as a bare reference to `response`, and once a
/// top-level `fn response` entered the pool (#12421) every such file refused as an
/// unimported provider or AMBIGUOUS; renaming the fn (#12381, #12542) only moved the
/// collision. Each binder form it learned (`let`, arrow lambdas, pattern leaves, assignment
/// targets) was a second, weaker copy of a production the parser already owns.
struct BareCandidates {
    names: BTreeSet<String>,
    call_position: BTreeSet<String>,
    non_call: BTreeSet<String>,
    dotted_chains: BTreeSet<String>,
    dotted_heads: BTreeSet<String>,
    self_declared: BTreeSet<String>,
}

fn parsed_bare_candidates(
    sf: &Rc<v1_compiler_compile::SourceFile>,
    index: &MultiEntryIndex,
) -> Result<BareCandidates, String> {
    let file_rel = workspace_relative_repo_path(&sf.path);
    parsed_file_references_of(index, sf)
        .map(|refs| bare_candidates_from_references(&refs))
        .map_err(|cause| {
            format!(
            "bare_reference_closure: '{file_rel}' has no readable reference set (cause={cause}); \
             its bare references cannot be judged (fail-closed)"
            )
        })
}

fn parsed_file_references_of(
    index: &MultiEntryIndex,
    sf: &Rc<v1_compiler_compile::SourceFile>,
) -> Result<Rc<entry_resolve::ParsedFileReferences>, String> {
    let file = workspace_relative_repo_path(&sf.path);
    if let Some(hit) = index.parsed_references.borrow().get(&file) {
        return hit.clone();
    }
    #[cfg(test)]
    if let Some(base) = scratch_underlay_if_proven(index)? {
        if let Some(hit) = base.parsed_references.borrow().get(&file) {
            return hit.clone();
        }
    }
    let module_names = pool_module_names(index);
    let self_module = extract_module_path(&sf.content).unwrap_or_default();
    let reading = if let Some(parsed) = index.acquired_syntax.get(&sf.path) {
        parsed.references(&self_module, &module_names)
    } else {
        index
            .reference_reading_parses
            .set(index.reference_reading_parses.get() + 1);
        entry_resolve::parsed_file_references(&sf.path, &sf.content, &self_module, &module_names)
            .map(Rc::new)
    };
    index
        .parsed_references
        .borrow_mut()
        .insert(file, reading.clone());
    reading
}

pub(crate) fn reference_reading_parse_control(
    index: &MultiEntryIndex,
) -> Result<(usize, usize), String> {
    let files = index.parsed_references.borrow().len();
    let parses = index.reference_reading_parses.get();
    let expected = if index.acquired_syntax.is_empty() {
        files
    } else {
        0
    };
    if parses != expected {
        return Err(format!(
            "ReferenceReadingReparsed: {parses} full parses for {files} files on index generation {} \
             -- a file's reference reading was parsed more than once",
            index.generation
        ));
    }
    Ok((files, parses))
}

fn pool_module_names(index: &MultiEntryIndex) -> Rc<HashSet<String>> {
    index
        .pool_module_names
        .get_or_init(|| Rc::new(index.source_files.keys().cloned().collect()))
        .clone()
}

fn pool_path_lookup(
    index: &MultiEntryIndex,
) -> Rc<HashMap<String, Rc<v1_compiler_compile::SourceFile>>> {
    index
        .pool_path_lookup
        .get_or_init(|| Rc::new(path_to_source_lookup(&index.source_files)))
        .clone()
}

#[cfg(test)]
fn bare_candidates_from_source(
    path: &str,
    content: &str,
    referencing_module: &str,
    module_names: &HashSet<String>,
) -> Result<BareCandidates, String> {
    entry_resolve::parsed_file_references(path, content, referencing_module, module_names)
        .map(|refs| bare_candidates_from_references(&refs))
}

fn bare_candidates_from_references(refs: &entry_resolve::ParsedFileReferences) -> BareCandidates {
    let dotted_chains = refs
        .chains
        .iter()
        .chain(refs.positions.method_chains.iter())
        .map(|chain| chain.join("."))
        .collect();
    let mut names = refs.positions.undotted.clone();
    names.extend(refs.authored_types.iter().cloned());
    let mut non_call = refs.positions.non_call.clone();
    non_call.extend(refs.authored_types.iter().cloned());
    non_call.extend(refs.positions.dotted_heads.iter().cloned());
    BareCandidates {
        names,
        call_position: refs.positions.callees.clone(),
        non_call,
        dotted_chains,
        dotted_heads: refs.positions.dotted_heads.clone(),
        self_declared: refs.self_declared.clone(),
    }
}


#[derive(Clone, Default)]
struct BothClosureEdgeIndex {
    ref_out: HashMap<String, Rc<[Rc<str>]>>,
}

fn extend_sources_via_demanded_edges(
    mut sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    path_lookup: &HashMap<String, Rc<v1_compiler_compile::SourceFile>>,
    mut edges_for: impl FnMut(&Rc<v1_compiler_compile::SourceFile>) -> Result<Vec<String>, String>,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let mut known_paths: HashSet<String> = sources
        .iter()
        .flat_map(|s| [s.path.clone(), workspace_relative_repo_path(&s.path)])
        .collect();
    let mut queue: VecDeque<_> = sources.iter().cloned().collect();
    while let Some(source) = queue.pop_front() {
        let file_rel = workspace_relative_repo_path(&source.path);
        for rel in edges_for(&source)? {
            if known_paths.contains(&rel) {
                continue;
            }
            let Some(dep_sf) = path_lookup.get(&rel).cloned() else {
                return Err(format!(
                    "closure_edge_map: pulled path '{rel}' (from '{file_rel}') has no \
                     provenance in module index (fail-closed)"
                ));
            };
            known_paths.insert(rel);
            known_paths.insert(dep_sf.path.clone());
            sources.push(dep_sf.clone());
            queue.push_back(dep_sf);
        }
    }
    Ok(sources)
}

thread_local! {
    static MODULE_PATH_INTERNER: RefCell<HashMap<Rc<str>, Rc<str>>> =
        RefCell::new(HashMap::new());
}

fn intern_module_path(path: &str) -> Rc<str> {
    MODULE_PATH_INTERNER.with(|table| {
        let mut table = table.borrow_mut();
        if let Some(hit) = table.get(path) {
            return Rc::clone(hit);
        }
        let interned: Rc<str> = Rc::from(path);
        table.insert(Rc::clone(&interned), Rc::clone(&interned));
        interned
    })
}

thread_local! {
    static INTERNED_IMPORT_CLOSURES: RefCell<HashMap<u64, HashMap<Rc<str>, Rc<[Rc<str>]>>>> =
        RefCell::new(HashMap::new());
}

fn interned_import_closure(provider_path: &str, facts: &ModuleGraphFactsLive) -> Rc<[Rc<str>]> {
    INTERNED_IMPORT_CLOSURES.with(|cache| {
        if let Some(hit) = cache
            .borrow()
            .get(&facts.build_id)
            .and_then(|row| row.get(provider_path))
        {
            return Rc::clone(hit);
        }
        let row: Rc<[Rc<str>]> = Rc::from(
            import_closure_live_paths_with_facts(provider_path, facts)
                .into_iter()
                .map(|path| intern_module_path(&workspace_relative_repo_path(&path)))
                .collect::<Vec<Rc<str>>>()
                .into_boxed_slice(),
        );
        let key = Rc::from(provider_path);
        let mut cache = cache.borrow_mut();
        match cache.get_mut(&facts.build_id) {
            Some(by_provider) => {
                by_provider.insert(key, Rc::clone(&row));
            }
            None => {
                let mut by_provider = HashMap::new();
                by_provider.insert(key, Rc::clone(&row));
                cache.insert(facts.build_id, by_provider);
            }
        }
        row
    })
}

/// One resolver, two consumers: admission discards selected providers, and a demanded
/// edge row expands them. Candidate classification remains `closure_bare_disposition`,
/// which consumes `v1.compiler.infer_env::global_bare_chain_candidates`.
fn reference_pull_paths_for_source(
    sf: &Rc<v1_compiler_compile::SourceFile>,
    entry_index: &MultiEntryIndex,
) -> Result<Rc<[Rc<str>]>, String> {
    let index = &entry_index.source_files;
    let facts = &entry_index.module_graph_facts;
    let refs = parsed_file_references_of(entry_index, sf).map_err(|cause| {
        format!(
            "reference_closure: '{}' has no readable reference set (cause={cause}); its \
             module-path references cannot be followed (fail-closed)",
            workspace_relative_repo_path(&sf.path)
        )
    })?;
    let mut pulled: Vec<Rc<str>> = Vec::new();
    let mut pulled_set: HashSet<Rc<str>> = HashSet::new();
    for module_path in module_paths_of_references(&refs, &pool_module_names(entry_index)) {
        let Some(dep) = index.get(&module_path) else {
            continue;
        };
        let dep_rel = workspace_relative_repo_path(&dep.path);
        if !facts.declares_repo_path(&dep_rel) {
            return Err(format!(
                "reference_closure: referenced module '{module_path}' at '{dep_rel}' \
                 has no provenance in the module-graph facts pool (fail-closed)"
            ));
        }
        let expand_started = std::time::Instant::now();
        let expanded = interned_import_closure(&dep_rel, facts);
        resolve_stage_slot_add(|st| {
            st.edge_index_closure_expand += expand_started.elapsed().as_nanos();
            st.edge_index_closure_expand_calls += 1;
        });
        for path in expanded.iter() {
            if pulled_set.insert(Rc::clone(path)) {
                pulled.push(Rc::clone(path));
            }
        }
    }
    Ok(Rc::from(pulled.into_boxed_slice()))
}

/// The one edge memo. It has no runtime invalidation surface today --
/// `MultiEntryIndex.source_files` is fixed once the pool is resolved, so the corpus cannot change
/// under the memo while the process lives, and a proven scratch base is read through
/// `scratch_underlay_if_proven`.
fn edge_index_memo(index: &MultiEntryIndex) -> &RefCell<Option<Rc<BothClosureEdgeIndex>>> {
    &index.both_closure_edges
}

fn build_both_closure_edge_index(
    index: &MultiEntryIndex,
    source: &Rc<v1_compiler_compile::SourceFile>,
) -> Result<Rc<BothClosureEdgeIndex>, String> {
    let file = workspace_relative_repo_path(&source.path);
    let memo = edge_index_memo(index);
    if let Some(hit) = memo.borrow().as_ref() {
        if hit.ref_out.contains_key(&file) {
            return Ok(hit.clone());
        }
    }
    #[cfg(test)]
    if let Some(base) = scratch_underlay_if_proven(index)? {
        if let Some(hit) = edge_index_memo(&base).borrow().as_ref() {
            if hit.ref_out.contains_key(&file) {
                return Ok(hit.clone());
            }
        }
    }
    let ref_started = std::time::Instant::now();
    let ref_paths = reference_pull_paths_for_source(source, index)?;
    resolve_stage_slot_add(|st| st.edge_index_ref_half += ref_started.elapsed().as_nanos());
    let publish_started = std::time::Instant::now();
    let mut slot = memo.borrow_mut();
    let edges = slot.get_or_insert_with(|| {
        resolve_stage_slot_add(|st| st.edge_index_builds += 1);
        Rc::new(BothClosureEdgeIndex::default())
    });
    let row = Rc::make_mut(edges);
    row.ref_out.insert(file.clone(), ref_paths);
    resolve_stage_slot_add(|st| {
        st.edge_index_source_files += 1;
        st.edge_index_publish += publish_started.elapsed().as_nanos();
    });
    Ok(edges.clone())
}

#[cfg(test)]
mod closure_edge_demand_tests {
    use super::*;

    struct Fixture(std::path::PathBuf);

    impl Fixture {
        fn new(files: &[(&str, &str)]) -> Self {
            static NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);
            let root = workspace_root().join("target").join(format!(
                "closure-edge-demand-{}-{}",
                std::process::id(),
                NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed)
            ));
            for (file, contents) in files {
                let path = root.join(file);
                std::fs::create_dir_all(path.parent().unwrap()).unwrap();
                std::fs::write(path, contents).unwrap();
            }
            Self(root)
        }

        fn index(&self) -> MultiEntryIndex {
            build_multi_entry_index(&[self.0.to_string_lossy().into_owned()])
        }
    }

    impl Drop for Fixture {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.0).unwrap();
        }
    }

    #[test]
    fn the_reference_edge_fixpoint_pulls_a_two_deep_chain_in_both_routes_sharing_one_lookup() {
        let fixture = Fixture::new(&[
            (
                "probe/entry.dag",
                "module probe.entry\nfn main() -> Int { probe.mid.mid() }\n",
            ),
            (
                "probe/mid.dag",
                "module probe.mid\nfn mid() -> Int { probe.deep.deep() }\n",
            ),
            (
                "probe/deep.dag",
                "module probe.deep\nfn deep() -> Int { 7 }\n",
            ),
        ]);
        let index = fixture.index();
        let entry_path = fixture
            .0
            .join("probe/entry.dag")
            .to_string_lossy()
            .into_owned();

        let ordered = |sources: &[Rc<v1_compiler_compile::SourceFile>]| -> Vec<String> {
            sources.iter().map(|s| s.path.clone()).collect()
        };

        let via_loader = load_sources_for_entry_with_pool(&index, &entry_path).unwrap();
        let via_loader = ordered(&via_loader);

        let content = std::fs::read_to_string(&entry_path).unwrap();
        let seed = Rc::new(v1_compiler_compile::SourceFile {
            path: workspace_relative_entry_path(&entry_path),
            content,
        });
        let lookup_ptr_before = Rc::as_ptr(&pool_path_lookup(&index));
        let via_fixpoint = extend_sources_to_both_closure_fixpoint(vec![seed], &index).unwrap();
        let via_fixpoint = ordered(&via_fixpoint);

        assert!(
            via_fixpoint.len() >= 3,
            "the chain must pull BOTH providers across rounds, got {via_fixpoint:?}"
        );
        assert_eq!(
            via_fixpoint, via_loader,
            "closure and order must be unchanged by the lookup-sharing change"
        );
        assert!(
            via_fixpoint.windows(2).all(|w| w[0] <= w[1]),
            "the fixpoint's path-order normalization must survive: {via_fixpoint:?}"
        );
        assert_eq!(
            lookup_ptr_before,
            Rc::as_ptr(&pool_path_lookup(&index)),
            "the path lookup must be minted once per index, not rebuilt per fixpoint round"
        );
    }


    #[test]
    fn unique_off_chain_bare_name_is_refused_and_emits_no_edge() {
        let fixture = Fixture::new(&[
            (
                "decl.dag",
                "module test.decl\nfn shared_fn() -> Int { 1 }\n",
            ),
            (
                "user.dag",
                "module test.user\nfn use_it() -> Int { shared_fn() }\n",
            ),
        ]);
        let roots = vec![fixture.0.to_string_lossy().into_owned()];
        let facts = dependency_resolution_facts(&roots, &roots, &[]);
        assert!(
            !facts
                .iter()
                .any(|f| f.path.contains("user.dag") && f.import_module == "test.decl"),
            "an off-chain, import-less bare name has no lexical authority and must emit no edge: {facts:?}"
        );
    }

    #[test]
    fn off_chain_homonym_with_no_lexical_binder_is_refused_on_the_resolve_path() {
        let fixture = Fixture::new(&[
            ("a.dag", "module aa.one\nfn shared() -> Int { 1 }\n"),
            ("b.dag", "module bb.two\nfn shared() -> Int { 2 }\n"),
            (
                "user.dag",
                "module cc.user\nfn use_it() -> Int { shared() }\n",
            ),
        ]);
        let index = fixture.index();
        let sources =
            load_sources_for_entry_with_pool(&index, &fixture.0.join("user.dag").to_string_lossy())
                .expect("admission does not fabricate a proximity provider");
        let compiled = v1_compiler_compile::compile_sources(
            Rc::new(sources.iter().cloned().collect()),
            crate::v1_compiler_artifact::RenderTarget::Dag,
        );
        let msgs: Vec<String> = compiled
            .diagnostics
            .iter()
            .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        let joined = msgs.join("\n");
        assert!(
            !msgs.is_empty()
                && joined.contains("shared")
                && (joined.contains("undefined")
                    || joined.contains("not found in scope")
                    || joined.contains("AMBIGUOUS")
                    || joined.contains("unresolved")),
            "refusal must name the bare identifier: {joined:?}"
        );
        let roots = vec![fixture.0.to_string_lossy().into_owned()];
        let facts = dependency_resolution_facts(&roots, &roots, &[]);
        let user_targets: Vec<&str> = facts
            .iter()
            .filter(|f| f.path.contains("user.dag"))
            .map(|f| f.import_module.as_str())
            .collect();
        assert!(
            user_targets.is_empty(),
            "no UniqueBare to a proximity winner: {user_targets:?}"
        );
    }

    #[test]
    fn the_pool_entry_route_follows_dotted_references_without_a_second_parse() {
        let fixture = Fixture::new(&[
            (
                "entry.dag",
                "module dotted_entry\nfn main() -> Int { dotted.provider.one() }\n",
            ),
            (
                "provider.dag",
                "module dotted.provider\nfn one() -> Int { 1 }\n",
            ),
            (
                "unrelated.dag",
                "module unrelated\nfn unused() -> Int { 1 }\n",
            ),
        ]);
        let index = fixture.index();
        let scans_before = resolve_stage_slot_snapshot().load_reference_scan_calls;
        let sources = load_sources_for_entry_with_pool(
            &index,
            &fixture.0.join("entry.dag").to_string_lossy(),
        )
        .unwrap();
        let modules: BTreeSet<_> = sources
            .iter()
            .map(|s| extract_module_path(&s.content).unwrap())
            .collect();
        assert_eq!(
            modules,
            BTreeSet::from(["dotted_entry".into(), "dotted.provider".into()])
        );
        assert_eq!(
            resolve_stage_slot_snapshot().load_reference_scan_calls - scans_before,
            0,
            "the entry route must not re-parse closure files for module-path references"
        );
    }

    #[test]
    fn host_reconcile_types_a_qualified_reference_from_the_acquired_closure() {
        let fixture = Fixture::new(&[
            (
                "entry.dag",
                "module dotted_entry\nfn main() -> Int { dotted.provider.one() }\n",
            ),
            (
                "provider.dag",
                "module dotted.provider\nfn one() -> Int { 1 }\n",
            ),
            (
                "unrelated.dag",
                "module unrelated\nfn unused() -> Int { 1 }\n",
            ),
        ]);
        let index = fixture.index();
        let (graph, _) =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy())
                .expect("qualified provider is on the reference-closure fixpoint");
        let blocking: Vec<String> = graph
            .diagnostics
            .iter()
            .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        assert!(
            blocking.is_empty(),
            "host reconcile must type the qualified call without pool fill: {blocking:?}"
        );
        let names: BTreeSet<_> = graph
            .modules
            .iter()
            .map(|m| m.type_env.module_path.clone())
            .collect();
        assert!(
            names.contains("dotted_entry") && names.contains("dotted.provider"),
            "{names:?}"
        );
        assert!(
            !names.contains("unrelated"),
            "an unused pool module must not enter the typed graph: {names:?}"
        );
    }

    #[test]
    fn host_reconcile_qualified_call_is_not_shadowed_by_local_fn() {
        let fixture = Fixture::new(&[
            (
                "entry.dag",
                "module gunbc.auth.consumer\n\
                 import gunbc.auth.provider\n\
                 fn run_attempt() -> Int { gunbc.auth.provider.run_attempt() }\n",
            ),
            (
                "provider.dag",
                "module gunbc.auth.provider\nfn run_attempt() -> Int { 7 }\n",
            ),
        ]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy());
        let (graph, _) = outcome.expect("qualified provider must resolve");
        let all_diags: Vec<String> = graph
            .diagnostics
            .iter()
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        let blocking: Vec<String> = graph
            .diagnostics
            .iter()
            .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        assert!(
            blocking.is_empty(),
            "qualified call must bind the imported fn, not the local leaf.\nblocking={blocking:?}\nall={all_diags:?}"
        );
        let joined = all_diags.join("\n");
        assert!(
            !joined.contains("Named(run_attempt)"),
            "the call must not be typed as the local function node: {joined}"
        );
    }

    #[test]
    fn host_reconcile_refuses_a_qualified_name_with_no_provider() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module dotted_entry\nimport ghost.provider { one }\nfn main() -> Int { ghost.provider.one() }\n",
        )]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy());
        let err = match outcome {
            Err(e) => e,
            Ok((graph, _)) => graph
                .diagnostics
                .iter()
                .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
                .map(|d| format!("{:?}", d.diagnostic))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            err.contains("ghost.provider"),
            "missing qualified provider must refuse naming ghost.provider, not a generic failure: {err}"
        );
    }

    #[test]
    fn host_reconcile_refuses_unimported_ghost_provider_as_field_access() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module dotted_entry\nfn main() -> Int { ghost.provider.one() }\n",
        )]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy());
        let err = match outcome {
            Err(e) => e,
            Ok((graph, _)) => graph
                .diagnostics
                .iter()
                .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
                .map(|d| format!("{:?}", d.diagnostic))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            !err.is_empty(),
            "unimported ghost.provider.one() must refuse"
        );
        assert!(
            err.contains("unresolved qualified reference 'ghost.provider.one'")
                && !err.contains("UnresolvedImport"),
            "unimported spelling refuses naming its path, not as the import specimen: {err}"
        );
    }

    #[test]
    fn host_reconcile_refuses_unacquired_unique_bare_sealed_constructor() {
        let fixture = Fixture::new(&[
            (
                "hidden.dag",
                "module fx.hidden\nfn secret() -> Int\n  admit_callers: [decl_ref(module_path: \"fx.other\", decl_name: \"never\")]\n{ 7 }\n",
            ),
            (
                "helper.dag",
                "module fx.helper\nfn unused_import() -> Int { 0 }\n",
            ),
            (
                "ambient.dag",
                "module fx.ambient\nimport fx.helper { unused_import }\nfn main() -> Int { secret() }\n",
            ),
        ]);
        let index = fixture.index();
        let outcome = resolve_entry_with_parse_cache(
            &index,
            &fixture.0.join("ambient.dag").to_string_lossy(),
        );
        let err = match outcome {
            Err(e) => e,
            Ok((graph, _)) => graph
                .diagnostics
                .iter()
                .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
                .map(|d| format!("{:?}", d.diagnostic))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            err.contains("ambient.dag:3:")
                && err.contains("secret")
                && err.contains("not found in scope"),
            "unimported bare sealed constructor must refuse located as not found in scope: {err}"
        );
        assert!(
            !err.contains("fx.hidden"),
            "the unimported bare name must not resolve to fx.hidden.secret: {err}"
        );
    }

    #[test]
    fn host_reconcile_builtin_get_skips_off_product_census_declaration() {
        let fixture = Fixture::new(&[
            (
                "get_decl.dag",
                "module fx.get_decl\nfn get(xs: List<Int>, index: Int) -> Int\n  admit_callers: [decl_ref(module_path: \"fx.never\", decl_name: \"never\")]\n{ 0 }\n",
            ),
            (
                "helper.dag",
                "module fx.helper\nfn unused_import() -> Int { 0 }\n",
            ),
            (
                "entry.dag",
                "module fx.entry\nimport fx.helper { unused_import }\nfn main() -> Optional<Int> { get([1, 2], 0) }\n",
            ),
        ]);
        let index = fixture.index();
        let (graph, _) =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy())
                .expect("builtin get must not fail host resolve because a census get exists");
        let blocking: Vec<String> = graph
            .diagnostics
            .iter()
            .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        assert!(
            blocking
                .iter()
                .all(|d| !d.contains("fx.get_decl") && !d.contains("admit")),
            "builtin get must not run declaration admission against the census owner: {blocking:?}"
        );
        let names: BTreeSet<_> = graph
            .modules
            .iter()
            .map(|m| m.type_env.module_path.clone())
            .collect();
        assert!(
            !names.contains("fx.get_decl"),
            "off-product census get must stay out of the typed graph: {names:?}"
        );
    }

    #[test]
    fn host_reconcile_imported_empty_map_still_enforces_admit_callers() {
        let fixture = Fixture::new(&[
            (
                "sealed.dag",
                "module fx.sealed\nfn empty_map() -> Int\n  admit_callers: [decl_ref(module_path: \"fx.never\", decl_name: \"never\")]\n{ 0 }\n",
            ),
            (
                "entry.dag",
                "module fx.entry\nimport fx.sealed { empty_map }\nfn main() -> Int { empty_map() }\n",
            ),
        ]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy());
        let err = match outcome {
            Err(e) => e,
            Ok((graph, _)) => graph
                .diagnostics
                .iter()
                .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
                .map(|d| format!("{:?}", d.diagnostic))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            err.contains("fx.sealed") && err.contains("empty_map"),
            "imported sealed empty_map must still refuse unpermitted callers: {err}"
        );
    }

    #[test]
    fn host_reconcile_collection_owner_still_enforces_admit_callers() {
        let fixture = Fixture::new(&[
            (
                "collection.dag",
                "module v2.std.collection\nfn secret() -> Int\n  admit_callers: [decl_ref(module_path: \"fx.never\", decl_name: \"never\")]\n{ 7 }\n",
            ),
            (
                "entry.dag",
                "module fx.entry\nimport v2.std.collection { secret }\nfn main() -> Int { secret() }\n",
            ),
        ]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy());
        let err = match outcome {
            Err(e) => e,
            Ok((graph, _)) => graph
                .diagnostics
                .iter()
                .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
                .map(|d| format!("{:?}", d.diagnostic))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            err.contains("v2.std.collection") && err.contains("secret"),
            "declared collection-owner sealed constructor must still refuse: {err}"
        );
    }

    #[test]
    fn host_reconcile_kernel_empty_map_skips_off_product_census_declaration() {
        let fixture = Fixture::new(&[
            (
                "collection.dag",
                "module v2.std.collection\nfn empty_map() -> Int { 0 }\n",
            ),
            (
                "helper.dag",
                "module fx.helper\nfn unused_import() -> Int { 0 }\n",
            ),
            (
                "entry.dag",
                "module fx.entry\nimport fx.helper { unused_import }\nfn main() -> Int { if map_contains_key(empty_map(), \"k\") { 1 } else { 0 } }\n",
            ),
        ]);
        let index = fixture.index();
        let (graph, _) =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy())
                .expect(
                    "kernel empty_map must not fail host resolve because a census empty_map exists",
                );
        let blocking: Vec<String> = graph
            .diagnostics
            .iter()
            .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        assert!(
            blocking
                .iter()
                .all(|d| !d.contains("v2.std.collection") && !d.contains("AdmissionBearing")),
            "kernel empty_map must not run declaration admission against the census owner: {blocking:?}"
        );
        let names: BTreeSet<_> = graph
            .modules
            .iter()
            .map(|m| m.type_env.module_path.clone())
            .collect();
        assert!(
            !names.contains("v2.std.collection"),
            "off-product census empty_map must stay out of the typed graph: {names:?}"
        );
    }

    #[test]
    fn host_reconcile_kernel_empty_map_inhabits_map_type_alias() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module fx.entry\ntype NamedMap = Map<String, Int>\nfn main() -> NamedMap { empty_map() }\n",
        )]);
        let index = fixture.index();
        let (graph, _) =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy())
                .expect("kernel empty_map must inhabit a Map type alias");
        let blocking: Vec<String> = graph
            .diagnostics
            .iter()
            .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        assert!(
            blocking
                .iter()
                .all(|d| !d.contains("expected type is not a keyed collection")),
            "kernel empty_map must accept a Map alias as the expected keyed collection: {blocking:?}"
        );
    }

    #[test]
    fn host_reconcile_kernel_empty_map_refuses_int_expected() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module fx.entry\nfn main() -> Int { empty_map() }\n",
        )]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_parse_cache(&index, &fixture.0.join("entry.dag").to_string_lossy());
        let err = match outcome {
            Err(e) => e,
            Ok((graph, _)) => graph
                .diagnostics
                .iter()
                .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
                .map(|d| format!("{:?}", d.diagnostic))
                .collect::<Vec<_>>()
                .join("\n"),
        };
        assert!(
            err.contains("expected type is not a keyed collection"),
            "empty_map against Int must refuse as a keyed-collection mismatch: {err}"
        );
    }

    #[test]
    fn host_emit_generic_empty_map_map_k2_entry_v_turbofish_rustc() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module fx.entry\ntype K2 = String\ntype Entry<T> { x: T }\nfn make<V>() -> Map<K2, Entry<V>> { empty_map() }\n",
        )]);
        let index = fixture.index();
        let sources = load_sources_for_entry_with_pool(
            &index,
            &fixture.0.join("entry.dag").to_string_lossy(),
        )
        .expect("generic empty_map Map<K2, Entry<V>> must load");
        let compiled = v1_compiler_compile::compile_sources(
            Rc::new(sources.iter().cloned().collect()),
            crate::v1_compiler_artifact::RenderTarget::Rust,
        );
        let blocking: Vec<String> = compiled
            .diagnostics
            .iter()
            .filter(|d| is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
            .map(|d| format!("{:?}", d.diagnostic))
            .collect();
        assert!(
            blocking.is_empty(),
            "generic empty_map Map<K2, Entry<V>> must compile: {blocking:?}"
        );
        let rust: String = compiled
            .files
            .iter()
            .map(|f| f.content.as_str())
            .collect::<Vec<_>>()
            .join("\n");
        assert!(
            rust.contains("rc_empty_map::"),
            "empty_map must take the rust_empty_map_init_expr route: {rust}"
        );
        assert!(
            !rust.contains("rc_empty_map::<_, V>()"),
            "Map's formal V must not capture the enclosing fn parameter by name: {rust}"
        );
        let turbofish = rust
            .split("rc_empty_map::")
            .nth(1)
            .and_then(|rest| rest.split("()").next())
            .map(|rest| {
                if rest.starts_with('<') {
                    format!("::{rest}")
                } else {
                    rest.to_string()
                }
            })
            .expect("rc_empty_map turbofish");
        assert!(
            turbofish == "::<_, _>" || (!turbofish.contains("_,") && turbofish.contains("Entry")),
            "emit instantiated args or typed defer, not a half-instantiated mix: {turbofish}"
        );
        let analog = format!(
            "#![allow(dead_code)]\nuse std::collections::HashMap;\nuse std::rc::Rc;\nstruct Entry<T> {{ x: T }}\nfn make<V>() -> Rc<HashMap<String, Entry<V>>> {{\n    Rc::new(HashMap{turbofish}::new())\n}}\nfn main() {{}}\n"
        );
        let dir = std::env::temp_dir().join(format!("gunbc_empty_map_tf_{}", std::process::id()));
        let _ = std::fs::create_dir_all(&dir);
        let src_path = dir.join("analog.rs");
        std::fs::write(&src_path, analog).expect("analog write");
        let rustc = std::process::Command::new("rustc")
            .args(["--edition", "2021", "--crate-type", "bin", "-o"])
            .arg(dir.join("analog"))
            .arg(&src_path)
            .output()
            .expect("rustc analog");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            rustc.status.success(),
            "analog of emitted empty_map turbofish must rustc: {}",
            String::from_utf8_lossy(&rustc.stderr)
        );
    }

    #[test]
    fn the_index_route_reads_the_one_parse_per_file_the_index_owns() {
        let fixture = Fixture::new(&[
            (
                "a.dag",
                "module entry_a\nfn main() -> Int { shared.provider.one() }\n",
            ),
            (
                "b.dag",
                "module entry_b\nfn main() -> Int { shared.provider.one() }\n",
            ),
            (
                "provider.dag",
                "module shared.provider\nfn one() -> Int { 1 }\n",
            ),
        ]);
        let index = fixture.index();
        let modules_of = |entry: &str| -> BTreeSet<String> {
            load_sources_for_entry_with_index(&index, &fixture.0.join(entry).to_string_lossy())
                .unwrap()
                .iter()
                .map(|s| extract_module_path(&s.content).unwrap())
                .collect()
        };
        assert_eq!(
            modules_of("a.dag"),
            BTreeSet::from(["entry_a".into(), "shared.provider".into()])
        );
        let read_after_first = index.parsed_references.borrow().len();
        assert_eq!(
            read_after_first, 2,
            "entry_a and the provider, each read once"
        );
        assert_eq!(
            modules_of("b.dag"),
            BTreeSet::from(["entry_b".into(), "shared.provider".into()])
        );
        assert_eq!(
            index.parsed_references.borrow().len(),
            read_after_first + 1,
            "the second entry parses only its own file; the provider's reading is shared"
        );
        load_sources_for_entry_with_pool(&index, &fixture.0.join("a.dag").to_string_lossy())
            .unwrap();
        let (files, parses) = reference_reading_parse_control(&index).unwrap();
        assert_eq!(
            (files, parses),
            (3, 3),
            "one full parse per file on this index"
        );
    }

    #[test]
    fn a_second_pool_in_one_slot_refuses_at_build() {
        let a = Fixture::new(&[("m.dag", "module res_a\nfn f() -> Int { 1 }\n")]);
        let b = Fixture::new(&[("m.dag", "module res_b\nfn f() -> Int { 1 }\n")]);
        let roots_a = vec![a.0.to_string_lossy().into_owned()];
        let roots_b = vec![b.0.to_string_lossy().into_owned()];
        let first_a = try_process_shared_index(&roots_a).unwrap();
        assert_eq!(entry_resolve::shared_index_residency_control(), Ok(1));
        let err = match try_process_shared_index(&roots_b) {
            Ok(_) => panic!("a second pool in slot 0 was built"),
            Err(err) => err,
        };
        assert!(err.contains("SharedIndexSecondResidentPool"), "{err}");
        for roots in [&roots_a, &roots_b] {
            let canonical = entry_resolve::canonical_shared_index_roots(roots);
            assert!(
                err.contains(&format!("{canonical:?}")),
                "names {canonical:?}: {err}"
            );
        }
        assert!(err.contains(file!()), "names the demanding site: {err}");
        assert_eq!(entry_resolve::shared_index_residency_control(), Ok(1));
        let again_a = try_process_shared_index(&roots_a).unwrap();
        assert!(Rc::ptr_eq(&first_a, &again_a), "the resident pool is kept");
    }

    #[test]
    fn interned_import_closures_share_one_allocation_per_module() {
        let fixture = Fixture::new(&[
            (
                "dag/provider.dag",
                "module chain.provider\nfn value() -> Int { 1 }\n",
            ),
            (
                "dag/mid.dag",
                "module chain.mid\nimport chain.provider { value }\nfn read() -> Int { value() }\n",
            ),
            (
                "dag/first.dag",
                "module chain.first\nimport chain.mid { read }\nfn a() -> Int { read() }\n",
            ),
            (
                "dag/second.dag",
                "module chain.second\nimport chain.mid { read }\nfn b() -> Int { read() }\n",
            ),
        ]);
        let index = fixture.index();
        let facts = &index.module_graph_facts;
        let rel = |module: &str| {
            let source = index.source_files.get(module).unwrap_or_else(|| {
                panic!("the pool index must carry '{module}'");
            });
            workspace_relative_repo_path(&source.path)
        };
        let provider_path = rel("chain.provider");
        let mid = interned_import_closure(&rel("chain.mid"), facts);
        let again = interned_import_closure(&rel("chain.mid"), facts);
        assert!(
            Rc::ptr_eq(&mid, &again),
            "one provider asked twice got two closure rows instead of the memo's"
        );
        let first = interned_import_closure(&rel("chain.first"), facts);
        let in_mid = mid
            .iter()
            .find(|path| ***path == *provider_path)
            .expect("chain.mid's closure must name the provider file");
        let in_first = first
            .iter()
            .find(|path| ***path == *provider_path)
            .unwrap_or_else(|| {
                panic!(
                "chain.first's closure must reach the provider file through chain.mid, got {:?}",
                first.iter().map(|path| path.to_string()).collect::<Vec<_>>()
            )
            });
        assert!(
            Rc::ptr_eq(in_mid, in_first),
            "one module was spelled once per provider instead of interned once for the pool"
        );
    }
}

fn extend_with_layout_ancestor_declarers(
    mut sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    mei: &MultiEntryIndex,
) -> Vec<Rc<v1_compiler_compile::SourceFile>> {
    let started = std::time::Instant::now();
    let mut present: HashSet<String> = sources
        .iter()
        .map(|source| workspace_relative_repo_path(&source.path))
        .collect();
    let mut modules: Vec<String> = Vec::with_capacity(sources.len());
    for source in sources.iter() {
        let Some(declared) = extract_module_path(&source.content) else {
            continue;
        };
        if mei
            .source_files
            .get(&declared)
            .is_some_and(|declared_by_index| {
                workspace_relative_repo_path(&declared_by_index.path)
                    == workspace_relative_repo_path(&source.path)
            })
        {
            modules.push(declared);
        }
    }
    let mut probes = 0u128;
    for module in modules {
        for (dot, _) in module.match_indices('.') {
            probes += 1;
            let Some(ancestor) = mei.source_files.get(&module[..dot]) else {
                continue;
            };
            if present.insert(workspace_relative_repo_path(&ancestor.path)) {
                sources.push(ancestor.clone());
            }
        }
    }
    resolve_stage_slot_add(|st| {
        st.load_layout_ancestor_closure += started.elapsed().as_nanos();
        st.load_layout_ancestor_probes += probes;
    });
    sources
}


pub(crate) fn extend_sources_to_both_closure_fixpoint(
    mut sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    mei: &MultiEntryIndex,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    loop {
        let before = sources.len();
        let pool_started = std::time::Instant::now();
        sources = extend_with_reference_closure_for_pool(sources, mei)?;
        resolve_stage_slot_add(|s| {
            s.load_pool_reference_closure += pool_started.elapsed().as_nanos();
            s.load_fixpoint_rounds += 1;
        });
        sources = extend_with_layout_ancestor_declarers(sources, mei);
        sources.sort_by(|a, b| a.path.cmp(&b.path));
        sources.dedup_by(|a, b| a.path == b.path);
        if sources.len() == before {
            break;
        }
    }
    Ok(sources)
}

fn same_canonical_file(a: &str, b: &str) -> bool {
    let canon = |p: &str| -> Option<std::path::PathBuf> {
        let path = Path::new(p);
        if path.is_absolute() {
            return std::fs::canonicalize(path).ok();
        }
        std::fs::canonicalize(workspace_root().join(path))
            .or_else(|_| std::fs::canonicalize(path))
            .ok()
    };
    match (canon(a), canon(b)) {
        (Some(ca), Some(cb)) => ca == cb,
        _ => false,
    }
}

fn entry_source_from_index_or_disk(
    index: &ModuleSourceIndex,
    entry_path: &str,
) -> Result<Rc<v1_compiler_compile::SourceFile>, String> {
    let path = std::path::Path::new(entry_path);
    if !path.exists() && derived_row_roster::is_derived_roster_path(entry_path) {
        let wanted = workspace_relative_repo_path(entry_path);
        if let Some(indexed) = index
            .values()
            .find(|s| workspace_relative_repo_path(&s.path) == wanted)
        {
            return Ok(indexed.clone());
        }
    }
    if !path.is_file() {
        return Err(format!(
            "entry file does not exist or is not a file: {}",
            entry_path
        ));
    }
    let content = std::fs::read_to_string(path)
        .map_err(|e| format!("failed to read entry {:?}: {}", path, e))?;
    let rel_path = path.to_string_lossy().to_string();
    if let Some(mod_path) = extract_module_path(&content) {
        if let Some(cached) = index.get(&mod_path) {
            if cached.path == rel_path || same_canonical_file(&cached.path, &rel_path) {
                return Ok(cached.clone());
            }
        }
    }
    Ok(Rc::new(v1_compiler_compile::SourceFile {
        path: rel_path,
        content,
    }))
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetKind {
    Cpu,
    Wall,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetCompletion {
    Interrupted,
    CompletedOverBudget,
}


#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetEvent {
    pub elapsed_ms: u64,
    pub budget_ms: u64,
    pub kind: BudgetKind,
    pub completion: BudgetCompletion,
}


impl ClaimOutcome {
    pub fn budget_figure_phrase(&self) -> Option<String> {
        match self {
            ClaimOutcome::BudgetInterrupted {
                elapsed_at_least_ms,
                budget_ms,
                kind,
            } => Some(format!(
                "{} budget {}ms EXCEEDED; cost=UNMEASURED — the deadline preempted the witness, \
                 so this row's cost is ABOVE {}ms with NO UPPER BOUND (a bound, not a near \
                 miss: it is wrong as a cost by an unbounded amount, always low). \
                 interrupt_point={}ms is where the poll observed the ceiling; every interrupted \
                 row reports approximately whatever ceiling interrupted it, so that figure is a \
                 property of the BUDGET and not of this row — do not compare it with the budget \
                 or with another row's",
                kind.label(),
                budget_ms,
                budget_ms,
                elapsed_at_least_ms
            )),
            ClaimOutcome::CompletedOverBudget {
                elapsed_ms,
                budget_ms,
                kind,
            } => Some(format!(
                "{} budget {}ms EXCEEDED; cost={}ms CEILING — the witness ran to completion \
                 and was then reclassified on cost, so its cost is known to within a millisecond \
                 and this figure is that cost rounded UP, never a point measurement",
                kind.label(),
                budget_ms,
                elapsed_ms
            )),
            _ => None,
        }
    }
}

#[cfg(test)]
mod budget_figure_rendering_tests {
    use super::{
        budget_completion_outcome, wall_budget_completion_outcome, BudgetKind, ClaimOutcome,
    };

    fn cost_field(phrase: &str) -> String {
        let after = phrase
            .split_once("cost=")
            .expect("every budget phrase names a cost field")
            .1;
        after
            .split_whitespace()
            .next()
            .expect("cost field is non-empty")
            .to_string()
    }

    fn interrupted(elapsed: u64, budget: u64) -> ClaimOutcome {
        ClaimOutcome::BudgetInterrupted {
            elapsed_at_least_ms: elapsed,
            budget_ms: budget,
            kind: BudgetKind::Cpu,
        }
    }

    #[test]
    fn an_interrupted_rows_cost_field_never_holds_a_number() {
        let phrase = interrupted(5_002, 5_000)
            .budget_figure_phrase()
            .expect("interrupted rows render a budget figure");
        assert_eq!(
            cost_field(&phrase),
            "UNMEASURED",
            "the cost field of an undecided row must name the absence, not a bound: {phrase}"
        );
        assert!(
            !cost_field(&phrase).chars().any(|c| c.is_ascii_digit()),
            "no digit may occupy the cost field of an interrupted row: {phrase}"
        );
    }

    #[test]
    fn a_completed_rows_cost_field_holds_its_exact_measurement() {
        let phrase = ClaimOutcome::CompletedOverBudget {
            elapsed_ms: 5_002,
            budget_ms: 5_000,
            kind: BudgetKind::Cpu,
        }
        .budget_figure_phrase()
        .expect("completed-over-budget rows render a budget figure");
        assert_eq!(cost_field(&phrase), "5002ms", "{phrase}");
        assert!(phrase.contains("CEILING"), "{phrase}");
        assert!(
            !phrase.contains("EXACT"),
            "a rounded-up figure must not call itself exact: {phrase}"
        );
    }

    #[test]
    fn the_interrupt_point_survives_under_its_own_name() {
        let phrase = interrupted(5_002, 5_000).budget_figure_phrase().unwrap();
        assert!(
            phrase.contains("interrupt_point=5002ms"),
            "the interrupt point is reported, just not as a cost: {phrase}"
        );
    }

    #[test]
    fn two_rows_of_unrelated_true_cost_render_one_indistinguishable_cost() {
        let quick = interrupted(5_001, 5_000).budget_figure_phrase().unwrap();
        let slow = interrupted(5_004, 5_000).budget_figure_phrase().unwrap();
        assert_eq!(cost_field(&quick), cost_field(&slow));
        assert_eq!(cost_field(&quick), "UNMEASURED", "{quick}");
    }

    #[test]
    fn a_crossing_can_never_report_a_cost_equal_to_the_budget_it_crossed() {
        for over_nanos in [1u128, 999_999, 1_000_000, 8_000_000] {
            let cpu_nanos = 500u128 * 1_000_000 + over_nanos;
            let outcome = budget_completion_outcome(Some(500), ClaimOutcome::Pass, cpu_nanos);
            let ClaimOutcome::CompletedOverBudget {
                elapsed_ms,
                budget_ms,
                ..
            } = outcome
            else {
                panic!(
                    "a cost strictly over the budget must produce the crossing arm: {outcome:?}"
                );
            };
            assert!(
                elapsed_ms > budget_ms,
                "a crossing reported cost={elapsed_ms}ms against budget={budget_ms}ms from                  {cpu_nanos}ns — a figure equal to the line it is refused against reads as a                  boundary defect in the gate, and the gate is innocent"
            );
        }
    }

    #[test]
    fn the_wall_crossing_carries_the_same_invariant() {
        let wall_nanos = 500u128 * 1_000_000 + 1;
        let outcome = wall_budget_completion_outcome(Some(500), ClaimOutcome::Pass, wall_nanos);
        let ClaimOutcome::CompletedOverBudget {
            elapsed_ms,
            budget_ms,
            ..
        } = outcome
        else {
            panic!("a wall cost strictly over the budget must produce the crossing arm");
        };
        assert!(
            elapsed_ms > budget_ms,
            "wall crossing reported cost={elapsed_ms}ms against budget={budget_ms}ms"
        );
    }

    #[test]
    fn a_cost_of_exactly_the_budget_does_not_cross() {
        let outcome = budget_completion_outcome(Some(500), ClaimOutcome::Pass, 500u128 * 1_000_000);
        assert!(
            matches!(outcome, ClaimOutcome::Pass),
            "the comparison is strict: exactly the budget is within it, got {outcome:?}"
        );
    }

    #[test]
    fn outcomes_without_a_budget_render_no_figure() {
        assert!(ClaimOutcome::Pass.budget_figure_phrase().is_none());
        assert!(ClaimOutcome::Fail.budget_figure_phrase().is_none());
    }
}

impl ClaimOutcome {
    pub fn budget_event(&self) -> Option<BudgetEvent> {
        match self {
            ClaimOutcome::BudgetInterrupted {
                elapsed_at_least_ms,
                budget_ms,
                kind,
            } => Some(BudgetEvent {
                elapsed_ms: *elapsed_at_least_ms,
                budget_ms: *budget_ms,
                kind: *kind,
                completion: BudgetCompletion::Interrupted,
            }),
            ClaimOutcome::CompletedOverBudget {
                elapsed_ms,
                budget_ms,
                kind,
            } => Some(BudgetEvent {
                elapsed_ms: *elapsed_ms,
                budget_ms: *budget_ms,
                kind: *kind,
                completion: BudgetCompletion::CompletedOverBudget,
            }),
            _ => None,
        }
    }

    pub fn budget_outcome(
        elapsed_ms: u64,
        budget_ms: u64,
        kind: BudgetKind,
        completion: BudgetCompletion,
    ) -> ClaimOutcome {
        match completion {
            BudgetCompletion::Interrupted => ClaimOutcome::BudgetInterrupted {
                elapsed_at_least_ms: elapsed_ms,
                budget_ms,
                kind,
            },
            BudgetCompletion::CompletedOverBudget => ClaimOutcome::CompletedOverBudget {
                elapsed_ms,
                budget_ms,
                kind,
            },
        }
    }
}

impl BudgetKind {
    pub fn label(self) -> &'static str {
        match self {
            BudgetKind::Cpu => "cpu",
            BudgetKind::Wall => "wall",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum WitnessRuntimeCause {
    NoSuchFunction,
    NoSuchVariable,
    NoSuchField,
    TypeError,
    CallDepthExceeded,
    TailDivergenceExceeded,
    CrossRepresentationEquality,
    StringRealizationStraddle,
    VariantRealizationRefused,
    PoolRootContributesNothing,
    DeclFactsKeyedReadRefused,
    PatternMatchFailure,
    RestResponseUndecodable,
    DivisionByZero,
    IntegerOverflow,
    Unimplemented,
    EarlyReturn,
    AuthDeclaredButUnwired,
    ServiceConfigUnresolved,
    ServiceConfigMissing,
    ArgvExceedsHostArgMax,
    HostToolRelativePathAmbiguous,
    ShellOutputLimitExceeded,
    ShellSpawnRefused,
    CallContractMismatch,
    HostIoFailed,
    FillBudgetExceeded,
    MappedOutcomeEscaped,
}

impl WitnessRuntimeCause {
    pub fn token(self) -> &'static str {
        match self {
            WitnessRuntimeCause::NoSuchFunction => "no-such-function",
            WitnessRuntimeCause::NoSuchVariable => "no-such-variable",
            WitnessRuntimeCause::NoSuchField => "no-such-field",
            WitnessRuntimeCause::TypeError => "type-error",
            WitnessRuntimeCause::CallDepthExceeded => "call-depth-exceeded",
            WitnessRuntimeCause::TailDivergenceExceeded => "tail-divergence-exceeded",
            WitnessRuntimeCause::CrossRepresentationEquality => "cross-representation-equality",
            WitnessRuntimeCause::StringRealizationStraddle => "string-realization-straddle",
            WitnessRuntimeCause::VariantRealizationRefused => "variant-realization-refused",
            WitnessRuntimeCause::PoolRootContributesNothing => "pool-root-contributes-nothing",
            WitnessRuntimeCause::DeclFactsKeyedReadRefused => "decl-facts-keyed-read-refused",
            WitnessRuntimeCause::PatternMatchFailure => "pattern-match-failure",
            WitnessRuntimeCause::RestResponseUndecodable => "rest-response-undecodable",
            WitnessRuntimeCause::DivisionByZero => "division-by-zero",
            WitnessRuntimeCause::IntegerOverflow => "integer-overflow",
            WitnessRuntimeCause::Unimplemented => "unimplemented",
            WitnessRuntimeCause::EarlyReturn => "early-return",
            WitnessRuntimeCause::AuthDeclaredButUnwired => "auth-declared-but-unwired",
            WitnessRuntimeCause::ServiceConfigUnresolved => "service-config-unresolved",
            WitnessRuntimeCause::ServiceConfigMissing => "service-config-missing",
            WitnessRuntimeCause::ArgvExceedsHostArgMax => "argv-exceeds-host-arg-max",
            WitnessRuntimeCause::HostToolRelativePathAmbiguous => {
                "host-tool-relative-path-ambiguous"
            }
            WitnessRuntimeCause::ShellOutputLimitExceeded => "shell-output-limit-exceeded",
            WitnessRuntimeCause::ShellSpawnRefused => "shell-spawn-refused",
            WitnessRuntimeCause::CallContractMismatch => "call-contract-mismatch",
            WitnessRuntimeCause::HostIoFailed => "host-io-failed",
            WitnessRuntimeCause::FillBudgetExceeded => "fill-budget-exceeded",
            WitnessRuntimeCause::MappedOutcomeEscaped => "mapped-outcome-escaped",
        }
    }

    pub fn of_interp_error(err: &v1_interpreter::InterpError) -> Self {
        use v1_interpreter::InterpError as E;
        match err {
            E::NoSuchFunction { .. } => WitnessRuntimeCause::NoSuchFunction,
            E::NoSuchVariable { .. } => WitnessRuntimeCause::NoSuchVariable,
            E::NoSuchField { .. } => WitnessRuntimeCause::NoSuchField,
            E::TypeError { .. } => WitnessRuntimeCause::TypeError,
            E::CallDepthExceeded { .. } => WitnessRuntimeCause::CallDepthExceeded,
            E::TailDivergenceExceeded { .. } => WitnessRuntimeCause::TailDivergenceExceeded,
            E::CrossRepresentationEquality { .. } => {
                WitnessRuntimeCause::CrossRepresentationEquality
            }
            E::StringRealizationStraddle { .. } => WitnessRuntimeCause::StringRealizationStraddle,
            E::VariantRealizationRefused { .. } => WitnessRuntimeCause::VariantRealizationRefused,
            E::PoolRootContributesNothing { .. } => WitnessRuntimeCause::PoolRootContributesNothing,
            E::DeclFactsKeyedReadRefused { .. } => WitnessRuntimeCause::DeclFactsKeyedReadRefused,
            E::PatternMatchFailure { .. } => WitnessRuntimeCause::PatternMatchFailure,
            E::MatchGuardNotBool { .. } => WitnessRuntimeCause::TypeError,
            E::RestResponseUndecodable { .. } => WitnessRuntimeCause::RestResponseUndecodable,
            E::DivisionByZero => WitnessRuntimeCause::DivisionByZero,
            E::IntegerOverflow { .. } => WitnessRuntimeCause::IntegerOverflow,
            E::Unimplemented { .. } => WitnessRuntimeCause::Unimplemented,
            E::EarlyReturn { .. } => WitnessRuntimeCause::EarlyReturn,
            E::AuthDeclaredButUnwired { .. } => WitnessRuntimeCause::AuthDeclaredButUnwired,
            E::ServiceConfigUnresolved { .. } => WitnessRuntimeCause::ServiceConfigUnresolved,
            E::ServiceConfigMissing { .. } => WitnessRuntimeCause::ServiceConfigMissing,
            E::ArgvExceedsHostArgMax { .. } => WitnessRuntimeCause::ArgvExceedsHostArgMax,
            E::HostToolRelativePathAmbiguous { .. } => {
                WitnessRuntimeCause::HostToolRelativePathAmbiguous
            }
            E::ShellOutputLimitExceeded { .. } => WitnessRuntimeCause::ShellOutputLimitExceeded,
            E::ShellSpawnRefused { .. } => WitnessRuntimeCause::ShellSpawnRefused,
            E::CallContractMismatch { .. } => WitnessRuntimeCause::CallContractMismatch,
            E::HostIoFailed { .. } => WitnessRuntimeCause::HostIoFailed,
            E::FillBudgetExceeded { .. } => WitnessRuntimeCause::FillBudgetExceeded,
            E::HostToolUnresolved { .. }
            | E::HostEffectRefused { .. }
            | E::EvalBudgetExceeded { .. }
            | E::WitnessWallBudgetExceeded { .. }
            | E::EvaluationBudgetExceeded { .. }
            | E::ModeledOperationRefused { .. }
            | E::ModeledWorkerKilled { .. }
            | E::RecordRefusedCredentialOperation { .. }
            | E::RestUrlRefusedCredentialPosition { .. } => WitnessRuntimeCause::MappedOutcomeEscaped,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanicPayloadKind {
    StringPayload,
    NonStringPayload,
}

impl PanicPayloadKind {
    pub fn token(self) -> &'static str {
        match self {
            PanicPayloadKind::StringPayload => "string_payload",
            PanicPayloadKind::NonStringPayload => "non_string_payload",
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CacheNamespaceRefusal {
    NoBaseRoot,
    CreateFailed,
    AlreadyExists,
    NotEmpty,
}

impl CacheNamespaceRefusal {
    pub fn token(&self) -> &'static str {
        match self {
            Self::NoBaseRoot => "runner_cache_namespace_no_base_root",
            Self::CreateFailed => "runner_cache_namespace_create_failed",
            Self::AlreadyExists => "runner_cache_namespace_already_exists",
            Self::NotEmpty => "runner_cache_namespace_not_empty",
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimOutcome {
    Pass,
    Fail,
    NotBool {
        got: String,
    },
    RuntimeError {
        cause: WitnessRuntimeCause,
        message: String,
        raised_in: v1_interpreter::RaisePath,
    },
    BudgetInterrupted {
        elapsed_at_least_ms: u64,
        budget_ms: u64,
        kind: BudgetKind,
    },
    CompletedOverBudget {
        elapsed_ms: u64,
        budget_ms: u64,
        kind: BudgetKind,
    },
    HostToolUnresolved {
        name: String,
        probed: Vec<String>,
    },
    HostEffectRefused {
        operation: String,
        ground: v1_interpreter::EffectRefusalGround,
    },
    CacheNamespaceUnobserved {
        cause: CacheNamespaceRefusal,
        detail: String,
        path: String,
    },
    /// THE RUNNER COULD NOT COMPILE THE FIXTURE. The identity is a fixture row
    /// (`gunbc.instruments.multi_module_compile_fixture.CompileFixtureRow`) and the runner -- which
    /// is the only thing that compiles it, under
    /// gunbc.plans.interpreter_back_doors layer 1 -- never got a compile's decision to compare.
    ///
    /// IT IS NOT A VERDICT, AND THE DISTINCTION IS THE ITEM'S RED CONTROL. `Pass` and `Fail` are
    /// observations of what the compile decided; this arm says there is no such observation. A
    /// fixture the runner cannot compile is reported as a typed refusal and never held: the row
    /// vocabulary has no arm meaning "could not compile", so an author cannot make an uncompiled
    /// fixture green, and the route must not do it for them by answering `Fail` -- which an
    /// expected-red enrollment would AGREES with, turning a broken harness into held evidence.
    ///
    /// `cause` is the closed reason the route refused (its `token()` is the line's `cause=`); the
    /// located text travels in `detail` at the renderer, exactly as the arms above do.
    FixtureCheckRefused {
        cause: FixtureCheckRefusal,
    },
    Panicked {
        payload: String,
        payload_kind: PanicPayloadKind,
    },
    NotAttempted {
        halted_by: String,
    },
    ExitFailure {
        code: i32,
        reason: Option<String>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureCheckRefusal {
    RowMalformed { decl: String, detail: String },
    ManifestNotSingleModule { module_count: usize },
    EntryPathNotTheFixturePath {
        entry: String,
        module_path: String,
        fixture_path: String,
    },
    FixtureFileUnreadable { read_from: String, cause: String },
    ReadPathNotEmitted {
        read_path: String,
        emitted: Vec<String>,
    },
    CompileRefused { cause: String },
    CensusNotRunnable { cause: String },
    CensusPairNotRunnable { side: String, cause: String },
    MultiModuleTreeFileUnsupported { read_from: String },
    ManifestArmUnsupported { module_count: usize, arm: String },
    PositiveControlNotHermetic,
    ProjectionDeclarationAbsent {
        owner_module: String,
        declaration_name: String,
    },
}

impl FixtureCheckRefusal {
    pub fn token(&self) -> &'static str {
        match self {
            FixtureCheckRefusal::RowMalformed { .. } => "row_malformed",
            FixtureCheckRefusal::ManifestNotSingleModule { .. } => "manifest_not_single_module",
            FixtureCheckRefusal::EntryPathNotTheFixturePath { .. } => {
                "entry_path_not_the_fixture_path"
            }
            FixtureCheckRefusal::FixtureFileUnreadable { .. } => "fixture_file_unreadable",
            FixtureCheckRefusal::ReadPathNotEmitted { .. } => "read_path_not_emitted",
            FixtureCheckRefusal::CompileRefused { .. } => "compile_refused",
            FixtureCheckRefusal::CensusNotRunnable { .. } => "census_not_runnable",
            FixtureCheckRefusal::CensusPairNotRunnable { .. } => "census_pair_not_runnable",
            FixtureCheckRefusal::MultiModuleTreeFileUnsupported { .. } => {
                "multi_module_tree_file_unsupported"
            }
            FixtureCheckRefusal::ManifestArmUnsupported { .. } => "manifest_arm_unsupported",
            FixtureCheckRefusal::PositiveControlNotHermetic => "positive_control_not_hermetic",
            FixtureCheckRefusal::ProjectionDeclarationAbsent { .. } => {
                "projection_declaration_absent"
            }
        }
    }
}

impl std::fmt::Display for FixtureCheckRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FixtureCheckRefusal::RowMalformed { decl, detail } => {
                write!(f, "fixture row `{decl}` is not a row the route can read: {detail}")
            }
            FixtureCheckRefusal::ManifestNotSingleModule { module_count } => write!(
                f,
                "the manifest names {module_count} modules and layer 1 of the fixture-row route \
                 compiles single-module fixtures; the multi-module instruments are layer 2's \
                 (diagnostic-census-fixtures-are-compiled-by-the-test-runner)"
            ),
            FixtureCheckRefusal::EntryPathNotTheFixturePath {
                entry,
                module_path,
                fixture_path,
            } => write!(
                f,
                "the fixture module enters the compile at '{module_path}' and the manifest's entry \
                 is '{entry}'; the emit-check surface compiles the fixture at '{fixture_path}', \
                 which is the path the render selection identifies it by"
            ),
            FixtureCheckRefusal::FixtureFileUnreadable { read_from, cause } => write!(
                f,
                "the tree-file fixture '{read_from}' could not be read: {cause}"
            ),
            FixtureCheckRefusal::ReadPathNotEmitted { read_path, emitted } => write!(
                f,
                "the compile was clean and emitted {} file(s) ({}); the expected file '{read_path}' \
                 is not among them",
                emitted.len(),
                emitted.join(", ")
            ),
            FixtureCheckRefusal::CompileRefused { cause } => {
                write!(f, "the fixture compile refused: {cause}")
            }
            FixtureCheckRefusal::CensusNotRunnable { cause } => write!(
                f,
                "the census could not be taken; the compile did not answer, so no histogram was \
                 observed and none may be read as clean: {cause}"
            ),
            FixtureCheckRefusal::CensusPairNotRunnable { side, cause } => write!(
                f,
                "the census pair could not be decided: the '{side}' side's census could not be \
                 taken, so there is no operand to relate the other to, and no equal-or-differing \
                 verdict may be read from it: {cause}"
            ),
            FixtureCheckRefusal::MultiModuleTreeFileUnsupported { read_from } => write!(
                f,
                "a module of a multi-module census manifest reads its bytes from the tree file \
                 '{read_from}'; the multi-module census arm reads inline module bodies, so the \
                 harness refuses rather than compile a manifest with an unread member"
            ),
            FixtureCheckRefusal::ManifestArmUnsupported {
                module_count,
                arm,
            } => write!(
                f,
                "a hermetic manifest of {module_count} module(s) asked for the '{arm}' arm, which \
                 the host realization does not render (it lists emitted-file paths, not their \
                 contents, and owns no render selection or second-source pair); the realized \
                 hermetic arms are the census and the completed-emission control"
            ),
            FixtureCheckRefusal::PositiveControlNotHermetic => write!(
                f,
                "a completed/emitted/module-count positive control was asked of the measure-armed \
                 single-source fold, which renders nothing and so reports no emitted files and no \
                 module count; positive emission controls belong on a hermetic manifest"
            ),
            FixtureCheckRefusal::ProjectionDeclarationAbsent {
                owner_module,
                declaration_name,
            } => write!(
                f,
                "the resolved registry has no declaration `{owner_module}::{declaration_name}`; a \
                 projection check over an absent subject is the harness's error, not a did-not-hold"
            ),
        }
    }
}

#[cfg(test)]
pub(crate) fn reset_process_shared_index_for_test() {
    PROCESS_RESOLVE_INDEX.with(|s| {
        *s.borrow_mut() = Default::default();
    });
    PROCESS_RESOLVE_STORE.with(|s| s.borrow_mut().clear());
}


#[derive(Clone)]
pub(crate) struct ParseCacheEntry {
    parse_result: Rc<v1_compiler_parse::ParseResult>,
    newline_index: Rc<NewlineIndex>,
}

pub struct MultiEntryIndex {
    generation: u64,
    source_files: ModuleSourceIndex,
    module_graph_facts: ModuleGraphFactsLive,
    typed_module_cache:
        RefCell<std::collections::HashMap<String, Rc<v1_compiler_infer::TypecheckModuleResult>>>,
    typed_cache_evictions: Cell<u64>,
    typed_cache_evicted_keys: RefCell<std::collections::HashSet<String>>,
    typed_cache_readmissions: Cell<u64>,
    memory_stall_window: RefCell<Option<MemoryStallWindowStart>>,
    typed_module_cache_cap: std::cell::OnceCell<Result<usize, String>>,
    source_hash_by_file: RefCell<std::collections::HashMap<String, String>>,
    module_source_identity: RefCell<std::collections::HashMap<String, String>>,
    intern_table: RefCell<Rc<InternTable>>,
    parse_cache: RefCell<std::collections::HashMap<String, ParseCacheEntry>>,
    normalize_diag_cache: RefCell<std::collections::HashMap<String, Rc<im::Vector<Rc<ErrorNode>>>>>,
    source_roots: Vec<String>,
    pool_parse: RefCell<Option<Rc<PoolParse>>>,
    reference_pool_names: RefCell<Option<Rc<entry_resolve::ReferencePoolNames>>>,
    tree_bare_census: RefCell<std::collections::HashMap<String, Rc<SymbolIndex>>>,
    entry_closure_sources: RefCell<HashMap<String, Vec<Rc<v1_compiler_compile::SourceFile>>>>,
    both_closure_edges: RefCell<Option<Rc<BothClosureEdgeIndex>>>,
    #[cfg(test)]
    scratch_underlay: RefCell<Option<Rc<MultiEntryIndex>>>,
    #[cfg(test)]
    underlay_identity: RefCell<Option<Option<String>>>,
    pool_module_names: std::cell::OnceCell<Rc<HashSet<String>>>,
    pool_path_lookup: std::cell::OnceCell<Rc<HashMap<String, Rc<v1_compiler_compile::SourceFile>>>>,
    acquired_syntax: provider_acquire::ParsedSources,
    reference_reading_parses: Cell<usize>,
    parsed_references:
        RefCell<HashMap<String, Result<Rc<entry_resolve::ParsedFileReferences>, String>>>,
    resolved_graph_memo: RefCell<
        HashMap<
            String,
            (
                Rc<v1_compiler_compile::ResolvedGraph>,
                Rc<HashMap<String, Rc<NewlineIndex>>>,
                Rc<im::Vector<Rc<ErrorNode>>>,
            ),
        >,
    >,
}

#[track_caller]
pub fn build_multi_entry_index(source_roots: &[String]) -> MultiEntryIndex {
    #[cfg(test)]
    yield_live_pool_before_building_another();
    new_multi_entry_index_shell(
        try_build_module_index(source_roots)
            .unwrap_or_else(|refusal| refuse_module_index_build(&refusal)),
        source_roots,
    )
}

#[track_caller]
fn build_multi_entry_index_primary_precedence(source_roots: &[String]) -> MultiEntryIndex {
    #[cfg(test)]
    yield_live_pool_before_building_another();
    new_multi_entry_index_shell(
        try_build_module_index_primary_precedence(source_roots)
            .unwrap_or_else(|refusal| refuse_module_index_build(&refusal)),
        source_roots,
    )
}

#[cfg(any(test, feature = "interp_test_witness"))]
pub fn clear_resolved_graph_memo_for_test(index: &MultiEntryIndex) {
    index.resolved_graph_memo.borrow_mut().clear();
}

/// Monotone per-process index identity.
///
/// The manifest's subject must be minted by the thing that PRODUCED the facts, never handed in by
/// a caller. A caller-supplied string can be paired with facts from any workspace — the comparison
/// then proves only that two strings match, which is the shape of the question it was meant to
/// answer. A counter is opaque, unforgeable from outside, and distinguishes two indices built over
/// byte-identical source roots, which a content hash of the roots would not.
fn next_index_generation() -> u64 {
    static NEXT: AtomicU64 = AtomicU64::new(1);
    NEXT.fetch_add(1, Ordering::Relaxed)
}

#[cfg(test)]
pub(crate) fn scratch_underlay_identity_proof(
    scratch: &MultiEntryIndex,
    base: &MultiEntryIndex,
) -> Result<(), String> {
    if scratch.source_files.len() != base.source_files.len() {
        CENSUS_COST_IDENTITY_REFUSALS.fetch_add(1, Ordering::Relaxed);
        return Err(format!(
            "scratch underlay identity refused: scratch maps {} module paths, its underlay maps {}",
            scratch.source_files.len(),
            base.source_files.len()
        ));
    }
    for (path, source) in scratch.source_files.iter() {
        match base.source_files.get(path) {
            Some(base_source) if Rc::ptr_eq(source, base_source) => {}
            Some(_) => {
                CENSUS_COST_IDENTITY_REFUSALS.fetch_add(1, Ordering::Relaxed);
                return Err(format!(
                    "scratch underlay identity refused: {path} is a different source value than \
                     the underlay's, so the underlay cannot answer for this scratch"
                ));
            }
            None => {
                CENSUS_COST_IDENTITY_REFUSALS.fetch_add(1, Ordering::Relaxed);
                return Err(format!(
                    "scratch underlay identity refused: scratch maps {path}, the underlay does not"
                ));
            }
        }
    }
    if scratch.module_graph_facts.build_id != base.module_graph_facts.build_id {
        CENSUS_COST_IDENTITY_REFUSALS.fetch_add(1, Ordering::Relaxed);
        return Err(format!(
            "scratch underlay identity refused: scratch's graph facts were built by scan {} and \
             the underlay's by scan {}, so reading through would mix two scans of the pool",
            scratch.module_graph_facts.build_id, base.module_graph_facts.build_id
        ));
    }
    Ok(())
}

#[cfg(test)]
pub(crate) fn scratch_underlay_if_proven(
    index: &MultiEntryIndex,
) -> Result<Option<Rc<MultiEntryIndex>>, String> {
    let base = index.scratch_underlay.borrow().clone();
    let Some(base) = base else { return Ok(None) };
    let memo = index.underlay_identity.borrow().clone();
    if let Some(verdict) = memo {
        return match verdict {
            None => Ok(Some(base)),
            Some(reason) => Err(reason),
        };
    }
    let verdict = scratch_underlay_identity_proof(index, &base);
    *index.underlay_identity.borrow_mut() = Some(verdict.as_ref().err().cloned());
    verdict?;
    Ok(Some(base))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MultiEntryIndexBuildKind {
    NameSetIndex,
    ScratchCachesOverExistingSet,
}

#[derive(Clone, Debug)]
pub(crate) struct MultiEntryIndexBuild {
    pub(crate) name_set_digest: u64,
    pub(crate) modules: usize,
    pub(crate) site: String,
    pub(crate) kind: MultiEntryIndexBuildKind,
}

static MULTI_ENTRY_INDEX_BUILDS: std::sync::Mutex<Vec<MultiEntryIndexBuild>> =
    std::sync::Mutex::new(Vec::new());

pub(crate) fn record_multi_entry_index_site(
    site: &std::panic::Location<'_>,
    source_files: &ModuleSourceIndex,
    kind: MultiEntryIndexBuildKind,
) {
    use std::hash::{Hash, Hasher};
    let mut pool: Vec<(&String, &String)> = source_files
        .iter()
        .map(|(name, sf)| (name, &sf.path))
        .collect();
    pool.sort();
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    pool.hash(&mut hasher);
    if let Ok(mut builds) = MULTI_ENTRY_INDEX_BUILDS.lock() {
        builds.push(MultiEntryIndexBuild {
            name_set_digest: hasher.finish(),
            modules: pool.len(),
            site: format!("{}:{}", site.file(), site.line()),
            kind,
        });
    }
}

pub(crate) fn multi_entry_index_builds() -> Vec<MultiEntryIndexBuild> {
    MULTI_ENTRY_INDEX_BUILDS
        .lock()
        .map(|builds| builds.clone())
        .unwrap_or_default()
}

pub(crate) fn multi_entry_index_sharing_control(
    builds: &[MultiEntryIndexBuild],
) -> Result<usize, String> {
    let mut by_set: BTreeMap<u64, Vec<&MultiEntryIndexBuild>> = BTreeMap::new();
    for build in builds {
        if build.kind != MultiEntryIndexBuildKind::NameSetIndex {
            continue;
        }
        by_set.entry(build.name_set_digest).or_default().push(build);
    }
    let repeated: Vec<String> = by_set
        .values()
        .filter(|group| group.len() > 1)
        .map(|group| {
            format!(
                "modules={} built={} sites={:?}",
                group[0].modules,
                group.len(),
                group.iter().map(|b| b.site.as_str()).collect::<Vec<_>>()
            )
        })
        .collect();
    if !repeated.is_empty() {
        return Err(format!(
            "MultiEntryIndexBuiltTwiceForOneNameSet: {} -- one module-name set indexed more than \
             once, so its files' reference readings were parsed again per index",
            repeated.join("; ")
        ));
    }
    Ok(by_set.len())
}

struct PoolParse {
    nodes_by_file: Vec<(String, Rc<Node>)>,
    combined_si: Rc<HashMap<String, Rc<NewlineIndex>>>,
}

fn closure_path_to_authored_name_map<'a>(
    closure_modules: &[Rc<v1_compiler_resolve::ResolvedModule>],
    closure_names: &'a [String],
) -> HashMap<String, &'a str> {
    closure_modules
        .iter()
        .zip(closure_names.iter())
        .map(|(resolved, name)| {
            (
                workspace_relative_repo_path(&resolved.module.span.file),
                name.as_str(),
            )
        })
        .collect()
}

fn typed_key_dependency_hash_not_ready(err: &str) -> bool {
    err.contains("typed-module content key refused:") && err.contains("has no interface hash yet")
}

fn note_interface_hash(
    interface_hash_by_name: &mut std::collections::HashMap<String, String>,
    mod_name: &str,
    tc_result: &Rc<v1_compiler_infer::TypecheckModuleResult>,
) {
    interface_hash_by_name.insert(
        mod_name.to_string(),
        tc_result
            .typed
            .interface
            .summary
            .interface_hash
            .digest
            .clone(),
    );
}

const MEASUREMENT_UNREADABLE_CAUSE: &str = "no /proc/self/status";

fn measurement_human_bytes(bytes: u64) -> String {
    let tenths = (bytes.saturating_mul(10)) / 1_073_741_824;
    format!("{}.{} GiB", tenths / 10, tenths % 10)
}

pub fn render_peak_rss_line_mirror(label: &str, rss_bytes: Option<u64>, emoji: bool) -> String {
    render_peak_rss_line_mirror_with_cause(label, rss_bytes, MEASUREMENT_UNREADABLE_CAUSE, emoji)
}

pub fn render_peak_rss_line_mirror_with_cause(
    label: &str,
    rss_bytes: Option<u64>,
    unreadable_cause: &str,
    emoji: bool,
) -> String {
    let glyph = if emoji { "🕐" } else { "◷" };
    let rss = match rss_bytes {
        Some(b) => measurement_human_bytes(b),
        None => format!("unreadable ({unreadable_cause})"),
    };
    format!("{glyph} {label} — {rss}")
}

const TYPECHECK_MINUTE_SWITCH_SECONDS: u64 = 90;

fn typecheck_emoji() -> bool {
    std::env::var("GITHUB_ACTIONS").as_deref() == Ok("true")
}

fn typecheck_human_duration(ms: u64) -> String {
    if ms < 1_000 {
        format!("{ms}ms")
    } else if ms < TYPECHECK_MINUTE_SWITCH_SECONDS * 1_000 {
        format!("{} seconds", ms / 1_000)
    } else {
        format!("{} minutes", ms / 60_000)
    }
}

/// Mirror of `gunbc.observation_seed_render.typecheck_concluded_line`.
pub fn render_typecheck_concluded_line_mirror(
    module_path: &str,
    elapsed_ms: u64,
    emoji: bool,
) -> String {
    let glyph = if emoji { "✅" } else { "✓" };
    format!(
        "{glyph} typecheck {module_path} done in {}",
        typecheck_human_duration(elapsed_ms)
    )
}

const TYPED_MODULE_BYTES_PER_ENTRY_ESTIMATE: u64 = 3145728;
const TYPED_MODULE_CACHE_MAX_ENTRIES_FLOOR: usize = 100;
const TYPED_MODULE_CACHE_MAX_ENTRIES_CEIL: usize = 4000;

fn enforce_typed_cache_entry_cap(index: &MultiEntryIndex) -> Result<(), String> {
    let cap = typed_module_cache_cap(index)?;
    let mut cache = index.typed_module_cache.borrow_mut();
    let mut evicted = 0u64;
    while cache.len() > cap {
        let Some(key) = cache.keys().next().cloned() else {
            break;
        };
        cache.remove(&key);
        index.typed_cache_evicted_keys.borrow_mut().insert(key);
        evicted += 1;
    }
    drop(cache);
    if evicted > 0 {
        let total = index.typed_cache_evictions.get() + evicted;
        index.typed_cache_evictions.set(total);
        eprintln!(
            "[floor-drain] typed_cache_eviction: evicted={evicted} cap={cap} total_evictions={total}"
        );
    }
    Ok(())
}

fn index_get_typed(
    index: &MultiEntryIndex,
    typed_key: &str,
) -> Result<Option<Rc<v1_compiler_infer::TypecheckModuleResult>>, String> {
    Ok(index.typed_module_cache.borrow().get(typed_key).cloned())
}

fn check_index_module_source_identity(
    index: &MultiEntryIndex,
    mod_name: &str,
    decl_file: &str,
) -> Result<(), String> {
    check_module_source_identity_map(
        &mut index.module_source_identity.borrow_mut(),
        mod_name,
        decl_file,
    )
}

pub(crate) struct MemoryStallWindowStart {
    started: std::time::Instant,
    major_faults: u64,
    self_user_cpu_ms: u64,
    cache_evictions: u64,
    cache_readmissions: u64,
}

fn memory_stall_check(index: &MultiEntryIndex, mod_name: &str) -> Result<(), String> {
    let (Some(now_faults), Some(now_cpu_ms)) = (
        crate::memory_governor::self_major_faults(),
        crate::memory_governor::self_user_cpu_ms(),
    ) else {
        return Ok(());
    };
    let evictions = index.typed_cache_evictions.get();
    let readmissions = index.typed_cache_readmissions.get();
    let mut window = index.memory_stall_window.borrow_mut();
    let Some(start) = window.as_ref() else {
        *window = Some(MemoryStallWindowStart {
            started: std::time::Instant::now(),
            major_faults: now_faults,
            self_user_cpu_ms: now_cpu_ms,
            cache_evictions: evictions,
            cache_readmissions: readmissions,
        });
        return Ok(());
    };
    let observation = crate::memory_governor::MemoryStallObservation {
        window_wall_ms: start.started.elapsed().as_millis() as u64,
        major_faults_in_window: now_faults.saturating_sub(start.major_faults),
        self_user_cpu_ms_in_window: now_cpu_ms.saturating_sub(start.self_user_cpu_ms),
        cache_evictions_in_window: evictions.saturating_sub(start.cache_evictions),
        cache_readmissions_in_window: readmissions.saturating_sub(start.cache_readmissions),
    };
    match crate::memory_governor::memory_stall_verdict(observation) {
        crate::memory_governor::MemoryStallVerdict::StallWindowOpen { .. } => Ok(()),
        crate::memory_governor::MemoryStallVerdict::ProgressUnderMemoryAdmissible { .. } => {
            *window = Some(MemoryStallWindowStart {
                started: std::time::Instant::now(),
                major_faults: now_faults,
                self_user_cpu_ms: now_cpu_ms,
                cache_evictions: evictions,
                cache_readmissions: readmissions,
            });
            Ok(())
        }
        refusal @ crate::memory_governor::MemoryStallVerdict::StallRefusedPageThrash { .. } => {
            let (budget, source) = crate::memory_governor::read_host_budget_bytes();
            Err(format!(
                "{} (while typechecking module '{mod_name}'; admitted budget={} bytes, \
                 source={source})",
                crate::memory_governor::memory_stall_refusal_pressure_text(&refusal),
                budget
                    .map(|b| b.to_string())
                    .unwrap_or_else(|| "unreadable".into()),
            ))
        }
    }
}

fn index_insert_typed(
    index: &MultiEntryIndex,
    typed_key: String,
    result: Rc<v1_compiler_infer::TypecheckModuleResult>,
) -> Result<Rc<v1_compiler_infer::TypecheckModuleResult>, String> {
    index
        .typed_module_cache
        .borrow_mut()
        .insert(typed_key, result.clone());
    enforce_typed_cache_entry_cap(index)?;
    Ok(result)
}

fn seed_kernel_intern_names(table: Rc<InternTable>) -> Rc<InternTable> {
    let mut t = table;
    for name in v1_rt::map_keys(&kernel_type_set()).iter().cloned() {
        t = intern(t, name).table.clone();
    }
    for name in ["Optional", "Present", "Absent", "value", "none"] {
        t = intern(t, name.to_string()).table.clone();
    }
    for name in v1_rt::map_keys(&compiler_recursive_types()).iter().cloned() {
        t = intern(t, name).table.clone();
    }
    t
}

/// Per-entry stage attribution for the one-lump `resolve_nanos` (run-stability
/// throughline): per-entry resolve cost
/// was a single undifferentiated number, so which stage to memoize at module grain
/// could not be chosen by receipt. Filled per entry by `resolve_entry_with_parse_cache`
/// (reconcile internals accumulate their own rows) through a worker-local slot — each
/// floor worker resolves its entries sequentially on its own thread, so a thread-local
/// is per-worker-correct at width > 1, where a process-global last-writer-wins sampler
/// would be explicitly not attribution.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ResolveStageNanos {
    pub load: u128,
    pub parse: u128,
    pub resolve: u128,
    pub normalize: u128,
    pub typecheck_compute: u128,
    pub parent_envs: u128,
    pub reconcile_assembly: u128,
    pub ownership: u128,
    // Assembly sub-rows (floor batch-3 lane, 2026-07-25). `reconcile_assembly` was one
    // undifferentiated number covering ~96% of the discovery-corpus resolve wall — the same
    // condition this struct's own doc-comment was written to end one level up, so the split
    // is the same move applied to its own residue. These rows located
    // `rewire_type_env_import_str_binding_identity` as 58% of the wall.
    // Like `[gantt]` / `[pre-entry]`, this is a host-side stderr projection.
    /// `module_schedule_batches` — antichain schedule build over the closure.
    pub assembly_schedule: u128,
    pub assembly_probe: u128,
    pub assembly_graph: u128,
    pub assembly_symbol_index: u128,
    pub assembly_variant_base: u128,
    pub assembly_root_symbol_index: u128,
    pub assembly_root_variant_base: u128,
    pub assembly_environment: u128,
    pub assembly_diagnostics: u128,
    pub assembly_registry: u128,
    pub assembly_services: u128,
    pub assembly_rewire: u128,
    pub assembly_rewire_type_env: u128,
    pub assembly_rewire_func_env: u128,
    pub assembly_emit_info: u128,
    pub load_reference_scan: u128,
    pub load_reference_scan_bytes: u128,
    pub load_reference_scan_calls: u128,
    pub load_import_closure: u128,
    pub load_pool_reference_closure: u128,
    pub load_fixpoint_rounds: u128,
    pub load_layout_ancestor_closure: u128,
    pub load_layout_ancestor_probes: u128,
    pub edge_index_builds: u128,
    pub edge_index_source_files: u128,
    pub edge_index_ref_half: u128,
    pub edge_index_closure_expand: u128,
    pub edge_index_closure_expand_calls: u128,
    pub edge_index_tree_census_misses: u128,
    pub edge_index_tree_census_miss_nanos: u128,
    pub pool_parse: u128,
    pub pool_parse_builds: u128,
    pub pool_parse_modules: u128,
    pub edge_index_publish: u128,
}

impl ResolveStageNanos {
    pub fn accumulate(&mut self, other: &ResolveStageNanos) {
        self.load += other.load;
        self.parse += other.parse;
        self.resolve += other.resolve;
        self.normalize += other.normalize;
        self.typecheck_compute += other.typecheck_compute;
        self.parent_envs += other.parent_envs;
        self.reconcile_assembly += other.reconcile_assembly;
        self.ownership += other.ownership;
        self.assembly_schedule += other.assembly_schedule;
        self.assembly_probe += other.assembly_probe;
        self.assembly_graph += other.assembly_graph;
        self.assembly_symbol_index += other.assembly_symbol_index;
        self.assembly_variant_base += other.assembly_variant_base;
        self.assembly_root_symbol_index += other.assembly_root_symbol_index;
        self.assembly_root_variant_base += other.assembly_root_variant_base;
        self.assembly_environment += other.assembly_environment;
        self.assembly_diagnostics += other.assembly_diagnostics;
        self.assembly_registry += other.assembly_registry;
        self.assembly_services += other.assembly_services;
        self.assembly_rewire += other.assembly_rewire;
        self.assembly_rewire_type_env += other.assembly_rewire_type_env;
        self.assembly_rewire_func_env += other.assembly_rewire_func_env;
        self.assembly_emit_info += other.assembly_emit_info;
        self.load_reference_scan += other.load_reference_scan;
        self.load_reference_scan_bytes += other.load_reference_scan_bytes;
        self.load_reference_scan_calls += other.load_reference_scan_calls;
        self.load_import_closure += other.load_import_closure;
        self.edge_index_builds += other.edge_index_builds;
        self.edge_index_source_files += other.edge_index_source_files;
        self.edge_index_ref_half += other.edge_index_ref_half;
        self.edge_index_closure_expand += other.edge_index_closure_expand;
        self.edge_index_closure_expand_calls += other.edge_index_closure_expand_calls;
        self.edge_index_tree_census_misses += other.edge_index_tree_census_misses;
        self.edge_index_tree_census_miss_nanos += other.edge_index_tree_census_miss_nanos;
        self.pool_parse += other.pool_parse;
        self.pool_parse_builds += other.pool_parse_builds;
        self.pool_parse_modules += other.pool_parse_modules;
        self.edge_index_publish += other.edge_index_publish;
        self.load_pool_reference_closure += other.load_pool_reference_closure;
        self.load_fixpoint_rounds += other.load_fixpoint_rounds;
        self.load_layout_ancestor_closure += other.load_layout_ancestor_closure;
        self.load_layout_ancestor_probes += other.load_layout_ancestor_probes;
    }

    pub fn attributed_total(&self) -> u128 {
        self.load
            + self.parse
            + self.resolve
            + self.normalize
            + self.typecheck_compute
            + self.parent_envs
            + self.reconcile_assembly
            + self.ownership
            + self.assembly_schedule
            + self.assembly_probe
            + self.assembly_graph
            + self.assembly_symbol_index
            + self.assembly_variant_base
            + self.assembly_root_symbol_index
            + self.assembly_root_variant_base
            + self.assembly_environment
            + self.assembly_diagnostics
            + self.assembly_registry
            + self.assembly_services
            + self.assembly_rewire_type_env
            + self.assembly_rewire_func_env
            + self.assembly_emit_info
    }

    fn reconcile_attributed_total(&self) -> u128 {
        self.typecheck_compute
            + self.parent_envs
            + self.assembly_schedule
            + self.assembly_probe
            + self.assembly_graph
            + self.assembly_symbol_index
            + self.assembly_variant_base
            + self.assembly_root_symbol_index
            + self.assembly_root_variant_base
            + self.assembly_environment
            + self.assembly_diagnostics
            + self.assembly_registry
            + self.assembly_services
            + self.assembly_rewire_type_env
            + self.assembly_rewire_func_env
            + self.assembly_emit_info
    }
}

thread_local! {
    static RESOLVE_STAGE_SLOT: std::cell::Cell<ResolveStageNanos> =
        const { std::cell::Cell::new(ResolveStageNanos {
            load: 0,
            parse: 0,
            resolve: 0,
            normalize: 0,
            typecheck_compute: 0,
            parent_envs: 0,
            reconcile_assembly: 0,
            ownership: 0,
            assembly_schedule: 0,
            assembly_probe: 0,
            assembly_graph: 0,
            assembly_symbol_index: 0,
            assembly_variant_base: 0,
            assembly_root_symbol_index: 0,
            assembly_root_variant_base: 0,
            assembly_environment: 0,
            assembly_diagnostics: 0,
            assembly_registry: 0,
            assembly_services: 0,
            assembly_rewire: 0,
            assembly_rewire_type_env: 0,
            assembly_rewire_func_env: 0,
            assembly_emit_info: 0,
            load_reference_scan: 0,
            load_reference_scan_bytes: 0,
            load_reference_scan_calls: 0,
            load_import_closure: 0,
            load_pool_reference_closure: 0,
            load_fixpoint_rounds: 0,
            load_layout_ancestor_closure: 0,
            load_layout_ancestor_probes: 0,
            edge_index_builds: 0,
            edge_index_source_files: 0,
            edge_index_ref_half: 0,
            edge_index_closure_expand: 0,
            edge_index_closure_expand_calls: 0,
            edge_index_tree_census_misses: 0,
            edge_index_tree_census_miss_nanos: 0,
            pool_parse: 0,
            pool_parse_builds: 0,
            pool_parse_modules: 0,
            edge_index_publish: 0,
        }) };
}

thread_local! {
    static RESOLVE_STAGE_TOTAL: std::cell::RefCell<ResolveStageNanos> =
        std::cell::RefCell::new(ResolveStageNanos::default());
}

fn nanos_net_of_pool_parse<T>(f: impl FnOnce() -> T) -> (T, u128) {
    let before = resolve_stage_slot_snapshot().pool_parse;
    let started = std::time::Instant::now();
    let out = f();
    let elapsed = started.elapsed().as_nanos();
    let pool = resolve_stage_slot_snapshot()
        .pool_parse
        .saturating_sub(before);
    (out, elapsed.saturating_sub(pool))
}

pub(crate) const CLI_RUN_EXCLUSIVE_COST_PARTITION_SCAFFOLD_MARKER: &str =
    "cli_run_exclusive_cost_partition_probe";

#[derive(Debug, Clone, Copy, Default)]
pub struct ResolveSpanAccount {
    pub span_nanos: u128,
    pub spans: u64,
    pub nested_spans: u64,
    depth: u32,
}

thread_local! {
    static RESOLVE_SPAN_ACCOUNT: std::cell::Cell<ResolveSpanAccount> =
        const { std::cell::Cell::new(ResolveSpanAccount {
            span_nanos: 0,
            spans: 0,
            nested_spans: 0,
            depth: 0,
        }) };
    static RESOLVE_SPAN_BY_ENTRY: std::cell::RefCell<HashMap<String, (u64, u128)>> =
        std::cell::RefCell::new(HashMap::new());
    static RESOLVE_STAGE_BY_ENTRY: std::cell::RefCell<HashMap<String, ResolveStageNanos>> =
        std::cell::RefCell::new(HashMap::new());
}

#[derive(Debug, Clone)]
pub struct CostPartitionRow {
    pub name: &'static str,
    pub nanos: u128,
}

#[derive(Debug, Clone)]
pub struct InclusiveCostRow {
    pub name: &'static str,
    pub nanos: u128,
    pub contained_in: &'static str,
}

#[derive(Debug, Clone)]
pub enum CostAccountingVerdict {
    Reconciled {
        residual_nanos: u128,
        tolerance_nanos: u128,
    },
    Refused { cause: CostAccountingRefusal },
}

#[derive(Debug, Clone)]
pub enum CostAccountingRefusal {
    OverAttributed {
        sum_exclusive_nanos: u128,
        parent_span_nanos: u128,
    },
    NestedSpanAttribution { nested_spans: u64 },
    NoSpans,
    InSpanExceedsThread {
        stage: &'static str,
        in_span_nanos: u128,
        thread_nanos: u128,
    },
}

#[derive(Debug, Clone)]
pub struct ExclusiveCostPartition {
    pub basis: &'static str,
    pub parent_span_nanos: u128,
    pub spans: u64,
    pub nested_spans: u64,
    pub exclusive: Vec<CostPartitionRow>,
    pub out_of_span: Vec<CostPartitionRow>,
    pub inclusive: Vec<InclusiveCostRow>,
    pub remainder_nanos: u128,
    pub verdict: CostAccountingVerdict,
    pub load_reference_scan_bytes: u128,
    pub load_reference_scan_calls: u128,
    pub edge_index_builds: u128,
    pub edge_index_source_files: u128,
    pub edge_index_closure_expand_calls: u128,
    pub edge_index_tree_census_misses: u128,
    pub pool_parse_builds: u128,
    pub pool_parse_modules: u128,
    pub load_fixpoint_rounds: u128,
    pub load_layout_ancestor_closure: u128,
    pub load_layout_ancestor_probes: u128,
    pub span_rows_by_entry: Vec<(String, u64, u128, ResolveStageNanos)>,
}

impl ExclusiveCostPartition {
    pub fn sum_exclusive_nanos(&self) -> u128 {
        self.exclusive.iter().map(|r| r.nanos).sum()
    }

    pub fn share_of_parent(&self, name: &str) -> Option<f64> {
        match self.verdict {
            CostAccountingVerdict::Reconciled { .. } if self.parent_span_nanos > 0 => self
                .exclusive
                .iter()
                .find(|r| r.name == name)
                .map(|r| r.nanos as f64 / self.parent_span_nanos as f64),
            _ => None,
        }
    }
}

pub fn exclusive_cost_partition() -> ExclusiveCostPartition {
    let account = resolve_span_account();
    let mut in_span = ResolveStageNanos::default();
    for entry_rows in resolve_stage_rows_by_entry().values() {
        in_span.accumulate(entry_rows);
    }
    let totals = resolve_stage_totals();
    let basis = "summed_top_level_resolve_span_nanos";
    let args = |st: &ResolveStageNanos| {
        exclusive_cost_partition_from(
            st,
            basis,
            account.span_nanos,
            account.spans,
            account.nested_spans,
            resolve_span_rows_by_entry(),
        )
    };
    let partition = args(&in_span);
    let whole = args(&totals);
    let (out_of_span, verdict) = match out_of_span_rows(&whole.exclusive, &partition.exclusive) {
        Ok(rows) => (rows, partition.verdict),
        Err(cause) => (
            Vec::new(),
            match partition.verdict {
                CostAccountingVerdict::Reconciled { .. } => {
                    CostAccountingVerdict::Refused { cause }
                }
                refused => refused,
            },
        ),
    };
    ExclusiveCostPartition {
        exclusive: partition.exclusive,
        remainder_nanos: partition.remainder_nanos,
        verdict,
        out_of_span,
        ..whole
    }
}

fn out_of_span_rows(
    thread: &[CostPartitionRow],
    in_span: &[CostPartitionRow],
) -> Result<Vec<CostPartitionRow>, CostAccountingRefusal> {
    let mut rows = Vec::new();
    for (all, inside) in thread.iter().zip(in_span.iter()) {
        match all.nanos.checked_sub(inside.nanos) {
            Some(0) => {}
            Some(outside) => rows.push(CostPartitionRow {
                name: all.name,
                nanos: outside,
            }),
            None => {
                return Err(CostAccountingRefusal::InSpanExceedsThread {
                    stage: all.name,
                    in_span_nanos: inside.nanos,
                    thread_nanos: all.nanos,
                })
            }
        }
    }
    Ok(rows)
}

pub fn exclusive_cost_partition_from(
    st: &ResolveStageNanos,
    basis: &'static str,
    parent_span_nanos: u128,
    spans: u64,
    nested_spans: u64,
    span_rows_by_entry: Vec<(String, u64, u128, ResolveStageNanos)>,
) -> ExclusiveCostPartition {
    let account = ResolveSpanAccount {
        span_nanos: parent_span_nanos,
        spans,
        nested_spans,
        depth: 0,
    };

    let exclusive = vec![
        CostPartitionRow {
            name: "load",
            nanos: st.load,
        },
        CostPartitionRow {
            name: "parse",
            nanos: st.parse,
        },
        CostPartitionRow {
            name: "resolve_modules",
            nanos: st.resolve,
        },
        CostPartitionRow {
            name: "normalize",
            nanos: st.normalize,
        },
        CostPartitionRow {
            name: "typecheck_compute",
            nanos: st.typecheck_compute,
        },
        CostPartitionRow {
            name: "parent_envs",
            nanos: st.parent_envs,
        },
        CostPartitionRow {
            name: "assembly_schedule",
            nanos: st.assembly_schedule,
        },
        CostPartitionRow {
            name: "assembly_probe",
            nanos: st.assembly_probe,
        },
        CostPartitionRow {
            name: "assembly_graph",
            nanos: st.assembly_graph,
        },
        CostPartitionRow {
            name: "assembly_symbol_index",
            nanos: st.assembly_symbol_index,
        },
        CostPartitionRow {
            name: "pool_parse",
            nanos: st.pool_parse,
        },
        CostPartitionRow {
            name: "assembly_variant_base",
            nanos: st.assembly_variant_base,
        },
        CostPartitionRow {
            name: "assembly_root_symbol_index",
            nanos: st.assembly_root_symbol_index,
        },
        CostPartitionRow {
            name: "assembly_root_variant_base",
            nanos: st.assembly_root_variant_base,
        },
        CostPartitionRow {
            name: "assembly_environment",
            nanos: st.assembly_environment,
        },
        CostPartitionRow {
            name: "assembly_diagnostics",
            nanos: st.assembly_diagnostics,
        },
        CostPartitionRow {
            name: "assembly_registry",
            nanos: st.assembly_registry,
        },
        CostPartitionRow {
            name: "assembly_services",
            nanos: st.assembly_services,
        },
        CostPartitionRow {
            name: "assembly_rewire_type_env",
            nanos: st.assembly_rewire_type_env,
        },
        CostPartitionRow {
            name: "assembly_rewire_func_env",
            nanos: st.assembly_rewire_func_env,
        },
        CostPartitionRow {
            name: "assembly_emit_info",
            nanos: st.assembly_emit_info,
        },
        CostPartitionRow {
            name: "reconcile_assembly",
            nanos: st.reconcile_assembly,
        },
        CostPartitionRow {
            name: "ownership",
            nanos: st.ownership,
        },
    ];
    let inclusive = vec![
        InclusiveCostRow {
            name: "load_reference_scan",
            nanos: st.load_reference_scan,
            contained_in: "load",
        },
        InclusiveCostRow {
            name: "load_import_closure",
            nanos: st.load_import_closure,
            contained_in: "load",
        },
        InclusiveCostRow {
            name: "load_pool_reference_closure",
            nanos: st.load_pool_reference_closure,
            contained_in: "load",
        },
        InclusiveCostRow {
            name: "load_layout_ancestor_closure",
            nanos: st.load_layout_ancestor_closure,
            contained_in: "load",
        },
        InclusiveCostRow {
            name: "edge_index_ref_half",
            nanos: st.edge_index_ref_half,
            contained_in: "load_pool_reference_closure",
        },
        InclusiveCostRow {
            name: "edge_index_closure_expand",
            nanos: st.edge_index_closure_expand,
            contained_in: "edge_index_ref_half",
        },
        InclusiveCostRow {
            name: "edge_index_tree_census_miss_nanos",
            nanos: st.edge_index_tree_census_miss_nanos,
            contained_in: "assembly_root_symbol_index",
        },
        InclusiveCostRow {
            name: "edge_index_publish",
            nanos: st.edge_index_publish,
            contained_in: "load_pool_reference_closure",
        },
    ];

    let sum_exclusive: u128 = exclusive.iter().map(|r| r.nanos).sum();
    let (remainder_nanos, verdict) = if account.spans == 0 {
        (
            0,
            CostAccountingVerdict::Refused {
                cause: CostAccountingRefusal::NoSpans,
            },
        )
    } else if account.nested_spans > 0 {
        (
            0,
            CostAccountingVerdict::Refused {
                cause: CostAccountingRefusal::NestedSpanAttribution {
                    nested_spans: account.nested_spans,
                },
            },
        )
    } else if sum_exclusive > account.span_nanos {
        (
            0,
            CostAccountingVerdict::Refused {
                cause: CostAccountingRefusal::OverAttributed {
                    sum_exclusive_nanos: sum_exclusive,
                    parent_span_nanos: account.span_nanos,
                },
            },
        )
    } else {
        let remainder = account.span_nanos - sum_exclusive;
        (
            remainder,
            CostAccountingVerdict::Reconciled {
                residual_nanos: 0,
                tolerance_nanos: 0,
            },
        )
    };

    ExclusiveCostPartition {
        basis,
        parent_span_nanos: account.span_nanos,
        spans: account.spans,
        nested_spans: account.nested_spans,
        exclusive,
        out_of_span: Vec::new(),
        inclusive,
        remainder_nanos,
        verdict,
        load_reference_scan_bytes: st.load_reference_scan_bytes,
        load_reference_scan_calls: st.load_reference_scan_calls,
        edge_index_builds: st.edge_index_builds,
        edge_index_source_files: st.edge_index_source_files,
        edge_index_closure_expand_calls: st.edge_index_closure_expand_calls,
        edge_index_tree_census_misses: st.edge_index_tree_census_misses,
        pool_parse_builds: st.pool_parse_builds,
        pool_parse_modules: st.pool_parse_modules,
        load_fixpoint_rounds: st.load_fixpoint_rounds,
        load_layout_ancestor_closure: st.load_layout_ancestor_closure,
        load_layout_ancestor_probes: st.load_layout_ancestor_probes,
        span_rows_by_entry,
    }
}

fn json_num(n: u128) -> String {
    n.to_string()
}

pub fn render_exclusive_cost_partition_json(
    p: &ExclusiveCostPartition,
    observations: &[(&str, u128)],
) -> String {
    let esc = crate::v1_compiler_emit_core_support::escape_json_string;
    let mut out = String::from("{\"basis\":\"");
    out.push_str(&esc(p.basis.to_string()));
    out.push_str("\",\"basis_note\":\"");
    out.push_str(&esc(
        "additive: each top-level resolve span's own duration, thread-sequential. \
         Elapsed wall is NOT additive over concurrent spans and is carried under \
         `observations`, never partitioned."
            .to_string(),
    ));
    out.push_str("\",\"parent_span_nanos\":");
    out.push_str(&json_num(p.parent_span_nanos));
    out.push_str(",\"spans\":");
    out.push_str(&p.spans.to_string());
    out.push_str(",\"nested_spans\":");
    out.push_str(&p.nested_spans.to_string());

    out.push_str(",\"exclusive\":{");
    for (i, row) in p.exclusive.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&esc(row.name.to_string()));
        out.push_str("\":");
        out.push_str(&json_num(row.nanos));
    }
    out.push('}');

    out.push_str(",\"out_of_span\":{");
    for (i, row) in p.out_of_span.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&esc(row.name.to_string()));
        out.push_str("\":");
        out.push_str(&json_num(row.nanos));
    }
    out.push('}');

    out.push_str(",\"sum_exclusive_nanos\":");
    out.push_str(&json_num(p.sum_exclusive_nanos()));
    out.push_str(",\"remainder_nanos\":");
    out.push_str(&json_num(p.remainder_nanos));

    out.push_str(",\"inclusive\":{");
    for (i, row) in p.inclusive.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&esc(row.name.to_string()));
        out.push_str("\":{\"nanos\":");
        out.push_str(&json_num(row.nanos));
        out.push_str(",\"contained_in\":\"");
        out.push_str(&esc(row.contained_in.to_string()));
        out.push_str("\"}");
    }
    out.push('}');

    out.push_str(",\"edge_index_construction\":{\"builds\":");
    out.push_str(&json_num(p.edge_index_builds));
    out.push_str(",\"source_files\":");
    out.push_str(&json_num(p.edge_index_source_files));
    out.push_str(",\"closure_expand_calls\":");
    out.push_str(&json_num(p.edge_index_closure_expand_calls));
    out.push_str(",\"tree_census_misses\":");
    out.push_str(&json_num(p.edge_index_tree_census_misses));
    out.push_str("}");

    out.push_str(",\"pool_parse\":{\"builds\":");
    out.push_str(&json_num(p.pool_parse_builds));
    out.push_str(",\"modules\":");
    out.push_str(&json_num(p.pool_parse_modules));
    out.push_str("}");

    out.push_str(",\"load_reference_scan_volume\":{\"bytes\":");
    out.push_str(&json_num(p.load_reference_scan_bytes));
    out.push_str(",\"calls\":");
    out.push_str(&json_num(p.load_reference_scan_calls));
    out.push_str(",\"fixpoint_rounds\":");
    out.push_str(&json_num(p.load_fixpoint_rounds));
    out.push_str(",\"layout_ancestor_closure\":");
    out.push_str(&json_num(p.load_layout_ancestor_closure));
    out.push_str(",\"layout_ancestor_probes\":");
    out.push_str(&json_num(p.load_layout_ancestor_probes));
    out.push('}');

    out.push_str(
        ",\"accounting_law\":\"parent_span_nanos == sum_exclusive_nanos + remainder_nanos\"",
    );
    out.push_str(",\"verdict\":");
    match &p.verdict {
        CostAccountingVerdict::Reconciled {
            residual_nanos,
            tolerance_nanos,
        } => {
            out.push_str("{\"state\":\"Reconciled\",\"residual_nanos\":");
            out.push_str(&json_num(*residual_nanos));
            out.push_str(",\"tolerance_nanos\":");
            out.push_str(&json_num(*tolerance_nanos));
            out.push('}');
        }
        CostAccountingVerdict::Refused { cause } => {
            out.push_str("{\"state\":\"Refused\",\"cause\":");
            match cause {
                CostAccountingRefusal::OverAttributed {
                    sum_exclusive_nanos,
                    parent_span_nanos,
                } => {
                    out.push_str("{\"kind\":\"OverAttributed\",\"sum_exclusive_nanos\":");
                    out.push_str(&json_num(*sum_exclusive_nanos));
                    out.push_str(",\"parent_span_nanos\":");
                    out.push_str(&json_num(*parent_span_nanos));
                    out.push_str(",\"excess_nanos\":");
                    out.push_str(&json_num(
                        sum_exclusive_nanos.saturating_sub(*parent_span_nanos),
                    ));
                    out.push('}');
                }
                CostAccountingRefusal::NestedSpanAttribution { nested_spans } => {
                    out.push_str("{\"kind\":\"NestedSpanAttribution\",\"nested_spans\":");
                    out.push_str(&nested_spans.to_string());
                    out.push('}');
                }
                CostAccountingRefusal::NoSpans => {
                    out.push_str("{\"kind\":\"NoSpans\"}");
                }
                CostAccountingRefusal::InSpanExceedsThread {
                    stage,
                    in_span_nanos,
                    thread_nanos,
                } => {
                    out.push_str("{\"kind\":\"InSpanExceedsThread\",\"stage\":");
                    out.push('"');
                    out.push_str(&esc(stage.to_string()));
                    out.push('"');
                    out.push_str(",\"in_span_nanos\":");
                    out.push_str(&json_num(*in_span_nanos));
                    out.push_str(",\"thread_nanos\":");
                    out.push_str(&json_num(*thread_nanos));
                    out.push('}');
                }
            }
            out.push_str(",\"shares_quotable\":false}");
        }
    }

    out.push_str(",\"span_nanos_by_entry\":[");
    for (i, (entry, spans, nanos, st)) in p.span_rows_by_entry.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push_str("{\"entry\":\"");
        out.push_str(&esc(entry.clone()));
        out.push_str("\",\"spans\":");
        out.push_str(&spans.to_string());
        out.push_str(",\"nanos\":");
        out.push_str(&json_num(*nanos));
        out.push_str(",\"exclusive\":{\"load\":");
        out.push_str(&json_num(st.load));
        out.push_str(",\"parse\":");
        out.push_str(&json_num(st.parse));
        out.push_str(",\"resolve_modules\":");
        out.push_str(&json_num(st.resolve));
        out.push_str(",\"normalize\":");
        out.push_str(&json_num(st.normalize));
        out.push_str(",\"typecheck_compute\":");
        out.push_str(&json_num(st.typecheck_compute));
        out.push_str(",\"parent_envs\":");
        out.push_str(&json_num(st.parent_envs));
        out.push_str(",\"reconcile_assembly\":");
        out.push_str(&json_num(st.reconcile_assembly));
        out.push_str(",\"ownership\":");
        out.push_str(&json_num(st.ownership));
        out.push_str("}}");
    }
    out.push(']');

    out.push_str(",\"observations\":{");
    for (i, (name, nanos)) in observations.iter().enumerate() {
        if i > 0 {
            out.push(',');
        }
        out.push('"');
        out.push_str(&esc((*name).to_string()));
        out.push_str("\":");
        out.push_str(&json_num(*nanos));
    }
    out.push_str("},\"observations_note\":\"");
    out.push_str(&esc(
        "Elapsed-wall figures from the surrounding receipts. They measure a DIFFERENT \
         universe than `parent_span_nanos` (witness-entry resolves only, or process wall \
         across concurrent workers) and are reported, never partitioned."
            .to_string(),
    ));
    out.push_str("\"}");
    out
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum ResolvedGraphMemoShare {
    Memoize,
    Ephemeral,
}

fn check_module_source_identity_map(
    registry: &mut std::collections::HashMap<String, String>,
    mod_name: &str,
    decl_file: &str,
) -> Result<(), String> {
    if let Some(prev_file) = registry.get(mod_name).cloned() {
        if prev_file != decl_file {
            return Err(format!(
                "co-residence collision: module '{mod_name}' resolved from two files \
                 ('{prev_file}' and '{decl_file}') in one process — one module, one authority \
                 (gunbc.design_argument::single_authority). The shared resolve store fails loud rather than silently serving \
                 a divergent module (resolver-graph-major-design.md §6.3)."
            ));
        }
        return Ok(());
    }
    registry.insert(mod_name.to_string(), decl_file.to_string());
    Ok(())
}

fn module_schedule_batches(
    modules: &[Rc<v1_compiler_resolve::ResolvedModule>],
    module_names: &[String],
    index: &MultiEntryIndex,
) -> (Vec<Vec<usize>>, HashSet<usize>) {
    let position: HashMap<&str, usize> = module_names
        .iter()
        .enumerate()
        .map(|(i, name)| (name.as_str(), i))
        .collect();
    let mut edges: Vec<(usize, usize)> = modules
        .iter()
        .enumerate()
        .flat_map(|(i, resolved)| {
            let position = &position;
            resolved
                .resolved_imports
                .iter()
                .filter_map(move |imp| position.get(imp.module_path.as_str()).map(|&src| (src, i)))
                .collect::<Vec<_>>()
        })
        .collect();
    let path_to_slot: HashMap<String, usize> = modules
        .iter()
        .enumerate()
        .map(|(i, resolved)| (workspace_relative_repo_path(&resolved.module.span.file), i))
        .collect();
    for (i, resolved) in modules.iter().enumerate() {
        let decl_file = workspace_relative_repo_path(&resolved.module.span.file);
        for dep_path in index
            .module_graph_facts
            .reference_only_direct_import_paths(&decl_file)
        {
            if let Some(&src) = path_to_slot.get(dep_path.as_str()) {
                edges.push((src, i));
            }
        }
    }
    let batches = schedule_batches_from_edges(modules.len(), &edges);
    let mut cycle_residue_slots = HashSet::new();
    if let Some(residue) = batches.last() {
        let scheduled_before_residue: usize = batches
            .iter()
            .take(batches.len().saturating_sub(1))
            .map(|b| b.len())
            .sum();
        if scheduled_before_residue < modules.len() && residue.len() > 1 {
            cycle_residue_slots.extend(residue.iter().copied());
        }
    }
    (batches, cycle_residue_slots)
}

fn schedule_batches_from_edges(n: usize, edges: &[(usize, usize)]) -> Vec<Vec<usize>> {
    let mut indegree: Vec<usize> = vec![0; n];
    let mut dependents: Vec<Vec<usize>> = vec![Vec::new(); n];
    let mut seen_edges: HashSet<(usize, usize)> = HashSet::new();
    for &(src, dependent) in edges {
        if src != dependent && seen_edges.insert((src, dependent)) {
            dependents[src].push(dependent);
            indegree[dependent] += 1;
        }
    }
    let mut batches: Vec<Vec<usize>> = Vec::new();
    let mut scheduled = vec![false; n];
    let mut frontier: Vec<usize> = (0..n).filter(|&i| indegree[i] == 0).collect();
    let mut scheduled_count = 0;
    while !frontier.is_empty() {
        for &i in &frontier {
            scheduled[i] = true;
        }
        scheduled_count += frontier.len();
        let mut next: Vec<usize> = Vec::new();
        for &i in &frontier {
            for &dep in &dependents[i] {
                indegree[dep] -= 1;
                if indegree[dep] == 0 {
                    next.push(dep);
                }
            }
        }
        next.sort_unstable();
        batches.push(std::mem::replace(&mut frontier, next));
    }
    if scheduled_count < n {
        batches.push((0..n).filter(|&i| !scheduled[i]).collect());
    }
    batches
}

#[cfg(test)]
mod module_schedule_batches_tests {
    use super::schedule_batches_from_edges;

    fn flat(batches: &[Vec<usize>]) -> Vec<usize> {
        batches.iter().flatten().copied().collect()
    }

    #[test]
    fn diamond_schedules_antichain_levels() {
        let batches = schedule_batches_from_edges(4, &[(0, 1), (0, 2), (1, 3), (2, 3)]);
        assert_eq!(batches, vec![vec![0], vec![1, 2], vec![3]]);
    }

    #[test]
    fn chain_is_one_node_per_batch_and_covers_every_node_once() {
        let batches = schedule_batches_from_edges(3, &[(0, 1), (1, 2)]);
        assert_eq!(batches, vec![vec![0], vec![1], vec![2]]);
        assert_eq!(flat(&batches), vec![0, 1, 2]);
    }

    #[test]
    fn duplicate_and_self_edges_do_not_deadlock() {
        let batches = schedule_batches_from_edges(2, &[(0, 1), (0, 1), (1, 1)]);
        assert_eq!(batches, vec![vec![0], vec![1]]);
    }

    #[test]
    fn cycle_residue_is_final_batch_in_original_order() {
        let batches = schedule_batches_from_edges(4, &[(1, 2), (2, 1), (2, 3)]);
        assert_eq!(batches, vec![vec![0], vec![1, 2, 3]]);
        let mut all = flat(&batches);
        all.sort_unstable();
        assert_eq!(all, vec![0, 1, 2, 3]);
    }

    #[test]
    fn within_level_order_is_original_relative_order() {
        let batches = schedule_batches_from_edges(3, &[]);
        assert_eq!(batches, vec![vec![0, 1, 2]]);
    }
}

fn finish_resolved_graph_assembly(
    modules: Rc<im::Vector<Rc<TypedModule>>>,
    diag_chunks: Vec<Rc<im::Vector<Rc<ErrorNode>>>>,
    demand_chunks: Vec<provider_acquire::ProviderDemands>,
    binding_fork_counts: (usize, usize),
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> Result<(Rc<ResolvedGraph>, provider_acquire::ProviderDemands), String> {
    let (same_tree_fork_count, cross_tree_fork_count) = binding_fork_counts;
    let registry_started = std::time::Instant::now();
    let item_registry = modules.iter().fold(v1_rt::rc_empty_map(), |acc, typed| {
        v1_rt::rc_map_merge(acc, typed.item_registry.clone())
    });
    resolve_stage_slot_add(|s| s.assembly_registry += registry_started.elapsed().as_nanos());
    let services_started = std::time::Instant::now();
    let effect_analysis =
        v1_compiler_infer::effect_analysis_with_key_realization(modules.clone(), item_registry);
    let (expanded_registry, incompleteness_diagnostics): (
        Rc<im::HashMap<String, Rc<ItemInfo>>>,
        Vec<Rc<ErrorNode>>,
    ) = match effect_analysis.as_ref() {
        crate::v1_compiler_infer_service::ServiceEffectAnalysis::EffectsComplete { registry } => {
            (registry.clone(), Vec::new())
        }
        crate::v1_compiler_infer_service::ServiceEffectAnalysis::EffectsIncomplete {
            partial,
            causes,
        } => (
            partial.clone(),
            v1_compiler_infer::effect_incompleteness_diagnostics(causes.clone())
                .iter()
                .cloned()
                .collect(),
        ),
    };
    resolve_stage_slot_add(|s| s.assembly_services += services_started.elapsed().as_nanos());
    let diagnostics_started = std::time::Instant::now();
    let diagnostics: Rc<im::Vector<Rc<ErrorNode>>> = Rc::new({
        let mut acc = im::Vector::new();
        for chunk in &diag_chunks {
            acc.extend(chunk.iter().cloned());
        }
        acc.extend(incompleteness_diagnostics.iter().cloned());
        acc
    });
    let total_fork_count = same_tree_fork_count + cross_tree_fork_count;
    if total_fork_count > 0 && floor_verbose() {
        eprintln!(
            "[binding-fork-ledger] same_tree={same_tree_fork_count} cross_tree={cross_tree_fork_count} total={total_fork_count}"
        );
    }
    resolve_stage_slot_add(|s| s.assembly_diagnostics += diagnostics_started.elapsed().as_nanos());
    let rewire_started = std::time::Instant::now();
    let rewire_index = modules.iter().cloned().fold(
        v1_rt::rc_empty_map::<String, Rc<v1_compiler_infer::TypedModule>>(),
        |acc, m| {
            v1_rt::rc_map_insert(
                acc,
                authored_name_at(source_indices.clone(), m.module.clone()),
                m.clone(),
            )
        },
    );
    let modules = v1_compiler_infer::rewire_type_env_parent_links(
        modules.clone(),
        rewire_index.clone(),
        source_indices.clone(),
    );
    resolve_stage_slot_add(|s| s.assembly_rewire_type_env += rewire_started.elapsed().as_nanos());
    let rewire3_started = std::time::Instant::now();
    let modules = v1_compiler_infer::rewire_func_env_parent_links(
        modules.clone(),
        rewire_index.clone(),
        source_indices.clone(),
    );
    resolve_stage_slot_add(|s| s.assembly_rewire_func_env += rewire3_started.elapsed().as_nanos());
    resolve_stage_slot_add(|s| s.assembly_rewire += rewire_started.elapsed().as_nanos());
    let graph_started = std::time::Instant::now();
    let graph = Rc::new(ResolvedGraph {
        modules,
        item_leaf_owner_modules: crate::v1_compiler_infer_items::leaf_owner_modules_from_registry(
            expanded_registry.clone(),
        ),
        item_registry: expanded_registry,
        diagnostics,
    });
    resolve_stage_slot_add(|s| s.assembly_graph += graph_started.elapsed().as_nanos());
    Ok((graph, provider_acquire::group_pass_demands(&demand_chunks)))
}

fn try_reconcile_all_cache_hits(
    closure_modules: &[Rc<v1_compiler_resolve::ResolvedModule>],
    closure_names: &[String],
    schedule: &[Vec<usize>],
    cycle_residue_slots: &HashSet<usize>,
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    index: &MultiEntryIndex,
) -> Result<Option<(Rc<ResolvedGraph>, provider_acquire::ProviderDemands)>, String> {
    let mut interface_hash_by_name: std::collections::HashMap<String, String> =
        std::collections::HashMap::with_capacity(closure_modules.len());
    let closure_name_set: std::collections::HashSet<&str> =
        closure_names.iter().map(|s| s.as_str()).collect();
    let closure_path_to_authored_name =
        closure_path_to_authored_name_map(closure_modules, closure_names);
    let mut results: Vec<Option<Rc<v1_compiler_infer::TypecheckModuleResult>>> =
        vec![None; closure_modules.len()];
    let probe_started = std::time::Instant::now();
    let mut pending: Vec<usize> = schedule.iter().flatten().copied().collect();
    let mut defer_pass = 0usize;
    while !pending.is_empty() {
        let mut next_pending = Vec::new();
        let mut progressed = false;
        for slot in pending.drain(..) {
            let resolved = &closure_modules[slot];
            let mod_name = &closure_names[slot];
            let decl_file = workspace_relative_repo_path(&resolved.module.span.file);
            check_index_module_source_identity(index, mod_name, &decl_file)?;
            let typed_key = match typed_module_content_key(
                index,
                resolved,
                mod_name,
                &interface_hash_by_name,
                &closure_name_set,
                &closure_path_to_authored_name,
                !cycle_residue_slots.contains(&slot),
            ) {
                Ok(key) => key,
                Err(ref e) if typed_key_dependency_hash_not_ready(e) => {
                    next_pending.push(slot);
                    continue;
                }
                Err(e) => return Err(e),
            };
            let Some(tc_result) = index_get_typed(index, &typed_key)? else {
                resolve_stage_slot_add(|s| s.assembly_probe += probe_started.elapsed().as_nanos());
                return Ok(None);
            };
            note_interface_hash(&mut interface_hash_by_name, mod_name, &tc_result);
            results[slot] = Some(tc_result);
            progressed = true;
        }
        if !progressed {
            defer_pass += 1;
            if defer_pass > next_pending.len().max(1) {
                let stuck: Vec<&str> = next_pending
                    .iter()
                    .map(|&slot| closure_names[slot].as_str())
                    .collect();
                return Err(format!(
                    "typed-module all-hits probe refused: reference-derived schedule ordering \
                     cycle among {} module(s): {}",
                    stuck.len(),
                    stuck.join(", ")
                ));
            }
            pending = next_pending;
        } else {
            defer_pass = 0;
            pending = next_pending;
        }
    }

    resolve_stage_slot_add(|s| s.assembly_probe += probe_started.elapsed().as_nanos());

    let mut modules_vec = im::Vector::new();
    let mut diag_chunks: Vec<Rc<im::Vector<Rc<ErrorNode>>>> =
        Vec::with_capacity(closure_modules.len() * 2);
    let mut same_tree_fork_count: usize = 0;
    let mut cross_tree_fork_count: usize = 0;
    let empty_parent_diags = Rc::new(im::Vector::new());
    let mut demand_chunks: Vec<provider_acquire::ProviderDemands> =
        Vec::with_capacity(closure_modules.len());
    for tc_result in results.into_iter() {
        let tc_result = tc_result.expect("every slot filled by the dependency-order pass above");
        let graph_started = std::time::Instant::now();
        modules_vec.push_back(tc_result.typed.clone());
        resolve_stage_slot_add(|s| s.assembly_graph += graph_started.elapsed().as_nanos());
        let diagnostics_started = std::time::Instant::now();
        diag_chunks.push(empty_parent_diags.clone());
        diag_chunks.push(tc_result.diagnostics.clone());
        demand_chunks.push(tc_result.provider_demands.clone());
        for fork in tc_result.binding_forks.iter() {
            if fork.same_tree {
                same_tree_fork_count += 1;
            } else {
                cross_tree_fork_count += 1;
            }
        }
        resolve_stage_slot_add(|s| {
            s.assembly_diagnostics += diagnostics_started.elapsed().as_nanos()
        });
    }

    finish_resolved_graph_assembly(
        Rc::new(modules_vec),
        diag_chunks,
        demand_chunks,
        (same_tree_fork_count, cross_tree_fork_count),
        source_indices,
    )
    .map(Some)
}

fn note_source_hash(index: &MultiEntryIndex, source: &Rc<v1_compiler_compile::SourceFile>) {
    let mut map = index.source_hash_by_file.borrow_mut();
    if !map.contains_key(&source.path) {
        map.insert(
            source.path.clone(),
            v1_rt::atom_identity_hash(source.content.clone()),
        );
    }
}

fn parse_module_heads_for_pool_census(
    index: &MultiEntryIndex,
    source: Rc<v1_compiler_compile::SourceFile>,
) -> Result<(Rc<Node>, Rc<NewlineIndex>), String> {
    note_source_hash(index, &source);
    if let Some(parsed) = index.acquired_syntax.get(&source.path) {
        return Ok((
            v1_compiler_compile::census_heads_module_node(parsed.tree()?),
            parsed.lines.clone(),
        ));
    }
    let current_table = index.intern_table.borrow().clone();
    let local = pool_acquire::heads_reading_for(&source.path, &source.content);
    let (result, table) = census_heads::project_heads_reading(&local, &current_table)?;
    *index.intern_table.borrow_mut() = table;
    if let Some(err) = &result.error {
        let span = diagnostic_to_span(err.diagnostic.clone());
        let loc = format_error_loc(&span.file, span.start, &Rc::new(HashMap::new()));
        return Err(format!(
            "symbol_index qualified-projection census refused: parse failed for {}: {}",
            loc,
            diagnostic_to_message(err.diagnostic.clone())
        ));
    }
    match &result.module {
        Some(module) => Ok((
            v1_compiler_compile::census_heads_module_node(module.clone()),
            local.lines.clone(),
        )),
        None => Err(format!(
            "symbol_index qualified-projection census refused: no module in {}",
            source.path
        )),
    }
}

fn pool_parse(index: &MultiEntryIndex) -> Result<Rc<PoolParse>, String> {
    if let Some(cached) = index.pool_parse.borrow().clone() {
        return Ok(cached);
    }
    #[cfg(test)]
    if let Some(base) = scratch_underlay_if_proven(index)? {
        return pool_parse(&base);
    }
    let mut pool_paths: Vec<String> = index.source_files.keys().cloned().collect();
    pool_paths.sort();
    let pool_started = std::time::Instant::now();
    let mut combined_si: HashMap<String, Rc<NewlineIndex>> = HashMap::new();
    let mut nodes_by_file: Vec<(String, Rc<Node>)> = Vec::with_capacity(pool_paths.len());
    for module_path in pool_paths {
        let source = index
            .source_files
            .get(&module_path)
            .cloned()
            .expect("pool path came from source_files keys");
        let (module, nl_index) = parse_module_heads_for_pool_census(index, source)?;
        let file = nl_index.file.clone();
        combined_si.insert(file.clone(), nl_index);
        nodes_by_file.push((file, module));
    }
    let parsed = Rc::new(PoolParse {
        nodes_by_file,
        combined_si: Rc::new(combined_si),
    });
    pre_entry_phase::record(
        "pool_census_parse",
        pre_entry_phase::index_scale(),
        pool_started.elapsed(),
    );
    *index.pool_parse.borrow_mut() = Some(parsed.clone());
    let modules = parsed.nodes_by_file.len() as u128;
    resolve_stage_slot_add(|st| {
        st.pool_parse += pool_started.elapsed().as_nanos();
        st.pool_parse_builds += 1;
        st.pool_parse_modules += modules;
    });
    Ok(parsed)
}

pub struct HeadsReadingDifferential {
    pub modules_compared: usize,
    pub divergent: Vec<String>,
    pub narrowed: Vec<String>,
    pub regressed: Vec<String>,
    pub both_refused: Vec<String>,
    pub occurrence_identity_only: Vec<String>,
    pub declaration_names_divergent: Vec<String>,
    pub full_reading_nanos: u128,
    pub heads_reading_nanos: u128,
}

impl HeadsReadingDifferential {
    pub fn holds(&self) -> bool {
        self.divergent.is_empty() && self.regressed.is_empty()
    }
}

fn node_without_occurrence_identities(node: &Rc<Node>) -> Result<serde_json::Value, String> {
    fn strip(v: &mut serde_json::Value) {
        match v {
            serde_json::Value::Object(map) => {
                map.remove("occurrence_identity");
                for child in map.values_mut() {
                    strip(child);
                }
            }
            serde_json::Value::Array(items) => {
                for child in items.iter_mut() {
                    strip(child);
                }
            }
            _ => {}
        }
    }
    let mut value = serde_json::to_value(node.as_ref()).map_err(|e| e.to_string())?;
    strip(&mut value);
    Ok(value)
}

pub fn heads_reading_differential(source_roots: &[String]) -> HeadsReadingDifferential {
    let index = build_multi_entry_index(source_roots);
    let mut paths: Vec<String> = index.source_files.keys().cloned().collect();
    paths.sort();
    let mut out = HeadsReadingDifferential {
        modules_compared: 0,
        divergent: Vec::new(),
        narrowed: Vec::new(),
        regressed: Vec::new(),
        both_refused: Vec::new(),
        occurrence_identity_only: Vec::new(),
        declaration_names_divergent: Vec::new(),
        full_reading_nanos: 0,
        heads_reading_nanos: 0,
    };
    for path in paths {
        let source = match index.source_files.get(&path) {
            Some(s) => s.clone(),
            None => continue,
        };
        out.modules_compared += 1;
        let ((full_read, full_nanos), (heads_read, heads_nanos)) =
            census_heads_both_readings(&index, &source);
        out.full_reading_nanos += full_nanos;
        out.heads_reading_nanos += heads_nanos;
        match (full_read, heads_read) {
            (Ok(full), Ok(heads)) => {
                let full_names: BTreeSet<String> =
                    collect_module_decl_names(&full).into_iter().collect();
                let heads_names: BTreeSet<String> =
                    collect_module_decl_names(&heads).into_iter().collect();
                if full_names != heads_names {
                    let only_full: Vec<&String> = full_names.difference(&heads_names).collect();
                    let only_heads: Vec<&String> = heads_names.difference(&full_names).collect();
                    out.declaration_names_divergent.push(format!(
                        "{path} only_full={only_full:?} only_heads={only_heads:?}"
                    ));
                }
                if full != heads {
                    let same_modulo_ids = matches!(
                        (
                            node_without_occurrence_identities(&full),
                            node_without_occurrence_identities(&heads),
                        ),
                        (Ok(a), Ok(b)) if a == b
                    );
                    if same_modulo_ids {
                        out.occurrence_identity_only.push(path);
                    } else {
                        out.divergent.push(path);
                    }
                }
            }
            (Err(_), Ok(_)) => out.narrowed.push(path),
            (Ok(_), Err(_)) => out.regressed.push(path),
            (Err(_), Err(_)) => out.both_refused.push(path),
        }
    }
    out
}

fn source_tree_root_of(roots: &[String], file: &str) -> Option<String> {
    let mut best: Option<String> = None;
    for root in roots {
        let trimmed = workspace_relative_repo_path(root.trim_end_matches('/'));
        let trimmed = trimmed.trim_end_matches('/');
        if (file == trimmed || file.starts_with(&format!("{trimmed}/")))
            && best.as_deref().is_none_or(|b| trimmed.len() > b.len())
        {
            best = Some(trimmed.to_string());
        }
    }
    best
}

fn closure_census_nodes_under_root(pool: &Rc<PoolParse>, root: &str) -> Rc<im::Vector<Rc<Node>>> {
    let trimmed = root.trim_end_matches('/');
    let prefix = format!("{trimmed}/");
    Rc::new(
        pool.nodes_by_file
            .iter()
            .filter(|(file, _)| file == trimmed || file.starts_with(&prefix))
            .map(|(_, node)| node.clone())
            .collect(),
    )
}

fn tree_bare_census_for_root(
    index: &MultiEntryIndex,
    root: &str,
) -> Result<Rc<SymbolIndex>, String> {
    if let Some(hit) = index.tree_bare_census.borrow().get(root) {
        return Ok(hit.clone());
    }
    let miss_started = std::time::Instant::now();
    let pool_before = resolve_stage_slot_snapshot().pool_parse;
    resolve_stage_slot_add(|st| st.edge_index_tree_census_misses += 1);
    if std::env::var("GUNBC_EDGE_INDEX_CENSUS_TRACE").as_deref() == Ok("1") {
        eprintln!(
            "[edge-index-census-miss] root={root} index={:p}",
            index as *const MultiEntryIndex
        );
    }
    let pool = pool_parse(index)?;
    let started = std::time::Instant::now();
    let raw = v1_compiler_infer::build_symbol_index_census_raw_nodes(
        closure_census_nodes_under_root(&pool, root),
        pool.combined_si.clone(),
    );
    let raw_nanos = started.elapsed().as_nanos();
    let census =
        v1_compiler_infer::census_bare_fill_with_resolved_fn_sigs(raw, pool.combined_si.clone());
    index
        .tree_bare_census
        .borrow_mut()
        .insert(root.to_string(), census.clone());
    let pool_here = resolve_stage_slot_snapshot()
        .pool_parse
        .saturating_sub(pool_before);
    resolve_stage_slot_add(|st| {
        st.edge_index_tree_census_miss_nanos += miss_started
            .elapsed()
            .as_nanos()
            .saturating_sub(pool_here)
            .saturating_sub(raw_nanos);
    });
    Ok(census)
}

fn build_symbol_index_for_reconcile(
    graph: Rc<v1_compiler_resolve::ModuleGraph>,
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> Rc<SymbolIndex> {
    let symbol_index_started = std::time::Instant::now();
    let symbol_index =
        v1_compiler_infer::build_symbol_index_census(graph.modules.clone(), source_indices);
    resolve_stage_slot_add(|s| {
        s.assembly_symbol_index += symbol_index_started.elapsed().as_nanos()
    });
    symbol_index
}

fn reconcile_with_typed_cache(
    graph: Rc<v1_compiler_resolve::ModuleGraph>,
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    intern_table: Rc<InternTable>,
    index: &MultiEntryIndex,
) -> Result<(Rc<ResolvedGraph>, provider_acquire::ProviderDemands), String> {
    let mut module_index: Rc<HashMap<String, Rc<TypedModule>>> = v1_rt::rc_empty_map();
    let mut diag_chunks: Vec<Rc<im::Vector<Rc<ErrorNode>>>> = Vec::new();
    let mut variant_surfaces: Rc<HashMap<String, Rc<v1_compiler_infer::VariantExportSurface>>> =
        v1_rt::rc_empty_map();
    let mut equality_by_target: Rc<HashMap<String, bool>> = v1_rt::rc_empty_map();
    let graph_started = std::time::Instant::now();
    let closure_modules: Vec<Rc<v1_compiler_resolve::ResolvedModule>> =
        graph.modules.iter().cloned().collect();
    let closure_names: Vec<String> = closure_modules
        .iter()
        .map(|m| authored_name_at(source_indices.clone(), m.module.clone()))
        .collect();
    resolve_stage_slot_add(|s| s.assembly_graph += graph_started.elapsed().as_nanos());
    let schedule_started = std::time::Instant::now();
    let (schedule, cycle_residue_slots) =
        module_schedule_batches(&closure_modules, &closure_names, index);
    resolve_stage_slot_add(|s| s.assembly_schedule += schedule_started.elapsed().as_nanos());
    if let Some(assembled) = try_reconcile_all_cache_hits(
        &closure_modules,
        &closure_names,
        &schedule,
        &cycle_residue_slots,
        source_indices.clone(),
        index,
    )? {
        return Ok(assembled);
    }
    let symbol_index = build_symbol_index_for_reconcile(graph.clone(), source_indices.clone());
    let variant_base_started = std::time::Instant::now();
    let closure_variant_base = v1_compiler_infer::build_global_bare_variant_locals(
        symbol_index.global_bare.clone(),
        source_indices.clone(),
    );
    resolve_stage_slot_add(|s| {
        s.assembly_variant_base += variant_base_started.elapsed().as_nanos()
    });
    let mut tree_symbol_index_memo: std::collections::HashMap<
        String,
        (
            Rc<SymbolIndex>,
            Rc<HashMap<String, Rc<crate::v1_compiler_infer_env::GlobalBareLookupState>>>,
        ),
    > = std::collections::HashMap::new();
    let mut interface_hash_by_name: std::collections::HashMap<String, String> =
        std::collections::HashMap::with_capacity(closure_modules.len());
    let closure_name_set: std::collections::HashSet<&str> =
        closure_names.iter().map(|s| s.as_str()).collect();
    let closure_path_to_authored_name =
        closure_path_to_authored_name_map(&closure_modules, &closure_names);
    let mut dispatched: Vec<
        Option<(
            Rc<im::Vector<Rc<ErrorNode>>>,
            Rc<v1_compiler_infer::TypecheckModuleResult>,
        )>,
    > = vec![None; closure_modules.len()];

    for batch in &schedule {
        let mut pending: Vec<usize> = batch.clone();
        let mut defer_pass = 0usize;
        while !pending.is_empty() {
            let mut next_pending = Vec::new();
            let mut progressed = false;
            for slot in pending.drain(..) {
                let resolved = closure_modules[slot].clone();
                let mod_name = closure_names[slot].clone();
                let decl_file = workspace_relative_repo_path(&resolved.module.span.file);
                {
                    check_index_module_source_identity(index, &mod_name, &decl_file)?;
                }
                let typed_key = match typed_module_content_key(
                    index,
                    &resolved,
                    &mod_name,
                    &interface_hash_by_name,
                    &closure_name_set,
                    &closure_path_to_authored_name,
                    !cycle_residue_slots.contains(&slot),
                ) {
                    Ok(key) => key,
                    Err(ref e) if typed_key_dependency_hash_not_ready(e) => {
                        next_pending.push(slot);
                        continue;
                    }
                    Err(e) => return Err(e),
                };
                let cached = index_get_typed(index, &typed_key)?;
                let was_cache_hit = cached.is_some();
                let parent_diags = if was_cache_hit {
                    Rc::new(im::Vector::new())
                } else {
                    let parent_envs_started = std::time::Instant::now();
                    let parent_diagnostics = v1_compiler_infer::missing_parent_env_diagnostics(
                        resolved.clone(),
                        module_index.clone(),
                        source_indices.clone(),
                    );
                    resolve_stage_slot_add(|s| {
                        s.parent_envs += parent_envs_started.elapsed().as_nanos()
                    });
                    parent_diagnostics.clone()
                };
                let tc_result = match cached {
                    Some(hit) => hit,
                    None => {
                        let mut compute_on_miss =
                            || -> Result<Rc<v1_compiler_infer::TypecheckModuleResult>, String> {
                                if let Some(hit) = index_get_typed(index, &typed_key)? {
                                    return Ok(hit);
                                }
                                if index.typed_cache_evicted_keys.borrow().contains(&typed_key) {
                                    index
                                        .typed_cache_readmissions
                                        .set(index.typed_cache_readmissions.get() + 1);
                                }
                                // Same-tree unique-bare underlay for the module being typechecked
                                // (bare = own tree); out-of-root modules keep the
                                // closure-only bare universe. Qualified names come from
                                // the closure census, not a whole-pool fill (#13925).
                                // Demand-acquired indexes still use this over *acquired*
                                // same-root files (not a whole-tree walk). Without it,
                                // unique-bares such as `join` refuse on mtcollins1_boot_run.
                                let (module_symbol_index, module_variant_base) =
                                    match source_tree_root_of(&index.source_roots, &decl_file) {
                                        Some(root) => match tree_symbol_index_memo.get(&root) {
                                            Some(hit) => hit.clone(),
                                            None => {
                                                let (composed, composed_nanos) =
                                                    nanos_net_of_pool_parse(|| {
                                                        tree_bare_census_for_root(index, &root).map(
                                                            |tree| {
                                                                v1_compiler_infer::symbol_index_with_bare_fill(
                                                                    symbol_index.clone(),
                                                                    tree,
                                                                )
                                                            },
                                                        )
                                                    });
                                                let composed = composed?;
                                                resolve_stage_slot_add(|s| {
                                                    s.assembly_root_symbol_index += composed_nanos
                                                });
                                                let root_variant_base_started =
                                                    std::time::Instant::now();
                                                let base =
                                            v1_compiler_infer::build_global_bare_variant_locals(
                                                composed.global_bare.clone(),
                                                source_indices.clone(),
                                            );
                                                resolve_stage_slot_add(|s| {
                                                    s.assembly_root_variant_base +=
                                                        root_variant_base_started
                                                            .elapsed()
                                                            .as_nanos()
                                                });
                                                tree_symbol_index_memo
                                                    .insert(root, (composed.clone(), base.clone()));
                                                (composed, base)
                                            }
                                        },
                                        None => {
                                            (symbol_index.clone(), closure_variant_base.clone())
                                        }
                                    };
                                let module_tc_started = std::time::Instant::now();
                                let computed = v1_compiler_infer::typecheck_module(
                                    resolved.clone(),
                                    module_index.clone(),
                                    variant_surfaces.clone(),
                                    source_indices.clone(),
                                    intern_table.clone(),
                                    module_symbol_index,
                                    module_variant_base,
                                    equality_by_target.clone(),
                                );
                                let module_tc_elapsed = module_tc_started.elapsed();
                                resolve_stage_slot_add(|s| {
                                    s.typecheck_compute += module_tc_elapsed.as_nanos()
                                });
                                let module_tc_ms = module_tc_elapsed.as_millis();
                                if module_tc_ms >= 2_000 {
                                    eprintln!(
                                        "{}",
                                        render_typecheck_concluded_line_mirror(
                                            &mod_name,
                                            module_tc_ms as u64,
                                            typecheck_emoji(),
                                        )
                                    );
                                }
                                let providers_held = computed.provider_demands.iter().all(|d| {
                                    closure_names
                                        .iter()
                                        .any(|n| *n == d.declaration.module_path)
                                });
                                let computed = if providers_held {
                                    index_insert_typed(index, typed_key.clone(), computed)?
                                } else {
                                    computed
                                };
                                Ok(computed)
                            };

                        compute_on_miss()?
                    }
                };
                let environment_started = std::time::Instant::now();
                note_interface_hash(&mut interface_hash_by_name, &mod_name, &tc_result);
                let typed = tc_result.typed.clone();
                let typed_path = authored_name_at(source_indices.clone(), typed.module.clone());
                let variant_surface = v1_compiler_infer::build_variant_export_surface(
                    typed.clone(),
                    variant_surfaces.clone(),
                    source_indices.clone(),
                );
                variant_surfaces =
                    v1_rt::rc_map_insert(variant_surfaces, typed_path.clone(), variant_surface);
                equality_by_target = v1_compiler_infer::equality_table_with_module(
                    equality_by_target,
                    typed.clone(),
                    source_indices.clone(),
                );
                module_index = v1_rt::rc_map_insert(module_index, typed_path, typed.clone());
                dispatched[slot] = Some((parent_diags, tc_result));
                resolve_stage_slot_add(|s| {
                    s.assembly_environment += environment_started.elapsed().as_nanos()
                });
                memory_stall_check(index, &mod_name)?;
                progressed = true;
            }
            if !progressed {
                defer_pass += 1;
                if defer_pass > batch.len().max(1) {
                    let stuck: Vec<&str> = next_pending
                        .iter()
                        .map(|&slot| closure_names[slot].as_str())
                        .collect();
                    return Err(format!(
                        "typed-module reconcile refused: reference-derived schedule ordering \
                         cycle among {} module(s) in one antichain batch: {}",
                        stuck.len(),
                        stuck.join(", ")
                    ));
                }
                pending = next_pending;
            } else {
                defer_pass = 0;
                pending = next_pending;
            }
        }
    }

    let mut same_tree_fork_count: usize = 0;
    let mut cross_tree_fork_count: usize = 0;
    let mut modules_vec = im::Vector::new();
    let mut demand_chunks: Vec<provider_acquire::ProviderDemands> = Vec::new();
    for (slot, entry) in dispatched.into_iter().enumerate() {
        let (parent_diags, tc_result) = entry.unwrap_or_else(|| {
            unreachable!(
                "module '{}' missing from the dispatch store: module_schedule_batches must \
                 cover every closure node exactly once",
                closure_names[slot]
            )
        });
        let graph_started = std::time::Instant::now();
        modules_vec.push_back(tc_result.typed.clone());
        resolve_stage_slot_add(|s| s.assembly_graph += graph_started.elapsed().as_nanos());
        let diagnostics_started = std::time::Instant::now();
        diag_chunks.push(parent_diags);
        diag_chunks.push(tc_result.diagnostics.clone());
        demand_chunks.push(tc_result.provider_demands.clone());
        for fork in tc_result.binding_forks.iter() {
            if fork.same_tree {
                same_tree_fork_count += 1;
            } else {
                cross_tree_fork_count += 1;
            }
        }
        resolve_stage_slot_add(|s| {
            s.assembly_diagnostics += diagnostics_started.elapsed().as_nanos()
        });
    }

    finish_resolved_graph_assembly(
        Rc::new(modules_vec),
        diag_chunks,
        demand_chunks,
        (same_tree_fork_count, cross_tree_fork_count),
        source_indices,
    )
}

fn format_error_loc(file: &str, start: i64, si: &HashMap<String, Rc<NewlineIndex>>) -> String {
    let span = Rc::new(crate::v1_std_core::SourceSpan {
        file: file.to_string(),
        start,
        end: start,
    });
    crate::v1_std_core::render_span_location(span, Rc::new(si.clone()))
}

fn format_error_node(
    d: &Rc<ErrorNode>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> String {
    let span = diagnostic_to_span(d.diagnostic.clone());
    let loc = format_error_loc(&span.file, span.start, source_indices);
    format!(
        "{}: error: {}",
        loc,
        diagnostic_to_message(d.diagnostic.clone())
    )
}

fn format_error_nodes(
    diags: &Rc<im::Vector<Rc<ErrorNode>>>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> String {
    diags
        .iter()
        .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
        .map(|d| format_error_node(d, source_indices))
        .collect::<Vec<_>>()
        .join("\n")
}

/// The environment variable a process's launcher sets to install an output policy:
/// `gunbc.output_policy` `installed_output_policy_variable`.
pub const INSTALLED_OUTPUT_POLICY_VARIABLE: &str = "GUNBC_OUTPUT_POLICY";

/// Decode an installed output policy: `gunbc.output_policy` `installed_output_policy_value`,
/// one `channel:Decision` pair per channel, comma-separated.
///
/// The decisions were evaluated in .dag by whoever launched this process from what its
/// consumer reads (`channel_decision_for_reader`); this only transports them. Every channel
/// must be named exactly once with a decision this seed decodes. Anything else refuses,
/// because a channel left at its `Full` fallback would read as a policy that chose `Full`.
pub fn decode_installed_output_policy(
    value: &str,
) -> Result<[v1_interpreter::OutputDecision; 6], String> {
    use v1_interpreter::{OutputDecision, OUTPUT_CHANNEL_WORDS};
    let mut decided: [Option<OutputDecision>; 6] = [None; 6];
    for pair in value.split(',') {
        let Some((word, decision)) = pair.split_once(':') else {
            return Err(format!(
                "the installed output policy entry `{pair}` is not a `channel:Decision` pair"
            ));
        };
        let Some((channel, _)) = OUTPUT_CHANNEL_WORDS.iter().find(|(_, w)| *w == word) else {
            return Err(format!(
                "the installed output policy names channel `{word}`, which gunbc.output_policy does not declare"
            ));
        };
        let slot = &mut decided[*channel as usize];
        if slot.is_some() {
            return Err(format!(
                "the installed output policy names channel `{word}` more than once"
            ));
        }
        *slot = Some(decode_output_decision(word, Some(decision))?);
    }
    let mut decisions = [OutputDecision::Full; 6];
    for (channel, word) in OUTPUT_CHANNEL_WORDS {
        match decided[channel as usize] {
            Some(d) => decisions[channel as usize] = d,
            None => {
                return Err(format!(
                    "the installed output policy does not name channel `{word}`"
                ))
            }
        }
    }
    Ok(decisions)
}

/// Install the output policy this process's launcher declared in
/// [`INSTALLED_OUTPUT_POLICY_VARIABLE`], before any channel is written.
///
/// Absent: nothing is installed and every channel stays at its `Full` fallback, which is what
/// an operator's shell gets today. Present but undecodable: refused with the reason, so the
/// caller stops before writing output the launcher's consumer did not ask for.
pub fn install_output_policy_from_environment() -> Result<(), String> {
    let Some(value) = std::env::var_os(INSTALLED_OUTPUT_POLICY_VARIABLE) else {
        return Ok(());
    };
    let Some(value) = value.to_str() else {
        return Err(format!(
            "{INSTALLED_OUTPUT_POLICY_VARIABLE} is not valid UTF-8"
        ));
    };
    let decisions = decode_installed_output_policy(value)
        .map_err(|why| format!("{INSTALLED_OUTPUT_POLICY_VARIABLE} refused: {why}"))?;
    v1_interpreter::set_output_policy(decisions);
    Ok(())
}

/// The global flag a launcher passes to require that this process installed an output policy:
/// `gunbc --require-output-policy <verb>`.
///
/// It exists for its POLARITY. A launcher that cannot run a shell can stop only on a command that
/// fails, and a binary built before the installer ignores `GUNBC_OUTPUT_POLICY` and proceeds, so no
/// invalid value can make that binary fail. This flag can: a binary that predates it refuses the
/// unknown argument, and a binary that carries it refuses unless a policy is installed. Either way
/// the command fails exactly when the launcher's premise -- the policy it set is honoured -- is false.
pub const REQUIRE_OUTPUT_POLICY_FLAG: &str = "require-output-policy";

/// Judge [`REQUIRE_OUTPUT_POLICY_FLAG`]: required and not installed refuses, with the reason.
pub fn output_policy_requirement(required: bool, installed: bool) -> Result<(), String> {
    if required && !installed {
        Err(format!(
            "--{REQUIRE_OUTPUT_POLICY_FLAG} refused: no output policy is installed; {INSTALLED_OUTPUT_POLICY_VARIABLE} is unset"
        ))
    } else {
        Ok(())
    }
}

/// Decode one channel's evaluated `gunbc.output_policy.OutputDecision` variant.
///
/// REFUSES an unrecognised or absent variant instead of answering `Full`. The
/// distinction the previous arm erased: a module that cannot be resolved is an
/// environment fact the caller already treats as best-effort, but a variant this
/// seed does not recognise is DRIFT between the .dag authority and its
/// realization — the authority grew an arm the seed cannot honour. Answering
/// `Full` there is the worst available reply, because `Full` is the pre-funnel
/// behaviour: a new decision would decode as "unchanged", emit no diagnostic, and
/// read as landed while doing nothing. Found while adding the rollup grain the
/// batch-grain projection needs (gunbc.design_argument::fail_closed — a failure arm must refuse,
/// never widen).
fn decode_output_decision(
    channel: &str,
    observed_variant: Option<&str>,
) -> Result<v1_interpreter::OutputDecision, String> {
    use v1_interpreter::OutputDecision;
    match observed_variant {
        Some("Suppressed") => Ok(OutputDecision::Suppressed),
        Some("Condensed") => Ok(OutputDecision::Condensed),
        Some("Full") => Ok(OutputDecision::Full),
        Some(other) => Err(format!(
            "output policy drift: gunbc.output_policy resolved channel `{channel}` to OutputDecision variant `{other}`, which this seed does not decode. The .dag authority and its seed realization disagree; refusing rather than substituting Full (which is the pre-funnel behaviour and would read as landed)."
        )),
        None => Err(format!(
            "output policy drift: gunbc.output_policy resolved channel `{channel}` to a value that is not an OutputDecision variant. Refusing rather than substituting Full."
        )),
    }
}

/// Mirror of `gunbc.observation_ci_render.ci_witness_claim_result_text` and
/// `ci_human_elapsed`. Hot-path render for per-witness floor lines: interpreter
/// eval per printed line (~800 anomaly rows) dominated the fold and pushed marginal
/// witnesses over the 500ms receipt budget. Format authority stays in `.dag`;
/// `observation_ci_render_witness_test` is the oracle (same pattern as
/// `render_heartbeat_line_mirror`).
const WITNESS_CLAIM_COLUMN_WIDTH: usize = 60;

fn witness_claim_package_path(subject: &str) -> String {
    if subject.contains('/') {
        if subject.ends_with(".dag") {
            subject[..subject.len() - 4].to_string()
        } else {
            subject.to_string()
        }
    } else {
        subject.replace('.', "/")
    }
}

fn witness_bazel_target_label(subject: &str, function: &str) -> String {
    format!("//{}:{}", witness_claim_package_path(subject), function)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CiWitnessVerdict {
    Passed,
    Failed,
    NotBool,
    RuntimeError(WitnessRuntimeCause),
    BudgetRefused,
    PassedOverBudget,
    HostToolUnresolved,
    KnownRed,
    RouteGap,
    Panicked,
    NotAttempted,
}

impl CiWitnessVerdict {
    pub fn token(self) -> &'static str {
        match self {
            CiWitnessVerdict::Passed => "PASSED",
            CiWitnessVerdict::Failed => "FAILED",
            CiWitnessVerdict::NotBool => "NOT-BOOL",
            CiWitnessVerdict::RuntimeError(_) => "ERROR",
            CiWitnessVerdict::BudgetRefused => "BUDGET-REFUSED",
            CiWitnessVerdict::PassedOverBudget => "PASSED-OVER-BUDGET",
            CiWitnessVerdict::HostToolUnresolved => "TOOL-UNRESOLVED",
            CiWitnessVerdict::KnownRed => "KNOWN-RED",
            CiWitnessVerdict::RouteGap => "NO-ROUTE",
            CiWitnessVerdict::Panicked => "PANICKED",
            CiWitnessVerdict::NotAttempted => "NOT-ATTEMPTED",
        }
    }

    pub fn from_outcome(outcome: &ClaimOutcome, enrolled: bool) -> Self {
        if enrolled && matches!(expected_red_arm(outcome), ExpectedRedArm::Held) {
            return CiWitnessVerdict::KnownRed;
        }
        match outcome {
            ClaimOutcome::Pass => CiWitnessVerdict::Passed,
            ClaimOutcome::Fail => CiWitnessVerdict::Failed,
            ClaimOutcome::ExitFailure { .. } => CiWitnessVerdict::Failed,
            ClaimOutcome::NotBool { .. } => CiWitnessVerdict::NotBool,
            ClaimOutcome::RuntimeError { cause, .. } => CiWitnessVerdict::RuntimeError(*cause),
            ClaimOutcome::BudgetInterrupted { .. } => CiWitnessVerdict::BudgetRefused,
            ClaimOutcome::CompletedOverBudget { .. } => CiWitnessVerdict::PassedOverBudget,
            ClaimOutcome::HostToolUnresolved { .. } => CiWitnessVerdict::HostToolUnresolved,
            ClaimOutcome::HostEffectRefused { .. } => CiWitnessVerdict::RouteGap,
            ClaimOutcome::FixtureCheckRefused { .. } => CiWitnessVerdict::RouteGap,
            ClaimOutcome::CacheNamespaceUnobserved { .. } => CiWitnessVerdict::RouteGap,
            // ENROLLMENT CANNOT DRESS THESE AS KNOWN-RED EITHER: the short-circuit above fires
            // only on `ExpectedRedArm::Held`, and neither of these reaches that arm.
            ClaimOutcome::Panicked { .. } => CiWitnessVerdict::Panicked,
            ClaimOutcome::NotAttempted { .. } => CiWitnessVerdict::NotAttempted,
        }
    }
}

pub fn render_witness_claim_result_text_mirror(
    subject: &str,
    function: &str,
    wall_nanos: u128,
    verdict: CiWitnessVerdict,
) -> String {
    let label = witness_bazel_target_label(subject, function);
    let padded = if label.len() >= WITNESS_CLAIM_COLUMN_WIDTH {
        label
    } else {
        format!(
            "{}{}",
            label,
            " ".repeat(WITNESS_CLAIM_COLUMN_WIDTH - label.len())
        )
    };
    let token = verdict.token();
    let cause = match verdict {
        CiWitnessVerdict::RuntimeError(cause) => format!(" cause={}", cause.token()),
        CiWitnessVerdict::Passed
        | CiWitnessVerdict::Failed
        | CiWitnessVerdict::NotBool
        | CiWitnessVerdict::BudgetRefused
        | CiWitnessVerdict::HostToolUnresolved
        | CiWitnessVerdict::KnownRed
        | CiWitnessVerdict::PassedOverBudget
        | CiWitnessVerdict::RouteGap
        | CiWitnessVerdict::Panicked
        | CiWitnessVerdict::NotAttempted => String::new(),
    };
    format!(
        "{padded}{token} in {}{cause}",
        crate::v1_rt::obs_human_elapsed(wall_nanos)
    )
}

pub fn render_witness_runtime_error_detail_text_mirror(
    subject: &str,
    function: &str,
    raised_in: &v1_interpreter::RaisePath,
    message: &str,
) -> String {
    let label = witness_bazel_target_label(subject, function);
    let frames: Vec<String> = raised_in
        .frames
        .iter()
        .map(|f| format!("{}@{}:{}", f.decl, f.file, f.start))
        .collect();
    let (innermost, call_path) = if frames.is_empty() {
        ("unrecorded".to_string(), "unrecorded".to_string())
    } else {
        (frames[0].clone(), frames.join("<-"))
    };
    let elided = if raised_in.elided == 0 {
        String::new()
    } else {
        format!(" elided={}", raised_in.elided)
    };
    format!(
        "{label} error-at raised_in={innermost} call_path={call_path}{elided} message={}",
        message.replace('\n', "\\n")
    )
}

#[cfg(test)]
mod runtime_error_location_tests {
    use super::{
        render_witness_claim_result_text_mirror, render_witness_runtime_error_detail_text_mirror,
        run_claim, CiWitnessVerdict, ClaimOutcome, WitnessRuntimeCause,
    };
    use crate::v1_compiler_compile::SourceFile;
    use crate::v1_interpreter::{ExecutionMode, InterpContext, RaiseFrame, RaisePath};
    use std::rc::Rc;

    fn claim_outcome(content: &str, function: &str) -> ClaimOutcome {
        let result =
            crate::v1_compiler_compile::compile_to_resolved(Rc::new(im::vector![Rc::new(
                SourceFile {
                    path: "fixture/raise.dag".to_string(),
                    content: content.to_string(),
                }
            )]));
        let graph = result.graph.as_ref().expect("fixture graph");
        let ctx = InterpContext::new(
            graph,
            result.source_indices.clone(),
            ExecutionMode::Hermetic,
        );
        run_claim(&ctx, function)
    }

    #[test]
    fn a_runtime_error_is_located_at_the_declaration_that_raised_it() {
        let src = "module fixture.raise\n\
                   fn divide(d: Int) -> Int { 10 / d }\n\
                   fn via_helper(d: Int) -> Int { divide(d: d) + 1 }\n\
                   fn other(d: Int) -> Int { 7 / d }\n\
                   fn w_deep() -> Bool { via_helper(d: 0) == 11 }\n\
                   fn w_other() -> Bool { other(d: 0) == 1 }\n";
        let deep = claim_outcome(src, "fixture.raise.w_deep");
        let ClaimOutcome::RuntimeError {
            cause, raised_in, ..
        } = &deep
        else {
            panic!("expected a runtime error, got {deep:?}");
        };
        assert_eq!(*cause, WitnessRuntimeCause::DivisionByZero);
        let decls: Vec<&str> = raised_in.frames.iter().map(|f| f.decl.as_str()).collect();
        assert_eq!(decls.first().copied(), Some("divide"), "{decls:?}");
        assert!(
            decls.contains(&"via_helper") && decls.last().copied() == Some("w_deep"),
            "{decls:?}"
        );
        assert!(raised_in.frames[0].file.ends_with("fixture/raise.dag"));

        let other = claim_outcome(src, "fixture.raise.w_other");
        let ClaimOutcome::RuntimeError { raised_in, .. } = &other else {
            panic!("expected a runtime error, got {other:?}");
        };
        assert_eq!(
            raised_in.frames.first().map(|f| f.decl.as_str()),
            Some("other")
        );
    }

    #[test]
    fn a_host_write_failure_renders_as_the_io_cause_with_its_path() {
        let dir =
            std::env::temp_dir().join(format!("gunbc-host-io-control-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("Cargo.toml")).unwrap();
        let err = crate::v1_interpreter::emit_host_materialize_workspace_files_for_test(
            &dir,
            &[("Cargo.toml".to_string(), "[package]".to_string())],
        )
        .expect_err("the write must fail");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            matches!(&err, crate::v1_interpreter::InterpError::HostIoFailed { operation, .. }
                if operation.ends_with(": write")),
            "{err}"
        );
        let cause = WitnessRuntimeCause::of_interp_error(&err);
        assert_eq!(cause, WitnessRuntimeCause::HostIoFailed);
        assert_ne!(cause.token(), WitnessRuntimeCause::TypeError.token());
        assert_eq!(cause.token(), "host-io-failed");
        let message = format!("{err}");
        assert!(
            message.contains("gunbc-host-io-control-") && message.contains("/Cargo.toml"),
            "{message}"
        );
        let row = render_witness_claim_result_text_mirror(
            "test.claim.foo",
            "w_bar",
            9_000_000,
            CiWitnessVerdict::RuntimeError(cause),
        );
        assert!(row.ends_with("ERROR in 9ms cause=host-io-failed"), "{row}");
    }

    #[test]
    fn a_host_read_failure_renders_as_the_io_cause_with_its_path() {
        let dir =
            std::env::temp_dir().join(format!("gunbc-host-read-control-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join(".cargo/config")).unwrap();
        let err = crate::v1_interpreter::emit_host_cargo_configuration_digest_for_test(&dir)
            .expect_err("the read must fail");
        let _ = std::fs::remove_dir_all(&dir);
        assert!(
            matches!(&err, crate::v1_interpreter::InterpError::HostIoFailed { operation, .. }
                if operation.ends_with(": read Cargo configuration")),
            "{err}"
        );
        assert_eq!(
            WitnessRuntimeCause::of_interp_error(&err).token(),
            "host-io-failed"
        );
        let message = format!("{err}");
        assert!(
            message.contains("gunbc-host-read-control-") && message.contains("/.cargo/config"),
            "{message}"
        );
    }

    #[test]
    fn detail_mirror_matches_the_dag_authority_literal() {
        let path = RaisePath {
            frames: vec![
                RaiseFrame {
                    decl: "inner".into(),
                    file: "dag/test/claim/foo.dag".into(),
                    start: 120,
                },
                RaiseFrame {
                    decl: "w_bar".into(),
                    file: "dag/test/claim/foo.dag".into(),
                    start: 40,
                },
            ],
            elided: 0,
        };
        assert_eq!(
            render_witness_runtime_error_detail_text_mirror(
                "test.claim.foo",
                "w_bar",
                &path,
                "type error: expected Int\ngot Str"
            ),
            "//test/claim/foo:w_bar error-at raised_in=inner@dag/test/claim/foo.dag:120 call_path=inner@dag/test/claim/foo.dag:120<-w_bar@dag/test/claim/foo.dag:40 message=type error: expected Int\\ngot Str"
        );
        assert_eq!(
            render_witness_runtime_error_detail_text_mirror(
                "test.claim.foo",
                "w_bar",
                &RaisePath { frames: vec![], elided: 3 },
                "m"
            ),
            "//test/claim/foo:w_bar error-at raised_in=unrecorded call_path=unrecorded elided=3 message=m"
        );
    }

    #[test]
    fn claim_rows_are_byte_stable() {
        assert_eq!(
            render_witness_claim_result_text_mirror(
                "test.claim.foo",
                "w_bar",
                230_000_000,
                CiWitnessVerdict::Passed
            ),
            "//test/claim/foo:w_bar                                      PASSED in 230ms"
        );
        assert_eq!(
            render_witness_claim_result_text_mirror(
                "test.claim.foo",
                "w_bar",
                230_000_000,
                CiWitnessVerdict::RuntimeError(WitnessRuntimeCause::TypeError)
            ),
            "//test/claim/foo:w_bar                                      ERROR in 230ms cause=type-error"
        );
    }
}

pub const DAG_PARSE_SWEEP_ROOTS: [&str; 4] =
    ["src/v1", "dag", "src/v2", "test/primitive_runtime_body"];

pub struct DagParseSweep {
    pub parse_clean: usize,
    pub index: declaration_index::DeclarationIndex,
}

pub fn run_dag_parse_sweep(workspace: &Path, roots: &[&str]) -> Result<DagParseSweep, Vec<String>> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    if roots.is_empty() {
        return Err(vec!["parse sweep called with no roots".to_string()]);
    }
    let mut dag_paths: Vec<derived_row_roster::AcquiredDag> = Vec::new();
    for root in roots {
        let root_dir = workspace.join(root);
        let before = dag_paths.len();
        let mut stack: Vec<std::path::PathBuf> = vec![root_dir.clone()];
        while let Some(dir) = stack.pop() {
            let mut here: Vec<std::path::PathBuf> = Vec::new();
            let read_dir = match std::fs::read_dir(&dir) {
                Ok(d) => d,
                Err(e) => return Err(vec![format!("read_dir {}: {e}", dir.display())]),
            };
            for entry in read_dir {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(e) => {
                        return Err(vec![format!("read_dir entry in {}: {e}", dir.display())])
                    }
                };
                let path = entry.path();
                if path.is_dir() {
                    if path.file_name().map(|n| n == "target").unwrap_or(false) {
                        continue;
                    }
                    if path.file_name().map(|n| n == "fixtures").unwrap_or(false)
                        && dir.file_name().map(|n| n == "tests").unwrap_or(false)
                    {
                        continue;
                    }
                    stack.push(path);
                } else if path.extension().map(|ext| ext == "dag").unwrap_or(false) {
                    here.push(path);
                }
            }
            dag_paths
                .extend(derived_row_roster::acquire_dir_files(&dir, here).map_err(|e| vec![e])?);
        }

        if dag_paths.len() == before {
            return Err(vec![format!(
                "no .dag files found under {} — check the workspace root",
                root_dir.display()
            )]);
        }
    }
    dag_paths.sort_by(|a, b| a.path().cmp(b.path()));

    let errors: Arc<Mutex<Vec<String>>> = Arc::new(Mutex::new(Vec::new()));
    let count = Arc::new(AtomicUsize::new(0));
    let records: Arc<Mutex<Vec<declaration_index::ModuleDeclarationRecord>>> =
        Arc::new(Mutex::new(Vec::new()));

    std::thread::scope(|scope| {
        for source in &dag_paths {
            let errors = Arc::clone(&errors);
            let count = Arc::clone(&count);
            let records = Arc::clone(&records);
            let path = source.path().to_path_buf();
            scope.spawn(move || {
                let content = match source.read() {
                    Ok(c) => c,
                    Err(e) => {
                        errors
                            .lock()
                            .expect("parse error lock")
                            .push(format!("read {}: {e}", path.display()));
                        return;
                    }
                };
                let path_str = path.to_string_lossy().to_string();
                let fill = crate::v1_compiler_compile::parse_revision_declarations_with_environment(
                    std::rc::Rc::new(
                        vec![std::rc::Rc::new(crate::v1_compiler_compile::SourceFile {
                            path: path_str.clone(),
                            content: content.clone(),
                        })]
                        .into(),
                    ),
                    crate::extdeps_languages_dag_syntax::dag_parse_environment(),
                );
                let source_indices = Rc::new(
                    fill.newline_indices
                        .iter()
                        .map(|index| (index.file.clone(), index.clone()))
                        .collect::<im::HashMap<_, _>>(),
                );
                if fill.diagnostics.is_empty() {
                    count.fetch_add(1, Ordering::Relaxed);
                    let rel = path
                        .strip_prefix(workspace)
                        .unwrap_or(&path)
                        .to_string_lossy()
                        .into_owned();
                    let mut built = Vec::new();
                    for module in fill.modules.iter() {
                        built.push(declaration_index::record_from_module(
                            module,
                            &source_indices,
                            &rel,
                            &fill.occurrence_transport,
                        ));
                    }
                    records.lock().expect("record lock").extend(built);
                } else {
                    let tokens = crate::v1_compiler_tokenize::tokenize(
                        content,
                        path_str,
                        crate::extdeps_languages_dag_syntax::dag_parse_environment(),
                    );
                    let mut lock = errors.lock().expect("parse error lock");
                    for d in fill.diagnostics.iter() {
                        let span = crate::v1_std_core::diagnostic_to_span(d.diagnostic.clone());
                        lock.push(format!(
                            "{}: {}",
                            crate::v1_compiler_tokenize::render_span_location_in_stream(
                                span,
                                tokens.clone(),
                                source_indices.clone(),
                            ),
                            crate::v1_std_core::diagnostic_to_message(d.diagnostic.clone()),
                        ));
                    }
                }
            });
        }
    });

    let errors = Arc::try_unwrap(errors)
        .expect("parse error arc is uniquely held after scope")
        .into_inner()
        .expect("parse error lock");
    if !errors.is_empty() {
        return Err(errors);
    }
    let records = Arc::try_unwrap(records)
        .expect("record arc is uniquely held after scope")
        .into_inner()
        .expect("record lock");
    let mut index = declaration_index::DeclarationIndex::default();
    let mut records = records;
    records.sort_by(|a, b| (&a.module_path, &a.rel_path).cmp(&(&b.module_path, &b.rel_path)));
    for record in records {
        declaration_index::index_insert(&mut index, record);
    }
    Ok(DagParseSweep {
        parse_clean: Arc::try_unwrap(count)
            .expect("parse count arc is uniquely held after scope")
            .into_inner(),
        index,
    })
}

fn dag_source_roots(source_roots: &[String]) -> Vec<String> {
    let mut dag: Vec<String> = source_roots
        .iter()
        .filter(|r| {
            let p = Path::new(r.as_str());
            p.ends_with("dag") || p.file_name().is_some_and(|n| n == "dag")
        })
        .cloned()
        .collect();
    for root in source_roots {
        let child = Path::new(root).join("dag");
        if child.is_dir() {
            dag.push(child.to_string_lossy().into_owned());
        }
    }
    dag.sort();
    dag.dedup();
    dag
}

fn type_annotation_names_in(
    si: Rc<im::HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
    ty: &Rc<Node>,
    target: &str,
) -> bool {
    if ty.name == target || authored_name_at(si.clone(), ty.clone()) == target {
        return true;
    }
    ty.children
        .iter()
        .any(|c| type_annotation_names_in(si.clone(), c, target))
        || ty
            .params
            .iter()
            .any(|c| type_annotation_names_in(si.clone(), c, target))
}

pub fn precompute_whole_tree_published_mock_keys(
    source_roots: &[String],
) -> Result<std::collections::HashSet<String>, String> {
    let dag_roots = dag_source_roots(source_roots);
    if dag_roots.is_empty() {
        return Ok(std::collections::HashSet::new());
    }
    let t2a = std::time::Instant::now();
    let index = try_build_module_index(&dag_roots)?;
    eprintln!(
        "[floor-phase] phase=module-index state=completed wall_ms={} modules={}",
        t2a.elapsed().as_millis(),
        index.len()
    );
    let t2b = std::time::Instant::now();
    let mut declarers: Vec<Rc<v1_compiler_compile::SourceFile>> = Vec::new();
    for sf in index.values() {
        if !sf.content.contains("PublishedMockCase") {
            continue;
        }
        let Some(parsed) = crate::module_path_index::parsed_dag_file::parse_dag_file(
            std::path::Path::new(&sf.path),
        ) else {
            return Err(format!(
                "whole-tree published mock corpus: candidate {} matched the PublishedMockCase \
                 scan but could not be parsed, so its declarer status is unobserved",
                sf.path
            ));
        };
        let si = parsed.source_indices;
        let declares = parsed
            .items
            .iter()
            .any(|item| match item.type_annotation.clone() {
                Some(ty) => type_annotation_names_in(si.clone(), &ty, "PublishedMockCase"),
                None => false,
            });
        if declares {
            declarers.push(sf.clone());
        }
    }
    eprintln!(
        "[floor-phase] phase=declarer-discovery state=completed wall_ms={} declarers={}",
        t2b.elapsed().as_millis(),
        declarers.len()
    );
    if declarers.is_empty() {
        return Ok(std::collections::HashSet::new());
    }
    let t2c = std::time::Instant::now();
    let facts = build_module_graph_facts_live(&dag_roots);
    eprintln!(
        "[floor-phase] phase=whole-tree-graph-facts state=completed wall_ms={}",
        t2c.elapsed().as_millis()
    );
    let t2d = std::time::Instant::now();
    let all_sources = resolve_transitively(declarers, &index, &facts)?;
    eprintln!(
        "[floor-phase] phase=declarer-closure state=completed wall_ms={} sources={}",
        t2d.elapsed().as_millis(),
        all_sources.len()
    );
    if all_sources.is_empty() {
        return Ok(std::collections::HashSet::new());
    }
    let t2e = std::time::Instant::now();
    let source_count = all_sources.len();
    let (graph, source_indices) = resolved_graph_from_sources(all_sources)?;
    eprintln!(
        "[floor-phase] phase=closure-strict-resolve state=completed wall_ms={} sources={}",
        t2e.elapsed().as_millis(),
        source_count
    );
    let ctx = v1_interpreter::InterpContext::with_runtime_options(
        &graph,
        source_indices,
        v1_interpreter::ExecutionMode::Wet,
        None,
        None,
    );
    v1_interpreter::resolve_published_mock_keys(&ctx)
        .map_err(|e| format!("whole-tree published mock corpus precompute: {e}"))
}

pub struct WholeTreeCtx {
    pub ctx: v1_interpreter::InterpContext,
    pub modules_resolved: usize,
    pub modules_excluded: usize,
}

pub struct WholeTreeStrictSources {
    pub sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    pub modules_resolved: usize,
    pub modules_excluded: usize,
}

pub fn closure_subject_for_entry(index: &MultiEntryIndex, entry: &str) -> Result<String, String> {
    let sources = load_sources_for_entry_with_pool(index, entry)?;
    Ok(subject_digest_for_closure(&sources))
}

/// The payload a panic carried, as text. `panic!("…")` and `panic!("{x}")` produce `&str` and
/// `String` respectively and nothing else does in this crate; an unrecognised payload type is
/// named as such rather than rendered as an empty message, because a blank detail field would
/// read as "the panic said nothing" when the truth is "this runner could not read what it said".
fn panic_payload_text(payload: &(dyn std::any::Any + Send)) -> (String, PanicPayloadKind) {
    if let Some(s) = payload.downcast_ref::<&'static str>() {
        ((*s).to_string(), PanicPayloadKind::StringPayload)
    } else if let Some(s) = payload.downcast_ref::<String>() {
        (s.clone(), PanicPayloadKind::StringPayload)
    } else {
        (
            "panic payload is not a string; see the panic hook's stderr line for the message and \
             location"
                .to_string(),
            PanicPayloadKind::NonStringPayload,
        )
    }
}

pub(crate) fn classify_claim_panic(
    payload: Box<dyn std::any::Any + Send>,
) -> (String, PanicPayloadKind) {
    panic_payload_text(payload.as_ref())
}

#[cfg(test)]
mod panic_payload_kind_tests {
    use super::*;

    #[test]
    fn the_panic_catch_labels_each_payload_by_its_real_kind() {
        let prev = std::panic::take_hook();
        std::panic::set_hook(Box::new(|_| {}));
        let caught_str = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::panic::panic_any("a borrowed message")
        }));
        let caught_string = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::panic::panic_any(String::from("a real message"))
        }));
        let caught_u32 = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            std::panic::panic_any(42u32)
        }));
        std::panic::set_hook(prev);

        let (text, kind) = classify_claim_panic(caught_str.expect_err("&'static str must unwind"));
        assert_eq!(kind, PanicPayloadKind::StringPayload);
        assert_eq!(
            text, "a borrowed message",
            "the borrowed-str text is preserved"
        );
        assert_eq!(kind.token(), "string_payload");

        let (text, kind) = classify_claim_panic(caught_string.expect_err("String must unwind"));
        assert_eq!(kind, PanicPayloadKind::StringPayload);
        assert_eq!(text, "a real message", "the String text is preserved");
        assert_eq!(kind.token(), "string_payload");

        let (text, kind) =
            classify_claim_panic(caught_u32.expect_err("panic_any(42u32) must unwind"));
        assert_eq!(
            kind,
            PanicPayloadKind::NonStringPayload,
            "a u32 payload is not a string"
        );
        assert!(
            text.contains("not a string"),
            "the placeholder explains the absence: {text}"
        );
        assert_eq!(kind.token(), "non_string_payload");
    }
}

pub fn run_claim(ctx: &v1_interpreter::InterpContext, function: &str) -> ClaimOutcome {
    let _ = v1_interpreter::take_raise_path();
    let evaluated = match run_claim_evaluation(ctx, function) {
        Ok(result) => result,
        Err((payload, payload_kind)) => {
            return ClaimOutcome::Panicked {
                payload,
                payload_kind,
            }
        }
    };
    match evaluated {
        Ok(v1_interpreter::Value::Bool(true)) => ClaimOutcome::Pass,
        Ok(v1_interpreter::Value::Bool(false)) => ClaimOutcome::Fail,
        Ok(other) if fixture_row_route::is_compile_fixture_row(ctx, &other) => {
            fixture_row_route::run_fixture_row_claim(ctx, function, &other)
        }
        Ok(other) => match classify_exit(&other, ctx) {
            ExitClass::Success => ClaimOutcome::Pass,
            ExitClass::Failure { code, reason } => ClaimOutcome::ExitFailure { code, reason },
            ExitClass::NotProcessExit { type_name } => ClaimOutcome::NotBool { got: type_name },
        },
        Err(e) => match v1_interpreter::map_budget_error_to_witness_refusal(e) {
            v1_interpreter::InterpError::HostToolUnresolved { name, probed } => {
                ClaimOutcome::HostToolUnresolved { name, probed }
            }
            v1_interpreter::InterpError::HostEffectRefused { operation, ground } => {
                ClaimOutcome::HostEffectRefused { operation, ground }
            }
            v1_interpreter::InterpError::EvalBudgetExceeded { cpu_ms, budget_ms } => {
                ClaimOutcome::BudgetInterrupted {
                    elapsed_at_least_ms: cpu_ms,
                    budget_ms,
                    kind: BudgetKind::Cpu,
                }
            }
            v1_interpreter::InterpError::WitnessWallBudgetExceeded { wall_ms, budget_ms } => {
                ClaimOutcome::BudgetInterrupted {
                    elapsed_at_least_ms: wall_ms,
                    budget_ms,
                    kind: BudgetKind::Wall,
                }
            }
            other => ClaimOutcome::RuntimeError {
                cause: WitnessRuntimeCause::of_interp_error(&other),
                message: format!("{other}"),
                raised_in: v1_interpreter::take_raise_path(),
            },
        },
    }
}

#[derive(Debug, PartialEq, Eq)]
enum ExpectedRedArm {
    Held,
    NowPassing,
    BudgetRefused,
    RuntimeErrored,
    ObservationUnreadable,
    Aborted,
    PassedOverBudget,
    HostToolUnresolved,
    HostEffectRefused,
}

pub fn effect_refusal_ground_verdict(
    ground: &v1_interpreter::EffectRefusalGround,
) -> crate::v1_compiler_expected_red_roster_join::EffectRefusalGround {
    use crate::v1_compiler_expected_red_roster_join::EffectRefusalGround as Modeled;
    match ground {
        v1_interpreter::EffectRefusalGround::UnpublishedMockCase { .. } => {
            Modeled::UnpublishedMockCase
        }
        v1_interpreter::EffectRefusalGround::NoMockResponse => Modeled::NoMockResponse,
        v1_interpreter::EffectRefusalGround::FilesystemRemoval => Modeled::FilesystemRemoval,
        v1_interpreter::EffectRefusalGround::FrameNotRealizableUnderMode => {
            Modeled::FrameNotRealizableUnderMode
        }
    }
}

fn expected_red_arm(outcome: &ClaimOutcome) -> ExpectedRedArm {
    match outcome {
        ClaimOutcome::Pass => ExpectedRedArm::NowPassing,
        ClaimOutcome::BudgetInterrupted { .. } => ExpectedRedArm::BudgetRefused,
        ClaimOutcome::CompletedOverBudget { .. } => ExpectedRedArm::PassedOverBudget,
        ClaimOutcome::Fail => ExpectedRedArm::Held,
        ClaimOutcome::ExitFailure { .. } => ExpectedRedArm::Held,
        ClaimOutcome::RuntimeError { .. } => ExpectedRedArm::RuntimeErrored,
        ClaimOutcome::NotBool { .. } => ExpectedRedArm::ObservationUnreadable,
        ClaimOutcome::HostToolUnresolved { .. } => ExpectedRedArm::HostToolUnresolved,
        ClaimOutcome::HostEffectRefused { .. } => ExpectedRedArm::HostEffectRefused,
        ClaimOutcome::FixtureCheckRefused { .. } => ExpectedRedArm::ObservationUnreadable,
        ClaimOutcome::CacheNamespaceUnobserved { .. } => ExpectedRedArm::ObservationUnreadable,
        ClaimOutcome::Panicked { .. } | ClaimOutcome::NotAttempted { .. } => {
            ExpectedRedArm::Aborted
        }
    }
}

#[cfg(test)]
mod exit_failure_outcome_tests {
    use super::*;

    #[test]
    fn an_exit_failure_reason_reaches_every_projection() {
        let outcome = ClaimOutcome::ExitFailure {
            code: 1,
            reason: Some("emit-host smoke verdicts: rust=pass go=FAIL".to_string()),
        };
        assert!(matches!(expected_red_arm(&outcome), ExpectedRedArm::Held));
        assert!(matches!(
            CiWitnessVerdict::from_outcome(&outcome, false),
            CiWitnessVerdict::Failed
        ));
    }

    #[test]
    fn an_exit_failure_is_never_reported_as_a_bool_false_in_the_roster_join() {
        let verdict = witness_eval_verdict_from_claim_outcome(&ClaimOutcome::ExitFailure {
            code: 1,
            reason: Some("go=FAIL".to_string()),
        });
        assert_eq!(
            verdict,
            Some(
                crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::ExitFailure {
                    code: 1,
                    reason: "go=FAIL".to_string(),
                }
            )
        );
        let classification = crate::v1_compiler_expected_red_roster_join::classify_verdict(
            std::rc::Rc::new(verdict.unwrap()),
        );
        assert_eq!(
            classification.disposition,
            std::rc::Rc::new(
                crate::v1_compiler_expected_red_roster_join::ExpectedRedJoinDisposition::StillRed
            )
        );
        assert_eq!(classification.detail, "exit 1: go=FAIL");
    }
}

fn crossing_figure_ms(nanos: u128) -> u64 {
    nanos.div_ceil(1_000_000) as u64
}

fn budget_completion_outcome(
    budget: Option<u64>,
    outcome: ClaimOutcome,
    cpu_nanos: u128,
) -> ClaimOutcome {
    match (budget, outcome) {
        (Some(budget_ms), ClaimOutcome::Pass) if cpu_nanos > u128::from(budget_ms) * 1_000_000 => {
            ClaimOutcome::CompletedOverBudget {
                elapsed_ms: crossing_figure_ms(cpu_nanos),
                budget_ms,
                kind: BudgetKind::Cpu,
            }
        }
        (_, o) => o,
    }
}

fn marginal_wall_nanos(measured_wall_nanos: u128, fill_wall_nanos: u128) -> u128 {
    measured_wall_nanos.saturating_sub(fill_wall_nanos)
}

fn wall_budget_completion_outcome(
    budget: Option<u64>,
    outcome: ClaimOutcome,
    wall_nanos: u128,
) -> ClaimOutcome {
    match (budget, outcome) {
        (Some(budget_ms), ClaimOutcome::Pass) if wall_nanos > u128::from(budget_ms) * 1_000_000 => {
            ClaimOutcome::CompletedOverBudget {
                elapsed_ms: crossing_figure_ms(wall_nanos),
                budget_ms,
                kind: BudgetKind::Wall,
            }
        }
        (_, o) => o,
    }
}

#[cfg(test)]
mod budget_completion_tests {
    use super::*;

    #[test]
    fn pass_over_budget_converts_to_typed_refusal() {
        match budget_completion_outcome(Some(5), ClaimOutcome::Pass, 6_000_000) {
            ClaimOutcome::CompletedOverBudget {
                elapsed_ms,
                budget_ms,
                kind,
            } => {
                assert_eq!(budget_ms, 5);
                assert_eq!(elapsed_ms, 6);
                assert_eq!(kind, BudgetKind::Cpu, "CPU budget must not report as wall");
            }
            other => panic!("expected CompletedOverBudget, got {other:?}"),
        }
    }

    #[test]
    fn a_shared_fill_is_not_charged_to_the_claim_that_paid_it() {
        let measured_wall_nanos = 18_001_000_000u128;
        let fill_wall_nanos = 18_000_000_000u128;
        let budget_ms = 10_000u64;

        assert!(
            matches!(
                wall_budget_completion_outcome(
                    Some(budget_ms),
                    ClaimOutcome::Pass,
                    marginal_wall_nanos(measured_wall_nanos, fill_wall_nanos),
                ),
                ClaimOutcome::Pass
            ),
            "a 1ms claim must not refuse a 10s ceiling because it paid an 18s shared fill"
        );

        match wall_budget_completion_outcome(
            Some(budget_ms),
            ClaimOutcome::Pass,
            measured_wall_nanos,
        ) {
            ClaimOutcome::CompletedOverBudget { kind, .. } => {
                assert_eq!(kind, BudgetKind::Wall);
            }
            other => panic!("the unsplit figure must still refuse, got {other:?}"),
        }
    }

    #[test]
    fn the_two_wall_halves_sum_to_the_measured_cost() {
        let measured_wall_nanos = 18_001_000_000u128;
        let fill_wall_nanos = 18_000_000_000u128;
        assert_eq!(
            marginal_wall_nanos(measured_wall_nanos, fill_wall_nanos) + fill_wall_nanos,
            measured_wall_nanos
        );
    }

    #[test]
    fn a_fill_longer_than_the_claim_saturates() {
        assert_eq!(marginal_wall_nanos(5, 9), 0);
    }

    #[test]
    fn pass_under_budget_stays_pass() {
        assert!(matches!(
            budget_completion_outcome(Some(5), ClaimOutcome::Pass, 4_000_000),
            ClaimOutcome::Pass
        ));
    }

    #[test]
    fn performance_receipt_carries_the_enforced_cpu_clock_beside_wall() {
        let receipt = v1_interpreter::performance_receipt_from_witness(
            "subj".to_string(),
            "claim",
            9_000_000,
            4_000_000,
            77,
        );
        assert_eq!(
            receipt.wall_nanos, 9_000_000,
            "wall is the measurement basis"
        );
        assert_eq!(receipt.cpu_nanos, 4_000_000, "cpu is the enforcement basis");
        assert_eq!(
            receipt.eval_steps, 77,
            "the work measure is carried beside both clocks, not derived from either"
        );
        assert_ne!(
            receipt.wall_nanos, receipt.cpu_nanos,
            "the two clocks must be carried independently, not aliased"
        );

        let budget_ms = 5u64;
        assert!(
            receipt.cpu_nanos <= receipt.wall_nanos,
            "single-threaded eval: cpu must be bounded above by wall"
        );
        assert!(matches!(
            budget_completion_outcome(Some(budget_ms), ClaimOutcome::Pass, receipt.cpu_nanos),
            ClaimOutcome::Pass
        ));
        assert!(matches!(
            budget_completion_outcome(Some(budget_ms), ClaimOutcome::Pass, receipt.wall_nanos),
            ClaimOutcome::CompletedOverBudget { .. }
        ));
    }

    #[test]
    fn no_budget_never_converts() {
        assert!(matches!(
            budget_completion_outcome(None, ClaimOutcome::Pass, u128::MAX),
            ClaimOutcome::Pass
        ));
    }

    #[test]
    fn over_budget_fail_keeps_its_finding() {
        assert!(matches!(
            budget_completion_outcome(Some(5), ClaimOutcome::Fail, 6_000_000),
            ClaimOutcome::Fail
        ));
    }

    #[test]
    fn pass_over_wall_budget_converts_to_typed_refusal() {
        match wall_budget_completion_outcome(Some(600), ClaimOutcome::Pass, 601_000_000_000) {
            ClaimOutcome::CompletedOverBudget {
                elapsed_ms,
                budget_ms,
                kind,
            } => {
                assert_eq!(budget_ms, 600);
                assert_eq!(elapsed_ms, 601_000);
                assert_eq!(kind, BudgetKind::Wall, "wall budget must not report as CPU");
            }
            other => panic!("expected CompletedOverBudget, got {other:?}"),
        }
    }

    #[test]
    fn the_two_budget_arms_project_apart_in_every_consumer() {
        let interrupted = ClaimOutcome::BudgetInterrupted {
            elapsed_at_least_ms: 57_193,
            budget_ms: 5_000,
            kind: BudgetKind::Cpu,
        };
        let completed = ClaimOutcome::CompletedOverBudget {
            elapsed_ms: 57_193,
            budget_ms: 5_000,
            kind: BudgetKind::Cpu,
        };

        assert_eq!(
            CiWitnessVerdict::from_outcome(&interrupted, false),
            CiWitnessVerdict::BudgetRefused
        );
        assert_eq!(
            CiWitnessVerdict::from_outcome(&completed, false),
            CiWitnessVerdict::PassedOverBudget
        );

        assert_ne!(
            witness_execution_outcome_label(&interrupted),
            witness_execution_outcome_label(&completed)
        );
    }

    #[test]
    fn cpu_and_wall_kills_do_not_collapse_into_one_state() {
        let cpu = budget_completion_outcome(Some(5), ClaimOutcome::Pass, 6_000_000);
        let wall = wall_budget_completion_outcome(Some(5), ClaimOutcome::Pass, 6_000_000);
        assert_ne!(
            cpu, wall,
            "identical numbers on different clocks must not be the same value"
        );
        assert!(matches!(
            cpu,
            ClaimOutcome::CompletedOverBudget {
                kind: BudgetKind::Cpu,
                ..
            }
        ));
        assert!(matches!(
            wall,
            ClaimOutcome::CompletedOverBudget {
                kind: BudgetKind::Wall,
                ..
            }
        ));
    }
}

pub fn run_value(
    ctx: &v1_interpreter::InterpContext,
    function: &str,
) -> Result<v1_interpreter::Value, String> {
    v1_interpreter::run_in_context(ctx, function).map_err(|e| format!("{}", e))
}


pub fn parse_run_arg_specs(raw: &[String]) -> Result<Vec<(String, String)>, String> {
    raw.iter()
        .map(|spec| match spec.split_once('=') {
            Some((name, value)) if !name.is_empty() => Ok((name.to_string(), value.to_string())),
            Some(_) => Err(format!("--arg `{spec}`: empty parameter name before `=`")),
            None => Err(format!(
                "--arg `{spec}`: expected `name=value` (named arguments only)"
            )),
        })
        .collect()
}

fn parse_cli_decimal_int(text: &str) -> Option<i64> {
    if text.is_empty() {
        return None;
    }
    let digits = match text.as_bytes() {
        [b'-', rest @ ..] | [b'+', rest @ ..] => rest,
        rest => rest,
    };
    if digits.is_empty() || !digits.iter().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

#[derive(Clone, Debug)]
pub enum CliArgAdmission {
    String,
    Int,
    Bool,
    RefinedString {
        display: String,
        predicates: Vec<String>,
    },
    Unsupported {
        display: String,
    },
}

fn cli_arg_no_inhabitance_route(function: &str, param: &str, type_label: &str) -> String {
    format!(
        "--arg `{param}`: function `{function}` declares `{param}: {type_label}`, \
         which `gunbc run --arg` cannot inhabit; only kernel String, Int, Bool, \
         and std.types NonEmptyStr are admitted"
    )
}

pub fn bind_cli_arg_text(
    function: &str,
    param: &str,
    admission: &CliArgAdmission,
    text: &str,
) -> Result<v1_interpreter::Value, String> {
    match admission {
        CliArgAdmission::String => Ok(str_value(text)),
        CliArgAdmission::Int => bind_cli_int(function, param, "Int", text),
        CliArgAdmission::Bool => match text {
            "true" => Ok(Value::Bool(true)),
            "false" => Ok(Value::Bool(false)),
            _ => Err(format!(
                "--arg `{param}`: function `{function}` declares `{param}: Bool`, \
                 but `{text}` is not `true` or `false`"
            )),
        },
        CliArgAdmission::RefinedString {
            display,
            predicates,
        } => {
            for pred in predicates {
                match v1_compiler_infer::decidable_where_string_predicate_holds(
                    pred.clone(),
                    text.to_string(),
                ) {
                    Some(true) => {}
                    Some(false) => {
                        return Err(format!(
                            "--arg `{param}`: function `{function}` declares `{param}: {display}`, \
                             but the value fails `{pred}`"
                        ));
                    }
                    None => {
                        return Err(cli_arg_no_inhabitance_route(function, param, display));
                    }
                }
            }
            Ok(str_value(text))
        }
        CliArgAdmission::Unsupported { display } => {
            Err(cli_arg_no_inhabitance_route(function, param, display))
        }
    }
}

fn bind_cli_int(
    function: &str,
    param: &str,
    type_label: &str,
    text: &str,
) -> Result<v1_interpreter::Value, String> {
    match parse_cli_decimal_int(text) {
        Some(n) => Ok(Value::Int(n)),
        None => Err(format!(
            "--arg `{param}`: function `{function}` declares `{param}: {type_label}`, \
             but `{text}` is not a decimal integer"
        )),
    }
}

fn cli_arg_resolved_type_node(type_expr: Rc<Node>) -> Rc<Node> {
    match type_expr.inferred.as_deref() {
        Some(InferredNode::Resolved { node }) => node.clone(),
        _ => type_expr,
    }
}

fn type_nodes_name_the_same_declaration(a: &Rc<Node>, b: &Rc<Node>) -> bool {
    Rc::ptr_eq(a, b)
        || match (&a.ident_span, &b.ident_span) {
            (Some(left), Some(right)) => left.file == right.file && left.start == right.start,
            _ => false,
        }
}

fn std_types_nonempty_str_item(ctx: &v1_interpreter::InterpContext) -> Option<Rc<Node>> {
    let tm = ctx.typed_module_for_authored_path("std.types")?;
    tm.items
        .iter()
        .find(|item| authored_name_at(ctx.source_indices.clone(), (*item).clone()) == "NonEmptyStr")
        .cloned()
}

fn nonempty_str_predicates_from_decl(
    ctx: &v1_interpreter::InterpContext,
    decl: &Rc<Node>,
) -> Option<Vec<String>> {
    let mut ty = v1_interpreter::type_declaration_rhs(decl)?;
    let mut preds = Vec::new();
    for _ in 0..8 {
        if !v1_compiler_infer::is_where_refinement_type(ty.clone()) {
            break;
        }
        for pred in v1_compiler_infer::type_expr_where_refinement_predicates(ty.clone())
            .iter()
            .cloned()
        {
            let pname = v1_compiler_infer::where_predicate_name_at(
                pred.clone(),
                ctx.source_indices.clone(),
            );
            if pname.is_empty()
                || v1_compiler_infer::where_refinement_is_deferred_predicate(pname.clone())
                || !v1_compiler_infer::where_refinement_is_string_literal_predicate(pname.clone())
            {
                return None;
            }
            preds.push(pname);
        }
        ty = ty.children.iter().next().cloned()?;
    }
    let kernel_string = match type_reference_identity(ty.clone()).as_ref() {
        TypeReferenceIdentity::ReferenceResolvedToDeclaration { provenance }
        | TypeReferenceIdentity::ReferenceIsTheDeclaration { provenance } => {
            matches!(
                provenance.as_ref(),
                TypeDeclarationProvenance::KernelMinted { minted_name } if minted_name == "String"
            )
        }
        TypeReferenceIdentity::ReferenceIsTypeVariableBinder { .. }
        | TypeReferenceIdentity::ReferenceIdentityUnavailable { .. } => false,
    };
    if kernel_string && preds == ["string_non_empty".to_string()] {
        Some(preds)
    } else {
        None
    }
}

fn cli_arg_admission_from_type_expr(
    ctx: &v1_interpreter::InterpContext,
    type_expr: Rc<Node>,
) -> CliArgAdmission {
    let display = v1_compiler_infer::type_node_label(type_expr.clone(), ctx.source_indices.clone());
    match type_reference_identity(type_expr.clone()).as_ref() {
        TypeReferenceIdentity::ReferenceResolvedToDeclaration { provenance }
        | TypeReferenceIdentity::ReferenceIsTheDeclaration { provenance } => {
            match provenance.as_ref() {
                TypeDeclarationProvenance::KernelMinted { minted_name } => {
                    return cli_arg_admission_for_kernel(minted_name, display);
                }
                TypeDeclarationProvenance::CorpusDeclared { .. }
                | TypeDeclarationProvenance::DeclarationIdentityAbsent => {}
            }
        }
        TypeReferenceIdentity::ReferenceIsTypeVariableBinder { .. }
        | TypeReferenceIdentity::ReferenceIdentityUnavailable { .. } => {}
    }
    std_types_nonempty_str_admission(ctx, type_expr, display)
}

fn refers_to_std_types_nonempty_str(
    ctx: &v1_interpreter::InterpContext,
    type_expr: Rc<Node>,
    decl: &Rc<Node>,
) -> bool {
    let resolved = cli_arg_resolved_type_node(type_expr.clone());
    if type_nodes_name_the_same_declaration(&resolved, decl) {
        return true;
    }
    let decl_id = node_declaration_identity(decl.clone(), ctx.source_indices.clone());
    let ref_id = v1_compiler_infer::type_reference_identity(type_expr, ctx.source_indices.clone());
    !decl_id.is_empty() && ref_id == decl_id
}

fn std_types_nonempty_str_admission(
    ctx: &v1_interpreter::InterpContext,
    type_expr: Rc<Node>,
    display: String,
) -> CliArgAdmission {
    let Some(decl) = std_types_nonempty_str_item(ctx) else {
        return CliArgAdmission::Unsupported { display };
    };
    if !refers_to_std_types_nonempty_str(ctx, type_expr, &decl) {
        return CliArgAdmission::Unsupported { display };
    }
    match nonempty_str_predicates_from_decl(ctx, &decl) {
        Some(predicates) => CliArgAdmission::RefinedString {
            display,
            predicates,
        },
        None => CliArgAdmission::Unsupported { display },
    }
}

fn cli_arg_admission_for_kernel(ground: &str, display: String) -> CliArgAdmission {
    match ground {
        "String" => CliArgAdmission::String,
        "Int" => CliArgAdmission::Int,
        "Bool" => CliArgAdmission::Bool,
        _ => CliArgAdmission::Unsupported { display },
    }
}

pub fn bind_run_arg_specs_against_admissions(
    function: &str,
    declared: &[(String, CliArgAdmission)],
    specs: &[(String, String)],
) -> Result<Vec<(Option<String>, v1_interpreter::Value)>, String> {
    let mut seen = HashSet::new();
    let mut bound = Vec::with_capacity(specs.len());
    for (name, text) in specs {
        if !seen.insert(name.clone()) {
            return Err(format!(
                "--arg `{name}`: supplied more than once for function `{function}`"
            ));
        }
        let admission = match declared.iter().find(|(n, _)| n == name) {
            Some((_, a)) => a,
            None => {
                let known: Vec<&str> = declared.iter().map(|(n, _)| n.as_str()).collect();
                return Err(format!(
                    "--arg `{name}`: function `{function}` has no parameter `{name}` \
                     (declared: {})",
                    if known.is_empty() {
                        "(none)".to_string()
                    } else {
                        known.join(", ")
                    }
                ));
            }
        };
        bound.push((
            Some(name.clone()),
            bind_cli_arg_text(function, name, admission, text)?,
        ));
    }
    Ok(bound)
}

pub fn bind_run_args_for_entry(
    ctx: &v1_interpreter::InterpContext,
    entry_fn: &str,
    specs: &[(String, String)],
) -> Result<Vec<(Option<String>, v1_interpreter::Value)>, String> {
    if specs.is_empty() {
        return Ok(Vec::new());
    }
    let declared = v1_interpreter::declared_parameter_type_exprs(ctx, entry_fn)
        .ok_or_else(|| format!("--arg: function `{entry_fn}` is not in the loaded entry"))?;
    let admissions: Vec<(String, CliArgAdmission)> = declared
        .into_iter()
        .map(|(name, ty)| (name, cli_arg_admission_from_type_expr(ctx, ty)))
        .collect();
    bind_run_arg_specs_against_admissions(entry_fn, &admissions, specs)
}

pub enum ExitClass {
    Success,
    Failure { code: i32, reason: Option<String> },
    NotProcessExit { type_name: String },
}

fn bootstrap_invocation_receipt_path(receipt_root: &str) -> Result<std::path::PathBuf, String> {
    static INVOCATION_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);
    std::fs::create_dir_all(receipt_root).map_err(|error| {
        format!("could not create bootstrap receipt root `{receipt_root}`: {error}")
    })?;
    let sequence = INVOCATION_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    Ok(std::path::Path::new(receipt_root)
        .join(format!("receipt-{}-{sequence}", std::process::id())))
}

static SEED_BUILD_IDENTITY: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

pub fn bind_seed_build_identity(identity: &'static str) {
    let bound = *SEED_BUILD_IDENTITY.get_or_init(|| identity);
    if bound != identity {
        eprintln!(
            "REFUSED: seed build identity bound twice with different values ({bound} then {identity})"
        );
        std::process::exit(2);
    }
    std::env::set_var(
        "GUNBC_CARRIED_COMPILER_IDENTITY",
        crate::closure_identity::carried_compiler_identity(),
    );
}

#[derive(Debug)]
pub enum LoadEntryRefusal {
    /// The closure did not resolve; the resolve's own located cause.
    Resolve(EntryResolveRefusal),
    /// The resolved-program store refused: a corrupt or unreadable entry, an unreadable store, or a
    /// store whose key cannot be completed. Nothing was resolved.
    Store(String),
    WrongAccount(resolved_program_store::AccountMismatch),
}

impl LoadEntryRefusal {
    pub fn exit_status(&self) -> i32 {
        match self {
            LoadEntryRefusal::Resolve(_) => 1,
            LoadEntryRefusal::Store(_) | LoadEntryRefusal::WrongAccount(_) => 2,
        }
    }
}

impl std::fmt::Display for LoadEntryRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            LoadEntryRefusal::Resolve(cause) => f.write_str(cause.message()),
            LoadEntryRefusal::Store(cause) => write!(f, "resolved-program store: {cause}"),
            LoadEntryRefusal::WrongAccount(mismatch) => write!(
                f,
                "resolved-program store: {mismatch}. Nothing was resolved and nothing in the store was \
                 touched"
            ),
        }
    }
}

/// The resolved-program store a run uses: the provisioned directory beside the running binary
/// (`resolved_program_store::store_beside_running_binary`). The run verb and the bootstrap operations
/// pass this, and so does the claim route of `gunbc test`; its instrument readers pass `None`.
pub fn resolved_program_store_beside_running_binary(
) -> Result<Option<std::path::PathBuf>, LoadEntryRefusal> {
    resolved_program_store::store_beside_running_binary()
}

#[allow(clippy::type_complexity)]
pub fn load_entry_for_functions(
    source_roots: &[String],
    entry_file: &str,
    functions: &[impl AsRef<str>],
    execution_mode: v1_interpreter::ExecutionMode,
    resolved_program_store_root: Option<&std::path::Path>,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        v1_interpreter::InterpContext,
    ),
    LoadEntryRefusal,
> {
    let workspace = process_workspace_root();
    if let Some(refusal) = source_roots
        .iter()
        .find_map(|root| absolute_argument_outside_workspace(&workspace, "--source-root", root))
        .or_else(|| absolute_argument_outside_workspace(&workspace, "--entry", entry_file))
    {
        return Err(LoadEntryRefusal::Resolve(
            EntryResolveRefusal::ResolveInfrastructure { message: refusal },
        ));
    }
    let requested: Vec<_> = functions
        .iter()
        .map(|function| function.as_ref().to_owned())
        .collect();
    let session = EntrySession::per_entry(source_roots);
    let load_started = std::time::Instant::now();
    let loaded = match load_program(
        &session,
        ProgramEntry::Path(entry_file),
        &requested,
        resolved_program_store_root,
    ) {
        Ok(loaded) => loaded,
        Err(refusal @ LoadEntryRefusal::Resolve(_)) => {
            report_pre_entry_phases(load_started.elapsed(), source_roots, None);
            return Err(refusal);
        }
        Err(refusal) => return Err(refusal),
    };
    Ok(enter_loaded_program(loaded, source_roots, execution_mode))
}

/// Hand a loaded program to the evaluator and print its pre-entry receipt: the reuse phases for a
/// stored program, the resolve phases for a resolved one. Shared by [`load_entry_for_functions`] and
/// [`load_entry_from_binary_slice`], so both origins report one receipt shape.
fn enter_loaded_program(
    loaded: LoadedProgram,
    source_roots: &[String],
    execution_mode: v1_interpreter::ExecutionMode,
) -> (
    Rc<v1_compiler_compile::ResolvedGraph>,
    v1_interpreter::InterpContext,
) {
    let started = std::time::Instant::now();
    let ctx = make_eval_context(
        loaded.graph.as_ref(),
        loaded.source_indices.clone(),
        execution_mode,
    );
    match loaded.route {
        LoadRoute::Stored { lookup } => report_reuse_pre_entry_phases(
            lookup,
            started.elapsed(),
            source_roots,
            Some(loaded.source_indices.len()),
        ),
        LoadRoute::Resolved { resolve } => {
            report_pre_entry_phases(resolve, source_roots, Some(loaded.source_indices.len()))
        }
    }
    (loaded.graph, ctx)
}

/// The demand-acquisition session a load resolves through: one a caller holds across several
/// entries, or one built for a single entry when its program is not found in the store.
pub(crate) struct EntrySession<'a> {
    source_roots: &'a [String],
    held: Option<&'a DemandAcquisition>,
    built: std::cell::OnceCell<DemandAcquisition>,
}

impl<'a> EntrySession<'a> {
    pub(crate) fn per_entry(source_roots: &'a [String]) -> Self {
        EntrySession {
            source_roots,
            held: None,
            built: std::cell::OnceCell::new(),
        }
    }

    pub(crate) fn shared(acquisition: &'a DemandAcquisition) -> Self {
        EntrySession {
            source_roots: acquisition.source_roots(),
            held: Some(acquisition),
            built: std::cell::OnceCell::new(),
        }
    }

    fn admission_identity(&self) -> String {
        match self.held {
            Some(acquisition) => acquisition.admission_identity(),
            None => DemandAcquisition::entry_admission_identity(
                demand_acquire::CustomRootDuplicate::Refuse,
            ),
        }
    }

    fn acquisition(&self) -> Result<&DemandAcquisition, EntryResolveRefusal> {
        if let Some(acquisition) = self.held {
            return Ok(acquisition);
        }
        if self.built.get().is_none() {
            let built = DemandAcquisition::for_entry(
                self.source_roots,
                demand_acquire::CustomRootDuplicate::Refuse,
            )
            .map_err(|message| EntryResolveRefusal::ResolveInfrastructure { message })?;
            let _ = self.built.set(built);
        }
        Ok(self.built.get().expect("built above"))
    }
}

/// The entry a load resolves: a path the caller names, or a source a selection already read.
pub(crate) enum ProgramEntry<'a> {
    Path(&'a str),
    Read {
        module: &'a str,
        source: &'a Rc<v1_compiler_compile::SourceFile>,
    },
}

impl ProgramEntry<'_> {
    fn spelling(&self) -> &str {
        match self {
            ProgramEntry::Path(path) => path,
            ProgramEntry::Read { source, .. } => &source.path,
        }
    }
}

pub(crate) enum LoadRoute {
    Stored { lookup: std::time::Duration },
    Resolved { resolve: std::time::Duration },
}

pub(crate) struct LoadedProgram {
    pub graph: Rc<v1_compiler_compile::ResolvedGraph>,
    pub source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    pub subject: crate::v1_rt::Hash,
    pub route: LoadRoute,
}

/// THE ONE LOAD OF A NAMED ENTRY, for `gunbc run`, every bootstrap operation row and every entry a
/// `gunbc test` selection holds: the resolved-program store first, then the demand-acquired resolve
/// SCOPED to the requested functions, which the store then holds.
///
/// `functions` are the designations the caller will execute, bare (`main`) or qualified
/// (`a.b.entry`). The typecheck's `ReachableFrom` scope seeds on AUTHORED declaration names
/// (`v1.compiler.infer` `realization_names`), so the scope is seeded with each designation's
/// last segment -- the same reading `realization_includes` gives a qualified name. Seeding with
/// the qualified spelling would match no declaration and realize nothing the function demands.
///
/// There is no fallback to the whole-tree `resolve_entry_graph`: a closure that does not settle
/// refuses with the resolve's own located cause. The resolve already refuses every
/// interpreter-blocking diagnostic in the settled graph, so no second gate follows it.
pub(crate) fn load_program(
    session: &EntrySession<'_>,
    entry: ProgramEntry<'_>,
    functions: &[String],
    resolved_program_store_root: Option<&std::path::Path>,
) -> Result<LoadedProgram, LoadEntryRefusal> {
    let resolve_started = std::time::Instant::now();
    // THE RESOLVED-PROGRAM STORE LOOKUP (gunbc.design_ruling::resolved_program_reuse_operator_ruled_2026_12_05;
    // hold lifted by resolved_program_store_host_wiring_hold_lifted_2026_12_09). The resolve
    // below is this store's MISS PATH. A run with a store starts the
    // stored program when a manifest stored under its scope still holds for the tree -- no resolve and
    // no typing, which the pre-entry receipt shows by recording neither phase. A store that cannot be
    // read REFUSES the run: it never resolves past it. With no store every run resolves, as before.
    let workspace_root = workspace_root();
    let store_slot = match resolved_program_store_root {
        Some(root) => match resolved_program_store::program_scope(
            crate::closure_identity::carried_compiler_identity(),
            root,
            &workspace_root,
            session.source_roots,
            &session.admission_identity(),
            entry.spelling(),
            functions,
        ) {
            Ok(scope) => Some((root, scope)),
            Err(cause) => return Err(LoadEntryRefusal::Store(cause)),
        },
        None => None,
    };
    if let Some((root, scope)) = store_slot.as_ref() {
        match resolved_program_store::lookup(root, &workspace_root, scope) {
            resolved_program_store::Lookup::Hit {
                record,
                key,
                closure,
                facts,
            } => {
                eprintln!(
                    "[resolved-program] reuse key={key} compiler={} closure={closure} scope={} \
                     read_set_facts={} path={}",
                    scope.compiler,
                    scope.scope,
                    facts.len(),
                    resolved_program_store::program_path(root, &key).display()
                );
                let mut held = demand_acquire::AcquiredReads::default();
                for fact in facts {
                    if fact.kind == "dir" || fact.kind == "file" {
                        held.observed
                            .insert((fact.kind.clone(), fact.path.clone()), fact.observation);
                    }
                    held.facts.insert((fact.kind, fact.path));
                }
                demand_acquire::read_set_replay(&held);
                eprintln!(
                    "[resolved-program] loaded stored program: resolve 0 modules, typing 0 functions"
                );
                return Ok(LoadedProgram {
                    graph: record.graph,
                    source_indices: record.source_indices,
                    subject: record.subject,
                    route: LoadRoute::Stored {
                        lookup: resolve_started.elapsed(),
                    },
                });
            }
            resolved_program_store::Lookup::Corrupt { entry, cause } => {
                return Err(stored_entry_refusal(&entry, &cause));
            }
            resolved_program_store::Lookup::Denied(mismatch) => {
                return Err(LoadEntryRefusal::WrongAccount(mismatch));
            }
            resolved_program_store::Lookup::Miss => {
                eprintln!(
                    "[resolved-program] miss compiler={} scope={} store={}",
                    scope.compiler,
                    scope.scope,
                    root.display()
                );
                demand_acquire::read_set_collect_begin();
            }
        }
    }
    let resolved = session.acquisition().and_then(|acquisition| {
        acquisition.replay_admission_facts();
        match entry {
            ProgramEntry::Path(path) => acquisition.resolve_path(path, functions),
            ProgramEntry::Read { module, source } => {
                demand_acquire::read_set_record(
                    "file",
                    &workspace_relative_entry_path(&source.path),
                );
                acquisition.resolve(module, source, functions)
            }
        }
    });
    let recorded = if store_slot.is_some() {
        demand_acquire::read_set_collect_take()
    } else {
        None
    };
    let resolved = resolved.map_err(LoadEntryRefusal::Resolve)?;
    let record = resolved_program_store::ResolvedProgramRecord {
        subject: subject_digest_for_closure(&resolved.sources),
        graph: resolved.graph,
        source_indices: resolved.source_indices,
    };
    let resolve = resolve_started.elapsed();
    // THE STORE COMMIT (miss path only): the program is keyed by the read set this resolve recorded,
    // published create-new, then its manifest, then the family budget is held. A commit that cannot
    // complete is named and the run proceeds -- the run resolved correctly.
    if let Some((root, scope)) = store_slot.as_ref() {
        report_store_commit(
            root,
            resolved_program_store::commit(root, &workspace_root, scope, recorded, &record),
            "",
        );
    }
    Ok(LoadedProgram {
        graph: record.graph,
        source_indices: record.source_indices,
        subject: record.subject,
        route: LoadRoute::Resolved { resolve },
    })
}

/// The running binary's source slice, read from the object store of the checkout the process runs in
/// (its working directory, which is also the checkout the operation acts on). Prints one
/// `[client-source]` line naming the revision and the trees, and says so when the binary was built
/// beside uncommitted edits: those edits are not a revision, so they are not part of the slice, and
/// the client runs from the commit they were made on.
fn running_binary_source_slice(
    build_identity: &str,
    source_roots: &[String],
) -> Result<(PathBuf, resolved_program_store::BinarySourceSlice), String> {
    let repo = std::env::current_dir()
        .map_err(|e| format!("the working directory could not be read: {e}"))?;
    let revision = resolved_program_store::binary_source_revision(build_identity)?;
    let slice = resolved_program_store::observe_binary_source_slice(&repo, revision, source_roots)?;
    let trees = slice
        .roots
        .iter()
        .map(|(root, tree)| format!("{root}={tree}"))
        .collect::<Vec<_>>()
        .join(" ");
    eprintln!(
        "[client-source] the running binary's sources: revision={} {trees} closure={}",
        resolved_program_store::binary_source_object(&slice.revision),
        slice.closure
    );
    if let resolved_program_store::BinarySourceRevision::CommitBuiltDirty { commit } =
        &slice.revision
    {
        eprintln!(
            "[client-source] the binary was built beside uncommitted edits ({build_identity}); they \
             are not a revision, so the client runs from {commit}'s committed sources. To run an \
             edited client, commit the edit and rebuild, or run its entry with `gunbc run`"
        );
    }
    Ok((repo, slice))
}

/// A stored entry that cannot be read, verified or decoded: the run refuses and nothing is rewritten.
fn stored_entry_refusal(entry: &Path, cause: &str) -> LoadEntryRefusal {
    LoadEntryRefusal::Store(format!(
        "refusing the stored entry {}: {cause}. Nothing was resolved and the entry was not \
         rewritten; remove that file to let the next run resolve and store again",
        entry.display()
    ))
}

/// Print a miss path's commit. A commit that cannot complete is named and the run proceeds: the run
/// resolved correctly. `origin` is appended to the committed line.
fn report_store_commit(root: &Path, commit: resolved_program_store::Commit, origin: &str) {
    match commit {
        resolved_program_store::Commit::Stored {
            key,
            bytes,
            facts,
            evicted,
        } => eprintln!(
            "[resolved-program] committed entry key={key} bytes={bytes} read_set_facts={facts} \
             evicted={evicted}{origin} path={}",
            resolved_program_store::program_path(root, &key).display()
        ),
        resolved_program_store::Commit::Occupied { key } => eprintln!(
            "[resolved-program] entry key={key} published by another writer; its entry stands"
        ),
        resolved_program_store::Commit::Refused { cause } => eprintln!(
            "[resolved-program] commit refused: {cause}; the run proceeds with its own resolve"
        ),
        resolved_program_store::Commit::Denied(mismatch) => eprintln!(
            "[resolved-program] commit refused: {mismatch}; the run proceeds with its own resolve"
        ),
    }
}

/// THE RUNNING BINARY'S OWN PROGRAM, RESOLVED FROM ITS SOURCE SLICE (gunbc.cli_dispatch_surface
/// `RunningBinarySources`). The same resolve and the same store as [`load_entry_for_functions`], with
/// the two facts the worktree supplied there supplied by the binary instead: the sources are the
/// slice `observe_binary_source_slice` read at the binary's revision, and the program's key is
/// completed by that slice before any resolve (`resolved_program_store::lookup_addressed`), so a hit
/// loads with no source tree on disk and no read set re-observed. A miss exports the slice, binds the
/// workspace root to it, resolves, commits the program under the slice's address, and removes the
/// export before evaluation: evaluation reads the program, never the files it was resolved from,
/// which the hit arm shows by having none. The caller's worktree is untouched: it stays the process's
/// working directory, which is where the operation finds the payload it sends.
fn load_entry_from_binary_slice(
    repo: &Path,
    slice: &resolved_program_store::BinarySourceSlice,
    source_roots: &[String],
    entry_file: &str,
    functions: &[String],
    execution_mode: v1_interpreter::ExecutionMode,
    resolved_program_store_root: Option<&Path>,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        v1_interpreter::InterpContext,
    ),
    LoadEntryRefusal,
> {
    let resolve_started = std::time::Instant::now();
    let session = EntrySession::per_entry(source_roots);
    let scope = resolved_program_store::binary_slice_scope(
        crate::closure_identity::carried_compiler_identity(),
        source_roots,
        &session.admission_identity(),
        entry_file,
        functions,
    );
    if let Some(root) = resolved_program_store_root {
        match resolved_program_store::lookup_addressed(root, &scope, &slice.closure) {
            resolved_program_store::Lookup::Hit {
                record,
                key,
                closure,
                ..
            } => {
                eprintln!(
                    "[resolved-program] reuse key={key} compiler={} closure={closure} scope={} \
                     origin=binary-slice path={}",
                    scope.compiler,
                    scope.scope,
                    resolved_program_store::program_path(root, &key).display()
                );
                eprintln!(
                    "[resolved-program] loaded stored program: resolve 0 modules, typing 0 functions"
                );
                let loaded = LoadedProgram {
                    graph: record.graph,
                    source_indices: record.source_indices,
                    subject: record.subject,
                    route: LoadRoute::Stored {
                        lookup: resolve_started.elapsed(),
                    },
                };
                return Ok(enter_loaded_program(loaded, source_roots, execution_mode));
            }
            resolved_program_store::Lookup::Corrupt { entry, cause } => {
                return Err(stored_entry_refusal(&entry, &cause));
            }
            resolved_program_store::Lookup::Denied(mismatch) => {
                return Err(LoadEntryRefusal::WrongAccount(mismatch));
            }
            resolved_program_store::Lookup::Miss => {
                eprintln!(
                    "[resolved-program] miss compiler={} scope={} closure={} origin=binary-slice \
                     store={}",
                    scope.compiler,
                    scope.scope,
                    slice.closure,
                    root.display()
                );
                demand_acquire::read_set_collect_begin();
            }
        }
    }
    let exported =
        resolved_program_store::export_binary_source_slice(repo, slice).map_err(|cause| {
            LoadEntryRefusal::Resolve(EntryResolveRefusal::ResolveInfrastructure {
                message: format!(
                    "the running binary's source slice could not be exported: {cause}"
                ),
            })
        })?;
    let resolved = resolve_and_commit_binary_slice(
        &exported,
        &session,
        slice,
        &scope,
        source_roots,
        entry_file,
        functions,
        resolve_started,
        resolved_program_store_root,
    );
    resolved_program_store::remove_exported_slice(&exported);
    match resolved {
        Ok(loaded) => Ok(enter_loaded_program(loaded, source_roots, execution_mode)),
        Err(refusal @ LoadEntryRefusal::Resolve(_)) => {
            report_pre_entry_phases(resolve_started.elapsed(), source_roots, None);
            Err(refusal)
        }
        Err(refusal) => Err(refusal),
    }
}

/// The miss arm of [`load_entry_from_binary_slice`] over an exported slice: bind the workspace root
/// to it, resolve through the same per-entry session [`load_program`] builds, and commit the program
/// under the slice's address. Split out so the export is removed on every path out of it.
#[allow(clippy::too_many_arguments)]
fn resolve_and_commit_binary_slice(
    exported: &Path,
    session: &EntrySession<'_>,
    slice: &resolved_program_store::BinarySourceSlice,
    scope: &resolved_program_store::ProgramScope,
    source_roots: &[String],
    entry_file: &str,
    functions: &[String],
    resolve_started: std::time::Instant,
    resolved_program_store_root: Option<&Path>,
) -> Result<LoadedProgram, LoadEntryRefusal> {
    bind_process_workspace_root_to_binary_slice(exported, source_roots).map_err(|message| {
        LoadEntryRefusal::Resolve(EntryResolveRefusal::ResolveInfrastructure { message })
    })?;
    // THE ENTRY IS READ FROM THE SLICE, NOT FROM THE WORKING DIRECTORY. `resolve_path` reads a
    // relative entry against the process's working directory, which is the caller's worktree; the
    // imports are read under the bound root. A relative entry here would resolve the worktree's
    // entry against the slice's imports, so the entry is named by its path inside the export, and
    // an entry spelled as anything but a plain relative path refuses rather than escaping it.
    let entry_in_slice = exported_entry_path(exported, entry_file).map_err(|message| {
        LoadEntryRefusal::Resolve(EntryResolveRefusal::EntryMissing { message })
    })?;
    let resolved = session.acquisition().and_then(|acquisition| {
        acquisition.replay_admission_facts();
        acquisition.resolve_path(&entry_in_slice, functions)
    });
    let recorded = if resolved_program_store_root.is_some() {
        demand_acquire::read_set_collect_take()
    } else {
        None
    };
    let resolved = resolved.map_err(LoadEntryRefusal::Resolve)?;
    let record = resolved_program_store::ResolvedProgramRecord {
        subject: subject_digest_for_closure(&resolved.sources),
        graph: resolved.graph,
        source_indices: resolved.source_indices,
    };
    let resolve = resolve_started.elapsed();
    if let Some(root) = resolved_program_store_root {
        report_store_commit(
            root,
            resolved_program_store::commit_addressed(
                root, exported, scope, slice, recorded, &record,
            ),
            " origin=binary-slice",
        );
    }
    Ok(LoadedProgram {
        graph: record.graph,
        source_indices: record.source_indices,
        subject: record.subject,
        route: LoadRoute::Resolved { resolve },
    })
}

/// The entry's path inside an exported slice. The row names its entry relative to the checkout; any
/// other spelling -- absolute, or stepping out with `..` -- would name a file outside the export, so it
/// refuses.
fn exported_entry_path(exported: &Path, entry_file: &str) -> Result<String, String> {
    let spelled = Path::new(entry_file);
    if entry_file.is_empty()
        || !spelled
            .components()
            .all(|c| matches!(c, std::path::Component::Normal(_)))
    {
        return Err(format!(
            "the bootstrap entry `{entry_file}` is not a plain path relative to the checkout, so it \
             names no file of the running binary's source slice"
        ));
    }
    exported
        .join(spelled)
        .into_os_string()
        .into_string()
        .map_err(|_| format!("the exported path of `{entry_file}` is not valid UTF-8"))
}

#[cfg(test)]
mod exported_entry_path_tests {
    use super::exported_entry_path;
    use std::path::Path;

    /// The row's entry is named inside the export; a spelling that would leave it refuses. The red:
    /// a join without the check answers the absolute path, a file outside the slice.
    #[test]
    fn an_entry_is_named_inside_the_export_or_refused() {
        let export = Path::new("/tmp/gunbc-binary-slice-1");
        assert_eq!(
            exported_entry_path(export, "dag/gunbc/compute/remote_build_client.dag"),
            Ok("/tmp/gunbc-binary-slice-1/dag/gunbc/compute/remote_build_client.dag".to_string())
        );
        for refused in [
            "",
            "/home/x/dag/gunbc/compute/remote_build_client.dag",
            "../dag/gunbc/compute/remote_build_client.dag",
            "dag/../../etc/passwd",
            "./dag/gunbc/compute/remote_build_client.dag",
        ] {
            assert!(
                exported_entry_path(export, refused).is_err(),
                "{refused:?} must refuse"
            );
        }
    }
}

pub enum NamedFunctionRefusal {
    FunctionAbsent,
    ArgumentRefused(String),
    EvaluationFailed(v1_interpreter::InterpError),
}

pub fn run_named_function(
    ctx: &v1_interpreter::InterpContext,
    function: &str,
    text_args: &[(String, String)],
) -> Result<v1_interpreter::Value, NamedFunctionRefusal> {
    if v1_interpreter::declared_parameter_names(ctx, function).is_none() {
        return Err(NamedFunctionRefusal::FunctionAbsent);
    }
    let bound = bind_run_args_for_entry(ctx, function, text_args)
        .map_err(NamedFunctionRefusal::ArgumentRefused)?;
    v1_interpreter::evaluate_entry(ctx, function, &bound)
        .map_err(NamedFunctionRefusal::EvaluationFailed)
}

fn report_pre_entry_phases(
    resolve_inclusive: std::time::Duration,
    source_roots: &[String],
    closure_files: Option<usize>,
) {
    use pre_entry_phase::{record, take_lines, PhaseScale};
    let st = resolve_stage_totals();
    let ns = |n: u128| std::time::Duration::from_nanos(n as u64);
    for (name, nanos) in [
        ("closure_load", st.load),
        ("closure_parse", st.parse),
        ("closure_resolve", st.resolve),
        ("closure_normalize", st.normalize),
        ("closure_typecheck", st.typecheck_compute),
        ("closure_parent_envs", st.parent_envs),
        ("closure_reconcile_assembly", st.reconcile_assembly),
        ("closure_ownership", st.ownership),
    ] {
        record(name, PhaseScale::Closure, ns(nanos));
    }
    for (name, nanos) in [
        (
            "reconcile_root_bare_underlay",
            st.assembly_root_symbol_index,
        ),
        ("reconcile_root_variant_base", st.assembly_root_variant_base),
    ] {
        record(name, pre_entry_phase::index_scale(), ns(nanos));
    }
    record(
        "resolve_entry_graph_inclusive",
        PhaseScale::Closure,
        resolve_inclusive,
    );
    for line in take_lines() {
        eprintln!("{line}");
    }
    report_pre_entry_populations_and_cpu(source_roots, closure_files);
}

fn report_reuse_pre_entry_phases(
    lookup_inclusive: std::time::Duration,
    load_inclusive: std::time::Duration,
    source_roots: &[String],
    closure_files: Option<usize>,
) {
    use pre_entry_phase::{record, take_lines, PhaseScale};
    record(
        "stored_program_lookup",
        PhaseScale::Closure,
        lookup_inclusive,
    );
    record("stored_program_load", PhaseScale::Closure, load_inclusive);
    for line in take_lines() {
        eprintln!("{line}");
    }
    report_pre_entry_populations_and_cpu(source_roots, closure_files);
}

fn report_pre_entry_populations_and_cpu(source_roots: &[String], closure_files: Option<usize>) {
    let pool_modules = pre_entry_phase::pool_module_count(source_roots)
        .map_or("refused".to_string(), |n| n.to_string());
    let demand =
        pre_entry_phase::demand_acquired_modules().map_or("refused".to_string(), |n| n.to_string());
    let closure = closure_files.map_or("refused".to_string(), |n| n.to_string());
    eprintln!(
        "[pre-entry] population pool_modules={pool_modules} closure_files={closure} demand_acquired_modules={demand}"
    );
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    if unsafe { libc::getrusage(libc::RUSAGE_SELF, usage.as_mut_ptr()) } == 0 {
        let usage = unsafe { usage.assume_init() };
        let ms = |t: libc::timeval| t.tv_sec * 1000 + t.tv_usec / 1000;
        eprintln!(
            "[pre-entry] process_cpu user_ms={} sys_ms={} max_rss_kib={}",
            ms(usage.ru_utime),
            ms(usage.ru_stime),
            peak_rss_vhwm_bytes().map_or("refused".to_string(), |b| (b / 1024).to_string())
        );
    }
}

pub(crate) fn bootstrap_declaration_entry(module: &str) -> String {
    source_layout_lookup::module_storage_relative(module).unwrap_or_else(|cause| {
        eprintln!("REFUSED: no repository source path for bootstrap module `{module}`: {cause}");
        std::process::exit(2);
    })
}

pub fn compiler_identity_for_subject(
    subject_root: &std::path::Path,
    toolchain: &str,
) -> Result<String, String> {
    native_product_cache::derive_producer_identity_for_subject(subject_root, toolchain)
}

pub fn run_bootstrap_dag_operation(
    source_roots: &[String],
    entry_path: &str,
    declaration_module: &str,
    declaration_name: &str,
    public_operands: Vec<(String, String)>,
    receipt_parameter: &str,
    receipt_root: &str,
) -> ! {
    run_bootstrap_dag_operation_from(
        BootstrapSourceOrigin::CallerWorktree,
        source_roots,
        entry_path,
        declaration_module,
        declaration_name,
        public_operands,
        receipt_parameter,
        receipt_root,
    )
}

/// The same launcher for a row whose `source_origin` is `RunningBinarySources`: the operation's
/// program is resolved from the running binary's source slice and keyed by it
/// ([`load_entry_from_binary_slice`]), while the caller's worktree stays the working directory the
/// operation acts on. A separate entry point rather than a new parameter, so a dispatch emitted before
/// the origin existed still names a launcher that builds.
pub fn run_bootstrap_dag_operation_from_running_binary(
    source_roots: &[String],
    entry_path: &str,
    declaration_module: &str,
    declaration_name: &str,
    public_operands: Vec<(String, String)>,
    receipt_parameter: &str,
    receipt_root: &str,
) -> ! {
    run_bootstrap_dag_operation_from(
        BootstrapSourceOrigin::RunningBinary,
        source_roots,
        entry_path,
        declaration_module,
        declaration_name,
        public_operands,
        receipt_parameter,
        receipt_root,
    )
}

/// Where a bootstrap operation's program is resolved from: the realization of
/// gunbc.cli_dispatch_surface `CliBootstrapSourceOrigin`, selected by the emitted dispatch.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum BootstrapSourceOrigin {
    CallerWorktree,
    RunningBinary,
}

#[allow(clippy::too_many_arguments)]
fn run_bootstrap_dag_operation_from(
    origin: BootstrapSourceOrigin,
    source_roots: &[String],
    entry_path: &str,
    declaration_module: &str,
    declaration_name: &str,
    mut public_operands: Vec<(String, String)>,
    receipt_parameter: &str,
    receipt_root: &str,
) -> ! {
    let Some(seed_identity) = SEED_BUILD_IDENTITY.get().copied() else {
        eprintln!(
            "REFUSED: no seed build identity was bound before dispatch, so a bootstrap receipt could not name the seed that ran it"
        );
        std::process::exit(2);
    };
    if source_roots.is_empty() || entry_path.is_empty() || declaration_module.is_empty() {
        eprintln!("REFUSED: known bootstrap operation has an incomplete modeled binding");
        std::process::exit(2);
    }
    let receipt_path = match bootstrap_invocation_receipt_path(receipt_root) {
        Ok(path) => path,
        Err(error) => {
            eprintln!("REFUSED: {error}");
            std::process::exit(1);
        }
    };
    let receipt_path = receipt_path.to_string_lossy().into_owned();
    public_operands.push((receipt_parameter.to_string(), receipt_path.clone()));
    let qualified_declaration = format!("{declaration_module}.{declaration_name}");
    let store = match resolved_program_store_beside_running_binary() {
        Ok(store) => store,
        Err(cause) => {
            eprintln!("REFUSED: bootstrap operation at `{entry_path}`: {cause}");
            std::process::exit(cause.exit_status());
        }
    };
    let loaded = match origin {
        BootstrapSourceOrigin::CallerWorktree => load_entry_for_functions(
            source_roots,
            entry_path,
            std::slice::from_ref(&qualified_declaration),
            v1_interpreter::ExecutionMode::Wet,
            store.as_deref(),
        ),
        BootstrapSourceOrigin::RunningBinary => {
            let (repo, slice) = match running_binary_source_slice(seed_identity, source_roots) {
                Ok(found) => found,
                Err(cause) => {
                    eprintln!(
                        "REFUSED: bootstrap operation `{qualified_declaration}` runs from the running \
                         binary's sources and could not read them: {cause}. Nothing was resolved or \
                         sent"
                    );
                    std::process::exit(2);
                }
            };
            load_entry_from_binary_slice(
                &repo,
                &slice,
                source_roots,
                entry_path,
                std::slice::from_ref(&qualified_declaration),
                v1_interpreter::ExecutionMode::Wet,
                store.as_deref(),
            )
        }
    };
    let ctx = match loaded {
        Ok((_graph, ctx)) => ctx,
        Err(cause) => {
            let what = match cause {
                LoadEntryRefusal::Resolve(_) => "resolve failed",
                LoadEntryRefusal::Store(_) | LoadEntryRefusal::WrongAccount(_) => "refused",
            };
            eprintln!("REFUSED: bootstrap operation {what} at `{entry_path}`: {cause}");
            std::process::exit(cause.exit_status());
        }
    };
    let terminal = match run_named_function(&ctx, &qualified_declaration, &public_operands) {
        Ok(value) => classify_exit(&value, &ctx),
        Err(NamedFunctionRefusal::FunctionAbsent) => {
            eprintln!(
                "REFUSED: bound bootstrap declaration `{qualified_declaration}` \
                 is absent from `{entry_path}`"
            );
            std::process::exit(1);
        }
        Err(NamedFunctionRefusal::ArgumentRefused(cause)) => {
            eprintln!(
                "REFUSED: bootstrap operation `{qualified_declaration}` refused its modeled \
                 bindings: {cause}"
            );
            std::process::exit(2);
        }
        Err(NamedFunctionRefusal::EvaluationFailed(error)) => {
            eprintln!(
                "REFUSED: bootstrap operation `{qualified_declaration}` evaluation failed: {error:?}"
            );
            std::process::exit(1);
        }
    };
    let receipt = match std::fs::read_to_string(&receipt_path) {
        Ok(receipt) => receipt,
        Err(error) => {
            eprintln!("REFUSED: bootstrap operation receipt `{receipt_path}` unreadable: {error}");
            std::process::exit(1);
        }
    };
    print!("{receipt}");
    if !receipt.ends_with('\n') {
        println!();
    }
    match terminal {
        ExitClass::Success => {
            eprintln!(
                "BOOTSTRAP-RECEIPT seed={seed_identity} entry={entry_path} \
                 declaration={declaration_module}.{declaration_name} \
                 class=BootstrapSuccessorOperation terminal=ExitSuccess"
            );
            std::process::exit(0);
        }
        ExitClass::Failure { code, reason } => {
            let status = if code == 0 { 1 } else { code };
            eprintln!(
                "BOOTSTRAP-RECEIPT seed={seed_identity} entry={entry_path} \
                 declaration={declaration_module}.{declaration_name} \
                 class=BootstrapSuccessorOperation terminal=ExitFailure({status}){}",
                reason
                    .map(|text| format!(" reason={text}"))
                    .unwrap_or_default()
            );
            std::process::exit(status);
        }
        ExitClass::NotProcessExit { type_name } => {
            eprintln!(
                "REFUSED: bootstrap declaration `{declaration_module}.{declaration_name}` \
                 returned `{type_name}`, not ProcessExit"
            );
            std::process::exit(2);
        }
    }
}

#[cfg(test)]
mod bootstrap_operation_launcher_tests {
    use super::bootstrap_invocation_receipt_path;

    #[test]
    fn concurrent_threads_receive_distinct_paths_and_each_path_carries_process_identity() {
        let root =
            std::env::temp_dir().join(format!("gunbc-bootstrap-path-test-{}", std::process::id()));
        let root_text = root.to_string_lossy().into_owned();
        let left = std::thread::spawn({
            let root_text = root_text.clone();
            move || bootstrap_invocation_receipt_path(&root_text).unwrap()
        });
        let right = std::thread::spawn({
            let root_text = root_text.clone();
            move || bootstrap_invocation_receipt_path(&root_text).unwrap()
        });
        let left = left.join().unwrap();
        let right = right.join().unwrap();
        let process_component = format!("receipt-{}-", std::process::id());
        assert!(left
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(&process_component)));
        assert!(right
            .file_name()
            .is_some_and(|name| name.to_string_lossy().starts_with(&process_component)));
        assert_ne!(left, right);
        assert_ne!(
            left.with_extension("artifact"),
            right.with_extension("artifact")
        );
        let _ = std::fs::remove_dir_all(root);
    }
}

pub fn classify_exit(
    val: &v1_interpreter::Value,
    ctx: &v1_interpreter::InterpContext,
) -> ExitClass {
    match val {
        v1_interpreter::Value::Variant {
            type_name,
            variant_name,
            fields,
        } => {
            if !ctx.sym_eq(*type_name, "ProcessExit") {
                return ExitClass::NotProcessExit {
                    type_name: ctx.resolve(*type_name),
                };
            }
            if ctx.sym_eq(*variant_name, "ExitSuccess") {
                ExitClass::Success
            } else if ctx.sym_eq(*variant_name, "ExitFailure") {
                let code = match ctx.field(fields, "code") {
                    Some(v1_interpreter::Value::Int(n)) => *n as i32,
                    _ => 1,
                };
                let reason = match ctx.field(fields, "reason") {
                    Some(Value::Str(s)) if !s.is_empty() => Some(s.to_string()),
                    _ => None,
                };
                ExitClass::Failure { code, reason }
            } else {
                ExitClass::NotProcessExit {
                    type_name: format!("ProcessExit::{}", ctx.resolve(*variant_name)),
                }
            }
        }
        other => ExitClass::NotProcessExit {
            type_name: ctx.format_value(other),
        },
    }
}

pub enum CliWireClass {
    Printable { bytes: String, exit: ExitClass },
    Unprintable { cause: String },
    NotCliWire { type_name: String },
    MalformedCliWire { detail: String },
}

pub fn classify_cli_wire(
    val: &v1_interpreter::Value,
    ctx: &v1_interpreter::InterpContext,
) -> CliWireClass {
    match val {
        v1_interpreter::Value::Variant {
            type_name,
            variant_name,
            fields,
        } => {
            if !ctx.sym_eq(*type_name, "CliWireResponse") {
                return CliWireClass::NotCliWire {
                    type_name: ctx.resolve(*type_name),
                };
            }
            if ctx.sym_eq(*variant_name, "CliWirePrintable") {
                let bytes = match ctx.field(fields, "bytes") {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => {
                        return CliWireClass::MalformedCliWire {
                            detail: "CliWirePrintable{bytes: <absent or not a String>}".to_string(),
                        }
                    }
                };
                let exit = match ctx.field(fields, "exit") {
                    Some(v) => match classify_exit(v, ctx) {
                        ExitClass::NotProcessExit { type_name } => {
                            return CliWireClass::MalformedCliWire {
                                detail: format!(
                                    "CliWirePrintable{{exit: `{type_name}` is not a ProcessExit}}"
                                ),
                            }
                        }
                        valid => valid,
                    },
                    None => {
                        return CliWireClass::MalformedCliWire {
                            detail: "CliWirePrintable{exit: <absent>}".to_string(),
                        }
                    }
                };
                CliWireClass::Printable { bytes, exit }
            } else if ctx.sym_eq(*variant_name, "CliWireUnprintable") {
                match ctx.field(fields, "cause") {
                    Some(Value::Str(s)) if !s.is_empty() => CliWireClass::Unprintable {
                        cause: s.to_string(),
                    },
                    _ => CliWireClass::MalformedCliWire {
                        detail: "CliWireUnprintable{cause: <empty or absent>}".to_string(),
                    },
                }
            } else {
                CliWireClass::MalformedCliWire {
                    detail: format!("unknown variant {}", ctx.resolve(*variant_name)),
                }
            }
        }
        other => CliWireClass::NotCliWire {
            type_name: ctx.format_value(other),
        },
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliWireOutcome {
    pub status: i32,
    pub message: Option<String>,
    pub stdout: Option<String>,
}

pub fn cli_wire_outcome(class: CliWireClass, function: &str) -> Option<CliWireOutcome> {
    match class {
        CliWireClass::Printable { bytes, exit } => {
            let (status, message) = exit_status_for_class(exit, function);
            Some(CliWireOutcome {
                status,
                message,
                stdout: if bytes.is_empty() { None } else { Some(bytes) },
            })
        }
        CliWireClass::Unprintable { cause } => Some(CliWireOutcome {
            status: 1,
            message: Some(format!(
                "error: `{function}` produced CliWireUnprintable — the renderer refused to \
                 produce bytes.\n  cause: {cause}\n  status: refused — exiting 1 rather than \
                 printing nothing and reporting success."
            )),
            stdout: None,
        }),
        CliWireClass::MalformedCliWire { detail } => Some(CliWireOutcome {
            status: 2,
            message: Some(format!(
                "error: function `{function}` returned a `CliWireResponse` that does not match \
                 its declared shape: {detail}.\n  cause: the value names the wire type, so it is \
                 not judged as some other return; it claims a type it does not inhabit. \
                 status: refused — printing nothing rather than guessing the missing half."
            )),
            stdout: None,
        }),
        CliWireClass::NotCliWire { .. } => None,
    }
}

pub fn exit_status_for_class(class: ExitClass, function: &str) -> (i32, Option<String>) {
    match class {
        ExitClass::Success => (0, None),
        ExitClass::Failure { code: 0, reason } => (
            1,
            Some(format!(
                "error: `{function}` returned ExitFailure with code 0, which claims failure \
                 and reports success.\n  status: refused — exiting 1 rather than honoring a \
                 status that contradicts its own variant.{}",
                reason
                    .map(|r| format!("\n  reason: {r}"))
                    .unwrap_or_default()
            )),
        ),
        ExitClass::Failure { code, reason } => (code, reason),
        ExitClass::NotProcessExit { type_name } => (
            2,
            Some(format!(
                "error: function `{function}` returned `{type_name}`, not `ProcessExit`.\n  \
                 cause: the host maps a run's verdict to an exit code, and only ProcessExit \
                 carries one. Wrap the result in ExitSuccess / ExitFailure.\n  \
                 status: refused — printing the value and exiting 0 would report success for \
                 a run whose outcome is unknown."
            )),
        ),
    }
}

#[cfg(test)]
mod cli_wire_classify_tests {
    use std::rc::Rc;

    use im::{vector as im_vec, HashMap};

    use crate::v1_compiler_infer_items::ResolvedGraph;
    use crate::v1_interpreter::{str_value, ExecutionMode, InterpContext, Value};

    use super::{classify_cli_wire, CliWireClass};

    fn ctx() -> InterpContext {
        let graph = ResolvedGraph {
            modules: Rc::new(im_vec![]),
            item_registry: Rc::new(HashMap::new()),
            item_leaf_owner_modules: Rc::new(HashMap::new()),
            diagnostics: Rc::new(im_vec![]),
        };
        InterpContext::new(&graph, Rc::new(HashMap::new()), ExecutionMode::Hermetic)
    }

    fn variant(ctx: &InterpContext, ty: &str, va: &str, fields: Vec<(&str, Value)>) -> Value {
        let mut fs: Vec<_> = fields.into_iter().map(|(k, v)| (ctx.sym(k), v)).collect();
        fs.sort_by_key(|(k, _)| *k);
        Value::Variant {
            type_name: ctx.sym(ty),
            variant_name: ctx.sym(va),
            fields: Rc::new(fs),
        }
    }

    fn exit_success(ctx: &InterpContext) -> Value {
        variant(ctx, "ProcessExit", "ExitSuccess", vec![])
    }

    fn is_malformed(c: &CliWireClass) -> bool {
        matches!(c, CliWireClass::MalformedCliWire { .. })
    }

    fn is_not_wire(c: &CliWireClass) -> bool {
        matches!(c, CliWireClass::NotCliWire { .. })
    }

    #[test]
    fn a_well_formed_printable_response_classifies_as_printable() {
        let c = ctx();
        let v = variant(
            &c,
            "CliWireResponse",
            "CliWirePrintable",
            vec![
                ("bytes", str_value("commit 1\n")),
                ("exit", exit_success(&c)),
            ],
        );
        match classify_cli_wire(&v, &c) {
            CliWireClass::Printable { bytes, .. } => assert_eq!(bytes, "commit 1\n"),
            _ => panic!("expected Printable"),
        }
    }

    #[test]
    fn a_process_exit_is_not_a_wire_response_and_falls_through() {
        let c = ctx();
        assert!(is_not_wire(&classify_cli_wire(&exit_success(&c), &c)));
        assert!(is_not_wire(&classify_cli_wire(
            &str_value("just a string"),
            &c
        )));
    }

    #[test]
    fn a_printable_response_missing_its_bytes_is_malformed_not_foreign() {
        let c = ctx();
        let v = variant(
            &c,
            "CliWireResponse",
            "CliWirePrintable",
            vec![("exit", exit_success(&c))],
        );
        assert!(is_malformed(&classify_cli_wire(&v, &c)));
    }

    #[test]
    fn a_printable_response_whose_bytes_are_not_a_string_is_malformed() {
        let c = ctx();
        let v = variant(
            &c,
            "CliWireResponse",
            "CliWirePrintable",
            vec![("bytes", Value::Int(7)), ("exit", exit_success(&c))],
        );
        assert!(is_malformed(&classify_cli_wire(&v, &c)));
    }

    #[test]
    fn a_printable_response_missing_its_exit_is_malformed() {
        let c = ctx();
        let v = variant(
            &c,
            "CliWireResponse",
            "CliWirePrintable",
            vec![("bytes", str_value("x"))],
        );
        assert!(is_malformed(&classify_cli_wire(&v, &c)));
    }

    #[test]
    fn a_printable_response_whose_exit_is_not_a_process_exit_is_malformed_and_prints_nothing() {
        let c = ctx();
        let v = variant(
            &c,
            "CliWireResponse",
            "CliWirePrintable",
            vec![
                ("bytes", str_value("half an answer\n")),
                ("exit", str_value("not an exit at all")),
            ],
        );
        let class = classify_cli_wire(&v, &c);
        assert!(
            is_malformed(&class),
            "a present but invalid exit must be malformed, not printable"
        );
        let out = super::cli_wire_outcome(class, "scm_log_cli_response")
            .expect("a malformed wire response produces an outcome");
        assert_eq!(out.status, 2);
        assert!(
            out.stdout.is_none(),
            "bytes carried by a value that does not inhabit the wire shape must never be printed"
        );
    }

    #[test]
    fn an_unprintable_response_with_an_empty_or_absent_cause_is_malformed() {
        let c = ctx();
        let empty = variant(
            &c,
            "CliWireResponse",
            "CliWireUnprintable",
            vec![("cause", str_value(""))],
        );
        let absent = variant(&c, "CliWireResponse", "CliWireUnprintable", vec![]);
        assert!(is_malformed(&classify_cli_wire(&empty, &c)));
        assert!(is_malformed(&classify_cli_wire(&absent, &c)));
    }

    #[test]
    fn an_unknown_wire_variant_is_malformed() {
        let c = ctx();
        let v = variant(&c, "CliWireResponse", "CliWireSomethingElse", vec![]);
        assert!(is_malformed(&classify_cli_wire(&v, &c)));
    }

    #[test]
    fn a_malformed_wire_response_refuses_rather_than_falling_through() {
        let c = ctx();
        let v = variant(&c, "CliWireResponse", "CliWireSomethingElse", vec![]);
        let out = super::cli_wire_outcome(classify_cli_wire(&v, &c), "scm_log_cli_response")
            .expect("a malformed wire response must produce an outcome, not fall through");
        assert_eq!(out.status, 2);
        assert!(
            out.stdout.is_none(),
            "nothing may be printed for a shape refusal"
        );
        assert!(
            out.message
                .expect("a refusal names itself")
                .contains("does not match"),
            "the message must name the shape defect, not a ProcessExit mismatch"
        );
    }
}

#[cfg(test)]
mod cli_wire_outcome_tests {
    use super::{cli_wire_outcome, CliWireClass, ExitClass};

    #[test]
    fn a_printable_response_writes_its_bytes_and_honors_its_own_exit() {
        let out = cli_wire_outcome(
            CliWireClass::Printable {
                bytes: "commit 1\n".to_string(),
                exit: ExitClass::Success,
            },
            "scm_log_cli_response",
        )
        .expect("a printable response is a wire outcome");
        assert_eq!(out.stdout.as_deref(), Some("commit 1\n"));
        assert_eq!(out.status, 0);
        assert_eq!(out.message, None);
    }

    #[test]
    fn a_printable_response_can_carry_a_failing_exit() {
        let out = cli_wire_outcome(
            CliWireClass::Printable {
                bytes: "repository unavailable\n".to_string(),
                exit: ExitClass::Failure {
                    code: 1,
                    reason: Some("repository unavailable".to_string()),
                },
            },
            "scm_log_cli_response",
        )
        .expect("still a wire outcome");
        assert_eq!(out.stdout.as_deref(), Some("repository unavailable\n"));
        assert_eq!(out.status, 1, "the bytes printed, and the run still failed");
    }

    #[test]
    fn an_unprintable_response_refuses_rather_than_printing_nothing() {
        let out = cli_wire_outcome(
            CliWireClass::Unprintable {
                cause: "cursor addressing unavailable".to_string(),
            },
            "scm_status_cli_response",
        )
        .expect("a refusal is a wire outcome");
        assert_eq!(out.status, 1);
        assert_eq!(out.stdout, None);
        let msg = out.message.expect("a refusal explains itself");
        assert!(
            msg.contains("cursor addressing unavailable"),
            "the modeled cause reaches the operator: {msg}"
        );
    }

    #[test]
    fn a_non_wire_value_yields_no_outcome_so_the_process_exit_path_is_untouched() {
        assert_eq!(
            cli_wire_outcome(
                CliWireClass::NotCliWire {
                    type_name: "ProcessExit".to_string(),
                },
                "check",
            ),
            None
        );
    }

    #[test]
    fn an_exit_failure_with_code_zero_is_refused_on_the_wire_path_too() {
        let out = cli_wire_outcome(
            CliWireClass::Printable {
                bytes: "x".to_string(),
                exit: ExitClass::Failure {
                    code: 0,
                    reason: None,
                },
            },
            "f",
        )
        .expect("a wire outcome");
        assert_eq!(out.status, 1, "code 0 on a Failure must not become success");
    }
}

pub enum ClosureBareDisposition {
    UniqueOnChain {
        module_path: String,
        binding: Rc<crate::v1_compiler_infer_env::TypeBinding>,
    },
    AmbiguousOnChain { modules: Vec<String> },
    NoOnChainCandidate,
}

pub fn closure_bare_disposition(
    referencing_module: &str,
    candidates: Rc<im::Vector<Rc<crate::v1_compiler_infer_env::GlobalBareCandidate>>>,
) -> ClosureBareDisposition {
    let on_chain = crate::v1_compiler_infer_env::global_bare_chain_candidates(
        referencing_module.to_string(),
        candidates,
    );
    if on_chain.is_empty() {
        return ClosureBareDisposition::NoOnChainCandidate;
    }
    if on_chain.len() == 1 {
        let cand = on_chain[0].clone();
        return ClosureBareDisposition::UniqueOnChain {
            module_path: cand.module_path.clone(),
            binding: cand.binding.clone(),
        };
    }
    let mut modules: Vec<String> = on_chain.iter().map(|c| c.module_path.clone()).collect();
    modules.sort();
    ClosureBareDisposition::AmbiguousOnChain { modules }
}

#[cfg(test)]
mod closure_bare_disposition_tests {
    use super::{closure_bare_disposition, ClosureBareDisposition};
    use crate::v1_compiler_infer_env::{GlobalBareCandidate, TypeBinding};
    use std::rc::Rc;

    fn candidate(module_path: &str) -> Rc<GlobalBareCandidate> {
        candidate_bound_as(module_path, "Target")
    }

    fn candidate_bound_as(module_path: &str, decl_name: &str) -> Rc<GlobalBareCandidate> {
        let span = crate::v1_std_core::no_span();
        let node = Rc::new(crate::v1_std_core::Node {
            occurrence_identity: Rc::new(
                crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic,
            ),
            name: decl_name.to_string(),
            ident: None,
            span: span.clone(),
            ident_span: Some(span),
            children: crate::v1_std_core::empty_node_list(),
            connective: crate::v1_std_core::Connective::NoConnective,
            params: crate::v1_std_core::empty_node_list(),
            inferred: None,
            return_cardinality: crate::v1_std_core::Cardinality::Required,
            uses: crate::v1_std_core::empty_node_list(),
            body: None,
            transport: None,
            properties: crate::v1_std_core::empty_node_list(),
            type_annotation: None,
            is_self_recursive: false,
            has_non_tail_self_call: false,
            match_pattern: None,
            module_item_kind: crate::v1_std_core::ParsedModuleItemKind::NotAModuleItem,
            declaration_marker: crate::v1_std_core::DeclarationMarker::Unmarked,
            declaration: None,
            expr_data: Rc::new(crate::v1_std_core::ExprData::NoExprData),
        });
        Rc::new(GlobalBareCandidate {
            module_path: module_path.to_string(),
            binding: Rc::new(TypeBinding {
                name: decl_name.to_string(),
                resolved: node,
                provenance: Rc::new(crate::std_induction::SubValueRelation::PreservedValue),
                alias_rhs: None,
            }),
        })
    }

    #[test]
    fn one_on_chain_and_one_off_chain_resolves_to_the_on_chain_declaration() {
        let d = closure_bare_disposition(
            "a.b.c",
            Rc::new(im::Vector::from(vec![candidate("a.b"), candidate("x.y")])),
        );
        match d {
            ClosureBareDisposition::UniqueOnChain { module_path, .. } => {
                assert_eq!(
                    module_path, "a.b",
                    "containment decides, not proximity or count"
                );
            }
            ClosureBareDisposition::AmbiguousOnChain { modules } => panic!(
                "refused a reference the type env resolves; a flat rule was restored: {modules:?}"
            ),
            ClosureBareDisposition::NoOnChainCandidate => {
                panic!("a.b IS on a.b.c's chain")
            }
        }
    }

    #[test]
    fn two_on_chain_candidates_refuse_and_name_the_whole_on_chain_population() {
        let d = closure_bare_disposition(
            "a.b.c",
            Rc::new(im::Vector::from(vec![candidate("a"), candidate("a.b")])),
        );
        match d {
            ClosureBareDisposition::AmbiguousOnChain { modules } => {
                assert_eq!(
                    modules,
                    vec!["a".to_string(), "a.b".to_string()],
                    "both on-chain candidates, deterministically ordered"
                );
            }
            ClosureBareDisposition::UniqueOnChain { module_path, .. } => panic!(
                "ranked instead of refusing — picked {module_path}; the deleted proximity                  heuristic is back"
            ),
            ClosureBareDisposition::NoOnChainCandidate => panic!("both are on-chain"),
        }
    }

    #[test]
    fn zero_on_chain_pulls_nothing_rather_than_refusing_or_choosing() {
        let d = closure_bare_disposition(
            "gunbc.instruments.ci_run_step_roster",
            Rc::new(im::Vector::from(vec![
                candidate("std.nat"),
                candidate("v2.std.nat"),
            ])),
        );
        match d {
            ClosureBareDisposition::NoOnChainCandidate => {}
            ClosureBareDisposition::AmbiguousOnChain { modules } => panic!(
                "refused with off-chain candidates {modules:?} — that is a rule the type env                  does not apply"
            ),
            ClosureBareDisposition::UniqueOnChain { module_path, .. } => {
                panic!("fabricated a provider off-chain: {module_path}")
            }
        }
    }

    #[test]
    fn a_segment_boundary_is_respected_so_a_bc_is_not_on_a_b_c_s_chain() {
        let d =
            closure_bare_disposition("a.b.c", Rc::new(im::Vector::from(vec![candidate("a.bc")])));
        assert!(
            matches!(d, ClosureBareDisposition::NoOnChainCandidate),
            "a.bc shares a string prefix with a.b.c but is not an ancestor of it"
        );
    }

    #[test]
    fn the_referencing_module_is_on_its_own_chain() {
        let d =
            closure_bare_disposition("a.b.c", Rc::new(im::Vector::from(vec![candidate("a.b.c")])));
        match d {
            ClosureBareDisposition::UniqueOnChain { module_path, .. } => {
                assert_eq!(module_path, "a.b.c")
            }
            _ => panic!("a module declaring a name is on its own chain"),
        }
    }

    #[test]
    fn two_distinct_bindings_at_one_module_path_are_ambiguous_not_a_free_choice() {
        let d = closure_bare_disposition(
            "a.b.c",
            Rc::new(im::Vector::from(vec![
                candidate_bound_as("a.b", "Target"),
                candidate_bound_as("a.b", "TargetAgain"),
            ])),
        );
        match d {
            ClosureBareDisposition::AmbiguousOnChain { modules } => {
                assert_eq!(
                    modules,
                    vec!["a.b".to_string(), "a.b".to_string()],
                    "both binders are reported; collapsing them to one label would describe two \
                     bindings at one path as something else"
                );
            }
            ClosureBareDisposition::UniqueOnChain { module_path, .. } => panic!(
                "chose a binding where inference refuses — module-label dedup is back: {module_path}"
            ),
            ClosureBareDisposition::NoOnChainCandidate => panic!("a.b is on-chain"),
        }
    }
}

#[derive(Clone)]
pub struct DiscoveryRow {
    pub label: String,
    pub entry: String,
    pub function: String,
    pub reads_live_tree: bool,
}

fn proc_status_kb_field(prefix: &str) -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with(prefix))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb.saturating_mul(1024))
}

pub fn current_rss_bytes() -> Option<u64> {
    proc_status_kb_field("VmRSS")
}

fn trim_retained_heap() -> Option<u64> {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        let before = current_rss_bytes()? / 1024;
        unsafe {
            libc::malloc_trim(0);
        }
        let after = current_rss_bytes()? / 1024;
        Some(before.saturating_sub(after))
    }
    #[cfg(not(all(target_os = "linux", target_env = "gnu")))]
    {
        None
    }
}

pub fn peak_rss_vhwm_bytes() -> Option<u64> {
    #[cfg(target_os = "linux")]
    {
        proc_status_kb_field("VmHWM").filter(|b| *b > 0)
    }
    #[cfg(target_os = "macos")]
    {
        peak_rss_getrusage_bytes()
    }
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        None
    }
}

#[cfg(target_os = "macos")]
fn peak_rss_getrusage_bytes() -> Option<u64> {
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
    if rc != 0 || ru.ru_maxrss <= 0 {
        return None;
    }
    Some(ru.ru_maxrss as u64)
}

// The legacy text reader survives only in tests for roster syntax and admission grain.
#[cfg(test)]
pub(crate) const CLI_RUN_WITNESS_ADMISSION_SOURCE_SCAN_SCAFFOLD_MARKER: &str =
    "cli_run_witness_admission_source_scan";

// SCAFFOLD (gunbc.design_argument::self_hosting HAND-RUST — `cli_run_witness_deferral_freeze`): the seed realization of the
// frozen path-deferral wall. Registered disposition, dissolution sequence and measured LOC delta:
// `gunbc.cli_run_witness_deferral_freeze_scaffold` (authority `gunbc.witness.witness_deferral_freeze`).
// The .dag side being the authority does NOT exempt this realization — cli_run.rs is the largest
// hand-maintained Rust wall in the program and is growing against its own hollowing plan, so this
// block is accounted for rather than admitted quietly. DELETE WHEN: the frozen-deferral projection
// is emitted or natively realized (then the source-scan helpers go), the classification path
// follows it (then the rest goes), or the frozen population reaches zero (then all of it goes with
// the freeze itself). Not a compiler_frontier `.dag` row: seed-Rust, counted here.

/// The enrollment surfaces that execute a witness. Hand-listed here only because the seed reads
/// `commit_workflow.dag` by text scan; the authority is
/// `gunbc.commit_workflow enrollment_is_scheduled`, and the unit test
/// `executing_surfaces_mirror_enrollment_is_scheduled` pins this list to that predicate's body.
/// `FalsifierCadenceJob` is deliberately absent: its executor (falsifier.yml) was deleted at
/// 611fd02770 (#8283), so a row enrolled only there executes nowhere.
#[cfg(test)]
const EXECUTING_COMMIT_SURFACES: [&str; 1] = ["GithubActionsCiJob"];

#[cfg(test)]
fn commit_roster_witness_claim_keys_from_source(content: &str) -> Vec<String> {
    const HEAD: &str = "check: CommitWitnessClaim {";
    let mut keys: Vec<String> = Vec::new();
    let mut cursor = 0usize;
    while let Some(offset) = content[cursor..].find(HEAD) {
        let at = cursor + offset;
        cursor = at + HEAD.len();
        let rest = &content[cursor..];
        let Some(entry) = quoted_after_field(rest, "entry:") else {
            panic!(
                "witness admission: CommitWitnessClaim row at byte {at} of \
                 {COMMIT_WORKFLOW_AUTHORITY_REL} has no parseable `entry:` literal"
            );
        };
        let Some(list) = bracket_list_after_field(rest, "check_fns:") else {
            panic!(
                "witness admission: CommitWitnessClaim row `{entry}` in \
                 {COMMIT_WORKFLOW_AUTHORITY_REL} has no parseable `check_fns:` list"
            );
        };
        let Some(surfaces) = bracket_list_after_field(rest, "surfaces:") else {
            panic!(
                "witness admission: CommitWitnessClaim row `{entry}` in \
                 {COMMIT_WORKFLOW_AUTHORITY_REL} has no parseable enrollment `surfaces:` list"
            );
        };
        if !EXECUTING_COMMIT_SURFACES
            .iter()
            .any(|s| surfaces.contains(s))
        {
            continue;
        }
        for function in quoted_literals(&list) {
            let key = witness_admission_manifest_key(&entry, &function);
            if !keys.iter().any(|k| k == &key) {
                keys.push(key);
            }
        }
    }
    keys
}

fn executing_roster_freeze_intersection(
    frozen_qualified: &[(String, String)],
    executing_roster: &HashSet<String>,
) -> Vec<(String, String)> {
    let mut colliding: Vec<(String, String)> = frozen_qualified
        .iter()
        .filter(|(_, qualified)| executing_roster.contains(qualified))
        .cloned()
        .collect();
    colliding.sort();
    colliding.dedup();
    colliding
}

fn expected_red_freeze_intersection(
    frozen_qualified: &[(String, String)],
    expected_red_roster: &HashSet<String>,
) -> Vec<(String, String)> {
    executing_roster_freeze_intersection(frozen_qualified, expected_red_roster)
}

fn route_gap_freeze_intersection(
    frozen_qualified: &[(String, String)],
    route_gap_roster: &HashSet<String>,
) -> Vec<(String, String)> {
    executing_roster_freeze_intersection(frozen_qualified, route_gap_roster)
}

fn current_git_head_or_unresolved() -> String {
    std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .output()
        .ok()
        .filter(|o| o.status.success())
        .map(|o| String::from_utf8_lossy(&o.stdout).trim().to_string())
        .unwrap_or_else(|| "HEAD-unresolved".to_string())
}

fn format_expected_red_freeze_intersection_refusal(
    colliding: &[(String, String)],
    head: &str,
) -> String {
    let mut detail = String::new();
    for (entry, qualified) in colliding {
        detail.push_str(&format!("\n  - {qualified} (frozen via entry \"{entry}\")"));
    }
    format!(
        "REQUIRED-FLOOR REFUSAL cause=ExpectedRedFreezeIntersection count={} head={head} — {} \
         identity(ies) are simultaneously enrolled in \
         v2.workflow.floor_expected_red.floor_expected_red_roster (known-red, removable only by \
         an observed pass) AND path-deferred in dag/gunbc/witness/witness_deferral_freeze.dag \
         frozen_path_deferrals (LegacyFrozenPathDeferral, admitted as never-executed). Both \
         claims cannot hold of one identity: this roster's own did-not-execute check below \
         proves every enrolled row here DOES execute, so the freeze row is stale evidence, not a \
         live exemption. This count is bound to the head above — measure again at merge time, \
         never cite it bare. Disposition: retire the frozen_path_deferrals row (it already has \
         an executing consumer — this required floor) with a receipt in \
         witness_deferral_freeze.dag's shrink log, or if the identity is not genuinely \
         executing, fix floor_expected_red_roster/required_floor's admission instead of leaving \
         the contradiction standing. Colliding identities:{detail}",
        colliding.len(),
        colliding.len()
    )
}

fn format_route_gap_freeze_intersection_refusal(
    colliding: &[(String, String)],
    head: &str,
) -> String {
    let mut detail = String::new();
    for (entry, qualified) in colliding {
        detail.push_str(&format!("\n  - {qualified} (frozen via entry \"{entry}\")"));
    }
    format!(
        "REQUIRED-FLOOR REFUSAL cause=RouteGapFreezeIntersection count={} head={head} — {} \
         identity(ies) are simultaneously enrolled in \
         v2.workflow.floor_route_gap.floor_route_gap_roster (a typed witness that this required \
         floor attempts to execute but cannot route to its subject) AND path-deferred in \
         dag/gunbc/witness/witness_deferral_freeze.dag frozen_path_deferrals \
         (LegacyFrozenPathDeferral, admitted as having no executing consumer). Both claims cannot \
         hold of one identity: the typed route-gap receipt exists only because this required \
         floor consumed the row, so the freeze classification is stale evidence, not a live \
         exemption. This count is bound to the head above — measure again at merge time, never \
         cite it bare. Disposition: retire the frozen_path_deferrals row with a receipt in \
         witness_deferral_freeze.dag's shrink log, or if the floor does not genuinely consume \
         the identity, remove it from floor_route_gap_roster instead of leaving the contradiction \
         standing. Colliding identities:{detail}",
        colliding.len(),
        colliding.len()
    )
}

fn quoted_after_field(text: &str, field: &str) -> Option<String> {
    let at = text.find(field)? + field.len();
    let open = text[at..].find('"')? + at + 1;
    let close = text[open..].find('"')? + open;
    Some(text[open..close].to_string())
}

fn bracket_list_after_field(text: &str, field: &str) -> Option<String> {
    let at = text.find(field)? + field.len();
    let open = text[at..].find('[')? + at;
    let close = text[open..].find(']')? + open;
    Some(text[open + 1..close].to_string())
}

fn quoted_literals(text: &str) -> Vec<String> {
    let mut out = Vec::new();
    let bytes: Vec<char> = text.chars().collect();
    let mut i = 0usize;
    while i < bytes.len() {
        if bytes[i] == '"' {
            let mut j = i + 1;
            let mut buf = String::new();
            while j < bytes.len() && bytes[j] != '"' {
                buf.push(bytes[j]);
                j += 1;
            }
            if !buf.is_empty() {
                out.push(buf);
            }
            i = j + 1;
        } else {
            i += 1;
        }
    }
    out
}

pub fn collect_frozen_path_deferral_additions() -> Result<Vec<String>, String> {
    let comparison = floor_diff_comparison_readout().map_err(|reason| {
        format!(
            "WITNESS ADMISSION REFUSAL cause=FreezeBaselineUnresolved — the frozen path-deferral \
             roster is a monotone debt contract and gunbc.diff_baseline could not resolve the \
             comparison window this run is taken over, so growth cannot be ruled out. \
             Could-not-resolve and permits-this are different states and this arm refuses rather \
             than conflating them (it does NOT fall back to a constant ref — that fork is what \
             this gate was repaired to delete). Resolver reason: {reason}"
        )
    })?;
    collect_frozen_path_deferral_additions_for(&workspace_root(), &comparison)
}

pub mod comparison_window {
    use super::FreezeBaselineComparison;

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct BaseTreeCommit(String);

    impl BaseTreeCommit {
        pub fn as_str(&self) -> &str {
            &self.0
        }
    }

    impl std::fmt::Display for BaseTreeCommit {
        fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
            f.write_str(&self.0)
        }
    }

    #[derive(Debug, Clone, PartialEq, Eq)]
    pub struct ResolvedComparisonWindow {
        base_tree: BaseTreeCommit,
        head: String,
    }

    impl ResolvedComparisonWindow {
        pub fn base_tree(&self) -> &BaseTreeCommit {
            &self.base_tree
        }

        pub fn head(&self) -> &str {
            &self.head
        }
    }

    pub(crate) fn resolve(
        comparison: &FreezeBaselineComparison,
        root: &std::path::Path,
    ) -> Result<ResolvedComparisonWindow, String> {
        let run = |args: &[&str]| -> Result<std::process::Output, String> {
            std::process::Command::new("git")
                .args(args)
                .current_dir(root)
                .output()
                .map_err(|e| format!("git {args:?}: {e}"))
        };
        let resolve = |rev: &str, role: &str| -> Result<String, String> {
            let out = run(&[
                "rev-parse",
                "--verify",
                "--quiet",
                &format!("{rev}^{{commit}}"),
            ])?;
            if !out.status.success() {
                return Err(format!(
                    "cause=FreezeBaselineUnobservable {role}={rev} — one endpoint of the \
                     comparison could not be read, so the base side is unobservable. \
                     Could-not-read and permits-this are different states and this refuses \
                     rather than conflating them. Fetch the ref, or set GUNBC_CI_DIFF_BASE to a \
                     resolvable rev."
                ));
            }
            Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
        };
        let base = comparison.base_ref();
        let base_commit = resolve(base, "base")?;
        let head = resolve(comparison.head(), "head")?;
        let base_tree = match comparison {
            FreezeBaselineComparison::Direct { .. } => base_commit,
            FreezeBaselineComparison::MergeBase { .. } => {
                let merge_base = run(&["merge-base", &base_commit, &head])?;
                let fork_point = String::from_utf8_lossy(&merge_base.stdout)
                    .trim()
                    .to_string();
                if !merge_base.status.success() || fork_point.is_empty() {
                    return Err(format!(
                        "cause=FreezeBaselineUnrelatedHistory base={base} — this comparison is \
                         merge-base mode, so the base side is the commit the head DEPARTED from, \
                         and git merge-base named no common ancestor. No-common-ancestor and \
                         permits-this are different states and this refuses rather than \
                         conflating them. (Under two-dot mode the same history is directly \
                         comparable and does NOT reach here.)"
                    ));
                }
                fork_point
            }
        };
        Ok(ResolvedComparisonWindow {
            base_tree: BaseTreeCommit(base_tree),
            head,
        })
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FreezeBaselineComparison {
    Direct {
        base: String,
        head: String,
        kind: String,
    },
    MergeBase {
        base: String,
        head: String,
        kind: String,
    },
}

impl FreezeBaselineComparison {
    pub(crate) fn base_ref(&self) -> &str {
        match self {
            Self::Direct { base, .. } | Self::MergeBase { base, .. } => base,
        }
    }

    pub(crate) fn resolve_window(
        &self,
        root: &std::path::Path,
    ) -> Result<comparison_window::ResolvedComparisonWindow, String> {
        comparison_window::resolve(self, root)
    }

    fn head(&self) -> &str {
        match self {
            Self::Direct { head, .. } | Self::MergeBase { head, .. } => head,
        }
    }

    fn kind(&self) -> &str {
        match self {
            Self::Direct { kind, .. } | Self::MergeBase { kind, .. } => kind,
        }
    }
}

pub fn collect_frozen_path_deferral_additions_for(
    root: &std::path::Path,
    comparison: &FreezeBaselineComparison,
) -> Result<Vec<String>, String> {
    let run = |args: &[&str]| -> Result<std::process::Output, String> {
        std::process::Command::new("git")
            .args(args)
            .current_dir(root)
            .output()
            .map_err(|e| format!("git {args:?}: {e}"))
    };
    let located = |msg: String| -> String {
        format!(
            "{msg} (comparison base={} head={} kind={} mode={})",
            comparison.base_ref(),
            comparison.head(),
            comparison.kind(),
            match comparison {
                FreezeBaselineComparison::Direct { .. } => "two-dot",
                FreezeBaselineComparison::MergeBase { .. } => "merge-base",
            }
        )
    };
    let base = comparison.base_ref();
    let window = comparison
        .resolve_window(root)
        .map_err(|cause| located(format!("WITNESS ADMISSION REFUSAL {cause} (frozen path-deferral roster: a monotone debt contract, so growth cannot be ruled out)")))?;
    let baseline_commit = window.base_tree().as_str().to_string();
    let head_commit = window.head().to_string();

    let checkout = run(&["rev-parse", "--verify", "--quiet", "HEAD^{commit}"])?;
    let checkout_commit = String::from_utf8_lossy(&checkout.stdout).trim().to_string();
    if !checkout.status.success() || checkout_commit != head_commit {
        return Err(located(format!(
            "WITNESS ADMISSION REFUSAL cause=FreezeHeadEndpointMismatch resolved_head={head_commit} \
             checkout={checkout_commit} — the current side of this comparison is read from the \
             working tree, and the working tree is not at the head the authority selected, so the \
             roster it reports is not the roster of the subject under check. Answering about the \
             checkout anyway would substitute one endpoint for another."
        )));
    }

    let base_keys = match read_frozen_roster_at_commit(&run, &baseline_commit).map_err(located)? {
        Some(source) => frozen_path_deferral_keys_from_source(&source),
        None => {
            eprintln!(
                "{} [freeze-monotonicity] {WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL} is confirmed \
                 absent at baseline_commit={baseline_commit} (base={base}) — treating this change \
                 as the freeze point",
                floor_ts()
            );
            return Ok(Vec::new());
        }
    };
    let current_source = std::fs::read_to_string(root.join(WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL))
        .map_err(|e| {
            located(format!(
                "WITNESS ADMISSION REFUSAL cause=FreezeRosterUnreadable — the frozen path-deferral \
                 roster {WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL} could not be read from the \
                 repository under check, so growth cannot be ruled out: {e}"
            ))
        })?;
    Ok(frozen_path_deferral_additions_in(
        &frozen_path_deferral_keys_from_source(&current_source),
        &base_keys,
    ))
}

fn read_frozen_roster_at_commit(
    run: &dyn Fn(&[&str]) -> Result<std::process::Output, String>,
    commit: &str,
) -> Result<Option<String>, String> {
    let listed = run(&[
        "ls-tree",
        "-z",
        commit,
        "--",
        WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL,
    ])?;
    if !listed.status.success() {
        return Err(format!(
            "WITNESS ADMISSION REFUSAL cause=FreezeBaselineUnobservable commit={commit} — \
             `git ls-tree` could not observe whether {WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL} \
             exists at the baseline, so neither its presence nor its absence is established and \
             growth cannot be ruled out: {}",
            String::from_utf8_lossy(&listed.stderr).trim()
        ));
    }
    if String::from_utf8_lossy(&listed.stdout).trim().is_empty() {
        return Ok(None);
    }
    let spec = format!("{commit}:{WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL}");
    let shown = run(&["show", &spec])?;
    if !shown.status.success() {
        return Err(format!(
            "WITNESS ADMISSION REFUSAL cause=FreezeBaselineUnobservable commit={commit} — \
             {WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL} is present at the baseline per ls-tree but \
             its blob could not be read, so the baseline population is unknown: {}",
            String::from_utf8_lossy(&shown.stderr).trim()
        ));
    }
    Ok(Some(String::from_utf8_lossy(&shown.stdout).into_owned()))
}

fn refuse_frozen_path_deferral_additions(additions: &[String]) -> Result<(), String> {
    if additions.is_empty() {
        return Ok(());
    }
    let mut lines: Vec<String> = additions.iter().take(8).cloned().collect();
    if additions.len() > 8 {
        lines.push(format!("… and {} more added row(s)", additions.len() - 8));
    }
    Err(format!(
        "WITNESS ADMISSION REFUSAL cause=FrozenPathDeferralGrew count={} — \
         gunbc.witness.witness_deferral_freeze gained identities relative to the diff baseline. The roster \
         is the FROZEN legacy population, so it may only shrink: adding a row is re-opening the \
         escape hatch it exists to close, because it admits a witness that executes nowhere. If \
         this is a new or relocated witness, give it an exact row in gunbc.explicit_witness_admission \
         naming the cadence that executes it; if it is genuinely a pre-existing identity the freeze \
         missed, that is a bug in the freeze and the fix belongs in a change that says so. Added: {}",
        additions.len(),
        lines.join("; ")
    ))
}

fn refuse_stale_frozen_path_deferrals(
    stale: &[(String, String, &'static str)],
) -> Result<(), String> {
    if stale.is_empty() {
        return Ok(());
    }
    let mut lines: Vec<String> = stale
        .iter()
        .take(8)
        .map(|(entry, function, why)| format!("{function} ({entry}) — {why}"))
        .collect();
    if stale.len() > 8 {
        lines.push(format!("… and {} more stale row(s)", stale.len() - 8));
    }
    Err(format!(
        "WITNESS ADMISSION REFUSAL cause=StaleFrozenPathDeferral count={} — \
         gunbc.witness.witness_deferral_freeze row(s) name witnesses the tree no longer carries. A freeze \
         row is a debt marker for one exact (entry, function); left behind it becomes a standing \
         exemption the next witness to take that name inherits. Delete the listed row(s) in the \
         change that removed or renamed the witness: {}",
        stale.len(),
        lines.join("; ")
    ))
}

pub(crate) fn dag_tree_holds_any_file(dir: &Path) -> bool {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return false,
    };
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if is_cargo_target_output_dir(dir, &path) {
                continue;
            }
            if dag_tree_holds_any_file(&path) {
                return true;
            }
        } else if path.extension().and_then(|e| e.to_str()) == Some("dag") {
            return true;
        }
    }
    false
}

pub(crate) fn collect_dag_files_tolerant(
    dir: &Path,
    out: &mut Vec<derived_row_roster::AcquiredDag>,
) -> Result<(), String> {
    let entries = match std::fs::read_dir(dir) {
        Ok(e) => e,
        Err(_) => return Ok(()),
    };
    let mut here = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            if is_cargo_target_output_dir(dir, &path) {
                continue;
            }
            collect_dag_files_tolerant(&path, out)?;
        } else if path.extension().and_then(|e| e.to_str()) == Some("dag") {
            here.push(path);
        }
    }
    out.extend(derived_row_roster::acquire_dir_files(dir, here)?);
    Ok(())
}

#[derive(Clone, Copy)]
struct WorkspaceRootRelativeEntry(&'static str);

const FLOOR_DISCOVERY_PRODUCER_ENTRY: WorkspaceRootRelativeEntry =
    WorkspaceRootRelativeEntry("src/v2/workflow/floor_discovery_source_authority.dag");

fn resolve_workspace_entry(
    acquisition: &DemandAcquisition,
    entry: WorkspaceRootRelativeEntry,
) -> Result<demand_acquire::ResolvedEntry, EntryResolveRefusal> {
    let anchored = process_workspace_root().join(entry.0);
    acquisition.resolve_path(&anchored.to_string_lossy(), &FLOOR_DISCOVERY_FUNCTIONS)
}

fn parse_reads_live_tree_disposition(
    ctx: &v1_interpreter::InterpContext,
    val: &v1_interpreter::Value,
) -> Result<bool, String> {
    use v1_interpreter::Value;
    match val {
        Value::Variant {
            type_name,
            variant_name,
            ..
        } if ctx.sym_eq(*type_name, "LiveTreeDisposition") => {
            if ctx.sym_eq(*variant_name, "ReadsLiveTree") {
                Ok(true)
            } else if ctx.sym_eq(*variant_name, "SubstrateInputsOnly") {
                Ok(false)
            } else {
                Err(format!(
                    "unknown LiveTreeDisposition variant `{}`",
                    ctx.resolve(*variant_name)
                ))
            }
        }
        other => Err(format!(
            "expected LiveTreeDisposition, got `{}`",
            ctx.format_value(other)
        )),
    }
}

fn discovery_row_from_floor_discovery_row_value(
    ctx: &v1_interpreter::InterpContext,
    val: &v1_interpreter::Value,
) -> Result<DiscoveryRow, String> {
    use v1_interpreter::Value;
    let Value::Record { fields, .. } = val else {
        return Err(format!(
            "expected FloorDiscoveryRow record, got `{}`",
            ctx.format_value(val)
        ));
    };
    let label = match ctx.field(fields, "label") {
        Some(Value::Str(s)) => s.to_string(),
        _ => return Err("FloorDiscoveryRow missing `label`".to_string()),
    };
    let entry = match ctx.field(fields, "entry") {
        Some(Value::Str(s)) => s.to_string(),
        _ => return Err("FloorDiscoveryRow missing `entry`".to_string()),
    };
    let function = match ctx.field(fields, "function") {
        Some(Value::Str(s)) => s.to_string(),
        _ => return Err("FloorDiscoveryRow missing `function`".to_string()),
    };
    let reads_live_tree = match ctx.field(fields, "reads_live_tree") {
        Some(v) => parse_reads_live_tree_disposition(ctx, v)?,
        None => return Err("FloorDiscoveryRow missing `reads_live_tree`".to_string()),
    };
    Ok(DiscoveryRow {
        label,
        entry,
        function,
        reads_live_tree,
    })
}

fn parse_floor_discovery_producer_result(
    ctx: &v1_interpreter::InterpContext,
    val: &v1_interpreter::Value,
) -> Result<Vec<DiscoveryRow>, String> {
    use v1_interpreter::Value;
    match val {
        Value::Variant {
            type_name,
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*type_name, "FloorDiscoveryProducerResult")
            && ctx.sym_eq(*variant_name, "FloorDiscoveryAccepted") =>
        {
            let rows_val = ctx
                .field(fields, "rows")
                .ok_or_else(|| "FloorDiscoveryAccepted missing `rows`".to_string())?;
            match rows_val {
                Value::List(items) => {
                    let mut out = Vec::with_capacity(items.len());
                    for item in items.iter() {
                        out.push(discovery_row_from_floor_discovery_row_value(ctx, item)?);
                    }
                    out.sort_by(|a, b| {
                        a.entry
                            .cmp(&b.entry)
                            .then_with(|| a.function.cmp(&b.function))
                    });
                    Ok(out)
                }
                other => Err(format!(
                    "FloorDiscoveryAccepted.rows not a List: `{}`",
                    ctx.format_value(other)
                )),
            }
        }
        Value::Variant {
            type_name,
            variant_name,
            fields,
            ..
        } if ctx.sym_eq(*type_name, "FloorDiscoveryProducerResult")
            && ctx.sym_eq(*variant_name, "FloorDiscoveryRefused") =>
        {
            let reason = match ctx.field(fields, "reason") {
                Some(Value::Str(s)) => s.to_string(),
                _ => "floor discovery refused (no reason)".to_string(),
            };
            Err(reason)
        }
        other => Err(format!(
            "floor_discovery_finalize_source_outcomes returned `{}`, expected FloorDiscoveryProducerResult",
            ctx.format_value(other)
        )),
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimMemberOutcome {
    Evaluated(ClaimOutcome),
    Unresolved(EntryResolveRefusal),
}

pub fn claim_outcome_kind(outcome: &ClaimOutcome) -> &'static str {
    match outcome {
        ClaimOutcome::Pass => "Pass",
        ClaimOutcome::Fail => "Fail",
        ClaimOutcome::NotBool { .. } => "NotBool",
        ClaimOutcome::RuntimeError { .. } => "RuntimeError",
        ClaimOutcome::BudgetInterrupted { .. } => "BudgetInterrupted",
        ClaimOutcome::CompletedOverBudget { .. } => "CompletedOverBudget",
        ClaimOutcome::HostToolUnresolved { .. } => "HostToolUnresolved",
        ClaimOutcome::HostEffectRefused { .. } => "HostEffectRefused",
        ClaimOutcome::FixtureCheckRefused { .. } => "FixtureCheckRefused",
        ClaimOutcome::CacheNamespaceUnobserved { .. } => "CacheNamespaceUnobserved",
        ClaimOutcome::Panicked { .. } => "Panicked",
        ClaimOutcome::NotAttempted { .. } => "NotAttempted",
        ClaimOutcome::ExitFailure { .. } => "ExitFailure",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimRouteMember {
    pub module_path: String,
    pub function: String,
    pub outcome: ClaimMemberOutcome,
    pub eval_steps: u64,
    pub cpu_ms: u128,
}

fn claim_root_of(anchored_root: &str) -> PathBuf {
    Path::new(anchored_root).join("test").join("claim")
}

fn claim_source_location(path: &Path) -> String {
    path.strip_prefix(workspace_root())
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

pub enum ClaimSourceRefusalCause {
    Unparseable { diagnostic: String },
    ModuleHeaderAbsent,
    Unreadable { reason: String },
    RootUnreadable { reason: String },
    DirectoryNamedDag,
    ModuleCollision { other: String },
}

pub fn claim_source_refusal_rendered(path: &str, cause: &ClaimSourceRefusalCause) -> String {
    let tail = match cause {
        ClaimSourceRefusalCause::Unparseable { diagnostic } => {
            format!(": the file does not parse: {diagnostic}")
        }
        ClaimSourceRefusalCause::ModuleHeaderAbsent => ": a .dag under the claim root declares no \
             module, so no claim label can name it (paths follow names)"
            .to_string(),
        ClaimSourceRefusalCause::Unreadable { reason } => format!(": unreadable: {reason}"),
        ClaimSourceRefusalCause::DirectoryNamedDag => {
            ": a directory named like a .dag source; a source path is a file".to_string()
        }
        ClaimSourceRefusalCause::RootUnreadable { reason } => {
            format!(": unreadable source root: {reason}")
        }
        ClaimSourceRefusalCause::ModuleCollision { other } => format!(
            ": declares a module also declared by {other}; one module, one authority (gunbc.design_argument::single_authority), so de-fork or rename one side"
        ),
    };
    format!("claim source refused: {path}{tail}")
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimSelectionScope {
    pub module_segments: Vec<String>,
    pub beneath: bool,
}

fn claim_route_admitted_roots(source_roots: &[String]) -> Result<Vec<String>, String> {
    let workspace = std::env::current_dir()
        .map_err(|e| format!("cause=ClaimRouteWorkspaceUnresolved detail=\"{e}\""))?;
    let base = workspace
        .canonicalize()
        .unwrap_or_else(|_| workspace.clone());
    let checkout = workspace_root();
    let checkout = checkout.canonicalize().unwrap_or(checkout);
    let mut admitted: Vec<String> = Vec::new();
    for root in source_roots {
        let spelled = std::path::Path::new(root.as_str());
        let candidate = if spelled.is_absolute() {
            spelled.to_path_buf()
        } else {
            base.join(spelled)
        };
        let canonical = match candidate.canonicalize() {
            Ok(real) if real.is_dir() && real.starts_with(&base) => {
                real.strip_prefix(&checkout).ok().map(|rel| {
                    if rel.as_os_str().is_empty() {
                        ".".to_string()
                    } else {
                        rel.to_string_lossy().replace('\\', "/")
                    }
                })
            }
            _ => None,
        };
        let Some(canonical) = canonical else {
            return Err(format!(
                "cause=ClaimRouteSourceRootOutsideWorkspace root={root} \
                 workspace={} — --source-root names the claim corpus relative to the \
                 checkout; a root that is not a directory under it (absolute outside, \
                 escaping, or absent) is a refusal at the option's admission, not a \
                 fallback to the default corpus and not a panic.",
                base.display()
            ));
        };
        if !admitted.contains(&canonical) {
            admitted.push(canonical);
        }
    }
    Ok(admitted)
}

pub fn run_claim_route(
    source_roots: &[String],
    scopes: &[ClaimSelectionScope],
    module_selected: &dyn Fn(&str) -> bool,
    claim_selected: &dyn Fn(&str, &str) -> bool,
    execution_mode: v1_interpreter::ExecutionMode,
    fixture_store: Option<Rc<crate::recorded_fixture::RecordedFixtureStore>>,
    resolved_program_store_root: Option<&std::path::Path>,
) -> Result<Vec<ClaimRouteMember>, String> {
    run_claims(
        &DemandAcquisition::for_claims(source_roots)?,
        scopes,
        module_selected,
        claim_selected,
        execution_mode,
        fixture_store,
        resolved_program_store_root,
    )
}

fn run_claims(
    acquisition: &DemandAcquisition,
    scopes: &[ClaimSelectionScope],
    module_selected: &dyn Fn(&str) -> bool,
    claim_selected: &dyn Fn(&str, &str) -> bool,
    execution_mode: v1_interpreter::ExecutionMode,
    fixture_store: Option<Rc<crate::recorded_fixture::RecordedFixtureStore>>,
    resolved_program_store_root: Option<&std::path::Path>,
) -> Result<Vec<ClaimRouteMember>, String> {
    let selected = acquisition.select(scopes, module_selected)?;
    if selected.is_empty() {
        return Ok(Vec::new());
    }
    let selected_by_path: std::collections::HashMap<_, _> = selected
        .iter()
        .map(|(module, source)| (source.path.replace('\\', "/"), (module, source)))
        .collect();
    let rows = {
        let discovery = resolve_workspace_entry(acquisition, FLOOR_DISCOVERY_PRODUCER_ENTRY)
            .map_err(|e| {
                format!(
                    "floor discovery authority resolve: {}: {}",
                    e.kind(),
                    e.message()
                )
            })?;
        let frame = make_eval_context(
            &discovery.graph,
            discovery.source_indices,
            v1_interpreter::ExecutionMode::Wet,
        );
        floor_discovery_rows_over_sources(&frame, acquisition, selected.iter().map(|(_, sf)| sf))
            .map_err(|refusal| refusal.rendered())?
    };
    let mut groups: Vec<(&String, &Rc<v1_compiler_compile::SourceFile>, Vec<String>)> = Vec::new();
    for row in rows {
        let Some(&(module, source)) = selected_by_path.get(row.entry.as_str()) else {
            return Err(format!(
                "cause=FloorDiscoveryEntryOutsideSubject entry={} — the discovery authority \
             enrolled an entry the selected subject does not hold",
                row.entry
            ));
        };
        if !claim_selected(module, &row.function) {
            continue;
        }
        match groups.last_mut() {
            Some((previous, _, functions)) if *previous == module => functions.push(row.function),
            _ => groups.push((module, source, vec![row.function])),
        }
    }
    let session = EntrySession::shared(acquisition);
    let mut members = Vec::new();
    for (module_path, entry_source, functions) in groups {
        // Resolve this entry's reference closure ONCE, with the refusal kept TYPED. A resolve
        // failure for ONE entry is a LOCATED outcome, not a fatal error: the claims discovery
        // enrolled under it are known identities (from discovery's own rows, never invented here),
        // so each gets exactly one outcome carrying the refusal and the OTHER entries still run.
        // The fold then reads the refusal by the rule the resolve authority and the plan (section 2)
        // set: EVERY refusal kind -- closure diagnostic, missing entry, or infrastructure refusal -- is
        // the ABSENCE of an observation (unobserved; exit 2 on its own, its kind on the line as
        // `outcome=`). A resolve finding is not a claim that evaluated and did not hold. Only a source
        // that cannot be enumerated AT ALL still refuses the whole route (above) -- never an unobserved
        // row for a claim we cannot name.
        let loaded = load_program(
            &session,
            ProgramEntry::Read {
                module: module_path,
                source: entry_source,
            },
            &functions,
            resolved_program_store_root,
        );
        match loaded {
            Err(refusal) => {
                let refusal = match refusal {
                    LoadEntryRefusal::Resolve(refusal) => refusal,
                    store @ (LoadEntryRefusal::Store(_) | LoadEntryRefusal::WrongAccount(_)) => {
                        EntryResolveRefusal::ResolveInfrastructure {
                            message: store.to_string(),
                        }
                    }
                };
                for function in functions {
                    members.push(ClaimRouteMember {
                        module_path: module_path.clone(),
                        function,
                        outcome: ClaimMemberOutcome::Unresolved(refusal.clone()),
                        eval_steps: 0,
                        cpu_ms: 0,
                    });
                }
            }
            Ok(loaded) => {
                // THE ONE EXECUTION MODE THE BATCH ASKED FOR. The hard-coded Hermetic here was the
                // route's whole story: it could not run a wet or recorded claim, which is why
                // `claim_batch` had to exist for those. The mode now arrives from the invocation
                // through `cli_run::execution_mode_for` (whose default for a claim is still Hermetic,
                // so an unspelled batch behaves exactly as before); a mode this route could not honour
                // is refused at admission and never reaches here.
                let ctx = make_eval_context_with_fixture_store(
                    &loaded.graph,
                    loaded.source_indices,
                    execution_mode,
                    fixture_store.clone(),
                );
                for function in functions {
                    let (outcome, receipt) = run_claim_measured(&ctx, &loaded.subject, &function);
                    members.push(ClaimRouteMember {
                        module_path: module_path.clone(),
                        function,
                        outcome: ClaimMemberOutcome::Evaluated(outcome),
                        eval_steps: receipt.eval_steps,
                        cpu_ms: receipt.cpu_nanos / 1_000_000,
                    });
                }
            }
        }
    }
    Ok(members)
}


pub fn wall_now_authority_refs(content: &str) -> Vec<(String, String)> {
    const NEEDLE: &str = "authority: DeclarationRef {";
    let mut out = Vec::new();
    let mut rest = content;
    while let Some(pos) = rest.find(NEEDLE) {
        let after = &rest[pos + NEEDLE.len()..];
        if let (Some(mp), Some(dn)) = (
            quoted_field_value(after, "module_path:"),
            quoted_field_value(after, "decl_name:"),
        ) {
            out.push((mp, dn));
        }
        rest = after;
    }
    out
}

fn quoted_field_value(s: &str, field: &str) -> Option<String> {
    let start = s.find(field)? + field.len();
    let rest = &s[start..];
    let open = rest.find('"')? + 1;
    let tail = &rest[open..];
    let close = tail.find('"')?;
    Some(tail[..close].to_string())
}

pub fn construction_authority_unresolved(
    module_to_content: &std::collections::HashMap<String, String>,
    authorities: &[(String, String, String)],
) -> Vec<(String, String, String)> {
    authorities
        .iter()
        .filter(|(_, module_path, decl_name)| {
            !module_to_content.get(module_path).is_some_and(|content| {
                extract_top_level_decls(content)
                    .iter()
                    .any(|(name, _)| name == decl_name)
            })
        })
        .cloned()
        .collect()
}

pub fn construction_authority_graph_unresolved(
    source_roots: &[String],
) -> Result<Vec<(String, String, String)>, String> {
    let mut module_to_content: std::collections::HashMap<String, String> =
        std::collections::HashMap::new();
    let mut authorities: Vec<(String, String, String)> = Vec::new();
    for root in source_roots {
        let mut dag_files = Vec::new();
        collect_dag_files_tolerant(Path::new(root), &mut dag_files)?;
        dag_files.sort();
        for source in dag_files {
            let path = source.path();
            let content = source
                .read()
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            let file = path.to_string_lossy().into_owned();
            for (module_path, decl_name) in wall_now_authority_refs(&content) {
                authorities.push((file.clone(), module_path, decl_name));
            }
            if let Some(m) = extract_module_path(&content) {
                module_to_content.insert(m, content);
            }
        }
    }
    Ok(construction_authority_unresolved(
        &module_to_content,
        &authorities,
    ))
}

/// Fail-closed arm for every consumer of the module-graph facts (operator review
/// 2026-07-28, PR #7384): the fact producers skip unreadable files at scan time, so an
/// unreadable module would otherwise VANISH from the facts entirely — an absorbing
/// fail-open undercount, not an over-flag. Any read refusal recorded by the single
/// facts authority stops the build, typed and located (paths named), never narrowed.
/// The lens censuses this arm was first written for are deleted; effect-reach
/// derivation and the cross-worker snapshot transport are the live consumers.
pub(crate) fn refuse_on_module_graph_read_refusals(
    facts: &ModuleGraphFactsLive,
) -> Result<(), String> {
    if facts.read_refusals.is_empty() {
        return Ok(());
    }
    let listed: Vec<String> = facts
        .read_refusals
        .iter()
        .map(|(path, err)| format!("{path} ({err})"))
        .collect();
    Err(format!(
        "module-graph facts read refusal (gunbc.design_argument::fail_closed fail-closed): {} source path(s) \
         under the scan roots could not be read, so the lens census cannot answer — an \
         unreadable lens would silently vanish from the universe instead of flagging: {}",
        listed.len(),
        listed.join(", ")
    ))
}

fn normalize_repo_path(path: &str) -> String {
    path.strip_prefix("./").unwrap_or(path).replace('\\', "/")
}

fn span_file_matches(span_file: &str, target_norm: &str) -> bool {
    let s = normalize_repo_path(span_file);
    s == target_norm || s.ends_with(target_norm) || target_norm.ends_with(&s)
}

fn list_value_from_vec(items: Vec<v1_interpreter::Value>) -> v1_interpreter::Value {
    v1_interpreter::list_value(items)
}

// The DAG producer owns the disposition. Keep the old classifier only for the
// negative control showing that a live read need not contain a path literal.
#[cfg(test)]
pub(crate) const CLI_RUN_EFFECT_REACH_INFERENCE_BRIDGE_SCAFFOLD_MARKER: &str =
    "cli_run_effect_reach_inference_bridge";

#[cfg(test)]
const EFFECT_REACH_HOST_SINK_MARKERS: &[&str] = &[
    "Read",
    "Filesystem.Read",
    "WitnessBin.Run",
    "gunbc.WitnessBin.Run",
    "Run",
    "shell.Exec.Run",
    "Exec.Run",
];

#[cfg(test)]
fn source_has_path_like_string_data(content: &str) -> bool {
    content.lines().any(source_line_has_path_like_string_data)
}

#[cfg(test)]
fn source_line_has_path_like_string_data(line: &str) -> bool {
    let trimmed = line.trim();
    if !trimmed.starts_with("data ") {
        return false;
    }
    let value = trimmed
        .split_once("String = \"")
        .or_else(|| trimmed.split_once("String=\""))
        .and_then(|(_, rest)| rest.strip_suffix('"'));
    let Some(value) = value else {
        return false;
    };
    !value.contains(' ')
        && (value.starts_with("src/") || value.starts_with("dag/"))
        && value.contains(".dag")
}

#[cfg(test)]
fn source_has_host_effect_sink(content: &str) -> bool {
    EFFECT_REACH_HOST_SINK_MARKERS
        .iter()
        .any(|marker| content_contains_host_sink_marker(content, marker))
}

#[cfg(test)]
fn content_contains_host_sink_marker(content: &str, marker: &str) -> bool {
    if marker.contains('.') {
        return content.contains(marker);
    }
    content.lines().any(|line| {
        let line = line.trim();
        line.contains(&format!(".{marker}("))
            || line.contains(&format!(" {marker}("))
            || line.contains(&format!("({marker}("))
    })
}

#[cfg(test)]
fn effect_reach_derived_reads_live_tree_for_closure_paths(closure_paths: &HashSet<String>) -> bool {
    let mut has_path_data = false;
    let mut has_sink = false;
    for rel in closure_paths {
        let path = if std::path::Path::new(rel).is_absolute() {
            rel.clone()
        } else {
            workspace_root().join(rel).to_string_lossy().into_owned()
        };
        let Ok(content) = std::fs::read_to_string(&path) else {
            continue;
        };
        if source_has_path_like_string_data(&content) {
            has_path_data = true;
        }
        if source_has_host_effect_sink(&content) {
            has_sink = true;
        }
        if has_path_data && has_sink {
            return true;
        }
    }
    false
}

#[cfg(test)]
fn effect_reach_derived_reads_live_tree_for_entry(
    entry_path: &str,
    facts: &ModuleGraphFactsLive,
) -> bool {
    let closure_paths = import_closure_repo_paths_for_entry(entry_path, facts);
    effect_reach_derived_reads_live_tree_for_closure_paths(&closure_paths)
}

// SCAFFOLD (gunbc.design_argument::self_hosting HAND-RUST — `cli_run_affected_set_stop_line_bridge`):
// Lane: 7933A temporary safety stop-line (calm-fox-44) — any non-docs .dag touch blocks
// discovery skip for compile-clean shard_a and scope witness entries. BROAD interim rule,
// not precise self-confirmation; rationale/cost receipt in
// `gunbc.affected_set_stop_line`.
// Sole executable authority for 7933A: the consts and helpers below (no .dag path twin).
// Scaffold members: `COMPILE_CLEAN_SHARD_A_VALIDATING_ENTRY`,
// `compile_clean_touched_path_norm`,
// `compile_clean_touched_path_is_docs_only`, `compile_clean_touched_path_is_dag_source`,
// `compile_clean_verdict_affecting_touch`, `compile_clean_broad_stop_line_blocks_skip`,
// and `CLI_RUN_AFFECTED_SET_STOP_LINE_BRIDGE_MARKER`.
// Receipt: `rg 'pub\(crate\) const CLI_RUN_AFFECTED_SET_STOP_LINE_BRIDGE_MARKER'
// src/v1/stage0/src/cli_run.rs` == 1 until deletion; executing witness
// `cargo test -p v1-compiler --lib stop_line`.
pub(crate) const CLI_RUN_AFFECTED_SET_STOP_LINE_BRIDGE_MARKER: &str =
    "cli_run_affected_set_stop_line_bridge";

const COMPILE_CLEAN_SHARD_A_VALIDATING_ENTRY: &str =
    "dag/test/claim/dag_compile_clean_shard_a_witness.dag";

fn data_item_declared_in_file(
    ctx: &v1_interpreter::InterpContext,
    name: &str,
    file_norm: &str,
) -> bool {
    ctx.modules.iter().any(|module| {
        module.items.iter().any(|item| {
            item_kind(item.clone()) == ItemKind::DataItem
                && span_file_matches(&item.span.file, file_norm)
                && authored_name_at(ctx.source_indices.clone(), item.clone()) == name
        })
    })
}

#[cfg(test)]
mod underlay_identity_proof_tests {
    use super::{
        default_source_roots, new_multi_entry_index_scratch_over, new_multi_entry_index_shell,
        scratch_underlay_if_proven, try_build_module_index,
    };
    use std::rc::Rc;

    #[test]
    fn underlay_identity_proof_refuses_drift_and_permits_the_proven_scratch() {
        let roots = default_source_roots();
        let map = try_build_module_index(&roots)
            .expect("test fixture: default_source_roots must build a module index");
        let base = Rc::new(new_multi_entry_index_shell(map.clone(), &roots));

        let scratch = new_multi_entry_index_scratch_over(base.source_files.clone(), &roots);
        *scratch.scratch_underlay.borrow_mut() = Some(Rc::clone(&base));
        assert!(
            scratch_underlay_if_proven(&scratch)
                .expect(
                    "a legitimate scratch must be PERMITTED: an always-refusing guard would                      satisfy every other assertion in this test, so this arm is what stops the                      RED from being satisfied by a guard that simply never lets anything through"
                )
                .is_some(),
            "a scratch that IS its underlay's pool must be allowed to read through it"
        );
        assert!(
            scratch_underlay_if_proven(&scratch).unwrap().is_some(),
            "the verdict is memoized and stays proven"
        );

        let mut drifted = new_multi_entry_index_scratch_over(base.source_files.clone(), &roots);
        drifted.module_graph_facts.build_id = base.module_graph_facts.build_id + 1;
        *drifted.scratch_underlay.borrow_mut() = Some(Rc::clone(&base));
        assert_eq!(
            drifted.module_graph_facts.adjacency,
            base.module_graph_facts.adjacency,
            "precondition: the drift must be CONTENT-equal, or this arm only proves a content              comparison would have caught it -- which is the witness that cannot work"
        );
        let err = scratch_underlay_if_proven(&drifted)
            .err()
            .expect("facts minted by a different scan must refuse to read through the underlay");
        assert!(
            err.contains("scratch underlay identity refused") && err.contains("scan"),
            "the refusal must name itself and the drift, got: {err}"
        );

        let mut replaced = new_multi_entry_index_scratch_over(base.source_files.clone(), &roots);
        let some_path = base
            .source_files
            .keys()
            .next()
            .expect("the pool is not empty")
            .clone();
        let copy = Rc::new(
            (**base
                .source_files
                .get(&some_path)
                .expect("the pool lists a key it holds"))
            .clone(),
        );
        replaced.source_files.insert(some_path.clone(), copy);
        *replaced.scratch_underlay.borrow_mut() = Some(Rc::clone(&base));
        let err = scratch_underlay_if_proven(&replaced)
            .err()
            .expect("a pool entry that is not the underlay's allocation must refuse");
        assert!(
            err.contains("different source value") && err.contains(&some_path),
            "the refusal must name the drifted module path, got: {err}"
        );

        let plain = new_multi_entry_index_shell(map, &roots);
        assert!(scratch_underlay_if_proven(&plain)
            .expect("having no underlay is not an error")
            .is_none());
    }
}

#[cfg(test)]
mod node_frontier_plumbing_controls {
    use crate::v1_interpreter::ExecutionMode;
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("workspace root")
            .to_path_buf()
    }

    const FIXTURE: &str = "src/v2/test/fixture/floor_skip/node_precise_discriminator_test.dag";
    const OUTSIDE_FILE: &str = "src/v2/lens/affected_set.dag";
    const OUTSIDE_DATA_LINE: i64 = 1295;

    fn abs(ws: &PathBuf, rel: &str) -> String {
        ws.join(rel).to_string_lossy().into_owned()
    }

    fn setup_roots(ws: &PathBuf) -> Vec<String> {
        vec![
            ws.join("src/v2").to_string_lossy().into_owned(),
            ws.join("dag").to_string_lossy().into_owned(),
        ]
    }

    #[test]
    fn frozen_path_deferral_source_scan_parses_inline_and_wrapped_rows() {
        let source = concat!(
            "type FrozenPathDeferral {\n  entry: NonEmptyStr\n  functions: List<String>\n}\n\n",
            "data frozen_path_deferrals: List<FrozenPathDeferral> = [\n",
            "  FrozenPathDeferral { entry: \"a/one_test.dag\", functions: [\"x_holds\"] },\n",
            "  FrozenPathDeferral {\n    entry: \"b/two_test.dag\",\n    functions: [\n",
            "      \"y_holds\", \"z_holds\"\n    ]\n  }\n]\n"
        );
        let keys = super::frozen_path_deferral_keys_from_source(source);
        assert_eq!(
            keys,
            vec![
                "a/one_test.dag::x_holds".to_string(),
                "b/two_test.dag::y_holds".to_string(),
                "b/two_test.dag::z_holds".to_string(),
            ],
            "the `type` declaration is not a row, and both row shapes parse"
        );
    }

    #[test]
    fn expected_red_freeze_intersection_catches_the_planted_collision() {
        let frozen = vec![
            (
                "test/claim/known_red_test.dag".to_string(),
                "test.claim.known_red.stays_red_holds".to_string(),
            ),
            (
                "test/claim/other_test.dag".to_string(),
                "test.claim.other.unrelated_holds".to_string(),
            ),
        ];
        let mut roster: std::collections::HashSet<String> = std::collections::HashSet::new();
        roster.insert("test.claim.known_red.stays_red_holds".to_string());
        roster.insert("test.claim.some_third_thing.holds".to_string());

        let colliding = super::expected_red_freeze_intersection(&frozen, &roster);
        assert_eq!(
            colliding,
            vec![(
                "test/claim/known_red_test.dag".to_string(),
                "test.claim.known_red.stays_red_holds".to_string()
            )],
            "only the row present in BOTH rosters collides — the unrelated frozen row and the \
             unrelated roster entry must not appear"
        );

        let refusal =
            super::format_expected_red_freeze_intersection_refusal(&colliding, "deadbeef");
        assert!(refusal.contains("cause=ExpectedRedFreezeIntersection"));
        assert!(refusal.contains("count=1"));
        assert!(refusal.contains("head=deadbeef"));
        assert!(refusal.contains("test.claim.known_red.stays_red_holds"));
        assert!(
            !refusal.contains("test.claim.other.unrelated_holds"),
            "the refusal must name exactly the colliding identities, not the whole frozen roster"
        );
    }

    #[test]
    fn expected_red_freeze_intersection_is_empty_when_rosters_are_disjoint() {
        let frozen = vec![(
            "test/claim/other_test.dag".to_string(),
            "test.claim.other.unrelated_holds".to_string(),
        )];
        let mut roster: std::collections::HashSet<String> = std::collections::HashSet::new();
        roster.insert("test.claim.some_third_thing.holds".to_string());

        let colliding = super::expected_red_freeze_intersection(&frozen, &roster);
        assert!(colliding.is_empty(), "{colliding:?}");
    }

    #[test]
    fn route_gap_freeze_intersection_catches_only_the_planted_collision() {
        let frozen = vec![
            (
                "test/claim/route_gap_test.dag".to_string(),
                "test.claim.route_gap.host_refused_holds".to_string(),
            ),
            (
                "test/claim/other_test.dag".to_string(),
                "test.claim.other.unrelated_holds".to_string(),
            ),
        ];
        let route_gap_roster = std::collections::HashSet::from([
            "test.claim.route_gap.host_refused_holds".to_string(),
            "test.claim.third.unrelated_holds".to_string(),
        ]);

        let colliding = super::route_gap_freeze_intersection(&frozen, &route_gap_roster);
        assert_eq!(colliding, vec![frozen[0].clone()]);

        let refusal = super::format_route_gap_freeze_intersection_refusal(&colliding, "deadbeef");
        assert!(refusal.contains("cause=RouteGapFreezeIntersection"));
        assert!(refusal.contains("count=1"));
        assert!(refusal.contains("head=deadbeef"));
        assert!(refusal.contains("test.claim.route_gap.host_refused_holds"));
        assert!(!refusal.contains("test.claim.other.unrelated_holds"));
    }

    #[test]
    fn route_gap_freeze_intersection_is_empty_when_rosters_are_disjoint() {
        let frozen = vec![(
            "test/claim/other_test.dag".to_string(),
            "test.claim.other.unrelated_holds".to_string(),
        )];
        let route_gap_roster =
            std::collections::HashSet::from(
                ["test.claim.route_gap.host_refused_holds".to_string()],
            );

        let colliding = super::route_gap_freeze_intersection(&frozen, &route_gap_roster);
        assert!(colliding.is_empty(), "{colliding:?}");
    }

    #[test]
    fn frozen_roster_may_shrink_but_never_grow_against_its_baseline() {
        let base = vec![
            "a/one_test.dag::x_holds".to_string(),
            "a/one_test.dag::y_holds".to_string(),
        ];
        let unchanged = super::frozen_path_deferral_additions_in(&base, &base);
        assert!(unchanged.is_empty(), "{unchanged:?}");

        let shrunk = super::frozen_path_deferral_additions_in(&base[..1], &base);
        assert!(
            shrunk.is_empty(),
            "removing a frozen row is the contract working: {shrunk:?}"
        );

        let mut grown = base.clone();
        grown.push("src/v2/test/claim/long/relocated_test.dag::relocated_holds".to_string());
        let added = super::frozen_path_deferral_additions_in(&grown, &base);
        assert_eq!(
            added,
            vec!["src/v2/test/claim/long/relocated_test.dag::relocated_holds".to_string()]
        );
        let err =
            super::refuse_frozen_path_deferral_additions(&added).expect_err("growth must refuse");
        assert!(err.contains("FrozenPathDeferralGrew"));
        assert!(err.contains("relocated_holds"));
    }

    #[test]
    fn frozen_roster_monotonicity_reads_a_real_baseline() {
        let ws = workspace_root();
        let additions = super::collect_frozen_path_deferral_additions_for(
            &ws,
            &super::FreezeBaselineComparison::Direct {
                base: "HEAD".to_string(),
                head: "HEAD".to_string(),
                kind: "PushBeforeBaseline".to_string(),
            },
        )
        .expect("HEAD baseline is readable");
        assert!(
            additions.is_empty(),
            "the roster cannot have grown against itself: {additions:?}"
        );
    }

    #[test]
    fn appending_a_row_to_the_live_roster_source_refuses() {
        let ws = workspace_root();
        let content =
            std::fs::read_to_string(ws.join(super::WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL))
                .expect("read the live freeze authority");
        let base = super::frozen_path_deferral_keys_from_source(&content);
        assert!(
            !base.is_empty(),
            "the live roster must parse to a non-empty population, else this control is vacuous"
        );
        const ANCHOR: &str = "data frozen_path_deferrals: List<FrozenPathDeferral> = [";
        let planted = content.replacen(
            ANCHOR,
            &format!(
                "{ANCHOR}\n  FrozenPathDeferral {{ entry: \
                 \"src/v2/test/claim/long/relocated_matrix_test.dag\", functions: \
                 [\"relocated_matrix_holds\"] }},"
            ),
            1,
        );
        assert_ne!(
            planted, content,
            "the plant must actually change the source"
        );
        let current = super::frozen_path_deferral_keys_from_source(&planted);
        let added = super::frozen_path_deferral_additions_in(&current, &base);
        assert_eq!(
            added,
            vec![
                "src/v2/test/claim/long/relocated_matrix_test.dag::relocated_matrix_holds"
                    .to_string()
            ],
            "exactly the planted identity is reported, and nothing else moved"
        );
        let err =
            super::refuse_frozen_path_deferral_additions(&added).expect_err("growth must refuse");
        assert!(err.contains("FrozenPathDeferralGrew"));
        assert!(err.contains("relocated_matrix_holds"));

        assert!(super::frozen_path_deferral_additions_in(&base, &base).is_empty());
    }

    #[test]
    fn commit_roster_claim_keys_parse_and_ignore_non_executing_surfaces() {
        let source = concat!(
            "  | CommitWitnessClaim { entry: String, check_fns: List<String>, kind: WitnessKind }\n",
            "    CommitWitnessClaim { entry: _, check_fns: _, kind: _ } => false\n",
            "  CommitCheckEnrollment {\n    check: CommitWitnessClaim {\n",
            "      entry: \"src/v2/test/claim/long/a_test.dag\",\n",
            "      check_fns: [\"ci_holds\"],\n      kind: CorpusWitnessKind\n    },\n",
            "    surfaces: [GithubActionsCiJob]\n  },\n",
            "  CommitCheckEnrollment {\n    check: CommitWitnessClaim {\n",
            "      entry: \"src/v2/test/claim/long/b_test.dag\",\n",
            "      check_fns: [\"falsifier_holds\"],\n      kind: CorpusWitnessKind\n    },\n",
            "    surfaces: [FalsifierCadenceJob]\n  },\n",
            "  CommitCheckEnrollment {\n    check: CommitWitnessClaim {\n",
            "      entry: \"src/v2/test/claim/long/c_test.dag\",\n",
            "      check_fns: [\"prepush_only_holds\"],\n      kind: CorpusWitnessKind\n    },\n",
            "    surfaces: [GitPrePushHook]\n  }\n"
        );
        let keys = super::commit_roster_witness_claim_keys_from_source(source);
        assert_eq!(
            keys,
            vec![
                "src/v2/test/claim/long/a_test.dag::ci_holds".to_string(),
            ],
            "only an executing surface admits; the coproduct declaration, a FalsifierCadenceJob-only \
             row (dead executor) and a pre-push-only row do not"
        );
    }

    #[test]
    fn executing_surfaces_mirror_enrollment_is_scheduled() {
        let content =
            std::fs::read_to_string(workspace_root().join(super::COMMIT_WORKFLOW_AUTHORITY_REL))
                .expect("read commit_workflow authority");
        let head = content
            .find("fn enrollment_is_scheduled(")
            .expect("enrollment_is_scheduled is declared in the authority");
        let body = &content[head..];
        let body = &body[..body
            .find("\n}\n")
            .expect("enrollment_is_scheduled body closes")];
        let mut authored: Vec<&str> = body
            .split("surface: ")
            .skip(1)
            .map(|rest| {
                rest.split(|c: char| !c.is_alphanumeric())
                    .next()
                    .unwrap_or("")
            })
            .collect();
        authored.sort_unstable();
        let mut mirrored: Vec<&str> = super::EXECUTING_COMMIT_SURFACES.to_vec();
        mirrored.sort_unstable();
        assert_eq!(
            authored, mirrored,
            "EXECUTING_COMMIT_SURFACES drifted from enrollment_is_scheduled"
        );
        assert!(!mirrored.contains(&"FalsifierCadenceJob"));
    }

    #[test]
    fn frozen_roster_monotonicity_refuses_an_unresolvable_baseline() {
        let ws = workspace_root();
        let err = super::collect_frozen_path_deferral_additions_for(
            &ws,
            &super::FreezeBaselineComparison::Direct {
                base: "refs/heads/no-such-baseline-for-freeze".to_string(),
                head: "HEAD".to_string(),
                kind: "PushBeforeBaseline".to_string(),
            },
        )
        .expect_err("an unresolvable baseline must refuse");
        assert!(err.contains("FreezeBaselineUnobservable"), "{err}");
    }

    struct FreezeRepo {
        dir: std::path::PathBuf,
    }

    impl Drop for FreezeRepo {
        fn drop(&mut self) {
            std::fs::remove_dir_all(&self.dir).ok();
        }
    }

    impl FreezeRepo {
        fn new(tag: &str) -> Self {
            let dir = std::env::temp_dir().join(format!(
                "gunbc-freeze-{tag}-{}-{}",
                std::process::id(),
                std::time::SystemTime::now()
                    .duration_since(std::time::UNIX_EPOCH)
                    .expect("clock")
                    .as_nanos()
            ));
            std::fs::create_dir_all(
                dir.join(super::WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL)
                    .parent()
                    .expect("roster parent"),
            )
            .expect("mkdir fixture");
            let repo = FreezeRepo { dir };
            repo.git(&["init", "--quiet", "--initial-branch", "main", "."]);
            repo.git(&["config", "user.email", "fixture@gunbc.invalid"]);
            repo.git(&["config", "user.name", "fixture"]);
            repo
        }

        fn git(&self, args: &[&str]) -> String {
            let out = std::process::Command::new("git")
                .args(args)
                .current_dir(&self.dir)
                .output()
                .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
            assert!(
                out.status.success(),
                "git {args:?}: {}",
                String::from_utf8_lossy(&out.stderr)
            );
            String::from_utf8_lossy(&out.stdout).trim().to_string()
        }

        fn write_roster(&self, rows: &[&str]) {
            let body: String = rows
                .iter()
                .map(|r| {
                    format!(
                        "  FrozenPathDeferral {{ entry: \"{r}_test.dag\", functions: \
                         [\"{r}_holds\"] }},\n"
                    )
                })
                .collect();
            std::fs::write(
                self.dir.join(super::WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL),
                format!(
                    "module gunbc.witness.witness_deferral_freeze\n\n\
                     data frozen_path_deferrals: List<FrozenPathDeferral> = [\n{body}]\n"
                ),
            )
            .expect("write roster");
        }

        fn commit(&self, message: &str) -> String {
            self.git(&["add", "-A"]);
            self.git(&["commit", "--quiet", "--allow-empty", "-m", message]);
            self.git(&["rev-parse", "HEAD"])
        }

        fn direct(&self, base: &str, head: &str) -> super::FreezeBaselineComparison {
            super::FreezeBaselineComparison::Direct {
                base: base.to_string(),
                head: head.to_string(),
                kind: "PushBeforeBaseline".to_string(),
            }
        }

        fn merge_base(&self, base: &str, head: &str) -> super::FreezeBaselineComparison {
            super::FreezeBaselineComparison::MergeBase {
                base: base.to_string(),
                head: head.to_string(),
                kind: "MergeTargetBaseline".to_string(),
            }
        }

        fn collect(
            &self,
            comparison: &super::FreezeBaselineComparison,
        ) -> Result<Vec<String>, String> {
            super::collect_frozen_path_deferral_additions_for(&self.dir, comparison)
        }
    }

    #[test]
    fn frozen_roster_non_fast_forward_push_refuses_reintroduced_row() {
        let repo = FreezeRepo::new("force-push");
        repo.write_roster(&["reintroduced"]);
        let ancestor = repo.commit("A: row present");

        repo.write_roster(&[]);
        let before = repo.commit("B: push before — row removed");

        repo.git(&["checkout", "--quiet", "-b", "rewritten", &ancestor]);
        repo.write_roster(&["reintroduced"]);
        let head = repo.commit("H: rewritten push reintroduces the row");

        assert_eq!(
            repo.git(&["merge-base", &before, &head]),
            ancestor,
            "the fixture must actually be non-fast-forward: before is not an ancestor of head"
        );

        let additions = repo
            .collect(&repo.direct(&before, "HEAD"))
            .expect("readable");
        assert_eq!(
            additions,
            vec!["reintroduced_test.dag::reintroduced_holds".to_string()],
            "a two-dot push comparison must read the EXACT before SHA; reading the common ancestor \
             instead passes a genuinely reintroduced frozen row"
        );
        super::refuse_frozen_path_deferral_additions(&additions)
            .expect_err("reintroduced growth must refuse");

        assert!(
            repo.collect(&repo.merge_base(&before, "HEAD"))
                .expect("readable")
                .is_empty(),
            "this is the state the blanket merge-base rule produced — kept as the executed contrast"
        );
    }

    #[test]
    fn frozen_roster_unrelated_history_refuses_only_under_merge_base_mode() {
        let repo = FreezeRepo::new("unrelated");
        repo.write_roster(&["only_on_main"]);
        repo.commit("main root");

        repo.git(&["checkout", "--quiet", "--orphan", "orphan"]);
        repo.write_roster(&["only_on_the_orphan"]);
        let orphan_root = repo.commit("orphan root");
        repo.git(&["checkout", "--quiet", "main"]);
        assert!(
            std::process::Command::new("git")
                .args(["merge-base", &orphan_root, "HEAD"])
                .current_dir(&repo.dir)
                .output()
                .expect("git merge-base")
                .stdout
                .is_empty(),
            "the fixture must actually be two unrelated histories"
        );

        let err = repo
            .collect(&repo.merge_base(&orphan_root, "HEAD"))
            .expect_err("merge-base mode has no departure point here and must refuse");
        assert!(err.contains("FreezeBaselineUnrelatedHistory"), "{err}");

        let additions = repo
            .collect(&repo.direct(&orphan_root, "HEAD"))
            .expect("direct mode compares the endpoint trees and needs no common ancestor");
        assert_eq!(
            additions,
            vec!["only_on_main_test.dag::only_on_main_holds".to_string()],
            "direct mode must compare the exact endpoints rather than refusing"
        );
    }

    #[test]
    fn frozen_roster_confirmed_absence_is_the_freeze_introduction_arm() {
        let repo = FreezeRepo::new("introduction");
        std::fs::write(repo.dir.join("unrelated.txt"), "no roster yet\n").expect("write");
        let before_the_freeze = repo.commit("a commit with no roster at all");

        repo.write_roster(&["first_frozen_row"]);
        repo.commit("the change that introduces the freeze");

        assert!(
            repo.collect(&repo.direct(&before_the_freeze, "HEAD"))
                .expect("confirmed absence is readable")
                .is_empty(),
            "the introducing change has no baseline to shrink from and must pass"
        );

        let err = repo
            .collect(&repo.direct("0000000000000000000000000000000000000000", "HEAD"))
            .expect_err("an unresolvable baseline must refuse, never read as absence");
        assert!(err.contains("FreezeBaselineUnobservable"), "{err}");
    }

    #[test]
    fn frozen_roster_absent_baseline_still_refuses_a_mismatched_checkout() {
        let repo = FreezeRepo::new("absent-baseline-mismatched-head");
        std::fs::write(repo.dir.join("unrelated.txt"), "no roster yet\n").expect("write");
        let base_without_roster = repo.commit("B: baseline predating the freeze");

        repo.write_roster(&["introduced_here"]);
        let selected_head = repo.commit("H: the selected head introduces the roster");

        repo.write_roster(&["introduced_here", "added_later"]);
        repo.commit("C: the actual checkout, a different subject");

        assert!(
            !std::process::Command::new("git")
                .args([
                    "ls-tree",
                    "-z",
                    &base_without_roster,
                    "--",
                    super::WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL,
                ])
                .current_dir(&repo.dir)
                .output()
                .expect("git ls-tree")
                .stdout
                .iter()
                .any(|b| *b != 0),
            "the fixture's baseline must genuinely lack the roster, else the permitting arm is \
             never reached and this control proves nothing"
        );

        let err = repo
            .collect(&repo.direct(&base_without_roster, &selected_head))
            .expect_err(
                "an absent baseline must not permit while the checkout is a different subject",
            );
        assert!(err.contains("FreezeHeadEndpointMismatch"), "{err}");

        repo.git(&["checkout", "--quiet", &selected_head]);
        assert!(
            repo.collect(&repo.direct(&base_without_roster, &selected_head))
                .expect("confirmed absence at a coherent endpoint is readable")
                .is_empty(),
            "the introducing change must still pass when the checkout IS the selected head"
        );
    }

    #[test]
    fn frozen_roster_unreadable_baseline_blob_refuses_instead_of_reading_as_absence() {
        let repo = FreezeRepo::new("unreadable-blob");
        repo.write_roster(&["already_frozen"]);
        let baseline = repo.commit("baseline carrying the roster");
        repo.write_roster(&["already_frozen", "added_here"]);
        repo.commit("head adds a row");

        let blob = repo.git(&[
            "rev-parse",
            &format!(
                "{baseline}:{}",
                super::WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL
            ),
        ]);
        let object = repo
            .dir
            .join(".git/objects")
            .join(&blob[..2])
            .join(&blob[2..]);
        std::fs::remove_file(&object).expect("remove the baseline roster blob");

        assert!(
            std::process::Command::new("git")
                .args([
                    "ls-tree",
                    "-z",
                    &baseline,
                    "--",
                    super::WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL
                ])
                .current_dir(&repo.dir)
                .output()
                .expect("git ls-tree")
                .status
                .success(),
            "the fixture must still LIST the path at the baseline"
        );
        assert!(
            !std::process::Command::new("git")
                .args([
                    "show",
                    &format!(
                        "{baseline}:{}",
                        super::WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL
                    )
                ])
                .current_dir(&repo.dir)
                .output()
                .expect("git show")
                .status
                .success(),
            "the fixture must make the blob unreadable, else this control proves nothing"
        );

        let err = repo
            .collect(&repo.direct(&baseline, "HEAD"))
            .expect_err("an unreadable baseline roster is ignorance and must refuse");
        assert!(err.contains("FreezeBaselineUnobservable"), "{err}");
    }

    #[test]
    fn frozen_roster_refuses_when_the_checkout_is_not_the_selected_head() {
        let repo = FreezeRepo::new("endpoint-mismatch");
        repo.write_roster(&["row"]);
        let first = repo.commit("first");
        repo.write_roster(&["row"]);
        repo.commit("second — the checkout");

        let err = repo
            .collect(&repo.direct(&first, &first))
            .expect_err("a head that is not the checkout must refuse");
        assert!(err.contains("FreezeHeadEndpointMismatch"), "{err}");
    }

    #[test]
    fn stale_frozen_row_refusal_names_the_row_and_the_reason() {
        let err = super::refuse_stale_frozen_path_deferrals(&[(
            "src/v2/test/claim/long/departed_test.dag".to_string(),
            "departed_holds".to_string(),
            "entry file is absent",
        )])
        .expect_err("a stale freeze row must refuse");
        assert!(err.contains("StaleFrozenPathDeferral"));
        assert!(err.contains("departed_holds"));
        assert!(err.contains("entry file is absent"));
    }

    /// THE DERIVATION'S CEILING, MADE EXECUTABLE. `v2.std.effect_reach` classifies a closure as
    /// host-reading only when TWO INDEPENDENT EXISTENTIALS both hold somewhere in it: some module
    /// declares a repository path literal, AND some module contains a host-sink call shape. They
    /// are evaluated over the closure separately, so neither is a statement about the other — the
    /// conjunction is not reachability, and it is not a conservative bound in either direction.
    ///
    /// WHY THIS PAIR AND NOT A CORPUS COUNT. A count over the live tree is a fact about today's
    /// corpus and rots (gunbc.design_argument::fail_closed's oracle rule); this fixture authors both sides, so the red is a
    /// property of the derivation and survives any amount of corpus drift. The two entries differ
    /// by exactly one import edge whose only content is a path-literal row, and the read they
    /// perform is byte-identical — so the disagreement can only be the conjunction.
    ///
    /// WHAT IT DOES NOT CLAIM. This is not an argument that the derivation should be widened here:
    /// its own doc records under-approximation as a deliberate fail-open on the SKIP axis, where a
    /// missed live reader costs a skipped witness rather than a wrong answer. What the pair
    /// establishes is narrower and is the thing that was being assumed away: the derivation cannot
    /// stand in for the authored declaration. The DAG producer defaults undeclared
    /// entries to ReadsLiveTree in floor_discovery_resolve_entry_live_tree.
    #[test]
    fn effect_reach_conjunction_loses_a_closure_that_reads_with_no_path_literal() {
        let ws = workspace_root();
        let roots = vec![ws
            .join("dag/test/fixture/effect_reach_conjunction")
            .to_string_lossy()
            .into_owned()];
        let facts = super::build_module_graph_facts_live(&roots);
        let sink_only = "dag/test/fixture/effect_reach_conjunction/sink_only_entry.dag";
        let sink_and_path = "dag/test/fixture/effect_reach_conjunction/sink_and_path_entry.dag";
        assert!(
            super::effect_reach_derived_reads_live_tree_for_entry(sink_and_path, &facts),
            "positive control: a closure carrying BOTH terms must derive host-reading, or this \
             fixture is not reaching the derivation and the red below is meaningless"
        );
        assert!(
            !super::effect_reach_derived_reads_live_tree_for_entry(sink_only, &facts),
            "THE CEILING: a closure whose only host reach is a real `Filesystem.Read` derives \
             NOT-live because no module in it carries a repository path literal. This assertion \
             is expecting-red by construction — it flips the day the derivation stops conjoining \
             a storage fact with a reachability one, and at that point it becomes the regression \
             control for the repair rather than being deleted (gunbc.design_argument::guarantee_ladder (dissolution on climb))"
        );
    }

}

pub fn fnv1a64_digest_of_material(material: &str) -> String {
    let mut hash = 0xcbf29ce484222325u64;
    for byte in material.as_bytes() {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x100000001b3);
    }
    format!("fnv1a64:{hash:016x}")
}

#[cfg(test)]
mod module_graph_read_refusal_tests {
    use super::{
        build_import_adjacency, build_module_graph_facts_live, default_source_roots,
        ImportResolutionFactRaw, ModuleDeclarationFactRaw, ModuleGraphFactsLive,
    };
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("workspace root")
            .to_path_buf()
    }

    fn synthetic_facts(nodes: &[(&str, &str)], edges: &[(&str, &str)]) -> ModuleGraphFactsLive {
        let node_rows: Vec<ModuleDeclarationFactRaw> = nodes
            .iter()
            .map(|(module, path)| ModuleDeclarationFactRaw {
                module: module.to_string(),
                path: path.to_string(),
            })
            .collect();
        let declared_modules: std::collections::HashSet<&str> =
            nodes.iter().map(|(module, _)| *module).collect();
        let edge_rows: Vec<ImportResolutionFactRaw> = edges
            .iter()
            .map(|(path, target)| ImportResolutionFactRaw {
                path: path.to_string(),
                import_module: target.to_string(),
                target_declared: declared_modules.contains(*target),
            })
            .collect();
        let adjacency = build_import_adjacency(&edge_rows, &node_rows);
        let declared_paths: std::collections::HashSet<String> = node_rows
            .iter()
            .map(|n| super::workspace_relative_repo_path(&n.path))
            .collect();
        let path_to_module: super::HashMap<String, String> = node_rows
            .iter()
            .map(|n| {
                (
                    super::workspace_relative_repo_path(&n.path),
                    n.module.clone(),
                )
            })
            .collect();
        ModuleGraphFactsLive {
            build_id: super::next_facts_build_id(),
            nodes: node_rows,
            adjacency: adjacency.clone(),
            selection: std::rc::Rc::new(super::ReferenceSelectionTier::supplied(adjacency)),
            declared_paths,
            path_to_module,
            read_refusals: Vec::new(),
        }
    }

    #[test]
    fn unreadable_source_is_a_read_refusal_not_an_absence() {
        let scratch = workspace_root()
            .join("target")
            .join(format!("gunbc-unreadable-lens-{}", std::process::id()));
        let pool_dir = scratch.join("pool");
        let lens_dir = scratch.join("lens");
        std::fs::create_dir_all(&pool_dir).expect("scratch pool dir");
        std::fs::create_dir_all(&lens_dir).expect("scratch lens dir");
        std::fs::write(
            pool_dir.join("pool_probe.dag"),
            "module v2.lens.pool_probe\n\ndata marker: String = \"x\"\n",
        )
        .expect("write pool module");
        std::fs::write(
            lens_dir.join("good.dag"),
            "module v2.lens.good_probe\n\ndata marker: String = \"x\"\n",
        )
        .expect("write good lens");
        std::fs::write(lens_dir.join("bad_lens.dag"), [0xFFu8, 0xFE, 0x00, 0xC0])
            .expect("write unreadable lens");
        let pool_root = pool_dir.to_string_lossy().into_owned();
        let lens_root = lens_dir.to_string_lossy().into_owned();
        let observation =
            super::import_resolution_facts_with_observation(&[pool_root], &[lens_root], &[]);
        std::fs::remove_dir_all(&scratch).ok();
        let observed_bad = observation
            .observed_paths
            .iter()
            .any(|p| p.ends_with("lens/bad_lens.dag"));
        assert!(
            observed_bad,
            "the unreadable file must be in the source inventory (observed_paths)"
        );
        let refusal = observation
            .read_refusals
            .iter()
            .find(|(p, _)| p.ends_with("lens/bad_lens.dag"));
        assert!(
            refusal.is_some(),
            "the unreadable file must surface as a typed, located read refusal; got {:?}",
            observation.read_refusals
        );
        assert!(
            !observation
                .facts
                .iter()
                .any(|f| f.path.ends_with("bad_lens.dag")),
            "no facts may be fabricated for an unreadable file"
        );
        let mut facts = synthetic_facts(&[("v2.lens.good_probe", "target/x/good.dag")], &[]);
        facts.read_refusals = observation.read_refusals;
        let err = super::refuse_on_module_graph_read_refusals(&facts)
            .expect_err("the facts build must refuse while a path is unreadable");
        assert!(
            err.contains("bad_lens.dag"),
            "refusal must locate the unreadable path: {err}"
        );
    }
}

#[cfg(test)]
mod construction_authority_graph_tests {
    use super::{
        construction_authority_graph_unresolved, construction_authority_unresolved,
        wall_now_authority_refs,
    };
    use std::collections::HashMap;
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("workspace root")
            .to_path_buf()
    }

    #[test]
    fn dangling_authority_is_detected() {
        let mut module_to_content: HashMap<String, String> = HashMap::new();
        module_to_content.insert(
            "v2.std.node".to_string(),
            "module v2.std.node\ntype NodeKind\n  = TypeNode { connective: Connective }\n"
                .to_string(),
        );

        let real = vec![(
            "src/v2/lens/cost.dag".to_string(),
            "v2.std.node".to_string(),
            "NodeKind".to_string(),
        )];
        assert!(
            construction_authority_unresolved(&module_to_content, &real).is_empty(),
            "a real authority (v2.std.node.NodeKind) must resolve"
        );

        let dangling = vec![(
            "src/v2/lens/cost.dag".to_string(),
            "v2.std.node".to_string(),
            "NoSuchDecl".to_string(),
        )];
        assert_eq!(
            construction_authority_unresolved(&module_to_content, &dangling).len(),
            1,
            "a dangling decl_name must be flagged unresolved"
        );

        let missing_module = vec![(
            "src/v2/lens/cost.dag".to_string(),
            "v2.absent.module".to_string(),
            "NodeKind".to_string(),
        )];
        assert_eq!(
            construction_authority_unresolved(&module_to_content, &missing_module).len(),
            1,
            "an authority whose module is absent must be flagged unresolved"
        );
    }

    #[test]
    fn wall_now_authority_refs_extraction() {
        let src = "  class: WallNow {\n    mechanism: SubstrateMandatoryTag,\n    authority: DeclarationRef { module_path: \"v2.std.node\", decl_name: \"NodeKind\", field: WholeDeclaration }\n  }\n";
        assert_eq!(
            wall_now_authority_refs(src),
            vec![("v2.std.node".to_string(), "NodeKind".to_string())]
        );
        let other = "  bind: DeclarationRef { module_path: \"x.y\", decl_name: \"Z\", field: WholeDeclaration }\n";
        assert!(wall_now_authority_refs(other).is_empty());
    }
}

#[cfg(test)]
mod workspace_entry_boundary_tests {
    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn workspace_entry_boundary_cwd_independence_positive_control() {
        let ws = super::process_workspace_root();
        let source_roots = vec![
            ws.join("src/v2").to_string_lossy().into_owned(),
            ws.join("dag").to_string_lossy().into_owned(),
        ];
        super::resolve_workspace_entry(
            &super::DemandAcquisition::for_entry(
                &source_roots,
                super::demand_acquire::CustomRootDuplicate::Refuse,
            )
            .unwrap(),
            super::FLOOR_DISCOVERY_PRODUCER_ENTRY,
        )
        .expect("typed workspace-relative entry must resolve independently of process cwd");
    }
}

#[cfg(test)]
mod moduleless_entry_skip_tests {
    use super::{extract_module_path, moduleless_dag_entry_paths};

    #[test]
    fn moduleless_dag_entry_paths_collects_fixture_like_fragments() {
        let entries = vec![
            (
                "/repo/src/v1/stage0/tests/fixtures/split.dag".to_string(),
                "data x: Int = 0\n".to_string(),
            ),
            (
                "/repo/src/v1/compile.dag".to_string(),
                "module v1.compile\n".to_string(),
            ),
        ];
        assert_eq!(
            moduleless_dag_entry_paths(&entries),
            vec!["/repo/src/v1/stage0/tests/fixtures/split.dag".to_string()]
        );
    }

    #[test]
    fn moduleless_dag_entry_paths_surfaces_real_source_without_module() {
        let entries = vec![(
            "/repo/src/v1/forgot_module.dag".to_string(),
            "data oops: Int = 0\n".to_string(),
        )];
        assert_eq!(
            moduleless_dag_entry_paths(&entries),
            vec!["/repo/src/v1/forgot_module.dag".to_string()]
        );
        assert!(extract_module_path(&entries[0].1).is_none());
    }
}

fn rel_path_for_layer_import(path: &Path) -> String {
    if path.is_relative() {
        return path.to_string_lossy().replace('\\', "/");
    }
    module_index_path_key(path)
}

const TOP_LEVEL_DECL_KEYWORDS: [&str; 8] = [
    "data ",
    "fn ",
    "func ",
    "type ",
    "service ",
    "const ",
    "pattern ",
    "resource ",
];

fn normalize_decl_body(source: &str) -> String {
    source
        .lines()
        .map(|line| line.split("//").next().unwrap_or(line).trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

fn decl_body_hash(body: &str) -> String {
    crate::v1_rt::atom_identity_hash(normalize_decl_body(body))
}

pub fn extract_top_level_decls(content: &str) -> Vec<(String, String)> {
    let lines: Vec<&str> = content.lines().collect();
    let mut out = Vec::new();
    let mut i = 0;
    while i < lines.len() {
        let line = lines[i];
        if line.starts_with("test ") {
            i += 1;
            continue;
        }
        let Some(kw) = TOP_LEVEL_DECL_KEYWORDS
            .iter()
            .find(|kw| line.starts_with(*kw))
        else {
            i += 1;
            continue;
        };
        let rest = &line[kw.len()..];
        let name: String = rest
            .chars()
            .take_while(|c| c.is_ascii_alphanumeric() || *c == '_')
            .collect();
        if name.is_empty() {
            i += 1;
            continue;
        }
        let mut body = String::new();
        body.push_str(line);
        body.push('\n');
        i += 1;
        let mut depth = brace_delta(line);
        while i < lines.len() {
            let next = lines[i];
            if depth <= 0
                && TOP_LEVEL_DECL_KEYWORDS
                    .iter()
                    .any(|kw| next.starts_with(kw))
                && !next.starts_with("test ")
            {
                break;
            }
            body.push_str(next);
            body.push('\n');
            depth += brace_delta(next);
            i += 1;
        }
        out.push((name, decl_body_hash(&body)));
    }
    out
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ImportResolutionFactRaw {
    pub path: String,
    pub import_module: String,
    pub target_declared: bool,
}

#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct ModuleDeclarationFactRaw {
    pub module: String,
    pub path: String,
}

fn is_excluded_import_path(rel: &str, exclude_substrings: &[String]) -> bool {
    exclude_substrings.iter().any(|s| rel.contains(s.as_str()))
}

/// The import-facts walk plus what it OBSERVED: every in-scope `.dag` path the walk
/// saw on disk, and every path whose content read refused. The skip arm on an
/// unreadable file used to be silent (`Err(_) => continue`), which made a vanished
/// module indistinguishable from an absent one — the fail-open undercount the facts
/// consumers must refuse on (operator review 2026-07-28, PR #7384). One walk,
/// projected two ways: `import_resolution_facts` stays the thin fact projection.
pub(crate) struct ImportResolutionObservation {
    pub(crate) facts: Vec<ImportResolutionFactRaw>,
    pub(crate) observed_paths: HashSet<String>,
    pub(crate) read_refusals: Vec<(String, String)>,
}

pub fn dependency_resolution_facts(
    pool_roots: &[String],
    importer_roots: &[String],
    exclude_substrings: &[String],
) -> Vec<ImportResolutionFactRaw> {
    let reference_edges = reference_edges_as_import_facts(
        &reference_resolution_facts(pool_roots, importer_roots, exclude_substrings),
        /* strict */ true,
    );
    let import_edges = import_resolution_facts(pool_roots, importer_roots, exclude_substrings);
    union_dedup_import_facts_reference_first(reference_edges, import_edges)
}

pub enum DependencyAcquisition {
    Complete(Vec<ImportResolutionFactRaw>),
    Refused {
        stage: String,
        location: String,
        cause: String,
    },
}

pub fn dependency_resolution_facts_accounted(
    pool_roots: &[String],
    importer_roots: &[String],
    exclude_substrings: &[String],
) -> DependencyAcquisition {
    let refused = |stage: &str, location: String, cause: String| DependencyAcquisition::Refused {
        stage: stage.to_string(),
        location,
        cause,
    };
    let reference_edges =
        reference_resolution_facts(pool_roots, importer_roots, exclude_substrings);
    if let Some(r) =
        reference_accounting_refusals(pool_roots, importer_roots, exclude_substrings).first()
    {
        return refused("reference_accounting", r.path.clone(), r.cause.clone());
    }
    let index = match entry_resolve::try_build_module_path_index(&entry_resolve::pool_roots_abs(
        pool_roots,
    )) {
        Ok(index) => index,
        Err(refusals) => {
            let first = refusals
                .first()
                .unwrap_or_else(|| unreachable!("nonempty refusal set"));
            let location = match first {
                ModuleIndexRefusal::Unparseable(_) => first.rendered(),
                ModuleIndexRefusal::HeaderAbsent { path }
                | ModuleIndexRefusal::Unreadable { path, .. }
                | ModuleIndexRefusal::RootUnreadable { path, .. }
                | ModuleIndexRefusal::DirectoryNamedDag { path }
                | ModuleIndexRefusal::ModuleCollision { path, .. } => path.clone(),
            };
            return refused("module_index", location, first.rendered());
        }
    };
    let declared: HashSet<String> = index.into_iter().map(|(module, _path)| module).collect();
    let imports =
        entry_resolve::import_resolution_facts_walk(&declared, importer_roots, exclude_substrings);
    if let Some((path, cause)) = imports.read_refusals.first() {
        return refused("import_walk", path.clone(), cause.clone());
    }
    DependencyAcquisition::Complete(union_dedup_import_facts_reference_first(
        reference_edges_as_import_facts(&reference_edges, /* strict */ true),
        imports.facts,
    ))
}

#[cfg(test)]
mod dependency_acquisition_tests {
    use super::*;

    fn fixture_root(tag: &str) -> std::path::PathBuf {
        super::process_workspace_root()
            .join("target")
            .join(format!("gunbc-acct-{tag}-{}", std::process::id()))
    }

    fn write(root: &std::path::Path, rel: &str, content: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).expect("mkdir");
        std::fs::write(&p, content).expect("write dag");
    }

    #[test]
    fn a_poisoned_pool_directory_refuses_the_accounted_builder_rather_than_killing_it() {
        let root = fixture_root("poisoned_roster");
        let _ = std::fs::remove_dir_all(&root);
        write(&root, "dag/std/types.dag", "module std.types\n");
        write(
            &root,
            "dag/gunbc/rung_drop/roster.dag",
            "module gunbc.rung_drop.roster\n",
        );
        let pool = vec![root.to_string_lossy().into_owned()];
        let acquisition = dependency_resolution_facts_accounted(&pool, &pool, &[]);
        match acquisition {
            DependencyAcquisition::Refused {
                stage,
                location: _,
                cause,
            } => {
                assert_eq!(stage, "reference_accounting");
                assert!(
                    cause.contains("reserved derived-roster module identity"),
                    "the refusal must carry the roster law's own words, got: {cause}"
                );
            }
            DependencyAcquisition::Complete(rows) => panic!(
                "a poisoned pool must never answer as a complete census ({} rows)",
                rows.len()
            ),
        }
        let _ = std::fs::remove_dir_all(&root);
    }
}

pub fn dependency_resolution_facts_at(
    pool_roots: &[String],
    importer_path: &str,
    exclude_substrings: &[String],
) -> Vec<ImportResolutionFactRaw> {
    if is_excluded_import_path(importer_path, exclude_substrings) {
        return Vec::new();
    }
    let abs_pool_roots = pool_roots_abs(pool_roots);
    let file = process_workspace_root().join(importer_path);
    if !abs_pool_roots
        .iter()
        .any(|root| file.starts_with(Path::new(root)))
    {
        return Vec::new();
    }
    let Ok(content) = std::fs::read_to_string(&file) else {
        return Vec::new();
    };
    let import_edges = entry_resolve::import_facts_for_file(importer_path, &content, |module| {
        keyed_module_lookup::keyed_module_path(&abs_pool_roots, module).is_some()
    });
    let reference_edges = match entry_resolve::reference_edges_for_file_on_demand(
        importer_path,
        Some(&content),
        || entry_resolve::reference_pool_names(pool_roots),
    ) {
        entry_resolve::FileReferenceEdges::Edges(edges) => {
            reference_edges_as_import_facts(&edges, /* strict */ true)
        }
        entry_resolve::FileReferenceEdges::Unaccounted(_) => Vec::new(),
    };
    union_dedup_import_facts_reference_first(reference_edges, import_edges)
}

pub(crate) fn program_source_closure(
    entry_path: &str,
    pool_roots: &[String],
    exclude_substrings: &[String],
) -> Vec<String> {
    let abs_pool_roots = entry_resolve::pool_roots_abs(pool_roots);
    let mut reached: Vec<String> = Vec::new();
    let mut seen: HashSet<String> = HashSet::new();
    let mut queue: VecDeque<String> = VecDeque::new();
    seen.insert(entry_path.to_string());
    reached.push(entry_path.to_string());
    queue.push_back(entry_path.to_string());
    while let Some(importer) = queue.pop_front() {
        for fact in dependency_resolution_facts_at(pool_roots, &importer, exclude_substrings) {
            if let Some(target_path) =
                keyed_module_lookup::keyed_module_path(&abs_pool_roots, &fact.import_module)
            {
                if seen.insert(target_path.clone()) {
                    reached.push(target_path.clone());
                    queue.push_back(target_path);
                }
            }
        }
    }
    reached
}

pub(crate) fn union_dedup_import_facts_reference_first(
    reference_edges: Vec<ImportResolutionFactRaw>,
    import_edges: Vec<ImportResolutionFactRaw>,
) -> Vec<ImportResolutionFactRaw> {
    let mut seen: HashSet<(String, String, bool)> =
        HashSet::with_capacity(reference_edges.len() + import_edges.len());
    let mut out: Vec<ImportResolutionFactRaw> =
        Vec::with_capacity(reference_edges.len() + import_edges.len());
    for fact in reference_edges.into_iter().chain(import_edges.into_iter()) {
        let key = (
            fact.path.clone(),
            fact.import_module.clone(),
            fact.target_declared,
        );
        if seen.insert(key) {
            out.push(fact);
        }
    }
    out
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RefEdgeResolution {
    Qualified,
    UniqueBare,
    AmbiguousBare,
}

impl RefEdgeResolution {
    fn rank(self) -> u8 {
        match self {
            RefEdgeResolution::Qualified => 2,
            RefEdgeResolution::UniqueBare => 1,
            RefEdgeResolution::AmbiguousBare => 0,
        }
    }
}

#[derive(Clone)]
pub struct ReferenceEdgeRaw {
    pub path: String,
    pub target_module: String,
    pub resolution: RefEdgeResolution,
}

fn collect_module_decl_names(module: &Rc<crate::v1_std_core::Node>) -> Vec<String> {
    use crate::v1_compiler_emit_core_support::is_type_def_item;
    use crate::v1_std_core::Connective;
    let mut names = Vec::new();
    for item in module.children.iter() {
        if !item.name.is_empty() {
            names.push(item.name.clone());
        }
        if is_type_def_item(item.clone()) && item.connective == Connective::Disj {
            for variant in item.children.iter() {
                if !variant.name.is_empty() {
                    names.push(variant.name.clone());
                }
            }
        }
    }
    names
}

fn module_self_bound_names(module: &Rc<crate::v1_std_core::Node>) -> BTreeSet<String> {
    use crate::v1_std_core::ParsedModuleItemKind;
    let mut out: BTreeSet<String> = collect_module_decl_names(module).into_iter().collect();
    for item in module.children.iter() {
        let type_params = match item.module_item_kind {
            ParsedModuleItemKind::ModuleItemTypeDeclaration => item.params.clone(),
            ParsedModuleItemKind::ModuleItemFunction => {
                crate::v1_compiler_emit_rust::function_type_params(item.params.clone())
            }
            _ => continue,
        };
        out.extend(
            type_params
                .iter()
                .filter(|p| !p.name.is_empty())
                .map(|p| p.name.clone()),
        );
    }
    out
}

pub(crate) fn is_substrate_vocabulary(name: &str) -> bool {
    crate::std_types::kernel_type_set().contains_key(name)
        || crate::std_types::container_type_arity().contains_key(name)
}

fn ref_field_chain_head(
    node: &Rc<crate::v1_std_core::Node>,
) -> Option<Rc<crate::v1_std_core::Node>> {
    use crate::v1_std_core::ExprData;
    let mut cur = node.children.get(0).cloned()?;
    loop {
        match &*cur.expr_data {
            ExprData::ExprFieldAccess { .. } => cur = cur.children.get(0).cloned()?,
            ExprData::ExprVar { .. } => return Some(cur),
            _ => return None,
        }
    }
}

fn ref_field_chain(node: &Rc<crate::v1_std_core::Node>) -> Option<Vec<String>> {
    use crate::v1_std_core::ExprData;
    let mut segs: Vec<String> = vec![node.name.clone()];
    let mut cur = node.children.get(0).cloned()?;
    loop {
        match &*cur.expr_data {
            ExprData::ExprFieldAccess { .. } => {
                segs.push(cur.name.clone());
                cur = cur.children.get(0).cloned()?;
            }
            ExprData::ExprVar { .. } => {
                segs.push(cur.name.clone());
                break;
            }
            _ => return None,
        }
    }
    segs.reverse();
    if segs.iter().any(|s| s.is_empty()) {
        return None;
    }
    Some(segs)
}

fn collect_type_ref_names_positioned(
    node: &Rc<crate::v1_std_core::Node>,
    bare: &mut std::collections::HashSet<String>,
    classify: &mut ExprVarClassification<'_>,
) {
    let mut names = std::collections::HashSet::new();
    collect_type_ref_names(node, &mut names);
    classify
        .bare_positions
        .undotted
        .extend(names.iter().cloned());
    classify
        .bare_positions
        .non_call
        .extend(names.iter().cloned());
    bare.extend(names);
}

fn collect_type_ref_names(
    node: &Rc<crate::v1_std_core::Node>,
    bare: &mut std::collections::HashSet<String>,
) {
    if !node.name.is_empty() {
        bare.insert(node.name.clone());
    }
    for c in node.children.iter() {
        collect_type_ref_names(c, bare);
    }
    for p in node.params.iter() {
        collect_type_ref_names(p, bare);
    }
    if let Some(t) = &node.type_annotation {
        collect_type_ref_names(t, bare);
    }
}

fn collect_node_refs(
    node: &Rc<crate::v1_std_core::Node>,
    bare: &mut std::collections::HashSet<String>,
    chains: &mut Vec<Vec<String>>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    classify: &mut ExprVarClassification<'_>,
) {
    let mut bound: Vec<(String, ExprVarClass)> = Vec::new();
    collect_node_refs_inner(
        node,
        bare,
        chains,
        false,
        false,
        &mut bound,
        source_indices,
        classify,
    );
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ExprVarClass {
    BoundByParameter,
    BoundByLet,
    BoundByMatchPattern,
    BoundByForEach,
    DeclaredInThisModule,
    DeclaredElsewhere,
    QualifiedChainHead,
    NamesNothingKnown,
}

struct ExprVarClassification<'a> {
    occurrences: usize,
    free_reference_edges: usize,
    bound_occurrences_suppressed: usize,
    chain_head_occurrences: usize,
    refusals: Vec<String>,
    decl_index: Option<&'a HashMap<String, std::collections::BTreeSet<String>>>,
    module_exists: Option<&'a mut dyn FnMut(&str) -> bool>,
    module_path_heads: std::collections::HashSet<*const crate::v1_std_core::Node>,
    dotted_head_nodes: std::collections::HashSet<*const crate::v1_std_core::Node>,
    tally: &'a mut BTreeMap<ExprVarClass, usize>,
    unclassified: &'a mut Vec<String>,
    module: String,
    value_refs: std::collections::BTreeSet<String>,
    bare_positions: BarePositions,
}

#[derive(Default)]
pub(crate) struct BarePositions {
    pub(crate) undotted: BTreeSet<String>,
    pub(crate) dotted_heads: BTreeSet<String>,
    pub(crate) callees: BTreeSet<String>,
    pub(crate) non_call: BTreeSet<String>,
    pub(crate) method_chains: Vec<Vec<String>>,
    pub(crate) free_chains: Vec<Vec<String>>,
}

impl ExprVarClassification<'_> {
    fn refuse_binder(&mut self, construct: &str, detail: &str) {
        self.refusals.push(format!(
            "{}: unsupported binder syntax {construct} ({detail})",
            self.module
        ));
    }

    fn classify(
        &mut self,
        name: &str,
        bound_as: Option<ExprVarClass>,
        chain_head: bool,
        module_path_head: bool,
    ) -> bool {
        self.occurrences += 1;
        let head_is_undeclared = chain_head
            && bound_as.is_none()
            && (module_path_head
                || self
                    .decl_index
                    .map(|index| !index.contains_key(name))
                    .unwrap_or(false));
        if head_is_undeclared {
            *self
                .tally
                .entry(ExprVarClass::QualifiedChainHead)
                .or_insert(0) += 1;
            self.chain_head_occurrences += 1;
            return false;
        }
        let Some(decl_index) = self.decl_index else {
            let class = bound_as.unwrap_or(ExprVarClass::DeclaredElsewhere);
            *self.tally.entry(class).or_insert(0) += 1;
            if bound_as.is_none() {
                self.free_reference_edges += 1;
                return true;
            }
            self.bound_occurrences_suppressed += 1;
            return false;
        };
        let class = match bound_as {
            Some(bound) => bound,
            None => match decl_index.get(name) {
                Some(mods) if mods.contains(&self.module) => ExprVarClass::DeclaredInThisModule,
                Some(_) => ExprVarClass::DeclaredElsewhere,
                None => {
                    self.unclassified.push(format!("{}::{name}", self.module));
                    ExprVarClass::NamesNothingKnown
                }
            },
        };
        *self.tally.entry(class).or_insert(0) += 1;
        let is_edge = matches!(
            class,
            ExprVarClass::DeclaredInThisModule | ExprVarClass::DeclaredElsewhere
        );
        match class {
            ExprVarClass::BoundByParameter
            | ExprVarClass::BoundByLet
            | ExprVarClass::BoundByMatchPattern
            | ExprVarClass::BoundByForEach => self.bound_occurrences_suppressed += 1,
            ExprVarClass::DeclaredInThisModule | ExprVarClass::DeclaredElsewhere => {
                self.free_reference_edges += 1
            }
            ExprVarClass::NamesNothingKnown => {}
            ExprVarClass::QualifiedChainHead => {}
        }
        is_edge
    }

    fn reconciles(&self) -> bool {
        let names_nothing_known = self
            .tally
            .get(&ExprVarClass::NamesNothingKnown)
            .copied()
            .unwrap_or(0);
        self.occurrences
            == self.free_reference_edges
                + self.bound_occurrences_suppressed
                + self.chain_head_occurrences
                + names_nothing_known
    }
}

fn binder_names_of(
    node: &Rc<crate::v1_std_core::Node>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    classify: &mut ExprVarClassification<'_>,
) -> Vec<(String, ExprVarClass)> {
    use crate::v1_std_core::{ExprData, MatchPattern};
    let mut out: Vec<(String, ExprVarClass)> = Vec::new();
    for p in node.params.iter() {
        if p.name.is_empty() {
            classify.refuse_binder("parameter", "declared parameter carries no name");
            continue;
        }
        out.push((p.name.clone(), ExprVarClass::BoundByParameter));
    }
    if matches!(&*node.expr_data, ExprData::ExprLambda) {
        for n in node.children.iter().skip(1) {
            let name = authored_name_at(source_indices.clone(), n.clone());
            if name.is_empty() {
                classify.refuse_binder(
                    "lambda parameter",
                    "no authored name recoverable from its span",
                );
                continue;
            }
            out.push((name, ExprVarClass::BoundByParameter));
        }
    }
    if let Some(mp) = &node.match_pattern {
        pattern_binder_names(mp.clone(), classify, &mut out);
    }
    out
}

fn pattern_binder_names(
    pattern: Rc<MatchPattern>,
    classify: &mut ExprVarClassification<'_>,
    out: &mut Vec<(String, ExprVarClass)>,
) {
    match &*pattern {
        MatchPattern::Bind { declaration } => {
            if declaration.name.is_empty() {
                classify.refuse_binder("match binding pattern", "binding carries no name");
            } else {
                out.push((declaration.name.clone(), ExprVarClass::BoundByMatchPattern));
            }
        }
        MatchPattern::VariantPattern { field_bindings, .. } => {
            for fb in field_bindings.iter() {
                match &fb.match_pattern {
                    Some(nested) => pattern_binder_names(nested.clone(), classify, out),
                    None => classify.refuse_binder(
                        "variant field binding",
                        "field binding node carries no nested pattern",
                    ),
                }
            }
        }
        MatchPattern::LitPattern { .. } | MatchPattern::Wildcard => {}
    }
}

#[allow(clippy::too_many_arguments)]
fn collect_node_refs_inner(
    node: &Rc<crate::v1_std_core::Node>,
    bare: &mut std::collections::HashSet<String>,
    chains: &mut Vec<Vec<String>>,
    skip_bare_name: bool,
    chain_receiver: bool,
    bound: &mut Vec<(String, ExprVarClass)>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    classify: &mut ExprVarClassification<'_>,
) {
    use crate::v1_std_core::{ExprData, MatchPattern};
    let mut receiver_spine = false;
    if let ExprData::ExprFieldAccess { .. } = &*node.expr_data {
        if let Some(chain) = ref_field_chain(node) {
            if let Some(exists) = classify.module_exists.as_deref_mut() {
                if longest_declared_module_prefix(&chain, exists).is_some() {
                    if let Some(head) = ref_field_chain_head(node) {
                        classify.module_path_heads.insert(Rc::as_ptr(&head));
                    }
                }
            }
            if let Some(head) = ref_field_chain_head(node) {
                classify.dotted_head_nodes.insert(Rc::as_ptr(&head));
            }
            if !chain_receiver {
                if !bound.iter().any(|(n, _)| n == &chain[0]) {
                    classify.bare_positions.free_chains.push(chain.clone());
                }
                chains.push(chain);
            }
            receiver_spine = true;
        }
    }
    if let ExprData::ExprMethodCall { .. } = &*node.expr_data {
        if let Some(chain) = ref_field_chain(node) {
            if !bound.iter().any(|(n, _)| n == &chain[0]) {
                classify.bare_positions.free_chains.push(chain.clone());
            }
            classify.bare_positions.method_chains.push(chain);
        }
        if let Some(receiver) = node.children.get(0) {
            if let ExprData::ExprVar { .. } = &*receiver.expr_data {
                classify.dotted_head_nodes.insert(Rc::as_ptr(receiver));
            }
        }
    }
    let introduced = binder_names_of(node, source_indices, classify);
    let restore_to = bound.len();
    bound.extend(introduced);
    if !skip_bare_name {
        match &*node.expr_data {
            ExprData::ExprVar { .. } => {
                if !node.name.is_empty() {
                    let bound_as = bound
                        .iter()
                        .rev()
                        .find(|(n, _)| n == &node.name)
                        .map(|(_, class)| *class);
                    let module_path_head =
                        chain_receiver && classify.module_path_heads.contains(&Rc::as_ptr(node));
                    if classify.classify(&node.name, bound_as, chain_receiver, module_path_head) {
                        bare.insert(node.name.clone());
                        let dotted_head = classify.dotted_head_nodes.contains(&Rc::as_ptr(node));
                        let positions = &mut classify.bare_positions;
                        if dotted_head {
                            positions.dotted_heads.insert(node.name.clone());
                        } else {
                            positions.undotted.insert(node.name.clone());
                        }
                        positions.non_call.insert(node.name.clone());
                        classify.value_refs.insert(node.name.clone());
                    }
                }
            }
            ExprData::ExprCall { .. } => {
                if !node.name.is_empty() {
                    let bound_as = bound.iter().rev().find(|(n, _)| n == &node.name);
                    if bound_as.is_none() {
                        bare.insert(node.name.clone());
                        classify.value_refs.insert(node.name.clone());
                        let positions = &mut classify.bare_positions;
                        positions.undotted.insert(node.name.clone());
                        positions.callees.insert(node.name.clone());
                    }
                }
            }
            ExprData::ExprRecordLit { .. } => {
                if !node.name.is_empty() {
                    bare.insert(node.name.clone());
                    classify.bare_positions.undotted.insert(node.name.clone());
                    classify.bare_positions.non_call.insert(node.name.clone());
                }
                for c in node.children.iter() {
                    collect_node_refs_inner(
                        c,
                        bare,
                        chains,
                        true,
                        false,
                        bound,
                        source_indices,
                        classify,
                    );
                }
                for pr in node.properties.iter() {
                    collect_node_refs_inner(
                        pr,
                        bare,
                        chains,
                        true,
                        false,
                        bound,
                        source_indices,
                        classify,
                    );
                }
                bound.truncate(restore_to);
                return;
            }
            _ => {}
        }
        if let Some(mp) = &node.match_pattern {
            if let MatchPattern::VariantPattern { name, .. } = &**mp {
                if !name.is_empty() {
                    bare.insert(name.clone());
                    classify.bare_positions.undotted.insert(name.clone());
                    classify.bare_positions.non_call.insert(name.clone());
                }
            }
        }
    }
    let foreach_variable = matches!(&*node.expr_data, ExprData::ExprForEach)
        .then(|| crate::v1_std_core::foreach_variable_at(node.clone(), source_indices.clone()));
    let siblings_restore_to = bound.len();
    for (idx, c) in node.children.iter().enumerate() {
        let child_is_receiver = receiver_spine && idx == 0;
        collect_node_refs_inner(
            c,
            bare,
            chains,
            false,
            child_is_receiver,
            bound,
            source_indices,
            classify,
        );
        if matches!(&*c.expr_data, ExprData::ExprLet) {
            if c.name.is_empty() {
                classify.refuse_binder("let binding", "binding carries no name");
            } else {
                bound.push((c.name.clone(), ExprVarClass::BoundByLet));
            }
        }
        if let (0, Some(variable)) = (idx, &foreach_variable) {
            if variable.is_empty() {
                classify.refuse_binder("for binding", "no authored name recoverable from its span");
            } else {
                bound.push((variable.clone(), ExprVarClass::BoundByForEach));
            }
        }
    }
    bound.truncate(siblings_restore_to);
    for p in node.params.iter() {
        if let Some(t) = &p.type_annotation {
            collect_type_ref_names_positioned(t, bare, classify);
        }
        if let Some(default) = crate::v1_std_core::param_node_default_value(p.clone()) {
            let mut module_scope: Vec<(String, ExprVarClass)> = Vec::new();
            collect_node_refs_inner(
                &default,
                bare,
                chains,
                false,
                false,
                &mut module_scope,
                source_indices,
                classify,
            );
        }
    }
    if let Some(b) = &node.body {
        collect_node_refs_inner(
            b,
            bare,
            chains,
            false,
            false,
            bound,
            source_indices,
            classify,
        );
    }
    if let Some(t) = &node.type_annotation {
        collect_type_ref_names_positioned(t, bare, classify);
    }
    for u in node.uses.iter() {
        collect_node_refs_inner(
            u,
            bare,
            chains,
            false,
            false,
            bound,
            source_indices,
            classify,
        );
    }
    for pr in node.properties.iter() {
        collect_node_refs_inner(
            pr,
            bare,
            chains,
            false,
            false,
            bound,
            source_indices,
            classify,
        );
    }
    if let Some(tr) = &node.transport {
        collect_node_refs_inner(
            tr,
            bare,
            chains,
            false,
            false,
            bound,
            source_indices,
            classify,
        );
    }
    bound.truncate(restore_to);
}

fn on_chain_declarers<'a>(
    referencing_module: &str,
    declarers: impl IntoIterator<Item = &'a String>,
) -> Vec<&'a String> {
    let mut out: Vec<&'a String> = declarers
        .into_iter()
        .filter(|m| {
            crate::v1_compiler_infer_env::type_ref_module_path_is_containment_prefix(
                (*m).clone(),
                referencing_module.to_string(),
            )
        })
        .collect();
    out.sort();
    out
}

enum ImportlessBarePick<'a> {
    Unique(&'a String),
    Ambiguous(Vec<&'a String>),
    None,
}

fn pick_importless_bare<'a>(
    referencing_module: &str,
    mods: &'a std::collections::BTreeSet<String>,
) -> ImportlessBarePick<'a> {
    let on_chain = on_chain_declarers(referencing_module, mods.iter());
    match on_chain.len() {
        1 => ImportlessBarePick::Unique(on_chain[0]),
        n if n > 1 => ImportlessBarePick::Ambiguous(on_chain),
        _ => ImportlessBarePick::None,
    }
}

fn longest_declared_module_prefix(
    chain: &[String],
    mut module_exists: impl FnMut(&str) -> bool,
) -> Option<String> {
    (1..=chain.len())
        .rev()
        .map(|len| chain[..len].join("."))
        .find(|name| module_exists(name))
}

thread_local! {
    static REFERENCE_EDGE_CACHE: RefCell<HashMap<String, Vec<ReferenceEdgeRaw>>> =
        RefCell::new(HashMap::new());
    static REFERENCE_UNACCOUNTED_CACHE: RefCell<HashMap<String, Vec<ReferenceAccountingRefusal>>> =
        RefCell::new(HashMap::new());
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceAccountingRefusal {
    pub path: String,
    pub cause: String,
}

pub fn reference_accounting_refusals(
    pool_roots: &[String],
    importer_roots: &[String],
    exclude_substrings: &[String],
) -> Vec<ReferenceAccountingRefusal> {
    let cache_key = format!(
        "{}\u{1f}{}\u{1f}{}",
        pool_roots_abs(pool_roots).join("\u{1e}"),
        pool_roots_abs(importer_roots).join("\u{1e}"),
        exclude_substrings.join("\u{1e}")
    );
    if let Some(cached) = REFERENCE_UNACCOUNTED_CACHE.with(|c| c.borrow().get(&cache_key).cloned())
    {
        return cached;
    }
    let _ = reference_resolution_facts(pool_roots, importer_roots, exclude_substrings);
    REFERENCE_UNACCOUNTED_CACHE.with(|c| c.borrow().get(&cache_key).cloned().unwrap_or_default())
}

#[cfg(test)]
mod reference_edge_producer_tests {
    use super::*;

    fn fixture_root(tag: &str) -> std::path::PathBuf {
        super::process_workspace_root()
            .join("target")
            .join(format!("gunbc-refedge-{tag}-{}", std::process::id()))
    }

    fn write(root: &std::path::Path, rel: &str, content: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).expect("mkdir");
        std::fs::write(&p, content).expect("write dag");
    }

    #[test]
    fn reference_edges_derived_from_bare_refs_local_and_import_aware() {
        let root = fixture_root("core");
        let _ = std::fs::remove_dir_all(&root);
        write(
            &root,
            "decl.dag",
            "module test.decl\n\nfn shared_fn() -> Bool {\n  true\n}\n",
        );
        write(
            &root,
            "refless.dag",
            "module test.refless\n\nfn use_it() -> Bool {\n  shared_fn()\n}\n",
        );
        write(
            &root,
            "reflocal.dag",
            "module test.reflocal\n\nfn shared_fn() -> Bool {\n  true\n}\n\nfn use_it() -> Bool {\n  shared_fn()\n}\n",
        );
        write(
            &root,
            "imported.dag",
            "module test.imported\n\nimport test.decl { shared_fn }\n\nfn use_it() -> Bool {\n  shared_fn()\n}\n",
        );

        let roots = vec![root.to_string_lossy().into_owned()];
        let edges = reference_resolution_facts(&roots, &roots, &[]);
        let has_edge = |from_sub: &str, to_mod: &str| {
            edges
                .iter()
                .any(|e| e.path.contains(from_sub) && e.target_module == to_mod)
        };
        let emits_any = |from_sub: &str| edges.iter().any(|e| e.path.contains(from_sub));

        assert!(
            !has_edge("refless.dag", "test.decl"),
            "test.decl and test.reflocal both declare shared_fn; neither is on test.refless's chain, so UniqueBare/AmbiguousBare must not pick a neighbor"
        );
        assert!(
            !emits_any("reflocal.dag"),
            "a same-module declaration resolves locally — no cross-module edge"
        );
        assert!(
            !emits_any("imported.dag"),
            "an import-bearing file is import-covered — the reference producer skips it"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn proximity_must_not_bind_an_importless_bare_name_to_a_sibling_homonym() {
        let root = fixture_root("proximity-wrong-edge");
        let _ = std::fs::remove_dir_all(&root);
        write(
            &root,
            "parent.dag",
            "module frontier\nfn duplicated() -> Int { 1 }\n",
        );
        write(
            &root,
            "plant.dag",
            "module frontier.child.plant\nfn duplicated() -> Int { 99 }\n",
        );
        write(
            &root,
            "consumer.dag",
            "module frontier.child.consumer\nfn read() -> Int { duplicated() }\n",
        );
        let roots = vec![root.to_string_lossy().into_owned()];
        let facts = super::dependency_resolution_facts(&roots, &roots, &[]);
        let consumer_targets: Vec<&str> = facts
            .iter()
            .filter(|f| f.path.contains("consumer.dag"))
            .map(|f| f.import_module.as_str())
            .collect();
        assert!(
            !consumer_targets.contains(&"frontier.child.plant"),
            "proximity UniqueBare bound the sibling plant: {consumer_targets:?}"
        );
        assert!(
            consumer_targets.contains(&"frontier"),
            "the on-chain ancestor must remain the UniqueBare target: {consumer_targets:?}"
        );
        let _ = std::fs::remove_dir_all(&root);
    }

    #[test]
    fn an_importless_bare_name_on_the_ancestor_chain_still_resolves() {
        let root = fixture_root("lexical-on-chain");
        let _ = std::fs::remove_dir_all(&root);
        write(
            &root,
            "parent.dag",
            "module frontier\nfn duplicated() -> Int { 1 }\n",
        );
        write(
            &root,
            "consumer.dag",
            "module frontier.child.consumer\nfn read() -> Int { duplicated() }\n",
        );
        write(
            &root,
            "unrelated.dag",
            "module other.real\nfn unused() -> Int { 0 }\n",
        );
        let roots = vec![root.to_string_lossy().into_owned()];
        let facts = super::dependency_resolution_facts(&roots, &roots, &[]);
        let consumer_targets: Vec<&str> = facts
            .iter()
            .filter(|f| f.path.contains("consumer.dag"))
            .map(|f| f.import_module.as_str())
            .collect();
        assert_eq!(consumer_targets, vec!["frontier"]);
        let _ = std::fs::remove_dir_all(&root);
    }

    fn str_list_value(items: &[String]) -> crate::v1_interpreter::Value {
        super::list_value_from_vec(
            items
                .iter()
                .map(|s| crate::v1_interpreter::str_value(s.clone()))
                .collect(),
        )
    }

    fn edge_from_record(
        ctx: &crate::v1_interpreter::InterpContext,
        value: &crate::v1_interpreter::Value,
    ) -> (String, String) {
        let crate::v1_interpreter::Value::Record { fields, .. } = value else {
            panic!("expected ModuleDependencyEdge record, got {value}");
        };
        let path = match ctx.field(fields, "path") {
            Some(crate::v1_interpreter::Value::Str(s)) => s.to_string(),
            other => panic!("path field: {other:?}"),
        };
        let target = match ctx.field(fields, "target_module") {
            Some(crate::v1_interpreter::Value::Str(s)) => s.to_string(),
            other => panic!("target_module field: {other:?}"),
        };
        (path, target)
    }

    fn dependency_edges_from_list(
        ctx: &crate::v1_interpreter::InterpContext,
        value: &crate::v1_interpreter::Value,
    ) -> Vec<(String, String)> {
        crate::v1_interpreter::free_monoid_to_vec(value)
            .unwrap_or_else(|| panic!("expected a List<ModuleDependencyEdge>, got {value}"))
            .iter()
            .map(|edge| edge_from_record(ctx, edge))
            .collect()
    }
}

#[cfg(test)]
mod nfr_observation_roster_test {
    use super::non_fold_residue_site_is_rostered;

    #[test]
    fn observation_hold_cause_row_stays_drained() {
        assert!(
            !non_fold_residue_site_is_rostered(
                "dag/gunbc/observation_ci_render.dag::ci_hold_cause_text"
            )
            .expect("frontier roster read"),
            "ci_hold_cause_text has no wildcard since gunbc#13277; its roster row must stay drained"
        );
    }
}


const NON_FOLD_RESIDUE_AUTHORITY_REL: &str = "dag/gunbc/non_fold_residue.dag";
const NON_FOLD_RESIDUE_FRONTIER_DATA_NAME: &str = "non_fold_residue_frontier";

#[cfg(test)]
mod nfr_tests {
    use super::*;

    #[test]
    fn nfr_frontier_reader_refuses_empty_list() {
        let synthetic = "module a\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = []\n";
        let message = super::non_fold_residue_units_from_module_source_with("a.dag", synthetic)
            .expect_err("an empty frontier list must refuse, not panic or contribute zero rows");
        assert_eq!(
            message,
            "nfr frontier reader: `data non_fold_residue_frontier` in a.dag is empty; delete the decl \
             (a module with no decl already contributes zero rows)",
            "the refusal must name the file and say to delete the decl"
        );
        let join =
            super::nfr_identity_join_from_files(&[("a.dag".to_string(), synthetic.to_string())]);
        assert_eq!(
            join.expect_err("identity join must not panic on an empty list"),
            message,
            "the workspace identity-join path must return the same typed refusal"
        );
    }

    #[test]
    fn nfr_frontier_reader_follows_synthetic_authority() {
        let synthetic = "module a\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow {\n\
                 subject: PathSubject { path: \"f\" },\n\
                 reason: shared_reason,\n\
                 dissolution: shared_dissolve\n\
               },\n\
               FrontierRow {\n\
                 subject: PathSubject { path: \"g\" },\n\
                 reason: inline_reason,\n\
                 dissolution: unbound_dissolution(description: \"d\")\n\
               }\n\
             ]\n";
        let triples = super::non_fold_residue_triples_from_module_source_with("a.dag", synthetic)
            .expect("synthetic authority must parse");
        assert_eq!(
            triples.iter().map(|t| t.path.as_str()).collect::<Vec<_>>(),
            vec!["a.dag::f", "a.dag::g"],
            "the frontier reader must FOLLOW the authority, not a hardcoded copy"
        );
        assert_eq!(
            triples
                .iter()
                .map(super::nfr_identity_join_line)
                .collect::<Vec<_>>(),
            vec![
                "a.dag::f\tshared_reason\tshared_dissolve".to_string(),
                "a.dag::g\tinline_reason\tunbound_dissolution".to_string(),
            ],
            "the reader must emit the (path, reason ident, dissolution ident) triples the identity join prints"
        );
    }

    #[test]
    fn nfr_frontier_reader_refuses_duplicate_unit() {
        let synthetic = "module a\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { subject: PathSubject { path: \"f\" }, reason: r, dissolution: d },\n\
               FrontierRow { subject: PathSubject { path: \"f\" }, reason: r2, dissolution: d2 }\n\
             ]\n";
        let refused = super::non_fold_residue_units_from_module_source_with("a.dag", synthetic);
        assert!(
            refused.is_err(),
            "a duplicate path key must refuse loudly (fail-closed); got {refused:?}"
        );
    }

    #[test]
    fn nfr_frontier_reader_refuses_missing_unit_field() {
        let synthetic = "module a\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { reason: r, dissolution: d }\n\
             ]\n";
        let refused = super::non_fold_residue_units_from_module_source_with("a.dag", synthetic);
        assert!(
            refused.is_err(),
            "a row without a `subject` field must refuse loudly (fail-closed); got {refused:?}"
        );
    }

    #[test]
    fn nfr_frontier_reader_locates_path_subject_without_path() {
        let synthetic = "module a\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { subject: PathSubject { }, reason: r, dissolution: d }\n\
             ]\n";
        let message = super::non_fold_residue_units_from_module_source_with("a.dag", synthetic)
            .expect_err("a PathSubject carrying no `path` field must refuse loudly (fail-closed)");
        assert!(
            message.contains("`PathSubject` but carries no `path` field"),
            "the refusal must LOCATE the missing `path` inside the present PathSubject, not \
             report the row as having no `subject` field; got: {message}"
        );
    }

    #[test]
    fn nfr_frontier_reader_refuses_row_not_at_home() {
        let synthetic = "module a\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { subject: PathSubject { path: \"b.dag::f\" }, reason: r, dissolution: d }\n\
             ]\n";
        let message = super::non_fold_residue_units_from_module_source_with("a.dag", synthetic)
            .expect_err("a row whose subject file is not the hosting module must refuse");
        assert!(
            message.contains("not at home")
                && message.contains("a.dag")
                && message.contains("b.dag::f"),
            "the refusal must LOCATE the hosting file and the row path; got: {message}"
        );
    }

    #[test]
    fn nfr_frontier_reader_accepts_row_at_home() {
        let synthetic = "module a\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { subject: PathSubject { path: \"f\" }, reason: r, dissolution: d }\n\
             ]\n";
        let triples = super::non_fold_residue_triples_from_module_source_with("a.dag", synthetic)
            .expect("at-home row must parse");
        assert_eq!(
            triples
                .iter()
                .map(super::nfr_identity_join_line)
                .collect::<Vec<_>>(),
            vec!["a.dag::f\tr\td".to_string()],
            "a co-located row names only the symbol; the host file supplies the path prefix"
        );
    }

    #[test]
    fn nfr_frontier_reader_refuses_coverage_in_extdeps_module() {
        let synthetic = "module extdeps.git\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { subject: PathSubject { path: \"f\" }, reason: r, dissolution: d }\n\
             ]\n";
        let message =
            super::non_fold_residue_units_from_module_source_with("dag/extdeps/git.dag", synthetic)
                .expect_err("an upstream module must not host repository coverage rows");
        assert!(
            message.contains("coverage state in an upstream module")
                && message.contains("dag/extdeps/git.dag"),
            "the refusal must LOCATE the upstream host; got: {message}"
        );
    }

    #[test]
    fn nfr_frontier_reader_accepts_extdeps_row_on_observing_host() {
        let synthetic = "module gunbc.non_fold_residue\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { subject: PathSubject { path: \"dag/extdeps/git.dag::f\" }, reason: r, dissolution: d }\n\
             ]\n";
        let triples = super::non_fold_residue_triples_from_module_source_with(
            "dag/gunbc/non_fold_residue.dag",
            synthetic,
        )
        .expect("observing-host extdeps row must parse");
        assert_eq!(
            triples
                .iter()
                .map(super::nfr_identity_join_line)
                .collect::<Vec<_>>(),
            vec!["dag/extdeps/git.dag::f\tr\td".to_string()],
            "extdeps coverage receipts live on gunbc.non_fold_residue"
        );
    }

    #[test]
    fn nfr_frontier_reader_accepts_seed_mirror_exception_host() {
        let synthetic = "module gunbc.non_fold_residue\n\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { subject: PathSubject { path: \"dag/std/effects.dag::key_source_eq\" }, reason: r, dissolution: d }\n\
             ]\n";
        let triples = super::non_fold_residue_triples_from_module_source_with(
            "dag/gunbc/non_fold_residue.dag",
            synthetic,
        )
        .expect("seed-mirror exception host must parse");
        assert_eq!(
            triples
                .iter()
                .map(super::nfr_identity_join_line)
                .collect::<Vec<_>>(),
            vec!["dag/std/effects.dag::key_source_eq\tr\td".to_string()],
            "seed-mirrored subject paths may be hosted on gunbc.non_fold_residue"
        );
    }

    #[test]
    fn nfr_frontier_reader_skips_comment_or_string_mention_without_a_decl() {
        let comment = "module m\n// data non_fold_residue_frontier: List<FrontierRow> = []\n";
        assert_eq!(
            super::non_fold_residue_units_from_module_source_with("m.dag", comment,)
                .expect("comment mention is not a decl"),
            Vec::<String>::new(),
            "a comment mention must be skipped, not refused"
        );
        let similarly_named = "module gunbc.non_fold_residue\n\n\
             data non_fold_residue_frontier_discovery_note: String = \"data non_fold_residue_frontier\"\n";
        let message = super::non_fold_residue_units_from_module_source_with(
            "dag/gunbc/non_fold_residue.dag",
            similarly_named,
        )
        .expect_err("a similarly-named data decl must refuse, not skip");
        assert!(
            message.contains("near-miss data decl")
                && message.contains("non_fold_residue_frontier_discovery_note"),
            "the refusal must LOCATE the near-miss ident; got: {message}"
        );
        let comment_then_decl = "module m\n\
             data non_fold_residue_frontier: List<FrontierRow> = [\n\
               FrontierRow { subject: PathSubject { path: \"m.dag::f\" }, reason: r, dissolution: d }\n\
             ]\n";
        assert_eq!(
            super::non_fold_residue_units_from_module_source_with("m.dag", comment_then_decl,)
                .expect("comment then decl must parse"),
            vec!["m.dag::f".to_string()],
            "a comment mention must not hide a later real decl"
        );
    }

    #[test]
    fn nfr_live_union_is_populated_unique_and_tripled() {
        let entries = super::non_fold_residue_roster_entries().expect("live frontier union");
        let root = process_workspace_root();
        super::nfr_entries_all_resolve(entries, &root)
            .expect("every rostered row resolves to its declaration");
        super::nfr_carrier_completeness(entries, &root)
            .expect("every frontier-declaring carrier contributed rows");

        let mut seen = std::collections::BTreeSet::new();
        for path in entries {
            assert!(!path.is_empty(), "live union path must be nonempty");
            assert!(
                path.contains("::"),
                "live union path must be a site (file::decl), got {path}"
            );
            assert!(
                seen.insert(path.as_str()),
                "live union path must be unique, duplicate {path}"
            );
        }
        let triples =
            super::non_fold_residue_identity_join_triples().expect("live frontier triples");
        assert_eq!(
            triples.len(),
            entries.len(),
            "identity-join triples must cover every live unit"
        );
        for t in triples {
            assert!(!t.path.is_empty());
            assert!(!t.reason.is_empty(), "reason ident empty for {}", t.path);
            assert!(
                !t.dissolution.is_empty(),
                "dissolution ident empty for {}",
                t.path
            );
        }
    }
}

const LANGUAGES_AUTHORITY_REL: &str = "dag/std/languages.dag";

#[cfg(test)]
mod witness_layer_roots_compile_clean_tests {
    use super::*;
    use std::sync::Mutex;

    static ENV_TEST_LOCK: Mutex<()> = Mutex::new(());

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn frozen_roster_public_entry_resolves_the_modeled_comparison() {
        with_env_test_lock(|| {
            with_workspace_cwd(|| {
                let _base = EnvGuard::set("GUNBC_CI_DIFF_BASE", "HEAD");
                let _window = EnvGuard::remove("GUNBC_DIFF_WINDOW_PATH");
                let additions = crate::cli_run::collect_frozen_path_deferral_additions()
                    .expect("the modeled comparison readout must resolve and the gate must run");
                assert!(
                    additions.is_empty(),
                    "the live roster cannot have grown against itself through the public entry: \
                     {additions:?}"
                );
            });
        });
    }

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn push_payload_resolves_through_the_public_route_to_a_direct_comparison() {
        with_floor_push_event(|before| {
            let comparison = super::floor_diff_comparison_readout()
                .expect("a real push payload must resolve to a comparison");
            assert_eq!(
                comparison,
                FreezeBaselineComparison::Direct {
                    base: before.to_owned(),
                    head: "HEAD".to_owned(),
                    kind: "PushBeforeBaseline".to_owned(),
                }
            );

            let _same_commit = EnvGuard::set("GITHUB_SHA", before);
            let refusal = super::floor_diff_comparison_readout()
                .expect_err("a push with identical endpoints must refuse");
            assert!(refusal.contains("self-compare refused"), "{refusal}");
        });
    }

    fn with_floor_push_event(f: impl FnOnce(&str)) {
        with_env_test_lock(|| {
            with_workspace_cwd(|| {
                let path =
                    workspace_root().join("dag/test/fixture/github_push_event/main_push.json");
                let payload: serde_json::Value =
                    serde_json::from_slice(&std::fs::read(&path).expect("read push fixture"))
                        .expect("parse push fixture");
                let before = payload["before"].as_str().expect("push fixture before SHA");
                let after = payload["after"].as_str().expect("push fixture after SHA");
                assert_ne!(before, after);
                let _base = EnvGuard::remove("GUNBC_CI_DIFF_BASE");
                let _window = EnvGuard::remove("GUNBC_DIFF_WINDOW_PATH");
                let _head_override = EnvGuard::remove("GUNBC_CI_DIFF_HEAD");
                let _event = EnvGuard::set("GITHUB_EVENT_NAME", "push");
                let _path = EnvGuard::set("GITHUB_EVENT_PATH", &path.to_string_lossy());
                let _sha = EnvGuard::set("GITHUB_SHA", after);
                f(before);
            });
        });
    }

    fn with_env_test_lock<F: FnOnce()>(f: F) {
        let _guard = ENV_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        f();
    }

    struct EnvGuard {
        key: &'static str,
        prior: Option<String>,
    }
    impl EnvGuard {
        fn set(key: &'static str, value: &str) -> Self {
            let prior = std::env::var(key).ok();
            unsafe { std::env::set_var(key, value) };
            Self { key, prior }
        }
        fn remove(key: &'static str) -> Self {
            let prior = std::env::var(key).ok();
            unsafe { std::env::remove_var(key) };
            Self { key, prior }
        }
    }
    impl Drop for EnvGuard {
        fn drop(&mut self) {
            unsafe {
                match &self.prior {
                    Some(v) => std::env::set_var(self.key, v),
                    None => std::env::remove_var(self.key),
                }
            }
        }
    }

    fn with_workspace_cwd<F: FnOnce()>(f: F) {
        let ws = workspace_root();
        let prior = std::env::current_dir().ok();
        std::env::set_current_dir(&ws).expect("chdir workspace");
        f();
        if let Some(p) = prior {
            let _ = std::env::set_current_dir(p);
        }
    }

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn diff_baseline_readout_answers_or_refuses_but_never_fabricates() {
        with_floor_push_event(|before| {
            let (base, event) =
                super::floor_diff_baseline_readout().expect("a push event resolves to a baseline");
            assert_eq!(base, before);
            assert_eq!(event, "push");

            let _pr = EnvGuard::set("GITHUB_EVENT_NAME", "pull_request");
            let _no_base = EnvGuard::remove("GITHUB_BASE_REF");
            let refusal = super::floor_diff_baseline_readout()
                .expect_err("a pull_request with no base ref must refuse");
            assert!(refusal.contains("GITHUB_BASE_REF"), "{refusal}");
        });
    }

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn parse_failure_observation_is_not_runnable_not_seam_refusal() {
        use crate::v1_compiler_complexity::empty_complexity_report;
        let resolved = Rc::new(v1_compiler_compile::ResolvedPipelineResult {
            declarations: None,
            graph: None,
            diagnostics: Rc::new(im::Vector::new()),
            provider_demands: Rc::new(im::Vector::new()),
            source_indices: v1_rt::rc_empty_map::<String, Rc<NewlineIndex>>(),
            complexity: empty_complexity_report(),
            ownership: Rc::new(im::Vector::new()),
            newline_indices: Rc::new(im::Vector::new()),
        });
        let observation = declared_import_closure_binding_observation_from_resolved(
            resolved.as_ref(),
            "v2.extdeps.languages.rust_fixtures",
            "rust_selection_policy_node",
        );
        assert!(
            matches!(
                observation,
                DeclaredImportClosureBindingObservation::NotRunnable(_)
            ),
            "graph:None must be NotRunnable, not an observed seam refusal; got {observation:?}"
        );
        with_workspace_cwd(|| {
            let malformed = "module broken.syntax\n@@@ not valid dag\n";
            let compiled = compile_declared_import_closure_only_with_pool(
                &["dag".to_string(), "src/v2".to_string()],
                "broken/syntax.dag",
                Some(malformed),
            )
            .expect("content override bypasses pool load");
            if compiled.graph.is_none() {
                let live = declared_import_closure_binding_observation_from_resolved(
                    compiled.as_ref(),
                    "broken.syntax",
                    "rust_selection_policy_node",
                );
                assert!(
                    matches!(
                        live,
                        DeclaredImportClosureBindingObservation::NotRunnable(_)
                    ),
                    "live malformed compile with graph:None must also be NotRunnable; got {live:?}"
                );
            } else {
                panic!(
                    "malformed source unexpectedly produced a graph — this control no longer proves that a parse failure reaches the graph:None path"
                );
            }
        });
    }

    #[test]
    fn class_b_accidental_coverage_exemption_is_exactly_the_named_pairs() {
        use crate::v1_std_core::{make_error_node, CompilerDiagnostic};
        let unresolved_at = |name: &str, file: &str| {
            make_error_node(
                Rc::new(CompilerDiagnostic::UnresolvedType {
                    name: name.to_string(),
                    span: Rc::new(SourceSpan {
                        file: file.to_string(),
                        start: 0,
                        end: 1,
                    }),
                }),
                "v2.std.grounding".to_string(),
            )
        };

        for (file, ty) in CLASS_B_ACCIDENTAL_COVERAGE_EXCEPTIONS {
            assert!(
                class_b_diagnostic_is_named_exception(&unresolved_at(ty, file)),
                "named roster row ({file}, {ty}) must be exempt"
            );
        }

        assert!(
            !class_b_diagnostic_is_named_exception(&unresolved_at(
                "v2.std.host_run.NotARealTypeControl",
                "src/v2/std/grounding.dag",
            )),
            "an unnamed type in the exempted file must NOT be exempt — otherwise the roster \
             is a file pattern that would absorb any future breakage in that file"
        );

        assert!(
            !class_b_diagnostic_is_named_exception(&unresolved_at(
                "v2.std.host_run.EmitHostRunReceipt",
                "src/v2/std/some_other_module.dag",
            )),
            "a named type in an unnamed file must NOT be exempt"
        );

        assert!(
            !class_b_diagnostic_is_named_exception(&make_error_node(
                Rc::new(CompilerDiagnostic::InternalError {
                    message: "control".to_string(),
                    span: Rc::new(SourceSpan {
                        file: "src/v2/std/grounding.dag".to_string(),
                        start: 0,
                        end: 1,
                    }),
                }),
                "v2.std.grounding".to_string(),
            )),
            "only UnresolvedType is exemptible; another hard diagnostic class must refuse"
        );
    }

    #[test]
    #[ignore = "live-corpus: prepares or builds over the live tree (minutes per test); the receipts lane runs these with --ignored, the required unit run does not"]
    fn unrelated_hard_diagnostic_observation_is_not_runnable_at_producer() {
        use crate::v1_std_core::{make_error_node, CompilerDiagnostic};
        const CONSUMER: &str = "v2.extdeps.languages.rust_fixtures";
        const SYMBOL: &str = "rust_selection_policy_node";
        with_workspace_cwd(|| {
            let valid = "module v2.extdeps.languages.rust_fixtures\n\nimport std.types { Bool }\n\ndata probe: Bool = true\n";
            let compiled = compile_declared_import_closure_only_with_pool(
                &["dag".to_string(), "src/v2".to_string()],
                "src/v2/extdeps/languages/rust_fixtures.dag",
                Some(valid),
            )
            .expect("content override bypasses pool load");
            assert!(
                compiled.graph.is_some(),
                "valid fixture must produce a graph so this control exercises the hard-diagnostic refusal path"
            );
            let mut diagnostics = compiled.diagnostics.iter().cloned().collect::<Vec<_>>();
            diagnostics.push(make_error_node(
                Rc::new(CompilerDiagnostic::InternalError {
                    message: "producer control unrelated hard diagnostic".to_string(),
                    span: Rc::new(SourceSpan {
                        file: "src/v2/extdeps/languages/rust_fixtures.dag".to_string(),
                        start: 0,
                        end: 1,
                    }),
                }),
                CONSUMER.to_string(),
            ));
            let resolved = Rc::new(v1_compiler_compile::ResolvedPipelineResult {
                declarations: compiled.declarations.clone(),
                graph: compiled.graph.clone(),
                diagnostics: Rc::new(diagnostics.into()),
                provider_demands: compiled.provider_demands.clone(),
                source_indices: compiled.source_indices.clone(),
                complexity: compiled.complexity.clone(),
                ownership: compiled.ownership.clone(),
                newline_indices: compiled.newline_indices.clone(),
            });
            let observation = declared_import_closure_binding_observation_from_resolved(
                resolved.as_ref(),
                CONSUMER,
                SYMBOL,
            );
            assert!(
                matches!(
                    observation,
                    DeclaredImportClosureBindingObservation::NotRunnable(_)
                ),
                "unrelated hard diagnostic must refuse observation at producer; got {observation:?}"
            );
            if let DeclaredImportClosureBindingObservation::Observed(observed) = observation {
                assert!(
                    !observed.symbol_resolves || observed.blocking_hard_diagnostic_count == 0,
                    "would have vacuously passed row 3: {observed:?}"
                );
            }
        });
    }

    fn repair_receipt_touched_paths() -> Vec<String> {
        vec![
            "dag/extdeps/systems/nvidia.dag".to_string(),
            "dag/test/claim/generated_artifact_drift_test.dag".to_string(),
        ]
    }

    #[test]
    fn stop_line_repair_receipt_blocks_shard_a_skip() {
        let touched = repair_receipt_touched_paths();
        assert!(compile_clean_broad_stop_line_blocks_skip(
            COMPILE_CLEAN_SHARD_A_VALIDATING_ENTRY,
            &touched
        ));
    }

    #[test]
    fn stop_line_mechanism_touch_dag_blocks_shard_a_skip() {
        let touched = vec!["src/v2/lens/module_graph.dag".to_string()];
        assert!(compile_clean_broad_stop_line_blocks_skip(
            COMPILE_CLEAN_SHARD_A_VALIDATING_ENTRY,
            &touched
        ));
    }

    #[test]
    fn stop_line_docs_only_touch_does_not_block() {
        let touched = vec!["docs/plans/foo.md".to_string()];
        assert!(!compile_clean_broad_stop_line_blocks_skip(
            COMPILE_CLEAN_SHARD_A_VALIDATING_ENTRY,
            &touched
        ));
    }
}

#[cfg(test)]
mod module_path_index_tests {
    use super::*;

    #[test]
    fn duplicate_module_path_across_roots_refuses_loudly() {
        let dir = std::env::temp_dir().join(format!(
            "gunbc-module-collision-wall-{}",
            std::process::id()
        ));
        let root_a = dir.join("root_a");
        let root_b = dir.join("root_b");
        std::fs::create_dir_all(&root_a).unwrap();
        std::fs::create_dir_all(&root_b).unwrap();
        std::fs::write(root_a.join("m.dag"), "module collision.example\n").unwrap();
        std::fs::write(root_b.join("m.dag"), "module collision.example\n").unwrap();
        let roots = vec![
            root_a.to_string_lossy().into_owned(),
            root_b.to_string_lossy().into_owned(),
        ];
        let refusal = super::try_build_module_index(&roots);
        std::fs::write(root_b.join("m.dag"), "module collision.other\n").unwrap();
        let built = super::try_build_module_index(&roots);
        std::fs::remove_dir_all(&dir).ok();
        let cause = refusal.expect_err("collision must refuse loudly, not shadow silently");
        assert!(
            cause.contains("collision.example"),
            "refusal must name the module: {cause}"
        );
        assert!(built.is_ok(), "distinct modules must still index");
    }

    #[test]
    fn cargo_target_dir_output_never_enters_the_module_index() {
        let dir =
            std::env::temp_dir().join(format!("gunbc-target-dir-exclusion-{}", std::process::id()));
        let root = dir.join("root");
        let baseline = root.join("target").join("baseline_corpus");
        std::fs::create_dir_all(&baseline).unwrap();
        std::fs::write(root.join("m.dag"), "module corpus.example\n").unwrap();
        std::fs::write(baseline.join("m.dag"), "module corpus.example\n").unwrap();
        let roots = vec![root.to_string_lossy().into_owned()];
        std::fs::write(root.join("Cargo.toml"), "[package]\n").unwrap();
        let indexed = super::try_build_module_index(&roots);
        std::fs::remove_file(root.join("Cargo.toml")).unwrap();
        let refused = super::try_build_module_index(&roots);
        std::fs::remove_dir_all(&dir).ok();
        let index = indexed.expect("cargo target output must be excluded, not collide");
        assert!(
            index.contains_key("corpus.example"),
            "the source-tree declaration must still index"
        );
        assert!(
            refused.is_err(),
            "a plain (non-cargo) target dir is source like any other — collision must refuse"
        );
    }

    #[test]
    fn reader_follows_synthetic_authority_with_nondefault_roots() {
        let synthetic = "module gunbc.ci.ci_layer_roots\n\n\
             data witness_layer_roots: List<String> = [\"r_one\", \"r_two\", \"r_three\"]\n";
        assert_eq!(
            witness_layer_roots_from_source(synthetic),
            vec![
                "r_one".to_string(),
                "r_two".to_string(),
                "r_three".to_string()
            ],
            "the layer-roots reader must FOLLOW the authority, not a hardcoded copy"
        );
    }

    #[test]
    fn reader_projects_live_authority_value() {
        assert_eq!(
            witness_layer_roots(),
            vec!["dag".to_string(), "src/v2".to_string()],
            "live authority value drifted from the expected [dag, src/v2]"
        );
    }

    #[test]
    fn workspace_root_prefers_process_cwd_anchor() {
        let ws = workspace_root();
        assert!(ws.join("Cargo.toml").is_file());
        assert!(ws.join("dag").is_dir());
        assert_eq!(
            default_source_roots(),
            vec![
                ws.join("dag").to_string_lossy().into_owned(),
                ws.join("src/v2").to_string_lossy().into_owned(),
            ]
        );
    }

    #[test]
    fn exclusion_frontier_reader_follows_synthetic_authority() {
        let synthetic = "module gunbc.ci.ci_layer_roots\n\n\
             data witness_exclusion_frontier: List<WitnessExclusionRow> = [\n\
               WitnessExclusionRow {\n\
                 pattern: \"synthetic/offline_test.dag\",\n\
                 classification: OfflineLocalRecipe,\n\
                 reason: shared_reason,\n\
                 dissolve_on: \"synthetic trigger\"\n\
               },\n\
               WitnessExclusionRow {\n\
                 pattern: \"synthetic/bin_test.dag\",\n\
                 classification: BinWitnessWet,\n\
                 reason: \"inline reason\",\n\
                 dissolve_on: shared_trigger\n\
               }\n\
             ]\n";
        let rows = super::witness_exclusion_rows_from_module_source("synthetic.dag", synthetic);
        assert_eq!(
            rows.iter().map(|r| r.pattern.as_str()).collect::<Vec<_>>(),
            vec!["synthetic/offline_test.dag", "synthetic/bin_test.dag"],
            "the frontier reader must FOLLOW the authority, not a hardcoded copy"
        );
        assert_eq!(
            rows.iter()
                .map(|r| r.classification.as_str())
                .collect::<Vec<_>>(),
            vec!["OfflineLocalRecipe", "BinWitnessWet"],
            "classification variant names must project from the row fields"
        );
    }

    #[test]
    fn row_scan_survives_a_multibyte_char_straddling_the_window_edge() {
        for shift in 0..3 {
            let synthetic = format!(
                "module gunbc.ci.ci_layer_roots\n\n  SubstrateLongLaneRow {{\n    \
                 entry: \"dag/test/claim/long/x_test.dag\",\n    \
                 function: \"w_x\",\n    \
                 reason: \"{pad}{dashes} tail\",\n  }}\n",
                pad = "x".repeat(shift),
                dashes = "\u{2014}".repeat(200),
            );
            let keys = super::witness_admission_entry_function_keys_from_source(
                "synthetic.dag",
                &synthetic,
            );
            assert!(
                keys.iter().any(|k| k.contains("w_x")),
                "shift {shift}: the row's keys precede the prose and must still extract; got {keys:?}"
            );
        }
    }

    #[test]
    fn head_scan_ignores_longer_identifiers_containing_a_head() {
        let synthetic = "module gunbc.ci.ci_layer_roots\n\n\
             fn witness_exclusion_row_is_rehomed_bin_wet(row: WitnessExclusionRow) -> Bool {\n\
               true\n\
             }\n";
        let keys =
            super::witness_admission_entry_function_keys_from_source("synthetic.dag", synthetic);
        assert!(
            keys.is_empty(),
            "a head substring inside a longer identifier must not scan as a roster row; got {keys:?}"
        );
    }

    #[test]
    fn rehomed_bin_wet_rows_parse_as_explicit_consumer_keys() {
        let synthetic = "module gunbc.ci.ci_layer_roots\n\n\
             type RehomedBinWetRow {\n\
               entry: String\n\
               function: String\n\
             }\n\n\
             data falsifier_rehomed_bin_wet_rows: List<RehomedBinWetRow> = [\n\
               RehomedBinWetRow {\n\
                 entry: \"dag/test/claim/x_test.dag\",\n\
                 function: \"x_holds\",\n\
                 reason: \"r\",\n\
                 dissolve_on: \"d\"\n\
               }\n\
             ]\n";
        let keys =
            super::witness_admission_entry_function_keys_from_source("synthetic.dag", synthetic);
        assert!(
            keys.contains(&"dag/test/claim/x_test.dag::x_holds".to_string()),
            "a RehomedBinWetRow must register as an executing consumer key (Phase 0(b)); got {keys:?}"
        );
    }

    #[test]
    fn known_red_admission_rows_parse_as_executing_consumer_keys() {
        // Both known-red cadences author the same row shape on the one admission authority,
        // so one head reads the hermetic (CorpusWitnessKind) and wet (ExecutionWitnessKind)
        // rows alike — the former `probe_red(` / `seed_emitter_behavioral_wet_known_red_entry(`
        // pair of heads is gone with the pair of rosters.
        let synthetic = "module gunbc.explicit_witness_admission\n\n\
             data explicit_witness_admissions: List<ExplicitWitnessAdmission> = [\n\
               known_red_probe(\n\
                 entry: \"dag/test/claim/self_host_body_producer_behavioral_witness.dag\",\n\
                 f: \"self_host_body_producer_behavioral_receipt_holds\",\n\
                 kind: ExecutionWitnessKind,\n\
                 reason: \"r\",\n\
                 dissolve_on: \"d\"\n\
               ),\n\
             ]\n";
        let keys =
            super::witness_admission_entry_function_keys_from_source("synthetic.dag", synthetic);
        assert!(
            keys.contains(
                &"dag/test/claim/self_host_body_producer_behavioral_witness.dag::self_host_body_producer_behavioral_receipt_holds"
                    .to_string()
            ),
            "exact admission rows must register as executing consumer keys; got {keys:?}"
        );
    }

    #[test]
    fn explicit_witness_admission_is_exact_not_file_grain() {
        let synthetic = "module gunbc.explicit_witness_admission\n\n\
             data explicit_witness_admissions: List<ExplicitWitnessAdmission> = [\n\
               known_red_probe(\n\
                 entry: \"dag/test/claim/synthetic_admission_witness_test.dag\",\n\
                 f: \"fixture_expected_red_holds\",\n\
                 kind: CorpusWitnessKind,\n\
                 reason: \"r\",\n\
                 dissolve_on: \"d\"\n\
               ),\n\
             ]\n";
        let keys =
            super::witness_admission_entry_function_keys_from_source("synthetic.dag", synthetic);
        assert!(
            keys.contains(
                &"dag/test/claim/synthetic_admission_witness_test.dag::fixture_expected_red_holds"
                    .to_string()
            ),
            "the admitted function must produce a consumer key; got {keys:?}"
        );
        assert!(
            !keys
                .iter()
                .any(|k| k.ends_with("::fixture_ordinary_green_holds")),
            "a sibling of an admitted witness must NOT be admitted by it — that is the \
             file-grain absorption this authority removed; got {keys:?}"
        );
    }

    #[test]
    fn explicit_witness_admission_live_rows_are_all_function_grain() {
        let path = super::EXPLICIT_WITNESS_ADMISSION_AUTHORITY_REL;
        let content = std::fs::read_to_string(super::workspace_root().join(path)).unwrap();
        for key in super::witness_admission_entry_function_keys_from_source(path, &content) {
            let (_, function) = key.split_once("::").expect("entry and function");
            assert!(!function.is_empty(), "empty admission function in {key}");
        }
    }

    #[test]
    fn file_grain_bin_wet_expands_admission_consumer_keys() {
        let entry = "dag/test/claim/cli_run_witness_admission_hand_rust_witness.dag";
        let source = format!(r#"bin_wet(entry: "{entry}", f: "")"#);
        let keys =
            super::witness_admission_entry_function_keys_from_source("synthetic.dag", &source);
        for name in [
            "witness_admission_source_scan_is_declared_scaffold",
            "witness_admission_discriminating_tests_named",
        ] {
            assert!(keys.contains(&format!("{entry}::{name}")));
        }
        assert!(!keys.contains(&format!("{entry}::")));
    }

    #[test]
    fn substrate_long_lane_rows_parse_as_explicit_consumer_keys() {
        let synthetic = "module gunbc.ci.ci_layer_roots\n\n\
             type SubstrateLongLaneRow {\n\
               entry: String\n\
               function: String\n\
             }\n\n\
             data falsifier_substrate_long_lane_rows: List<SubstrateLongLaneRow> = [\n\
               SubstrateLongLaneRow {\n\
                 entry: \"dag/test/claim/y_test.dag\",\n\
                 function: \"y_holds\",\n\
                 reason: \"r\",\n\
                 dissolve_on: \"d\"\n\
               }\n\
             ]\n";
        let keys =
            super::witness_admission_entry_function_keys_from_source("synthetic.dag", synthetic);
        assert!(
            keys.contains(&"dag/test/claim/y_test.dag::y_holds".to_string()),
            "a SubstrateLongLaneRow must register as an executing consumer key (Phase 0(b)); got {keys:?}"
        );
    }

    #[test]
    fn exclusion_frontier_reader_refuses_unrecognized_classification() {
        let synthetic = "module gunbc.ci.ci_layer_roots\n\n\
             data witness_exclusion_frontier: List<WitnessExclusionRow> = [\n\
               WitnessExclusionRow {\n\
                 pattern: \"synthetic/x_test.dag\",\n\
                 classification: DiscoverySelection,\n\
                 reason: \"r\",\n\
                 dissolve_on: \"d\"\n\
               }\n\
             ]\n";
        let refused = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            super::witness_exclusion_rows_from_module_source("synthetic.dag", synthetic)
        }))
        .is_err();
        assert!(
            refused,
            "an exclusion row claiming DiscoverySelection must refuse loudly (fail-closed)"
        );
    }

    #[test]
    fn strip_blanks_string_interior_and_drops_comment() {
        let got = strip_line_comment("data u = \"https://x // y\" // real comment");
        assert!(got.starts_with("data u = \""));
        assert!(
            !got.contains("real comment"),
            "trailing // comment dropped: {got:?}"
        );
        assert!(!got.contains("https"), "string interior blanked: {got:?}");
        assert!(got.len() <= "data u = \"https://x // y\" // real comment".len());
    }

    #[test]
    fn brace_delta_ignores_braces_in_strings() {
        assert_eq!(brace_delta("fn f() {"), 1);
        assert_eq!(brace_delta("let s = \"{ { {\""), 0);
        assert_eq!(brace_delta("} // }"), -1);
    }

    #[test]
    fn extract_top_level_decls_captures_split_brace_body() {
        let source = include_str!("../tests/fixtures/fact_cardinality_split_brace.dag");
        let decls = extract_top_level_decls(source);
        let sample = decls
            .iter()
            .find(|(name, _)| name == "split_brace_sample")
            .expect("split-brace decl must be captured");
        let expected = decl_body_hash(
            "data split_brace_sample: SplitBraceSample =\nSplitBraceSample {\n  field: \"x\"\n}\n",
        );
        assert_eq!(
            sample.1, expected,
            "split-brace body hash must include lines after the opener"
        );
    }
}

type ExtdepsParsedModule = (
    Rc<crate::v1_std_core::Node>,
    Rc<im::Vector<Rc<crate::v1_std_core::Node>>>,
    Rc<HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
);

fn try_resolve_extdeps_module_source_path(path: &str) -> Option<std::path::PathBuf> {
    let candidate = std::path::Path::new(path);
    if candidate.is_file() {
        return Some(candidate.to_path_buf());
    }
    let rooted = workspace_root().join(path);
    if rooted.is_file() {
        return Some(rooted);
    }
    None
}

fn resolve_extdeps_module_source_path(path: &str) -> std::path::PathBuf {
    try_resolve_extdeps_module_source_path(path).unwrap_or_else(|| {
        panic!("resolve_extdeps_module_source_path: file not found: {path}");
    })
}

thread_local! {
    static EXTDEPS_PARSE_MEMO: std::cell::RefCell<HashMap<String, (u64, ExtdepsParsedModule)>> =
        std::cell::RefCell::new(HashMap::new());
}

fn extdeps_source_content_hash(content: &str) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut hasher = std::collections::hash_map::DefaultHasher::new();
    content.hash(&mut hasher);
    hasher.finish()
}

pub fn parse_extdeps_module_items(
    path: &str,
) -> (
    Rc<crate::v1_std_core::Node>,
    Rc<im::Vector<Rc<crate::v1_std_core::Node>>>,
    Rc<HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
) {
    use crate::v1_compiler_parse::parse;
    use crate::v1_compiler_tokenize::tokenize_module;
    use crate::v1_std_core::build_newline_index;
    let resolved = resolve_extdeps_module_source_path(path);
    let path_str = resolved.to_string_lossy();
    let content = std::fs::read_to_string(&resolved)
        .unwrap_or_else(|e| panic!("parse_extdeps_module_items: failed to read {path_str}: {e}"));
    let memo_key = resolved.to_string_lossy().to_string();
    let content_hash = extdeps_source_content_hash(&content);
    if let Some(hit) = EXTDEPS_PARSE_MEMO.with(|memo| {
        memo.borrow()
            .get(&memo_key)
            .filter(|(hash, _)| *hash == content_hash)
            .map(|(_, parsed)| parsed.clone())
    }) {
        return hit;
    }
    let filename = resolved
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or(path);
    let tokens = tokenize_module(
        content.clone(),
        filename.to_string(),
        crate::extdeps_languages_dag_syntax::dag_parse_environment(),
    );
    let source_index = build_newline_index(filename.to_string(), content);
    let mut source_indices_map = HashMap::new();
    source_indices_map.insert(filename.to_string(), source_index);
    let source_indices = Rc::new(source_indices_map);
    let result = parse(tokens, source_indices.clone());
    if let Some(err) = result.error.as_ref() {
        panic!(
            "parse_extdeps_module_items: parse error in {path}: {}",
            crate::v1_std_core::diagnostic_to_message(err.diagnostic.clone())
        );
    }
    let module = result
        .module
        .as_ref()
        .expect("parse_extdeps_module_items: missing module");
    let parsed: ExtdepsParsedModule = (module.clone(), module.children.clone(), source_indices);
    EXTDEPS_PARSE_MEMO.with(|memo| {
        memo.borrow_mut()
            .insert(memo_key, (content_hash, parsed.clone()));
    });
    parsed
}

pub struct OperationArgvDeclaration {
    source: ExtdepsParsedModule,
    pub argv: Rc<im::Vector<Rc<crate::v1_std_core::Node>>>,
    pub declared_inputs: Vec<(String, Option<Rc<crate::v1_std_core::Node>>)>,
    pub source_indices: Rc<HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
}

impl OperationArgvDeclaration {
    pub(crate) fn static_argument(&self, node: &Rc<crate::v1_std_core::Node>) -> Option<String> {
        transport_word::word(&self.source, node, |name| {
            self.declared_inputs.iter().any(|(input, _)| input == name)
        })
    }
}

fn operation_declared_inputs(
    op: &Rc<crate::v1_std_core::Node>,
    source_indices: &Rc<HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
) -> Vec<(String, Option<Rc<crate::v1_std_core::Node>>)> {
    op.params
        .iter()
        .map(|p| {
            let name = crate::v1_std_core::param_node_name_at(p.clone(), source_indices.clone());
            let default = p.children.get(1).cloned();
            (name, default)
        })
        .collect()
}

pub fn shell_transport_operation_declaration(
    path: &str,
    service: &str,
    operation: &str,
) -> Option<OperationArgvDeclaration> {
    let (module, items, source_indices) = parse_extdeps_module_items(path);
    for item in items.iter() {
        if item.name != service {
            continue;
        }
        let fallback_transport = if let Some(t) = item.transport.as_ref() {
            t.clone()
        } else {
            crate::v1_std_core::undeclared_transport_node(
                Rc::new(
                    crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic,
                ),
                item.span.clone(),
            )
        };
        for op in item.children.iter() {
            if op.name != operation {
                continue;
            }
            let eff = crate::v1_compiler_emit::effective_operation_transport(
                op.clone(),
                fallback_transport.clone(),
            );
            if !crate::v1_std_core::is_shell_transport(eff.clone()) {
                return None;
            }
            return Some(OperationArgvDeclaration {
                source: (module.clone(), items.clone(), source_indices.clone()),
                argv: eff.children.clone(),
                declared_inputs: operation_declared_inputs(op, &source_indices),
                source_indices,
            });
        }
    }
    None
}

pub struct ShellTransportOperationCensusRow {
    pub path: String,
    pub service: String,
    pub operation: String,
    pub declared_inputs: Vec<String>,
    pub argv_input_refs: Vec<String>,
    pub executable_input_refs: Vec<String>,
}

fn collect_argv_input_refs(
    node: &Rc<crate::v1_std_core::Node>,
    source_indices: &Rc<HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
    out: &mut Vec<String>,
) {
    use crate::v1_std_core::{expr_var_name_at, ExprData, StringPart};
    match node.expr_data.as_ref() {
        ExprData::ExprVar { .. } => {
            let name = expr_var_name_at(node.clone(), source_indices.clone());
            if !name.is_empty() && !out.contains(&name) {
                out.push(name);
            }
        }
        ExprData::ExprStringInterp => {
            for part in crate::v1_compiler_emit::extract_string_interp_parts(node.clone()).iter() {
                if let StringPart::Interpolation { expr } = part.as_ref() {
                    collect_argv_input_refs(expr, source_indices, out);
                }
            }
        }
        _ => {}
    }
}

fn collect_expression_var_reads(
    node: &Rc<crate::v1_std_core::Node>,
    source_indices: &Rc<HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
    out: &mut Vec<String>,
) {
    use crate::v1_std_core::{expr_var_name_at, ExprData, StringPart};
    if let ExprData::ExprVar { .. } = node.expr_data.as_ref() {
        let name = expr_var_name_at(node.clone(), source_indices.clone());
        if !name.is_empty() && !out.contains(&name) {
            out.push(name);
        }
    }
    if let ExprData::ExprStringInterp = node.expr_data.as_ref() {
        for part in crate::v1_compiler_emit::extract_string_interp_parts(node.clone()).iter() {
            if let StringPart::Interpolation { expr } = part.as_ref() {
                collect_expression_var_reads(expr, source_indices, out);
            }
        }
    }
    for child in node.children.iter() {
        collect_expression_var_reads(child, source_indices, out);
    }
}

fn dag_source_files_under(root: &std::path::Path, out: &mut Vec<std::path::PathBuf>) {
    let Ok(entries) = std::fs::read_dir(root) else {
        return;
    };
    let mut paths: Vec<std::path::PathBuf> = entries.flatten().map(|e| e.path()).collect();
    paths.sort();
    for p in paths {
        if p.is_dir() {
            dag_source_files_under(&p, out);
        } else if p.extension().and_then(|s| s.to_str()) == Some("dag") {
            out.push(p);
        }
    }
}

fn source_may_declare_shell_transport(text: &str) -> bool {
    let bytes = text.as_bytes();
    let mut at = 0usize;
    while let Some(found) = text[at..].find("transport") {
        let mut i = at + found + "transport".len();
        while i < bytes.len() && (bytes[i] == b' ' || bytes[i] == b'\t') {
            i += 1;
        }
        if text[i..].starts_with("shell") {
            return true;
        }
        at = at + found + "transport".len();
    }
    false
}

pub fn shell_transport_operation_rows() -> Vec<ShellTransportOperationCensusRow> {
    let root = workspace_root();
    let mut files: Vec<std::path::PathBuf> = Vec::new();
    for sub in ["dag", "src/v2"] {
        dag_source_files_under(&root.join(sub), &mut files);
    }
    let mut rows: Vec<ShellTransportOperationCensusRow> = Vec::new();
    for file in files.iter() {
        let Ok(text) = std::fs::read_to_string(file) else {
            continue;
        };
        if !source_may_declare_shell_transport(&text) {
            continue;
        }
        let Ok(rel) = file.strip_prefix(&root) else {
            continue;
        };
        let rel = rel.to_string_lossy().to_string();
        let (_module, items, source_indices) = parse_extdeps_module_items(&rel);
        for item in items.iter() {
            for op in item.children.iter() {
                let Some(transport) = op
                    .transport
                    .clone()
                    .or_else(|| item.transport.clone())
                    .filter(|t| crate::v1_std_core::is_shell_transport(t.clone()))
                else {
                    continue;
                };
                let mut argv_input_refs: Vec<String> = Vec::new();
                for argv_node in transport.children.iter() {
                    collect_argv_input_refs(argv_node, &source_indices, &mut argv_input_refs);
                }
                let mut executable_input_refs: Vec<String> = Vec::new();
                if let Some(executable) = transport.children.iter().next() {
                    collect_expression_var_reads(
                        executable,
                        &source_indices,
                        &mut executable_input_refs,
                    );
                    let declared = operation_declared_inputs(op, &source_indices);
                    executable_input_refs.retain(|name| {
                        declared
                            .iter()
                            .any(|(declared_name, _)| declared_name == name)
                    });
                }
                rows.push(ShellTransportOperationCensusRow {
                    path: rel.clone(),
                    service: item.name.clone(),
                    operation: op.name.clone(),
                    declared_inputs: operation_declared_inputs(op, &source_indices)
                        .into_iter()
                        .map(|(name, _)| name)
                        .collect(),
                    argv_input_refs,
                    executable_input_refs,
                });
            }
        }
    }
    rows
}

fn extdeps_literal_string_value(node: &Rc<crate::v1_std_core::Node>) -> Option<String> {
    use crate::v1_std_core::{ExprData, LiteralValue};
    match node.expr_data.as_ref() {
        ExprData::ExprLiteral { value } => match value.as_ref() {
            LiteralValue::LitStr { value } => Some(value.clone()),
            _ => None,
        },
        _ => None,
    }
}

fn extdeps_record_field_value(
    record: &Rc<crate::v1_std_core::Node>,
    field_name: &str,
    source_indices: &Rc<HashMap<String, Rc<crate::v1_std_core::NewlineIndex>>>,
) -> Option<Rc<crate::v1_std_core::Node>> {
    use crate::v1_std_core::{field_init_node_name_at, field_init_node_value, ExprData};
    if !matches!(record.expr_data.as_ref(), ExprData::ExprRecordLit { .. }) {
        return None;
    }
    for field_init in record.children.iter() {
        let name = field_init_node_name_at(field_init.clone(), source_indices.clone());
        if name == field_name {
            return Some(field_init_node_value(field_init.clone()));
        }
    }
    None
}


#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredRestTransportOp {
    pub service: String,
    pub name: String,
    pub method: String,
    pub path: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RestTransportFactError {
    MissingServiceScope { operation: String },
    MissingMethodProperty { service: String, operation: String },
    MissingPathProperty { service: String, operation: String },
}

impl std::fmt::Display for RestTransportFactError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            RestTransportFactError::MissingServiceScope { operation } => {
                write!(
                    f,
                    "REST transport without enclosing service scope (operation={operation})"
                )
            }
            RestTransportFactError::MissingMethodProperty { service, operation } => {
                write!(
                    f,
                    "missing method on rest transport for {service}::{operation}"
                )
            }
            RestTransportFactError::MissingPathProperty { service, operation } => {
                write!(
                    f,
                    "missing path on rest transport for {service}::{operation}"
                )
            }
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RestTransportCollectResult {
    pub ops: Vec<DeclaredRestTransportOp>,
    pub errors: Vec<RestTransportFactError>,
}

fn rest_transport_field_string(
    props: Rc<im::Vector<Rc<Node>>>,
    prop_name: String,
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> Option<String> {
    use crate::v1_std_core::{find_property, find_property_string, ExprData};
    find_property_string(props.clone(), prop_name.clone(), source_indices.clone()).or_else(|| {
        let n = find_property(props, prop_name, source_indices.clone())?;
        match (*n.expr_data).clone() {
            ExprData::ExprVar { .. } => {
                let s = authored_name_at(source_indices, n);
                if s.is_empty() {
                    None
                } else {
                    Some(s)
                }
            }
            _ => None,
        }
    })
}

pub fn collect_rest_transport_operations(
    module: &Rc<Node>,
    source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> RestTransportCollectResult {
    use crate::v1_std_core::{
        is_rest_transport, transport_method_key, transport_path_template_key,
    };
    let mut out = Vec::new();
    let mut errors = Vec::new();
    fn walk(
        n: &Rc<Node>,
        source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
        service_ctx: Option<String>,
        out: &mut Vec<DeclaredRestTransportOp>,
        errors: &mut Vec<RestTransportFactError>,
    ) {
        let ctx_for_children = match &n.transport {
            Some(t)
                if !is_rest_transport(t.clone(), source_indices.clone()) && !n.name.is_empty() =>
            {
                Some(n.name.clone())
            }
            _ => service_ctx.clone(),
        };

        if let Some(t) = &n.transport {
            if is_rest_transport(t.clone(), source_indices.clone()) {
                let Some(svc) = service_ctx.clone() else {
                    errors.push(RestTransportFactError::MissingServiceScope {
                        operation: n.name.clone(),
                    });
                    for c in n.children.iter() {
                        walk(
                            c,
                            source_indices.clone(),
                            ctx_for_children.clone(),
                            out,
                            errors,
                        );
                    }
                    return;
                };
                let method = rest_transport_field_string(
                    t.properties.clone(),
                    transport_method_key(),
                    source_indices.clone(),
                );
                let Some(method) = method else {
                    errors.push(RestTransportFactError::MissingMethodProperty {
                        service: svc.clone(),
                        operation: n.name.clone(),
                    });
                    for c in n.children.iter() {
                        walk(
                            c,
                            source_indices.clone(),
                            ctx_for_children.clone(),
                            out,
                            errors,
                        );
                    }
                    return;
                };
                let path = rest_transport_field_string(
                    t.properties.clone(),
                    transport_path_template_key(),
                    source_indices.clone(),
                );
                let Some(path) = path else {
                    errors.push(RestTransportFactError::MissingPathProperty {
                        service: svc.clone(),
                        operation: n.name.clone(),
                    });
                    for c in n.children.iter() {
                        walk(
                            c,
                            source_indices.clone(),
                            ctx_for_children.clone(),
                            out,
                            errors,
                        );
                    }
                    return;
                };
                out.push(DeclaredRestTransportOp {
                    service: svc,
                    name: n.name.clone(),
                    method,
                    path,
                });
            }
        }

        for c in n.children.iter() {
            walk(
                c,
                source_indices.clone(),
                ctx_for_children.clone(),
                out,
                errors,
            );
        }
    }
    walk(module, source_indices, None, &mut out, &mut errors);
    RestTransportCollectResult { ops: out, errors }
}


type WireSerializeResult<T> = Result<T, String>;

pub fn resolve_coproduct_wire_policy(
    coproduct_name: &str,
    modules: &[Rc<TypedModule>],
    source_indices: &HashMap<String, Rc<NewlineIndex>>,
) -> Option<Rc<crate::v1_compiler_emit_rust::RustEnumWireSerde>> {
    use crate::v1_compiler_emit_rust::resolve_local_coproduct_wire_policy;
    use crate::v1_std_core::module_imports;
    let si = Rc::new(source_indices.clone());
    let mut matches: Vec<Rc<crate::v1_compiler_emit_rust::RustEnumWireSerde>> = Vec::new();
    for tm in modules {
        let imports = module_imports(tm.module.clone());
        if let Some(local) = resolve_local_coproduct_wire_policy(
            coproduct_name.to_string(),
            false,
            tm.items.clone(),
            imports,
            si.clone(),
        ) {
            if local.error_message.is_none() {
                matches.push(local);
            }
        }
    }
    if matches.is_empty() {
        None
    } else if matches.len() == 1 {
        Some(matches[0].clone())
    } else {
        let first = &matches[0];
        if matches.iter().all(|m| m == first) {
            Some(first.clone())
        } else {
            None
        }
    }
}

fn wire_resolve_sym(ctx: &v1_interpreter::InterpContext, sym: v1_interpreter::Symbol) -> String {
    ctx.resolve(sym)
}

pub fn value_to_wire_json(
    val: &v1_interpreter::Value,
    ctx: &v1_interpreter::InterpContext,
) -> WireSerializeResult<serde_json::Value> {
    crate::v1_interpreter::value_depth_guarded(|| {
        match val {
            v1_interpreter::Value::Variant {
                type_name,
                variant_name,
                fields,
            } if wire_resolve_sym(ctx, *type_name) == "Optional" => {
                match wire_resolve_sym(ctx, *variant_name).as_str() {
                    "Absent" => Ok(serde_json::Value::Null),
                    "Present" => match fields
                        .iter()
                        .find(|(k, _)| wire_resolve_sym(ctx, *k) == "value")
                    {
                        Some((_, v)) => value_to_wire_json(v, ctx),
                        None => Err("Optional.Present carries no `value` field".to_string()),
                    },
                    other => Err(format!("Optional has no variant `{other}`")),
                }
            }
            v1_interpreter::Value::Variant {
                type_name,
                variant_name,
                fields,
            } => serialize_variant_to_wire_json(
                &wire_resolve_sym(ctx, *type_name),
                &wire_resolve_sym(ctx, *variant_name),
                fields,
                ctx,
            ),
            v1_interpreter::Value::Null => Ok(serde_json::Value::Null),
            v1_interpreter::Value::Bool(b) => Ok(serde_json::Value::Bool(*b)),
            v1_interpreter::Value::Int(n) => Ok(serde_json::json!(*n)),
            v1_interpreter::Value::Float(f) => Ok(serde_json::json!(*f)),
            Value::Str(s) => {
                if s.starts_with('[') || s.starts_with('{') {
                    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(s) {
                        let _inlined = crate::v1_interpreter::claim_json_nesting(
                            crate::v1_interpreter::json_container_depth(&parsed),
                            "",
                        )?;
                        return Ok(parsed);
                    }
                }
                Ok(serde_json::Value::String(s.to_string()))
            }
            v1_interpreter::Value::List(items) => {
                let _array = crate::v1_interpreter::claim_json_nesting(1, "")?;
                let mut arr = Vec::with_capacity(items.len());
                for (i, item) in items.iter().enumerate() {
                    let _at = crate::v1_interpreter::claim_json_nesting(0, &format!("[{i}]"))?;
                    arr.push(value_to_wire_json(item, ctx)?);
                }
                Ok(serde_json::Value::Array(arr))
            }
            v1_interpreter::Value::Set(members) => {
                let _array = crate::v1_interpreter::claim_json_nesting(1, "[]")?;
                Ok(serde_json::Value::Array(
                    members
                        .iter()
                        .map(|s| serde_json::Value::String(s.clone()))
                        .collect(),
                ))
            }
            v1_interpreter::Value::Map(m) => {
                let _object = crate::v1_interpreter::claim_json_nesting(1, "")?;
                let mut obj = serde_json::Map::new();
                for (k, v) in m.spine().iter() {
                    let key = match k.value_ref() {
                        Value::Str(s) => s.to_string(),
                        other => {
                            return Err(format!(
                            "cannot serialize map with non-string key to JSON (got {other:?} key)"
                        ))
                        }
                    };
                    let _at = crate::v1_interpreter::claim_json_nesting(0, &format!(".{key}"))?;
                    obj.insert(key, value_to_wire_json(v, ctx)?);
                }
                Ok(serde_json::Value::Object(obj))
            }
            v1_interpreter::Value::Record { type_name, fields } => {
                let record_type = wire_resolve_sym(ctx, *type_name);
                let _object = crate::v1_interpreter::claim_json_nesting(1, "")?;
                let mut obj = serde_json::Map::new();
                for (k, v) in fields.iter() {
                    let _at = crate::v1_interpreter::claim_json_nesting(
                        0,
                        &format!(".{}", wire_resolve_sym(ctx, *k)),
                    )?;
                    let encoded = value_to_wire_json(v, ctx)?;
                    if encoded.is_null() {
                        continue;
                    }
                    let key = v1_interpreter::record_field_wire_key(
                        ctx,
                        &record_type,
                        &wire_resolve_sym(ctx, *k),
                    );
                    obj.insert(key, encoded);
                }
                Ok(serde_json::Value::Object(obj))
            }
            v1_interpreter::Value::Unit => Ok(serde_json::Value::Null),
            v1_interpreter::Value::Closure { .. } => {
                Ok(serde_json::Value::String("<closure>".to_string()))
            }
            v1_interpreter::Value::Fn { node } => {
                Ok(serde_json::Value::String(format!("<fn {}>", node.name)))
            }
        }
    })
}

fn serialize_variant_to_wire_json(
    type_name: &str,
    variant_name: &str,
    fields: &[(v1_interpreter::Symbol, v1_interpreter::Value)],
    ctx: &v1_interpreter::InterpContext,
) -> WireSerializeResult<serde_json::Value> {
    use crate::v1_compiler_emit_rust::{
        data_path_wire_variant_tag, policy_is_string_variant, policy_is_untagged,
        policy_serde_tag_field, rust_tagged_object_policy,
    };
    let policy = resolve_coproduct_wire_policy(
        type_name,
        &ctx.modules.iter().cloned().collect::<std::vec::Vec<_>>(),
        ctx.source_indices.as_ref(),
    )
    .unwrap_or_else(|| rust_tagged_object_policy());

    if policy.error_message.is_some() {
        return Err(policy
            .error_message
            .clone()
            .unwrap_or_else(|| format!("wire policy error for coproduct {type_name}")));
    }

    if policy_is_untagged(policy.clone()) {
        return serialize_untagged_variant(fields, ctx);
    }

    if policy_is_string_variant(policy.clone()) {
        let tag = data_path_wire_variant_tag(variant_name.to_string(), policy.clone())
            .ok_or_else(|| format!("no wire tag for string variant {type_name}::{variant_name}"))?;
        return Ok(serde_json::Value::String(tag));
    }

    if let Some(tag_field) = policy_serde_tag_field(policy.clone()) {
        let wire_tag = data_path_wire_variant_tag(variant_name.to_string(), policy.clone())
            .ok_or_else(|| {
                format!("no wire tag for internally-tagged variant {type_name}::{variant_name}")
            })?;
        let _object = crate::v1_interpreter::claim_json_nesting(1, "")?;
        let mut obj = serde_json::Map::new();
        obj.insert(tag_field, serde_json::Value::String(wire_tag));
        for (k, v) in fields.iter() {
            if matches!(v, v1_interpreter::Value::Null) {
                continue;
            }
            let name = wire_resolve_sym(ctx, *k);
            let _at = crate::v1_interpreter::claim_json_nesting(0, &format!(".{name}"))?;
            obj.insert(name, value_to_wire_json(v, ctx)?);
        }
        return Ok(serde_json::Value::Object(obj));
    }

    let tag_key = policy_serde_tag_field(policy.clone()).unwrap_or_else(|| "_variant".to_string());
    let default_tag = data_path_wire_variant_tag(variant_name.to_string(), policy.clone())
        .ok_or_else(|| format!("no wire tag for variant {type_name}::{variant_name}"))?;
    let _object = crate::v1_interpreter::claim_json_nesting(1, "")?;
    let mut obj = serde_json::Map::new();
    obj.insert(tag_key, serde_json::Value::String(default_tag));
    for (k, v) in fields.iter() {
        if matches!(v, v1_interpreter::Value::Null) {
            continue;
        }
        let name = wire_resolve_sym(ctx, *k);
        let _at = crate::v1_interpreter::claim_json_nesting(0, &format!(".{name}"))?;
        obj.insert(name, value_to_wire_json(v, ctx)?);
    }
    Ok(serde_json::Value::Object(obj))
}

fn serialize_untagged_variant(
    fields: &[(v1_interpreter::Symbol, v1_interpreter::Value)],
    ctx: &v1_interpreter::InterpContext,
) -> WireSerializeResult<serde_json::Value> {
    let mut values: Vec<serde_json::Value> = fields
        .iter()
        .map(|(_, v)| v)
        .filter(|v| !matches!(v, v1_interpreter::Value::Null))
        .map(|v| value_to_wire_json(v, ctx))
        .collect::<Result<Vec<_>, _>>()?;
    match values.len() {
        0 => Ok(serde_json::Value::Null),
        1 => Ok(values.remove(0)),
        _ => {
            let _object = crate::v1_interpreter::claim_json_nesting(1, "")?;
            let mut obj = serde_json::Map::new();
            for (k, v) in fields.iter() {
                if matches!(v, v1_interpreter::Value::Null) {
                    continue;
                }
                let name = wire_resolve_sym(ctx, *k);
                let _at = crate::v1_interpreter::claim_json_nesting(0, &format!(".{name}"))?;
                obj.insert(name, value_to_wire_json(v, ctx)?);
            }
            Ok(serde_json::Value::Object(obj))
        }
    }
}

#[cfg(test)]
mod process_resolve_store_tests {
    use super::*;

    #[test]
    fn process_resolve_store_dedupes_repeat_resolve() {
        let dir = workspace_root()
            .join("target")
            .join(format!("gunbc-resolve-store-test-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("create fixture dir");
        std::fs::write(
            dir.join("store_probe.dag"),
            "module store_probe\n\nfn probe() -> Bool {\n  true\n}\n",
        )
        .expect("write fixture module");
        let roots = vec![dir.to_string_lossy().into_owned()];
        let entry = dir.join("store_probe.dag").to_string_lossy().into_owned();

        let before = entry_resolve::whole_pool_index_builds_on_this_thread();
        let (first, indices) = resolve_required_lane_graph(&roots, &entry).expect("cold demand");
        assert_eq!(
            entry_resolve::whole_pool_index_builds_on_this_thread(),
            before
        );

        let (oracle, _) =
            resolve_entry_graph(&roots, &entry).expect("independent whole-pool resolve");
        assert!(!Rc::ptr_eq(&first, &oracle));
        let (again, again_indices) =
            resolve_required_lane_graph(&roots, &entry).expect("warm demand");
        assert!(Rc::ptr_eq(&first, &again));
        assert!(Rc::ptr_eq(&indices, &again_indices));
        let _ = std::fs::remove_dir_all(&dir);
    }
}

#[cfg(test)]
mod peel_alias_fixpoint_termination {
    #[test]
    fn peel_terminates_at_resolve_fixpoint() {
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let span = crate::v1_std_core::kernel_span("PeelFixpointProbe".to_string());
            let elem = crate::v1_std_core::leaf_node_with_span(
                std::rc::Rc::new(
                    crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic,
                ),
                "PeelFixpointElem".to_string(),
                crate::v1_std_core::kernel_span("PeelFixpointElem".to_string()),
            );
            let base = crate::v1_std_core::leaf_node_with_span(
                std::rc::Rc::new(
                    crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic,
                ),
                "PeelFixpointProbe".to_string(),
                span,
            );
            let n = std::rc::Rc::new(crate::v1_std_core::Node {
                children: std::rc::Rc::new(im::vector![elem]),
                ..(*base).clone()
            });
            let census_binding = std::rc::Rc::new(crate::v1_compiler_infer_env::TypeBinding {
                name: "PeelFixpointProbe".to_string(),
                resolved: n.clone(),
                provenance: std::rc::Rc::new(
                    crate::std_induction::SubValueRelation::SubValueUnknown,
                ),
                alias_rhs: None,
            });
            let global_bare = crate::v1_rt::rc_map_insert(
                crate::v1_rt::rc_empty_map(),
                "PeelFixpointProbe".to_string(),
                std::rc::Rc::new(
                    crate::v1_compiler_infer_env::GlobalBareLookupState::GlobalBareUniqueBinding {
                        module_path: "".to_string(),
                        binding: census_binding,
                    },
                ),
            );
            let empty_index = crate::v1_compiler_infer_env::empty_symbol_index();
            let symbol_index = std::rc::Rc::new(crate::v1_compiler_infer_env::SymbolIndex {
                entries: empty_index.entries.clone(),
                global_bare,
                services: empty_index.services.clone(),
                transparent_alias_rep: empty_index.transparent_alias_rep.clone(),
                alias_cycles: empty_index.alias_cycles.clone(),
                type_head_exposures: empty_index.type_head_exposures.clone(),
                file_modules: empty_index.file_modules.clone(),
                module_named_imports: empty_index.module_named_imports.clone(),
                module_imports: empty_index.module_imports.clone(),
            });
            let env = std::rc::Rc::new(crate::v1_compiler_infer_env::TypeEnv {
                module_path: "".to_string(),
                bindings: crate::v1_rt::rc_empty_map(),
                str_bindings: crate::v1_rt::rc_empty_map(),
                ancestry_str_bindings: crate::v1_rt::rc_empty_map(),
                parents: std::rc::Rc::new(im::vector![]),
                recursive_types: std::rc::Rc::new(im::vector![]),
                recursive_type_set: crate::v1_rt::rc_empty_map(),
                inductive_fields: crate::v1_rt::rc_empty_map(),
                source_indices: crate::v1_rt::rc_empty_map(),
                intern_table: crate::v1_std_core::empty_intern_table(),
                source_visible_names: crate::v1_rt::rc_empty_map(),
                authored_import_names: crate::v1_rt::rc_empty_map(),
                symbol_index,
                unit_variant_index: crate::v1_rt::rc_empty_map(),
                unit_variant_index_observed: false,
                equality_by_target: crate::v1_rt::rc_empty_map(),
            });
            let before_projection = crate::v1_compiler_infer_resolve::resolve_node(
                n.clone(),
                env.clone(),
                "peel_fixpoint_probe".to_string(),
            );
            let out = crate::v1_compiler_infer::peel_alias_once_for_field_access(
                n.clone(),
                env.clone(),
                "peel_fixpoint_probe".to_string(),
            );
            let termination_probe = (out.resolved.name.clone(), out.resolved == n);
            let refusal_count = out
                .diagnostics
                .iter()
                .filter(|d| {
                    matches!(
                        *d.diagnostic,
                        crate::v1_std_core::CompilerDiagnostic::UnresolvedType { .. }
                            | crate::v1_std_core::CompilerDiagnostic::UnitVariantPhantomIdentityEvidenceUnavailable { .. }
                    )
                })
                .count();
            let unavailable_evidence_count = out
                .diagnostics
                .iter()
                .filter(|d| {
                    matches!(
                        &*d.diagnostic,
                        crate::v1_std_core::CompilerDiagnostic::UnitVariantPhantomIdentityEvidenceUnavailable { .. }
                    )
                })
                .count();
            let retired_count = before_projection
                .diagnostics
                .iter()
                .filter(|before| !out.diagnostics.iter().any(|after| after == *before))
                .count();

            let plain_int = crate::v1_std_core::leaf_node_with_span(
                std::rc::Rc::new(
                    crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic,
                ),
                "Int".to_string(),
                crate::v1_std_core::kernel_span("Int".to_string()),
            );
            let quiet = crate::v1_compiler_infer::peel_alias_once_for_field_access(
                plain_int,
                env.clone(),
                "peel_quiet_probe".to_string(),
            );
            let quiet_diagnostic_count = quiet.diagnostics.len();

            let keeps_child_phantom = out.diagnostics.iter().any(|d| {
                matches!(
                    &*d.diagnostic,
                    crate::v1_std_core::CompilerDiagnostic::UnitVariantPhantomIdentityEvidenceUnavailable { name, .. }
                        if name == "PeelFixpointElem"
                )
            });
            let _ = tx.send((
                termination_probe,
                quiet_diagnostic_count,
                refusal_count,
                unavailable_evidence_count,
                retired_count,
                keeps_child_phantom,
            ));
        });
        let (
            (name, is_fixpoint),
            quiet_diagnostic_count,
            refusal_count,
            unavailable_evidence_count,
            retired_count,
            keeps_child_phantom,
        ) = rx.recv_timeout(std::time::Duration::from_secs(30)).expect(
            "peel_alias_once_for_field_access did not terminate within 30s — the \
                 peel stopped terminating (see the coverage-gap note: this fixture no longer reaches the once == n guard)",
        );
        assert_eq!(name, "PeelFixpointProbe");
        assert_eq!(
            quiet_diagnostic_count, 0,
            "a legitimate non-alias probe miss must stay quiet"
        );
        assert_eq!(
            refusal_count, 1,
            "the fixture has exactly one genuinely unresolvable name — the child \
             PeelFixpointElem (not a global bare name) — so exactly one typed resolver \
             refusal must survive the speculative peel and remain countable. The head \
             PeelFixpointProbe resolves via global_bare to itself (the fixpoint) and must \
             NOT fire a refusal. (Before #13939 the one-child resolver arm returned the \
             child's diagnostics on an UNSTAMPED result, so the peel iterated again, resolved \
             the child a second time and concatenated a DUPLICATE child refusal; the former \
             literal 2 pinned that double resolution. #13939 stamps the result's inferred \
             field, so the peel finishes after one resolver call and the child refusal is \
             counted once.)"
        );
        assert_eq!(
            unavailable_evidence_count, 1,
            "the single surviving resolver refusal is the unobserved marker census \
             (UnitVariantPhantomIdentityEvidenceUnavailable) for PeelFixpointElem and must \
             remain a distinct typed refusal"
        );
        assert!(
            keeps_child_phantom,
            "the refusal the peel must keep is the UnitVariantPhantomIdentityEvidenceUnavailable \
             for the unresolvable child PeelFixpointElem"
        );
        assert_eq!(
            retired_count, 0,
            "diagnostic propagation may reveal resolver identities but must retire none"
        );
        let _ = is_fixpoint;
    }

    #[test]
    fn peel_refusals_reach_compile_result_through_inference_consumers() {
        let source = r#"module peel_consumer_probe

type FieldAlias<T> = FieldAlias<T>
type RecordAlias<T> = RecordAlias<T>

fn field_probe(x: FieldAlias<Int>) -> Int {
  x.value
}

fn record_probe() -> Int {
  let x = RecordAlias { value: 1 }
  1
}
"#;
        let result = crate::v1_compiler_compile::compile_sources(
            std::rc::Rc::new(im::vector![std::rc::Rc::new(
                crate::v1_compiler_compile::SourceFile {
                    path: "peel_consumer_probe.dag".to_string(),
                    content: source.to_string(),
                },
            )]),
            crate::v1_compiler_artifact::RenderTarget::Dag,
        );
        let resolution_depth_subjects: Vec<String> = result
            .diagnostics
            .iter()
            .filter_map(|d| match &*d.diagnostic {
                crate::v1_std_core::CompilerDiagnostic::InternalError { message, .. }
                    if message
                        .starts_with("internal: type resolution exceeded depth 100 for '") =>
                {
                    Some(message.clone())
                }
                _ => None,
            })
            .collect();
        let field_alias_count = resolution_depth_subjects
            .iter()
            .filter(|message| message.ends_with("'FieldAlias'"))
            .count();
        let record_alias_count = resolution_depth_subjects
            .iter()
            .filter(|message| message.ends_with("'RecordAlias'"))
            .count();
        assert_eq!(
            field_alias_count, 4,
            "field-access alias refusals must reach CompileResult.diagnostics"
        );
        assert_eq!(
            record_alias_count, 3,
            "record-literal alias refusals must reach CompileResult.diagnostics"
        );
    }
}

#[cfg(test)]
mod sigs_env_flat_parents {
    use std::rc::Rc;

    fn w2_sig(fn_name: &str, marker: &str) -> Rc<crate::v1_compiler_infer_sigs::ResolvedFuncSig> {
        Rc::new(crate::v1_compiler_infer_sigs::ResolvedFuncSig {
            name: fn_name.to_string(),
            params: Rc::new(im::vector![]),
            resolved_formals: Rc::new(
                crate::v1_compiler_infer_sigs::ResolvedFormals::KernelGroundedFormals {
                    formals: Rc::new(im::vector![]),
                },
            ),
            inferred: crate::v1_std_core::leaf_node_with_span(
                std::rc::Rc::new(
                    crate::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic,
                ),
                marker.to_string(),
                crate::v1_std_core::kernel_span(marker.to_string()),
            ),
            output_provenance: Rc::new(im::vector![]),
            variant_provenance: crate::v1_rt::rc_empty_map(),
        })
    }

    fn w2_env(
        name: &str,
        sigs: &[(&str, &str)],
        direct: Vec<Rc<crate::v1_compiler_infer_sigs::ResolvedFuncEnv>>,
    ) -> Rc<crate::v1_compiler_infer_sigs::ResolvedFuncEnv> {
        let mut local = crate::v1_rt::rc_empty_map();
        for (f, m) in sigs {
            local = crate::v1_rt::rc_map_insert(local, f.to_string(), w2_sig(f, m));
        }
        Rc::new(crate::v1_compiler_infer_sigs::ResolvedFuncEnv {
            name: name.to_string(),
            local,
            parents: crate::v1_compiler_infer_sigs::flatten_parent_envs(Rc::new(
                direct.into_iter().collect(),
            )),
        })
    }

    #[test]
    fn flat_parents_diamond_dedups_to_distinct_modules_and_lookup_terminates() {
        const K: usize = 64;
        let (tx, rx) = std::sync::mpsc::channel();
        std::thread::spawn(move || {
            let mut prev = w2_env("base", &[("bottom_fn", "FromBase")], vec![]);
            for i in 1..=K {
                let a = w2_env(&format!("a{i}"), &[], vec![prev.clone()]);
                let b = w2_env(&format!("b{i}"), &[], vec![prev.clone()]);
                prev = w2_env(&format!("j{i}"), &[], vec![a, b]);
            }
            let deep_hit =
                super::test_sig_or_none(crate::v1_compiler_infer_sigs::lookup_resolved_sig(
                    prev.clone(),
                    "bottom_fn".to_string(),
                ));
            let miss = super::test_sig_or_none(crate::v1_compiler_infer_sigs::lookup_resolved_sig(
                prev.clone(),
                "absent_fn".to_string(),
            ));
            let _ = tx.send((
                prev.parents.len(),
                deep_hit.map(|s| s.inferred.name.clone()),
                miss.is_none(),
            ));
        });
        let (flat_len, deep_hit, miss_is_none) =
            rx.recv_timeout(std::time::Duration::from_secs(30)).expect(
                "flat sigs-env construction/lookup did not terminate within 30s — \
                 the closure is being walked or built per-path again (dedup or \
                 flat-scan regressed; pre-fix this fixture is 2^64 paths)",
            );
        assert_eq!(
            flat_len,
            3 * K,
            "flat parents must hold DISTINCT closure modules (3K for the diamond tower), never path counts"
        );
        assert_eq!(deep_hit.as_deref(), Some("FromBase"));
        assert!(
            miss_is_none,
            "absent name must resolve to None, not a diagnostic or a hang"
        );
    }

    #[test]
    fn flat_parents_preserve_deep_first_last_import_first_shadowing() {
        struct PolicyGuard(bool);
        impl Drop for PolicyGuard {
            fn drop(&mut self) {
                crate::v1_rt::name_resolution_policy_set_namespace_only(self.0);
            }
        }
        let _policy = PolicyGuard(crate::v1_rt::name_resolution_policy_is_namespace_only());
        crate::v1_rt::name_resolution_policy_set_namespace_only(false);

        let read = |env: &Rc<crate::v1_compiler_infer_sigs::ResolvedFuncEnv>, f: &str| {
            super::test_sig_or_none(crate::v1_compiler_infer_sigs::lookup_resolved_sig(
                env.clone(),
                f.to_string(),
            ))
            .map(|s| s.inferred.name.clone())
        };

        let b = w2_env("b", &[("f", "FromB"), ("g", "FromBg")], vec![]);
        let c = w2_env("c", &[("f", "FromC")], vec![]);
        let m = w2_env("m", &[], vec![b.clone(), c.clone()]);
        assert_eq!(
            read(&m, "f").as_deref(),
            Some("FromC"),
            "last direct import wins"
        );
        let flat_names: Vec<String> = m.parents.iter().map(|p| p.name.clone()).collect();
        assert_eq!(flat_names, vec!["c".to_string(), "b".to_string()]);

        let d = w2_env("d", &[("g", "FromD")], vec![]);
        let c2 = w2_env("c2", &[], vec![d]);
        let m2 = w2_env("m2", &[], vec![b.clone(), c2]);
        assert_eq!(
            read(&m2, "g").as_deref(),
            Some("FromD"),
            "closure of the last import must beat the same name directly in an earlier import (deep-first order)"
        );

        let own = w2_env("own", &[("f", "FromSelf")], vec![b, c]);
        assert_eq!(
            read(&own, "f").as_deref(),
            Some("FromSelf"),
            "own local shadows all parents"
        );

        crate::v1_rt::name_resolution_policy_set_namespace_only(true);
        assert_eq!(
            read(&m, "f"),
            None,
            "namespace-only must refuse the 2-parent homonym, never first-hit it"
        );
        assert_eq!(
            read(&m2, "g"),
            None,
            "namespace-only must refuse the closure-vs-direct homonym, never order-pick it"
        );
        assert_eq!(
            read(&own, "f").as_deref(),
            Some("FromSelf"),
            "own local is unique on the chain and must still resolve under namespace-only"
        );
    }

    #[test]
    fn resolve_func_sigs_stores_flat_named_parents() {
        let b = w2_env("dep.b", &[("f", "FromB")], vec![]);
        let c = w2_env("dep.c", &[], vec![b.clone()]);
        let result = crate::v1_compiler_infer_sigs::resolve_func_sigs(
            crate::v1_rt::rc_empty_map(),
            Rc::new([b, c].into_iter().collect()),
            Rc::new(im::vector![]),
            "top.module".to_string(),
            crate::v1_rt::rc_empty_map(),
        );
        assert_eq!(result.func_env.name, "top.module");
        let flat_names: Vec<String> = result
            .func_env
            .parents
            .iter()
            .map(|p| p.name.clone())
            .collect();
        assert_eq!(
            flat_names,
            vec!["dep.c".to_string(), "dep.b".to_string()],
            "resolve_func_sigs must store the flattened, deduped closure (c's closure contains b; dedup keeps the first occurrence)"
        );
        assert!(
            result.func_env.parents.iter().all(|p| !p.name.is_empty()),
            "every closure member carries its module name (the dedup key)"
        );
    }
}

#[cfg(test)]
mod exclusive_cost_partition_law {

    use super::*;

    fn stage(load: u128, typecheck: u128) -> ResolveStageNanos {
        ResolveStageNanos {
            load,
            typecheck_compute: typecheck,
            ..ResolveStageNanos::default()
        }
    }

    #[test]
    fn a_stage_add_outside_every_span_is_not_a_row_of_the_partition() {
        let in_span = |outside_pool_parse: u128| {
            std::thread::spawn(move || {
                resolve_stage_slot_add(|st| st.pool_parse += outside_pool_parse);
                let depth = resolve_span_enter();
                resolve_stage_slot_reset();
                resolve_stage_slot_add(|st| st.typecheck_compute += 400);
                resolve_span_exit(depth, "dag/probe.dag", 1_000);
                exclusive_cost_partition()
            })
            .join()
            .expect("partition thread")
        };
        assert!(
            matches!(in_span(0).verdict, CostAccountingVerdict::Reconciled { .. }),
            "control: a span with no outside add must reconcile"
        );
        let outside = in_span(5_000);
        assert!(
            matches!(outside.verdict, CostAccountingVerdict::Reconciled { .. }),
            "a 5000ns pool parse outside the span must not enter the partition"
        );
        assert_eq!(
            outside
                .out_of_span
                .iter()
                .map(|r| (r.name, r.nanos))
                .collect::<Vec<_>>(),
            vec![("pool_parse", 5_000)],
            "the out-of-span parse must be reported, typed, not dropped"
        );
        assert!(in_span(0).out_of_span.is_empty());
    }

    #[test]
    fn an_in_span_total_above_the_thread_total_refuses_naming_the_stage() {
        let row = |name: &'static str, nanos: u128| CostPartitionRow { name, nanos };
        let thread = [row("load", 100), row("pool_parse", 50)];
        let rows = out_of_span_rows(&thread, &[row("load", 100), row("pool_parse", 20)])
            .expect("in-span within thread totals");
        assert_eq!(
            rows.iter().map(|r| (r.name, r.nanos)).collect::<Vec<_>>(),
            vec![("pool_parse", 30)]
        );
        match out_of_span_rows(&thread, &[row("load", 100), row("pool_parse", 51)]) {
            Err(CostAccountingRefusal::InSpanExceedsThread {
                stage,
                in_span_nanos,
                thread_nanos,
            }) => assert_eq!((stage, in_span_nanos, thread_nanos), ("pool_parse", 51, 50)),
            other => panic!("expected InSpanExceedsThread, got {other:?}"),
        }
    }

    #[test]
    fn reconciles_and_derives_a_nonnegative_remainder() {
        let p =
            exclusive_cost_partition_from(&stage(600, 300), "test_basis", 1_000, 1, 0, Vec::new());
        assert!(matches!(
            p.verdict,
            CostAccountingVerdict::Reconciled {
                residual_nanos: 0,
                tolerance_nanos: 0
            }
        ));
        assert_eq!(p.sum_exclusive_nanos(), 900);
        assert_eq!(p.remainder_nanos, 100);
        assert_eq!(
            p.parent_span_nanos,
            p.sum_exclusive_nanos() + p.remainder_nanos
        );
        assert_eq!(p.share_of_parent("load"), Some(0.6));
    }

    #[test]
    fn a_pool_parse_forced_inside_a_row_is_not_charged_to_that_row() {
        let slot_before = resolve_stage_slot_snapshot().pool_parse;
        let ((), net) = nanos_net_of_pool_parse(|| {
            let spin = std::time::Instant::now();
            while spin.elapsed().as_millis() < 5 {
                std::hint::spin_loop();
            }
            resolve_stage_slot_add(|st| st.pool_parse += 10_000_000_000);
        });
        assert_eq!(net, 0, "row kept the pool parse it forced: {net}ns");
        assert_eq!(
            resolve_stage_slot_snapshot().pool_parse - slot_before,
            10_000_000_000,
            "the parse must still be counted — once, on its own row"
        );
    }

    #[test]
    fn pool_parse_is_an_exclusive_peer_with_no_parent_row() {
        let st = ResolveStageNanos {
            pool_parse: 14_250_000_000,
            pool_parse_builds: 1,
            pool_parse_modules: 3_875,
            load: 6_960_000_000,
            ..ResolveStageNanos::default()
        };
        let p = exclusive_cost_partition_from(&st, "test_basis", 21_210_000_000, 1, 0, Vec::new());
        assert!(
            !p.inclusive.iter().any(|r| r.name == "pool_parse"),
            "pool_parse must not claim a parent it does not have"
        );
        let row = p
            .exclusive
            .iter()
            .find(|r| r.name == "pool_parse")
            .expect("pool_parse exclusive row");
        assert_eq!(row.nanos, 14_250_000_000);
        assert_eq!(p.sum_exclusive_nanos(), 21_210_000_000);
        assert_eq!(p.remainder_nanos, 0);
        assert!(matches!(
            p.verdict,
            CostAccountingVerdict::Reconciled { .. }
        ));
        let json = render_exclusive_cost_partition_json(&p, &[]);
        assert!(
            json.contains("\"pool_parse\":{\"builds\":1,\"modules\":3875}"),
            "{json}"
        );
    }

    #[test]
    fn refuses_over_attribution_instead_of_clamping_to_zero() {
        let p = exclusive_cost_partition_from(
            &stage(48_468, 18_194),
            "test_basis",
            45_308,
            1,
            0,
            Vec::new(),
        );
        match p.verdict {
            CostAccountingVerdict::Refused {
                cause:
                    CostAccountingRefusal::OverAttributed {
                        sum_exclusive_nanos,
                        parent_span_nanos,
                    },
            } => {
                assert_eq!(sum_exclusive_nanos, 66_662);
                assert_eq!(parent_span_nanos, 45_308);
            }
            other => panic!("expected OverAttributed, got {other:?}"),
        }
        assert_eq!(p.remainder_nanos, 0);
        assert_eq!(p.share_of_parent("load"), None);
    }

    #[test]
    fn refuses_when_a_nested_span_corrupted_the_slot() {
        let p =
            exclusive_cost_partition_from(&stage(10, 10), "test_basis", 1_000, 2, 1, Vec::new());
        assert!(matches!(
            p.verdict,
            CostAccountingVerdict::Refused {
                cause: CostAccountingRefusal::NestedSpanAttribution { nested_spans: 1 }
            }
        ));
        assert_eq!(p.share_of_parent("load"), None);
    }

    #[test]
    fn refuses_when_no_span_ran() {
        let p = exclusive_cost_partition_from(
            &ResolveStageNanos::default(),
            "test_basis",
            0,
            0,
            0,
            Vec::new(),
        );
        assert!(matches!(
            p.verdict,
            CostAccountingVerdict::Refused {
                cause: CostAccountingRefusal::NoSpans
            }
        ));
        assert_eq!(p.share_of_parent("load"), None);
    }

    #[test]
    fn rewire_sub_rows_are_exclusive_and_total_is_observation_only() {
        let st = ResolveStageNanos {
            assembly_rewire: 150,
            assembly_rewire_type_env: 100,
            assembly_rewire_func_env: 50,
            ..ResolveStageNanos::default()
        };
        let p = exclusive_cost_partition_from(&st, "test_basis", 1_000, 1, 0, Vec::new());
        assert_eq!(p.sum_exclusive_nanos(), 150);
        assert_eq!(p.remainder_nanos, 850);

        assert_eq!(p.share_of_parent("assembly_rewire"), None);
        assert_eq!(
            p.exclusive
                .iter()
                .filter(|r| r.name.starts_with("assembly_rewire_"))
                .map(|r| r.nanos)
                .sum::<u128>(),
            150
        );

        let exclusive_names: Vec<&str> = p.exclusive.iter().map(|r| r.name).collect();
        let inclusive_names: Vec<&str> = p.inclusive.iter().map(|r| r.name).collect();
        for row in &p.inclusive {
            assert!(
                exclusive_names.contains(&row.contained_in)
                    || inclusive_names.contains(&row.contained_in),
                "inclusive row {} names a parent {} that is neither an exclusive nor an \
                 inclusive row -- it would be attributed to nothing",
                row.name,
                row.contained_in
            );
        }
    }

    #[test]
    fn json_marks_a_refused_partition_unquotable() {
        let p =
            exclusive_cost_partition_from(&stage(2_000, 0), "test_basis", 1_000, 1, 0, Vec::new());
        let json = render_exclusive_cost_partition_json(&p, &[("elapsed_wall_nanos", 5_000)]);
        assert!(json.contains("\"state\":\"Refused\""));
        assert!(json.contains("\"shares_quotable\":false"));
        assert!(json.contains("\"kind\":\"OverAttributed\""));
        assert!(json.contains("\"excess_nanos\":1000"));
        assert!(json.contains("\"observations\":{\"elapsed_wall_nanos\":5000}"));
    }
}

#[cfg(test)]
mod annotation_erased_scan_projection {

    use super::*;

    fn paths(src: &str) -> Vec<String> {
        let module_names: HashSet<String> = ["std.decl_ref".to_string()].into_iter().collect();
        referenced_module_paths_of_source("fixture/m.dag", src, &module_names)
            .unwrap_or_else(|e| panic!("fixture must parse: {e}"))
    }

    #[test]
    fn a_dotted_module_path_in_an_annotation_is_not_a_dependency_edge() {
        assert!(
            paths("module m\n// see std.decl_ref for the carrier\nfn f() -> Bool { true }\n")
                .is_empty(),
            "a module path named in an annotation must not become a dependency edge"
        );
        assert_eq!(
            paths("module m\nimport std.decl_ref { DeclarationRef }\n"),
            vec!["std.decl_ref".to_string()],
            "an import of the same module must still produce the edge"
        );
    }

    #[test]
    fn a_module_path_inside_a_string_literal_is_data_not_an_edge() {
        assert!(
            paths("module m\ndata u: String = \"std.decl_ref.f // https://x\"\n").is_empty(),
            "a string literal is data, not a reference"
        );
    }

    #[test]
    fn a_qualified_reference_in_program_text_is_an_edge() {
        assert_eq!(
            paths("module m\nfn g() -> Int { std.decl_ref.f(1) }\n"),
            vec!["std.decl_ref".to_string()],
            "a qualified call names its module by longest declared prefix"
        );
        assert_eq!(
            paths("module m\nfn g(x: std.decl_ref.DeclarationRef) -> Bool { true }\n"),
            vec!["std.decl_ref".to_string()],
            "a qualified type at a parameter position names its module"
        );
        assert_eq!(
            paths("module m\nfn g() -> Bool\n  uses r: std.decl_ref.Resource\n{\n  true\n}\n"),
            vec!["std.decl_ref".to_string()],
            "a qualified resource type in a uses clause names its module"
        );
    }

    #[test]
    fn a_qualified_chain_names_its_longest_module_not_its_parent() {
        let module_names: HashSet<String> = ["std.decl_ref", "std.decl_ref.child"]
            .iter()
            .map(|s| s.to_string())
            .collect();
        assert_eq!(
            referenced_module_paths_of_source(
                "fixture/m.dag",
                "module m\nfn g() -> Int { std.decl_ref.child.f(1) + std.decl_ref.child.k }\n",
                &module_names,
            )
            .unwrap(),
            vec!["std.decl_ref.child".to_string()]
        );
    }

    #[test]
    fn the_reference_edge_producer_names_the_child_module_not_its_parent() {
        let names = entry_resolve::ReferencePoolNames {
            decl_index: Default::default(),
            module_names: ["std.decl_ref", "std.decl_ref.child"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        };
        let src = "module m\nfn g() -> Int { std.decl_ref.child.k }\n";
        let entry_resolve::FileReferenceEdges::Edges(edges) =
            entry_resolve::reference_edges_for_file("fixture/m.dag", Some(src), &names)
        else {
            panic!("an import-less parsed file has edges");
        };
        let targets: Vec<&str> = edges.iter().map(|e| e.target_module.as_str()).collect();
        assert_eq!(targets, vec!["std.decl_ref.child"]);
    }

    #[test]
    fn the_reference_walk_records_only_the_maximal_chain() {
        let names = entry_resolve::ReferencePoolNames {
            decl_index: Default::default(),
            module_names: ["std.decl_ref", "std.decl_ref.child"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        };
        let src = "module m\nfn g() -> Int { std.decl_ref.child.k }\n";
        let refs =
            entry_resolve::parsed_file_references("fixture/m.dag", src, "m", &names.module_names)
                .unwrap_or_else(|e| panic!("fixture must parse: {e}"));
        assert_eq!(
            refs.chains,
            vec![vec!["std", "decl_ref", "child", "k"]
                .into_iter()
                .map(str::to_string)
                .collect::<Vec<_>>()],
            "only the maximal chain is recorded"
        );
    }

    #[test]
    fn an_unparseable_file_refuses_rather_than_answering_empty() {
        let module_names: HashSet<String> = HashSet::new();
        assert!(referenced_module_paths_of_source(
            "fixture/m.dag",
            "module m\nfn (",
            &module_names
        )
        .is_err());
    }

    #[test]
    fn a_closure_load_parse_refusal_names_file_line_col() {
        let module_names: HashSet<String> = HashSet::new();
        let src = "module m\n\ndata VerifiedBinaryInstallPlan: String = Planned { steps: List<ArgvCommand> } | RefusedToInstall { reason: String }\n";
        let cause = referenced_module_paths_of_source("fixture/m.dag", src, &module_names)
            .expect_err("the fixture line is a parse refusal");
        let located = regex_free_located(&cause, "fixture/m.dag");
        assert!(located, "refusal must carry file:line:col, got: {cause}");
    }

    #[test]
    fn a_well_formed_module_still_reads_its_references() {
        let module_names: HashSet<String> = HashSet::new();
        let src = "module m\n\nfn g() -> Int { 1 }\n";
        referenced_module_paths_of_source("fixture/m.dag", src, &module_names)
            .unwrap_or_else(|e| panic!("control must parse: {e}"));
    }

    fn regex_free_located(cause: &str, file: &str) -> bool {
        let Some(at) = cause.find(&format!("{file}:")) else {
            return false;
        };
        let rest = &cause[at + file.len() + 1..];
        let mut parts = rest.splitn(3, ':');
        let digits = |p: Option<&str>| {
            p.is_some_and(|p| !p.is_empty() && p.chars().all(|c| c.is_ascii_digit()))
        };
        digits(parts.next()) && digits(parts.next())
    }
}

#[cfg(test)]
mod output_policy_decode_tests {
    use super::{
        decode_installed_output_policy, decode_output_decision, output_policy_requirement,
    };
    use crate::v1_interpreter;
    use crate::v1_interpreter::OutputDecision;

    #[test]
    fn known_variants_decode_to_their_decision() {
        assert!(matches!(
            decode_output_decision("claim_result", Some("Suppressed")),
            Ok(OutputDecision::Suppressed)
        ));
        assert!(matches!(
            decode_output_decision("claim_result", Some("Condensed")),
            Ok(OutputDecision::Condensed)
        ));
        assert!(matches!(
            decode_output_decision("claim_result", Some("Full")),
            Ok(OutputDecision::Full)
        ));
    }

    #[test]
    fn an_unrecognised_variant_refuses_instead_of_answering_full() {
        let err = match decode_output_decision("claim_result", Some("RolledUp")) {
            Ok(_) => panic!("an unknown OutputDecision variant must refuse, not decode"),
            Err(e) => e,
        };
        assert!(
            err.contains("claim_result"),
            "refusal names the channel: {err}"
        );
        assert!(err.contains("RolledUp"), "refusal names the variant: {err}");
    }

    #[test]
    fn an_absent_variant_refuses_instead_of_answering_full() {
        let err = match decode_output_decision("progress", None) {
            Ok(_) => panic!("a non-variant policy field must refuse, not decode"),
            Err(e) => e,
        };
        assert!(err.contains("progress"), "refusal names the channel: {err}");
    }

    #[test]
    fn a_required_output_policy_refuses_only_when_none_is_installed() {
        match output_policy_requirement(true, false) {
            Ok(()) => panic!("a required policy with none installed must refuse"),
            Err(e) => assert!(
                e.contains("--require-output-policy") && e.contains("GUNBC_OUTPUT_POLICY"),
                "the refusal names the flag and the variable: {e}"
            ),
        }
        assert!(output_policy_requirement(true, true).is_ok());
        assert!(output_policy_requirement(false, false).is_ok());
        assert!(output_policy_requirement(false, true).is_ok());
    }

    /// The value the remote build unit installs (`gunbc.output_policy`
    /// `installed_output_policy_value` over `restricted_compile_answer_read_channels`).
    const REMOTE_ANSWER_POLICY: &str = "diagnostic:Full,advisory_diagnostic:Suppressed,claim_result:Full,progress:Suppressed,shell_trace:Suppressed,instrumentation:Suppressed";

    #[test]
    fn the_remote_answer_policy_decodes_to_its_reader_channels() {
        use v1_interpreter::{OutputChannel, OutputDecision};
        let decisions = match decode_installed_output_policy(REMOTE_ANSWER_POLICY) {
            Ok(d) => d,
            Err(e) => panic!("the remote answer policy must decode: {e}"),
        };
        let at = |c: OutputChannel| decisions[c as usize];
        assert!(at(OutputChannel::Diagnostic) == OutputDecision::Full);
        assert!(at(OutputChannel::ClaimResult) == OutputDecision::Full);
        assert!(at(OutputChannel::AdvisoryDiagnostic) == OutputDecision::Suppressed);
        assert!(at(OutputChannel::Progress) == OutputDecision::Suppressed);
        assert!(at(OutputChannel::ShellTrace) == OutputDecision::Suppressed);
        assert!(at(OutputChannel::Instrumentation) == OutputDecision::Suppressed);
    }

    #[test]
    fn an_installed_policy_that_omits_repeats_or_invents_a_channel_refuses() {
        let omitted = REMOTE_ANSWER_POLICY.replace(",instrumentation:Suppressed", "");
        let repeated = format!("{REMOTE_ANSWER_POLICY},progress:Full");
        let invented = format!("{REMOTE_ANSWER_POLICY},stdout:Full");
        let undecided = REMOTE_ANSWER_POLICY.replace("progress:Suppressed", "progress:Quiet");
        let unpaired = REMOTE_ANSWER_POLICY.replace("progress:Suppressed", "progress");
        for (case, value, names) in [
            ("omitted", omitted.as_str(), "instrumentation"),
            ("repeated", repeated.as_str(), "progress"),
            ("invented", invented.as_str(), "stdout"),
            ("undecided", undecided.as_str(), "Quiet"),
            ("unpaired", unpaired.as_str(), "progress"),
        ] {
            match decode_installed_output_policy(value) {
                Ok(_) => panic!("{case}: `{value}` must refuse"),
                Err(e) => assert!(
                    e.contains(names),
                    "{case}: the refusal names `{names}`: {e}"
                ),
            }
        }
    }
}

#[cfg(test)]
mod import_bearing_reference_edges {

    use super::*;

    fn names() -> entry_resolve::ReferencePoolNames {
        entry_resolve::ReferencePoolNames {
            decl_index: Default::default(),
            module_names: [
                "v2.std.artifact",
                "v2.std.refinement",
                "v2.std.node",
                "v2.std.layer",
            ]
            .iter()
            .map(|s| s.to_string())
            .collect(),
        }
    }

    const IMPORTING: &str =
        "module v2.std.artifact\nimport v2.std.node\nfn g() -> Int { v2.std.refinement.k }\n";
    const IMPORTLESS: &str = "module v2.std.artifact\nfn g() -> Int { v2.std.refinement.k }\n";

    fn edge_targets(src: &str, imports_only_mutant: bool) -> Vec<String> {
        if imports_only_mutant && !extract_import_paths(src).is_empty() {
            return Vec::new();
        }
        let n = names();
        let entry_resolve::FileReferenceEdges::Edges(edges) =
            entry_resolve::reference_edges_for_file("v2/std/artifact.dag", Some(src), &n)
        else {
            panic!("a parsed file has edges");
        };
        let import_edges = entry_resolve::import_facts_for_file("v2/std/artifact.dag", src, |m| {
            n.module_names.contains(m)
        });
        union_dedup_import_facts_reference_first(
            entry_resolve::reference_edges_as_import_facts(&edges, true),
            import_edges,
        )
        .into_iter()
        .map(|f| f.import_module)
        .collect()
    }

    #[test]
    fn an_import_bearing_file_carries_its_unimported_reference_edge() {
        let t = edge_targets(IMPORTING, false);
        assert!(t.contains(&"v2.std.refinement".to_string()), "{t:?}");
        assert!(t.contains(&"v2.std.node".to_string()), "{t:?}");
    }

    #[test]
    fn the_imports_only_mutant_fails_the_red() {
        let t = edge_targets(IMPORTING, true);
        assert!(!t.contains(&"v2.std.refinement".to_string()));
    }

    #[test]
    fn an_importless_file_is_unchanged() {
        assert_eq!(
            edge_targets(IMPORTLESS, false),
            edge_targets(IMPORTLESS, true)
        );
        assert_eq!(
            edge_targets(IMPORTLESS, false),
            vec!["v2.std.refinement".to_string()]
        );
    }

    fn homonym_names() -> entry_resolve::ReferencePoolNames {
        let mut decl_index = HashMap::new();
        decl_index.insert(
            "Present".to_string(),
            ["std.optional", "test.fixture.planted"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        );
        entry_resolve::ReferencePoolNames {
            decl_index,
            module_names: ["std.optional", "test.fixture.planted"]
                .iter()
                .map(|s| s.to_string())
                .collect(),
        }
    }

    fn homonym_edges(src: &str) -> Vec<String> {
        let entry_resolve::FileReferenceEdges::Edges(edges) =
            entry_resolve::reference_edges_for_file(
                "test/claim/a.dag",
                Some(src),
                &homonym_names(),
            )
        else {
            panic!("a parsed file has edges");
        };
        edges.into_iter().map(|e| e.target_module).collect()
    }

    #[test]
    fn a_bare_name_in_an_import_bearing_file_is_not_resolved_to_a_pool_homonym() {
        let src =
            "module test.claim.a\nimport std.optional { Present }\nfn g() -> Int { Present }\n";
        let t = homonym_edges(src);
        assert!(!t.contains(&"test.fixture.planted".to_string()), "{t:?}");
    }

    #[test]
    fn the_same_bare_name_without_the_import_does_not_proximity_bind() {
        let src = "module test.claim.a\nfn g() -> Int { Present }\n";
        let t = homonym_edges(src);
        assert!(!t.contains(&"test.fixture.planted".to_string()), "{t:?}");
        assert!(!t.contains(&"std.optional".to_string()), "{t:?}");
    }
}

#[cfg(test)]
mod union_dedup_import_facts_law {

    use super::*;

    fn fact(path: &str, module: &str, declared: bool) -> ImportResolutionFactRaw {
        ImportResolutionFactRaw {
            path: path.to_string(),
            import_module: module.to_string(),
            target_declared: declared,
        }
    }

    #[test]
    fn reference_copy_survives_when_both_sides_carry_the_same_fact() {
        let out = union_dedup_import_facts_reference_first(
            vec![fact("a.dag", "m.one", true)],
            vec![fact("a.dag", "m.one", true)],
        );
        assert_eq!(out.len(), 1, "the duplicate must collapse: {out:?}");
        assert_eq!(out[0].path, "a.dag");
    }

    #[test]
    fn order_is_reference_rows_then_import_rows_each_in_input_order() {
        let out = union_dedup_import_facts_reference_first(
            vec![fact("r1.dag", "m.r1", true), fact("r2.dag", "m.r2", true)],
            vec![fact("i1.dag", "m.i1", true), fact("i2.dag", "m.i2", true)],
        );
        let seen: Vec<&str> = out.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(seen, vec!["r1.dag", "r2.dag", "i1.dag", "i2.dag"]);
    }

    #[test]
    fn declaredness_variants_of_one_pair_are_distinct_facts() {
        let out = union_dedup_import_facts_reference_first(
            vec![fact("a.dag", "m.one", true)],
            vec![fact("a.dag", "m.one", false)],
        );
        assert_eq!(out.len(), 2, "declaredness is part of identity: {out:?}");
        assert!(out[0].target_declared, "reference copy first");
        assert!(!out[1].target_declared, "the unresolved row survives");
    }

    #[test]
    fn first_occurrence_is_kept_and_later_duplicates_do_not_reorder() {
        let out = union_dedup_import_facts_reference_first(
            vec![
                fact("a.dag", "m.one", true),
                fact("b.dag", "m.two", true),
                fact("a.dag", "m.one", true),
            ],
            vec![fact("b.dag", "m.two", true), fact("c.dag", "m.three", true)],
        );
        let seen: Vec<&str> = out.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(seen, vec!["a.dag", "b.dag", "c.dag"]);
    }

    #[test]
    fn empty_inputs_produce_an_empty_population() {
        assert!(union_dedup_import_facts_reference_first(vec![], vec![]).is_empty());
    }
}


pub struct PreparedRepository {
    pub graph: Rc<v1_compiler_compile::ResolvedGraph>,
    pub source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    pub subject_digest: String,
    pub modules_resolved: usize,
    pub modules_excluded: usize,
    pub full_inventory: Vec<PreparedSourceView>,
    pub discovery_exclusions: HashMap<String, String>,
}

#[derive(Clone)]
pub struct PreparedSourceView {
    pub module_path: String,
    pub source: Rc<v1_compiler_compile::SourceFile>,
}

fn floor_source_inventory(index: &ModuleSourceIndex) -> Vec<PreparedSourceView> {
    index
        .iter()
        .map(|(module_path, source)| PreparedSourceView {
            module_path: module_path.clone(),
            source: source.clone(),
        })
        .collect()
}

pub fn release_process_caches_at_exit() {
    use std::mem::{forget, take};
    let whole = std::time::Instant::now();
    entry_resolve::PROCESS_RESOLVE_INDEX.with(|s| forget(take(&mut *s.borrow_mut())));
    entry_resolve::PROCESS_RESOLVE_STORE.with(|s| forget(take(&mut *s.borrow_mut())));
    SCOPE_FRAGMENT_CACHES.with(|c| forget(take(&mut *c.borrow_mut())));
    REFERENCE_CLOSURE_INDEXES.with(|c| forget(take(&mut *c.borrow_mut())));
    SCOPE_ORDER_INDEXES.with(|c| forget(take(&mut *c.borrow_mut())));
    MODULE_PATH_INDEX_CACHE.with(|c| forget(take(&mut *c.borrow_mut())));
    MODULE_GRAPH_FACTS_CACHE.with(|c| forget(take(&mut *c.borrow_mut())));
    REFERENCE_EDGE_CACHE.with(|c| forget(take(&mut *c.borrow_mut())));
    eprintln!(
        "[floor-teardown] released process caches without freeing them in {} ms (the residue after \
         this line is whatever main's return still drops)",
        whole.elapsed().as_millis()
    );
}

pub struct PreparedSubject {
    pub sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    pub inventory: Vec<PreparedSourceView>,
    pub full_inventory: Vec<PreparedSourceView>,
    pub discovery_exclusions: HashMap<String, String>,
    pub subject_digest: String,
    pub modules_resolved: usize,
    pub modules_excluded: usize,
}

impl PreparedSubject {
    pub fn statement(&self) -> String {
        format!(
            "subject={} modules_resolved={} modules_excluded={}",
            self.subject_digest, self.modules_resolved, self.modules_excluded
        )
    }
}

pub fn assemble_prepared_subject_closure(
    source_roots: &[String],
    exclude_substrings: &[String],
    closure: Option<(&MultiEntryIndex, &[String], &[String])>,
) -> Result<PreparedSubject, String> {
    let corpus = read_source_corpus_once(source_roots);
    assemble_prepared_subject_from_corpus(&corpus, exclude_substrings, closure)
}

pub struct SourceCorpusRead {
    index: ModuleSourceIndex,
    inventory: Vec<PreparedSourceView>,
}

pub fn read_source_corpus_once(source_roots: &[String]) -> SourceCorpusRead {
    let index = try_build_module_index(source_roots)
        .unwrap_or_else(|refusal| refuse_module_index_build(&refusal));
    let inventory = floor_source_inventory(&index);
    SourceCorpusRead { index, inventory }
}

pub fn assemble_prepared_subject_from_corpus(
    corpus: &SourceCorpusRead,
    exclude_substrings: &[String],
    closure: Option<(&MultiEntryIndex, &[String], &[String])>,
) -> Result<PreparedSubject, String> {
    let full_index = &corpus.index;
    let full_inventory = corpus.inventory.clone();
    let mut discovery_exclusions: HashMap<String, String> = HashMap::new();
    let index: ModuleSourceIndex = match closure {
        None => full_index.clone(),
        Some((entry_index, prefixes, module_seeds)) => {
            let started = std::time::Instant::now();
            let seed_paths: Vec<String> = full_index
                .iter()
                .filter(|(m, _)| {
                    prefixes.iter().any(|p| m.starts_with(p.as_str()))
                        || module_seeds
                            .iter()
                            .any(|seed| module_name_is_or_is_contained_by(m, seed))
                })
                .map(|(_, sf)| sf.path.replace('\\', "/"))
                .collect();
            let seeds = seed_paths.len();
            let entry_at = |key: &str| -> String {
                let p = Path::new(key);
                if p.is_absolute() {
                    key.to_string()
                } else {
                    process_workspace_root()
                        .join(p)
                        .to_string_lossy()
                        .into_owned()
                }
            };
            let mut keep: HashSet<String> = HashSet::new();
            for path in &seed_paths {
                collect_both_closure_module_names_for_entry(
                    entry_index,
                    &entry_at(path),
                    &mut keep,
                )
                .map_err(|e| {
                    format!(
                        "REQUIRED-FLOOR REFUSAL cause=GateClosureUnresolvable entry={path} — {e}"
                    )
                })?;
            }
            loop {
                let before = keep.len();
                let mut ancestors: Vec<String> = Vec::new();
                for name in &keep {
                    let mut cut = name.as_str();
                    while let Some(i) = cut.rfind('.') {
                        cut = &cut[..i];
                        if !keep.contains(cut) && full_index.contains_key(cut) {
                            ancestors.push(cut.to_string());
                        }
                    }
                }
                ancestors.sort();
                ancestors.dedup();
                for name in ancestors {
                    let path = full_index[&name].path.replace('\\', "/");
                    collect_both_closure_module_names_for_entry(entry_index, &entry_at(&path), &mut keep)
                        .map_err(|e| {
                            format!(
                                "REQUIRED-FLOOR REFUSAL cause=GateClosureUnresolvable entry={path} — {e}"
                            )
                        })?;
                    keep.insert(name);
                }
                if keep.len() == before {
                    break;
                }
            }
            if seeds == 0 {
                return Err(format!(
                    "REQUIRED-FLOOR REFUSAL cause=GateClosureEmpty — no module under the source \
                     roots carries any of the {} required-gate prefixes or is named by any of \
                     the {} module seeds, so the prepared subject would be empty",
                    prefixes.len(),
                    module_seeds.len()
                ));
            }
            eprintln!(
                "[floor-phase] phase=gate-closure state=completed wall_ms={} prefixes={} seeds={} \
                 closure={} outside_closure={} corpus={}",
                started.elapsed().as_millis(),
                prefixes.len(),
                seeds,
                keep.len(),
                full_index.len() - keep.len(),
                full_index.len()
            );
            full_index
                .iter()
                .filter(|(m, _)| keep.contains(*m))
                .map(|(m, sf)| (m.clone(), sf.clone()))
                .collect()
        }
    };
    let total = index.len();
    let mut sources: Vec<Rc<v1_compiler_compile::SourceFile>> = Vec::with_capacity(total);
    let mut inventory: Vec<PreparedSourceView> = Vec::with_capacity(total);
    for (module_path, sf) in index.iter() {
        if let Some(matched) =
            prepared_subject_exclusion_row_for(&sf.path, module_path, exclude_substrings)
        {
            discovery_exclusions.insert(module_path.clone(), matched.clone());
            continue;
        }
        inventory.push(PreparedSourceView {
            module_path: module_path.clone(),
            source: sf.clone(),
        });
        sources.push(sf.clone());
    }
    if !discovery_exclusions.is_empty() {
        let excluded_modules: HashSet<&str> =
            discovery_exclusions.keys().map(|m| m.as_str()).collect();
        let mut orphaned: Vec<String> = Vec::new();
        for (module_path, sf) in index.iter() {
            if discovery_exclusions.contains_key(module_path) {
                continue;
            }
            for imported in extract_import_paths(&sf.content) {
                if excluded_modules.contains(imported.as_str()) {
                    let matched = &discovery_exclusions[&imported];
                    orphaned.push(format!(
                        "  {} imports '{}', excluded by row '{}'",
                        workspace_relative_repo_path(&sf.path),
                        imported,
                        matched
                    ));
                }
            }
        }
        if !orphaned.is_empty() {
            orphaned.sort();
            orphaned.dedup();
            return Err(format!(
                "PREPARED-SUBJECT REFUSAL cause=ExclusionOrphansImporter — {} retained module(s) \
                 import a module this preparation excluded. An exclusion row removes the path \
                 from the prepared graph, so the importer cannot resolve and the whole subject \
                 would refuse naming the importer rather than the row. Only a module nothing \
                 imports may be excluded.\n{}",
                orphaned.len(),
                orphaned.join("\n")
            ));
        }
    }
    if sources.is_empty() {
        return Err("whole-tree corpus is empty (no .dag modules under source roots)".to_string());
    }
    let modules_excluded = total - sources.len();
    let subject_digest = subject_digest_for_closure(&sources);
    let modules_resolved = total - modules_excluded;
    Ok(PreparedSubject {
        sources,
        inventory,
        full_inventory,
        discovery_exclusions,
        subject_digest,
        modules_resolved,
        modules_excluded,
    })
}

pub(crate) fn prepared_subject_exclusion_row_for<'a>(
    path: &str,
    module_path: &str,
    exclusions: &'a [String],
) -> Option<&'a String> {
    let p = path.replace('\\', "/");
    exclusions
        .iter()
        .find(|sub| p.contains(sub.as_str()) || module_path.contains(sub.as_str()))
}

pub(crate) fn module_name_is_or_is_contained_by(module: &str, seed: &str) -> bool {
    module == seed
        || (module.len() > seed.len()
            && module.starts_with(seed)
            && module.as_bytes()[seed.len()] == b'.')
}

pub fn prepare_repository_closure(
    source_roots: &[String],
    exclude_substrings: &[String],
    closure: Option<(&MultiEntryIndex, &[String], &[String])>,
) -> Result<(PreparedRepository, Vec<PreparedSourceView>), String> {
    let corpus = read_source_corpus_once(source_roots);
    prepare_repository_from_corpus(&corpus, exclude_substrings, closure)
}

pub fn prepare_repository_from_corpus(
    corpus: &SourceCorpusRead,
    exclude_substrings: &[String],
    closure: Option<(&MultiEntryIndex, &[String], &[String])>,
) -> Result<(PreparedRepository, Vec<PreparedSourceView>), String> {
    let subject = assemble_prepared_subject_from_corpus(corpus, exclude_substrings, closure)?;
    let subject_statement = subject.statement();
    let PreparedSubject {
        sources,
        inventory,
        full_inventory,
        discovery_exclusions,
        subject_digest,
        modules_resolved,
        modules_excluded,
    } = subject;
    let resolved = resolved_graph_from_sources(sources);
    let (graph, source_indices) = resolved.map_err(|e| format!("{subject_statement}\n{e}"))?;
    let graph = prepared_graph_without_typecheck_caches(&graph);
    Ok((
        PreparedRepository {
            graph,
            source_indices,
            subject_digest,
            modules_resolved,
            modules_excluded,
            full_inventory,
            discovery_exclusions,
        },
        inventory,
    ))
}

fn prepared_graph_without_typecheck_caches(
    graph: &Rc<v1_compiler_compile::ResolvedGraph>,
) -> Rc<v1_compiler_compile::ResolvedGraph> {
    let empty = crate::v1_compiler_infer_env::empty_type_env_cache();
    let modules: Vec<Rc<crate::v1_compiler_infer_items::TypedModule>> = graph
        .modules
        .iter()
        .map(|m| {
            Rc::new(crate::v1_compiler_infer_items::TypedModule {
                type_env_cache: empty.clone(),
                ..(**m).clone()
            })
        })
        .collect();
    Rc::new(v1_compiler_compile::ResolvedGraph {
        modules: Rc::new(modules.into()),
        item_registry: graph.item_registry.clone(),
        diagnostics: graph.diagnostics.clone(),
        item_leaf_owner_modules: graph.item_leaf_owner_modules.clone(),
    })
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct ScopeBuildSplit {
    pub order_nanos: u128,
    pub registry_nanos: u128,
    pub indexes_nanos: u128,
}

impl ScopeBuildSplit {
    pub fn accumulate(&mut self, other: &ScopeBuildSplit) {
        self.order_nanos += other.order_nanos;
        self.registry_nanos += other.registry_nanos;
        self.indexes_nanos += other.indexes_nanos;
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmbiguousBareName {
    pub name: String,
    pub claimants: Vec<(String, &'static str)>,
}

impl AmbiguousBareName {
    pub fn kind_signature(&self) -> String {
        let mut kinds: Vec<&'static str> = self.claimants.iter().map(|(_, k)| *k).collect();
        kinds.sort_unstable();
        kinds.dedup();
        kinds.join("+")
    }
}

pub fn item_kind_census_label(kind: &crate::v1_compiler_infer_items::ItemKind) -> &'static str {
    use crate::v1_compiler_infer_items::ItemKind;
    match kind {
        ItemKind::FnItem => "fn",
        ItemKind::TypeItem => "type",
        ItemKind::DataItem => "data",
        ItemKind::ServiceItem => "service",
        ItemKind::ResourceItem => "resource",
        ItemKind::OtherItem => "other",
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AmbiguousBareRead {
    pub name: String,
    pub referring_module: String,
    pub claimants: Vec<(String, &'static str)>,
}

pub struct PreparedClaimScope {
    indexes: Rc<v1_interpreter::PreparedScopeIndexes>,
    pub scope_identity: String,
    pub module_count: usize,
    pub ambiguous_bare_names: Vec<AmbiguousBareName>,
    pub qualified_bare_reads: Vec<(String, String, String)>,
    pub build_split: ScopeBuildSplit,
    pub scope_order: Rc<Vec<String>>,
    pub authored_region: usize,
}

impl PreparedClaimScope {
    #[cfg(any(test, feature = "interp_test_witness"))]
    pub fn resolution_fingerprint(&self) -> Vec<String> {
        self.indexes.resolution_fingerprint()
    }
}

pub struct ReferenceClosureIndex {
    pub module_count: usize,
    pub decl_index: HashMap<String, std::collections::BTreeSet<String>>,
    pub module_names: std::collections::HashSet<String>,
    pub refs_by_module: HashMap<String, std::collections::BTreeSet<String>>,
    pub value_refs_by_module: HashMap<String, std::collections::BTreeSet<String>>,
}

const FLOOR_PREPARED_SUBJECTS_PER_PROCESS: usize = 2;

thread_local! {
    static REFERENCE_CLOSURE_INDEXES: std::cell::RefCell<Vec<(String, Rc<ReferenceClosureIndex>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    static SCOPE_FRAGMENT_CACHES: std::cell::RefCell<
        Vec<(String, Rc<v1_interpreter::ScopeFragmentCache>)>,
    > = const { std::cell::RefCell::new(Vec::new()) };
}

thread_local! {
    static SCOPE_ORDER_INDEXES: std::cell::RefCell<Vec<(String, Rc<ScopeOrderIndex>)>> =
        const { std::cell::RefCell::new(Vec::new()) };
}

struct ScopeOrderIndex {
    parents_by_module: HashMap<String, Vec<String>>,
    reached_by_module: std::cell::RefCell<HashMap<String, Rc<Vec<String>>>>,
}

fn build_scope_order_index(prepared: &PreparedRepository) -> Rc<ScopeOrderIndex> {
    let parents_by_module: HashMap<String, Vec<String>> = prepared
        .graph
        .modules
        .iter()
        .map(|m| {
            (
                m.func_env.name.clone(),
                m.func_env
                    .parents
                    .iter()
                    .map(|p| p.name.clone())
                    .collect::<Vec<String>>(),
            )
        })
        .collect();
    Rc::new(ScopeOrderIndex {
        parents_by_module,
        reached_by_module: std::cell::RefCell::new(HashMap::new()),
    })
}

fn scope_order_index(prepared: &PreparedRepository) -> Rc<ScopeOrderIndex> {
    if let Some(existing) = SCOPE_ORDER_INDEXES.with(|c| {
        c.borrow()
            .iter()
            .find(|(digest, _)| *digest == prepared.subject_digest)
            .map(|(_, index)| index.clone())
    }) {
        return existing;
    }
    let created = build_scope_order_index(prepared);
    SCOPE_ORDER_INDEXES.with(|c| {
        c.borrow_mut()
            .push((prepared.subject_digest.clone(), created.clone()))
    });
    created
}

fn scope_order_reached(
    order_index: &ScopeOrderIndex,
    ref_index: &ReferenceClosureIndex,
    module: &str,
) -> Rc<Vec<String>> {
    if let Some(hit) = order_index.reached_by_module.borrow().get(module) {
        return hit.clone();
    }
    let mut reached: Vec<String> = reference_targets_of(ref_index, module);
    if let Some(parents) = order_index.parents_by_module.get(module) {
        reached.extend(parents.iter().cloned());
    }
    let built = Rc::new(reached);
    order_index
        .reached_by_module
        .borrow_mut()
        .insert(module.to_string(), built.clone());
    built
}

fn scope_fragment_cache(prepared: &PreparedRepository) -> Rc<v1_interpreter::ScopeFragmentCache> {
    if let Some(existing) = SCOPE_FRAGMENT_CACHES.with(|c| {
        c.borrow()
            .iter()
            .find(|(digest, _)| *digest == prepared.subject_digest)
            .map(|(_, cache)| cache.clone())
    }) {
        return existing;
    }
    let created = Rc::new(v1_interpreter::ScopeFragmentCache::default());
    SCOPE_FRAGMENT_CACHES.with(|c| {
        c.borrow_mut()
            .push((prepared.subject_digest.clone(), created.clone()))
    });
    created
}

fn reference_closure_index(
    prepared: &PreparedRepository,
) -> Result<Rc<ReferenceClosureIndex>, String> {
    if let Some(existing) = REFERENCE_CLOSURE_INDEXES.with(|c| {
        c.borrow()
            .iter()
            .find(|(digest, _)| *digest == prepared.subject_digest)
            .map(|(_, index)| index.clone())
    }) {
        return Ok(existing);
    }
    let built_so_far: Vec<(String, usize)> = REFERENCE_CLOSURE_INDEXES.with(|c| {
        c.borrow()
            .iter()
            .map(|(digest, index)| (digest.clone(), index.module_count))
            .collect()
    });
    if built_so_far.len() >= FLOOR_PREPARED_SUBJECTS_PER_PROCESS {
        return Err(format!(
            "CLAIM-SCOPE REFUSAL cause=ReferenceIndexSubjectChanged \
             built_for_subjects={:?} observed_subject=({}, modules={}) — a floor process \
             prepares at most {} subjects (policy closure, gate closure) and this one prepared \
             another; a subject per claim is the corpus walk per row this index exists to avoid",
            built_so_far,
            prepared.subject_digest,
            prepared.graph.modules.len(),
            FLOOR_PREPARED_SUBJECTS_PER_PROCESS
        ));
    }
    let index = build_reference_closure_index(prepared)?;
    REFERENCE_CLOSURE_INDEXES.with(|c| {
        c.borrow_mut()
            .push((prepared.subject_digest.clone(), index.clone()))
    });
    Ok(index)
}

/// THE BUILD, LIFTED OUT OF THE CACHE THAT MEMOIZES IT.
///
/// Over the prepared subject alone: it walks that graph and returns the index, registering
/// nothing and consulting nothing. It still REFUSES on its own subject-level ground --
/// `ExprVarReconciliationMismatch`, where a traversed occurrence landed in no member -- which is a
/// fact about the supplied graph and is deliberately distinct from the BUDGET refusal the cache
/// above raises, which is a fact about the host process. `reference_closure_index` is this plus
/// the bounded
/// per-subject memo, and every production caller still goes through that -- the corpus subject
/// and the `policy_prepared` subject observe exactly the behaviour they observed before this
/// split, because the cache path is unchanged and this function is the body it always ran.
///
/// WHO NEEDS THE UNMEMOIZED FORM. `reference_closure_index` itself -- the bounded per-subject
/// memo -- is the only caller: it runs this body for the entry it does not hold. The consumer
/// this form was carved for, the self-contained fixture subject of the retired
/// `claim_scope_dag_multi_module_fixture`, left the tree with the L1 root-delete; the unmemoized
/// form stays because the memo wrapper is a thin layer over this body, not a second
/// implementation. Registering a throwaway subject is exactly what the bound above exists to
/// keep out. Raising that bound is deliberately not the remedy: it is a stated production cost
/// wall, and widening it to fit a test instrument is the instrument dictating production limits.
pub(crate) fn build_reference_closure_index(
    prepared: &PreparedRepository,
) -> Result<Rc<ReferenceClosureIndex>, String> {
    let started = std::time::Instant::now();
    let mut decl_index: HashMap<String, std::collections::BTreeSet<String>> = HashMap::new();
    let mut module_names: std::collections::HashSet<String> = std::collections::HashSet::new();
    let mut refs_by_module: HashMap<String, std::collections::BTreeSet<String>> = HashMap::new();
    let mut value_refs_by_module: HashMap<String, std::collections::BTreeSet<String>> =
        HashMap::new();
    for m in prepared.graph.modules.iter() {
        let name = m.func_env.name.clone();
        module_names.insert(name.clone());
        for decl in collect_module_decl_names(&m.module) {
            decl_index.entry(decl).or_default().insert(name.clone());
        }
    }
    let mut class_tally: BTreeMap<ExprVarClass, usize> = BTreeMap::new();
    let mut unclassified: Vec<String> = Vec::new();
    let mut classify = ExprVarClassification {
        decl_index: Some(&decl_index),
        module_exists: Some(&mut |name| module_names.contains(name)),
        module_path_heads: std::collections::HashSet::new(),
        dotted_head_nodes: std::collections::HashSet::new(),
        tally: &mut class_tally,
        unclassified: &mut unclassified,
        module: String::new(),
        value_refs: std::collections::BTreeSet::new(),
        occurrences: 0,
        free_reference_edges: 0,
        bound_occurrences_suppressed: 0,
        chain_head_occurrences: 0,
        refusals: Vec::new(),
        bare_positions: BarePositions::default(),
    };
    for m in prepared.graph.modules.iter() {
        let name = m.func_env.name.clone();
        let mut bare: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut chains: Vec<Vec<String>> = Vec::new();
        classify.module = name.clone();
        for item in m.module.children.iter() {
            collect_node_refs(
                item,
                &mut bare,
                &mut chains,
                &prepared.source_indices,
                &mut classify,
            );
        }
        let mut flat: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
        for n in bare {
            flat.insert(n);
        }
        for chain in chains {
            flat.insert(format!("\u{1f}{}", chain.join(".")));
        }
        value_refs_by_module.insert(name.clone(), std::mem::take(&mut classify.value_refs));
        refs_by_module.insert(name, flat);
    }
    if !classify.reconciles() {
        return Err(format!(
            "CLAIM-SCOPE REFUSAL cause=ExprVarReconciliationMismatch \
             expr_var_occurrences={} free_reference_edges={} bound_occurrences_suppressed={} \
             names_nothing_known={} — every traversed occurrence must land in exactly one member",
            classify.occurrences,
            classify.free_reference_edges,
            classify.bound_occurrences_suppressed,
            classify
                .tally
                .get(&ExprVarClass::NamesNothingKnown)
                .copied()
                .unwrap_or(0),
        ));
    }
    if !classify.refusals.is_empty() {
        let shown: Vec<String> = classify.refusals.iter().take(10).cloned().collect();
        return Err(format!(
            "CLAIM-SCOPE REFUSAL cause=UnsupportedBinderSyntax count={} — a binder form this \
             collector cannot name was reached, and neither assuming it bound nor assuming it \
             free is admissible: {}",
            classify.refusals.len(),
            shown.join("; ")
        ));
    }
    eprintln!(
        "[floor-phase] phase=expr-var-classification expr_var_occurrences={} \
         free_reference_edges={} bound_occurrences_suppressed={} \
         qualified_chain_heads={} classification_refusals={}",
        classify.occurrences,
        classify.free_reference_edges,
        classify.bound_occurrences_suppressed,
        classify.chain_head_occurrences,
        classify.refusals.len(),
    );
    eprintln!(
        "[floor-phase] phase=expr-var-classification {}",
        class_tally
            .iter()
            .map(|(k, v)| format!("{k:?}={v}"))
            .collect::<Vec<_>>()
            .join(" ")
    );
    if !unclassified.is_empty() {
        let mut specimens = unclassified.clone();
        specimens.sort();
        specimens.dedup();
        eprintln!(
            "[floor-phase] phase=expr-var-classification unclassified={} distinct={} specimens={:?}",
            unclassified.len(),
            specimens.len(),
            specimens.iter().take(20).collect::<Vec<_>>()
        );
    }
    let index = Rc::new(ReferenceClosureIndex {
        module_count: prepared.graph.modules.len(),
        decl_index,
        module_names,
        refs_by_module,
        value_refs_by_module,
    });
    eprintln!(
        "[floor-phase] phase=reference-closure-index state=completed wall_ms={} modules={} names={} subject={}",
        started.elapsed().as_millis(),
        index.module_count,
        index.decl_index.len(),
        prepared.subject_digest
    );
    Ok(index)
}

pub fn reference_targets_of(index: &ReferenceClosureIndex, module: &str) -> Vec<String> {
    let Some(refs) = index.refs_by_module.get(module) else {
        return Vec::new();
    };
    let mut out: std::collections::BTreeSet<String> = std::collections::BTreeSet::new();
    for r in refs.iter() {
        if let Some(chain) = r.strip_prefix('\u{1f}') {
            let segs: Vec<String> = chain.split('.').map(|s| s.to_string()).collect();
            if let Some(m) =
                longest_declared_module_prefix(&segs, |name| index.module_names.contains(name))
            {
                if m != module {
                    out.insert(m);
                }
            }
            continue;
        }
        let Some(mods) = index.decl_index.get(r) else {
            continue;
        };
        if mods.contains(module) {
            continue;
        }
        match pick_importless_bare(module, mods) {
            ImportlessBarePick::None => {}
            ImportlessBarePick::Unique(w) => {
                out.insert(w.clone());
            }
            ImportlessBarePick::Ambiguous(winners) => {
                for w in winners {
                    out.insert(w.clone());
                }
            }
        }
    }
    out.into_iter().collect()
}

pub fn claim_scope_for(
    prepared: &PreparedRepository,
    entry_module_path: &str,
) -> Result<PreparedClaimScope, String> {
    let fragments = scope_fragment_cache(prepared);
    let order_index = scope_order_index(prepared);
    claim_scope_for_with_memos(
        prepared,
        entry_module_path,
        Some(fragments.as_ref()),
        order_index,
        None,
    )
}

#[cfg(any(test, feature = "interp_test_witness"))]
pub fn claim_scope_for_without_memos(
    prepared: &PreparedRepository,
    entry_module_path: &str,
) -> Result<PreparedClaimScope, String> {
    claim_scope_for_with_memos(
        prepared,
        entry_module_path,
        None,
        build_scope_order_index(prepared),
        None,
    )
}

fn claim_scope_for_with_memos(
    prepared: &PreparedRepository,
    entry_module_path: &str,
    fragments: Option<&v1_interpreter::ScopeFragmentCache>,
    order_index: Rc<ScopeOrderIndex>,
    reference_index: Option<Rc<ReferenceClosureIndex>>,
) -> Result<PreparedClaimScope, String> {
    let order_started = std::time::Instant::now();
    let entry_module = prepared
        .graph
        .modules
        .iter()
        .find(|m| m.func_env.name == entry_module_path)
        .ok_or_else(|| {
            format!(
                "CLAIM-SCOPE REFUSAL cause=EntryModuleOutsidePreparedSubject \
                 module={entry_module_path} — the manifest named this module and the prepared \
                 subject does not contain it"
            )
        })?;
    let mut order: Vec<String> = vec![entry_module.func_env.name.clone()];
    let mut seen: HashSet<String> = HashSet::new();
    seen.insert(entry_module.func_env.name.clone());
    for parent in entry_module.func_env.parents.iter() {
        if seen.insert(parent.name.clone()) {
            order.push(parent.name.clone());
        }
    }
    let authored_region = order.len();
    let ref_index = match reference_index {
        Some(index) => index,
        None => reference_closure_index(prepared)?,
    };
    let mut frontier: Vec<String> = vec![entry_module.func_env.name.clone()];
    while let Some(current) = frontier.pop() {
        let reached = scope_order_reached(&order_index, &ref_index, &current);
        for target in reached.iter() {
            if seen.insert(target.clone()) {
                order.push(target.clone());
                frontier.push(target.clone());
            }
        }
    }
    let order_nanos = order_started.elapsed().as_nanos();
    let registry_started = std::time::Instant::now();
    let in_scope: HashSet<&str> = order.iter().map(|s| s.as_str()).collect();
    let module_by_name: HashMap<&str, Rc<v1_compiler_compile::TypedModule>> = prepared
        .graph
        .modules
        .iter()
        .filter(|m| in_scope.contains(m.func_env.name.as_str()))
        .map(|m| (m.func_env.name.as_str(), m.clone()))
        .collect();
    let modules: Vec<Rc<v1_compiler_compile::TypedModule>> = order
        .iter()
        .filter_map(|name| module_by_name.get(name.as_str()).cloned())
        .collect();
    // The item registry is projected from the SAME module population, by UNIONING each scoped
    // module's own registry rather than filtering the global one on `ItemInfo.module_name`.
    //
    // The filtering form was written first and the data-collision control caught it:
    // `scope.alpha.reads_datum` answered `NoSuchVariable { name: "shared_datum" }` because
    // `module_name` is not the module-path spelling the inventory carries, so the predicate
    // matched nothing and every data declaration was dropped. Functions still worked — they
    // come from `fn_nodes` — so a function-only control would have passed while
    // the eager data pass (since deleted) bound nothing at all. Each module's own registry needs no name
    // comparison to be correct, which is why it is the projection used. `fn_nodes` is built
    // through the same precedence-ordered first-write-wins walk (see
    // `build_scope_indexes_with_module_order` below) so bare calls and data bindings agree.
    // UNIONED IN PRECEDENCE ORDER, FIRST WRITE WINS — not in the graph's module order, last
    // write wins.
    //
    // `item_registry` is keyed by BARE leaf name and the corpus does collide on leaves (the
    // #7685 class the emitter carries its own wall for). So the union is not a merge of disjoint
    // maps; it is a resolution, and something has to decide it. `order` is that decision: own
    // module first, then the compiler's precedence-ordered import closure, then the reference
    // closure. It is already the authority the line below folds `scope_identity` over, on the
    // stated ground that "order is exactly what decides which declaration wins a colliding bare
    // name."
    //
    // Iterating `modules` instead handed the decision to `prepared.graph.modules` — the order
    // modules happen to sit in the prepared subject, which is a fact about the corpus and not
    // about this scope. Two scopes with identical members and different precedence would then
    // resolve a collision identically, which is the thing `scope_identity` exists to deny, and a
    // module's own declaration could lose its own bare name to an unrelated module that merely
    // sorted later.
    let mut item_registry: HashMap<String, Rc<crate::v1_compiler_infer_items::ItemInfo>> =
        HashMap::new();
    let mut winner_of: HashMap<String, (String, bool, &'static str)> = HashMap::new();
    let mut ambiguous: BTreeMap<String, BTreeSet<(String, &'static str)>> = BTreeMap::new();
    {
        let module_by_name: HashMap<&str, &Rc<v1_compiler_compile::TypedModule>> = modules
            .iter()
            .map(|m| (m.func_env.name.as_str(), m))
            .collect();
        for (position, module_name) in order.iter().enumerate() {
            let Some(module) = module_by_name.get(module_name.as_str()) else {
                continue;
            };
            let authored = position < authored_region;
            for (_identity, info) in module.item_registry.iter() {
                let name = &info.name;
                let kind = item_kind_census_label(&info.kind);
                match winner_of.get(name) {
                    None => {
                        item_registry.insert(name.clone(), info.clone());
                        winner_of.insert(name.clone(), (module_name.clone(), authored, kind));
                    }
                    Some((winner, _, _)) if winner == module_name => {}
                    Some((_, true, _)) => {}
                    Some((held_module, false, held_kind)) => {
                        let claimants = ambiguous.entry(name.clone()).or_default();
                        claimants.insert((held_module.clone(), *held_kind));
                        claimants.insert((module_name.clone(), kind));
                    }
                }
            }
        }
    }
    let scope_identity = order.iter().fold(
        v1_rt::atom_identity_hash(entry_module_path.to_string()),
        |acc, module| v1_rt::hash_combine(acc, v1_rt::atom_identity_hash(module.clone())),
    );
    let module_count = modules.len();
    let item_registry = Rc::new(item_registry);
    let scoped_graph = v1_compiler_compile::ResolvedGraph {
        modules: Rc::new(modules.into_iter().collect()),
        item_leaf_owner_modules: crate::v1_compiler_infer_items::leaf_owner_modules_from_registry(
            item_registry.clone(),
        ),
        item_registry,
        diagnostics: prepared.graph.diagnostics.clone(),
    };
    let registry_nanos = registry_started.elapsed().as_nanos();
    let indexes_started = std::time::Instant::now();
    let indexes = v1_interpreter::InterpContext::build_scope_indexes_with_module_order(
        &scoped_graph,
        prepared.source_indices.clone(),
        Some(&order),
        fragments,
    );
    let indexes_nanos = indexes_started.elapsed().as_nanos();
    let mut ambiguous_reads: Vec<AmbiguousBareRead> = Vec::new();
    let mut qualified_reads: Vec<(String, String, String)> = Vec::new();
    if !ambiguous.is_empty() {
        for module in scoped_graph.modules.iter() {
            let referring = module.func_env.name.as_str();
            let Some(refs) = ref_index.value_refs_by_module.get(referring) else {
                continue;
            };
            let site_file = module.module.span.file.as_str();
            for name in refs.iter() {
                if is_substrate_vocabulary(name) {
                    continue;
                }
                let Some(claimants) = ambiguous.get(name) else {
                    continue;
                };
                if !indexes.falls_through_to_shared_slot(site_file, name) {
                    if let Some(resolved) = indexes.site_resolved_module(site_file, name) {
                        qualified_reads.push((name.clone(), referring.to_string(), resolved));
                    }
                    continue;
                }
                ambiguous_reads.push(AmbiguousBareRead {
                    name: name.clone(),
                    referring_module: referring.to_string(),
                    claimants: claimants.iter().cloned().collect(),
                });
            }
        }
        ambiguous_reads.sort_by(|a, b| {
            a.name
                .cmp(&b.name)
                .then_with(|| a.referring_module.cmp(&b.referring_module))
        });
        qualified_reads.sort();
        qualified_reads.dedup();
    }
    if !ambiguous_reads.is_empty() {
        let sites = ambiguous_reads
            .iter()
            .map(|row| {
                let claimants = row
                    .claimants
                    .iter()
                    .map(|(module, kind)| format!("{module} (declares it as {kind})"))
                    .collect::<Vec<String>>()
                    .join(" and ");
                let remedy = row
                    .claimants
                    .iter()
                    .map(|(module, _)| format!("import {module} {{ {} }}", row.name))
                    .collect::<Vec<String>>()
                    .join("   OR   ");
                format!(
                    "  `{}` is read bare by {}, and is declared by {}.\n                          Add ONE of these to {}, choosing the authority that module means:\n       {}",
                    row.name, row.referring_module, claimants, row.referring_module, remedy
                )
            })
            .collect::<Vec<String>>()
            .join("\n");
        return Err(format!(
            "CLAIM-SCOPE REFUSAL cause=AmbiguousBareNameRead scope={entry_module_path} \
             sites={}\n{}\n\
             Each names a value two transitively-reached modules both declare, where the \
             referring module neither declares it nor names a source for it -- so the shared name \
             slot would pick one by scope precedence, which is a resolution nothing in the source \
             authorizes.\n\
             THE IMPORT MUST NAME THE MODULE THAT DECLARES THE NAME. An import naming a module \
             that merely re-exports or mentions it binds nothing and leaves this refusal standing \
             -- copying an adjacent file's import line is the common way to get that wrong.",
            ambiguous_reads.len(),
            sites
        ));
    }
    Ok(PreparedClaimScope {
        indexes,
        module_count,
        scope_identity,
        qualified_bare_reads: qualified_reads,
        ambiguous_bare_names: ambiguous
            .into_iter()
            .map(|(name, claimants)| AmbiguousBareName {
                name,
                claimants: claimants.into_iter().collect(),
            })
            .collect(),
        scope_order: Rc::new(order),
        authored_region,
        build_split: ScopeBuildSplit {
            order_nanos,
            registry_nanos,
            indexes_nanos,
        },
    })
}

pub fn evaluation_frame(
    scope: &PreparedClaimScope,
    execution_mode: v1_interpreter::ExecutionMode,
    fixture_store: Option<std::rc::Rc<crate::recorded_fixture::RecordedFixtureStore>>,
    published_mocks: Option<std::rc::Rc<std::collections::HashSet<String>>>,
) -> v1_interpreter::InterpContext {
    v1_interpreter::InterpContext::over_scope_indexes(
        scope.indexes.clone(),
        execution_mode,
        fixture_store,
        published_mocks,
    )
}

const REQUIRED_FLOOR_POLICY_MODULE: &str = "v2.workflow.required_floor";

/// Modules the required floor's own runner evaluates BY NAME, outside any gate roster: the
/// policy module (its rosters, via `floor_decode_module_prefix_roster`), the discovery authority
/// (`discover_floor_rows_for_source` / `floor_discovery_finalize_source_outcomes`, qualified —
/// the floor's roster IS that fold's answer), the output policy (`resolve_channel_policy` /
/// `resolve_shell_trace_stream_policy`, bare, from `install_output_policy_in`), and the
/// pure-producer policy module retained in the prepared subject, and the opaque-host-call surface
/// (`opaque_host_call_surface`, via `floor_required_opaque_host_call_surface`, which arms the
/// per-claim preemption-reachability recorder). Every one is a closure seed of the
/// gate-bounded prepared subject; a new by-name evaluation adds its module here or refuses at
/// its own call site. `v2.workflow.floor_naming_hygiene` is reached through the producer's
/// import closure rather than asked directly: the barren-sidecar question the runner used to
/// put to it is one arm of the producer's per-file fold.
const REQUIRED_FLOOR_RUNTIME_AUTHORITY_MODULES: [&str; 7] = [
    REQUIRED_FLOOR_POLICY_MODULE,
    "v2.workflow.floor_discovery_producer",
    "gunbc.output_policy",
    "v2.workflow.floor_pure_producer_share",
    "gunbc.v1.v1_interpreter_opaque_host_call",
    "v2.workflow.floor_enrolment_margin",
    "v2.workflow.floor_terminal_ledger_wire",
];

#[derive(Debug, Default, PartialEq, Eq)]
pub struct NonVerdictAdmission {
    pub added: Vec<String>,
    pub repaid: Vec<String>,
}

pub fn identity_set_difference(left: &HashSet<String>, right: &HashSet<String>) -> Vec<String> {
    let mut difference: Vec<String> = left.difference(right).cloned().collect();
    difference.sort();
    difference
}

pub fn non_verdict_admission(
    observed: &HashSet<String>,
    roster: &HashSet<String>,
) -> NonVerdictAdmission {
    NonVerdictAdmission {
        added: identity_set_difference(observed, roster),
        repaid: identity_set_difference(roster, observed),
    }
}

#[cfg(test)]
mod identity_set_difference_tests {
    use super::{identity_set_difference, HashSet};

    fn identities(rows: &[&str]) -> HashSet<String> {
        rows.iter().map(|row| (*row).to_string()).collect()
    }

    #[test]
    fn equal_identity_sets_have_no_difference() {
        let left = identities(&["m.b", "m.a"]);
        assert!(identity_set_difference(&left, &left).is_empty());
    }

    #[test]
    fn an_equal_cardinality_swap_is_visible_in_both_directions() {
        let roster = identities(&["m.a", "m.b"]);
        let observed = identities(&["m.a", "m.c"]);

        assert_eq!(
            identity_set_difference(&roster, &observed),
            vec!["m.b".to_string()]
        );
        assert_eq!(
            identity_set_difference(&observed, &roster),
            vec!["m.c".to_string()]
        );
        assert_eq!(
            roster.len(),
            observed.len(),
            "control: counts cannot see the swap"
        );
    }

    #[test]
    fn multiple_missing_identities_are_stably_sorted() {
        let roster = identities(&["m.z", "m.a", "m.q"]);
        let observed = identities(&["m.q"]);
        assert_eq!(
            identity_set_difference(&roster, &observed),
            vec!["m.a".to_string(), "m.z".to_string()]
        );
    }
}

pub fn non_verdict_admits(admission: &NonVerdictAdmission) -> bool {
    admission.added.is_empty() && admission.repaid.is_empty()
}

fn witness_eval_verdict_from_claim_outcome(
    outcome: &ClaimOutcome,
) -> Option<crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict> {
    Some(match outcome {
        ClaimOutcome::Pass => {
            crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::Passed
        }
        ClaimOutcome::Fail => {
            crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::BoolFalse
        }
        ClaimOutcome::NotBool { got } => {
            crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::NotBool {
                got: got.clone(),
            }
        }
        ClaimOutcome::RuntimeError { message, .. } => {
            crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::RuntimeError {
                message: message.clone(),
            }
        }
        ClaimOutcome::HostToolUnresolved { name, probed } => {
            crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::HostToolUnresolved {
                name: name.clone(),
                probed: std::rc::Rc::new(probed.iter().cloned().collect::<im::Vector<_>>()),
            }
        }
        ClaimOutcome::HostEffectRefused { operation, ground } => {
            crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::HostEffectRefused {
                operation: operation.clone(),
                ground: effect_refusal_ground_verdict(ground),
            }
        }
        ClaimOutcome::BudgetInterrupted {
            elapsed_at_least_ms,
            budget_ms,
            kind,
        } => crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::BudgetExceeded {
            elapsed_ms: *elapsed_at_least_ms as i64,
            budget_ms: *budget_ms as i64,
            kind: kind.label().to_string(),
            completion:
                crate::v1_compiler_expected_red_roster_join::BudgetVerdictCompletion::Interrupted,
        },
        ClaimOutcome::CompletedOverBudget {
            elapsed_ms,
            budget_ms,
            kind,
        } => crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::BudgetExceeded {
            elapsed_ms: *elapsed_ms as i64,
            budget_ms: *budget_ms as i64,
            kind: kind.label().to_string(),
            completion: crate::v1_compiler_expected_red_roster_join::BudgetVerdictCompletion::CompletedOverBudget,
        },
        ClaimOutcome::ExitFailure { code, reason } => {
            crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::ExitFailure {
                code: *code as i64,
                reason: reason
                    .clone()
                    .unwrap_or_else(|| "no reason given".to_string()),
            }
        }
        ClaimOutcome::Panicked { .. }
        | ClaimOutcome::NotAttempted { .. }
        | ClaimOutcome::FixtureCheckRefused { .. }
        | ClaimOutcome::CacheNamespaceUnobserved { .. } => return None,
    })
}

#[cfg(test)]
pub(crate) use evaluation_budget_consequence_falsifier_host::run_evaluation_budget_consequence_falsifier;

#[cfg(test)]
pub(crate) fn evaluation_budget_consequence_falsifier_passed(
    outcome: &evaluation_budget_consequence_falsifier_host::EvaluationBudgetConsequenceFalsifierOutcome,
) -> bool {
    matches!(
        outcome,
        evaluation_budget_consequence_falsifier_host::EvaluationBudgetConsequenceFalsifierOutcome::Passed(_)
    )
}

pub use required_regen_host::{run_emit_generated, run_normalize_rust};

pub use partition_crate_boundary_host::{
    compile_partition_crates, partition_package_names, run_partition_crate_boundary,
    BoundaryFileDisposition, PartitionCompileOutcome, PartitionCrateBoundaryOutcome,
    RenderedBoundaryFile, PARTITION_CRATE_PRODUCING_COMMAND,
};

pub use generated_artifact_boundary_host::{
    artifact_disposition, artifact_disposition_name, boundary_divergent, boundary_is_clean,
    generated_artifact_body_for_path, generated_artifact_ctx, run_docs_projection_agreement,
    run_generated_artifact_boundary, AdjudicatedArtifact, ArtifactDisposition,
    DocsProjectionAgreement, GeneratedArtifactBoundaryOutcome, GeneratedArtifactPathBody,
    UnadjudicatedArtifact, GENERATED_ARTIFACT_PRODUCING_COMMAND,
};

pub use emitted_closure_compile_host::{
    cargo_verdict_stderr_tail, emit_compile_modules_reached, emit_compile_outcome_passed,
    emit_compile_outcome_summary, emit_compile_report, emit_compile_selection,
    emit_compile_selection_not_selected_digest, emit_compile_selection_selected_digest,
    emit_compile_selection_universe_digest, lane_emit_compile_probe_root,
    local_emit_compile_probe_root, required_ci_emit_compile_probe_root,
    required_emit_compile_entries, retain_not_selected_identities, run_required_emit_compile,
    CargoVerdict, EmitCompileOutcome, EmitCompileSelection, MutationVerdict, PrivateProbeRoot,
};

#[cfg(test)]
pub(crate) use emitted_closure_compile_host::{
    fixture_argv_non_string_discrimination_passed, fixture_arm_diagnostic_lines,
    fixture_closure_attributed_diagnostic, fixture_closure_attributed_line,
    fixture_closure_compiled, fixture_closure_reached_rustc, fixture_closure_rustc_verdict,
    fixture_closure_summary, fixture_discrimination_passed, fixture_discrimination_report,
    run_append_concat_form_discrimination, run_argv_word_list_splice_discrimination,
    run_empty_map_turbofish_discrimination, run_fixture_closure_discrimination,
    run_function_value_adapter_discrimination, run_local_true_false_coproduct_discrimination,
    run_native_bool_variant_discrimination, run_nested_refinement_cast_discrimination,
    run_phantom_marker_identity_discrimination, run_shell_projection_arity_discrimination,
    FixtureClosureOutcome,
};

pub fn extract_module_path_public(content: &str) -> Option<String> {
    extract_module_path(content)
}

#[cfg(test)]
mod reference_collector_binder_fixtures {
    use super::{
        collect_node_refs, parse_module_node_tolerant, BTreeMap, ExprVarClass,
        ExprVarClassification, HashMap,
    };
    use crate::v1_std_core::{build_newline_index, NewlineIndex};
    use std::collections::BTreeSet;
    use std::rc::Rc;

    #[derive(Clone, Copy, PartialEq)]
    enum BinderPolicy {
        Real,
        EverythingBound,
        EverythingFree,
    }

    fn free_names(source: &str) -> BTreeSet<String> {
        free_names_under(source, BinderPolicy::Real, None)
    }

    fn free_names_with_decls(source: &str, declared: &[&str]) -> BTreeSet<String> {
        let index: HashMap<String, std::collections::BTreeSet<String>> = declared
            .iter()
            .map(|n| {
                (
                    (*n).to_string(),
                    std::iter::once("other".to_string()).collect(),
                )
            })
            .collect();
        free_names_under(source, BinderPolicy::Real, Some(&index))
    }

    fn free_names_under(
        source: &str,
        policy: BinderPolicy,
        decl_index: Option<&HashMap<String, std::collections::BTreeSet<String>>>,
    ) -> BTreeSet<String> {
        let rel = "fixture/binder_fixture.dag";
        let tree = parse_module_node_tolerant(rel, source).expect("fixture parses");
        let mut indices: HashMap<String, Rc<NewlineIndex>> = HashMap::new();
        indices.insert(
            rel.to_string(),
            build_newline_index(rel.to_string(), source.to_string()),
        );
        let indices = Rc::new(indices);
        let mut bare: std::collections::HashSet<String> = std::collections::HashSet::new();
        let mut chains: Vec<Vec<String>> = Vec::new();
        let mut tally: BTreeMap<ExprVarClass, usize> = BTreeMap::new();
        let mut unclassified: Vec<String> = Vec::new();
        let mut classify = ExprVarClassification {
            decl_index,
            module_exists: None,
            module_path_heads: std::collections::HashSet::new(),
            dotted_head_nodes: std::collections::HashSet::new(),
            tally: &mut tally,
            unclassified: &mut unclassified,
            module: "fixture".to_string(),
            value_refs: std::collections::BTreeSet::new(),
            occurrences: 0,
            free_reference_edges: 0,
            bound_occurrences_suppressed: 0,
            chain_head_occurrences: 0,
            refusals: Vec::new(),
            bare_positions: super::BarePositions::default(),
        };
        for item in tree.children.iter() {
            collect_node_refs(item, &mut bare, &mut chains, &indices, &mut classify);
        }
        let bare: std::collections::HashSet<String> = match policy {
            BinderPolicy::Real => bare,
            BinderPolicy::EverythingBound => std::collections::HashSet::new(),
            BinderPolicy::EverythingFree => {
                let mut all: std::collections::HashSet<String> = bare;
                collect_every_var_name(&tree, &mut all);
                all
            }
        };
        assert!(
            classify.reconciles(),
            "occurrences={} free={} bound={} — every occurrence must land in exactly one member",
            classify.occurrences,
            classify.free_reference_edges,
            classify.bound_occurrences_suppressed
        );
        assert!(
            classify.refusals.is_empty(),
            "fixture reached unsupported binder syntax: {:?}",
            classify.refusals
        );
        bare.into_iter().collect()
    }

    fn collect_every_var_name(
        node: &Rc<crate::v1_std_core::Node>,
        out: &mut std::collections::HashSet<String>,
    ) {
        if let crate::v1_std_core::ExprData::ExprVar { .. } = &*node.expr_data {
            if !node.name.is_empty() {
                out.insert(node.name.clone());
            }
        }
        for c in node.children.iter() {
            collect_every_var_name(c, out);
        }
        if let Some(b) = &node.body {
            collect_every_var_name(b, out);
        }
        for p in node.properties.iter() {
            collect_every_var_name(p, out);
        }
    }

    const FREE_REFERENCE_FIXTURES: &[&str] = &[
        "module fixture\n\nfn f() -> Bool {\n  elsewhere_row\n}\n",
        "module fixture\n\nfn f(xs: List<Bool>) -> Bool {\n  map(xs, x => elsewhere_row)\n}\n",
        "module fixture\n\nfn f() -> Bool {\n  let elsewhere_row = elsewhere_row\n  true\n}\n",
    ];

    const BOUND_REFERENCE_FIXTURES: &[&str] = &[
        "module fixture\n\nfn f(elsewhere_row: Bool) -> Bool {\n  elsewhere_row\n}\n",
        "module fixture\n\nfn f() -> Bool {\n  let elsewhere_row = true\n  elsewhere_row\n}\n",
        "module fixture\n\nfn f(xs: List<Bool>) -> Bool {\n  map(xs, elsewhere_row => elsewhere_row)\n}\n",
    ];

    #[test]
    fn mutation_everything_bound_reds_the_free_reference_family() {
        for source in FREE_REFERENCE_FIXTURES {
            let real = free_names_under(source, BinderPolicy::Real, None);
            assert!(
                real.contains("elsewhere_row"),
                "control precondition: {source:?} -> {real:?}"
            );
            let mutated = free_names_under(source, BinderPolicy::EverythingBound, None);
            assert!(
                !mutated.contains("elsewhere_row"),
                "mutation did not flip {source:?}"
            );
        }
    }

    #[test]
    fn mutation_everything_free_reds_the_bound_reference_family() {
        for source in BOUND_REFERENCE_FIXTURES {
            let real = free_names_under(source, BinderPolicy::Real, None);
            assert!(
                !real.contains("elsewhere_row"),
                "control precondition: {source:?} -> {real:?}"
            );
            let mutated = free_names_under(source, BinderPolicy::EverythingFree, None);
            assert!(
                mutated.contains("elsewhere_row"),
                "mutation did not flip {source:?}"
            );
        }
    }

    #[test]
    fn a_parameter_read_through_a_field_access_is_not_an_edge() {
        let names =
            free_names("module fixture\n\nfn f(rgb: RgbScaled) -> Int {\n  g(c: rgb.r)\n}\n");
        assert!(!names.contains("rgb"), "{names:?}");
    }

    #[test]
    fn a_variant_pattern_field_binding_is_not_an_edge() {
        let names = free_names(
            "module fixture\n\nfn f(o: Int?) -> Int {\n  match o {\n    Present { value: v } => v\n    Absent => 0\n  }\n}\n",
        );
        assert!(!names.contains("v"), "{names:?}");
    }

    #[test]
    fn a_qualified_chain_head_is_not_a_bare_reference() {
        let names = free_names_with_decls(
            "module fixture\n\nfn f() -> Bool {\n  extdeps.browser.chromium\n}\n",
            &["something_else"],
        );
        assert!(!names.contains("extdeps"), "{names:?}");
    }

    #[test]
    fn a_chain_head_that_a_module_declares_is_still_an_edge() {
        let names = free_names_with_decls(
            "module fixture\n\nfn f() -> Bool {\n  some_data_row.field\n}\n",
            &["some_data_row"],
        );
        assert!(names.contains("some_data_row"), "{names:?}");
    }

    #[test]
    fn a_free_reference_inside_a_match_arm_is_an_edge() {
        let names = free_names(
            "module fixture\n\nfn f(o: Int?) -> Int {\n  match o {\n    Present { value: v } => elsewhere_row\n    Absent => 0\n  }\n}\n",
        );
        assert!(names.contains("elsewhere_row"), "{names:?}");
    }

    #[test]
    fn a_free_function_value_reference_is_an_edge() {
        let names = free_names("module fixture\n\nfn f() -> Bool {\n  elsewhere_row\n}\n");
        assert!(names.contains("elsewhere_row"), "{names:?}");
    }

    #[test]
    fn a_name_spelled_like_a_parameter_is_not_an_edge() {
        let names = free_names(
            "module fixture\n\nfn f(elsewhere_row: Bool) -> Bool {\n  elsewhere_row\n}\n",
        );
        assert!(!names.contains("elsewhere_row"), "{names:?}");
    }

    #[test]
    fn a_let_bound_name_is_not_an_edge() {
        let names = free_names(
            "module fixture\n\nfn f() -> Bool {\n  let elsewhere_row = true\n  elsewhere_row\n}\n",
        );
        assert!(!names.contains("elsewhere_row"), "{names:?}");
    }

    #[test]
    fn a_lambda_parameter_is_not_an_edge() {
        let names = free_names(
            "module fixture\n\nfn f(xs: List<Bool>) -> Bool {\n  map(xs, elsewhere_row => elsewhere_row)\n}\n",
        );
        assert!(!names.contains("elsewhere_row"), "{names:?}");
    }

    #[test]
    fn a_free_name_captured_inside_a_lambda_is_an_edge() {
        let names = free_names(
            "module fixture\n\nfn f(xs: List<Bool>) -> Bool {\n  map(xs, x => elsewhere_row)\n}\n",
        );
        assert!(names.contains("elsewhere_row"), "{names:?}");
    }

    #[test]
    fn a_let_value_reads_the_outer_binding() {
        let names = free_names(
            "module fixture\n\nfn f() -> Bool {\n  let elsewhere_row = elsewhere_row\n  true\n}\n",
        );
        assert!(names.contains("elsewhere_row"), "{names:?}");
    }
}

#[cfg(test)]
mod multi_entry_index_sharing_control_tests {
    use super::{
        multi_entry_index_sharing_control, MultiEntryIndexBuild, MultiEntryIndexBuildKind,
    };

    fn build(digest: u64, site: &str) -> MultiEntryIndexBuild {
        MultiEntryIndexBuild {
            name_set_digest: digest,
            modules: 7,
            site: site.to_string(),
            kind: MultiEntryIndexBuildKind::NameSetIndex,
        }
    }

    fn scratch(digest: u64, site: &str) -> MultiEntryIndexBuild {
        MultiEntryIndexBuild {
            name_set_digest: digest,
            modules: 7,
            site: site.to_string(),
            kind: MultiEntryIndexBuildKind::ScratchCachesOverExistingSet,
        }
    }

    #[test]
    fn distinct_name_sets_are_admitted() {
        assert_eq!(
            multi_entry_index_sharing_control(&[build(1, "a:1"), build(2, "b:2")]),
            Ok(2)
        );
    }

    #[test]
    fn one_name_set_built_twice_refuses_with_both_sites() {
        let err =
            multi_entry_index_sharing_control(&[build(1, "a:1"), build(2, "b:2"), build(1, "c:3")])
                .unwrap_err();
        assert!(
            err.contains("MultiEntryIndexBuiltTwiceForOneNameSet"),
            "{err}"
        );
        assert!(
            err.contains("a:1") && err.contains("c:3") && !err.contains("b:2"),
            "{err}"
        );
    }

    #[test]
    fn scratch_kind_does_not_count_as_a_second_name_set_index() {
        assert_eq!(
            multi_entry_index_sharing_control(&[
                build(1, "a:1"),
                scratch(1, "s:1"),
                scratch(1, "s:2"),
            ]),
            Ok(1)
        );
    }
}

/// THE CONTROL FOR `a_child_peak_resident_inherits_the_predecessor_address_space`: a tiny child under
/// a large parent must read small. The parent touches 512 MiB and keeps it live, spawns this test
/// binary as the child, and the child reports `peak_rss_vhwm_bytes` beside the raw `ru_maxrss` it
/// would have reported before the fix. The child's own peak is a few MiB; the parent's is over 512.
#[cfg(all(test, target_os = "linux"))]
mod peak_resident_inheritance_control_tests {
    const CHILD: &str = "GUNBC_PEAK_RSS_CONTROL_CHILD";
    const PARENT_BYTES: usize = 512 * 1024 * 1024;

    #[test]
    fn peak_rss_vhwm_bytes_is_not_the_spawning_parents() {
        if std::env::var(CHILD).is_ok() {
            let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
            unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
            println!(
                "PEAK_CONTROL vmhwm={} raw_ru_maxrss={}",
                super::peak_rss_vhwm_bytes().expect("VmHWM readable"),
                (ru.ru_maxrss as u64) * 1024
            );
            return;
        }
        let mut big = vec![0u8; PARENT_BYTES];
        for page in big.chunks_mut(4096) {
            page[0] = 1;
        }
        let out = std::process::Command::new(std::env::current_exe().expect("test exe"))
            .args([
                "--exact",
                "cli_run::peak_resident_inheritance_control_tests::peak_rss_vhwm_bytes_is_not_the_spawning_parents",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD, "1")
            .output()
            .expect("child process");
        std::hint::black_box(&big);
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        let line = text
            .lines()
            .find_map(|l| l.find("PEAK_CONTROL").map(|at| &l[at..]))
            .unwrap_or_else(|| panic!("child printed no reading: {text}"));
        eprintln!("{line}");
        let field = |name: &str| -> u64 {
            line.split_whitespace()
                .find_map(|f| f.strip_prefix(name))
                .and_then(|v| v.parse().ok())
                .unwrap_or_else(|| panic!("no {name} in {line}"))
        };
        let vmhwm = field("vmhwm=");
        let raw = field("raw_ru_maxrss=");
        assert!(
            raw >= (PARENT_BYTES as u64) / 2,
            "the control child did not inherit the parent's peak, so this test discriminates nothing: {line}"
        );
        assert!(vmhwm > 0, "a Measured peak must exist: {line}");
        assert!(
            vmhwm < (PARENT_BYTES as u64) / 2,
            "the child's own peak read as the parent's: {line}"
        );
    }
}
