// CLIPPY ROSTER -- 256 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::assertions_on_constants,  // 1
    clippy::clone_on_copy,  // 1
    clippy::cloned_ref_to_slice_refs,  // 2
    clippy::collapsible_str_replace,  // 1
    clippy::disallowed_macros,  // 94
    clippy::doc_lazy_continuation,  // 2
    clippy::empty_line_after_doc_comments,  // 4
    clippy::enum_variant_names,  // 1
    clippy::iter_kv_map,  // 1
    clippy::manual_is_multiple_of,  // 1
    clippy::manual_strip,  // 3
    clippy::map_identity,  // 2
    clippy::missing_const_for_thread_local,  // 2
    clippy::needless_borrow,  // 2
    clippy::needless_lifetimes,  // 1
    clippy::only_used_in_recursion,  // 1
    clippy::ptr_arg,  // 4
    clippy::redundant_closure,  // 3
    clippy::single_char_add_str,  // 2
    clippy::too_many_arguments,  // 2
    clippy::type_complexity,  // 7
    clippy::unnecessary_to_owned,  // 12
    clippy::unneeded_struct_pattern,  // 1
    clippy::useless_vec,  // 1
    dead_code,  // 88
    unused_imports,  // 14
    unused_mut,  // 3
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
use crate::v1_compiler_infer_env::TypeEnv;
use crate::v1_compiler_infer_items::{item_kind, ItemInfo, ItemKind, ResolvedGraph, TypedModule};
use crate::v1_compiler_infer_lookup::global_bare_callable_node;
use crate::v1_compiler_infer_method::infer_builtin_call_type;
use crate::v1_compiler_infer_sigs::{lookup_resolved_sig, ResolvedFuncEnv, ResolvedFuncSig};
use crate::v1_compiler_infer_types::node_declaration_identity;
use crate::v1_compiler_parse;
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
    param_node_name_at, param_node_type_expr, type_reference_identity, CompilerDiagnostic,
    Connective, ErrorNode, ExprData, ExprErrorKind, InferredNode, InternTable, MatchPattern,
    NewlineIndex, Node, TypeDeclarationProvenance, TypeReferenceIdentity,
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
mod remote_client_slots;
pub(crate) use remote_client_slots::bootstrap_declaration_entry;
pub use remote_client_slots::{
    run_bootstrap_dag_operation, write_remote_client_unavailable_receipt, RemoteClientUnavailable,
};
pub mod required_ci_measurement;
pub mod stage0_command;
pub use claim_execution::*;
pub mod fixture_row_route;
pub mod http_ingress_host;
mod native_cache_namespace;
mod required_floor_runner;
pub(super) mod resolved_program_store;
mod serve_budget_refusal;
pub use emitted_crate_workspace_host::{run_emitted_crate_workspace, EmittedCrateWorkspaceHeld};
pub use emitted_crate_workspace_host::{write_emitted_workspace, EmittedWorkspace};
pub use native_lane_runner::{
    emitted_build_not_clean_cause, run_native_claim_program, run_native_serve_program,
    run_required_v2_native, run_self_host, run_self_host_frontier, run_v2_native_cli,
    run_v2_native_cli_emit, run_v2_native_frontier, NativeClaimProgramAttempt,
    NativeClaimProgramRun, NativeFrontierRun, NativeRouteOutcome, NativeServeContention,
    NativeServeLaunches, NativeServePhases, NativeServeProgramRun, PreparationCause,
    PreparationRefusal, SelfHostHeld, V2NativeCliHeld,
};
pub(crate) use required_floor_runner::*;
mod entry_resolve;
pub mod pre_entry_phase;
pub use entry_resolve::resolve_virtual_entry_compile_closure;
pub(crate) use entry_resolve::*;

pub use entry_resolve::{
    process_shared_index_or_refuse, resolve_entry_graph, resolve_entry_with_index,
    resolve_entry_with_index_typed, resolve_seeded_compile_closure, EntryResolveRefusal,
};
mod p1_cohort;
pub(crate) use census_heads::*;
pub(crate) use p1_cohort::*;
#[cfg(any(test, feature = "test_hooks"))]
mod declared_refs;
#[cfg(any(test, feature = "test_hooks"))]
pub use declared_refs::declared_import_closure_binding_observation_from_resolved;
#[cfg(test)]
mod complexity_gates;
#[cfg(test)]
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
pub use witness_gates::witness_layer_roots;
pub(crate) use witness_gates::*;
#[cfg(any(test, feature = "test_hooks"))]
mod class_b_census;
mod transport_word;
#[cfg(any(test, feature = "test_hooks"))]
pub(crate) use class_b_census::*;
#[cfg(test)]
mod non_fold_residue;
#[cfg(test)]
pub(crate) use non_fold_residue::*;
mod compile_clean;
pub use compile_clean::compile_clean_diagnostic_is_hard;
pub(crate) use compile_clean::*;
mod test_marker;
// THE BASELINE RECONSTRUCTION RIDES THE SAME SWEEP the index above is built by, which is why it
// is registered here rather than beside it: `run_dag_parse_sweep` is the one parse both consume,
// and a second acquisition of the corpus to answer a second question is the cost-shape defect
// gunbc.design_argument::how_to_work names.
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
// The `gunbc test <label>` seam. Wired by `#[path] mod` rather than as a `pub mod` in lib.rs so
// the emitted crate's exported surface is unchanged; the obligation is enrolled in
// `gunbc.target_invocation_seed_growth`.
pub mod user_work_scope;
// The build slice the executable is compiled from and its identity, ONE spelling: build.rs includes
// this same file to stamp the identity, and `gunbc test` re-derives it over its checkout. Enrolled in
// `gunbc.target_invocation_seed_growth`.
pub mod build_slice_identity;

#[path = "target_invocation_host.rs"]
pub mod target_invocation_host;

#[path = "partition_crate_boundary_host.rs"]
mod partition_crate_boundary_host;

#[path = "emitted_closure_compile_host.rs"]
mod emitted_closure_compile_host;

// TEST-ONLY, and wired the same #[path] way as the hosts above rather than through lib.rs: the
// falsifier exists to be invoked by one #[ignore] test and has no production caller, so declaring
// it unconditionally would put a module nothing calls into every release build.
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

    /// DISCRIMINATING RED for the allocator-to-emitter edge. The substrate fixture proves the
    /// allocator's bounded choice; this seed-side fixture proves the Rust emitter actually uses
    /// that choice at both the declaration and call sites. Hard-coding `_0` in the emitter makes
    /// this fail even while every allocator-only assertion remains green.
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
        .file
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

// cargo's build-output dir (a `target` dir beside a Cargo.toml) is realization output, not
// source: a corpus copy under it (e.g. target/func_env_semantic_baseline_corpus/dag/**) must
// never enter a module index beside the tree it was copied from. A source root passed FROM
// inside target/ is still walked — only descent into the output dir is refused.
pub(crate) fn is_cargo_target_output_dir(
    parent: &std::path::Path,
    child: &std::path::Path,
) -> bool {
    child.file_name().and_then(|n| n.to_str()) == Some("target")
        && parent.join("Cargo.toml").is_file()
}

/// Why the `.dag` listing of a root cannot be taken. Typed so the module-index walk can name the
/// cause (`ModuleIndexRefusal`); every other caller reads it as the located string it renders to.
pub(crate) enum DagCollectError {
    Unreadable(String),
    /// A directory whose name ends in `.dag`: a source path that cannot be read as a source, and
    /// that listing would otherwise recurse into, reading as an empty source (green).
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
    // This directory's own `.dag` files are admitted as one listing, so a ledger row directory
    // contributes its derived roster from the same bytes (`derived_row_roster::acquire_dir_files`).
    let mut here = Vec::new();
    for entry in entries {
        let path = entry.path();
        let named_dag = path.extension().map(|e| e == "dag").unwrap_or(false);
        // A linked directory can gain members outside the recorded subtree, even if its
        // target is absent today. Record the target on the same read as the listing.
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

/// Module-less `.dag` fragments (parse fixtures) are excluded from the compile entry
/// set. Fail-closed visibility: list every skipped path so a forgotten `module` decl
/// in real source is surfaced, not silently dropped.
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

/// Every `.dag` file under `root_prefix` that carries no `module` declaration, and is therefore
/// absent from the module index the subject is discovered from. Walks the filesystem rather than
/// the index precisely because the index cannot represent these files -- asking the index would
/// be asking the population that already excluded them.
fn moduleless_dag_entry_paths_under_root(root_prefix: &str) -> Result<Vec<String>, String> {
    let root_abs = process_workspace_root().join(root_prefix);
    let mut paths = Vec::new();
    // THE FALLIBLE WALK, NOT THE PANICKING WRAPPER. `collect_dag_files` is
    // `collect_dag_files_result(..).unwrap_or_else(|e| panic!(..))`, so a missing root, a root
    // that is a regular file, or any `read_dir` failure bypassed `CompileDisposition` with an
    // untyped panic where a located refusal belongs. Fixing the per-FILE read while the
    // DIRECTORY walk still panicked would have been half a repair.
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

#[cfg(test)]
/// The member names an `import path { A, B }` line names explicitly.
///
/// An import edge is the AUTHORITY for a name it names: the author has already said
/// which module they mean. Consulting the global bare census for such a name asks a
/// question that was answered at the import site, and can re-open as AMBIGUOUS a name
/// the author already disambiguated -- which is why this set is subtracted from the
/// bare-name universe before the census is asked anything.
pub(crate) fn explicit_import_member_names(content: &str) -> BTreeSet<String> {
    let mut names = BTreeSet::new();
    let mut in_block = false;
    for line in content.lines() {
        let trimmed = line.trim();
        // THE MEMBER LIST SPANS LINES. The corpus writes the multi-line form freely --
        // `dag/std/computation.dag` opens `import std.termination {` and lists
        // `RankingDimension` on the NEXT line -- so reading members only when `{` shares the
        // `import` line missed the disambiguating import at the very sites that had one, and
        // the resolver refused a name the author had already named the module for. This
        // scans from the opening brace to the closing one, whether or not they share a line.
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
            // `A as B` binds B locally; the local binder is what a bare reference names.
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

// SCAFFOLD (gunbc.design_argument::self_hosting seed-retained HAND-RUST — authority: gunbc.cli_run_workspace_root_scaffold;
// receipt: docs/plans/cli-run-reconcile-defork.md#interim-workspace-root-scaffold;
// witness: dag/test/claim/cli_run_workspace_root_hand_rust_witness.dag).
// 🟡 dissolve-on: workspace_root_from — runtime workspace-root discovery in HAND-Rust
// (landed on main as #6484 .git-ancestor walk); DISSOLVES WHEN cli_run.rs Chunk F lands
// (cli-run-reconcile-defork.md → GENERATED workflow host-effect apply) OR ROADMAP
// 5-dissolve-patches cli_run.rs shrink retires HAND path-dependent root entirely.
// Discriminating receipt: workspace_root_discovery_tests (same kernel as workspace_root()).
/// Single authority for workspace-root discovery (.git ancestor walk).
/// `workspace_root()` memoizes from the process cwd; tests pass an explicit start path.
pub(crate) fn workspace_root_from(start_cwd: &Path) -> PathBuf {
    workspace_root_resolve(spawn_workspace_root_env().as_deref(), start_cwd)
}

/// THE CHECKOUT ROOT RECEIVED AT SPAWN, the dissolution this scaffold named from the start
/// (`release bins receive checkout-root at spawn (env/argv)`), landed for the one population that
/// needs it: a release locus (`gunbc.live_deploy.emit` `release_locus_install_steps` — the approval
/// broker's and the microVM slot controller's) is dag/ + src/v2 + the binary + a tree receipt and
/// is NOT a git checkout, so the walk below refused it and neither unit could start (parent ruling
/// 2026-09-21, measured on srv1: `gunbc-microvm-slot@srv1-13` exit 101, `gunbc-approval-broker`
/// dead). Authority for the name and the marker: `gunbc.cli_run_workspace_root_scaffold`
/// `gunbc_workspace_root_env_name` / `release_locus_tree_receipt_name`, projected into the seed by
/// `gunbc.release_locus_seed_constants_emit` and re-exported below. The seed does NOT transcribe
/// them: a spelling that moves on the .dag side moves here at the next regen, and a hand edit of
/// the generated file is refused by the generated-artifact drift wall.
///
/// ONE ENV, READ AT ONE SITE, CONSUMED BY BOTH ROOTS: `workspace_root()` and
/// `process_workspace_root()` are the only readers, through this function, and no caller re-reads
/// it. WHEN SET IT IS THE AUTHORITY: the git / Cargo.toml walk is not consulted, and a value that
/// does not name a locus (no `dag/`, or no tree receipt) refuses naming the path and the missing
/// member rather than falling back to the walk — a wrong root silently replaced by a walked one is
/// the class the walk itself was written against. WHEN UNSET nothing changes.
pub(crate) use crate::release_locus_seed_constants_generated::{
    GUNBC_WORKSPACE_ROOT_ENV, RELEASE_LOCUS_TREE_RECEIPT_NAME,
};

fn spawn_workspace_root_env() -> Option<String> {
    std::env::var(GUNBC_WORKSPACE_ROOT_ENV)
        .ok()
        .filter(|v| !v.trim().is_empty())
}

/// The resolver over supplied values, so a test can drive the env arm without touching the
/// process environment: `spawn` set → the locus or a refusal, never the walk; `spawn` unset → the
/// `.git`-ancestor walk exactly as before.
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

/// The locus check as a typed refusal, so `bind_process_workspace_root` reports it through its
/// own exit contract; `spawn_workspace_root_admitted` is the same check for the readers that
/// still answer an absent root with a panic.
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
/// The erasing projection `func_sig_if_resolved` was deleted from production in the
/// callable-candidate cut: mapping `FuncSigAmbiguous` onto the same `None` that means "no such
/// signature" is what kept the ambiguity arm unreachable for its consumers. These tests are the
/// eleventh consumer, and they are the one place the collapse is legitimate -- they PIN the
/// legacy `ImportScoped` policy and assert its first-hit behaviour, where an ambiguity cannot
/// arise, and the other assertion is a genuine miss. Keeping the collapse here, named and local
/// to the tests, is what stops it from becoming a production projection again.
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
    use super::{entry_resolve, explicit_import_member_names, BarePositions};

    fn references(src: &str) -> entry_resolve::ParsedFileReferences {
        entry_resolve::parsed_file_references(
            "fixture/bare_candidates.dag",
            src,
            "t",
            &std::collections::HashSet::new(),
        )
        .expect("fixture must parse")
    }

    fn module_self_declared_names(src: &str) -> std::collections::BTreeSet<String> {
        if src.starts_with("module ") {
            references(src).module_declared
        } else {
            references(&format!("module t\n{src}")).module_declared
        }
    }

    fn parsed(src: &str) -> BarePositions {
        let mut refs = references(src);
        refs.positions.undotted.extend(refs.authored_types);
        refs.positions
    }

    pub(super) const SERVICE_SPECIMEN: &str = "module ext.svc\n\
        service ext.Stats {\n\
          config {\n\
            endpoint: \"http://localhost\"\n\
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

    /// THE DEFECT THIS READER REPLACES THE SCANNER FOR: a service operation's `response { .. }`
    /// block is a production of the grammar, not a reference to a declaration named `response`.
    /// The byte scanner reported `response`, so a top-level `fn response` anywhere in the pool
    /// (#12421) refused every file carrying such a block.
    #[test]
    fn a_service_response_block_is_not_a_reference_to_response() {
        let c = parsed(SERVICE_SPECIMEN);
        assert!(!c.undotted.contains("response"), "{:?}", c.undotted);
        assert!(!c.callees.contains("response"));
        assert!(!c.dotted_heads.contains("response"));
        // The discriminator (ported from #12600's scanner control): a genuine call to `response`
        // in the SAME file is still a reference, so the reader did not buy the fix by going blind
        // to the spelling.
        let calling = parsed(&format!(
            "{SERVICE_SPECIMEN}fn use_it() -> String {{ response(result: \"x\") }}\n"
        ));
        assert!(
            calling.callees.contains("response"),
            "{:?}",
            calling.callees
        );
    }

    /// A named argument's LABEL names a parameter of the callee, never a declaration.
    #[test]
    fn a_named_argument_label_is_not_a_reference() {
        let c = parsed("module t\nfn f() -> Int { g(label_arg: 1) }\n");
        assert!(!c.undotted.contains("label_arg"), "{:?}", c.undotted);
        assert!(
            c.callees.contains("g"),
            "positive control: the callee is collected"
        );
    }

    /// A FIELD after `.` names a member of the receiver's type, never a declaration; a free
    /// receiver is a dotted head, answered by the services census first.
    #[test]
    fn a_field_after_a_dot_is_not_a_reference() {
        let c = parsed("module t\nfn f(row: Row) -> Int { row.field_name + other_row.width }\n");
        for field in ["field_name", "width"] {
            assert!(!c.undotted.contains(field), "{field}: {:?}", c.undotted);
            assert!(!c.dotted_heads.contains(field));
        }
        assert!(!c.undotted.contains("row"), "a parameter receiver is bound");
        assert!(!c.dotted_heads.contains("row"));
        assert!(
            c.dotted_heads.contains("other_row"),
            "a free receiver is a dotted head"
        );
        assert!(!c.undotted.contains("other_row"), "and only a dotted head");
        assert!(
            c.undotted.contains("Row"),
            "positive control: the parameter type is a reference"
        );
        let typed = parsed(
            "module t\nfn f(xs: List<Item>) -> Out { 1 }\ndata d: DataTy = 1\ntype R { fld: FieldTy }\n",
        );
        for ty in ["Item", "Out", "DataTy", "FieldTy"] {
            assert!(
                typed.undotted.contains(ty),
                "{ty} at an authored type position: {:?}",
                typed.undotted
            );
        }
        assert!(
            !typed.undotted.contains("fld"),
            "a record field label is not a reference"
        );
        let op = parsed(
            "module t\nservice ext.B {\n  operation Launch {\n    input { headless: String = \"false\" }\n    output { context: BrowserContext from \"stdout\" }\n    transport shell { argv: [\"run\", \"{headless}\"] }\n  }\n}\ntype S = Unknown { raw: String } | Known\n",
        );
        for label in ["context", "headless", "raw"] {
            assert!(
                !op.undotted.contains(label),
                "{label} is a field label: {:?}",
                op.undotted
            );
        }
        assert!(
            op.undotted.contains("BrowserContext"),
            "an output field's TYPE is a reference: {:?}",
            op.undotted
        );
    }

    /// A record literal's KEY names a field of the literal's type, never a declaration.
    #[test]
    fn a_record_literal_key_is_not_a_reference() {
        let c = parsed("module t\nfn f() -> Point { Point { xcoord: 1, ycoord: seed } }\n");
        assert!(!c.undotted.contains("xcoord"), "{:?}", c.undotted);
        assert!(!c.undotted.contains("ycoord"));
        assert!(
            c.undotted.contains("Point"),
            "positive control: the record type is a reference"
        );
        assert!(
            c.undotted.contains("seed"),
            "positive control: a field VALUE is a reference"
        );
    }

    /// A LOCAL BINDER names the value it binds, and a later read of it is bound, not free.
    #[test]
    fn a_local_binder_and_its_reads_are_not_references() {
        let c = parsed("module t\nfn f() -> Int {\n  let local_total = seed()\n  local_total\n}\n");
        assert!(!c.undotted.contains("local_total"), "{:?}", c.undotted);
        assert!(
            c.callees.contains("seed"),
            "positive control: the bound value's call"
        );
    }

    /// A caret symbol literal is a Symbol, not a reference to a declaration.
    #[test]
    fn a_caret_symbol_literal_is_not_an_identifier_reference() {
        let c = parsed(
            "module t\nfn f() -> Int { match tokenize(text: \"x\", file: ^probe) { _ => 1 } }\n",
        );
        assert!(!c.undotted.contains("probe"), "{:?}", c.undotted);
        assert!(c.callees.contains("tokenize"));
    }

    /// `==` is a comparison: its operand stays a real reference.
    #[test]
    fn a_comparison_operand_is_a_reference() {
        let c = parsed(
            "module t\nfn f(xs: List<Int>) -> Bool { total == 1 && any(xs, f: e => e > 0) }\n",
        );
        assert!(c.undotted.contains("total"), "{:?}", c.undotted);
        assert!(
            c.callees.contains("any"),
            "a callee is a call position: {:?}",
            c.callees
        );
        let piped = parsed(
            "module t\nfn f(xs: List<Int>) -> Int { xs |> filter(e => e > 0) |> length() }\nfn g(xs: List<Int>) -> Int { xs.length() }\n",
        );
        for method in ["filter", "length"] {
            assert!(
                !piped.undotted.contains(method) && !piped.callees.contains(method),
                "a method name resolves through its receiver's type, never as a bare reference: \
                 {method} in {:?} / {:?}",
                piped.undotted,
                piped.callees
            );
        }
        assert!(!c.undotted.contains("e"), "the lambda parameter is bound");
        assert!(
            !c.undotted.contains("f"),
            "the named-argument label is not a reference"
        );
    }

    /// Lambda parameters in every position bind; a match arm's constructor is a reference and
    /// its payload leaf is a binder.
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
            assert!(
                !c.undotted.contains(bound),
                "{bound} is bound: {:?}",
                c.undotted
            );
            assert!(!c.dotted_heads.contains(bound), "{bound} is bound");
        }
        for reference in ["Absent", "Present", "name", "merge"] {
            assert!(
                c.undotted.contains(reference),
                "{reference} is a reference: {:?}",
                c.undotted
            );
        }
    }

    /// gunbc.design_argument::source_annotations: annotation prose is not program text, and the same word in code is.
    #[test]
    fn annotation_prose_is_not_a_reference_but_code_is() {
        let annotated =
            parsed("module m\n// the identity edge is a tag\nfn f() -> Bool { true }\n");
        assert!(!annotated.undotted.contains("edge"));
        assert!(!annotated.undotted.contains("identity"));
        let code = parsed("module m\nfn f() -> Bool { edge }\n");
        assert!(code.undotted.contains("edge"));
    }

    /// An import edge is the authority for a name it names, so the resolve loop subtracts
    /// these before consulting the global bare census. Without that precedence, an author
    /// who added the disambiguating import would STILL see the ambiguity refusal, because
    /// the import does not remove the name from the census's candidate set.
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

    /// The multi-line member list is what the corpus actually writes, and missing it was a
    /// real refusal: dag/std/computation.dag imports `RankingDimension` from std.termination
    /// on the line AFTER the brace, and the resolver refused it as ambiguous against
    /// v2.std.cardinality anyway. RED before the block scan landed.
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

    /// Every coproduct shape the corpus actually writes. The multiline form is the one
    /// review 55386 caught being missed, and it is how `std.spatial_frame` declares
    /// `ExtentInFrame` and `std.realization_schedule` declares `Predicted` — two of the
    /// four variants this guard exists for.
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
            "Result",
            "Ok",
            "Err",
            "volume_row",
            "trim_one",
            "id",
        ] {
            assert!(
                names.contains(expected),
                "missing self-declared name {expected}"
            );
        }
        for parameter in ["x", "s", "S", "ok", "err", "t"] {
            assert!(
                !names.contains(parameter),
                "local parameter {parameter} leaked into module scope"
            );
        }
    }

    /// A coproduct may be spaced out. `std.measure`'s `Dimension` puts blank lines
    /// between groups of variants and `Volume` sits after one; breaking the block scan
    /// on the blank line dropped it and silently reopened the edge this guard closes.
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

    // A type ALIAS does not declare its target. `type List<element> = FreeMonoid<element>`
    // declares `List`; `FreeMonoid` is a REFERENCE OUT, and collecting it here suppressed the
    // closure edge to its declaring module — an UNDER-pull, the dangerous direction. Review
    // 55399 called this correctly; an earlier revision carried it as a marked known gap, which
    // records how debt ENDS and does not authorize creating it.
    //
    // Discriminator: the RHS shape — a coproduct alternates (`|`) or carries a record payload
    // (`{`); an alias does neither.
    //
    // THE ARM THAT SHAPE CANNOT DECIDE: `type X = Foo` with a bare capitalized RHS is an alias
    // here, but the same bytes would spell a single-alternative coproduct if the grammar admits
    // one. Censused across `dag` + `src/v2` + `src/v1`: 60 occurrences, every one ALIAS. 47 name
    // a type declared in ANOTHER module (the suppressed edge was real — 47 instances wide). 13
    // name a type declared in the SAME FILE, each hand-checked (`type FileEntry {` under
    // `type FileClassification = FileEntry`, `type ParseTableRealization {` under
    // `type ParseTable`, and eleven more); those are inert either way — a same-file `type` head
    // is already in this set via the declaration-head arm, so the resolve loop skips the name
    // before the pool is consulted. ZERO of the 60 is a single-alternative coproduct.
    //
    // NOT claimed: that the ambiguity is impossible. `type X = Foo` with `Foo` declared nowhere
    // is undecidable from the RHS alone and can be authored tomorrow; the residual failure would
    // be an OVER-pull, not an under-pull.
    #[test]
    fn an_alias_target_is_a_reference_out_not_a_declared_variant() {
        let names = module_self_declared_names(
            "type List<element> = FreeMonoid<element>\ntype Bit = Bool\n",
        );
        assert!(names.contains("List"), "the alias itself is declared here");
        assert!(
            !names.contains("element"),
            "the alias binds its own type parameter"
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

    /// A record body's field labels are not declarations the module exports.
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

// The wire-body encoding laws of the REST actuation paths. This module formerly also witnessed the
// roadmap acceptance-history projection builtin; that builtin left with its committed seed carrier,
// and the acceptance history has exactly one home now — the roadmap event log. The receipt-LINE law
// is .dag (gunbc.roadmap.roadmap_operator_acceptance) and is witnessed there.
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

    // A record field's wire key is the `from` key of its DECLARATION, so a serialized record needs
    // its type declared in the loaded closure. These shapes live in
    // dag/test/fixture/wire_body_encoding_types.dag and are loaded through the one execution route
    // (`load_entry_for_functions`), the same route `gunbc run` takes.
    fn fixture_ctx() -> InterpContext {
        let root = crate::cli_run::workspace_root();
        let roots = vec![
            root.join("dag").display().to_string(),
            root.join("src/v2").display().to_string(),
        ];
        let entry = root
            .join("dag/test/fixture/wire_body_encoding_types.dag")
            .display()
            .to_string();
        let (_, ctx, _) = crate::cli_run::load_entry_for_functions(
            &crate::cli_run::EntrySession::per_entry(&roots),
            crate::cli_run::ProgramEntry::Path(&entry),
            &["w_wire_body_encoding_types_anchor"],
            ExecutionMode::Hermetic,
            None,
            None,
        )
        .expect("the wire-body fixture resolves and typechecks");
        ctx
    }

    // WHAT A REST BODY DOES WITH AN ABSENT OPTIONAL FIELD, ESTABLISHED BY EXECUTION RATHER THAN BY
    // READING THE FUNCTION. `extdeps.github.rulesets` decodes one `parameters` key whose object
    // differs per rule type as the union of the readable shapes, so a required_status_checks rule
    // constructs the merge_queue fields as `none`. Whether those keys are OMITTED from the PUT body
    // or sent as seven explicit nulls is a WIRE fact and decides whether a converge run's body is
    // one GitHub accepts -- and it is an actuation prerequisite for the merge-queue sign-off, so it
    // needed a receipt rather than a mechanism argument.
    //
    // The positive control is the same record with the field PRESENT: without it, a serializer that
    // dropped every field would pass the absence assertion.
    #[test]
    fn wire_body_omits_absent_optional_record_fields() {
        let ctx = fixture_ctx();
        let absent = v1_interpreter::Value::Record {
            type_name: ctx.sym("WireRuleParameters"),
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
            type_name: ctx.sym("WireRuleParameters"),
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

    // THE BODY GOOGLE IAM ACCEPTS FOR setIamPolicy, ESTABLISHED BY EXECUTION. `extdeps.cloud.gcp.iam`
    // `GcpBinding.condition` is `IamCondition?` (std Optional). A policy read back by getIamPolicy
    // and extended by the reconciler carries one binding with no condition (Absent) beside one with
    // a condition (Present). Google's REST reference for google.iam.v1.Policy / Binding / google.type.Expr
    // (https://cloud.google.com/iam/docs/reference/rest/v1/Policy,
    // https://cloud.google.com/secret-manager/docs/reference/rest/v1/Policy#Binding) is proto3 JSON:
    // an unset `condition` is an absent key and a set one is the Expr object itself. mtcollins1's
    // first secret grant was refused HTTP 400 `Unknown name "_variant" at policy.bindings[1].condition`
    // because the encoder emitted std Optional's internal `{"_variant":"Present","value":...}`.
    #[test]
    fn wire_body_encodes_optional_as_its_payload_or_omits_it() {
        let ctx = fixture_ctx();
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
                type_name: ctx.sym("WireGcpBinding"),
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
            type_name: ctx.sym("WireIamCondition"),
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
            type_name: ctx.sym("WireGcpPolicy"),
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

/// The workspace root is a property of where the process RUNS, never of where the binary was
/// COMPILED. A `CARGO_MANIFEST_DIR` bake is not a runtime fact: CI shares release binaries
/// across jobs via artifacts, and build and consuming jobs can land on runner instances whose
/// checkouts sit at different absolute paths — the baked path then names a SIBLING runner's
/// tree (observed 2026-07-11: `build_module_path_index` refusing srv2-01 paths against a baked
/// srv2-02 root after the #6472 job split).
///
/// Derivation: nearest ancestor of the process cwd that is a checkout root (`.git` entry — a
/// directory for clones, a file for worktrees), computed once per process. A cwd outside any
/// checkout refuses loudly — no fallback to a compile-time path (gunbc.design_argument::fail_closed: refuse, never
/// widen).
// SCAFFOLD (gunbc.design_argument::self_hosting hand-Rust shrink-to-zero, dissolution named): runtime checkout-root derivation
// (#6484 / #6472 job-split). Dissolves when release bins receive checkout-root at spawn
// (env/argv) or Step 5 deletes this Rust parallel and the v2 floor workflow owns path
// resolution.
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

/// Receive the checkout root from the request rather than walking up to find a `.git`.
///
/// This is the dissolution THIS SCAFFOLD ALREADY NAMES -- "release bins receive checkout-root at
/// spawn (env/argv)" -- discharged for the population that can supply it: a `run` whose source
/// roots name their own base. The walk stays for every caller that supplies nothing, so no
/// existing invocation changes, and the two roots this file memoizes are bound to ONE derived
/// directory rather than to two independent proxies for it (gunbc.design_argument::single_authority: one fact, one
/// authority). They were never two facts -- in a checkout they are the same directory, and outside
/// one the walk simply has no answer.
pub(crate) fn bind_checkout_root(root: PathBuf) {
    let _ = CHECKOUT_ROOT.set(root);
}

/// The process working directory is one mutable cell shared by every test thread in this binary,
/// and `cargo test` runs those threads concurrently. A test that chdirs therefore does not perturb
/// only itself: for the width of the call it redirects every RELATIVE path any concurrent test
/// resolves, and the restore idiom (`prior = current_dir(); chdir(ws); …; chdir(prior)`) can hand
/// the cwd back while a sibling is still mid-read. That is the nondeterminism `entry_admission_tests`
/// already measured on this file — a DIFFERENT pair of tests failing on each run of identical code
/// — and the victim population is not the mutators, it is every non-ignored test in the binary.
///
/// So the gate is REACHABILITY, not a grep for the literal in a test body. All seven mutators this
/// module was written to remove reached the call through a helper (`with_workspace_cwd`,
/// `enter_workspace`, and three roster helpers), so a body-local check would have been green over
/// every one of them, and would go green again the first time someone moves the write one call
/// deeper. This computes the same transitive closure the census did.
///
/// CONTAINMENT IS BRACE DEPTH, NOT INDENTATION, and the first cut of this module got that wrong in
/// the direction that matters. Taking a declaration's extent as "up to the next declaration at the
/// same or shallower indent" makes a top-level `fn` swallow every `mod` that follows it, so a
/// module-level line was attributed to the preceding function — which here was `workspace_root`
/// itself, a function nearly every test calls. The closure then reported 220 offenders. An
/// over-approximating gate is the absorbing fallback gunbc.design_argument::fail_closed refuses: it would have been cited as
/// coverage while carrying no information. Extents are now closed on real brace depth, computed
/// over a projection with comments and string bodies removed.
///
/// SCOPE, declared rather than implied: the guarded population is the tests the required unit lane
/// actually runs (`cargo test --release -p v1-compiler --lib`, `gunbc.repo.repo_self_build`
/// `repo_self_test_command`), and the EVIDENCE population is the whole of that lane's library
/// source — every `.rs` file under the crate root, not this file alone. Scanning one file while
/// claiming the lane was a selection view read as a population, and is the finding of review
/// 58640. The `#[ignore]`d live-corpus tests still reach mutators and are the
/// named residue — excluded here because the gating lane does not run them, not because they are
/// safe. Their next-rung trigger is the capability "every live-tree test resolves paths from an
/// explicitly passed root", after which the ambient write has no consumer in the test tree and the
/// call can be removed rather than merely counted.
///
/// Rung: the class was found BELOW the ladder (a silently wrong answer — a test resolves against
/// another tree and can pass or fail either way, with no typed refusal anywhere). For the gating
/// population the state is now absent; this lens is what keeps it absent, so that population sits
/// at 2, mechanically preventable, with ceiling 4 named above.
/// Class: `gunbc.recurring_failure_mode` `ambient_process_state_read_by_a_concurrent_reader`.///
/// THIS MODULE IS MACHINERY THAT DISSOLVES, AND SAYS SO RATHER THAN WAITING TO BE ASKED. It is
/// several hundred lines of hand-Rust that re-authors a slice of Rust name resolution in
/// prose-scanning form — a parallel representation of something the substrate will own, and by
/// gunbc.design_argument::how_to_work's test it does NOT survive the terminal architecture. It is admitted as rung-2
/// machinery, which gunbc.design_argument::guarantee_ladder (dissolution on climb) requires to be DELETED by the climb it enables rather than kept beside
/// it: when the trigger above lands and every reader in the population resolves from an explicitly
/// passed root, the ambient write has no consumer, the invalid state has no constructor, and there
/// is nothing left for a scanner to scan. The whole module goes then — the wall, the closure, and
/// the projection controls with it, since those exist only to make this scanner honest and have no
/// subject once it is gone. What does NOT go is the fact it defends, which by then is carried by
/// construction instead. Read as a permanent lens it would be exactly the parallel authority gunbc.design_argument::single_authority
/// forbids; read as a countdown to its own deletion it is the cheapest thing that keeps the class
/// absent until the capability exists.
#[cfg(test)]
mod process_cwd_mutation_reachability_gate {
    use std::collections::{BTreeMap, BTreeSet};

    /// THE BARE CALLEE NAME, NOT THE QUALIFIED PATH. Seeding on `std::env::set_current_dir` would
    /// match only the spelling the corpus happens to use today: a future author who writes
    /// `use std::env;` and calls `env::set_current_dir(…)`, or imports the function directly and
    /// calls it unqualified, would leave the gate green while reintroducing the exact defect. The
    /// call is matched as an identifier-bounded callee below, so every path spelling of the same
    /// function seeds the closure. Residue, stated rather than implied: a rename-import
    /// (`use std::env::set_current_dir as chdir`) still escapes, because the callee is then a
    /// different identifier — that is the same residue the module ceiling already names, and it is
    /// narrower than the qualified-path-only form it replaces.
    ///
    /// SPELLED IN PIECES ON PURPOSE. This module scans its own file, so a verbatim occurrence of
    /// the name it hunts for would make the gate an offender against itself, and that false RED
    /// would be indistinguishable from a real one.
    const MUTATOR_CALL: &str = concat!("set_", "current_dir");
    const LIB_SRC_REL: &str = "src/v1/stage0/src";

    #[derive(Debug, Clone)]
    struct FnDecl {
        name: String,
        /// The node this declaration is in the call graph: the bare name when the crate declares
        /// it once, `name@file` otherwise. Bare-name keying merged one file's local `run` helper
        /// with `pre_push`'s mutator-reaching `run` (native_lane_runner.rs, #10882), naming 22
        /// unrelated tests as offenders -- the same merge the unique-callee rule below refuses
        /// across files, arriving through the local arm.
        id: String,
        start: usize,
        end: usize,
        is_test: bool,
        is_ignored: bool,
    }

    /// Comments and string BODIES removed, everything else kept at its original line. Two jobs at
    /// once: brace counting must not see a `{` inside a comment or a literal, and name matching
    /// must not see a function name inside prose — this file's doc comments name most of its own
    /// symbols, so scanning raw text would fabricate call edges wholesale.
    fn code_projection(text: &str) -> Vec<String> {
        let mut out: Vec<String> = Vec::new();
        let mut in_block_comment = false;
        // Raw strings span lines and suppress every escape, so the open hash count has to
        // survive across lines exactly the way a block comment does.
        let mut in_raw: Option<usize> = None;
        // An ordinary string literal spans lines too (a wrapped `format!` template), so it
        // carries across lines exactly like a raw string. Reset per line, a `{` on a
        // continuation line counted as code: the depth never returned to zero, declaration
        // bodies ran to end of file, and the closure absorbed half the crate.
        let mut in_string = false;
        for line in text.split('\n') {
            let chars: Vec<char> = line.chars().collect();
            let mut kept = String::with_capacity(line.len());
            let mut i = 0usize;
            let mut in_char = false;
            while i < chars.len() {
                let c = chars[i];
                if let Some(hashes) = in_raw {
                    // Closing delimiter is `"` followed by EXACTLY the opening hash count, and the
                    // length check is load-bearing rather than defensive: `take(n).all(..)` over a
                    // remainder shorter than `n` iterates fewer items and an empty `all` is TRUE,
                    // so a `"` close to end-of-line would false-close the raw string and hand the
                    // rest of the fixture back to the code scanner — reintroducing the very
                    // brace-depth skew this raw-string handling exists to prevent. Found by review
                    // 58606. `hashes == 0` (a bare `r".."`) still closes on the bare quote, since
                    // the bound is trivially satisfied.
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
                // A raw-string opener: `r`, then zero or more `#`, then `"`, and not preceded by
                // an identifier character (else it is the tail of a name like `attr`).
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
                    // A lifetime (`'a`) is not a char literal; only a quote followed by an escape
                    // or by a single character then a closing quote opens one.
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

    /// Brace depth at the START of each line, over the code projection.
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

    /// Every `fn` declaration with the half-open line range its BODY occupies, plus the
    /// `#[test]`/`#[ignore]` attributes above it.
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
            // A destructor is never called by name -- Rust refuses an explicit `Drop::drop` call
            // (E0040) -- so a bare `drop(x)` is always the prelude's `mem::drop`, and admitting it
            // as an edge bridged every `drop(..)` in the file into the closure (#10544's
            // `RestoreDirectory` in v1_interpreter.rs took the closure to half the crate). The
            // destructor runs where its type's value goes out of scope, so it is declared under
            // the TYPE's name: a tuple-struct construction `T(..)` is then the call edge.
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
            // The body opener may sit on a later line for a wrapped signature.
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

    /// Innermost owning declaration per line. A line outside every function body — a `mod`-level
    /// `const`, a `use`, a type declaration — is owned by NOBODY, which is the correction that
    /// collapsed the first cut's 220 false offenders to nothing.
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

    /// Every identifier in `line` that is APPLIED — an identifier-bounded run followed by `(`.
    /// Extracted once per line instead of testing each known name against each line: the gate now
    /// scans the whole crate library source, so the per-name form is quadratic in (lines x
    /// declarations) and would cost minutes in a lane whose whole `--lib` budget is measured. The
    /// admitted predicate is identical — same identifier boundary, same `(` follow — so widening
    /// the population did not quietly widen what counts as a call.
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

    /// The transitive closure itself, shared by the single-file control and the crate-wide wall so
    /// the control cannot pass over a different reachability rule than the wall enforces.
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

    /// Seeds and call edges for ONE projected file.
    ///
    /// NAME RESOLUTION, AND WHY IT IS NOT A BARE GLOBAL MERGE. A first cut at the crate-wide
    /// population unioned every call edge by name across all files, and that is unsound in the
    /// direction that looks safe: the crate declares `main` 18 times, `new` 13, `probe`, `fail`
    /// and `foo` besides, so one production function reaching a mutator
    /// bridged through those shared spellings into hundreds of unrelated tests. A wall that names
    /// `two_identical_runs_mark_nothing_unstable` as a cwd offender is the absorbing fallback
    /// gunbc.design_argument::fail_closed refuses — it cannot be acted on, so it would be silenced rather than fixed.
    ///
    /// An edge is therefore admitted only where the callee is UNAMBIGUOUS: declared in this file,
    /// or declared exactly once in the whole crate. A name declared in several files resolves to
    /// no cross-file edge, because this scanner has no scope information and guessing one is how
    /// the merge above happened. That leaves a hole rather than a widening, so the hole is made
    /// loud instead of assumed empty: `ambiguous_reaching` collects every reaching name that is
    /// declared more than once, and the wall refuses on a non-empty set rather than reporting a
    /// clean population it could not actually decide.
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

    /// Declarations that reach the ambient write, directly or through any number of helpers,
    /// within a single projected file. The crate-wide wall uses `edges_in_file` directly so that
    /// a call edge may cross a module boundary; this single-file form is what the raw-string
    /// control asserts against.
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

    /// Every `.rs` file under the crate's library source root, sorted so the reported offender
    /// list is stable across runs and filesystems.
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

    /// THE POPULATION IS THE LANE'S, NOT THIS FILE'S. An earlier cut scanned only `cli_run.rs`
    /// while the scope declaration above claimed every test the required `--lib` lane runs, and
    /// review 58640 was right that this makes the reported rung broader than the executed
    /// evidence: a mutator introduced in any other module of the same crate would leave the wall
    /// green. gunbc.design_argument::guarantee_ladder (rung honesty) puts the rung at the MINIMUM across in-scope paths, so the honest
    /// repair is to widen the evidence to the declared boundary rather than to narrow the claim —
    /// the lane compiles one library and runs its tests in one process, so the crate's library
    /// source IS the guarded population and anything smaller is a selection view read as one.
    ///
    /// Call edges are unioned across files by NAME. Two modules declaring the same helper name
    /// therefore merge into one node, which OVER-approximates reachability — the direction that
    /// produces a false RED a reader can dismiss by inspection, never a false green. The
    /// over-approximation bound in the non-vacuity control is what keeps that from drifting into
    /// the absorbing fallback gunbc.design_argument::fail_closed refuses.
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
        // THE UNDECIDED FRONTIER, PINNED AT IDENTITY GRAIN RATHER THAN ASSUMED EMPTY. A reaching
        // name declared in several files has no resolvable definition site for a scanner with no
        // scope information, so its cross-file callers are not admitted as edges above. Two arms
        // were measured and rejected before this one. Merging every declaration of a shared
        // spelling (`main` 18 times in this crate, `run`, `new`, `probe`, `foo`) bridged one
        // production seed into hundreds of unrelated tests — the absorbing fallback gunbc.design_argument::fail_closed refuses,
        // since a wall naming `two_identical_runs_mark_nothing_unstable` as a cwd offender cannot
        // be acted on and would be silenced. Closing over those callers instead reproduced the
        // same blowup one step later. Dropping them silently is the narrowing arm.
        //
        // So the set is returned and contracted on by NAME. On this corpus it is exactly {`main`,
        // `run`}: the crate's only two mutator seeds live in `cli_run` and `pre_push`, the
        // `pre_push` one is `run_inner`, and `run` and `main` are the process entry points above
        // it — a `--lib` unit test does not call a binary entry point, and a new ambiguous name
        // entering this set is the event that would change that. The caller asserts membership,
        // not size, so the contract cannot be satisfied by a coincidence of counts.
        let undecided: BTreeSet<String> = decls
            .iter()
            .filter(|d| d.id != d.name && reaching.contains(&d.id))
            .map(|d| d.name.clone())
            .collect();
        (decls, reaching, undecided)
    }

    /// RAW STRINGS, WHICH THIS FILE ALREADY CONTAINS. `code_projection` must swallow a raw string
    /// whole, because a `.dag` or TOML fixture embedded in one carries braces and can carry the
    /// callee name. If it did not, every brace inside a fixture would shift the depth array from
    /// that line to the end of the file, and the containment those depths define would be wrong
    /// for every declaration after it — silently, and in the UNDER-approximating direction, which
    /// is the one the wall's own emptiness cannot detect and the over-approximation bound in the
    /// non-vacuity control does not cover.
    ///
    /// The two raw strings in this file today are brace-BALANCED, so the gate was correct by
    /// coincidence of their content rather than by construction. That is not a safe place to
    /// leave it: a compiler's test corpus is exactly where a deliberately unbalanced fixture
    /// appears — a parse-refusal probe for an unclosed brace is the obvious one — and the failure
    /// would arrive as a silently weakened wall, not as a red.
    ///
    /// Each case below is asserted on a projection, not on the live file, so the control keeps its
    /// discriminating power when the file's own raw strings change.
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

        // Hash-delimited forms, and the callee name INSIDE a raw string, which must seed nothing.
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

        // A QUOTE AT END-OF-LINE INSIDE A HASH-DELIMITED RAW STRING must not close it. The
        // close test takes the next `hashes` characters and requires them all to be `#`; over a
        // remainder shorter than `hashes` that iterator is empty and `all` is vacuously true, so
        // without an explicit length bound this quote ends the string and the rest of the fixture
        // is scanned as code — the same depth skew the case above exists to prevent, arriving by
        // a different door (review 58606).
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

        // A DESTRUCTOR THAT RESTORES THE CWD is reached by constructing its type, never by a bare
        // `drop(..)`: that spelling is `mem::drop`, since Rust refuses an explicit destructor call.
        // Declared as `drop`, the unrelated caller below joined the closure, and through it every
        // caller of every `drop(..)` in v1_interpreter.rs did (#10544).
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

        // And the positive control, so the case above is not passing because the seed is broken:
        // the same call OUTSIDE a raw string must still be found.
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

// SCAFFOLD (gunbc.design_argument::self_hosting HAND-RUST — `cli_run_runtime_workspace_root_plumbing`):
// ROADMAP lane `5-dissolve-patches` (gunbc.roadmap.roadmap_authority / ROADMAP.md) — `cli_run.rs`
// HAND_MAINTAINED drain (~12.1k LOC absorption point; #6046 hard-gates net-new seed logic).
// Unblock: #6106 orchestration emission → agnostic registry dispatch realizes claim-bin
// pool-root anchoring from `.dag` (the same exit the floor shell scaffolds take).
// DELETE WHEN dissolved: `process_workspace_root`, `resolve_process_workspace_root`,
// `anchor_source_root`, `repo_relative_path`, `repo_relative_path_normalized`, and call-site
// migration in `build_module_*` / `pool_roots_*` / `workspace_relative_repo_path` (~130 LOC).
// Receipt: `rg cli_run_runtime_workspace_root_plumbing src/v1/stage0/src/cli_run.rs` == 1 until
// deletion; not a compiler_frontier `.dag` row (seed-Rust, counted here not in module census).
pub(crate) const CLI_RUN_RUNTIME_WORKSPACE_ROOT_SCAFFOLD_MARKER: &str =
    "cli_run_runtime_workspace_root_plumbing";

/// Runtime workspace root for path normalization in the claim bins and module-graph pipeline.
///
/// INTERIM hand-Rust scaffold (`CLI_RUN_RUNTIME_WORKSPACE_ROOT_SCAFFOLD_MARKER` / gunbc.design_argument::self_hosting): dissolves
/// under ROADMAP `5-dissolve-patches` when #6106 realizes claim-bin path resolution from `.dag`
/// and this helper family deletes (~130 LOC). Unlike [`workspace_root`] (compile-time from
/// `CARGO_MANIFEST_DIR`), this resolves against the process environment: sccache can ship a
/// binary built on one runner checkout path to another, and anchoring reads to the compile-time
/// root desyncs module-graph facts from module-content indices (gunbc.design_argument::fail_closed — wrong answers, zero
/// diagnostic).
///
/// Resolution order: `git rev-parse --show-toplevel` when it names a Cargo.toml+dag/ tree, else
/// walk up from cwd. Fail-closed panic when neither locates the workspace — no silent fallback
/// to cwd-relative or absolute spellings as index keys.
fn process_workspace_root() -> PathBuf {
    PROCESS_WORKSPACE_ROOT
        .get_or_init(resolve_process_workspace_root)
        .0
        .clone()
}

/// THE ROOT AND THE RULE THAT NAMED IT ARE ONE CELL, so the report cannot disagree with the bind.
///
/// They were two facts in the first writing -- the root memoized here, the basis returned by
/// `bind_process_workspace_root` -- and the already-bound path then answered `Declared` for ANY
/// pre-set root, including one this `get_or_init` had just discovered on a read that happened
/// before the bind. The verb printed `[workspace-root] declared <root>` for a root the request
/// never named: a report that names the wrong rule, at the one boundary that exists to make the
/// selection observable, which is worse than printing nothing (gunbc.design_argument::fail_closed -- no fabricated
/// plausible output). Caught by review 69584 on gunbc#11960. Storing the pair makes the
/// disagreement unconstructible rather than checked.
static PROCESS_WORKSPACE_ROOT: OnceLock<(PathBuf, WorkspaceRootBasis)> = OnceLock::new();

/// Why a request may NAME its workspace root, and why discovery is asked FIRST.
///
/// `resolve_process_workspace_root` answers "which tree am I in" by asking git for a checkout
/// carrying Cargo.toml beside dag/. That is a proxy, correct inside a checkout and unable to say
/// anything at all outside one -- which is not an exotic case: it is an executor handed an
/// immutable source snapshot by content identity (`gunbc.fabric.fabric_source_snapshot`), the whole point
/// of which is that no repository travelled with the bytes. Discovery answered that invocation with
/// a PANIC before a single module was read, so "source without a repository" was unrunnable rather
/// than unsupported.
///
/// WHAT THE ROOT ESTABLISHES, which is what the rule is derived from: a base such that every source
/// root and module file has a stable repo-relative spelling, so module-graph facts and
/// module-content indices key alike across processes.
///
/// DISCOVERY IS ASKED FIRST BECAUSE IT IS THE INCUMBENT AUTHORITY, AND THE FIRST WRITING OF THIS
/// FUNCTION HAD IT THE OTHER WAY ROUND ON A FALSE PREMISE. That premise was that a relative
/// `--source-root` spelling is relative to cwd. It is not: `anchor_source_root` anchors a relative
/// root against the WORKSPACE ROOT, so `--source-root dag` names `<workspace>/dag` wherever the
/// process stands. Preferring a cwd-derived base would therefore have re-keyed invocations that
/// work today whenever cwd is a subdirectory that happens to contain a same-named root -- the same
/// run, the same answer, different index keys, with nothing to notice it. Measured while checking
/// this: from `src/` with `--source-root ../dag`, the cwd-first rule accepted `src` as the base and
/// the claims PASSED, spelling every key against `src/` where the discovered root would have
/// spelled them against the repository. Correct answer, divergent keys, no diagnostic.
///
/// SO THE TWO RULES PARTITION A POPULATION RATHER THAN RETRY ONE QUESTION. Where a checkout exists,
/// it is the base, exactly as before this change -- no invocation that succeeds today resolves any
/// differently. Where NONE exists, discovery has no answer to widen from, and the only party that
/// can name a base is the request: every declared root must then be a relative path of ordinary
/// components resolving under cwd, and a root that escapes cwd or is absolute disqualifies the rule
/// rather than being reinterpreted. When neither rule applies the bind REFUSES, so the failure arm
/// is a refusal and not a widen (gunbc.design_argument::fail_closed). Which rule answered is returned and reported by
/// the caller, because a selection nobody can observe is indistinguishable from a silent one.
/// THE TWO WAYS THE REQUEST CAN FAIL TO NAME A BASE ARE DIFFERENT FACTS AND SEND A CALLER TO
/// DIFFERENT PLACES. "You named no base" is a property of the SPELLINGS -- an absolute root, or one
/// that escapes cwd, leaves nothing for this rule to read. "A root you named is not there" is a
/// property of the TREE, and it is the state a typo produces. Answering both with one `None` made
/// the refusal say "no workspace root" to someone whose real problem was a misspelled directory,
/// and it is the conflation gunbc.design_argument::fail_closed refuses: the line must stop, and the stop must say
/// where. Named by the side-chat review of gunbc#11960.
pub(crate) enum DeclaredBase {
    Named(PathBuf),
    NotNamed,
    RootAbsent { root: String },
}

/// The rule itself, over an EXPLICIT base, which is the only form there is.
///
/// A cwd-reading wrapper stood here and was deleted: once `bind_process_workspace_root` read the
/// working directory itself -- it needs it for the refusal text either way -- the wrapper had no
/// call site, and an uncalled `pub(crate)` item is what `dead_code` fires on in a required lane.
/// It is also the shape gunbc.design_argument::consumption names: a declaration whose consumers are a doc comment.
/// Taking the base as a parameter is what lets this rule be measured at all, since the tests in
/// this lane may not chdir (the concurrent-cwd gate above), so a rule that could only be exercised
/// by moving the process could not be exercised.
pub(crate) fn declared_workspace_root_from(cwd: &Path, source_roots: &[String]) -> DeclaredBase {
    if source_roots.is_empty() {
        return DeclaredBase::NotNamed;
    }
    for root in source_roots {
        let spelled = Path::new(root);
        if spelled.is_absolute() {
            return DeclaredBase::NotNamed;
        }
        // A ROOT THAT ESCAPES cwd MEANS cwd IS NOT THE BASE, and this clause is here because the
        // rule without it was wrong in a way that still passed: run from `src/` with
        // `--source-root ../dag`, and `src/../dag` is a directory, so cwd was accepted as the base
        // and every module key was then spelled against `src/` -- `../dag/test/...` where the
        // discovered root would have said `dag/test/...`. The run answered correctly and keyed
        // differently, which is the silent divergence this whole derivation exists to prevent. A
        // relative spelling names cwd as the base only when it stays inside it.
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

/// AN ABSOLUTE PATH ARGUMENT OUTSIDE THE WORKSPACE ROOT IS REFUSED WHILE IT IS STILL AN ARGUMENT.
///
/// Every module a run reads is keyed by its path relative to the bound workspace root, and an
/// absolute spelling outside that root has none. Admitted, it travelled until module-graph keying
/// asked `repo_relative_path_normalized` for that spelling and the process died there: exit 101,
/// `panicked at`, no phase, nothing naming the argument -- for `--source-root` and `--entry`
/// alike (gunbc.recurring_failure_mode `absolute_extra_source_root_panics_instead_of_typed_refusal`).
/// The panic there is right for a CORPUS path, where an unanchorable key is a broken invariant;
/// the argument is an INPUT, and an input is refused with a typed cause naming the path and the
/// root (gunbc.design_argument::fail_closed).
///
/// THE PREDICATE IS CONTAINMENT IN THE BOUND ROOT, the same one `repo_relative_path` applies, and
/// it is asked over an explicit base so the rule is measurable without the process-global bind.
/// A RELATIVE spelling is not judged here: relative roots are keyed against the root they are
/// joined to, and their own admission is `source_roots_admitted_under`.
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

/// Every source root must lie under the base that was bound, whichever rule named it.
///
/// This is the (C) separation applied to the discovered arm as well: a misspelled root under a
/// discoverable checkout previously reached `anchor_source_root` and PANICKED at exit 101, naming
/// the right directory in a message with no exit contract. It now refuses here, typed, before any
/// module is read. An ABSOLUTE root is held to containment in the bound root
/// (`absolute_argument_outside_workspace`); it was once exempted on the ground that
/// `anchor_source_root` re-anchors absolute spellings baked by another runner's checkout, but
/// that rule strips `workspace_root()`, which is no longer baked at compile time and is derived
/// from this process's own checkout -- the tree discovery binds -- so a spelling it re-anchors
/// already lies under the bound root. What the exemption still admitted was an absolute root in
/// ANOTHER tree, and every such root reached the keying panic.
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

/// Bind the process workspace root once, from the request, before anything reads it.
///
/// Returns `Err` with a located cause when neither the request nor discovery can name a base --
/// the state `resolve_process_workspace_root` answers with a panic. A panic is not a refusal: it
/// carries no exit contract and prints no diagnostic a caller can act on, which is precisely what
/// gunbc.design_argument::fail_closed forbids at a boundary whose job is to refuse precisely.
/// Which of the two rules named the base, so the choice is reported rather than inferred.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum WorkspaceRootBasis {
    /// The request named it: every `--source-root` is relative and resolves under cwd.
    Declared,
    /// The request named no base, so the checkout walk answered.
    Discovered,
    /// The spawning unit named it through `GUNBC_WORKSPACE_ROOT`: a release locus, which is not a
    /// checkout, so neither rule above is consulted and a locus that is not one refuses.
    Spawned,
    /// The remote client resolves against the running binary's exported source slice.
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
    // THE SPAWN ROOT IS ASKED FIRST AND ANSWERS ALONE: a release locus is not a checkout, so when
    // the spawning unit names one, discovery and the declared rule are not consulted, and a named
    // path that is not a locus refuses here rather than falling through to either of them.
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
                // THE TWO REFUSALS BELOW ARE THE POINT OF THE SPLIT. A caller whose root is misspelled
                // is told which root; a caller who named no base at all is told that, and neither is
                // told the other's story.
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

/// Repo-relative path under [`process_workspace_root`]. Fail-closed: returns a typed refusal
/// when `path` is not under the runtime root — never widens to cwd-relative or absolute keys.
///
/// Authority: modeled by `gunbc.cli_run_repo_grant` (`cli_run_repo_path_admissible`);
/// witness: `dag/test/claim/cli_run_repo_grant_witness.dag`.
/// 🟡 dissolve-on: HAND-RUST gate retires when cli_run.rs Chunk F lands
/// (docs/plans/cli-run-reconcile-defork.md) — refusal becomes the located
/// `std.access.AccessDecision::Deny` from the single grant policy, not a parallel string check.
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

/// Canonical repo-relative path for module-graph keys and index storage. Tries
/// [`process_workspace_root`] first, then compile-time [`workspace_root`] when sccache embedded
/// the latter in absolute spellings from another runner checkout. A relative spelling is
/// accepted as already the key ONLY when it names a real file or directory under the process
/// root (verified, not trusted): walks over relative source roots emit
/// exactly these spellings; a relative path anchored anywhere else stays a refusal, never a
/// fabricated key.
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

/// Module-index key for a file under a caller-supplied source root. Files under an OUT-OF-TREE
/// absolute root (a temp fixture tree, another checkout handed to the parse-only audits) have
/// no workspace-relative spelling — their absolute path IS the canonical, readable key. A
/// relative spelling anchored outside the process root stays a refusal (the fabricated-key
/// hazard the panic guards).
fn module_index_path_key(path: &Path) -> String {
    match try_repo_relative_path_normalized(path) {
        Some(rel) => rel,
        None if path.is_absolute() => path.to_string_lossy().replace('\\', "/"),
        None => repo_relative_path_normalized(path),
    }
}

// SCAFFOLD (gunbc.design_argument::self_hosting seed-retained HAND-RUST — authority: gunbc.cli_run_workspace_root_scaffold
// (cli_run_source_root_anchor_scaffold row);
// receipt: docs/plans/cli-run-reconcile-defork.md#interim-workspace-root-scaffold;
// witness: dag/test/claim/cli_run_workspace_root_hand_rust_witness.dag).
// 🟡 dissolve-on: try_anchor_source_root — declared layer/pool roots come from HAND-Rust
// while `dag/compiler` is modeled-before-implemented (gunbc.design_argument::how_to_work model-first), so absence is a
// legitimate state skipped LOUDLY (counted line per root); DISSOLVES WHEN cli_run.rs Chunk F
// lands (roots walk GENERATED; absence becomes a typed, located, counted diagnostic at the
// roster layer) OR ROADMAP 5-dissolve-patches retires HAND path handling.
// Discriminating receipts: try_anchor_source_root_resolves_declared_present_root /
// try_anchor_source_root_skips_declared_absent_root.
/// Resolve a source/pool-root spelling to an absolute directory under
/// [`process_workspace_root`]; absolute paths baked from the compile-time [`workspace_root`]
/// (sccache cross-runner) are re-anchored when missing on disk. Non-panicking sibling of
/// [`anchor_source_root`] for DECLARED layer/pool roots whose absence is legitimate (a
/// modeled-before-implemented location, e.g. `dag/compiler` in the medium-structure roster):
/// `None` when the root exists under no anchoring, so the caller skips it LOUDLY (counted line)
/// instead of panicking mid-floor. CLI-provided roots keep the strict panicking contract - a
/// typo'd argument must refuse, never skip.
fn try_anchor_source_root(root: &str) -> Option<String> {
    anchor_source_root_typed(root).ok()
}

/// THE PANICKING FORM, for the callers that hold a root already admitted. A caller that must refuse
/// an ordinary user-caused root (missing, or a file) asks `admit_source_root`; a DECLARED root whose
/// absence is legitimate asks `try_anchor_source_root`. All three read `anchor_source_root_typed`.
fn anchor_source_root(root: &str) -> String {
    anchor_source_root_typed(root).unwrap_or_else(|cause| panic!("anchor_source_root: {cause}"))
}

/// ANCHORING IS FALLIBLE: a root that cannot be resolved to a directory is a typed refusal, not a
/// panic. The checks `try_build_module_index` ran AFTER anchoring were unreachable, because this
/// panicked first -- so `a_missing_source_root_refuses_at_source_discovery_instead_of_panicking`
/// and its file-root twin were red on main (the v1 unit tests do not run on the required path).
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
        // The base is PASSED, never entered: this lane's tests may not chdir. Both roots are
        // ordinary relative spellings under it -- the shape an executor's invocation has.
        let ws = super::workspace_root();
        match super::declared_workspace_root_from(&ws, &["dag".to_string(), "src/v2".to_string()]) {
            super::DeclaredBase::Named(named) => assert_eq!(named, ws),
            _ => panic!("two ordinary roots under the base must name it"),
        }
    }

    #[test]
    fn declared_workspace_root_refuses_a_root_that_escapes_cwd() {
        // `src/../dag` IS a directory, so an is_dir() guard admits it while it resolves
        // outside cwd -- the input that made the first cut of this rule accept a
        // subdirectory as the base and key every module against it. Disqualifying the
        // rule is the point: the run then takes the discovered root, unchanged.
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
        // A ROOT THAT IS SIMPLY NOT THERE IS A DIFFERENT ANSWER, and keeping the two apart is what
        // lets the refusal name the misspelled root instead of reporting a missing workspace.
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
        let s = "é".repeat(50); // 2-byte chars; byte slice at 79 would straddle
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

    /// The 2026-07-11 main-red regression (#6459 -> runs 29161502622/29161935015/29162102862):
    /// `layer_import_facts` (since deleted) walked relative source roots ("dag", "src/v2") and fed the
    /// resulting relative spellings here; they ARE the repo-relative keys and must pass
    /// through once verified against the process root, never strip-prefix-panic.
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

    /// Red control: a relative spelling that does NOT exist under the process root is
    /// unattributable input and must refuse — the relative arm verifies, it never trusts.
    #[test]
    #[should_panic(expected = "repo_relative_path_normalized")]
    fn repo_relative_path_normalized_refuses_relative_spelling_not_under_root() {
        let _ = repo_relative_path_normalized(Path::new(
            "no-such-dir/no-such-file-gunbc-red-control.dag",
        ));
    }
}

/// Pins HAND-RUST `repo_relative_path` against `gunbc.cli_run_repo_grant` on the same
/// fixture spellings. Witness: `dag/test/claim/cli_run_repo_grant_hand_rust_equivalence_witness.dag`.
#[cfg(test)]
mod cli_run_arg_channel_tests {
    use super::{
        bind_run_arg_specs_against_admissions, bind_run_args_for_entry, parse_run_arg_specs,
        CliArgAdmission,
    };
    use crate::v1_compiler_compile::{compile_to_resolved, SourceFile};
    use crate::v1_interpreter::{evaluate_entry, ExecutionMode, InterpContext, Value};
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

    // RED controls: the refusals are the point of the channel (gunbc.design_argument::fail_closed). A bare
    // token has no defensible position to occupy, so it must not be guessed
    // into one.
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
    fn int_parameter_requires_signed_decimal_in_range() {
        let params = declared(&[("n", "Int")]);
        let parse = |text: &str| bind("entry", &params, &[("n".into(), text.into())]);
        for text in [
            "",
            "+",
            "-",
            " 1",
            "1 ",
            "0x10",
            "1_0",
            "１",
            "9223372036854775808",
            "-9223372036854775809",
        ] {
            assert!(parse(text).is_err(), "{text:?}");
        }
        for (text, expected) in [
            ("+01", 1),
            ("-0", 0),
            ("-9223372036854775808", i64::MIN),
            ("9223372036854775807", i64::MAX),
        ] {
            assert!(matches!(parse(text).unwrap()[0].1, Value::Int(n) if n == expected));
        }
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
        let got = evaluate_entry(&ctx, "bind_probe", &bound).expect("bound Int 2 must execute");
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

    /// Cross-job / worktree: claim bins run from a checkout subdirectory must resolve
    /// the same root as `git rev-parse --show-toplevel`, not the compile-time baked path.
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

    /// THE ROOT RECEIVED AT SPAWN IS THE AUTHORITY AND THE WALK IS NOT REACHED: the start path
    /// is a real checkout subdirectory the walk would resolve, and the answer is the locus anyway.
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

    /// A SPAWN ROOT THAT IS NOT A LOCUS REFUSES NAMING THE MISSING MEMBER, and does not fall back
    /// to the walk even though the start path is inside a checkout.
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

    /// Fail-closed: Cargo.toml+dag/ without a `.git` ancestor is not a checkout root.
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

/// Walks every `.dag` under `source_roots`, visiting each module-bound file.
///
/// Collect every located refusal so tree-wide consumers can report all unbound files together.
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
                // A fragment elsewhere stays unclassified. Under the claim root a file that
                // declares no module can never be named by a claim label (paths follow names),
                // so it refuses instead of being dropped.
                Ok(ModuleBindingOutcome::ModuleBindingUnclassified) => {
                    if path.starts_with(claim_root_of(&anchored_root)) {
                        refusals.push(ModuleIndexRefusal::HeaderAbsent {
                            path: claim_source_location(path),
                        });
                    }
                    continue;
                }
                // Typed and located, with the parser's own span; siblings continue so the report
                // is COUNTED and complete (gunbc.design_argument::fail_closed factory model).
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

/// One file the module-index walk cannot bind. `rendered` is the single wording of each cause:
/// the three non-parse causes render through `claim_source_refusal_rendered`, the Rust mirror of
/// `gunbc.target_invocation` `ClaimSourceRefusalCause`; a parse failure keeps its own located
/// rendering as the `Unparseable` payload.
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

/// Report the counted and located failures of a tree-wide index and exit with status 1.
fn refuse_module_index(refusals: &[ModuleIndexRefusal]) {
    if refusals.is_empty() {
        return;
    }
    // The unparseable header and line keep the exact wording this exit has always printed
    // (the failure-mode ledger and the replacement-migration plan cite it); the other causes
    // follow under their own counted header.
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
            let sources = resolve_virtual_source_with_imports("fixture.dag", &entry, &module_index)
                .unwrap_or_else(|e| panic!("the {spelling} closure reads: {e}"));
            let providers: Vec<_> = sources
                .iter()
                .filter(|source| source.path == provider_path)
                .map(|source| source.content.as_str())
                .collect();
            assert_eq!(
                providers,
                vec![on_disk.as_str()],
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

/// The rendered `(expected, got)` pair of a census group, projected from the host fold.
/// The same exhaustive match supplies the class, subject and optional type pair.
/// Equal rendered types still yield a pair. A class with no type pair yields None.
/// `Uniform` is the group's single rendered pair; `Varied` counts the
/// distinct pairs the group folded (`distinct_pair_count > 1`; a count below two never reaches
/// this arm — the fold only opens `Varied` once a second distinct pair exists, so it is
/// unreachable by construction rather than refused). The pair TEXT is the producer
/// node_type_shape's output (authority src/v1/04_types.dag) as already carried by the diagnostic
/// — a witness names the producer, it never transcribes its output (gunbc.design_argument::how_to_work).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum RenderedPair {
    Uniform { expected: String, got: String },
    Varied { distinct_pair_count: i64 },
}

/// One aggregated row of the synthetic-source diagnostic census: a `(class, name, severity)`
/// key and how many times the compile produced it. `diagnostic_class` and `subject_name` are
/// exactly the first two outputs of [`compile_clean_diagnostic_histogram_key`], whose total match over
/// `CompilerDiagnostic` is the single authority for naming a variant (gunbc.design_argument::single_authority — this is a projection,
/// never a second diagnostic vocabulary).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CompileDiagnosticCensusRow {
    pub diagnostic_class: String,
    pub subject_name: String,
    pub blocking: bool,
    pub count: i64,
    /// The rendered pair the group folded to; `None` (model `Absent`) exactly when the
    /// diagnostic class carries none (the extractor's total match decides).
    pub rendered_pair: Option<RenderedPair>,
}

/// Result of [`compile_dag_diagnostic_census`]. `NotRunnable` is a distinct arm rather than an
/// empty row list because an empty census is byte-identical to a clean compile: could-not-measure
/// must never be readable as the subject passing (gunbc.design_argument::fail_closed — ⊤-as-answer conflated with
/// ⊤-as-ignorance). Preserving the split *here*, at the host seam, is what lets the probe layer
/// map it to `ProbeObservation::ProbeNotRunnable` without guessing.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileDiagnosticCensus {
    Observed(Vec<CompileDiagnosticCensusRow>),
    NotRunnable(String),
}

pub static CENSUS_COST_INDEX_CLONES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_INDEX_CLONED_ENTRIES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_DISK_READS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub static CENSUS_COST_DISK_READ_BYTES: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
/// One supplied module of a [`compile_dag_multi_module_fixture`] manifest: the path the compile
/// sees and the exact bytes at it. Both are AUTHORED BY THE FIXTURE — nothing here is read from
/// the checkout, which is the whole reason this instrument can answer a question about name
/// resolution that a corpus-resolved compile cannot.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MultiModuleFixtureSource {
    pub path: String,
    pub content: String,
}

/// Per-function **resolved-registry** projection for the Rust emit target: source identity plus
/// the ordered parameter name list taken from `ItemInfo` with `emit_ident` /
/// `service_var_name` transforms. See `gunbc.instruments.multi_module_compile_fixture`
/// `ResolvedRustFnSignature`. Not a read of emitted file bytes — the type name admits the Rust
/// target, not emit-path observation.
///
/// **Names only (permanent ceiling, no next-rung trigger):** no parameter or return types.
///
/// **Registry mirror, not emit join (below ceiling — order and membership):** gunbc.design_argument::conformance middle
/// value — deliberate divergence with stated reason (see `gunbc.instruments.multi_module_compile_fixture`
/// `ResolvedRustFnSignature`). Nothing refuses if `emit_func_params` / `emit_func_def` and this
/// projection disagree (resource arm already reads `ItemInfo.resource_names` while emit folds
/// `uses` via `resource_use_name_at`). **Next-rung trigger:** derive from the same source
/// `emit_func_params` reads (or from its emit result). **Why unbuilt:** emit_rust seed
/// regeneration would couple this instrument PR to #10688's live surface. gunbc.design_argument::fail_closed: an in-diff
/// approval claim does not authorize the debt; the technical reason does.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ResolvedRustFnSignature {
    pub owner_module: String,
    pub declaration_name: String,
    pub ordered_parameter_names: Vec<String>,
}

/// Outcome of [`compile_dag_multi_module_fixture`]. THE THREE ARMS HAVE THREE DIFFERENT OWNERS:
/// `InstrumentRefused` is the harness's own fault (malformed manifest, entry naming no supplied
/// module, panic), `CompileRefused` is the SUBJECT's fault and carries the compiler's judgment,
/// `CompileCompleted` is the subject passing. Collapsing the first two hands a broken harness the
/// compiler's message — DESIGN's not-applicable-versus-malformed conflation, applied to the
/// instrument itself.
///
/// EXECUTION PROVENANCE IS STRUCTURAL: `Completed` is constructed at exactly one place — after
/// `emit_resolved_for_target` returned and the blocking population was counted — so an unreached
/// or killed compile has no spelling that renders as zero diagnostics. The positive-artifact
/// rule moved into the type.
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
        /// The SAME emitted files as `emitted_files`, but paired with their rendered bytes
        /// `(path, content)`, in emit order. The fold already holds these (`result.files`), so a
        /// hermetic text/projection check reads them from THIS outcome with no second compile. Only
        /// the route (`fixture_row_route`) consumes the contents; the `.dag` outcome type is unchanged
        /// (its `.dag`-side consumers are the seed witnesses being deleted), so the interpreter
        /// projection ignores this field.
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

/// Aggregate a compile's diagnostics on the full `(class, name, severity)` key. Severity stays in
/// the key because one class can occur at both severities, and folding them would hide exactly
/// the blocking→advisory demotion these surfaces exist to keep visible. ONE fold serves both the
/// census and the multi-module fixture, so they cannot drift into two vocabularies (gunbc.design_argument::single_authority).
fn compile_diagnostic_census_rows(
    diagnostics: &im::Vector<Rc<ErrorNode>>,
) -> Vec<CompileDiagnosticCensusRow> {
    // Per-group distinct rendered pairs, first-seen order preserved. Whether a group carries a
    // pair at all is a property of the diagnostic CLASS (the extractor's total match), so one
    // group is never mixed: pairless and pair-carrying observations cannot share a key.
    let mut order: Vec<(String, String, bool)> = Vec::new();
    let mut counts: HashMap<(String, String, bool), i64> = HashMap::new();
    let mut pairs: HashMap<(String, String, bool), Vec<(&str, &str)>> = HashMap::new();
    for d in diagnostics.iter() {
        let (class, name, pair) = compile_clean_diagnostic_histogram_key(d);
        let blocking = compile_clean_diagnostic_is_hard(d);
        let key = (class, name, blocking);
        let entry = counts.entry(key.clone()).or_insert(0);
        if *entry == 0 {
            order.push(key.clone());
        }
        *entry += 1;
        if let Some(pair) = pair {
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
                        expected: only.0.to_owned(),
                        got: only.1.to_owned(),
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

#[cfg(any(test, feature = "test_hooks"))]
/// One symbol's binding observation on a declared-import-closure-only compile.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeclaredImportClosureBindingObserved {
    pub binding_source: Option<UnlistedImportBindingSource>,
    pub definer_module: Option<String>,
    pub symbol_resolves: bool,
    pub blocking_hard_diagnostic_count: i64,
}

#[cfg(any(test, feature = "test_hooks"))]
/// Result of [`declared_import_closure_binding_observation_from_resolved`]. `NotRunnable` is distinct from
/// an observed refusal so could-not-measure never reads as the subject passing (gunbc.design_argument::fail_closed).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum DeclaredImportClosureBindingObservation {
    Observed(DeclaredImportClosureBindingObserved),
    NotRunnable(String),
}

#[cfg(any(test, feature = "test_hooks"))]
/// The ONE named accidental-coverage exception for the Class B declared-import-closure
/// observation (operator ruling 2026-08-09, via the parent lane).
///
/// `src/v2/std/grounding.dag` carries ZERO imports and reaches these types by dotted path, so
/// they bind only when an unrelated importer has already pulled `v2.std.host_run` /
/// `v2.std.verdict` into the assembled closure — a live Class B pool-membership-coincidence
/// specimen, the class the import-strip cascade diagnosis says blocks further `dag/**`
/// stripping. REJECTED alternatives: widening `class_b_declared_import_pool_roots` promotes
/// pool-coincidence to gate policy and blinds the gate to the class it observes; restoring the
/// module's import closure UN-STRIPS an already-stripped module, motion against the namespace
/// lane whose terminal state deletes the import grammar — paid now and unwound later.
///
/// So this file is a COUNTED member of the accidental-coverage population instead of an
/// invisible one in the same condition.
///
/// A roster of EXACT (file, type name) pairs, never a pattern: it must not weaken the
/// observation for any other file, and a new unresolved type in this same file still refuses.
/// Adding a row is a visible edit, not a policy that silently absorbs future breakage.
///
/// 🟡 dissolve-on: the closure-independent binding fix, or the provable-coverage construction
/// check, that the import-strip witness-discovery cascade diagnosis names as the condition for
/// unblocking `dag/**` stripping. When either lands, `grounding.dag` binds from its own declared
/// closure and this roster goes to zero rows.
const CLASS_B_ACCIDENTAL_COVERAGE_EXCEPTIONS: &[(&str, &str)] = &[
    (
        "src/v2/std/grounding.dag",
        "v2.std.host_run.EmitHostRunReceipt",
    ),
    ("src/v2/std/grounding.dag", "v2.std.verdict.VerdictTally"),
];

// The memo's hit and miss counts. PROCESS-global, not thread-local: the memo is per-thread, so a
// per-thread counter read from the ledger thread would report that thread's near-zero traffic
// as the whole run's — a denominator depending on where it was read.
//
// Counters replaced a per-miss `eprintln!` that printed on every MISS and never on a HIT:
// hundreds of "memo miss" lines and no denominator, where absent hit lines read as "never
// hits" instead of "hits not reported" — DESIGN's empty-observation narrow, ⊥-as-answer
// conflated with ⊥-as-ignorance. One end-of-run receipt with BOTH numbers is the same
// information at 1/N the volume and the first form in which the ratio is readable.
thread_local! {
    /// CPU spent, on this thread, FILLING shared memoized artifacts during the current claim.
    ///
    /// WHY THIS QUANTITY EXISTS — an attribution fact, not a performance one: a memoized compile
    /// is consumed by every claim naming the same source, but its cost lands on whichever claim
    /// reached it FIRST, making a merge-blocking per-claim ceiling a function of EXECUTION ORDER
    /// rather than of the tree. The floor already refuses that accounting for its larger shared
    /// artifacts: the `[floor-phase]` warm builds report `provenance=built-by-preparation`
    /// and are billed to preparation, never to a claim. This is the same rule at a smaller grain
    /// (gunbc.design_argument::minimize_redundancy — one concept, every scale), so it follows the
    /// provenance rule `v2.workflow.required_floor` `SharedBuildProvenance` states rather than
    /// minting an exemption beside it.
    ///
    /// IT EXEMPTS NOTHING. The cost is measured, accumulated, reported per claim and attributed
    /// to the shared artifact; it stops being CHARGED to the first payer, not COUNTED. A cost
    /// that vanished here would be the absorbing fallback (gunbc.design_argument::fail_closed) wearing an accounting label, so
    /// the receipt carries marginal and fill as two columns whose sum is the claim's whole
    /// measured cost.
    // (the CPU fill cell now lives in `v1_interpreter`; see the delegating fns below)

    /// THE SAME FILL, ON THE OTHER CLOCK. The ruling above is about WHOSE COST A FILL IS — an
    /// attribution fact independent of clock — so it applies to every ceiling derived from a
    /// claim's elapsed time. It landed on the CPU ceiling alone while the wall ceiling kept
    /// charging the whole fill to the first payer: two rows whose own cost is 0ms and 1ms refused
    /// a required floor at ~18000ms against a 10000ms wall requirement (main run 33145062452,
    /// `test.claim.transport_script_wall_compile_red`: `[floor-shared-fill]` reported
    /// `marginal_cpu_ms=0 fill_cpu_ms=18966` for one). A one-clock rule is the gunbc.design_argument::single_authority failure the CPU
    /// comment names — one concept, two homes — so this cell closes the second home rather than
    /// adding a policy beside it.
    static SHARED_ARTIFACT_FILL_WALL_NANOS: std::cell::Cell<u128> =
        const { std::cell::Cell::new(0) };
}

#[cfg(test)]
/// Inject a measured wall interval for the shared artifact accounting controls.
pub(crate) fn record_shared_artifact_fill_wall(nanos: u128) {
    SHARED_ARTIFACT_FILL_WALL_NANOS.with(|c| c.set(c.get().saturating_add(nanos)));
}

/// Read the running total for this thread. The claim loop samples it either side of one claim;
/// the difference is that claim's fill.
pub fn shared_artifact_fill_cpu_nanos() -> u128 {
    v1_interpreter::shared_artifact_fill_cpu_nanos()
}

/// Read the running wall-clock total for this thread, sampled either side of one claim exactly
/// as the CPU total is.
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
#[cfg(test)]
const WITNESS_EXCLUSION_FRONTIER_DATA_NAME: &str = "witness_exclusion_frontier";
/// The `WitnessConsumerCadence` variant names a `witness_exclusion_frontier` row may carry
/// (`std.witness_admission` authority). `DiscoverySelection` is deliberately absent — an
/// exclusion row claiming discovery is a contradiction and the reader refuses it.
// 🟡 dissolve-on: this array is a hand-copied projection of the closed `.dag` coproduct
// `std.witness_admission.WitnessConsumerCadence` (drift is loud — an unknown name panics
// the reader — but the representation is still dual). Dissolves with
// `witness_exclusion_rows_from_module_source` below when the host consumes an emitted
// manifest of the frontier rows instead of parsing the authority source (the same
// module-binding supply-carrier pattern as `witness_admission_explicit_consumer_manifest`;
// same marker family as `non_fold_residue_units_from_module_source`).
#[cfg(test)]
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

/// The data readers share a parse and diagnostic format. Each reader decides
/// how to handle a refusal and which declarations count as its rows.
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

/// Read the literal from the candidate checkout. A compiled copy could still
/// describe the previous generation of the seed.
pub(crate) fn string_list_data_from_module_source(
    module_rel_path: &str,
    content: &str,
    data_name: &str,
    allow_empty: bool,
) -> Result<Vec<String>, String> {
    use crate::v1_std_core::{ExprData, LiteralValue, ParsedModuleItemKind};

    let parsed = parse_data_module(data_name, module_rel_path, content)?;
    let mut declarations = parsed.items.iter().filter(|item| {
        item.name == data_name && item.module_item_kind == ParsedModuleItemKind::ModuleItemDataValue
    });
    let error = |cause: &str| format!("data {data_name} in {module_rel_path}: {cause}");
    let item = declarations
        .next()
        .ok_or_else(|| error("missing declaration"))?;
    if declarations.next().is_some() {
        return Err(error("duplicate declaration"));
    }
    let body = item.body.as_ref().ok_or_else(|| error("missing value"))?;
    if !matches!(body.expr_data.as_ref(), ExprData::ExprListLit) {
        return Err(error("expected a List<String> literal"));
    }
    let mut values = Vec::new();
    for el in body.children.iter() {
        let ExprData::ExprLiteral { value } = el.expr_data.as_ref() else {
            return Err(error("expected a literal element"));
        };
        let LiteralValue::LitStr { value } = value.as_ref() else {
            return Err(error("expected a string literal"));
        };
        values.push(value.clone());
    }
    if values.is_empty() && !allow_empty {
        return Err(error("empty list"));
    }
    Ok(values)
}

/// Project a `List<String>` data literal out of the ci_layer_roots authority's SOURCE TEXT via the
/// real front-end (`tokenize` + `parse`) — no second hand-rolled scanner.
pub(crate) fn string_list_data_from_ci_layer_roots_source(
    content: &str,
    data_name: &str,
) -> Vec<String> {
    string_list_data_from_module_source(CI_LAYER_ROOTS_AUTHORITY_REL, content, data_name, false)
        .unwrap_or_else(|message| panic!("{message}"))
}

/// One `witness_exclusion_frontier` row as the host reads it: the discovery-exclusion
/// pattern plus its consumer classification (a `WitnessConsumerCadence` variant name).
/// `reason` / `dissolve_on` are `.dag`-side facts the host does not consume.
#[cfg(test)]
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

/// A source root the stage0 self-compile closure may be built from.
///
/// The seed boundary is the reason this is a closed two-member vocabulary rather than a string:
/// stage0 IS the v1 seed, so a root reaching into `src/v2` would make the seed depend on the
/// successor it bootstraps toward. There is no `src/v2` variant to write, so that root set has no
/// spelling — gunbc.design_argument::guarantee_ladder *structurally impossible*, replacing a validation that never existed.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum RegenSourceRoot {
    /// The v1 seed tree — every `.dag` under it seeds the closure.
    SeedV1,
    /// The shared `.dag` corpus — reached only through imports from the seed.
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

/// The stage0 self-compile root set: exactly two roots, in named roles.
///
/// Both invalid states the previous `Vec<String>` admitted are unwritable: the empty set has no
/// constructor, so `regen_input_sources`' "root list must not be empty" refusal is deleted rather
/// than kept beside the proof (gunbc.design_argument::guarantee_ladder dissolution-on-climb); the entry role is a field, not
/// `.first()`, so list order cannot decide it. Fields are private and `regen_source_roots` is
/// the sole constructor, so a same-root or role-swapped pair is unconstructable outside this
/// module.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct RegenSourceRoots {
    entry: RegenSourceRoot,
    imported: RegenSourceRoot,
}

impl RegenSourceRoots {
    /// The root whose `.dag` files seed the closure whole.
    pub fn entry(self) -> RegenSourceRoot {
        self.entry
    }

    /// Both roots, in the order the module-path index is built over them.
    pub fn all(self) -> [RegenSourceRoot; 2] {
        [self.entry, self.imported]
    }

    #[cfg(test)]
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

    /// Positive control for the construction above. The discriminating RED is a compile error and
    /// so cannot be enrolled as a running test: adding a third root, emptying the set, or naming
    /// `src/v2` are all unwritable, which is the point. This asserts the surviving population and
    /// the entry role so a silent widening of either would fail here.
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

/// Source roots used by stage0 self-compile (`required_regen`).
pub fn regen_source_roots() -> RegenSourceRoots {
    RegenSourceRoots {
        entry: RegenSourceRoot::SeedV1,
        imported: RegenSourceRoot::DagCorpus,
    }
}

/// Every `(repo-relative path, source text)` in the stage0 compile closure.
///
/// Start with the modules under `src/v1` and the providers required by Rust.
/// Acquire their dependencies from the same regeneration roots.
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
    // Same out-of-tree fallback as the module index: corpus walks accept
    // caller-supplied roots (temp fixture trees, other checkouts), whose files key
    // by their absolute spelling; relative-not-under-root stays a refusal.
    module_index_path_key(path)
}

#[cfg(test)]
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

#[cfg(test)]
pub(crate) fn brace_delta(line: &str) -> i32 {
    let c = strip_line_comment(line);
    c.matches('{').count() as i32 - c.matches('}').count() as i32
}

pub(crate) type ModuleSourceIndex = HashMap<String, Rc<v1_compiler_compile::SourceFile>>;

/// WHETHER ONE `--source-root` IS A DIRECTORY TO WALK, as a typed refusal. The one admission every
/// index builder asks -- the whole-tree builder below and the demand-acquired route
/// (`demand_acquire`) -- so a missing root, or a file where a directory belongs, refuses on both
/// rather than being skipped on one (review 90892 on the demand-acquired entry compile).
pub(crate) fn admit_source_root(root: &str) -> Result<String, String> {
    anchor_source_root_typed(root)
}

/// The fallible core. Every filesystem condition and every corpus-authority violation
/// returns a located `Err` instead of unwinding. A missing root, an unreadable directory, a
/// non-UTF-8 source or a directory named like a `.dag` is an ordinary, user-caused condition
/// that owes a typed, located refusal (gunbc.design_argument::fail_closed). This is LIBRARY
/// code, so it RETURNS the refusal rather than terminating the process; only the CLI boundary
/// (`refuse_module_index_build`) turns a refusal into the located exit-1 diagnostic.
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

/// `primary-precedence` pool indexing: the first root is authoritative; later roots fill only
/// modules not already present (matches `gunbc compile --dependency-pool-index
/// primary-precedence` in `dag_compile_clean_transport`). Returns the typed refusal like
/// `try_build_module_index`.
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

/// THE ROOT IS ANCHORED HERE, as `try_build_module_index` already anchors its own.
///
/// The two module-index builders forked: the strict one resolved each root through
/// `anchor_source_root` (relative spelling anchors to the PROCESS WORKSPACE), the
/// primary-precedence one read the string off the filesystem (PROCESS CWD) — a gunbc.design_argument::single_authority fork visible
/// only when the two paths meet. Routing the compile transaction's primary arm through the
/// shared index made them meet: `canonical_shared_index_roots` rewrites an absolute root to its
/// repo-relative spelling for the memo key AND hands that spelling to the builder, correct under
/// the anchoring builder and CWD-dependent under this one. Anchoring here makes them agree by
/// construction rather than by every caller running from the right directory.
///
/// A root that cannot be anchored falls through to the existence refusal below with its ORIGINAL
/// spelling, so the diagnostic names what the caller asked for, not a rewritten form.
fn try_index_source_root_into_module_index(
    root: &str,
    index: &mut ModuleSourceIndex,
    pool_fill_only: bool,
) -> Result<(), String> {
    let anchored = try_anchor_source_root(root);
    let root = anchored.as_deref().unwrap_or(root);
    // STAT AGAINST THE WORKSPACE ROOT, NEVER THE PROCESS CWD, and this is a correctness fix
    // rather than a convenience. `canonical_shared_index_roots` is the KEY and the BUILD input
    // both: it normalizes an absolute root under the workspace to its repo-relative form so that
    // the executor's `$ROOT/dag` and the plan's declared `dag` address ONE index. That key is
    // right. But the same relative spelling arrived here and was stat'd against the process cwd,
    // so discovery answered a different question depending on where the process happened to
    // stand. `try_anchor_source_root` re-anchors above -- except that every one of its arms
    // requires `is_dir`, so a root that EXISTS BUT IS A FILE falls through unanchored, and the
    // two refusals below then swap: a file that exists is reported as `does not exist`. That is a
    // located lie about the filesystem, and it collapses precisely the distinction the caller
    // built these two arms to hold apart -- create the file versus move it -- which is the
    // state-space conflation gunbc.design_argument::fail_closed names.
    //
    // MEASURED, by isolating the one test that asks for this distinction
    // (`entry_admission_tests::a_file_named_as_a_source_root_refuses_and_says_it_is_not_a_directory`):
    // it fails IDENTICALLY on main and on this branch when run alone, and passes on main only
    // inside the full suite -- where a concurrent test's `set_current_dir(workspace_root())` moved
    // the cwd under it. Its green was another test's side effect, not this code working.
    //
    // The resolution is added, the JUDGMENT is untouched: still two arms, still fail-closed,
    // still refusing. The diagnostics keep the caller's own spelling of the root, because that is
    // what the caller passed and what it can act on.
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

/// The module paths one source references, read from its full parse
/// (`entry_resolve::parsed_file_references`): the paths its `import` lines name, and the modules
/// its qualified references demand (`qualified_reference_module_paths`; a bare single identifier
/// is a global-bare census reference, never a module projection).
///
/// The parse is the authority for what is a reference: a string literal is data and an
/// annotation is not program text (gunbc.design_argument::source_annotations), and neither produces a chain, so no erasure pass
/// stands in front of this reader. A file the parser refuses has no readable reference set, and
/// the closure REFUSES for it rather than following a guessed one; the required parse sweep
/// (`run_dag_parse_sweep`) holds every pool file to parse.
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
    let mut modules = BTreeSet::new();
    for_each_reference_target(refs, &refs.module_declared, holds, |owner, _| {
        modules.extend(owner);
    });
    modules
}

/// Keep the suffix until the consumer decides whether it needs the module or
/// its members. Both widths probe exactly the same candidates for a reference.
fn for_each_reference_target(
    refs: &entry_resolve::ParsedFileReferences,
    declared: &BTreeSet<String>,
    holds: impl Fn(&str) -> bool,
    mut visit: impl FnMut(Option<String>, &[String]),
) {
    let dotted_local = declared.iter().any(|name| name.contains('.'));
    // `holds` may read the source layout. Order the set-derived names before
    // the first probe, since collecting the answers in order is too late.
    let mut dotted_names: Vec<_> = refs
        .bare
        .iter()
        .chain(refs.authored_types.iter())
        .chain(refs.positions.undotted.iter())
        .filter(|name| name.contains('.'))
        .collect();
    dotted_names.sort_unstable();
    dotted_names.dedup();
    let dotted_names = dotted_names
        .into_iter()
        .map(|name| name.split('.').map(str::to_string).collect::<Vec<_>>());
    // The walk records only maximal field chains (`collect_node_refs_inner`), so no recorded
    // chain is a receiver prefix naming a parent module the file never referenced.
    refs.positions
        .free_chains
        .iter()
        .filter(|chain| !declared.contains(&chain[0]))
        .cloned()
        .chain(dotted_names)
        .chain(refs.declared_key_chains.iter().cloned())
        .for_each(|chain| {
            // A service name can itself have several segments. Keep the
            // longest declared prefix together before considering files.
            if dotted_local {
                if let Some(name) = longest_module_prefix(&chain, &|s| declared.contains(s)) {
                    visit(None, &chain[..name.split('.').count()]);
                    return;
                }
            }
            if let Some(owner) = longest_module_prefix(&chain, &holds) {
                let prefix = owner.split('.').count();
                visit(Some(owner), &chain[prefix..]);
            }
        });
}

fn longest_module_prefix(chain: &[String], holds: &impl Fn(&str) -> bool) -> Option<String> {
    (2..=chain.len())
        .rev()
        .map(|len| chain[..len].join("."))
        .find(|name| holds(name))
}

#[cfg(test)]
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

// DELETE WHEN dissolved: `compile_clean_diagnostic_histogram_key`, `truncate_histogram_label`,
// `compile_clean_internal_error_histogram_name`, and the `compile_clean_diagnostic_histogram` bin
// (~200 LOC).
// Receipt: `rg cli_run_compile_clean_diagnostic_histogram src/v1/stage0` == 1 until deletion;
// ROADMAP §1 namespace-only lane (docs/plans/namespace-resolution-design.md).
pub(crate) const CLI_RUN_COMPILE_CLEAN_DIAGNOSTIC_HISTOGRAM_SCAFFOLD_MARKER: &str =
    "cli_run_compile_clean_diagnostic_histogram";

// DELETE WHEN dissolved: UnlistedImportBindingSource and its classifier support binding observations.
// Receipt: the marker const below is itself the receipt -- present until deletion, gone with the
// scaffold (a count receipt over the marker STRING counts this comment and the marker test too,
// so the count form can never read what it claims).
// namespace-only lane (docs/plans/namespace-resolution-design.md).
pub(crate) const CLI_RUN_COMPILE_CLEAN_UNLISTED_IMPORT_CENSUS_SCAFFOLD_MARKER: &str =
    "cli_run_compile_clean_unlisted_import_census";

// INTERIM hand-Rust scaffold (issue 11 / gunbc.design_argument::self_hosting): dispatch input for the namespace flip.
// DISSOLVES WHEN import grammar deleted and binding-source modeled in substrate.

#[cfg(any(test, feature = "test_hooks"))]
/// Binding-source attribution for the UnlistedImportUse census (issue 11).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum UnlistedImportBindingSource {
    ListedImport,
    PoolCoincidence,
    DefinerResolvable,
    /// Two or more modules declare this bare leaf, so no single definer can be named.
    /// It is NOT a binding source that was determined; it is the state of not being determinable,
    /// and it is a variant rather than a `None` definer so a consumer cannot read it as "unresolved".
    AmbiguousLeaf,
}

/// Prefer an exact registry hit. A noncanonical qualifier can still resolve by
/// its final component, where the compiler records ambiguity explicitly.
#[cfg(any(test, feature = "test_hooks"))]
fn definer_module_for_name(
    graph: &ResolvedGraph,
    name: &str,
) -> Option<crate::v1_std_core::LeafOwner> {
    if let Some(info) = graph.item_registry.get(name) {
        return Some(crate::v1_std_core::LeafOwner::SingleOwner {
            module: info.module_name.clone(),
        });
    }
    let leaf = name.rsplit('.').next().unwrap_or(name);
    graph
        .item_leaf_owner_modules
        .get(leaf)
        .map(|owner| (**owner).clone())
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

/// Workspace-relative path for module-graph closure queries (`v2.lens.module_graph`).
fn workspace_relative_repo_path(path: &str) -> String {
    let norm = path.strip_prefix("./").unwrap_or(path).replace('\\', "/");
    let p = Path::new(&norm);
    if p.is_absolute() {
        repo_relative_path_normalized(p)
    } else {
        norm
    }
}

/// Entry-path variant of `workspace_relative_repo_path` that NEVER panics.
///
/// A user-supplied entry can legitimately sit outside every source root (an absolute path under
/// `/tmp`, a stray file). That is out-of-pool and must reach the typed, located refusal in
/// `resolve_transitively`, not abort via `repo_relative_path_normalized`'s panic arm — correct
/// fail-closed for a CORPUS path, the wrong failure MODE for an entry the caller is about to
/// reject. When the path cannot be made repo-relative, return it unchanged: `declares_repo_path`
/// rejects it and the refusal fires (gunbc.design_argument::fail_closed: refuse, never abort-in-lieu).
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

/// Pre-built `import_resolution_facts` / `module_declaration_facts` rows for one pool-root
/// set. Built once per `MultiEntryIndex` / resolve pass so closure queries do not re-scan the
/// corpus on every `resolve_transitively` call (Phase 1 perf receipt, gunbc.design_argument::minimize_redundancy).
#[derive(Clone)]
pub struct ModuleGraphFactsLive {
    pub(crate) adjacency: HashMap<String, Vec<String>>,
    // Workspace-relative paths of `nodes`, precomputed once per facts build: the
    // membership question is asked per ENTRY on the resolve path (see
    // `resolve_transitively`), so deriving it per call would rebuild an O(corpus)
    // set per entry (bare-minimum-cost, gunbc.design_argument::how_to_work).
    pub(crate) declared_paths: HashSet<String>,
    // The producers skip an unreadable file at scan time, so a vanished module would be
    // indistinguishable from an absent one; every recorded refusal stops the build
    // (`refuse_on_module_graph_read_refusals`) rather than being absorbed (operator review
    // 2026-07-28, PR #7384). The companion `observed_paths` INVENTORY is not retained here: it is
    // produced and asserted on at the observation (`ImportResolutionObservation`), no consumer of
    // the facts read it, and keeping it only widened the cross-worker snapshot payload (gunbc
    // Cut 4).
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

thread_local! {
    static MODULE_PATH_INDEX_CACHE: RefCell<HashMap<String, HashMap<String, String>>> =
        RefCell::new(HashMap::new());
}

thread_local! {
    static MODULE_GRAPH_FACTS_CACHE: RefCell<HashMap<String, ModuleGraphFactsLive>> =
        RefCell::new(HashMap::new());
}

impl ModuleGraphFactsLive {
    /// Does the facts pool declare this workspace-relative path as a module? The
    /// refuse-vs-answer membership test at entry grain — one hash lookup against
    /// the set precomputed at facts build.
    pub(crate) fn declares_repo_path(&self, rel: &str) -> bool {
        self.declared_paths.contains(rel)
    }
}

// NO LONGER TEST-ONLY. The whole-root import walk was open-coded in `main.rs` and this was its
// test-scoped twin; the transaction absorbed the former, so the production walk is now this one
// and there is a single implementation rather than two that had to agree by inspection.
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
    entry: Rc<v1_compiler_compile::SourceFile>,
    index: &MultiEntryIndex,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let facts = &index.module_graph_facts;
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

    let paths = import_closure_live_paths_with_facts(&entry_rel, facts);
    let lookup = pool_path_lookup(index);
    let mut result = Vec::with_capacity(paths.len());
    for path in paths {
        match lookup.get(&path) {
            Some(source) => result.push(source.clone()),
            None if path == entry_rel => result.push(entry.clone()),
            None => return Err(format!(
                "import_closure_live: closure path '{path}' has no provenance in module index (fail-closed)"
            )),
        }
    }
    if !result
        .iter()
        .any(|source| source.path == entry.path || same_canonical_file(&source.path, &entry.path))
    {
        result.push(entry);
    }
    result.sort_by(|a, b| a.path.cmp(&b.path));
    Ok(result)
}

/// WHAT HAPPENED TO THE EMISSION, AS THREE STATES RATHER THAN TWO.
///
/// An `Option<refusal>` beside a counts line is a two-state carrier asked to express three, and
/// the third is the dangerous one: a run that never reached the compiler renders as
/// `emitted=0 blocking=0`, byte-identical to a clean run of an empty subject, told apart only by
/// whether an ADJACENT line exists — which neither a line-at-a-time parser nor a skimming reader
/// can do. So the disposition is a variant every rendering carries, and "did not run" is
/// structurally unreadable as "ran and found nothing".
#[derive(Debug, Clone)]
pub enum CompileDisposition {
    /// The transaction ran to its end and produced a tree.
    Completed { emitted_count: usize },
    /// The compiler REACHED the subject and refused it. `cause` is the refusal verbatim.
    Refused { phase: String, cause: String },
    /// The transaction never ran: an earlier step could not reach the subject at all.
    /// Distinct from `Refused` because the remedies differ -- a missing entry sends the
    /// caller to their invocation, a refusal sends them to the corpus.
    NotExecuted {
        earlier_phase: String,
        cause: String,
    },
}

impl CompileDisposition {
    /// The single word every rendering of this run carries, so one line is self-describing.
    pub fn tag(&self) -> &'static str {
        match self {
            CompileDisposition::Completed { .. } => "EmissionCompleted",
            CompileDisposition::Refused { .. } => "EmissionRefused",
            CompileDisposition::NotExecuted { .. } => "EmissionNotExecuted",
        }
    }

    #[cfg(test)]
    pub fn is_completed(&self) -> bool {
        matches!(self, CompileDisposition::Completed { .. })
    }
}

/// One compile's emission transaction, measured -- one subject, one or more render targets.
/// Counts are reported whatever the disposition, because a stopped line is analysed before it
/// restarts (gunbc.design_argument::fail_closed) -- but BESIDE a disposition saying which state produced them, never in
/// place of one.
/// One render target's emission from a shared resolution.
#[derive(Debug, Clone)]
pub struct TargetEmission {
    /// The target's name, DERIVED from the target by `render_target_name` rather than carried
    /// alongside it. A multi-target caller writes each target to its own subdirectory and needs
    /// a name for it; deriving means the directory a target is written to and the bytes written
    /// there cannot name different targets.
    pub target_name: String,
    pub result: Rc<v1_compiler_compile::PipelineResult>,
}

#[derive(Debug, Clone)]
pub struct CompileRun {
    /// WHAT THIS RUN WAS ABOUT. Named `entry: String` until the subject coproduct landed, at
    /// which point the field silently widened to hold a directory -- a consumer reading it for
    /// a `PrimaryRoot` compile got a root from a field promising a file. One name, two
    /// meanings, which is the gunbc.design_argument::single_authority violation the fork closure exists to remove.
    pub subject: CompileSubject,
    pub closure_modules: usize,
    /// Bytes of the resolved closure's sources: the byte half of the population a run measured,
    /// read by the root demand measurement's census.
    pub closure_source_bytes: u64,
    pub blocking_diagnostics: usize,
    pub advisory_diagnostics: usize,
    pub wall_ms: u128,
    pub disposition: CompileDisposition,
    /// ONE ENTRY PER REQUESTED RENDER TARGET, in the order the request named them. Empty
    /// exactly when the disposition is `NotExecuted` -- there is no emission to hold.
    ///
    /// This was `result: Option<..>` while the transaction took ONE target — the shape that
    /// forced multi-target callers onto a second pipeline. Resolution is shared across targets
    /// (`compile_to_resolved_with_options` runs once); only emission is per target, the reason
    /// `--target rust,dag` exists.
    pub emissions: Vec<TargetEmission>,
}

impl CompileRun {
    /// The self-describing line both consumers print. One line, one disposition, no
    /// state inferable only from the presence of a neighbour.
    pub fn measurement_line(&self, prefix: &str) -> String {
        format!(
            "{prefix}: {} subject={} closure={} emitted={} blocking={} advisory={} wall_ms={}",
            self.disposition.tag(),
            self.subject.receipt(),
            self.closure_modules,
            match &self.disposition {
                CompileDisposition::Completed { emitted_count } => emitted_count.to_string(),
                // NOT "0": a transaction that never ran has no emitted count, and a zero
                // there reads as a clean empty emission to anything summing the column.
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

/// AN ENTRY OUTSIDE THE WORKSPACE ROOT IS A REFUSAL, NOT A PANIC, and the pair is the
/// assertion: an existing file outside the repo and an existing file inside it must reach
/// different fates through the SAME argument.
///
/// RED against the pre-fix code: the outside-the-root case panicked in
/// `repo_relative_path_normalized` while keying the module graph, aborting the process rather
/// than failing an assertion. The inside-the-root control keeps the refusal specific rather than
/// a function that refuses everything.
///
/// The absent-file arm is the neighbouring refusal a wrong fix would collapse into: "does not
/// exist" and "exists but is not ours" have different remedies (create the file vs move it into
/// the tree), and one message for both would be state-space conflation.
#[cfg(test)]
mod entry_admission_tests {
    use super::*;

    /// ABSOLUTE, NOT cwd-RELATIVE, AND NOT A chdir. A test binary's cwd is the PACKAGE root while
    /// these fixtures live at the repo root, so paths must be rebased. The obvious fix --
    /// `set_current_dir(workspace_root())` -- was measured WRONG: cwd is process-global and cargo
    /// runs tests in parallel, so two tests racing on it made a DIFFERENT pair fail on each run
    /// (4/1 then 3/2, same code). An absolute path has no shared mutable state to race on.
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
        // THE FILENAME CARRIES THE PID because this fleet runs concurrent `cargo test` invocations
        // on one host: a fixed name lets two runs write and delete the same path, and the loser
        // sees the file vanish mid-test — surfacing as a flake on the ABSENT-file arm, the very
        // neighbouring refusal this test holds apart (review 55343, non-blocking; taken because a
        // flake class costs more to diagnose later than to remove now).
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

    /// THE ADMISSION PREDICATE IS THE PROCESS-ROOT ONE, ASSERTED DIRECTLY, because the two
    /// candidates are indistinguishable through `compile_entry_emission` wherever the process
    /// root and the compile-time root COINCIDE -- every environment this test runs in, including
    /// CI. The discriminating input cannot be authored at the outer boundary, and claiming a
    /// fixture had proven it would be the decoration gunbc.design_argument::guarantee_ladder warns about.
    ///
    /// What IS authorable is the predicate-level distinction: for a path outside the process
    /// root, `repo_relative_path` refuses while `try_repo_relative_path_normalized` is the
    /// helper whose baked-root arm made the widening possible. The RED is real -- swap the call
    /// in `compile_entry_emission` back to the `try_` helper and the second assertion documents
    /// why that is wrong for a user-supplied path (review 55344).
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

    /// SOURCE DISCOVERY REFUSES; IT DOES NOT PANIC.
    ///
    /// Every arm below was a `panic!` on the compile transaction's own path. A missing root, a
    /// file where a directory belongs, an unreadable source -- ORDINARY USER-CAUSED conditions
    /// that gunbc.design_argument::fail_closed owes a typed located refusal, not `rc=101` with no phase and no cause.
    ///
    /// THE RED IS AUTHORABLE AND WAS OBSERVED BEFORE IT WAS WRITTEN: #9242's atomicity test
    /// panicked with exactly `source root does not exist` because its fixture was not yet
    /// committed. These arms would each have unwound the same way.
    ///
    /// A `#[should_panic]` test would assert the OLD behaviour; these assert the new one, so
    /// they go red both if the panic returns AND if the refusal loses its phase.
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

    /// A FILE WHERE A DIRECTORY BELONGS IS ITS OWN STATE, not "missing". Collapsing the two
    /// would tell an author to create a path that already exists.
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

    /// The paired RED for the arm above: a request naming NO target refuses, and refuses at
    /// its own phase. Without this, "resolves a closure and emits nothing" would report
    /// `Completed { emitted_count: 0 }` -- a run that never reached emission rendered as a
    /// clean empty one, which is the empty-observation narrow.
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

    /// THE ENTRY ARM CARRIES THE MARKER `gunbc.emit_diagnostic_observation` CONSUMES, and the
    /// primary-root arm does NOT. The first keeps that instrument able to confirm an
    /// entry-scoped measurement; the second keeps it REFUSING a whole-root population reported
    /// as one entry's -- the substitution the marker prevents, so carrying it on both arms would
    /// be worse than on neither.
    ///
    /// This arm exists because a rewording in this PR deleted the marker: it was an adjective
    /// inside a progress sentence, so nothing could notice, and the consumer that had landed on
    /// main meanwhile would have answered `EmitScopeUnconfirmed` for every per-entry measurement.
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

    /// TARGET ADMISSION PRECEDES SUBJECT DISCOVERY, proven with a subject that cannot be
    /// discovered: if the duplicate-target refusal came later, this would refuse at
    /// `entry-read` for the missing file instead, and the arm would be reporting the wrong
    /// wall.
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

    /// THE SAME OUT-OF-TREE PATH AS A DEPENDENCY ROOT, the position the primary-root guard does
    /// not read. RED on the pre-fix code: the compile passed root admission and panicked in
    /// `repo_relative_path_normalized` while keying the module graph.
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

/// AN ABSOLUTE `--source-root` OR `--entry` IN ANOTHER TREE IS REFUSED BY THE RUN ROUTE, NOT A
/// PANIC (gunbc.recurring_failure_mode `absolute_extra_source_root_panics_instead_of_typed_refusal`).
///
/// RED on the pre-fix code: `load_entry_for_functions` -- the one execution route `gunbc run`, the
/// bootstrap operation rows and the instrument readers share -- accepted both and died in
/// `repo_relative_path_normalized` while keying the module graph, exit 101 under the CLI. The
/// admission predicate is asserted over an explicit base as well, with the in-tree positives that
/// keep it from being a function that refuses every absolute path.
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
            &EntrySession::per_entry(source_roots),
            ProgramEntry::Path(entry),
            &["probe"],
            v1_interpreter::ExecutionMode::Hermetic,
            None,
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

        // THE ENTRY HALF, with every root admitted, so the entry is what refuses.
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
        // POSITIVES: the in-tree absolute spelling and the relative one both admit, so the rule is
        // containment and not absoluteness.
        let in_tree = base.join("dag").to_string_lossy().into_owned();
        source_roots_admitted_under(&base, &[in_tree, "src/v2".to_string()])
            .expect("an absolute root under the bound root admits");
        assert!(
            absolute_argument_outside_workspace(&base, "--entry", "dag/x.dag").is_none(),
            "a relative entry is keyed against the root it is joined to, not judged here"
        );
    }
}

/// WHY A PRIMARY-ROOT SUBJECT REFUSES, WITH THE PHASE THE TRANSACTION REPORTS IT UNDER.
pub struct PrimaryRootSubjectRefusal {
    pub phase: &'static str,
    pub cause: String,
}

/// THE ONE DERIVATION OF A PRIMARY-ROOT SUBJECT'S CLOSURE, consumed by the compile transaction's
/// `CompileSubject::PrimaryRoot` arm and by the XL-1 live tap (`emit_host.rs`
/// `compile_xl1_primary_root_tap`). Every module whose source sits under the root is an entry;
/// the closure is those modules plus their transitive import edges, then the reference closure
/// iterated to a fixpoint (`extend_sources_to_both_closure_fixpoint` -- the same relation the
/// entry arm uses, because an import edge is strictly weaker than a reference in this flat
/// namespace and the walk alone under-pulls across the pool boundary; measured on the specimen
/// in the arm's history: compiling `src/v2` with `dag` as the pool refused 36 blocking
/// diagnostics, 16 of them live pool modules the import walk could not reach).
///
/// A ROOT THAT MATCHES NO MODULE REFUSES rather than compiling nothing: zero modules is the
/// transaction failing to reach any subject, and `Completed { emitted_count: 0 }` would be the
/// empty-observation narrow. The module-less-`.dag` visibility step runs BEFORE that refusal
/// and is NOT optional: a `.dag` file under the root with no `module` declaration is not in the
/// index, is not in the subject, and would vanish with the transaction reporting `Completed`;
/// the empty-root arm cannot catch it because a root holding one good file and one forgotten
/// one is not empty. Its read failure refuses as `subject-read` rather than narrowing the
/// population that exists to say which files were removed from the subject.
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

/// WHAT THIS COMPILE IS ABOUT. Two subjects, one transaction.
///
/// Before this coproduct the repository had TWO answers to "compile these sources": this
/// transaction, reached by `gunbc compile --entry` and by the required v2 phase, and a second
/// index/load/resolve/admit/compile/refuse/render pipeline open-coded in `main.rs` for the
/// no-`--entry` case. They differed in undecided ways: the whole-root arm applied the
/// memory-admission gate and the entry arm did not; the entry arm ran the silent-pick gate
/// inside the transaction, the whole-root arm around the outside; their refusal subjects were
/// spelled differently. gunbc.design_argument::single_authority's two-authorities-for-one-fact, and the precise reason a
/// whole-tree ratchet could not be built on the existing phase: it would have observed a
/// different producer from the gate beside it.
///
/// The DIFFERENCES BETWEEN THE ARMS ARE REAL AND ARE KEPT — hence a coproduct, not a flag. An
/// entry compile's working set is its reference-derived closure, measured to fit on the runner
/// that SIGKILLed a whole-tree run, so admission is asked of the whole-root arm only -- an
/// unasked question, not an all-clear. And closure derivation differs: with imports stripped,
/// an entry's cross-module dependencies are derivable only from its REFERENCES, while for a
/// whole primary root every module under it is ALREADY in the subject.
///
/// WHAT THE IMPORT WALK IS FOR IN THAT ARM (an earlier revision called it "the authority", an
/// overclaim): it pulls modules OUT of the root -- from the dependency pool -- and an import
/// edge is strictly WEAKER than a reference here: the whole-tree namespace is flat, so a
/// cross-module reference usually resolves with no import edge. The walk under-pulls from the
/// pool by construction. Product census fill that used to cover the remainder is deleted;
/// a declaration that affects an entry belongs in that entry's acquired dependency closure.
/// The walk is a cheap over-approximation of what to COMPILE, not the authority on what the
/// subject DEPENDS on.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CompileSubject {
    /// One `.dag` file and its reference-derived closure.
    Entry(String),
    /// Every module under this source root, plus their transitive import closure. The
    /// remaining roots stay a dependency pool.
    PrimaryRoot(String),
}

/// THE EXACT TEXT `gunbc.emit_diagnostic_observation` `emit_entry_scope_marker` MATCHES ON.
///
/// A literal here and a `data` row there -- two spellings of one fact, unavoidable today because
/// that authority is `.dag` and this seed cannot read it, named so the pair is greppable. The
/// `.dag` side is the authority; if it changes, this mirror moves.
///
/// WHY IT IS LOAD-BEARING: that decoder returns `EmitScopeUnconfirmed` when the marker is
/// ABSENT, so a whole-root compile cannot be reported as one entry's measurement. This PR
/// deleted the marker while consolidating the two CLI pipelines into one generic line -- reads
/// as prose cleanup, silently disarms a consumer that landed on main afterwards (#9190).
pub const EMIT_ENTRY_SCOPE_MARKER: &str = "reference-derived closure";

/// WHAT A COMPILE MEASURED, AS A VALUE DERIVED FROM THE SUBJECT.
///
/// The scope used to be an adjective inside a progress sentence, losable by rewording. Derived
/// from `CompileSubject`, the receipt cannot disagree with the run, and the `PrimaryRoot` arm
/// STATES what it measured -- a consumer no longer infers scope from argv or file counts.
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
    /// The primary root a POPULATION subject compiles, or `None` for an entry. The population
    /// arms share every step after admission, so they read the root from one place.
    pub fn population_root(&self) -> Option<&str> {
        match self {
            CompileSubject::Entry(_) => None,
            CompileSubject::PrimaryRoot(root) => Some(root.as_str()),
        }
    }

    /// The scope receipt for this subject. Total over the coproduct, so a new subject cannot be
    /// added without deciding what it measures.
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

    /// The subject as it appears in a refusal and in the measurement line. It used to be
    /// hardcoded `"v2 self-compile"` inside the shared refusal message, so a user compiling
    /// their own fixture was told a compile they never ran had failed.
    pub fn label(&self) -> String {
        match self {
            CompileSubject::Entry(path) => path.clone(),
            CompileSubject::PrimaryRoot(root) => format!("{root} (whole root)"),
        }
    }

    /// THE RECEIPT SAYS WHICH ARM, NOT ONLY WHICH PATH. `subject=src/v2` and
    /// `subject=primary-root:src/v2` read the same to a human and differently to a reader
    /// deciding whether a run measured what it was asked for -- an entry named `src/v2` is not
    /// a thing, but a reader cannot know that from the bare string, and the whole reason this
    /// field exists is that a wrong-subject run must be visible without reconstructing argv.
    pub fn receipt(&self) -> String {
        match self {
            CompileSubject::Entry(path) => format!("entry:{path}"),
            CompileSubject::PrimaryRoot(root) => format!("primary-root:{root}"),
        }
    }
}

/// The target `gunbc compile` emits when the request names none and compiles on this host
/// (`gunbc.cli_dispatch_surface` `--target`: "Unnamed: rust here"). A remote check emits dag
/// instead, the served unit's own target; this is the one place the local default is spelled, read
/// by the seed's compile kernel and by the candidate compile host the seed emits.
pub const COMPILE_TARGET_WHEN_UNNAMED: &str = "rust";

/// One compile, fully described by its inputs. Held as a struct rather than passed as four
/// positional arguments because the required phase and the CLI must be able to be shown to
/// hand the transaction the SAME request, and a comparison of four call sites' arguments is
/// not that demonstration.
#[derive(Debug, Clone)]
pub struct CompileRequest {
    pub subject: CompileSubject,
    /// WHERE a whole-root compile's demand fact lives and WHICH repository the run is, both
    /// handed to the run as declared facts (`--repository`, `--measured-root-demands`). Read only
    /// on a `PrimaryRoot` subject; never inferred from host paths, and never defaulted.
    pub root_demand: RootDemandDeclaration,
    pub source_roots: Vec<String>,
    pub primary_precedence: bool,
    /// EVERY TARGET THIS ONE RESOLUTION IS EMITTED FOR. Non-empty or the request refuses at
    /// `target-admission`: a compile that resolves a closure and emits nothing is a run that
    /// never reached emission, and reporting it `Completed { emitted_count: 0 }` is the
    /// empty-observation narrow.
    ///
    /// Rust has no non-empty vector in this seed, so the constraint is a refusal, not a
    /// constructor; that is the honest rung (mitigatable), and its next-rung trigger is a
    /// `NonEmptyVec` carrier in `std` this field can be typed by.
    /// A TARGET, NOT A (NAME, TARGET) PAIR — a defect closed, not a simplification. The pair let
    /// a caller construct `("dag", RenderTarget::Rust)`: two spellings of one fact, free to
    /// disagree, the NAME deciding the output directory and the TARGET the bytes written into
    /// it -- the gunbc.design_argument::single_authority violation this transaction exists to remove, reintroduced one field down.
    /// The name is now DERIVED from the target by `render_target_name`, so the disagreement has
    /// no representation. Raised in review before it could ship.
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

/// The two declared facts a whole-root compile's admission joins on. `None` is an undeclared fact,
/// which refuses on a `PrimaryRoot` subject; an `Entry` subject never reads either.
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

    /// A REQUEST NAMING NO TARGET CANNOT EXECUTE, and this is the refusal rather than a
    /// vacuous completion.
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

    /// A TARGET NAMED TWICE IS REFUSED, because the second emission would be written to the
    /// first one's directory.
    ///
    /// Reachable from the public CLI: `parse_render_targets` appends every recognized component,
    /// so `--target rust+rust` parses to two targets, and a multi-target run derives each output
    /// directory from the target -- both emissions land in `output_dir/rust`, the second
    /// overwriting the first, while the run reports two completed emissions. The counts double,
    /// the artifact does not, and nothing says so.
    ///
    /// Refused rather than deduplicated: silently collapsing the duplicate answers a request
    /// nobody made and destroys the only signal that the argv is wrong (gunbc.design_argument::fail_closed -- a failure
    /// arm must refuse, never widen).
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

    /// THE SUBJECT AND THE PRECEDENCE ROOT MUST BE THE SAME ROOT, AND THIS REFUSES WHEN THEY
    /// ARE NOT.
    ///
    /// The trap is in argv order and invisible from the receipt. The live workflow passes
    /// `--source-root dag --source-root src/v2`, and the no-entry CLI law is
    /// `PrimaryRoot(source_roots[0])`, so THAT argv asks for `PrimaryRoot(dag)` with `src/v2` as
    /// a pool. A caller meaning "compile v2" who writes the roots in the workflow's habitual
    /// order gets the other subject, compiles ~2000 different modules, and the run reports a
    /// completed compile -- a request about a different program than its author believed.
    ///
    /// Measured, which is why it is a refusal rather than a note: the two subjects differ in
    /// RESOLUTION, not just scope. `dag`-primary refuses on two `review_codex` CLI defaults that
    /// `src/v2`-primary never reaches; `src/v2`-primary refuses on 36 diagnostics `dag`-primary
    /// never sees. A debt ledger bootstrapped from the wrong one is a ledger about another
    /// population.
    ///
    /// So the transaction refuses a request whose `PrimaryRoot` is not the precedence root. A
    /// caller wanting a different primary orders the roots, making the disagreement unwritable
    /// rather than merely detectable -- and the required phase constructs its typed request in
    /// the binary, not obliged to inherit the floor's generic argv ordering.
    ///
    /// IT IS A REFUSAL TO EXECUTE, NOT A COMPILE ERROR, and that is the honest rung. The
    /// disagreement is still WRITABLE: the two fields are constructed independently and checked
    /// afterwards -- validation where construction was available (gunbc.design_argument::fail_closed). Rung: mechanically
    /// preventable.
    ///
    /// TERMINAL FORM: one carrier, `SourcePool { primary, dependencies, index_policy }`, in which
    /// the primary root and the precedence root are THE SAME FIELD. Under it the disagreement has
    /// no spelling and this function has nothing to check -- dissolution on climb: this predicate
    /// is deleted by that carrier landing, not kept beside it.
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

/// THE ENTRY-NAMED ALIASES ARE GONE, AND THAT COMPLETES A RENAME THAT HAD SHIPPED HALF.
///
/// They were introduced pointing the wrong way -- `pub type CompileRun = EntryEmissionRun` --
/// making the generic name an alias of the entry-named authority, so the canonical carrier
/// stayed named for a subject it no longer describes. Reversing the direction fixed the
/// authority but left both spellings live: the gunbc.design_argument::single_authority violation the fork closure removes, one layer
/// out -- a reader greps `CompileRun`, finds callers, and concludes the entry-shaped carrier is
/// still a thing.
///
/// Same reason the run carries `subject` rather than `entry`: `entry` silently widened to hold
/// a root, so reading `run.entry` for a `PrimaryRoot` compile got a directory from a field that
/// promises a file.

/// THE EMISSION TRANSACTION. One subject -- an entry or a primary root -- emitted for every
/// requested render target, over `source_roots`.
///
/// Both consumers call this and neither reimplements it: `gunbc compile --entry` (writes the
/// tree, renders diagnostics) and `claim_executor --required-v2-emission` (drops the tree, reads
/// only the disposition) -- so "the gate is green" and "the board's producer emitted" are one
/// fact.
///
/// Silent-pick telemetry is captured INSIDE the transaction because the CLI's own gate reads
/// it: left to the caller, one consumer refuses where the other does not.
/// THE AUTHORED NAME FOR A RENDER TARGET, so a single-target caller need not invent one and two
/// callers cannot invent different ones. The inverse of the CLI's `--target` parse; the pair
/// keeps `compiled[rust]` and the `rust/` output subdirectory spelling one name.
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

/// THE ONE COMPILATION TRANSACTION, parameterized by subject.
///
/// It owns source-root indexing and precedence, subject source-set construction,
/// memory admission, resolution and compilation, blocking/advisory classification,
/// and the completion/refusal disposition. It formerly also owned silent-pick capture; that
/// capture and the gate it fed were deleted as permanently green, and the sentence is
/// corrected here because this is a public contract every modern compile goes through. A caller decodes argv, realizes
/// the returned files, renders diagnostics and picks an exit code -- those are boundary
/// concerns, not a second pipeline.
pub fn compile_emission(request: &CompileRequest) -> CompileRun {
    compile_emission_over(request, IndexResidency::SharedProcessPool)
}

/// WHO HOLDS THE INDEX A COMPILE RESOLVES OVER. The run's own pool lives in the thread's shared
/// memo, one per precedence slot (`try_process_shared_index_for_pool`, which refuses a second).
/// A compile over a different pool whose index nothing after it reads -- a fixture root compiled
/// once by a control -- owns its index for the length of the compile instead.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum IndexResidency {
    SharedProcessPool,
    OwnedByThisCompile,
}

/// THE COMPILE TRANSACTION, AND ITS RECEIPT (§4 P0.1, §5a amendment A).
///
/// This is the outer boundary of ONE compile. The wrapper exists so the receipt is printed
/// whatever the transaction's disposition — an early admission refusal still gets its rows,
/// because an operator staring at a SIGKILL or a refusal is exactly who needs the receipt.
/// `CompileRun.wall_ms` is sampled INSIDE the body before its locals finish dropping, and the
/// caller materializes output and renders diagnostics after this returns, so the process rows
/// staged here (printed at exit by `pre_entry_phase`) carry what falls outside even this.
pub fn compile_emission_over(request: &CompileRequest, residency: IndexResidency) -> CompileRun {
    match emission::prepare(request, residency) {
        Ok(prepared) => prepared.emit(),
        Err(stopped) => stopped.into_run(),
    }
}

#[cfg(any(test, feature = "test_hooks"))]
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
        let entry = entry_source_from_index_or_disk(&index.source_files, entry_path)?;
        let mut sources = resolve_transitively(entry, &index)?;
        sources.dedup_by(|a, b| a.path == b.path);
        sources
    };
    Ok(v1_compiler_compile::compile_to_resolved(Rc::new(
        sources.into(),
    )))
}

/// One demanded file's reference reading, parsed once per index (see
/// `MultiEntryIndex::parsed_references`).
fn parsed_file_references_of(
    index: &MultiEntryIndex,
    sf: &Rc<v1_compiler_compile::SourceFile>,
) -> Result<Rc<entry_resolve::ParsedFileReferences>, String> {
    let file = workspace_relative_repo_path(&sf.path);
    if let Some(hit) = index.parsed_references.borrow().get(&file) {
        return hit.clone();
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

#[cfg(test)]
/// The full-parse control for one index: `Ok((files, parses))` when every full parse of a file's
/// reference reading landed in a distinct `parsed_references` row (at most one parse per file),
/// and a located refusal otherwise.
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

/// Each demanded row shares the index's source snapshots for its direct providers.
/// Storing their transitive import closures here multiplied endpoints across rows
/// (#gunbc.recurring_failure_mode.an_edge_index_spells_each_endpoint_once_per_occurrence::an_edge_index_spells_each_endpoint_once_per_occurrence).
#[derive(Default)]
struct BothClosureEdgeIndex {
    ref_out: HashMap<String, Rc<[Rc<v1_compiler_compile::SourceFile>]>>,
}

/// Parsed imports and qualified references select providers in module order.
/// Keep each provider's indexed imports in path order before advancing to the
/// next provider. This preserves which unreadable source refuses first, even
/// when the initial sources include fixtures or several providers share imports.
fn extend_sources_via_demanded_edges(
    mut sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    index: &MultiEntryIndex,
    expanded: &mut HashSet<String>,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let path_lookup = pool_path_lookup(index);
    let mut known_paths: HashSet<String> = sources
        .iter()
        .flat_map(|s| [s.path.clone(), workspace_relative_repo_path(&s.path)])
        .collect();
    let mut cursor = 0;
    while cursor < sources.len() {
        let source = &sources[cursor];
        let file_rel = workspace_relative_repo_path(&source.path);
        for provider in build_both_closure_edge_index(index, source)?.iter() {
            let dep_rel = workspace_relative_repo_path(&provider.path);
            let paths = import_closure_from_adjacency(
                &dep_rel,
                &index.module_graph_facts.adjacency,
                expanded,
            );
            if paths.is_empty() {
                continue;
            }
            #[cfg(test)]
            index
                .import_expansions
                .set(index.import_expansions.get() + 1);
            for path in paths {
                let rel = workspace_relative_repo_path(&path);
                if known_paths.contains(&rel) {
                    continue;
                }
                let Some(dep_sf) = path_lookup.get(&rel) else {
                    return Err(format!(
                        "closure_edge_map: pulled path '{rel}' (from '{file_rel}') has no \
                         provenance in module index (fail-closed)"
                    ));
                };
                known_paths.insert(rel);
                known_paths.insert(dep_sf.path.clone());
                sources.push(dep_sf.clone());
            }
        }
        cursor += 1;
    }
    Ok(sources)
}

fn build_both_closure_edge_index(
    index: &MultiEntryIndex,
    source: &Rc<v1_compiler_compile::SourceFile>,
) -> Result<Rc<[Rc<v1_compiler_compile::SourceFile>]>, String> {
    let file = workspace_relative_repo_path(&source.path);
    if let Some(row) = index
        .both_closure_edges
        .borrow()
        .as_ref()
        .and_then(|edges| edges.ref_out.get(&file).cloned())
    {
        return Ok(row);
    }
    let refs = parsed_file_references_of(index, source).map_err(|cause| {
        format!(
            "reference_closure: '{file}' has no readable reference set (cause={cause}); its \
             module-path references cannot be followed (fail-closed)"
        )
    })?;
    let mut direct = Vec::new();
    for module_path in module_paths_of_references(&refs, &pool_module_names(index)) {
        let Some(dep) = index.source_files.get(&module_path) else {
            continue;
        };
        let dep_rel = workspace_relative_repo_path(&dep.path);
        if !index.module_graph_facts.declares_repo_path(&dep_rel) {
            return Err(format!(
                "reference_closure: referenced module '{module_path}' at '{dep_rel}' \
                 has no provenance in the module-graph facts pool (fail-closed)"
            ));
        }
        direct.push(dep.clone());
    }
    let providers: Rc<[_]> = direct.into();
    let mut slot = index.both_closure_edges.borrow_mut();
    let edges = slot.get_or_insert_with(BothClosureEdgeIndex::default);
    edges.ref_out.insert(file, providers.clone());
    Ok(providers)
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

    /// gunbc.design_argument::fail_closed LANE A (P0.6) DISCRIMINATOR, on the route the
    /// census retirement LEAVES: the both-closure fixpoint REUSES the index's shared path
    /// lookup instead of rebuilding a corpus-wide map per round. What must stay UNCHANGED is
    /// the closure and its order — this drives a two-round chain (entry reads `probe.mid.mid()`,
    /// which reads `probe.deep.deep()`, so the second provider arrives only in round two)
    /// through both the loader route and the fixpoint authority directly, on ONE index, and the
    /// two must agree on paths in order. The sharing itself is pinned by pointer identity: if a
    /// future edit re-mints the map per round (the pre-fix behavior), the `Rc` pointers diverge
    /// and this goes red. The chain is spelled QUALIFIED because the bare-name pull it used to
    /// run on was the whole-tree census (`visit_bare_reference_providers`), retired with
    /// node claim-route-loads-by-layout-demand; the refusal that replaced that pull is witnessed
    /// by `src/v1/stage0/tests/claim_route_reads_only_its_closure.rs`.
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

        // Route A: the ordinary loader, which closes through the fixpoint authority.
        let via_loader = load_sources_for_entry_with_pool(&index, &entry_path).unwrap();
        let via_loader = ordered(&via_loader);

        // Route B: the fixpoint authority directly, seeded with the entry alone. Both routes
        // share ONE index, so both must serve the SAME lookup; the closure and its order
        // (paths ascending, the fixpoint's own normalization) must be identical.
        let content = std::fs::read_to_string(&entry_path).unwrap();
        // Seed with the workspace-relative path, exactly as the loader normalizes it — otherwise
        // the seed and the index's copy of the entry survive `dedup_by(path)` as two rows.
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
        // The lookup is the INDEX's memo, stable across the whole fixpoint — a regression that
        // re-mints the index's own cell per round fails here. What used to be asserted beside it
        // — one `load_bare_path_lookup` call per round — counted the census's per-round corpus
        // map rebuild and is retired with that census; `load_fixpoint_rounds` still counts the
        // rounds that remain, and the loader's own read set is witnessed by
        // `a_claim_run_reads_no_source_file_outside_its_closure`.
        assert_eq!(
            lookup_ptr_before,
            Rc::as_ptr(&pool_path_lookup(&index)),
            "the path lookup must be minted once per index, not rebuilt per fixpoint round"
        );
    }

    // RETIRED WITH THE CENSUS (node claim-route-loads-by-layout-demand):
    // `a_test_marked_declaration_is_not_pulled_as_a_bare_provider` and
    // `load_sources_binds_the_on_chain_ancestor_not_the_sibling_plant` were controls on the
    // whole-tree census's bare-name pull (`visit_bare_reference_providers`,
    // `closure_name_census`, `pool_census_for_name`): which provider a bare name reached, and
    // whether a `test`-marked row or a nearer sibling plant could be that provider. The
    // node retires that pull, so the question has no route left to control: a bare name no
    // import declares reaches NO provider and refuses at the file that reads it, located.
    // That refusal is the enrolled RED in
    // src/v1/stage0/tests/claim_route_reads_only_its_closure.rs:
    // a_bare_reference_only_the_census_could_answer_refuses_and_locates_the_read, with
    // the_same_pair_with_a_declared_import_holds_on_the_demand_route as its positive
    // control, and
    // a_claim_run_reads_no_source_file_outside_its_closure for the read set. Removing a
    // control whose subject can no longer be reached is not a red; the surviving refusal
    // is the stronger claim, and it is executed (see the PR receipt).

    /// Unique off-chain declarer with no import: the floor refuses (gunbc.design_argument::guarantee_ladder "names resolve"),
    /// and the producer emits no UniqueBare edge for a binding that has no lexical authority.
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

    /// Two off-chain homonyms, none on the consumer's chain: proximity UniqueBare is gone,
    /// and the real resolve path refuses rather than silently picking a neighbor.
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

    /// The pool reads the entry and its dotted provider exactly once each.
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
            reference_reading_parse_control(&index).unwrap(),
            (2, 2),
            "the entry route must not re-parse closure files for module-path references"
        );
    }

    /// Host reconcile after deleting `pool_qualified_fill`: a qualified call is typed from the
    /// acquired closure, not from an ambient pool layer. The unrelated pool module must stay out.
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
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy())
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

    /// A qualified call must bind to the imported module's declaration when the
    /// enclosing fn shares the leaf name (gcp_iam_converge_run after #13925).
    /// On current main this types the call as Named(run_attempt) — the function
    /// node — instead of the imported fn's return type.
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
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy());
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

    /// A module path with no provider in the pool must refuse. Restoring fill cannot invent
    /// one. `ghost.provider.one()` with no declared prefix is field access on unbound `ghost`
    /// (`longest_declared_module_prefix` only classifies a chain whose prefix is already in
    /// the pool). An `import` is the spelling the closure fixpoint treats as a module path
    /// without that prefix.
    #[test]
    fn host_reconcile_refuses_a_qualified_name_with_no_provider() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module dotted_entry\nimport ghost.provider { one }\nfn main() -> Int { ghost.provider.one() }\n",
        )]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy());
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

    /// The same missing module with no import is a qualified reference whose root nothing
    /// binds, so it refuses naming the whole path -- and as its own class, not the
    /// import-specimen diagnostic, which would mean the two spellings had been collapsed.
    #[test]
    fn host_reconcile_refuses_unimported_ghost_provider_as_field_access() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module dotted_entry\nfn main() -> Int { ghost.provider.one() }\n",
        )]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy());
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

    /// Unique-bare `secret` lives in an unacquired module and is not imported. Since #15247
    /// the bare name refuses as not found in scope (located), never resolving to the sealed
    /// constructor.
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
        let outcome =
            resolve_entry_with_index(&index, &fixture.0.join("ambient.dag").to_string_lossy());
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
        // #15247 cut the global bare-name fallback: an unimported bare `secret` no longer
        // resolves to fx.hidden.secret, so it refuses at resolution, located at the call
        // site, before any admit_callers check. Admission on a RESOLVABLE sealed name is
        // asserted by host_reconcile_imported_empty_map_still_enforces_admit_callers.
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

    /// Regression specimen: `get` is a registered builtin. A same-spelled off-product census
    /// declaration must not become an admission subject. Census-before-builtin / spelling
    /// admission used to refuse this as if `fx.get_decl.get` were the callee.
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
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy())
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

    /// A caller-imported, sealed constructor spelled `empty_map` still runs declaration
    /// admission. Kernel empty_map is `BuiltinCallableResolved` only when no declaration is in
    /// scope; last-segment spelling is not an exemption (review 79876).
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
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy());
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

    /// A selected source declaration whose owner is spelled `v2.std.collection` still
    /// enforces `admit_callers`. Module name is not an exemption.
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
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy());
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

    /// Heal regen of `std.algebra` calls kernel `empty_map()` while the pool uniquely
    /// census-declares `v2.std.collection.empty_map`. Gate one keeps that owner off-product.
    /// Census-before-kernel used to admit it as `v2.std.collection.empty_map` and refuse
    /// `AdmissionBearingDeclarationUnavailable`.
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
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy())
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

    /// Kernel empty_map infers against a Map spelled as a type alias. node_is_keyed_collection
    /// looks at the expected node's own children; an alias has none, so the classifier follows
    /// lookup_type_for to the Map RHS instead of dropping the keyed-collection wall.
    #[test]
    fn host_reconcile_kernel_empty_map_inhabits_map_type_alias() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module fx.entry\ntype NamedMap = Map<String, Int>\nfn main() -> NamedMap { empty_map() }\n",
        )]);
        let index = fixture.index();
        let (graph, _) =
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy())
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

    /// Concrete non-collection expected types still refuse. Fold-init / Outcome / alias
    /// admission is the classifier, not deletion of this wall (review 79806).
    #[test]
    fn host_reconcile_kernel_empty_map_refuses_int_expected() {
        let fixture = Fixture::new(&[(
            "entry.dag",
            "module fx.entry\nfn main() -> Int { empty_map() }\n",
        )]);
        let index = fixture.index();
        let outcome =
            resolve_entry_with_index(&index, &fixture.0.join("entry.dag").to_string_lossy());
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

    /// Generic fn&lt;V&gt; returning Map&lt;K2, Entry&lt;V&gt;&gt; via empty_map: emit the
    /// instantiated argument types, or defer `::<_, _>()` because a Map child is still a
    /// TypeVariable. Never `::<_, V>()` — that is Map's formal V captured as the fn parameter
    /// by spelling (quiet-hawk msg_d56a8c65). rustc must accept the analog of the emitted arm.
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

    /// Two distinct entry closures share the same provider reading.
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
            load_sources_for_entry_with_pool(&index, &fixture.0.join(entry).to_string_lossy())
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
        // Repeating an entry also reuses its closure.
        load_sources_for_entry_with_pool(&index, &fixture.0.join("a.dag").to_string_lossy())
            .unwrap();
        let (files, parses) = reference_reading_parse_control(&index).unwrap();
        assert_eq!(
            (files, parses),
            (3, 3),
            "one full parse per file on this index"
        );
    }

    /// A SECOND POOL REFUSES AT BUILD, naming both root sets and the demanding site, and the
    /// resident pool survives it: the residency control still reads one pool and the first
    /// roots are still served from the memo. Red before the build-site refusal (the second
    /// demand built and returned a second index); green with it.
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

    /// Two providers share one endpoint and one downstream import. Only the
    /// traversal carries the transitive reach of the shared module.
    #[test]
    fn direct_rows_share_sources_and_expand_each_import_once() {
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
        let mut index = fixture.index();
        let source = |module: &str| index.source_files.get(module).unwrap().clone();
        let first = source("chain.first");
        let second = source("chain.second");
        let mid = source("chain.mid");
        let provider = source("chain.provider");
        let row = build_both_closure_edge_index(&index, &first).unwrap();
        let again = build_both_closure_edge_index(&index, &first).unwrap();
        assert!(Rc::ptr_eq(&row, &again));
        let other = build_both_closure_edge_index(&index, &second).unwrap();
        for direct in [&row, &other] {
            assert_eq!(direct.len(), 1);
            assert!(Rc::ptr_eq(&direct[0], &mid));
        }

        // Exercise a back edge in the indexed imports. Both seeds must
        // reach the same two files, even with the direct rows already warm.
        index.module_graph_facts.adjacency.insert(
            workspace_relative_repo_path(&provider.path),
            vec![workspace_relative_repo_path(&mid.path)],
        );
        let before = index.import_expansions.get();
        let files =
            extend_sources_to_both_closure_fixpoint(vec![first.clone(), second.clone()], &index)
                .unwrap();
        assert_eq!(index.import_expansions.get() - before, 1);
        assert_eq!(files.len(), 4);
        for (file, expected) in files.iter().zip([&first, &mid, &provider, &second]) {
            assert!(Rc::ptr_eq(file, expected));
        }
    }

    #[test]
    fn indexed_imports_keep_provider_order_even_for_an_existing_seed() {
        let fixture = Fixture::new(&[
            (
                "entry.dag",
                "module probe.entry\nfn main() -> Int { probe.right.f() + probe.left.f() }\n",
            ),
            ("left.dag", "module probe.left\nfn f() -> Int { 1 }\n"),
            ("right.dag", "module probe.right\nfn f() -> Int { 2 }\n"),
            ("late.dag", "module probe.late\nfn g() -> Int { 3 }\n"),
        ]);
        let mut index = fixture.index();
        let source = |module: &str| index.source_files.get(module).unwrap().clone();
        let entry = source("probe.entry");
        let left = source("probe.left");
        let right = source("probe.right");
        let late = source("probe.late");

        // These edges exist only in the loader's adjacency. The left provider
        // is already a seed, so source membership cannot be used as the set
        // of expanded imports. Each provider's imports are visited in path order.
        let left_path = workspace_relative_repo_path(&left.path);
        let right_path = workspace_relative_repo_path(&right.path);
        index.module_graph_facts.adjacency.insert(
            left_path.clone(),
            vec![workspace_relative_repo_path(&late.path)],
        );
        let seeds = vec![entry.clone(), left];
        let mut expanded = HashSet::new();
        let visited =
            extend_sources_via_demanded_edges(seeds.clone(), &index, &mut expanded).unwrap();
        assert_eq!(visited.len(), 4);
        assert!(Rc::ptr_eq(&visited[2], &late));
        assert!(Rc::ptr_eq(&visited[3], &right));

        // The first missing path is sorted within the first provider.
        // A global sort or a direct-only traversal loses this refusal.
        index.module_graph_facts.adjacency.insert(
            left_path,
            vec!["z-missing.dag".into(), "b-missing.dag".into()],
        );
        index
            .module_graph_facts
            .adjacency
            .insert(right_path, vec!["a-missing.dag".into()]);
        let Err(cause) = extend_sources_to_both_closure_fixpoint(seeds, &index) else {
            panic!("missing import provenance must refuse the closure");
        };
        assert!(cause.contains("b-missing.dag"), "{cause}");
        assert!(
            cause.contains(&workspace_relative_repo_path(&entry.path)),
            "{cause}"
        );
    }
}

/// THE ANCESTOR DECLARERS A BARE NAME MAY BIND AT, TAKEN FROM THE LAYOUT DEMAND THE ACQUISITION
/// ALREADY MADE — the successor to the whole-tree bare-provider pull
/// (`visit_bare_reference_providers` / `closure_name_census` / `pool_census_for_name`, retired with
/// node `claim-route-loads-by-layout-demand`).
///
/// The rule is unchanged: a bare reference binds at any PROPER ANCESTOR of the using module
/// (`demand_acquire::demanded_module_names` states it and demands that chain when the acquired
/// route builds its index; a governed root locates each ancestor at its `module_storage_relative`
/// path, a non-governed root through the census its storage paths oblige it to keep). What changes
/// is who answers: the retired pass asked EVERY file under the root for a declaration of the name,
/// which was tree-scale work and let a name outside the entry's closure resolve anyway. This asks
/// the ACQUIRED index whether it holds each ancestor module of a module already in the closure, and
/// takes that module. It opens no file and walks no root — the ancestors are precisely what the
/// acquisition demanded by layout — so a name no ancestor declares stays unresolved, which is what
/// `a_bare_reference_only_the_census_could_answer_refuses` pins.
///
/// Closure-scale by construction: one hashmap probe per (module in the closure, ancestor prefix),
/// counted by `load_layout_ancestor_probes`. Newly pulled ancestors are walked by the NEXT round,
/// which is what keeps one round's work bounded.
fn extend_with_layout_ancestor_declarers(
    mut sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    mei: &MultiEntryIndex,
) -> Vec<Rc<v1_compiler_compile::SourceFile>> {
    let mut present: HashSet<String> = sources
        .iter()
        .map(|source| workspace_relative_repo_path(&source.path))
        .collect();
    // Each file's OWN header says which module it declares — no scan of the index, and no trust in
    // a path's shape. The index is then asked for each ancestor by NAME, and its answer is accepted
    // only when the index holds that module at a file this step can name: a file whose header and
    // index key disagree is the `ModuleOffLayoutPath` state, which acquisition already refuses, and
    // this step does not quietly load such a file as a declarer (fail-closed).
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
    for module in modules {
        for (dot, _) in module.match_indices('.') {
            let Some(ancestor) = mei.source_files.get(&module[..dot]) else {
                // An absent intermediate does not cut off its own ancestors: the loop keeps going,
                // exactly as the acquisition's ancestor demand keeps going.
                continue;
            };
            if present.insert(workspace_relative_repo_path(&ancestor.path)) {
                sources.push(ancestor.clone());
            }
        }
    }
    sources
}

/// Extend the import closure with qualified references and layout ancestors until
/// every newly reached source has contributed its own dependencies.
pub(crate) fn extend_sources_to_both_closure_fixpoint(
    mut sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    mei: &MultiEntryIndex,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    // A seed or a newly added ancestor can already be present as a source
    // without its imports having been followed. Track those two facts separately.
    let mut expanded = HashSet::new();
    loop {
        let before = sources.len();
        sources = extend_sources_via_demanded_edges(sources, mei, &mut expanded)?;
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
    // A relative path here is WORKSPACE-relative (the module index stores paths
    // stripped of the workspace prefix by `build_module_path_index`); an entry
    // argument is typically already absolute. Resolve a relative path against
    // `workspace_root()` — its real base — NOT the process CWD: `cargo`/`nextest`
    // run test binaries with CWD = the crate dir, so canonicalizing a
    // workspace-relative path against CWD fails, the dedup silently misses, and the
    // absolutely-spelled entry is minted as a SECOND declaring file for one module
    // (the `duplicate module declaration` + self-circular collision on a temp-dir-
    // under-target fixture; blackout-masked from CI's nextest gate). Fall back to a
    // CWD-relative canonicalize so a genuinely CWD-relative spelling still matches.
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
    // A DERIVED LEDGER ROSTER HAS NO FILE: it is contributed to the index in memory by source
    // acquisition (`derived_row_roster::acquire_dir_files`), so an entry naming it is answered from
    // the index the loader built, never from a file that would have to be written first.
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
            // Identity is the FILE, not the spelling: a relative entry against an
            // absolutely-rooted index (or vice versa) must unify with the indexed
            // source, not mint a second declaring file — that false fork trips the
            // module-identity collision wall as "duplicate module declaration"
            // (red on main since the S1 shared index; blackout-masked). Genuine
            // two-file duplicates still collide: different canonical paths.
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

/// Which budget a `ClaimOutcome::BudgetInterrupted` / `CompletedOverBudget` row blew. The two are measured on different
/// clocks and are not interchangeable: `Cpu` is thread CPU time (the stride-poll
/// metric, so a witness slowed by cold I/O or governor time-slicing is not
/// misclassified), `Wall` is whole-receipt wall time (emit + cargo subprocess I/O
/// counts). Collapsing them would conflate two states with different remedies.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum BudgetKind {
    Cpu,
    Wall,
}

impl ClaimOutcome {
    #[cfg(test)]
    /// THE ONE RENDERING OF A BUDGET FIGURE, and the reason it is a whole phrase rather than a
    /// qualifier is the whole point of it.
    ///
    /// A bound and a measurement do not differ by an adjective, so they do not share a field.
    /// The interrupted arm renders `cost=UNMEASURED` — the cost field NEVER holds a number for
    /// a row that produced no verdict — and reports the interrupt point in its own named field,
    /// after the cost, labelled with what it is a property of. The completed arm renders an
    /// exact cost, because it has one.
    ///
    /// WHY THE INTERRUPT POINT IS NOT SILENTLY DROPPED: it is real data about the RUN (which
    /// ceiling fired, and that the poll observed it when it did). What it is not is data about
    /// the ROW, and that is stated in the same breath, because the misreading it produces is
    /// structural rather than careless: every interrupted row reports approximately whatever
    /// ceiling interrupted it, so a "cluster near the budget" is GUARANTEED for any ceiling over
    /// any population and carries zero information. Both wrong models above were of exactly that
    /// shape — reading a distribution the deadline manufactured.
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

    // THE FIELD SPELLING IS LOAD-BEARING AND STAYS `cost=` ON BOTH ARMS. Rendering the completed
    // arm as `cost<=` to carry the ceiling reading would have been more literal and would have
    // silently broken this very control, which splits on `cost=` — the honesty belongs in the
    // adjective, where a reader looks, not in the field name, where a parser does.
    //
    // THE FIELD, NOT THE CAVEAT. The defect this guards is not that the sentence lacked a
    // qualification — it carried "UNMEASURED" in capitals and three readers still read the
    // number as a cost, one of them while quoting that word. So the assertion is positional:
    // whatever follows `cost=` for an INTERRUPTED row must not be a number, whatever the rest
    // of the sentence says.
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

    // RED: restore any rendering of the form `cost ... {elapsed_at_least_ms}ms` — the shape
    // every site carried before — and this fails, because a digit reaches the cost field.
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

    // POSITIVE CONTROL. Without it, a renderer that answered "UNMEASURED" for BOTH arms — and
    // so carried no information at all — would pass the assertion above.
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
        // THE ADJECTIVE IS ASSERTED, NOT INCIDENTAL. `crossing_figure_ms` rounds the figure UP,
        // so a completed crossing reports a CEILING and the word EXACT would overclaim by up to a
        // millisecond -- which is the same kind of defect as the truncation it replaced, a figure
        // wrong HIGH still calling itself a measurement instead of one wrong LOW. This asserts
        // both directions so neither word can drift back in.
        assert!(phrase.contains("CEILING"), "{phrase}");
        assert!(
            !phrase.contains("EXACT"),
            "a rounded-up figure must not call itself exact: {phrase}"
        );
    }

    // THE FIGURE IS KEPT, IN ITS OWN FIELD. Dropping it would trade one wrong reading for a
    // lost fact about the run: which ceiling fired, and that the poll observed it.
    #[test]
    fn the_interrupt_point_survives_under_its_own_name() {
        let phrase = interrupted(5_002, 5_000).budget_figure_phrase().unwrap();
        assert!(
            phrase.contains("interrupt_point=5002ms"),
            "the interrupt point is reported, just not as a cost: {phrase}"
        );
    }

    // THE MISREADING THE FIELD REMOVES, STATED AS A TEST. Two rows whose true costs differ by
    // any amount report interrupt points that differ only by poll granularity, because the
    // number is a property of the ceiling. Both must therefore render the SAME cost field, and
    // that field must be the one that says nothing — otherwise the ledger manufactures a
    // "cluster near the budget" out of the deadline.
    #[test]
    fn two_rows_of_unrelated_true_cost_render_one_indistinguishable_cost() {
        let quick = interrupted(5_001, 5_000).budget_figure_phrase().unwrap();
        let slow = interrupted(5_004, 5_000).budget_figure_phrase().unwrap();
        assert_eq!(cost_field(&quick), cost_field(&slow));
        assert_eq!(cost_field(&quick), "UNMEASURED", "{quick}");
    }

    // NON-BUDGET OUTCOMES CARRY NO FIGURE, so no caller can render one for a row that never
    // met a ceiling.
    // THE DISCRIMINATING RED FOR THE TRUNCATION, AND IT IS THE INVARIANT RATHER THAN A SAMPLE.
    // In a completed-over-budget row the reported cost must be STRICTLY GREATER than the reported
    // budget, because the arm is only constructed when the nanosecond cost strictly exceeds the
    // nanosecond budget. Under the old truncating divide this failed at every cost in the first
    // millisecond above the line, and the row printed `budget 500ms EXCEEDED; cost=500ms EXACT`.
    #[test]
    fn a_crossing_can_never_report_a_cost_equal_to_the_budget_it_crossed() {
        // One nanosecond over is the tightest input the comparison admits, so it is the input
        // that decides the rendering: anything that rounds it down lands it back on the line.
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

    // THE SAME INVARIANT ON THE WALL ARM. The two arms are separate functions and the truncation
    // was authored into both, so a control over only the CPU side would leave the class alive at
    // the other and green on the axis it names.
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

    // THE POSITIVE CONTROL FOR THE GATE ITSELF, kept beside the rendering controls so that a
    // future repair cannot satisfy them by widening the comparison. A cost of EXACTLY the budget
    // does not cross, and must stay a Pass.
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

impl BudgetKind {
    pub fn label(self) -> &'static str {
        match self {
            BudgetKind::Cpu => "cpu",
            BudgetKind::Wall => "wall",
        }
    }
}

/// Mirror of `gunbc.observation_ci_render CiWitnessRuntimeCause`. One arm per
/// `v1_interpreter::InterpError` variant that can reach the witness boundary's untyped arm, and
/// no vocabulary of its own (gunbc.design_argument::single_authority): the cause already exists upstream, this is it surviving
/// the seam.
///
/// FIVE `InterpError` VARIANTS ARE DELIBERATELY ABSENT. `HostToolUnresolved`,
/// `HostEffectRefused`, `EvalBudgetExceeded`, `WitnessWallBudgetExceeded` and the
/// pre-mapped `EvaluationBudgetExceeded` each have their OWN `ClaimOutcome` arm and are consumed
/// by earlier arms of the match in `run_claim`, so they cannot reach this classifier. They are
/// not silently folded into a neighbour: all five map to `MappedOutcomeEscaped`, a typed,
/// countable diagnostic meaning the mapper let one through. One arm rather than five because all
/// five share ONE remedy — repair the mapper — and the descend-or-collapse rule turns on shared
/// remedy, not on arm count.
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
    /// A keyed declaration read could not look at a file the asked key derives
    /// (`v1_interpreter::InterpError::DeclFactsKeyedReadRefused`). Its own cause, not
    /// `Type`: which file and what the parse said are the refusal, and a witness that classifies a
    /// red claim by cause must be able to name it.
    DeclFactsKeyedReadRefused,
    PatternMatchFailure,
    /// A REST response value did not inhabit its declared coproduct (see
    /// `v1_interpreter::RestResponseDecodeRefusal`).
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
    /// A host filesystem effect (create, write) failed. Not a type error: the world refused.
    HostIoFailed,
    /// An admitted cross-claim producer was the active subject when the unchanged CPU safety
    /// ceiling fired. The token makes the prospective-fill population countable without
    /// treating first-touch order as intrinsic claim cost.
    FillBudgetExceeded,
    /// An `InterpError` with its own `ClaimOutcome` arm reached the untyped classifier anyway.
    /// Loud rather than absorbed: this is a defect in the mapping above, and a run that produces
    /// it should say so on the row rather than presenting the throw as an ordinary one.
    MappedOutcomeEscaped,
}

impl WitnessRuntimeCause {
    /// Mirror of `ci_witness_runtime_cause_token`. Stable kebab tokens — the grep key a reader
    /// uses to pair an identity with its cause.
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

    /// TOTAL over `InterpError`. Totality is the point rather than a formality: a new interpreter
    /// error variant must fail to compile HERE, where someone decides what its cause token is,
    /// rather than inheriting a neighbour's or falling into a wildcard.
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
            E::CastTypeUnresolved { .. } | E::CoproductTypeUnresolved { .. } => WitnessRuntimeCause::TypeError,
            E::PoolRootContributesNothing { .. } => WitnessRuntimeCause::PoolRootContributesNothing,
            E::DeclFactsKeyedReadRefused { .. } => WitnessRuntimeCause::DeclFactsKeyedReadRefused,
            E::PatternMatchFailure { .. } => WitnessRuntimeCause::PatternMatchFailure,
            // A non-Bool guard is a type error at a located site; the variant carries the location,
            // the cause token classifies it with its kind.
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
            // The five that should never arrive. See the type comment.
            E::HostToolUnresolved { .. }
            | E::HostEffectRefused { .. }
            | E::EvalBudgetExceeded { .. }
            | E::WitnessWallBudgetExceeded { .. }
            | E::EvaluationBudgetExceeded { .. }
            // Raised only inside a witness frame, whose evaluation converts it into a
            // WitnessRefused / WitnessInterrupted value: reaching this classifier is a leak.
            | E::ModeledOperationRefused { .. }
            | E::ModeledWorkerKilled { .. }
            // Raised only on the wet/record REST and record dispatch paths; a claim runs
            // Hermetic (`execution_mode_for`), so reaching this classifier is a leak too.
            | E::RecordRefusedCredentialOperation { .. }
            | E::RestUrlRefusedCredentialPosition { .. } => WitnessRuntimeCause::MappedOutcomeEscaped,
        }
    }
}

/// The KIND of a panic payload, decided at the catch site where the raw `Box<dyn Any>` is still in
/// hand. `panic_payload_text` collapses every payload to a `String` for display, so without carrying
/// this beside the text a non-string panic (e.g. `panic_any(42u32)`) is indistinguishable from a
/// string one once it reaches `ClaimOutcome::Panicked` -- and the route's `cause=` line field, a
/// machine key parsers rely on, would be wrong for the non-string case.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PanicPayloadKind {
    /// The payload downcast to `&str` or `String` -- the real text is on the line.
    StringPayload,
    /// Anything else: `panic_payload_text` substituted the placeholder, so only the panic hook's
    /// stderr carries the message.
    NonStringPayload,
}

impl PanicPayloadKind {
    /// The closed cause token for the route line (a machine key; never Rust `Debug`).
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
    /// A THROW, WITH THE REASON IT THREW KEPT AS A TYPE.
    ///
    /// `message` used to be the whole content of this arm, built by `format!("{other}")` over
    /// `v1_interpreter::InterpError` — which is ALREADY a closed 24-arm coproduct. So the cause
    /// was known at this seam, destroyed here, and then guessed back downstream by slicing the
    /// first twelve whitespace-separated words off the prose (`known_red_runtime_error_causes`).
    /// That key embeds the missing NAME, so `no declaration named X` and `no declaration named Y`
    /// counted as two causes: on main `f9963a762` the floor reported **65 distinct signatures**
    /// across 142 identities for a population with about four actual causes. The number was an
    /// artifact of the key, and it said "many roots" where the truth is "one root, many names".
    ///
    /// This is the same repair `TimedOut` and `HostToolUnresolved` above already received, for
    /// the same stated reason, and the third instance is the argument for doing it by type
    /// rather than case by case.
    ///
    /// `message` SURVIVES beside the cause and is not redundant with it: the cause says WHICH
    /// class, the message says which name, which type, which arity. Two facts, two fields — the
    /// defect was never that prose existed, it was that prose was the only representation.
    RuntimeError {
        cause: WitnessRuntimeCause,
        message: String,
        /// WHERE it was raised: the innermost `.dag` declaration being evaluated, then the call
        /// path out to the claim. A third fact beside the other two — the message says what went
        /// wrong, this says which declaration was running — and the one every arm can carry,
        /// because most `InterpError` arms have no source position at their raise site.
        raised_in: v1_interpreter::RaisePath,
    },
    /// A budget refusal, with the pair that explains it kept as data.
    ///
    /// This used to be a `RuntimeError` holding `format!("{}", InterpError::…)`. That
    /// flattened the typed `{elapsed_ms, budget_ms}` at the seam, and the floor then
    /// recovered the classification by substring-matching the very prose it had just
    /// produced (`falsifier_failure_mode`'s `.contains("eval budget exceeded")`). One
    /// fact in two representations, the second guessed back from the first — and the
    /// classifier's fallback arm is `WitnessRed`, so rewording the message silently
    /// reclassified a budget refusal as a witness failure. Keeping the pair typed lets
    /// the mode be read off the value, and lets the receipt project a real
    /// `std.observation` `TimedOut { budget, elapsed }` instead of an opaque string.
    /// THE CLAIM WAS CUT OFF AT ITS BUDGET. It produced no verdict, and
    /// `elapsed_at_least_ms` is a LOWER BOUND on its cost, never the cost.
    BudgetInterrupted {
        elapsed_at_least_ms: u64,
        budget_ms: u64,
        kind: BudgetKind,
    },
    /// THE CLAIM REACHED ITS VERDICT and was then reclassified for exceeding its budget.
    /// `elapsed_ms` is an exact measurement, and the remedy is cost, not interruption.
    CompletedOverBudget {
        elapsed_ms: u64,
        budget_ms: u64,
        kind: BudgetKind,
    },
    /// A host-tool program could not be resolved to an existing executable path.
    /// Typed at the witness boundary so downstream classifiers do not substring-match
    /// `Display` prose from `InterpError::HostToolUnresolved`.
    HostToolUnresolved {
        name: String,
        probed: Vec<String>,
    },
    /// THE ROUTE HAD NO ARM. The claim reached a host effect that its EXECUTION ROUTE cannot
    /// realize, so it never reached its subject and produced no verdict.
    ///
    /// Typed here for exactly the reason `TimedOut` is (see its comment above): the same event
    /// used to arrive as `RuntimeError` carrying `InterpError`'s prose, so any consumer
    /// partitioning on the outcome saw a missing route as an ordinary failure on the subject.
    /// Those are different facts with different remedies — a failure says the witness is wrong,
    /// a route gap says the witness was never given a way to run — and the required floor's
    /// answer to the ambiguity was to decline the whole live-tree population rather than
    /// execute it.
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
    /// THE HOST UNWOUND. Not a `RuntimeError`: that arm carries an `InterpError` the evaluator
    /// RAISED and this runner CAUGHT, a value held in hand. A panic is the evaluator failing to
    /// produce any value at all, and until this arm existed the runner had nowhere to put it.
    ///
    /// MEASURED 2026-08-26, by injecting a panic into witness evaluation and running one claim
    /// through `claim_batch`: the process aborted with exit 101, the identity produced no verdict
    /// and no terminal row, and the terminal ledger, the expected-red roster join and the
    /// disposition TSV — all written after the fold — were never written. The line stopped, so
    /// this was never a fail-open; what it was is a terminal the artifact could not describe.
    ///
    /// The control arm of the same measurement is why this is a NEW arm and not a widened one: a
    /// panic injected INSIDE `compile_dag_diagnostic_census`'s `catch_unwind` was caught there,
    /// returned `CompileDiagnosticCensus::NotRunnable`, mapped to `-1` by its `.dag` consumer and
    /// FAILED the witness at exit 1. Could-not-measure already had a home; could-not-run did not.
    Panicked {
        payload: String,
        payload_kind: PanicPayloadKind,
    },
    /// PLANNED, AND THE FOLD NEVER REACHED IT, because a sibling claim's unwind stopped the line.
    ///
    /// A third state beside "ran" and "the floor declined it at admission", and it exists so that
    /// a stopped fold publishes a ledger over its PLANNED population rather than over the prefix
    /// that ran. Without it, `stopped at claim 400 of 10439` and `10039 rows quietly missing`
    /// are the same artifact. `halted_by` is the identity whose panic stopped the line, carried on
    /// every consequence so the ledger names the cause beside each of them.
    ///
    /// This outcome is never produced by evaluation — no claim ever returns it — so it carries no
    /// receipt and is not counted as an execution. It is a terminal row and nothing else.
    NotAttempted {
        halted_by: String,
    },
    /// THE CLAIM RETURNED `ProcessExit::ExitFailure` — the wet-gate convention's refusal, with
    /// the reason its `.dag` author attached to it.
    ///
    /// This event used to be folded into `Fail`: `run_claim` matched
    /// `ExitClass::Failure { .. } => ClaimOutcome::Fail` and destroyed the `reason`
    /// `classify_exit` had just extracted — the typed value was in hand and discarded at the
    /// seam, the same defect class the `RuntimeError` comment above documents. A gate refusal
    /// then surfaced as bare `FAIL`, and `gunbc.instruments.emit_host_gate` carried a whole shell-out
    /// narration scaffold (`emit_host_verdict_narration_scaffold`) whose only job was to print
    /// the per-smoke verdict line the claim path had thrown away (receipt: the 2026-07-13 srv3
    /// reprovisioning reds — five runs of forensics to name the failing toolchain).
    /// `std.process exit_ok`'s comment names the narration scaffold and the Bool-typed claim
    /// surface "two consequences of one gap".
    ///
    /// `Fail` stays what it was: a claim that answered `Bool(false)`. This arm is a claim that
    /// returned a TYPED refusal — a verdict-bearing answer whose reason is data, so every
    /// consumer renders the reason instead of guessing it back. The disposition vocabulary is
    /// unchanged (this reads back to `Failed`/`KnownRedHeld` exactly as `Fail` does); what
    /// becomes newly representable is the refusal reason itself, at the executor surface and in
    /// the terminal ledger's detail field.
    ExitFailure {
        code: i32,
        reason: Option<String>,
    },
}

/// WHY THE RUNNER COULD NOT COMPILE A FIXTURE ROW. A CLOSED set, for the reason every other closed
/// outcome cause at this seam is closed (see `ClaimOutcome::RuntimeError`'s note on the `WitnessRuntimeCause`
/// it gained): the route knows which of these happened at the site it happened, and prose built at
/// the site and re-guessed downstream is one fact in two representations, the second a guess.
///
/// Every arm is the RUNNER's failure. None of them is a claim that failed: the claims in this
/// population fail by their expectation not being met, which is `ClaimOutcome::Fail`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureCheckRefusal {
    /// THE ROW IS NOT A ROW. A `CompileFixtureRow` whose shape the route cannot read -- a field
    /// absent, a field of the wrong shape, an arm the route does not realize, or a row with no
    /// check at all (a claim with no subject). `detail` names the declaration and what is wrong.
    RowMalformed { decl: String, detail: String },
    /// THE MANIFEST HAS MORE THAN ONE MODULE. Layer 1 of
    /// gunbc.plans.interpreter_back_doors compiles single-module fixtures; the row family already
    /// carries a list because layer 2
    /// (`diagnostic-census-fixtures-are-compiled-by-the-test-runner`) moves the multi-module
    /// instruments onto these same rows. Refusing the wider shape by name is what keeps a partial
    /// compile of a multi-module subject from being reported as a decision about it.
    ManifestNotSingleModule { module_count: usize },
    /// THE FIXTURE'S BYTES DO NOT ENTER THE COMPILE AT THE SURFACE'S PATH. The fixture module is
    /// identified to the render selection by that path (`emit_host::fixture_render_selection`), so
    /// a row naming another one compiles a module the selection cannot find -- the harness refusing
    /// where the route can say which path was wrong.
    EntryPathNotTheFixturePath {
        entry: String,
        module_path: String,
        fixture_path: String,
    },
    /// A TREE-FILE FIXTURE'S FILE COULD NOT BE READ. The row kept the path and the runner reads the
    /// file, so a missing or unreadable file is the runner's failure to obtain the subject, not a
    /// compile that refused.
    FixtureFileUnreadable { read_from: String, cause: String },
    /// THE COMPILE WAS CLEAN AND DID NOT EMIT THE FILE THE EXPECTATION READS. The named path names
    /// no module of the compiled closure and no crate-level file, so there was nothing to compare;
    /// answering `false` would let a misspelled path pass as a discriminating red (the reasoning the
    /// deleted builtin's `FixtureRenderRefusal::ReadPathNotEmitted` arm recorded).
    ReadPathNotEmitted {
        read_path: String,
        emitted: Vec<String>,
    },
    /// THE FIXTURE COMPILE'S OWN HARNESS REFUSAL, carried through from
    /// `cli_run/emit_host.rs`'s `FixtureRenderRefusal` (an unresolvable closure, no fixture module
    /// in it). Its text is the harness's own, quoted rather than re-derived.
    CompileRefused { cause: String },
    /// THE CENSUS COULD NOT BE TAKEN. `cli_run::compile_dag_diagnostic_census` answers
    /// `CompileDiagnosticCensus::NotRunnable` when the nested compile could not run (its own harness
    /// refusal, or a panic caught at the fold's boundary). A census row read as a clean histogram in
    /// that state would be could-not-measure wearing the subject's verdict -- the fail-closed absorbing
    /// fallback this whole route exists to refuse -- so the arm is the runner's, named apart from
    /// `CompileRefused` (which is the measure-off render path's refusal) because it is a DIFFERENT
    /// compile's failure and its text is the census fold's own.
    CensusNotRunnable { cause: String },
    /// ONE SIDE OF A CENSUS PAIR COULD NOT BE TAKEN. `run_census_pair_check` compiles both `source_a`
    /// and `source_b` with the census fold; if either returns `NotRunnable`, the relation cannot be
    /// decided -- there is no operand to compare the other against. `side` names which (`"a"` is the
    /// row's own module, `"b"` the expectation's second source) so the reader knows which compile to
    /// fix. A relation read as equal, or as differing by the named key, when one side never answered
    /// would be could-not-measure wearing the subject's verdict -- the pair arm's red control.
    CensusPairNotRunnable { side: String, cause: String },
    /// A MULTI-MODULE CENSUS MANIFEST whose a module's bytes come from a tree file. The multi-module
    /// census arm reads inline module bodies through the host realization; a tree-file-sourced module
    /// in a multi-module manifest is not yet read, so the harness refuses by name rather than compile
    /// a manifest with a missing member. Single-module tree-file fixtures are unaffected.
    MultiModuleTreeFileUnsupported { read_from: String },
    /// A HERMETIC MANIFEST ASKED FOR AN ARM THE HOST REALIZATION DOES NOT REALIZE. The host fold
    /// carries the census, the emission facts, the emitted `(path, content)` list and the resolved
    /// registry projection, so the census, positive-control, module-count, hermetic-text and
    /// projection arms are all realized over it from the ONE compile. The arms the host realization
    /// cannot answer — a rendered-path `Refusal`/`UnnamedRefusal` (which need the single-module render
    /// selection) and a `CensusPair` (a second source compiled by the measure-armed fold) — are refused
    /// by name, so a partial host compile is never reported as a decision about the wider subject.
    /// `arm` names the expectation that cannot be realized over a manifest.
    ManifestArmUnsupported { module_count: usize, arm: String },
    /// A POSITIVE EMISSION CONTROL OVER THE MEASURE-ARMED SINGLE FOLD. That fold is armed for
    /// measurement and renders NOTHING, so it has no emitted-file list and no module count to check:
    /// a completed/emitted/module-count control over it could only be answered by rendering, which is
    /// the hermetic fold's job. Refused by name rather than answered with the census's empty render,
    /// which would make "emitted nothing" read as "emitted the expected nothing".
    PositiveControlNotHermetic,
    /// THE PROJECTED DECLARATION THE CHECK NAMES DOES NOT EXIST in the compile's resolved registry.
    /// The named `(owner_module, declaration_name)` matched nothing, so there was no signature to
    /// compare parameter names against; answering `did-not-hold` would let a misspelled owner or
    /// declaration pass as a discriminating red — the same rule that makes an unemitted read path a
    /// refusal (`ReadPathNotEmitted`) rather than a false. This is the harness's fault (it named a
    /// subject the closure does not contain), not the compiler's (the projection never produced it).
    ProjectionDeclarationAbsent {
        owner_module: String,
        declaration_name: String,
    },
}

impl FixtureCheckRefusal {
    /// THE CLOSED TOKEN for this refusal, the `cause=` on the route's line. A stable name per arm,
    /// never a slice of prose: a classifier keyed on prose reclassifies when the text is reworded.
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

/// Test-only: drop the process-shared index slots so the NEXT compile in this process is COLD.
///
/// This exists so `cached == cold` can be asserted by EXECUTION rather than by reading the cache
/// keys. Without it the two arms of the oracle cannot be distinguished from inside one process:
/// the second compile is a hit by construction, so a test that ran both arms warm would compare a
/// value with itself and be green whatever the cache served -- the change-detector shape gunbc.design_argument::fail_closed
/// rejects. Clearing the slot makes the cold arm genuinely re-derive from disk.
#[cfg(test)]
pub(crate) fn reset_process_shared_index_for_test() {
    PROCESS_RESOLVE_INDEX.with(|s| {
        *s.borrow_mut() = Default::default();
    });
}

pub struct MultiEntryIndex {
    /// Opaque identity of THIS index, minted at construction (see `next_index_generation`).
    generation: u64,
    source_files: ModuleSourceIndex,
    module_graph_facts: ModuleGraphFactsLive,
    /// Memo of the ONE demanded-edge index this index built
    /// (`build_both_closure_edge_index`). The whole-pool fill that used to answer
    /// every row (`whole_pool_closure_edge_index`) was the census's, and is retired
    /// with it: a claim run now asks for the edges its entry demanded, never for every row.
    both_closure_edges: RefCell<Option<BothClosureEdgeIndex>>,
    #[cfg(test)]
    import_expansions: Cell<usize>,
    /// The pool's declared module paths, as the set `parsed_bare_candidates` hands the reference
    /// walk so a chain whose prefix is a module path is read as a path, not a bare head. Derived
    /// once from `source_files`, which is fixed for the index's life.
    pool_module_names: std::cell::OnceCell<Rc<HashSet<String>>>,
    /// Workspace-relative and as-indexed path → source, over `source_files`. Derived once, for
    /// the same reason as `pool_module_names`: every closure walk looks pulled paths up in it.
    pool_path_lookup: std::cell::OnceCell<Rc<HashMap<String, Rc<v1_compiler_compile::SourceFile>>>>,
    /// Demand acquisition has already parsed these files in the batch's shared symbol namespace.
    acquired_syntax: provider_acquire::ParsedSources,
    /// Full parses performed while deriving reference rows. An acquired index reuses its syntax.
    reference_reading_parses: Cell<usize>,
    /// Each demanded file's full-parse reference reading (`parsed_file_references_of`), refusals
    /// included, keyed by workspace-relative path. Both halves of a file's closure row -- its
    /// module-path references and its bare references -- and its bare-reference admission read
    /// this one value; the file's bytes and the pool's module names are fixed for the index's life.
    parsed_references:
        RefCell<HashMap<String, Result<Rc<entry_resolve::ParsedFileReferences>, String>>>,
}

#[track_caller]
pub fn build_multi_entry_index(source_roots: &[String]) -> MultiEntryIndex {
    #[cfg(test)]
    yield_live_pool_before_building_another();
    // Infallible CLI-boundary consumer: `try_build_module_index` returns the located refusal,
    // and only `refuse_module_index_build` chooses exit 1. `new_multi_entry_index_shell` is
    // called directly from this `#[track_caller]` frame so the construction record keeps the
    // original caller's location.
    new_multi_entry_index_shell(
        try_build_module_index(source_roots)
            .unwrap_or_else(|refusal| refuse_module_index_build(&refusal)),
        source_roots,
    )
}

#[cfg(any(test, feature = "test_hooks"))]
/// Primary-precedence `MultiEntryIndex` — the index shape behind
/// `--dependency-pool-index primary-precedence` (root[0] wins, later roots
/// fill only absent modules). It exists so every cold loader runs the SAME
/// both-closure fixpoint (`extend_sources_to_both_closure_fixpoint` requires the
/// `MultiEntryIndex` for its pool reference pass), dissolving the gunbc.design_argument::single_authority
/// closure-authority fork the two loaders' doc-comments each falsely claimed to be single.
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

/// The corpus-scale differential receipt for the heads reading.
///
/// `divergent` is the population that must be empty for the heads reading to be a reading
/// of the same grammar rather than a second, weaker parser. `narrowed` is NOT a defect and
/// is reported separately on purpose: it is the declared, bounded scope narrowing — a body
/// the full reading refuses on grammar and the heads reading never hands to the expression
/// grammar at all. gunbc.design_argument::fail_closed requires a degradation to be COUNTED rather than absorbed, so
/// it gets its own row instead of being folded into either the pass or the failure count.
/// `regressed` is its mirror and must also be empty: the heads reading may never refuse
/// something the full reading accepts.
pub struct HeadsReadingDifferential {
    pub modules_compared: usize,
    pub divergent: Vec<String>,
    pub narrowed: Vec<String>,
    pub regressed: Vec<String>,
    pub both_refused: Vec<String>,
    /// Modules whose two readings differ ONLY in occurrence identities. Not a disagreement about
    /// the grammar: an occurrence id is minted in allocation order within one source graph
    /// (`std.occurrence_identity`), and the heads reading builds no body, so it mints fewer ids
    /// and every later declaration's id shifts. `divergent` compares the readings modulo that
    /// field; this population keeps the drift COUNTED rather than silently absorbed, so a consumer
    /// that ever starts joining a census node's id to a full-reading id has a number to read.
    pub occurrence_identity_only: Vec<String>,
    /// Modules both readings accept whose DECLARATION NAMES differ (the population the pool
    /// name census reads), each with the names only one reading carries. Narrower than
    /// `divergent`, which compares whole stripped nodes: a reading can differ in a field no
    /// name census consumes and still agree here, and the converse is the defect this row
    /// exists to show -- a declaration one reading silently loses.
    pub declaration_names_divergent: Vec<String>,
    /// Wall spent in the FULL reading, summed over every module, and the same for the
    /// heads reading. Both are taken in ONE process, on ONE machine, over the SAME module
    /// list, alternating per module — so the ratio compares two READINGS, not two builds,
    /// two hosts, or two corpus states. A before/after figure from two separately-built
    /// binaries would have to argue all three of those away; this one has nothing to argue
    /// away.
    pub full_reading_nanos: u128,
    pub heads_reading_nanos: u128,
}

impl HeadsReadingDifferential {
    pub fn holds(&self) -> bool {
        self.divergent.is_empty() && self.regressed.is_empty()
    }
}

/// A node's serialized form with every `occurrence_identity` removed, at every depth -- the
/// comparison `heads_reading_differential` makes between two readings. Taken over the serialized
/// form rather than a hand-written walk so no node-bearing field (`inferred`, `match_pattern`,
/// `expr_data`, ...) can be missed and later compared with its ids still in it. A node that fails
/// to serialize is a refusal of the comparison, not an equality.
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

/// Read every indexed module both ways and classify. Deterministic (sorted paths).
pub fn heads_reading_differential(source_roots: &[String]) -> HeadsReadingDifferential {
    let index = build_multi_entry_index(source_roots);
    let table = seed_kernel_intern_names(empty_intern_table());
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
            census_heads_both_readings(&table, &source);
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

fn format_error_node(
    d: &Rc<ErrorNode>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> String {
    let span = diagnostic_to_span(d.diagnostic.clone());
    let start = Rc::new(crate::v1_std_core::SourceSpan {
        file: span.file.clone(),
        start: span.start,
        end: span.start,
    });
    let loc = crate::v1_std_core::render_span_location(start, source_indices.clone());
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

#[cfg(test)]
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

#[cfg(test)]
fn witness_bazel_target_label(subject: &str, function: &str) -> String {
    format!("//{}:{}", witness_claim_package_path(subject), function)
}

/// Mirror of `gunbc.observation_ci_render CiWitnessVerdict`. Arms correspond one-for-one to
/// `ClaimOutcome`, plus `KnownRed`, which the outcome alone cannot express because enrollment is
/// a fact about the roster rather than about the run.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum CiWitnessVerdict {
    Passed,
    Failed,
    NotBool,
    /// Carries the cause as a PAYLOAD rather than beside the verdict, so "a PASSED row with a
    /// cause" and "an ERROR row without one" have no spelling (gunbc.design_argument::guarantee_ladder: structurally
    /// impossible, not merely checked).
    RuntimeError(WitnessRuntimeCause),
    BudgetRefused,
    /// THE CLAIM PASSED AND WAS THEN RECLASSIFIED ON COST. Distinct from `BudgetRefused`
    /// because it reached a verdict: the remedy is to pay the cost down, not to find out what
    /// the claim would have answered.
    PassedOverBudget,
    HostToolUnresolved,
    KnownRed,
    /// THE CLAIM NEVER REACHED ITS SUBJECT. Mirrors `WitnessRouteGap`. Distinct from every
    /// other arm here because the others all describe something the claim DID — it answered,
    /// it errored, it was refused a budget. This one describes a claim that produced no
    /// verdict at all, so rendering it as `FAILED` would assert a verdict that was never
    /// reached, and rendering it as `KNOWN-RED` would assert an agreed failure it never made.
    RouteGap,
    /// THE HOST UNWOUND UNDER THIS ROW. Its own token because every other arm here describes
    /// something the claim did, including `RouteGap`'s "produced no verdict" — which is a
    /// refusal the route DECIDED to return. An unwind decided nothing, and it is the row that
    /// stops the fold, so the console must not render it as any of the others.
    Panicked,
    /// PLANNED, NEVER ATTEMPTED, because a sibling row unwound. Never streamed to the console —
    /// these rows are minted after the fold — but the vocabulary is total over `ClaimOutcome`,
    /// so it has a token rather than a hole.
    NotAttempted,
}

impl CiWitnessVerdict {
    /// Mirror of `ci_witness_outcome_token`.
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

    #[cfg(test)]
    /// The projection the console needs, at the ONE site that knows both facts. `enrolled` is
    /// roster membership in `v2.workflow.floor_expected_red`; it dominates the outcome arm only
    /// for NON-passing outcomes, because an enrolled row that PASSES is the roster's own
    /// stale-quarantine signal and must not be dressed as expected.
    /// ENROLLMENT ALONE DOES NOT DECIDE THIS, and the correction is worth stating because the
    /// first version of this function got it wrong in a way that only the console could show.
    ///
    /// That version matched `_ if enrolled => KnownRed` above every failing arm, so an enrolled
    /// row that was INTERRUPTED at a budget, or whose host tool could not be resolved, printed
    /// KNOWN-RED — reading as owned semantic debt when neither is a semantic verdict at all. A
    /// budget interruption is a lower bound on cost and decides nothing about the subject; an
    /// unresolved host tool is an infra gap whose remedy is provisioning, not witness cost.
    /// Enrollment cannot hold a claim that was never decided.
    ///
    /// The counting side refuses that absorption — `expected_red_arm` gives `BudgetRefused`,
    /// `HostToolUnresolved`, `RuntimeErrored` and `ObservationUnreadable` their own arms rather
    /// than folding them into `Held`. So the bug was not a missing rule; it was a SECOND,
    /// coarser copy of a join this file already performs correctly (gunbc.design_argument::single_authority). This now
    /// derives from that one authority:
    ///
    /// THIS SENTENCE WAS FALSE FOR THE TWO ARMS ADDED LAST, and is corrected here rather than
    /// quietly widened. The original repair split out budget interruption and unresolved host
    /// tools, then described itself as having refused the absorption GENERALLY, while
    /// `expected_red_arm` still read `Fail | NotBool | RuntimeError => Held`. Two of four
    /// non-verdict outcomes stayed folded, and the comment claiming otherwise is the reason
    /// nobody looked again — an unexecuted claim standing where an executed one appeared to be.
    /// It was found by a cross-derivation check refusing a real run, not by review.
    /// only `Held` — enrolled AND semantically failed — renders as KNOWN-RED, and every other
    /// arm falls through to the outcome's own token, so the console says what the ledger says.
    ///
    /// `enrolled` states whether the identity is on the expected-red roster. Passing `false`
    /// where the roster is genuinely not in scope is a statement of that fact, not a default.
    pub fn from_outcome(outcome: &ClaimOutcome, enrolled: bool) -> Self {
        if enrolled && matches!(expected_red_arm(outcome), ExpectedRedArm::Held) {
            return CiWitnessVerdict::KnownRed;
        }
        match outcome {
            ClaimOutcome::Pass => CiWitnessVerdict::Passed,
            ClaimOutcome::Fail => CiWitnessVerdict::Failed,
            // A TYPED REFUSAL IS A SEMANTIC VERDICT. The gate answered — its answer is
            // "refused", and the reason travels on the outcome for the renderer that carries
            // one. Not a route gap, not a refusal-before-verdict: the claim reached its
            // subject and the subject said no.
            ClaimOutcome::ExitFailure { .. } => CiWitnessVerdict::Failed,
            ClaimOutcome::NotBool { .. } => CiWitnessVerdict::NotBool,
            ClaimOutcome::RuntimeError { cause, .. } => CiWitnessVerdict::RuntimeError(*cause),
            // SITE 1 OF THE FIVE THAT DROPPED THE AXIS. `BudgetRefused` is true only of the
            // interrupted arm; a completed-over-budget row REACHED ITS VERDICT and was refused
            // nothing, so reporting it as a refusal erased the verdict it had already produced.
            ClaimOutcome::BudgetInterrupted { .. } => CiWitnessVerdict::BudgetRefused,
            ClaimOutcome::CompletedOverBudget { .. } => CiWitnessVerdict::PassedOverBudget,
            ClaimOutcome::HostToolUnresolved { .. } => CiWitnessVerdict::HostToolUnresolved,
            // NOT `Failed`, and NOT `KnownRed` even when enrolled: the roster this identity is
            // enrolled on is the ROUTE-GAP roster, not the expected-red one, and the row above
            // only short-circuits on `ExpectedRedArm::Held`.
            ClaimOutcome::HostEffectRefused { .. } => CiWitnessVerdict::RouteGap,
            // A ROUTE GAP, NOT A FAILED CLAIM, for the reason `HostEffectRefused` above is one:
            // the runner never obtained a compile to compare, so there is no verdict about the
            // subject to report. `Failed` here would let an expected-red enrollment agree with a
            // broken harness -- which is the red control this item exists to make unreachable.
            ClaimOutcome::FixtureCheckRefused { .. } => CiWitnessVerdict::RouteGap,
            ClaimOutcome::CacheNamespaceUnobserved { .. } => CiWitnessVerdict::RouteGap,
            // ENROLLMENT CANNOT DRESS THESE AS KNOWN-RED EITHER: the short-circuit above fires
            // only on `ExpectedRedArm::Held`, and neither of these reaches that arm.
            ClaimOutcome::Panicked { .. } => CiWitnessVerdict::Panicked,
            ClaimOutcome::NotAttempted { .. } => CiWitnessVerdict::NotAttempted,
        }
    }
}

#[cfg(test)]
pub fn render_witness_claim_result_text_mirror(
    subject: &str,
    function: &str,
    wall_nanos: u128,
    verdict: CiWitnessVerdict,
) -> String {
    use std::fmt::Write;
    let mut line = witness_bazel_target_label(subject, function);
    // The wire column counts bytes, including for non-ASCII labels.
    line.extend(std::iter::repeat_n(
        ' ',
        WITNESS_CLAIM_COLUMN_WIDTH.saturating_sub(line.len()),
    ));
    write!(
        line,
        "{} in {}",
        verdict.token(),
        crate::v1_rt::obs_human_elapsed(wall_nanos)
    )
    .expect("writing to a String");
    if let CiWitnessVerdict::RuntimeError(cause) = verdict {
        line.push_str(" cause=");
        line.push_str(cause.token());
    }
    line
}

#[cfg(test)]
/// Mirror of `gunbc.observation_ci_render` `ci_witness_runtime_error_detail_text`: the line that
/// LOCATES a runtime-error row. The ERROR row keeps its bytes and its `cause=` key; this line
/// repeats the target label and carries `raised_in=` (innermost declaration being evaluated),
/// `call_path=` (out to the claim) and `message=` (last, newlines escaped). Each frame is the
/// declaration's own span, not the raise site's: most interpreter error arms have no position.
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

    // THE DISCRIMINATING CONTROL. One program, two claims, the same throw raised in two different
    // declarations: `raised_in` must name the declaration that was running at the raise, and the
    // call path must run out to the claim. A renderer or recorder that named the claim, the first
    // declaration in the module, or a constant would fail one of the two.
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

    // A HOST WRITE FAILURE IS A TYPED IO REFUSAL CARRYING ITS PATH, never a TypeError. A directory
    // standing where `Cargo.toml` should be written makes the host refuse the write on every
    // platform and as every user (a permission-denied control would pass vacuously as root).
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

    // A HOST READ FAILURE IS THE SAME TYPED REFUSAL. A directory standing where the Cargo
    // configuration file is probed makes the read fail with something other than NotFound (which
    // is the ordinary absent-config case and is not an error).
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

    // Byte-equal to `test.claim.observation_ci_render_witness`
    // `w_runtime_error_detail_names_the_raising_declaration`: the mirror and its authority agree.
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

    // THE ERROR ROW ITSELF IS BYTE-STABLE: the location rides on its own line, so the row a reader
    // already greps (`cause=` keyed, trailing) is unchanged, and non-error rows are untouched.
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

/// THE ROOTS THE PARSE SWEEP WALKS — one authority for the standalone bin and for the
/// composed `--required-ci` phase, so the cheapest local check and the required run cannot
/// disagree about what they cover.
///
/// WHY IT IS NOT `src/v1` ALONE ANY MORE. The sweep was authored for the seed and swept
/// `src/v1` only, while the two roots that actually carry authored `.dag` — `dag` and
/// `src/v2`, 3831 files against the seed's 56 — were reached by nothing cheaper than the
/// required floor. Parse-grain defects there (the gunbc.design_argument::source_annotations annotation-grain refusals above all)
/// were therefore invisible locally and surfaced as a floor REFUSAL DURING STRICT
/// PREPARATION, where no witness executes at all, so one misplaced `//` reported as the whole
/// corpus saying nothing. Three lanes hit that in one night.
///
/// WHAT THIS IS NOT. Widening the sweep is not widening the FLOOR's source roots, which
/// `gunbc.ci.ci_layer_roots` `v1_dead_witness_tree_triage_receipt_remainder` rules out and whose
/// stated blocker is NAME RESOLUTION: `src/v1` and `src/v2` collide on twelve last segments,
/// so a shared pool re-binds bare cross-module references. This walk resolves nothing — it
/// tokenizes and parses each file in isolation, with a fresh empty table per file — so no
/// module of one root is ever visible to another and that objection cannot reach it.
// The required runtime producer also participates in declaration/citation integrity.
// This parse-only enrollment does not add it to the v1 stage0 regeneration sweep.
pub const DAG_PARSE_SWEEP_ROOTS: [&str; 4] =
    ["src/v1", "dag", "src/v2", "test/primitive_runtime_body"];

/// The `.dag` parse sweep, as a callable phase rather than a separate binary.
///
/// WHY IT MOVED HERE. It was a `main()` in `bin/v1_src_dag_parse.rs`, reached only by its own
/// GitHub Actions step. That made the ORDER of the CI checks a fact about a YAML file: a step
/// list, `if:` guards referring to other steps' outcomes, and one process per check. This
/// function is the same walk with its result returned instead of exited, so the composed
/// `--required-ci` run can hold it beside the regen and floor phases in one process. The bin
/// remains as a thin caller, because running the parse sweep alone is a real local action.
///
/// RECURSIVE, and the non-recursive predecessor is why the walk looks like this: `read_dir`
/// on a root sees the top-level modules and nothing below them, so a walk that finds no
/// files in a directory it never opened is indistinguishable from a clean one.
///
/// What one sweep produced: the parse-clean count, and the per-module declaration index
/// built from the SAME parse trees rather than by a second walk.
///
/// The index rides here rather than being derived by its own corpus pass because that is
/// the entire point of DESIGN's two next-rung triggers: the modules are parsed anyway, so
/// one module's facts come from one module's source, at the moment it is read.
pub struct DagParseSweep {
    pub parse_clean: usize,
    pub index: declaration_index::DeclarationIndex,
}

/// Returns the sweep result, or every error found — never a partial success.
pub fn run_dag_parse_sweep(workspace: &Path, roots: &[&str]) -> Result<DagParseSweep, Vec<String>> {
    use std::sync::atomic::{AtomicUsize, Ordering};
    use std::sync::{Arc, Mutex};

    // AN EMPTY ROSTER REFUSES, for the same reason an empty walk does below: a sweep with
    // nothing to sweep reports clean while covering nothing.
    if roots.is_empty() {
        return Err(vec!["parse sweep called with no roots".to_string()]);
    }
    let mut dag_paths: Vec<derived_row_roster::AcquiredDag> = Vec::new();
    // PER-ROOT, so the empty-walk refusal below is per root: one root going missing must not
    // be absorbed by another root's files (the empty-observation narrow, gunbc.design_argument::fail_closed).
    for root in roots {
        let root_dir = workspace.join(root);
        let before = dag_paths.len();
        let mut stack: Vec<std::path::PathBuf> = vec![root_dir.clone()];
        while let Some(dir) = stack.pop() {
            // This directory's `.dag` files are admitted as one listing after the walk of its
            // entries, so a ledger row directory contributes its derived roster IN MEMORY and the
            // required-CI index contains the module the parse join reads -- with nothing written
            // under the root.
            let mut here: Vec<std::path::PathBuf> = Vec::new();
            let read_dir = match std::fs::read_dir(&dir) {
                Ok(d) => d,
                Err(e) => return Err(vec![format!("read_dir {}: {e}", dir.display())]),
            };
            // ONE DELIBERATE DIFFERENCE FROM THE BIN THIS CAME FROM: it used `read_dir.flatten()`,
            // which silently DISCARDS an entry that cannot be read, so an unreadable directory
            // entry made the walk quietly smaller and a walk that never saw a file is
            // indistinguishable from a file that parsed. The error is propagated instead.
            for entry in read_dir {
                let entry = match entry {
                    Ok(entry) => entry,
                    Err(e) => {
                        return Err(vec![format!("read_dir entry in {}: {e}", dir.display())])
                    }
                };
                let path = entry.path();
                if path.is_dir() {
                    // `target/` under a nested Cargo.toml is build output, never authored source.
                    if path.file_name().map(|n| n == "target").unwrap_or(false) {
                        continue;
                    }
                    // `tests/fixtures/` holds deliberately partial or malformed inputs authored FOR
                    // the parser's own tests -- a fixture that fails to parse is the fixture doing
                    // its job, not a defect. The existing corpus discovery in `compiler_tests`
                    // excludes them on the same grounds.
                    //
                    // THIS EXCLUSION WAS DROPPED WHEN THE WALK MOVED HERE FROM THE BIN, and the
                    // consolidation's first local run reported `fact_cardinality_split_brace.dag:
                    // expected keyword 'module', found keyword 'data'` as a parse FAILURE. That
                    // file is a headerless fragment under `tests/fixtures/` and it is on main,
                    // where the parse step is green -- so the "finding" was the extraction having
                    // silently widened its own subject, not a defect in the tree.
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

        // AN EMPTY WALK REFUSES, PER ROOT. Zero files found is not zero errors — it is the
        // walk failing to reach its subject, and reporting it as clean is the
        // empty-observation narrow.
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
    // THE INDEX IS BUILT BY INSERTION FROM THIS WALK, never by a walk of its own.
    let records: Arc<Mutex<Vec<declaration_index::ModuleDeclarationRecord>>> =
        Arc::new(Mutex::new(Vec::new()));

    // Each file gets its own `Rc<HashMap>` — no shared parse state — so parsing is
    // embarrassingly parallel. Thread panics propagate via scope (fail-closed).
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
                // ONE FILE THROUGH THE REVISION-DECLARATION READER: tokenize, parse in an
                // occurrence scope, then declaration records from the modules and occurrence
                // transport. It does not bind annotations (the compile frontend does that) and
                // nothing resolves across files. The head grammar is named here because this
                // reader has no defaulting wrapper.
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
                // The frontend returns the index for this file even on a parse error.
                // Looking up a foreign span still misses because the key is the source path.
                let source_indices = Rc::new(
                    fill.newline_indices
                        .iter()
                        .map(|index| (index.file.clone(), index.clone()))
                        .collect::<im::HashMap<_, _>>(),
                );
                if fill.diagnostics.is_empty() {
                    count.fetch_add(1, Ordering::Relaxed);
                    // ONE RECORD PER MODULE, FROM THE PARSE THAT JUST RAN. Only a
                    // parse-clean file contributes: a file whose tree did not parse has
                    // already stopped the line above, and deriving declarations from a
                    // failed parse would report a module's surface as smaller than it is.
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
                    // ParsedRevisionDeclarations carries indices but no tokens.
                    // Lex once for all diagnostics so the renderer can distinguish
                    // a trivia-only file from a genuine position at offset zero.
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
    // Sorted by module path first, so a duplicate declaration names the same pair of
    // files whatever order the threads finished in — a refusal that moves between runs
    // is a refusal nobody can act on.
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

pub struct WholeTreeStrictSources {
    pub sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    pub modules_resolved: usize,
    pub modules_excluded: usize,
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

/// THE PRODUCTION PANIC CLASSIFIER. `catch_unwind` hands back a `Box<dyn Any + Send>`; the payload
/// KIND is decided on the Box's CONTENTS, not the Box itself. Passing `&payload` would coerce to
/// `&dyn Any` pointing AT THE BOX, whose concrete type is neither `&str` nor `String`, so every
/// string panic would be mislabelled `non_string_payload` with the placeholder text (the pre-existing
/// defect this closes). `payload.as_ref()` dereferences to the contained `dyn Any`, so the downcasts
/// see the real payload. `run_claim_evaluation` maps the caught Box through THIS function; the control
/// feeds a real `catch_unwind` Box through the same function.
pub(crate) fn classify_claim_panic(
    payload: Box<dyn std::any::Any + Send>,
) -> (String, PanicPayloadKind) {
    panic_payload_text(payload.as_ref())
}

#[cfg(test)]
mod panic_payload_kind_tests {
    use super::*;

    /// THE PRODUCER, through the production catch. Real panics run through `catch_unwind` and the
    /// caught `Box<dyn Any + Send>` is fed to the SAME function the route uses (`classify_claim_panic`),
    /// NOT the `panic_payload_text` helper directly -- so the bug where the catch classified the Box
    /// rather than its contents (every string panic becoming `non_string_payload`) is caught HERE, at
    /// the seam production actually uses. A `&'static str` and a `String` keep their text and give
    /// `string_payload`; `panic_any(42u32)` gives `non_string_payload`. A real floor claim crashes this
    /// way, so the label is a machine `cause=` key, not a cosmetic one.
    #[test]
    fn the_panic_catch_labels_each_payload_by_its_real_kind() {
        // Silence the default panic hook so the intentional panics do not spam test stderr.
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

        // `&'static str`: the string arm, its text preserved -- NOT mislabelled non-string.
        let (text, kind) = classify_claim_panic(caught_str.expect_err("&'static str must unwind"));
        assert_eq!(kind, PanicPayloadKind::StringPayload);
        assert_eq!(
            text, "a borrowed message",
            "the borrowed-str text is preserved"
        );
        assert_eq!(kind.token(), "string_payload");

        // `String`: the string arm, its text preserved.
        let (text, kind) = classify_claim_panic(caught_string.expect_err("String must unwind"));
        assert_eq!(kind, PanicPayloadKind::StringPayload);
        assert_eq!(text, "a real message", "the String text is preserved");
        assert_eq!(kind.token(), "string_payload");

        // A non-`String` payload: the absence of a string, placeholder text, `non_string_payload`.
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
    run_claim_at(ctx, function, function)
}

fn run_claim_at(
    ctx: &v1_interpreter::InterpContext,
    function: &str,
    designation: &str,
) -> ClaimOutcome {
    // ProcessExit is the wet-gate return convention (ExitSuccess => Pass, ExitFailure =>
    // ExitFailure carrying its typed reason). NotProcessExit stays NotBool — fail-closed
    // preserved for genuine type errors. Reuses pre-existing classify_exit.
    // A path left by an error some earlier evaluation absorbed must not be read as this one's.
    let _ = v1_interpreter::take_raise_path();
    let evaluated = match run_claim_evaluation(ctx, designation) {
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
        // A FIXTURE ROW IS COMPILED HERE, BY THE RUNNER. The claim is data
        // (`gunbc.instruments.multi_module_compile_fixture.CompileFixtureRow`); the branch is on
        // the value the claim already evaluated to, so the row is read once and the compile it
        // describes runs inside this claim's measured evaluation. Before this route the same
        // compile happened INSIDE one opaque host call the budget poll could not enter, which is
        // one of the reasons the row form is cheaper to reason about as well as more honest about
        // its subject (cli_run/fixture_row_route.rs, cli_run/emit_host.rs's header).
        //
        // THE UNWIND BOUNDARY STILL COVERS IT. This arm runs after `run_claim_evaluation`'s catch
        // has returned, so the boundary cannot reach the fixture compile from here; the route's
        // entry point catches around the whole row execution and hands the payload to
        // `classify_claim_panic`, returning the same `ClaimOutcome::Panicked` this function returns
        // above. One classifier, one outcome kind; the boundary stops the panicking row's remaining
        // checks and gives the identity its receipt -- `run_claims` itself continues with the
        // remaining claims (fixture_row_route.rs).
        Ok(other) if fixture_row_route::is_compile_fixture_row(ctx, &other) => {
            fixture_row_route::run_fixture_row_claim(ctx, function, &other)
        }
        Ok(other) => match classify_exit(&other, ctx) {
            ExitClass::Success => ClaimOutcome::Pass,
            // THE REASON SURVIVES THE SEAM. This arm used to read
            // `ExitClass::Failure { .. } => ClaimOutcome::Fail`, discarding the `reason`
            // `classify_exit` had just extracted — the typed value was in hand and destroyed
            // here, which is why `gunbc.instruments.emit_host_gate` once shelled its per-smoke verdict
            // line out to printf for the executor's shell narration (the claim path could not
            // carry it). `ClaimOutcome::ExitFailure` is the reason's carrier now.
            ExitClass::Failure { code, reason } => ClaimOutcome::ExitFailure { code, reason },
            ExitClass::NotProcessExit { type_name } => ClaimOutcome::NotBool { got: type_name },
        },
        // THE WITNESS BOUNDARY. The kernel raises the caller-agnostic
        // `EvaluationBudgetExceeded`; this is where the witness lane maps it into its own
        // refusal so its operator-ruling guidance (the 5s fast-lane rule, and the
        // relocating-the-file-does-not-discharge-it text) reaches the witness author. Mapping
        // here rather than in the kernel is what keeps a served HTTP route from receiving
        // witness guidance it cannot act on.
        // ONE EVENT, ONE VARIANT. A budget refusal reaches this seam two ways — the in-eval
        // stride poll raises it as an error, while the completion-side backstop produces
        // `TimedOut` directly — and until now the first arrived as a `RuntimeError` carrying
        // the refusal as prose. That is one fact in two representations, and it is not
        // cosmetic: any consumer partitioning on the outcome sees a budget refusal as an
        // ordinary runtime error, so a partition that means to treat the two apart cannot.
        // Mapping both raised forms onto `TimedOut` here makes the outcome vocabulary closed
        // over the event, so a total match is total in fact and not only in shape.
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
            // THE CLASSIFICATION HAPPENS HERE, where `other` is still a typed `InterpError`.
            // It is a projection of a value in hand, not a derivation: nothing is parsed,
            // matched or guessed, and there is no site downstream that could do this at all
            // once the `format!` has run.
            other => ClaimOutcome::RuntimeError {
                cause: WitnessRuntimeCause::of_interp_error(&other),
                message: format!("{other}"),
                raised_in: v1_interpreter::take_raise_path(),
            },
        },
    }
}

/// Completion-side budget enforcement: the cooperative deadline polls every 4096
/// eval_expr dispatches, so a witness whose time is spent in few dispatches (native
/// builtin-heavy) can finish over budget without ever hitting a poll. A Pass that
/// exceeded the budget converts to the same typed refusal here — the witness is over
/// the fast-lane classification either way, and silent green would fail open on the
/// operator eval-budget ruling (2026-08-17). The budget compared here is the caller's
/// armed `witness_eval_budget`/`witness_wall_budget`. THE REQUIRED-FLOOR CALLER ARMS
/// ONLY THE WALL ONE since 2026-09-12, from `required_floor_claim_wall_safety_limit_ms`;
/// it passes `None` for the CPU budget, because its claim ceiling is the eval-step
/// comparison against `claim_eval_step_budget_for_identity` and CPU is observed-only
/// for every claim. The fast lane still arms both. — the separate completed-cost line, `required_floor_claim_cost_line_ms`, is
/// diagnostic only and is judged above this function, once a claim has already reached a
/// verdict, and decides nothing about admission.
/// A Fail/RuntimeError stays itself: those are already loud, and
/// replacing a genuine finding with the budget message would discard it. `cpu_nanos` is
/// THREAD CPU time (not wall), matching the stride-poll metric — a witness whose wall time
/// was inflated by cold-I/O or governor time-slicing is not misclassified as over-budget.
/// WHICH ARM OF THE EXPECTED-RED PARTITION AN ENROLLED ROW LANDS IN.
///
/// A total function over the outcome, so the partition is a value the caller matches on rather
/// than three `continue`s whose exhaustiveness holds only by reading the loop. The three arms
/// are mutually exclusive by construction here; the caller's sum check then verifies that the
/// roster is covered exactly once.
#[derive(Debug, PartialEq, Eq)]
enum ExpectedRedArm {
    /// Enrolled and failed. Agreement.
    Held,
    /// Enrolled and passed. The debt was repaid and the roster is stale — reds the build.
    NowPassing,
    /// Enrolled and INTERRUPTED at a budget. NOT agreement: an interruption is a lower bound on
    /// cost, never a verdict, so the enrolled claim was never decided.
    ///
    /// CARRIES NOTHING, and it briefly carried the trigger. That payload was the right repair
    /// while the row's only interrupt fact WAS the trigger; now the row carries the whole
    /// `SafetyInterruptReading`, whose sole producer is `claim_terminality`, and a trigger
    /// travelling separately on this arm would be a second authority over one field of it —
    /// consolidated later at someone else's cost (gunbc.design_argument::single_authority). The caller reads the reading.
    BudgetRefused,
    /// Enrolled and THREW. Not agreement, for the reason the arm above is not: the enrolled
    /// claim was never decided, so there is no expected failure for the enrollment to hold.
    RuntimeErrored,
    /// Enrolled and ANSWERED WITH SOMETHING THAT IS NOT A VERDICT. Same reason again — a
    /// non-Bool observation is unreadable as agreement or disagreement.
    ObservationUnreadable,
    /// Enrolled and the HOST UNWOUND, or enrolled and never attempted because a sibling's
    /// unwind stopped the fold. Same reason as the three arms above, taken to its limit: there
    /// is no verdict, so there is nothing for the enrollment to hold.
    ///
    /// QUIET, NOT DEAD. The fold breaks on a panic BEFORE reaching the expected-red join, so
    /// nothing lands here today, and a not-attempted row is minted after the fold and never
    /// classified at all. It is an arm rather than an `unreachable!` because the mechanism that
    /// produces the outcome exists and only the ORDER of two blocks keeps it from arriving —
    /// a guard being quiet is not a guard being dead, and an `unreachable!` here would author a
    /// panic inside the path that exists to capture panics.
    Aborted,
    /// Enrolled, PASSED, and then reclassified because its exact cost exceeded the budget.
    ///
    /// This arm exists because the row is true on two axes at once and the other three arms
    /// each force a choice between them. Semantically the claim WAS decided and it passed, so
    /// the roster row is stale and must be removed. On cost it is over budget with an EXACT
    /// elapsed, so a real cost debt remains. Reporting it as `BudgetRefused` says the claim
    /// went undecided, which is false — that is "a budget outcome is never stale", the same
    /// absorption as "a budget outcome is always held" one arm over, and it hides precisely the
    /// signal the roster exists to surface: that the debt was repaid. Reporting it as
    /// `NowPassing` would drop the cost fact instead. So it reports BOTH, and the reader gets
    /// two remedies rather than whichever one the code happened to pick.
    ///
    /// Reachability is not incidental: `budget_completion_outcome` and its wall sibling rewrite
    /// only `ClaimOutcome::Pass`, so `CompletedOverBudget` cannot occur for a failing witness.
    /// The arm therefore means "passed, then reclassified on cost", not merely "completed".
    PassedOverBudget,
    /// Enrolled but the host tool chain could not resolve a required binary. NOT a budget
    /// refusal — no subject verdict, no cost lower bound, remedy is infra not witness cost.
    HostToolUnresolved,
    /// Enrolled, but the EXECUTION ROUTE it was given has no arm for a host effect it reached
    /// for. A sibling of `HostToolUnresolved`, not of `Held`: enrollment asserts an expected
    /// VERDICT, and a claim that never reached its subject produced none. Its remedy is a
    /// route (publish the mock case, author the `mock_response`, or supply a wet lane), never
    /// a change to the witness's assertion.
    HostEffectRefused,
}

#[cfg(test)]
/// The seam between the hand-Rust interpreter carrier and the `.dag`-modeled roster-join
/// carrier for the same closed ground. Total in both directions by construction — adding an
/// arm to either side fails to compile here rather than falling through to a default.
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

#[cfg(test)]
fn expected_red_arm(outcome: &ClaimOutcome) -> ExpectedRedArm {
    match outcome {
        ClaimOutcome::Pass => ExpectedRedArm::NowPassing,
        ClaimOutcome::BudgetInterrupted { .. } => ExpectedRedArm::BudgetRefused,
        ClaimOutcome::CompletedOverBudget { .. } => ExpectedRedArm::PassedOverBudget,
        ClaimOutcome::Fail => ExpectedRedArm::Held,
        // SAME ARM AS `Fail`, for the same reason: the enrollment predicts a failing verdict,
        // and a typed `ExitFailure` refusal IS a failing verdict — the subject said no and the
        // reason says which part. Not `RuntimeErrored` and not `ObservationUnreadable`: the
        // claim produced a readable answer.
        ClaimOutcome::ExitFailure { .. } => ExpectedRedArm::Held,
        // THESE TWO WERE FOLDED INTO `Held` AND ARE NOT AGREEMENT. Only `Fail` is: the
        // enrollment predicts a failing verdict, and only a failing verdict can hold it.
        ClaimOutcome::RuntimeError { .. } => ExpectedRedArm::RuntimeErrored,
        ClaimOutcome::NotBool { .. } => ExpectedRedArm::ObservationUnreadable,
        ClaimOutcome::HostToolUnresolved { .. } => ExpectedRedArm::HostToolUnresolved,
        ClaimOutcome::HostEffectRefused { .. } => ExpectedRedArm::HostEffectRefused,
        // NOT `Held`, and not a new arm either: an enrollment predicts a failing VERDICT, and this
        // is the absence of one -- the same class as `ObservationUnreadable`, which is what an
        // enrolled claim with no readable answer is. A runner that could not compile the fixture
        // has not agreed with the roster, and must not be able to.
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

    /// THE REASON SURVIVES EVERY PROJECTION, OR THE DISSOLVE IS FAKE. The whole point of the
    /// `ExitFailure` arm is that a gate-class claim's refusal reason reaches each surface as
    /// data instead of being flattened to bare `FAIL` — the defect that made
    /// `gunbc.instruments.emit_host_gate` shell its per-smoke verdict line out to printf. Each assertion
    /// below is one consumer's projection; losing the reason in any of them re-creates the
    /// archaeology the arm exists to end.
    #[test]
    fn an_exit_failure_reason_reaches_every_projection() {
        let outcome = ClaimOutcome::ExitFailure {
            code: 1,
            reason: Some("emit-host smoke verdicts: rust=pass go=FAIL".to_string()),
        };
        // Expected-red agreement, same arm as `Fail`: a typed refusal IS a failing verdict.
        assert!(matches!(expected_red_arm(&outcome), ExpectedRedArm::Held));
        // The witness verdict is Failed, with no invented cause text beside it.
        assert!(matches!(
            CiWitnessVerdict::from_outcome(&outcome, false),
            CiWitnessVerdict::Failed
        ));
    }

    /// THE NOT-BOOL FALSEHOOD THIS ARM REFUSES. The roster-join vocabulary now spells the typed
    /// refusal as its own arm (regenerated from src/v1/expected_red_roster_join.dag with this
    /// change), so the assertion is positive: the verdict arrives as `ExitFailure`, and the join
    /// classifies it StillRed — the same verdict `expected_red_arm` already holds it under. It
    /// must never arrive as `BoolFalse` (that publishes the specific claim that the function
    /// returned a Bool) and never as `None` (that lets finalize_not_observed rewrite the row
    /// into a fabricated "not_in_executed_manifest" for a claim that executed).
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

/// Milliseconds for a figure that is being REPORTED BESIDE THE BUDGET IT CROSSED, rounded UP.
///
/// THE COMPARISON IS IN NANOSECONDS AND IS STRICT, SO THE REPORT MUST NOT BE ABLE TO TIE IT.
/// Truncating dividing put every cost in (500.000, 500.999]ms on the literal `500`, which the
/// crossing message then printed as `cpu budget 500ms EXCEEDED; cost=500ms EXACT` — a sentence
/// that is self-contradictory on its face and reads as an off-by-one in the GATE. It is not: the
/// gate is innocent and the renderer destroyed the precision the word EXACT asserts.
///
/// THE HARM IS DEMONSTRATED, NOT HYPOTHESISED. Two independent readers competent on this subject
/// read that row as a boundary defect within an hour of each other on gunbc#10327, and the second
/// was one message from escalating it to an operator as a `>=` bug. A truncated figure printed
/// beside the budget it is refused against MANUFACTURES FALSE REPORTS AGAINST THE GATE.
///
/// ROUNDING UP RATHER THAN CARRYING A DECIMAL keeps the column an integer millisecond count, which
/// every existing consumer parses, while making the reported figure unable to equal the budget:
/// the true cost is strictly greater than `budget_ms * 1_000_000` nanoseconds, so its ceiling in
/// milliseconds is strictly greater than `budget_ms`. The invariant is derived from the
/// comparison rather than asserted beside it.
///
/// IT IS DELIBERATELY NOT USED FOR ORDINARY COSTS. A figure that did not cross anything is not
/// being compared to a line, so rounding it up would overstate the corpus; this is a REPORTING
/// rule for the crossing arms, not a change to how cost is measured. Note the direction of the
/// old bias while it stood: truncation understated EVERY reported cost by up to a millisecond, so
/// the budget looked roomier and the corpus cheaper than either is, and any historical reasoning
/// about where the line should sit was done against systematically low numbers.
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

/// The claim's own wall cost: what it spent, less what it spent filling a shared artifact every
/// later claim naming the same source then reads free.
///
/// Named rather than written inline at the one call site because it is the quantity
/// `wall_budget_completion_outcome` enforces against, and a merge-blocking ceiling's input
/// deserves a symbol its regression control can drive directly. The subtraction is saturating for
/// the same reason the CPU side's is: the two clocks are sampled at slightly different instants,
/// so a fill measured marginally longer than the enclosing claim is an artifact of sampling, not
/// a negative cost.
fn marginal_wall_nanos(measured_wall_nanos: u128, fill_wall_nanos: u128) -> u128 {
    measured_wall_nanos.saturating_sub(fill_wall_nanos)
}

/// Whole-receipt wall budget for Wet self-host receipts: emit+cargo subprocess I/O
/// counts against wall time, not CPU. A Pass over the wall budget converts to the same
/// typed refusal — silent green would fail open on the nightly falsifier lane budget.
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
        // The stride-poll blind spot: a witness burning over-budget CPU in fewer than
        // 4096 dispatches must still refuse at completion, never green silently. The
        // third arg is CPU nanos (6ms CPU > 5ms budget), matching the stride-poll metric.
        // The pair is asserted as DATA, not as prose. It used to be `format!`ed into a
        // RuntimeError message and this test matched a substring of it — which is exactly
        // the coupling that let a reworded message silently change the floor's failure
        // classification downstream.
        match budget_completion_outcome(Some(5), ClaimOutcome::Pass, 6_000_000) {
            ClaimOutcome::CompletedOverBudget {
                elapsed_ms,
                budget_ms,
                kind,
            } => {
                assert_eq!(budget_ms, 5);
                assert_eq!(elapsed_ms, 6);
                assert_eq!(kind, BudgetKind::Cpu, "CPU budget must not report as wall");
                // MATCHING THE VARIANT rather than a field is now what carries this: this fn
                // is one of the two producers of the completed arm, and if it ever emitted
                // `BudgetInterrupted` the elapsed above would be a lower bound and 6 would stop
                // being a measurement. The old shape asserted that as a field equality; the
                // arm head asserts it structurally, and the `other =>` below is the RED.
            }
            other => panic!("expected CompletedOverBudget, got {other:?}"),
        }
    }

    #[test]
    /// THE DISCRIMINATING RED FOR THE WALL HALF OF THE FILL-ATTRIBUTION RULING. A claim whose own
    /// wall cost is 1ms, which happened to be the first to reach a shared memo and paid an 18000ms
    /// fill for it, must not refuse a 10000ms wall requirement — every later claim naming the same
    /// source reads that artifact free, so charging it here makes the ceiling a function of
    /// execution order rather than of the tree.
    ///
    /// The second arm is what makes this a control rather than a restatement: driving the SAME
    /// ceiling with the unsplit figure must still refuse. So the test fails if the split is
    /// removed AND fails if the ceiling stops firing at all, which is the pair a single assertion
    /// cannot carry. The shape is the one main run 33145062452 exhibited on
    /// `test.claim.transport_script_wall_compile_red`, whose two rows reported
    /// `marginal_cpu_ms=0`/`1` against `fill_cpu_ms` near 19000 and refused the required floor.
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
    /// The cost is SPLIT, never DROPPED (gunbc.design_argument::fail_closed — a vanished cost is the absorbing fallback wearing an
    /// accounting label). Whatever the ceiling stops charging must still be recoverable, so the
    /// two halves are asserted to sum to what the claim actually spent.
    fn the_two_wall_halves_sum_to_the_measured_cost() {
        let measured_wall_nanos = 18_001_000_000u128;
        let fill_wall_nanos = 18_000_000_000u128;
        assert_eq!(
            marginal_wall_nanos(measured_wall_nanos, fill_wall_nanos) + fill_wall_nanos,
            measured_wall_nanos
        );
    }

    #[test]
    /// A fill sampled marginally longer than the enclosing claim saturates to zero rather than
    /// wrapping to an enormous cost that would refuse every ceiling.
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
    /// The enforced quantity must be RECORDED, not just spent. `run_claim_measured` computes
    /// thread CPU, hands it to `budget_completion_outcome`, and — until this landed — dropped
    /// it, so the cap was enforced on a number no artifact carried and no threshold built on
    /// a cost receipt could select the population the cap kills.
    ///
    /// The two clocks are asserted to be INDEPENDENTLY carried: a receipt that stored one
    /// value under both names would pass a weaker test while reintroducing the conflation.
    fn performance_receipt_carries_the_enforced_cpu_clock_beside_wall() {
        let receipt = v1_interpreter::performance_receipt_from_witness(9_000_000, 4_000_000, 77);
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

        // The bound that makes the wall figure useful in one direction only: eval is
        // single-threaded, so cpu <= wall. A wall figure under the cap PROVES cpu under it
        // (so existing "lands under the fast-lane budget" triggers were always decidable),
        // while an over-cap wall figure proves nothing about cpu — the ranking direction the
        // per-witness cost-envelope lane needs, and the reason wall alone was insufficient.
        let budget_ms = 5u64;
        assert!(
            receipt.cpu_nanos <= receipt.wall_nanos,
            "single-threaded eval: cpu must be bounded above by wall"
        );
        assert!(matches!(
            budget_completion_outcome(Some(budget_ms), ClaimOutcome::Pass, receipt.cpu_nanos),
            ClaimOutcome::Pass
        ));
        // Same occurrence, judged on wall, would have crossed — the two bases genuinely
        // disagree here, which is why recording only one of them was a defect rather than a
        // naming quibble.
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

    /// THE THREE PROJECTIONS THAT DROPPED THE AXIS, ASSERTED IN ONE PLACE.
    ///
    /// RED against the pre-split code: with one `TimedOut` variant carrying `completion`, every
    /// one of these projections was written as `TimedOut { .. }` and answered the interrupted
    /// row's label for BOTH rows, so each pair below was equal rather than distinct. The pairing
    /// is the whole assertion — a test of the completed row alone would pass against a mapping
    /// that had simply been re-pointed, and a test of the interrupted row alone would pass
    /// against the erasure it exists to catch.
    ///
    /// It stays enrolled after the wall lands: it is the permanent control that the two arms
    /// keep projecting apart, not scaffolding for the change (gunbc.design_argument::guarantee_ladder meta-obligation 4).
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

        // 1. THE VERDICT. `BudgetRefused` over a row that reached its verdict is the label that
        //    put BUDGET-REFUSED on the floor's per-row line for a completed claim.
        assert_eq!(
            CiWitnessVerdict::from_outcome(&interrupted, false),
            CiWitnessVerdict::BudgetRefused
        );
        assert_eq!(
            CiWitnessVerdict::from_outcome(&completed, false),
            CiWitnessVerdict::PassedOverBudget
        );

        // Execution labels stay distinct — `outcome=timed_out` was the conflation this pair refuses.
        assert_ne!(
            witness_execution_outcome_label(&interrupted),
            witness_execution_outcome_label(&completed)
        );
    }

    /// The two clocks must stay distinguishable. A CPU kill and a wall kill have different
    /// remedies — a witness burning CPU is over the fast-lane classification, a witness over
    /// wall may simply be waiting on subprocess I/O — so collapsing them to one "timed out"
    /// would be a state-space conflation, which is the defect class this variant exists to
    /// end rather than relocate.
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

/// Parse repeated `--arg name=value` into named text pairs.
///
/// Named-only by construction: a `.dag` entry's parameters are named, so
/// positional order across the CLI boundary would be an unchecked coincidence.
/// A missing `=` refuses (gunbc.design_argument::fail_closed) rather than guessing a position. The pairs stay
/// text until [`bind_run_args_for_entry`], which is the typed binder: argv is
/// always text (`CliTextValue` on the run verb); inhabiting the declared
/// parameter type is a later, located decision — never a silent `String`.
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

/// Bind one `--arg` text value against a resolved admission.
pub fn bind_cli_arg_text(
    function: &str,
    param: &str,
    admission: &CliArgAdmission,
    text: &str,
) -> Result<v1_interpreter::Value, String> {
    match admission {
        CliArgAdmission::String => Ok(str_value(text)),
        CliArgAdmission::Int => text.parse::<i64>().map(Value::Int).map_err(|_| {
            format!(
                "--arg `{param}`: function `{function}` declares `{param}: Int`, \
             but `{text}` is not a decimal integer"
            )
        }),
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

/// Admission from the parameter's resolved type identity (gunbc.design_argument::closed_grounded_substrate): kernel
/// String/Int/Bool, or the exact `std.types` `NonEmptyStr` declaration and its
/// `string_non_empty` refinement. Leaf names do not authorize conversion.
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

/// Bind `--arg` specs against caller-supplied admissions (unit tests).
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

/// Bind `--arg` text against `entry_fn`'s resolved parameter types.
///
/// No `.dag` binder exists: `gunbc.cli_dispatch_surface` owns the option as
/// `CliTextValue` (argv is text). This seed function derives admissions from
/// the resolved where-chain, then the one bind loop in
/// [`bind_run_arg_specs_against_admissions`].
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

/// VISIBILITY WIDENED by the cli-run cut for the same gunbc.design_argument::single_authority reason as `witness_layer_roots`:
/// this is the SINGLE AUTHORITY for reading a `.dag` `ProcessExit` value, and the driver
/// seam in `main.rs` must map that value to a process exit code. Reimplementing the match
/// in the driver would fork the one place that knows the variant shape. Body untouched.
pub enum ExitClass {
    Success,
    Failure { code: i32, reason: Option<String> },
    NotProcessExit { type_name: String },
}

/// THE SEED'S BUILD IDENTITY IS BOUND BY THE BINARY, NOT READ BY THIS LIBRARY. A compile-time read
/// of `GUNBC_BUILD_IDENTITY` here made the library's compilation depend on the commit, so every
/// commit recompiled it. The retained-host main binds the value once, before dispatch; a bootstrap
/// operation reached with nothing bound refuses rather than writing a receipt that names no seed.
/// It crosses here rather than as a dispatch argument because the generated dispatch's call
/// signature is emitted surface: changing it beside this hand-written callee is a change heal's
/// round 1 cannot build (#gunbc.recurring_failure_mode.heal_round_one_bootstraps_from_the_mirror_the_change_must_repair::heal_round_one_bootstraps_from_the_mirror_the_change_must_repair).
static SEED_BUILD_IDENTITY: std::sync::OnceLock<&'static str> = std::sync::OnceLock::new();

/// Bind the running binary's build identity. A second bind with a different value refuses: one
/// process has one seed.
pub fn bind_seed_build_identity(identity: &'static str) {
    let bound = *SEED_BUILD_IDENTITY.get_or_init(|| identity);
    if bound != identity {
        eprintln!(
            "REFUSED: seed build identity bound twice with different values ({bound} then {identity})"
        );
        std::process::exit(2);
    }
    // THE EXECUTING BINARY REPORTS ITSELF (gunbc.roadmap.derived-reviewers-skip-only-on-established-reach,
    // producer-identity obligation). The carried compiler identity -- the fold of the enforced build-slice
    // identity of the sources this image was compiled from (build_slice_identity.rs, the same value
    // `gunbc test` gates on and the resolved-program store keys its compiler axis on) and the toolchain
    // that compiled it -- is stamped into the image at build time, so no caller can forge it: this bind
    // OVERWRITES any inherited value with what the executing binary itself carries. The census consumer
    // (roadmap_belt_actuate's `dependency_relation_producer_identity`) reads it back through the ordinary
    // exec surface to complete its materialization key preimage, so a change anywhere in the producer's
    // implementation closure (import tokenizer, parse, pool acquire, ...) invalidates materializations
    // the hand-kept source list could not see. This is a readout of the existing enforced identity, not
    // a new identity scheme.
    std::env::set_var(
        "GUNBC_CARRIED_COMPILER_IDENTITY",
        crate::closure_identity::carried_compiler_identity(),
    );
}

/// Why [`load_entry_for_functions`] produced no program. Two causes, kept apart because they end the
/// process differently: a closure that does not resolve is a failed run, and a resolved-program store
/// that cannot be read, verified or decoded is a REFUSAL -- no observation was made, so the run stops
/// with exit 2 and never resolves past the store (operator, 2026-12-09).
#[derive(Debug)]
pub enum LoadEntryRefusal {
    /// The closure did not resolve; the resolve's own located cause.
    Resolve(EntryResolveRefusal),
    /// The resolved-program store refused: a corrupt or unreadable entry, an unreadable store, or a
    /// store whose key cannot be completed. Nothing was resolved.
    Store(String),
    /// The file system denied the running account a read in the store: an account or mode mismatch,
    /// never a corrupt store, so it names the store, the running uid and the denying directory's owner
    /// uid and mode, and asks for nothing to be removed. Nothing was resolved.
    WrongAccount(resolved_program_store::AccountMismatch),
}

impl LoadEntryRefusal {
    /// The process status the run verb and the bootstrap operations end with.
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

/// THE ONE ROUTE BY WHICH THE CLI EXECUTES A NAMED `.dag` FUNCTION: resolve the entry's
/// demand-acquired closure SCOPED to the requested functions, report where the pre-entry time
/// went, and build the evaluation context. `gunbc run` (`cli_run::run_verb`) and every
/// bootstrap operation row (`run_bootstrap_dag_operation`) reach evaluation through here and
/// nowhere else, so there is one resolve for executing a function, not one per verb.
///
/// Discovered claims arrive fully qualified. A bare command name is relative to the
/// entry file in the store key. Acquisition qualifies it when it reads that module,
/// so a store hit needs no separate source read to discover the module name.
///
/// There is no fallback to the whole-tree `resolve_entry_graph`: a closure that does not settle
/// refuses with the resolve's own located cause. The resolve already refuses every
/// interpreter-blocking diagnostic in the settled graph, so no second gate follows it.
#[allow(clippy::type_complexity)]
pub fn load_entry_for_functions(
    session: &EntrySession<'_>,
    entry: ProgramEntry<'_>,
    functions: &[impl AsRef<str>],
    execution_mode: v1_interpreter::ExecutionMode,
    resolved_program_store_root: Option<&std::path::Path>,
    fixture_store: Option<Rc<crate::recorded_fixture::RecordedFixtureStore>>,
) -> Result<
    (
        Rc<v1_compiler_compile::ResolvedGraph>,
        v1_interpreter::InterpContext,
        crate::v1_rt::Hash,
    ),
    LoadEntryRefusal,
> {
    // THE PATHS ARE ADMITTED HERE, AT THE ONE EXECUTION ROUTE, because every caller of it --
    // `gunbc run`, the bootstrap operation rows, the instrument readers -- hands it paths, and
    // only `gunbc run` passes its roots through `bind_process_workspace_root` first. An absolute
    // entry or root in another tree otherwise reached the module-graph keying panic. For
    // `gunbc run` the root half is already decided by the bind and answers `None` here.
    let workspace = process_workspace_root();
    let source_roots = session.source_roots;
    if let Some(refusal) = source_roots
        .iter()
        .find_map(|root| absolute_argument_outside_workspace(&workspace, "--source-root", root))
        .or_else(|| absolute_argument_outside_workspace(&workspace, "--entry", entry.spelling()))
    {
        return Err(LoadEntryRefusal::Resolve(
            EntryResolveRefusal::ResolveInfrastructure { message: refusal },
        ));
    }
    let requested: Vec<_> = functions
        .iter()
        .map(|function| function.as_ref().to_owned())
        .collect();
    let load_started = std::time::Instant::now();
    let loaded = match load_program(
        session,
        entry,
        &requested,
        resolved_program_store_root,
        &workspace,
    ) {
        Ok(loaded) => loaded,
        Err(refusal @ LoadEntryRefusal::Resolve(_)) => {
            report_pre_entry_phases(load_started.elapsed(), source_roots, None);
            return Err(refusal);
        }
        Err(refusal) => return Err(refusal),
    };
    let subject = loaded.subject.clone();
    let (graph, ctx) = enter_loaded_program(loaded, source_roots, execution_mode, fixture_store);
    Ok((graph, ctx, subject))
}

#[cfg(test)]
#[test]
fn a_transparent_alias_preserves_the_restriction_in_its_defining_scope() {
    use crate::v1_std_core::{self as core, InferredNode};
    let compile = |consumer: &str| {
        let files = [
            (
                "pc/x.dag",
                r#"module pc.x
type Secret nominal_opaque = String
type Credential = Secret
type Hidden sole_constructor = String
type Pass = Hidden
type Closed sole_constructor { text: String }
fn direct() -> String { ("abc" as Hidden) as String }
fn indirect() -> String { ("abc" as Pass) as String }
fn credential() -> Credential { "abc" as Credential }
fn original() -> Secret { "abc" as Secret }
"#,
            ),
            ("pc/mid.dag", "module pc.mid\ntype Next = pc.x.Credential\n"),
            ("pc/m.dag", consumer),
        ]
        .into_iter()
        .map(|(path, content)| {
            Rc::new(v1_compiler_compile::SourceFile {
                path: path.into(),
                content: content.into(),
            })
        })
        .collect();
        v1_compiler_compile::compile_to_resolved(Rc::new(files))
    };
    let rejected = compile(
        "module pc.m\nimport pc.x { Closed }\nfn bad() -> Closed { Closed { text: \"abc\" } }\n",
    );
    assert!(rejected.diagnostics.iter().any(|d| matches!(
        &*d.diagnostic,
        core::CompilerDiagnostic::SoleConstructorViolation { .. }
    )));
    let result = compile(
        r#"module pc.m
import pc.x { Hidden }
type Secret nominal_opaque = Int
fn outside() -> String { ("abc" as Hidden) as String }
fn qualified() -> String { ("abc" as pc.x.Hidden) as String }
fn across() -> String { ("abc" as pc.mid.Next) as String }
"#,
    );
    assert!(!result
        .diagnostics
        .iter()
        .any(|d| core::is_interpreter_blocking_diagnostic(d.diagnostic.clone())));
    let graph = result.graph.as_ref().unwrap();
    let owner = graph
        .modules
        .iter()
        .find(|m| m.type_env.module_path == "pc.x")
        .unwrap();
    let mut failures = Vec::new();
    for (alias, expected) in [("Credential", "Secret"), ("Pass", "Hidden")] {
        let item = owner.items.iter().find(|it| it.name == alias).unwrap();
        let Some(InferredNode::Resolved { node }) = item.inferred.as_deref() else {
            panic!("{alias}")
        };
        if !node
            .declaration
            .as_ref()
            .is_some_and(|d| d.module_path == "pc.x" && d.decl_name == expected)
        {
            failures.push(format!("{alias} lost pc.x.{expected}"));
        }
    }
    let indices = Rc::new(
        result
            .source_indices
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    );
    let ctx =
        v1_interpreter::InterpContext::new(graph, indices, v1_interpreter::ExecutionMode::Hermetic);
    for f in [
        "pc.x.direct",
        "pc.x.indirect",
        "pc.x.credential",
        "pc.x.original",
        "pc.m.outside",
        "pc.m.qualified",
        "pc.m.across",
    ] {
        match run_named_function(&ctx, f, &[]) {
            Ok(answer) => assert_eq!(value_to_wire_json(&answer, &ctx).unwrap(), "abc", "{f}"),
            Err(e) => failures.push(format!("{f} {e:?}")),
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(test)]
#[test]
fn a_local_integer_fold_and_its_casts_keep_the_checked_types() {
    use crate::v1_compiler_infer_env::{self as env, TypeReferenceDeclarationReading as Reading};
    use crate::v1_std_core as core;
    let files = [
        (
            "std/algebra.dag",
            r#"module std.algebra
type GroupCompletion<M> { pos: M, neg: M }
type FreeMonoid<T> = Empty | Cons { head: T, tail: FreeMonoid<T> }
fn fold_list<T, A>(xs: FreeMonoid<T>, empty: A, cons: fn(A, T) -> A) -> A { empty }
"#,
        ),
        (
            "std/nat.dag",
            r#"module std.nat
type Nat = Zero | Succ { prev: std.nat.Nat }
type DecimalDigit = D0 | D1
fn decimal_digit_value(d: DecimalDigit) -> Int { 0 }
"#,
        ),
        (
            "v2/std/integer.dag",
            r#"module v2.std.integer
type Int = std.algebra.GroupCompletion<std.nat.Nat>
fn int_add(a: Int, b: Int) -> Int { a + b }
fn use_add(xs: std.algebra.FreeMonoid<std.nat.DecimalDigit>, digit: std.nat.DecimalDigit) -> Int {
  std.algebra.fold_list(xs: xs, empty: std.nat.decimal_digit_value(d: digit),
    cons: fn(acc, d) { int_add(a: acc, b: std.nat.decimal_digit_value(d: d)) })
}
fn cast_local() -> Int { 7.25 as Int }
type N = Int
fn cast_alias() -> Int { 7.25 as N }
"#,
        ),
    ]
    .into_iter()
    .map(|(path, content)| {
        Rc::new(v1_compiler_compile::SourceFile {
            path: path.into(),
            content: content.into(),
        })
    })
    .collect();
    let result = v1_compiler_compile::compile_to_resolved(Rc::new(files));
    let graph = result.graph.as_ref().unwrap();
    let module = graph
        .modules
        .iter()
        .find(|m| m.type_env.module_path == "v2.std.integer")
        .unwrap();
    let indices = Rc::new(
        result
            .source_indices
            .iter()
            .map(|(k, v)| (k.clone(), v.clone()))
            .collect(),
    );
    let ctx =
        v1_interpreter::InterpContext::new(graph, indices, v1_interpreter::ExecutionMode::Hermetic);
    let mut failures: Vec<_> = result
        .diagnostics
        .iter()
        .filter(|d| core::is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
        .map(|d| core::diagnostic_to_message(d.diagnostic.clone()))
        .collect();
    for name in ["cast_local", "cast_alias"] {
        let item = module.items.iter().find(|i| i.name == name).unwrap();
        let mut work = vec![item.body.clone().unwrap()];
        let cast = loop {
            let n = work.pop().unwrap();
            if matches!(&*n.expr_data, core::ExprData::ExprCast) {
                break n;
            }
            work.extend(n.children.iter().cloned());
        };
        let checked = env::type_reference_declaration_reading(
            core::cast_target(cast.clone()),
            module.type_env.source_indices.clone(),
            module.type_env.clone(),
        );
        let recorded = cast.type_annotation.as_ref().unwrap();
        let agrees = match &*checked {
            Reading::TypeReferenceNamesDeclaration { declaration } => {
                recorded.declaration.as_ref() == Some(declaration)
            }
            Reading::TypeReferenceIsKernelType { name } => {
                recorded.declaration.is_none()
                    && core::resolved_node_is_kernel_identity_for_name(
                        recorded.clone(),
                        name.clone(),
                    )
            }
            _ => false,
        };
        if !agrees {
            failures.push(format!(
                "{name} checked {checked:?}, recorded {:?} {:?}",
                recorded.declaration, recorded.ident_span
            ));
        }
        let answer = run_named_function(&ctx, &format!("v2.std.integer.{name}"), &[]);
        if !matches!(answer, Ok(v1_interpreter::Value::Int(7))) {
            failures.push(format!("{name} {answer:?}"));
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(test)]
#[test]
fn a_kernel_cast_and_an_alias_keep_the_type_the_checker_selected() {
    use crate::v1_std_core::{self as core, InferredNode};
    let mut failures = Vec::new();
    for (header, name, owner, text) in [
        ("", "String", None, true),
        ("import pc.x", "String", None, true),
        ("import pc.x { String }", "String", None, true),
        ("type String { code: Int }", "String", Some("pc.y"), false),
        (
            "type Secret nominal_opaque = String",
            "Secret",
            Some("pc.y"),
            true,
        ),
        (
            "type Visibility = Secret | Public",
            "Secret",
            Some("std.types"),
            false,
        ),
        ("", "Secret", Some("std.types"), false),
        ("", "Int", None, false),
    ] {
        let compile = |body: &str| {
            let files = [
                (
                    "pc/x.dag",
                    "module pc.x\ntype String { code: Int }\n".to_owned(),
                ),
                (
                    "pc/y.dag",
                    format!("module pc.y\n{header}\ntype N = {name}\n{body}\n"),
                ),
            ]
            .into_iter()
            .map(|(path, content)| {
                Rc::new(v1_compiler_compile::SourceFile {
                    path: path.into(),
                    content,
                })
            })
            .collect();
            v1_compiler_compile::compile_to_resolved(Rc::new(files))
        };
        let result = compile(if text && name == "String" {
            "fn literal() -> N { \"abc\" }\nfn main() -> String { (\"abc\" as N) as String }"
        } else if text {
            "fn main() -> String { (\"abc\" as N) as String }"
        } else {
            ""
        });
        let blocked = |r: &v1_compiler_compile::ResolvedPipelineResult| {
            r.diagnostics
                .iter()
                .any(|d| core::is_interpreter_blocking_diagnostic(d.diagnostic.clone()))
        };
        assert!(!blocked(&result), "{header} {name}");
        let graph = result.graph.as_ref().unwrap();
        let y = graph
            .modules
            .iter()
            .find(|m| m.type_env.module_path == "pc.y")
            .unwrap();
        let alias = y.items.iter().find(|t| t.name == "N").unwrap();
        let Some(InferredNode::Resolved { node }) = alias.inferred.as_deref() else {
            panic!("{header} {name}")
        };
        let minted = core::resolved_node_is_kernel_identity_for_name(node.clone(), name.to_owned());
        let declaration = node
            .declaration
            .as_ref()
            .map(|d| (d.module_path.as_str(), d.decl_name.as_str()));
        if declaration != owner.map(|m| (m, name)) || minted != (owner != Some("pc.y")) {
            failures.push(format!(
                "{header} N={name} declaration={declaration:?} minted={minted}"
            ));
        }
        if name == "String" {
            let field = compile("fn code(a: N) -> Int { a.code }");
            assert_eq!(blocked(&field), text, "{header} N={name}");
        }
        if text {
            let indices = Rc::new(
                result
                    .source_indices
                    .iter()
                    .map(|(k, v)| (k.clone(), v.clone()))
                    .collect(),
            );
            let ctx = v1_interpreter::InterpContext::new(
                graph,
                indices,
                v1_interpreter::ExecutionMode::Hermetic,
            );
            let answer = run_named_function(&ctx, "pc.y.main", &[]);
            if !matches!(&answer,Ok(v1_interpreter::Value::Str(s)) if s.as_str()=="abc") {
                failures.push(format!("{header} N={name} {answer:?}"));
            }
        }
    }
    assert!(failures.is_empty(), "{}", failures.join("\n"));
}

#[cfg(test)]
#[test]
fn a_full_load_cast_follows_its_declaration_in_either_file_order() {
    let workspace = workspace_root();
    let dir = workspace
        .join("target")
        .join(format!("cast-owner-{}", std::process::id()));
    let mut differences = Vec::new();
    for (owner, other) in [("a", "z"), ("z", "a")] {
        for wide in [false, true] {
            let root = dir.join(format!("{owner}-{wide}"));
            let store = dir.join(format!("store-{owner}-{wide}"));
            std::fs::create_dir_all(root.join("pc")).unwrap();
            std::fs::create_dir(&store).unwrap();
            let actual = format!(
                r#"module pc.{owner}
type Secret nominal_opaque = String
type Credential = Secret
type Ticket nominal_opaque = String
type NonEmptyStr = String where brand("NonEmptyStr")
type PathSegment = NonEmptyStr where brand("PathSegment")
type PhysicalMachineObservationIdentity = NonEmptyStr where brand("PhysicalMachineObservationIdentity")
type SelSnapshotReading = SelSnapshotRead {{ raw: String }} | SelSnapshotNotTaken
type FlexOccupancySum = OccupancyComputed {{ raw: String }} | OccupancyIncomplete
fn snapshot() -> SelSnapshotReading {{ SelSnapshotRead {{ raw: "abc" }} }}
fn occupancy() -> FlexOccupancySum {{ OccupancyComputed {{ raw: "abc" }} }}
fn through_alias() -> String {{ ("abc" as Credential) as String }}
fn ticket() -> String {{ ("abc" as Ticket) as String }}
fn read_value() -> String {{ ("abc" as Secret) as String }}
"#
            );
            std::fs::write(root.join(format!("pc/{owner}.dag")), actual).unwrap();
            let extra = if wide {
                let decoy = format!(
                    "module pc.{other}\ntype Secret nominal_opaque = Int\ntype Ticket nominal_opaque = Int\ntype NonEmptyStr = Int\ntype PathSegment = Int\ntype PhysicalMachineObservationIdentity = Int\ntype SelSnapshotReading = OtherSnapshot | MissingSnapshot\ntype FlexOccupancySum = OtherCount | MissingCount\n"
                );
                std::fs::write(root.join(format!("pc/{other}.dag")), decoy).unwrap();
                format!("import pc.{other}\n")
            } else {
                String::new()
            };
            let entry = root.join("pc/m.dag");
            let source = format!(
                r#"module pc.m
import pc.{owner}
{extra}
type LocalToken = pc.{owner}.Credential
type EntryName = pc.{owner}.NonEmptyStr where brand("EntryName")
type WalkAttempt = pc.{owner}.PathSegment where brand("WalkAttempt")
fn name() -> String {{ ("abc" as EntryName) as String }}
fn segment() -> String {{ ("abc" as WalkAttempt) as String }}
fn physical() -> String {{ ("abc" as pc.{owner}.PhysicalMachineObservationIdentity) as String }}
fn read_snapshot() -> String {{
  match pc.{owner}.snapshot() {{
    pc.{owner}.SelSnapshotRead {{ raw: text }} => text
    pc.{owner}.SelSnapshotNotTaken => "missing"
  }}
}}
fn read_occupancy() -> String {{
  match pc.{owner}.occupancy() {{
    pc.{owner}.OccupancyComputed {{ raw: text }} => text
    pc.{owner}.OccupancyIncomplete => "missing"
  }}
}}
fn external() -> String {{ ("abc" as LocalToken) as String }}
fn explicit() -> String {{ ("abc" as pc.{owner}.Secret) as String }}
fn main() -> String {{ pc.{owner}.read_value() }}
"#
            );
            std::fs::write(&entry, source).unwrap();
            let roots = [root.to_string_lossy().into_owned()];
            let functions = [
                "pc.m.main".to_owned(),
                "pc.m.name".to_owned(),
                "pc.m.segment".to_owned(),
                "pc.m.physical".to_owned(),
                "pc.m.read_snapshot".to_owned(),
                "pc.m.read_occupancy".to_owned(),
                "pc.m.external".to_owned(),
                "pc.m.explicit".to_owned(),
                format!("pc.{owner}.through_alias"),
                format!("pc.{owner}.ticket"),
            ];
            let mut requested = functions.to_vec();
            if wide {
                for name in [
                    "Secret",
                    "Ticket",
                    "NonEmptyStr",
                    "PathSegment",
                    "PhysicalMachineObservationIdentity",
                    "SelSnapshotReading",
                    "FlexOccupancySum",
                ] {
                    requested.push(format!("pc.{other}.{name}"));
                }
            }
            for stored in [false, true] {
                let loaded = load_program(
                    &EntrySession::per_entry(&roots),
                    ProgramEntry::Path(entry.to_str().unwrap()),
                    &requested,
                    Some(&store),
                    &workspace,
                )
                .unwrap_or_else(|e| panic!("pc.{owner} stored={stored} {e}"));
                assert_eq!(matches!(loaded.route, LoadRoute::Stored { .. }), stored);
                let (graph, ctx) = enter_loaded_program(
                    loaded,
                    &roots,
                    v1_interpreter::ExecutionMode::Hermetic,
                    None,
                );
                let owners: Vec<_> = graph
                    .modules
                    .iter()
                    .filter(|m| m.items.iter().any(|item| item.name == "Secret"))
                    .map(|m| m.type_env.module_path.as_str())
                    .collect();
                assert_eq!(owners.len(), if wide { 2 } else { 1 });
                for function in &functions {
                    let result = run_named_function(&ctx, function, &[]);
                    if !matches!(&result, Ok(v1_interpreter::Value::Str(v)) if v.as_str() == "abc")
                    {
                        differences
                            .push(format!("{function} {owners:?} stored={stored} {result:?}"));
                    }
                }
            }
        }
    }
    std::fs::remove_dir_all(dir).unwrap();
    assert!(differences.is_empty(), "{}", differences.join("\n"));
}

/// Hand a loaded program to the evaluator and print its pre-entry receipt: the reuse phases for a
/// stored program, the resolve phases for a resolved one. Shared by [`load_entry_for_functions`] and
/// [`load_entry_from_binary_slice`], so both origins report one receipt shape.
fn enter_loaded_program(
    loaded: LoadedProgram,
    source_roots: &[String],
    execution_mode: v1_interpreter::ExecutionMode,
    fixture_store: Option<Rc<crate::recorded_fixture::RecordedFixtureStore>>,
) -> (
    Rc<v1_compiler_compile::ResolvedGraph>,
    v1_interpreter::InterpContext,
) {
    let started = std::time::Instant::now();
    let mut ctx = make_eval_context_with_fixture_store(
        loaded.graph.as_ref(),
        loaded.source_indices.clone(),
        execution_mode,
        fixture_store,
    );
    ctx.omitted = loaded.omitted;
    match loaded.route {
        LoadRoute::Stored { lookup, .. } => report_reuse_pre_entry_phases(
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
pub struct EntrySession<'a> {
    source_roots: &'a [String],
    held: Option<&'a DemandAcquisition>,
    built: std::cell::OnceCell<DemandAcquisition>,
}

impl<'a> EntrySession<'a> {
    pub fn per_entry(source_roots: &'a [String]) -> Self {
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

    fn program_scope(
        &self,
        root: &Path,
        workspace: &Path,
        entry: &str,
        functions: &[String],
    ) -> Result<resolved_program_store::ProgramScope, LoadEntryRefusal> {
        resolved_program_store::program_scope(
            crate::closure_identity::carried_compiler_identity(),
            root,
            workspace,
            self.source_roots,
            &self.admission_identity(),
            entry,
            functions,
        )
        .map_err(LoadEntryRefusal::Store)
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
pub enum ProgramEntry<'a> {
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
    Stored {
        lookup: std::time::Duration,
        key: String,
    },
    Resolved {
        resolve: std::time::Duration,
    },
}

pub(crate) struct LoadedProgram {
    pub(crate) omitted: v1_interpreter::OmittedDeclarations,
    pub graph: Rc<v1_compiler_compile::ResolvedGraph>,
    pub source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
    pub subject: crate::v1_rt::Hash,
    pub route: LoadRoute,
}

/// THE ONE LOAD OF A NAMED ENTRY, for `gunbc run`, every bootstrap operation row and every entry a
/// `gunbc test` selection holds: the resolved-program store first, then the demand-acquired resolve
/// SCOPED to the requested functions, which the store then holds.
///
/// Discovered claims arrive fully qualified. A bare command name is relative to the
/// entry file in the store key. Acquisition qualifies it when it reads that module,
/// so a store hit needs no separate source read to discover the module name.
///
/// There is no fallback to the whole-tree `resolve_entry_graph`: a closure that does not settle
/// refuses with the resolve's own located cause. The resolve already refuses every
/// interpreter-blocking diagnostic in the settled graph, so no second gate follows it.
pub(crate) fn load_program(
    session: &EntrySession<'_>,
    entry: ProgramEntry<'_>,
    functions: &[String],
    resolved_program_store_root: Option<&std::path::Path>,
    workspace_root: &std::path::Path,
) -> Result<LoadedProgram, LoadEntryRefusal> {
    if functions.is_empty() || functions.iter().any(|name| name.is_empty()) {
        return Err(LoadEntryRefusal::Resolve(
            EntryResolveRefusal::ResolveInfrastructure {
                message: "a run requires at least one named declaration".to_owned(),
            },
        ));
    }
    let resolve_started = std::time::Instant::now();
    // THE RESOLVED-PROGRAM STORE LOOKUP (gunbc.design_ruling::resolved_program_reuse_operator_ruled_2026_12_05;
    // hold lifted by resolved_program_store_host_wiring_hold_lifted_2026_12_09). The resolve
    // below is this store's MISS PATH. A run with a store starts the
    // stored program when a manifest stored under its scope still holds for the tree -- no resolve and
    // no typing, which the pre-entry receipt shows by recording neither phase. A store that cannot be
    // read REFUSES the run: it never resolves past it. With no store every run resolves, as before.
    // THE ROOT IS THE CALLER'S, NOT ONE THIS FUNCTION DERIVES: `load_entry_for_functions` resolves
    // it once (`process_workspace_root`) and hands it to admission, to the entry spelling and to
    // the store scope below, so the three cannot disagree. It used to call `workspace_root()` here,
    // which initialised a second OnceLock from the process cwd -- a third proxy for the same
    // directory, and the reason a control had to arrange the cwd before loading.
    let workspace_root = workspace_root.to_path_buf();
    // THE COMPILER AXIS IS THE CAUSAL COMPILER IDENTITY (closure_identity carried_compiler_identity):
    // the fold of the build slice this image was compiled from and the toolchain that compiled it,
    // the one authority every other reuse key here consumes. It is NOT `GUNBC_BUILD_IDENTITY`, the
    // commit plus `-dirty`, under which two dirty builds of different seed code at one commit would
    // load each other's programs.
    let store_slot = match resolved_program_store_root {
        Some(root) => Some((
            root,
            session.program_scope(root, &workspace_root, entry.spelling(), functions)?,
        )),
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
                let held = resolved_program_store::acquired_reads(facts);
                demand_acquire::read_set_replay(&held);
                eprintln!(
                    "[resolved-program] loaded stored program: resolve 0 modules, typing 0 functions"
                );
                #[cfg(feature = "interp_test_witness")]
                demand_acquire::observe_graph("reuse", &record.graph);
                return Ok(LoadedProgram {
                    graph: record.graph,
                    source_indices: record.source_indices,
                    subject: record.subject,
                    omitted: record.omitted,
                    route: LoadRoute::Stored {
                        lookup: resolve_started.elapsed(),
                        key,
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
        omitted: resolved.omitted,
        graph: prepared_graph_without_typecheck_caches(&resolved.graph),
        source_indices: resolved.source_indices,
    };
    #[cfg(feature = "interp_test_witness")]
    demand_acquire::observe_graph("retain", &record.graph);
    let resolve = resolve_started.elapsed();
    // THE STORE COMMIT (miss path only): the program is keyed by the read set this resolve recorded,
    // published create-new, then its manifest, then the family budget is held. A commit that cannot
    // complete is named and the run proceeds -- the run resolved correctly.
    if let Some((root, scope)) = store_slot.as_ref() {
        report_store_commit(
            root,
            resolved_program_store::commit(root, &workspace_root, scope, None, recorded, &record),
            "",
        );
    }
    Ok(LoadedProgram {
        graph: record.graph,
        source_indices: record.source_indices,
        subject: record.subject,
        omitted: record.omitted,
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

/// The remote client loads its program from the running binary's source slice.
/// This uses the same resolve and the same store as [`load_entry_for_functions`], with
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
        crate::v1_rt::Hash,
    ),
    LoadEntryRefusal,
> {
    let resolve_started = std::time::Instant::now();
    let session = EntrySession::per_entry(source_roots);
    let scope = binary_slice_program_scope(&session, source_roots, entry_file, functions);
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
                    omitted: record.omitted,
                    route: LoadRoute::Stored {
                        lookup: resolve_started.elapsed(),
                        key,
                    },
                };
                let subject = loaded.subject.clone();
                let (graph, ctx) = enter_loaded_program(loaded, source_roots, execution_mode, None);
                return Ok((graph, ctx, subject));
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
        Ok(loaded) => {
            let subject = loaded.subject.clone();
            let (graph, ctx) = enter_loaded_program(loaded, source_roots, execution_mode, None);
            Ok((graph, ctx, subject))
        }
        Err(refusal @ LoadEntryRefusal::Resolve(_)) => {
            report_pre_entry_phases(resolve_started.elapsed(), source_roots, None);
            Err(refusal)
        }
        Err(refusal) => Err(refusal),
    }
}

/// The scope axis of a program [`load_entry_from_binary_slice`] stores and looks up: one derivation,
/// so a readback after a preparation asks for exactly the key a later dispatch will.
fn binary_slice_program_scope(
    session: &EntrySession<'_>,
    source_roots: &[String],
    entry_file: &str,
    functions: &[String],
) -> resolved_program_store::ProgramScope {
    resolved_program_store::binary_slice_scope(
        crate::closure_identity::carried_compiler_identity(),
        source_roots,
        &session.admission_identity(),
        entry_file,
        functions,
    )
}

/// The key of the program stored for this slice and entry, read back through the same addressed
/// lookup a dispatch uses. A miss, a corrupt entry or a denied read is the refusal it names, never a
/// key: a preparation reports ready only for a program the next run will load.
fn binary_slice_stored_key(
    root: &Path,
    slice: &resolved_program_store::BinarySourceSlice,
    source_roots: &[String],
    entry_file: &str,
    functions: &[String],
) -> Result<String, String> {
    let session = EntrySession::per_entry(source_roots);
    let scope = binary_slice_program_scope(&session, source_roots, entry_file, functions);
    match resolved_program_store::lookup_addressed(root, &scope, &slice.closure) {
        resolved_program_store::Lookup::Hit { key, .. } => Ok(key),
        resolved_program_store::Lookup::Miss => Err(format!(
            "no program is stored in {} for {entry_file} under closure {} after the resolve: its \
             commit did not land",
            root.display(),
            slice.closure
        )),
        resolved_program_store::Lookup::Corrupt { entry, cause } => {
            Err(stored_entry_refusal(&entry, &cause).to_string())
        }
        resolved_program_store::Lookup::Denied(mismatch) => {
            Err(LoadEntryRefusal::WrongAccount(mismatch).to_string())
        }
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
        omitted: resolved.omitted,
        graph: prepared_graph_without_typecheck_caches(&resolved.graph),
        source_indices: resolved.source_indices,
    };
    let resolve = resolve_started.elapsed();
    if let Some(root) = resolved_program_store_root {
        report_store_commit(
            root,
            resolved_program_store::commit(root, exported, scope, Some(slice), recorded, &record),
            " origin=binary-slice",
        );
    }
    Ok(LoadedProgram {
        graph: record.graph,
        source_indices: record.source_indices,
        subject: record.subject,
        omitted: record.omitted,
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

/// Why a named function loaded by [`load_entry_for_functions`] produced no value. Three causes,
/// kept apart because their callers map them to different statuses: an absent declaration and a
/// failed evaluation are failed runs, a refused argument is no observation at all.
#[derive(Debug)]
pub enum NamedFunctionRefusal {
    /// The loaded closure declares no function with this designation.
    FunctionAbsent,
    /// A named text argument the function's declared parameter types do not admit.
    ArgumentRefused(String),
    /// The interpreter refused the evaluation.
    EvaluationFailed(v1_interpreter::InterpError),
}

/// How a name given with `--function` fails to name a function the loaded closure declares.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum CommandFunctionRefusal {
    EntryModuleNotInClosure {
        function: String,
        entry_file: String,
        looked_up_as: String,
    },
    NotDeclaredInEntryModule {
        module: String,
        function: String,
        entry_file: String,
    },
    DottedNameNotLoaded {
        function: String,
    },
}

impl CommandFunctionRefusal {
    /// The name as it was given on the command line.
    pub fn function(&self) -> &str {
        match self {
            Self::EntryModuleNotInClosure { function, .. }
            | Self::NotDeclaredInEntryModule { function, .. }
            | Self::DottedNameNotLoaded { function } => function,
        }
    }
}

impl std::fmt::Display for CommandFunctionRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EntryModuleNotInClosure {
                function,
                entry_file,
                looked_up_as,
            } => write!(
                f,
                "no function `{function}` is declared in the entry `{entry_file}`: the loaded \
closure holds no module for that file (looked up as `{looked_up_as}`)"
            ),
            Self::NotDeclaredInEntryModule {
                module,
                function,
                entry_file,
            } => write!(
                f,
                "no function `{function}` is declared in the entry `{entry_file}`: its module \
`{module}` declares no such function"
            ),
            Self::DottedNameNotLoaded { function } => {
                write!(f, "the loaded closure declares no function `{function}`")
            }
        }
    }
}

/// `fn_nodes` holds every named item, a type or a data row included; only an item whose loaded
/// kind is a function can be a run's entry, whether it takes parameters or declares effects.
fn designation_is_declared_function(
    ctx: &v1_interpreter::InterpContext,
    designation: &str,
) -> bool {
    matches!(
        ctx.lookup_fn_node(designation),
        Some(node) if node.module_item_kind == crate::v1_std_core::ParsedModuleItemKind::ModuleItemFunction
    )
}

/// The module that authored `entry_file`, from the loaded modules by their source file: a module
/// the closure holds without a kept item still answers here.
fn entry_module_designation(
    ctx: &v1_interpreter::InterpContext,
    entry_file: &str,
) -> Option<String> {
    ctx.modules
        .iter()
        .find(|module| module.module.span.file == entry_file)
        .map(|module| crate::v1_std_core::authored_name_at(ctx.si(), module.module.clone()))
}

/// One designation per name given with `--function`, each checked against the loaded graph before
/// any function runs: a bare name is looked up in the entry's module, a dotted name is used as
/// written.
pub fn command_function_designations(
    ctx: &v1_interpreter::InterpContext,
    entry_file: &str,
    functions: &[String],
) -> Result<Vec<String>, CommandFunctionRefusal> {
    let entry_rel = workspace_relative_entry_path(entry_file);
    let entry_module = entry_module_designation(ctx, &entry_rel);
    let mut designations = Vec::with_capacity(functions.len());
    for function in functions {
        if function.contains('.') {
            if designation_is_declared_function(ctx, function) {
                designations.push(function.clone());
                continue;
            }
            return Err(CommandFunctionRefusal::DottedNameNotLoaded {
                function: function.clone(),
            });
        }
        let Some(module) = entry_module.as_deref() else {
            return Err(CommandFunctionRefusal::EntryModuleNotInClosure {
                function: function.clone(),
                entry_file: entry_file.to_string(),
                looked_up_as: entry_rel.clone(),
            });
        };
        let designation = format!("{module}.{function}");
        if designation_is_declared_function(ctx, &designation) {
            designations.push(designation);
        } else {
            return Err(CommandFunctionRefusal::NotDeclaredInEntryModule {
                module: module.to_string(),
                function: function.clone(),
                entry_file: entry_file.to_string(),
            });
        }
    }
    Ok(designations)
}

/// Execute one named function over a loaded entry, binding named text arguments against the
/// function's DECLARED parameter types (`bind_run_args_for_entry`, the one binder for argv text).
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
    v1_interpreter::evaluate_selected_entry(ctx, function, &bound)
        .map_err(NamedFunctionRefusal::EvaluationFailed)
}

/// The retained seed and the emitted candidate share one implementation. The
/// binary applies this verdict after the run, including the invocation receipt.
#[must_use]
pub struct RunVerdict {
    pub status: i32,
    pub message: Option<String>,
}

impl RunVerdict {
    fn error(status: i32, cause: impl std::fmt::Display) -> Self {
        Self {
            status,
            message: Some(format!("error: {cause}")),
        }
    }
}

pub fn governed_roots() -> Rc<im::Vector<String>> {
    Rc::new(
        crate::source_layout_seed_projection_generated::LAYOUT_GOVERNED_ROOTS
            .into_iter()
            .map(String::from)
            .collect(),
    )
}

fn test_placement(
    options: &target_invocation_host::TestInvocationOptions,
    local: bool,
    host: Option<String>,
    env: &dyn Fn(&str) -> Option<String>,
) -> Rc<crate::gunbc_cli_dispatch_surface::CliTestPlacement> {
    crate::gunbc_cli_dispatch_surface::cli_test_placement(
        Rc::new(options.operands.iter().cloned().collect()),
        Rc::new(target_invocation_host::declared_operation_labels().collect()),
        local,
        options.wet,
        options.record,
        options.dry_run,
        options.fixture_store.clone(),
        Rc::new(options.source_roots.iter().cloned().collect()),
        governed_roots(),
        host,
        env("GUNBC_TEST_ROUTE").unwrap_or_default(),
        env("GUNBC_WORKSPACE_ROOT").unwrap_or_default(),
        env("GITHUB_ACTIONS").unwrap_or_default(),
    )
}

pub fn dispatch_test(
    options: &target_invocation_host::TestInvocationOptions,
    local: bool,
    host: Option<String>,
) -> RunVerdict {
    use crate::gunbc_cli_dispatch_surface::CliTestPlacement;
    match test_placement(options, local, host.clone(), &|name| {
        std::env::var(name).ok()
    })
    .as_ref()
    {
        CliTestPlacement::CliTestHere => {
            let outcome = target_invocation_host::test_verb_checked(options);
            RunVerdict {
                status: crate::gunbc_invocation_termination::invocation_exit_status(
                    outcome.termination,
                ) as i32,
                message: Some(outcome.message),
            }
        }
        CliTestPlacement::CliTestRemote => run_remotely(
            RemoteVerb::TEST,
            &options.operands,
            host.as_deref().unwrap_or(""),
        ),
        CliTestPlacement::CliTestRefused { reason } => RunVerdict {
            status: 2,
            message: Some(format!("gunbc test: REFUSED: {reason}")),
        },
    }
}

pub fn remote_compile(entry: &String, host: &str) -> RunVerdict {
    run_remotely(RemoteVerb::COMPILE, std::slice::from_ref(entry), host)
}

/// A verb that sends requests to a remote-build serving host: the remote client's operation word
/// (`gunbc.compute.remote_build_client` `remote_build_operator_cli_dispatch`), and what the verb's
/// refusal names as running here instead.
#[derive(Clone, Copy)]
struct RemoteVerb {
    operation: &'static str,
    runs_here: &'static str,
}

impl RemoteVerb {
    const TEST: RemoteVerb = RemoteVerb {
        operation: "test",
        runs_here: "--local, --wet and --record run here",
    };
    const COMPILE: RemoteVerb = RemoteVerb {
        operation: "compile",
        runs_here: "--local checks here, and --output-dir emits here",
    };
}

/// Run each operand on a remote-build serving host in-process, pinned to `host` when one is named.
/// There is no local fallback (operator ruling 2026-12-20): when the remote client cannot be asked,
/// the request refuses with status 2, a typed cause and its receipt, and nothing runs here.
fn run_remotely(verb: RemoteVerb, operands: &[String], host: &str) -> RunVerdict {
    eprintln!(
        "gunbc {}: attempting remote execution by default; receipts in .gunbc-remote-receipts/. {}.",
        verb.operation, verb.runs_here
    );
    match remote_client_slots::try_remote_dag_operations(verb.operation, operands, host) {
        Ok(status) => RunVerdict {
            status,
            message: None,
        },
        Err((operand, cause)) => RunVerdict {
            status: 2,
            message: Some(remote_client_unavailable_message(
                verb,
                operand,
                &cause,
                write_remote_client_unavailable_receipt(&cause),
            )),
        },
    }
}

/// The refusal a remote request answers when the remote client cannot be asked: the cause's
/// wire word and detail, where its receipt is, and that nothing ran here.
fn remote_client_unavailable_message(
    verb: RemoteVerb,
    operand: &str,
    cause: &RemoteClientUnavailable,
    receipt: Result<std::path::PathBuf, String>,
) -> String {
    let receipt = match receipt {
        Ok(path) => format!("receipt {}", path.display()),
        Err(why) => format!("no receipt was written: {why}"),
    };
    format!(
        "gunbc {}: REFUSED: remote-client-unavailable ({}): {}; {operand} was not sent and nothing ran on this host; {receipt}. {}",
        verb.operation,
        cause.word(),
        cause.detail(),
        verb.runs_here
    )
}

#[cfg(test)]
mod test_route_tests {
    use super::{target_invocation_host::TestInvocationOptions, test_placement};
    use crate::gunbc_cli_dispatch_surface::CliTestPlacement;

    #[test]
    fn the_shipped_registry_and_environment_reach_test_placement() {
        let batch = TestInvocationOptions {
            operands: vec![
                "//gunbc/instruments:clippy".into(),
                "//test/claim/a:all".into(),
            ],
            hermetic: false,
            wet: false,
            record: false,
            fixture_store: None,
            source_roots: vec!["./src/v2/".into()],
            eval_step_standing: false,
            dry_run: false,
        };
        let route = |env: &dyn Fn(&str) -> Option<String>| test_placement(&batch, false, None, env);
        assert_eq!(*route(&|_| None), CliTestPlacement::CliTestRemote);
        for (key, value) in [
            ("GUNBC_TEST_ROUTE", "local"),
            ("GUNBC_WORKSPACE_ROOT", "/tmp"),
            ("GITHUB_ACTIONS", "true"),
        ] {
            assert_eq!(
                *route(&|name| (name == key).then(|| value.to_string())),
                CliTestPlacement::CliTestHere
            );
        }
    }

    /// THE RULING'S CONTROL: a remote client that cannot be asked is a typed refusal naming its
    /// cause, its receipt and that nothing ran here -- never a local run.
    #[test]
    fn an_unavailable_remote_client_is_a_typed_refusal_with_its_receipt() {
        let cause = super::RemoteClientUnavailable::IdentityFileAbsent {
            path: "/nowhere/key".to_string(),
        };
        let text = super::remote_client_unavailable_message(
            super::RemoteVerb::TEST,
            "//test/claim/a_witness:all",
            &cause,
            Ok(std::path::PathBuf::from(
                ".gunbc-remote-receipts/receipt-1-0",
            )),
        );
        assert!(
            text.contains("REFUSED: remote-client-unavailable (identity-file-absent)"),
            "{text}"
        );
        assert!(text.contains("/nowhere/key"), "{text}");
        assert!(text.contains("nothing ran on this host"), "{text}");
        assert!(
            text.contains("receipt .gunbc-remote-receipts/receipt-1-0"),
            "{text}"
        );
        let unwritten = super::remote_client_unavailable_message(
            super::RemoteVerb::TEST,
            "//test/claim/a_witness:all",
            &cause,
            Err("read-only".to_string()),
        );
        assert!(
            unwritten.contains("no receipt was written: read-only"),
            "{unwritten}"
        );
    }

    /// The compile verb's refusal names its own verb and what runs it here, never the test verb's.
    #[test]
    fn an_unavailable_remote_client_refuses_a_compile_check_in_its_own_words() {
        let cause = super::RemoteClientUnavailable::IdentityUnconfigured;
        let text = super::remote_client_unavailable_message(
            super::RemoteVerb::COMPILE,
            "dag/gunbc/a.dag",
            &cause,
            Ok(std::path::PathBuf::from(
                ".gunbc-remote-receipts/receipt-2-0",
            )),
        );
        assert!(
            text.starts_with(
                "gunbc compile: REFUSED: remote-client-unavailable (identity-unconfigured)"
            ),
            "{text}"
        );
        assert!(
            text.contains("dag/gunbc/a.dag was not sent and nothing ran on this host"),
            "{text}"
        );
        assert!(
            text.contains("--local checks here, and --output-dir emits here"),
            "{text}"
        );
        assert!(!text.contains("--wet"), "{text}");
    }
}

pub fn run_verb(
    source_roots: &[String],
    native: bool,
    functions: &[String],
    entry: Option<&str>,
    dry_run: bool,
    args: &[String],
) -> RunVerdict {
    if source_roots.is_empty() {
        return RunVerdict::error(1, "provide at least one --source-root");
    }
    match pre_entry_phase::timed(
        "workspace_discovery",
        pre_entry_phase::PhaseScale::Closure,
        || bind_process_workspace_root(source_roots),
    ) {
        Ok((root, basis)) => eprintln!("[workspace-root] {} {}", basis.wire(), root.display()),
        Err(cause) => return RunVerdict::error(2, cause),
    }

    use crate::gunbc_cli_dispatch_surface::{cli_run_route, CliRunRoute};
    let functions: Vec<String> = match cli_run_route(
        native,
        dry_run,
        Rc::new(functions.iter().cloned().collect()),
    )
    .as_ref()
    {
        CliRunRoute::CliRunRefused { reason } => return RunVerdict::error(2, reason),
        CliRunRoute::CliRunNative => {
            let Some(entry) = entry else {
                return RunVerdict::error(2, "--entry <file.dag> is required");
            };
            return match native_lane_runner::run_native_cli_entry(source_roots, entry, args) {
                Ok(status) => RunVerdict {
                    status,
                    message: None,
                },
                Err(cause) => RunVerdict::error(2, cause),
            };
        }
        CliRunRoute::CliRunFunctions { names } => names.iter().cloned().collect(),
    };
    let run_args = match parse_run_arg_specs(args) {
        Ok(parsed) => parsed,
        Err(cause) => return RunVerdict::error(2, cause),
    };
    let Some(entry) = entry else {
        return RunVerdict::error(2, "--entry <file.dag> is required.");
    };
    let store = match resolved_program_store_beside_running_binary() {
        Ok(store) => store,
        Err(cause) => return RunVerdict::error(cause.exit_status(), cause),
    };
    let (graph, ctx, _) = match load_entry_for_functions(
        &EntrySession::per_entry(source_roots),
        ProgramEntry::Path(entry),
        &functions,
        execution_mode_for(None, false, dry_run),
        store.as_deref(),
        None,
    ) {
        Ok(loaded) => loaded,
        Err(cause) => {
            let what = match cause {
                LoadEntryRefusal::Resolve(_) => "resolve failed",
                LoadEntryRefusal::Store(_) | LoadEntryRefusal::WrongAccount(_) => "run refused",
            };
            return RunVerdict::error(
                cause.exit_status(),
                format!("{what} for {entry}\n  cause: {cause}"),
            );
        }
    };

    // Resolve every designation before performing any effect. Stop on the
    // first failure, since later functions can depend on earlier effects.
    let verdict = match command_function_designations(&ctx, entry, &functions) {
        Err(cause) => RunVerdict::error(
            1,
            format!(
                "running `{}` in {entry}\n  cause: {cause}",
                cause.function()
            ),
        ),
        Ok(names) => {
            let mut result = RunVerdict {
                status: 0,
                message: None,
            };
            for name in names {
                result = run_one_function(&ctx, &name, entry, &run_args);
                if result.status != 0 {
                    break;
                }
                if let Some(message) = result.message.take() {
                    eprintln!("{message}");
                }
            }
            result
        }
    };
    // CLI only. The binary exits immediately. Releasing the in-memory
    // graph here cost 27s after the verdict on the mtcollins1 SOL watcher.
    std::mem::forget(ctx);
    std::mem::forget(graph);
    verdict
}

fn run_one_function(
    ctx: &crate::v1_interpreter::InterpContext,
    function: &str,
    entry_file: &str,
    run_args: &[(String, String)],
) -> RunVerdict {
    match run_named_function(ctx, function, run_args) {
        Ok(value) => {
            match http_ingress_host::ingress_answer(&value, ctx) {
                http_ingress_host::IngressAnswer::NotABinding => {}
                http_ingress_host::IngressAnswer::Refused(reason) => {
                    return RunVerdict {
                        status: 2,
                        message: Some(format!("REFUSED: ingress binding `{function}`: {reason}")),
                    }
                }
                http_ingress_host::IngressAnswer::Bound(binding) => {
                    let (status, message) = http_ingress_host::realize(ctx, binding);
                    return RunVerdict {
                        status,
                        message: Some(message),
                    };
                }
            }
            match cli_wire_outcome(classify_cli_wire(&value, ctx), function) {
                Some(outcome) => {
                    if let Some(bytes) = outcome.stdout {
                        use std::io::Write;
                        let mut out = std::io::stdout();
                        if let Err(err) = out.write_all(bytes.as_bytes()).and_then(|()| out.flush())
                        {
                            return RunVerdict {
                                status: 1,
                                message: Some(format!(
                                    "error: `{function}` rendered {} bytes that could not be \
                                     written to stdout.\n  cause: {err}\n  status: refused — \
                                     exiting nonzero rather than reporting success for an \
                                     answer the operator never received.",
                                    bytes.len()
                                )),
                            };
                        }
                    }
                    RunVerdict {
                        status: outcome.status,
                        message: outcome.message,
                    }
                }
                None => {
                    let (status, message) =
                        exit_status_for_class(classify_exit(&value, ctx), function);
                    RunVerdict { status, message }
                }
            }
        }
        Err(NamedFunctionRefusal::ArgumentRefused(message)) => RunVerdict {
            status: 2,
            message: Some(format!("error: {message}")),
        },
        Err(NamedFunctionRefusal::FunctionAbsent) => RunVerdict {
            status: 1,
            message: Some(format!(
                "error: evaluating {function} in {entry_file}\n  cause: no function \
                 `{function}` is declared in the loaded closure"
            )),
        },
        Err(NamedFunctionRefusal::EvaluationFailed(err)) => RunVerdict {
            status: 1,
            message: Some(format!(
                "error: evaluating {function} in {entry_file}\n  cause: {err:?}"
            )),
        },
    }
}

#[cfg(test)]
mod run_route_mode_tests {
    use super::run_one_function;
    use crate::cli_run;
    use crate::v1_compiler_compile::{compile_to_resolved, SourceFile};
    use crate::v1_interpreter::{ExecutionMode, InterpContext};
    use std::rc::Rc;

    // The boundary flag-to-mode decision itself is exercised, total, in
    // `cli_run::claim_execution::execution_mode_for_tests` (the single shared authority). What is
    // left HERE is the inhabitance: that the WET route the `run` verb actually builds DISPATCHES a
    // mocked shell effect rather than surfacing the typed unbound-mock refusal (the Hermetic claim
    // route's refusal discipline lives with the `gunbc test` route now --
    // gunbc.plans.claim_execution_consolidation).

    // A claim whose effect is MOCKED (a mockable shell operation) but carries NO `mock_response` —
    // an unbound mock. The shell argv is a NONEXISTENT ABSOLUTE path so that a Wet attempt to
    // dispatch it can only fail at spawn and touch nothing real (quick-newt: demonstrate the fall-
    // through without executing a live host effect).
    const FIXTURE_PATH: &str = "fixture/claim_run_route.dag";
    const FIXTURE_SRC: &str = "module fixture.claim_run_route\n\nservice fixture.ClaimRoute {\n  operation UnboundEffect {\n    output { success: Bool from \"exit_success\" }\n    transport shell { argv: [\"/nonexistent/gunbc-claim-route-probe\"] }\n  }\n}\n\nfn witness() -> Bool {\n  let r = fixture.ClaimRoute.UnboundEffect()\n  r.success\n}\n";

    fn fixture_sources() -> Vec<Rc<SourceFile>> {
        vec![Rc::new(SourceFile {
            path: FIXTURE_PATH.to_string(),
            content: FIXTURE_SRC.to_string(),
        })]
    }

    // DISCRIMINATING CONTROL: the SAME function and the SAME unbound mocked effect, evaluated under
    // WET, is DISPATCHED rather than refused — it does NOT take the typed-refusal (`NoMockResponse`)
    // path the Hermetic claim route takes on this fixture. Host-safe: the argv is a nonexistent
    // absolute path, so the Wet attempt fails at spawn and evaluates to `success:false`, never
    // performing a real effect.
    #[test]
    fn wet_route_dispatches_the_same_unbound_effect_instead_of_refusing() {
        let mode =
            cli_run::execution_mode_for(None, /*is_claim*/ false, /*dry_run*/ false);
        assert!(
            matches!(mode, ExecutionMode::Wet),
            "an ordinary (non-claim, non-dry) run must be Wet"
        );

        let resolved = compile_to_resolved(Rc::new(fixture_sources().into()));
        let ctx = InterpContext::new(
            resolved.graph.as_ref().expect("fixture graph"),
            resolved.source_indices.clone(),
            mode,
        );
        let verdict = run_one_function(&ctx, "witness", "f.dag", &[]);
        let message = verdict.message.clone().unwrap_or_default();
        // The discriminator is the typed refusal, not the exit code: under Wet the REAL transport is
        // attempted (the shell spawn at the nonexistent absolute path fails and evaluates to a normal
        // dispatch outcome), so the run does NOT surface the `NoMockResponse` typed refusal that the
        // Hermetic claim route produces on the identical fixture. (The exit code is not asserted: a
        // dispatch failure may surface as a caught panic or a failed verdict; either
        // way it is not the typed unbound-mock refusal — that is what this control pins.)
        assert!(
            !message.contains("NoMockResponse"),
            "the Wet route must DISPATCH the effect, not refuse it for an unbound mock (that \
             fail-closed refusal is produced only by the Hermetic claim mode); got: {message}"
        );
    }
}

fn report_pre_entry_phases(
    resolve_inclusive: std::time::Duration,
    source_roots: &[String],
    closure_files: Option<usize>,
) {
    use pre_entry_phase::{record, take_lines, PhaseScale};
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

/// THE REUSE ARM'S PRE-ENTRY RECEIPT: the same shape as the resolve arm's -- its phase lines, its
/// populations, its CPU and peak-RSS at the sampling point -- with the two phases the reuse actually
/// paid, each under its own name. `stored_program_lookup`, inclusive from the origin the miss path
/// measures its resolve from: the scope fold, the read-set check (which re-reads every file the
/// recorded resolve read, to recompute its content digest -- this run's disk is part of the reuse's
/// cost, not a free validity test), and the read and decode of the stored product. `stored_program_
/// load`: handing that graph to the evaluator. Nothing else is recorded, because nothing else
/// happened: no closure stage ran and no typecheck computed. The names a restart must NOT carry
/// (`resolve_entry_graph_inclusive`, `closure_typecheck`) are absent by construction, not by erasure.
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

/// THE TAIL EVERY PRE-ENTRY RECEIPT CARRIES, shared by the resolve arm and the reuse arm so the two
/// arms of one comparison differ only in the phases they record: the populations (the indexed pool,
/// the demand-acquired set, the resolved graph's source-index size) and the process's own CPU and
/// peak RSS at this sampling point (getrusage RUSAGE_SELF -- a peak, not a resting size).
fn report_pre_entry_populations_and_cpu(source_roots: &[String], closure_files: Option<usize>) {
    // POPULATIONS beside the times: `pool_modules` is the whole-tree indexed pool
    // (or `refused` when that index was never built — demand-acquired `gunbc run`
    // does not walk it). `demand_acquired_modules` is the layout-closure set.
    // `closure_files` is the resolved graph's source-index size.
    let pool_modules = pre_entry_phase::pool_module_count(source_roots)
        .map_or("refused".to_string(), |n| n.to_string());
    let demand =
        pre_entry_phase::demand_acquired_modules().map_or("refused".to_string(), |n| n.to_string());
    let closure = closure_files.map_or("refused".to_string(), |n| n.to_string());
    eprintln!(
        "[pre-entry] population pool_modules={pool_modules} closure_files={closure} demand_acquired_modules={demand}"
    );
    // CPU beside wall: a phase whose wall exceeds the process's CPU is waiting, not computing.
    let mut usage = std::mem::MaybeUninit::<libc::rusage>::uninit();
    // SAFETY: getrusage writes a full rusage into the pointer on success, which is checked.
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

/// THE ONE body for `gunbc compiler-identity` (remote-compile-reuses-the-compiler-build L2). It is a
/// thin delegation to the single shared derivation `native_product_cache::derive_producer_identity_for_subject`
/// (the whole-source-subject observation + the one `compiler_identity_from_causes` fold). It takes only
/// the tree to observe and the observed toolchain -- derive-never-pass-in: there is no caller-chosen
/// identity here. The restricted remote-compile route reaches it via the CLI subcommand and keys
/// `NativeCompilerArtifactRequest` on its output.
pub fn compiler_identity_for_subject(
    subject_root: &std::path::Path,
    toolchain: &str,
) -> Result<String, String> {
    native_product_cache::derive_producer_identity_for_subject(subject_root, toolchain)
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
        // Non-variant returns: render the actual value (symbols resolve to their
        // interned names via the active context) instead of an opaque "<non-variant>".
        // This makes `--function`-run diagnostics — e.g. a helper returning a
        // diagnostic reason Symbol — legible instead of blind.
        other => ExitClass::NotProcessExit {
            type_name: ctx.format_value(other),
        },
    }
}

/// The SINGLE AUTHORITY for reading a `.dag` `CliWireResponse` value, sitting beside
/// `classify_exit` for the same gunbc.design_argument::single_authority reason: the driver seam in `main.rs` must turn that value
/// into bytes on stdout and a process exit code, and reimplementing the match there would
/// fork the one place that knows the variant shape.
///
/// `gunbc.cli_wire` declares
/// `CliWireResponse = CliWirePrintable { bytes: String, exit: ProcessExit }
///                  | CliWireUnprintable { cause: NonEmptyStr }`.
///
/// Why a host reader is needed at all: `gunbc.scm.render` already produces this value
/// (`scm_log_cli_response`, `scm_status_cli_response`), and outside its witness test NOTHING
/// consumes it -- the answer is computed and discarded, which is the unwired-renderer state
/// `gunbc.cli_dispatch_surface` records. The idiomatic instrument shape cannot stand in for
/// this: `fn check(..) -> ProcessExit` can only emit text through `exit_failure`'s reason, so
/// it cannot print a log or a status on SUCCESS.
pub enum CliWireClass {
    /// Bytes to write, and the exit the same response carries.
    Printable { bytes: String, exit: ExitClass },
    /// The renderer refused to produce bytes; `cause` is `NonEmptyStr` in the model.
    Unprintable { cause: String },
    /// Not a `CliWireResponse` at all — reported with what it actually was.
    NotCliWire { type_name: String },
    /// Nominally a `CliWireResponse`, but its payload does not match the declared shape.
    ///
    /// This is a SEPARATE arm from `NotCliWire` because the two send the caller to different
    /// remedies, and folding them together mis-reported the defect. `NotCliWire` means "ask the
    /// other classifier" — the value is some other type and `ProcessExit` may well accept it. A
    /// malformed wire response has already ANSWERED the type question: the value says it is a
    /// `CliWireResponse`, so falling through to `classify_exit` produces the diagnosis "this is
    /// not a ProcessExit", which is true and useless — it names the type the value never claimed
    /// to be, and hides that the value claimed a type it does not inhabit. Review 5085479276 on
    /// gunbc#9864 found this; the five original tests all constructed an already-classified
    /// `CliWireClass`, so none of them executed this boundary at all.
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
                // A MISSING FIELD IS NOT AN EMPTY ANSWER. Defaulting `bytes` to "" here would
                // print nothing and exit 0 — a fabricated plausible output (gunbc.design_argument::fail_closed) — so both
                // fields must be present and of the declared shape or this is not a printable
                // response at all.
                let bytes = match ctx.field(fields, "bytes") {
                    Some(Value::Str(s)) => s.to_string(),
                    _ => {
                        return CliWireClass::MalformedCliWire {
                            detail: "CliWirePrintable{bytes: <absent or not a String>}".to_string(),
                        }
                    }
                };
                // PRESENT IS NOT THE SAME AS VALID, and accepting the field merely because it
                // exists was the remaining hole. `classify_exit` answers `NotProcessExit` for a
                // value that is not an exit at all, and routing that into `Printable` meant
                // `cli_wire_outcome` set `stdout: Some(bytes)` and then exited 2 -- so the host
                // PRINTED bytes carried by a value that does not inhabit the declared wire shape,
                // and a consumer reading stdout got partial output from a refused response. That is
                // the fabricated plausible output gunbc.design_argument::fail_closed forbids, reached by a value
                // claiming a type it does not inhabit. Found by review 58518 on gunbc#9864.
                //
                // Only a real exit keeps the response printable; anything else is a malformed
                // payload and refuses with nothing on stdout.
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
                    // `cause` is declared NonEmptyStr, so an empty or absent one means the
                    // value did not come from the modeled constructor.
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

/// What the host must DO about a `CliWireResponse`: bytes to write, a status to exit with, and
/// the message that explains a refusal.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct CliWireOutcome {
    pub status: i32,
    pub message: Option<String>,
    /// Bytes to write to stdout verbatim. `None` means write nothing — never "write an empty
    /// string and call it an answer".
    pub stdout: Option<String>,
}

/// TOTAL map from a `CliWireClass` to what the host does, pure for the same reason
/// `exit_status_for` is pure: the impure version of this decision drops cases. It lives in the
/// lib rather than beside the driver in `main.rs` because `main.rs` is a BIN target -- the
/// `rust-unit-tests` job runs `cargo test -p v1-compiler --lib`, so a test written next to the
/// driver would be compiled by clippy and executed by nobody.
///
/// `NotCliWire` deliberately yields no outcome (`None`): that is not a failure, it is "this
/// value is not a wire response", and the caller must fall through to `classify_exit` so every
/// pre-existing `ProcessExit` entry keeps behaving exactly as before. `MalformedCliWire` is the
/// opposite and must NOT fall through: the value already claimed the wire type, so the fall-through
/// would answer a question nobody asked ("it is not a ProcessExit") while the real defect — a value
/// claiming a type it does not inhabit — went unreported.
pub fn cli_wire_outcome(class: CliWireClass, function: &str) -> Option<CliWireOutcome> {
    match class {
        CliWireClass::Printable { bytes, exit } => {
            let (status, message) = exit_status_for_class(exit, function);
            Some(CliWireOutcome {
                status,
                message,
                // An empty render is written as nothing rather than suppressed as an error:
                // a document with no lines is a legitimate answer (an empty log), and the
                // exit the same response carries is what says whether it succeeded.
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
        // A malformed wire response REFUSES here rather than falling through. Returning `None`
        // would send the caller to `classify_exit`, which reports "not a ProcessExit" — a true
        // statement about a type the value never claimed, in place of the actual defect. Exit 2
        // matches the other shape refusal (`NotProcessExit`): the program is wrong, not the run.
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

/// Native programs, wire responses and ordinary functions must agree on
/// the exit byte. Keep the diagnostic for a literal zero failure code.
pub fn exit_status_for_class(class: ExitClass, function: &str) -> (i32, Option<String>) {
    match class {
        ExitClass::Success => (0, None),
        ExitClass::Failure { code, reason } => {
            let status = crate::std_process::failure_exit_status(code.into()) as i32;
            if code != 0 {
                return (status, reason);
            }
            let reason = reason
                .map(|r| format!("\n  reason: {r}"))
                .unwrap_or_default();
            (
                status,
                Some(format!(
                    "error: `{function}` returned ExitFailure with code 0, which claims failure \
                 and reports success.\n  status: refused — exiting 1 rather than honoring a \
                 status that contradicts its own variant.{reason}"
                )),
            )
        }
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

// ------------------------------------------------------------------------------------------------
// THE CLASSIFIER BOUNDARY, WHICH NOTHING PREVIOUSLY EXECUTED. Every test in the module above starts
// from an ALREADY-CLASSIFIED `CliWireClass`, so classify_cli_wire itself — the step that decides
// whether a returned value is a wire response, some other type, or a wire response that lies about
// its shape — had no coverage at all. Review 5085479276 on gunbc#9864 found that, and it is the
// reason a malformed response was reported as "not a ProcessExit".
//
// These build real interpreter values, so the discriminating fact is the classification and not a
// constructor call.
// ------------------------------------------------------------------------------------------------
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

    // THE POSITIVE CONTROL. Without it every refusal assertion below is satisfied by a classifier
    // that refuses unconditionally.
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

    // A DIFFERENT TYPE IS STILL A FALL-THROUGH, and this is the case that must NOT become
    // malformed: a plain ProcessExit return is how every pre-existing entry point behaves, and
    // classifying it as a broken wire response would break all of them.
    #[test]
    fn a_process_exit_is_not_a_wire_response_and_falls_through() {
        let c = ctx();
        assert!(is_not_wire(&classify_cli_wire(&exit_success(&c), &c)));
        assert!(is_not_wire(&classify_cli_wire(
            &str_value("just a string"),
            &c
        )));
    }

    // THE FOUR MALFORMED SHAPES. Each names the wire type and then fails to inhabit it, so each
    // must refuse HERE rather than be handed to the ProcessExit classifier.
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

    // A PRESENT-BUT-INVALID EXIT IS MALFORMED, NOT PRINTABLE. This is the case review 58518 found:
    // the field exists, so the earlier version accepted it and let the host print `bytes` before
    // exiting 2 on the shape error. The assertion that nothing reaches stdout is the one that
    // matters -- a classification that stayed `Printable` would still refuse, but only AFTER
    // emitting untrusted partial output.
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

    // AND THE REFUSAL REACHES THE HOST. A malformed class that still yielded `None` would leave the
    // fall-through in place and this whole arm decorative.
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

    /// The response carries its own exit, so a rendered answer can still fail — a log of a
    /// repository that could not be loaded prints its refusal lines AND exits nonzero.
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

    /// The gunbc.design_argument::fail_closed arm: a renderer that refused must not read as an empty successful answer.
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

    /// A non-wire value yields NO outcome, so the driver falls through to classify_exit and
    /// every pre-existing ProcessExit entry behaves exactly as it did before this binding.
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

    /// Inherited from the driver's own refusal: a variant that claims failure while reporting
    /// success is refused rather than honored.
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

#[derive(Clone)]
pub struct DiscoveryRow {
    pub label: String,
    pub entry: String,
    pub function: String,
    /// Declared live-tree disposition of this row's ENTRY file (`std.live_tree`):
    /// `true` = ReadsLiveTree (undeclared defaults here, fail-closed — never
    /// predict-skip), `false` = declared SubstrateInputsOnly (selection-eligible).
    pub reads_live_tree: bool,
}

fn proc_status_kb_field(prefix: &str) -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    let line = status.lines().find(|l| l.starts_with(prefix))?;
    let kb: u64 = line.split_whitespace().nth(1)?.parse().ok()?;
    Some(kb.saturating_mul(1024))
}

/// Current resident set from `/proc/self/status` VmRSS, in bytes.
pub fn current_rss_bytes() -> Option<u64> {
    proc_status_kb_field("VmRSS")
}

/// Return freed-but-retained heap to the OS, and report how much came back.
///
/// WHY THIS IS A MEASUREMENT AND NOT ONLY A FIX. The fold's resident set climbs from 9.7GB to
/// 15.5GB across ten thousand claims while only TWO individual claims grow it by more than
/// 256MB. So the growth is diffuse — roughly half a megabyte per claim that never comes back —
/// and diffuse growth has two candidate causes with opposite remedies: memory still LIVE
/// (something retains per-claim state across claims, which is a defect in the fold) or memory
/// freed but not RETURNED (glibc keeps the arena, which is an allocator behaviour and not a
/// leak at all).
///
/// Those two are indistinguishable from RSS alone, and guessing between them is how a real
/// retention gets papered over by a trim that appears to work. `malloc_trim` distinguishes
/// them by construction: it can only release memory the allocator already considers free, so
/// what it gives back is exactly the freed-but-retained half, and what it does NOT give back
/// is live. Reporting the reclaimed figure therefore answers the question in the same motion
/// as it acts on it — a large number says the fold was fine and glibc was hoarding, a small
/// one says something is genuinely held and the trim is not the fix.
///
/// Returns the kibibytes reclaimed, or None where the call does not exist. It is glibc-only;
/// musl and macOS have no equivalent and get None rather than a fabricated zero, because zero
/// is a real measurement here (nothing was retained) and must not also mean "not measured".
fn trim_retained_heap() -> Option<u64> {
    #[cfg(all(target_os = "linux", target_env = "gnu"))]
    {
        let before = current_rss_bytes()? / 1024;
        // SAFETY: malloc_trim takes a pad in bytes and touches only allocator bookkeeping. It
        // does not invalidate any live pointer, which is precisely why it cannot release live
        // memory and therefore why its result is readable as a measurement.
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

/// This process's OWN peak resident set (high water mark) in bytes.
///
/// Authority: `dag/extdeps/posix/rusage.dag` for the interface and `dag/extdeps/linux/rusage.dag`
/// / `dag/extdeps/darwin/rusage.dag` for the `ru_maxrss` unit (kibibytes / bytes).
///
/// Linux reads `/proc/self/status` VmHWM, NOT `getrusage(RUSAGE_SELF).ru_maxrss`: Linux seeds
/// `ru_maxrss` at exec from the high-water of the address space the exec replaced, so a process
/// spawned from a large parent reads the parent's peak. VmHWM belongs to the mm the exec created.
/// The ledger row is `gunbc.recurring_failure_mode`
/// `a_child_peak_resident_inherits_the_predecessor_address_space`; the control is
/// `peak_resident_inheritance_control_tests`. macOS keeps `getrusage` (the portable call,
/// with the unit answered per implementation); whether its `ru_maxrss` is inherited across exec
/// is unverified. Hosts other than Linux and macOS are unmodeled and answer `None`. Missing readings are `None`, never a fabricated zero.
pub fn peak_rss_vhwm_bytes() -> Option<u64> {
    // LINUX: THE NEW ADDRESS SPACE'S OWN HIGH-WATER, NOT `ru_maxrss`. Linux seeds a process's
    // `ru_maxrss` at exec from the high-water of the address space it replaces, so a process spawned
    // from a large parent reads the parent's peak (`gunbc.recurring_failure_mode`
    // `a_child_peak_resident_inherits_the_predecessor_address_space`). `VmHWM` belongs to the mm the
    // exec created and is not inherited. A missing field is None, never a fabricated zero.
    #[cfg(target_os = "linux")]
    {
        proc_status_kb_field("VmHWM").filter(|b| *b > 0)
    }
    #[cfg(target_os = "macos")]
    {
        peak_rss_getrusage_bytes()
    }
    // Unmodeled hosts (the BSDs report kibibytes) refuse: no unit is guessed.
    #[cfg(not(any(target_os = "linux", target_os = "macos")))]
    {
        None
    }
}

#[cfg(target_os = "macos")]
fn peak_rss_getrusage_bytes() -> Option<u64> {
    // SAFETY: `ru` is a live, fully-owned zeroed `rusage`; `getrusage` only writes it.
    let mut ru: libc::rusage = unsafe { std::mem::zeroed() };
    let rc = unsafe { libc::getrusage(libc::RUSAGE_SELF, &mut ru) };
    if rc != 0 || ru.ru_maxrss <= 0 {
        return None;
    }
    // Darwin reports bytes (extdeps.darwin.rusage).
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
    // The ROW head, not the bare constructor name: `CommitWitnessClaim {` also opens the coproduct
    // declaration and every pattern-match arm over it, and one such arm's window happens to reach a
    // prose `entry:` literal in a neighbouring note. A row is always a `check:` field of a
    // `CommitCheckEnrollment`, so that prefix is the identity of a row rather than a guess about it.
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

#[cfg(test)]
/// The contradictory-intersection wall's pure decision: which frozen (entry, qualified-name)
/// rows also name an identity enrolled in an executing witness roster. Pure and side-effect-free
/// so the intersection can be tested without a checkout.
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

#[cfg(test)]
fn expected_red_freeze_intersection(
    frozen_qualified: &[(String, String)],
    expected_red_roster: &HashSet<String>,
) -> Vec<(String, String)> {
    executing_roster_freeze_intersection(frozen_qualified, expected_red_roster)
}

#[cfg(test)]
fn route_gap_freeze_intersection(
    frozen_qualified: &[(String, String)],
    route_gap_roster: &HashSet<String>,
) -> Vec<(String, String)> {
    executing_roster_freeze_intersection(frozen_qualified, route_gap_roster)
}

#[cfg(test)]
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

#[cfg(test)]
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

#[cfg(test)]
fn quoted_after_field(text: &str, field: &str) -> Option<String> {
    let at = text.find(field)? + field.len();
    let open = text[at..].find('"')? + at + 1;
    let close = text[open..].find('"')? + open;
    Some(text[open..close].to_string())
}

#[cfg(test)]
fn bracket_list_after_field(text: &str, field: &str) -> Option<String> {
    let at = text.find(field)? + field.len();
    let open = text[at..].find('[')? + at;
    let close = text[open..].find(']')? + open;
    Some(text[open + 1..close].to_string())
}

#[cfg(test)]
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

#[cfg(test)]
/// Phase 0(b): every deferred witness row must name an executing consumer (explicit roster, or a
/// fixture roster), and — since 2026-08-04 — a broad `OfflineLocalRecipe` path policy is no longer
/// an answer on its own. A row that policy claims is admitted only while it sits in the frozen
/// legacy population (`gunbc.witness.witness_deferral_freeze`); anything new refuses.
/// The freeze is a MONOTONE debt contract, and this is what makes that a wall rather than a
/// convention. The forward and backward identity joins keep the roster honest about the tree, but
/// neither stops an author appending a row in the same change that adds the witness — which is the
/// original escape hatch one level up, now with a typed carrier. So the roster's identity set may
/// only SHRINK relative to the diff baseline.
///
/// Fail-closed on the baseline itself: an unresolvable base ref REFUSES rather than proceeding
/// unchecked, because "I could not read the baseline" and "the baseline permits this" are different
/// states. The one non-refusing arm is the base ref resolving while the roster file is ABSENT from
/// it — that is the change introducing the freeze, where "may only shrink" has nothing to shrink
/// from; it is decidable, it is reachable exactly once, and every later PR sees the file at base.
///
/// WHAT THIS GATE CONSUMES, and the two forks it took to get here. `gunbc.diff_baseline` is the
/// single authority for what a run compares against — it exists as "the de-fork of the origin/main
/// policy-as-literal". This gate originally hardcoded `origin/main`, which is that fork at the
/// SOURCE. The first repair deleted the literal but then imposed `merge-base(base, HEAD)` on every
/// arm, which is the same fork one member over — at the RELATION. Both are the same underlying
/// defect: consuming an untyped baseline STRING where the authority resolves a comparison WINDOW.
/// So the carrier that crosses the seam is `FloorDiffComparisonReadout`: resolved base, resolved
/// head, and the relation between them, with the mode as the discriminator so no consumer can pick
/// a relation for itself.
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

/// THE BASE-TREE COMMIT AS A TYPE ONLY THE RESOLVER CAN BUILD
/// (`gunbc.recurring_failure_mode` `a_roster_edit_judged_against_the_base_tip_not_the_merge_base`).
/// A base-side reader takes `&BaseTreeCommit`, never a `&str`, and the field is private to this
/// module, so the only constructor is `resolve`, which applies the comparison's relation: the base
/// ref under two-dot, the departure point under merge-base. The tip string `base_ref()` returns does
/// not type-check at a reader. The limit is explicit: a consumer may still hand any ref to git
/// directly, outside these readers, which is why this is a ceiling-3 guarantee and not ceiling 4.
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

    /// Two-dot compares the exact base; merge-base compares the commit the head departed from.
    /// The match may never grow a default: imposing merge-base on a two-dot arm passes growth on a
    /// rewritten push, and reading the tip on a merge-base arm attributes the base's own later
    /// edits to the change. Each refusal carries a typed cause and never degrades to a ref.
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

/// THE COMPARISON WINDOW, as the seed sees it. Mirrors `FloorDiffComparisonReadout` arm for arm;
/// the mode is a variant rather than a flag because it selects which commit the base side is read
/// at, and a bool would let a caller forget to ask.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FreezeBaselineComparison {
    /// Two-dot: the endpoints are compared directly. `PushBefore` and `ExactReplayBoundary` are
    /// this, and for them the base is EXACT — imposing a merge base here is what passes real
    /// growth on a rewritten push.
    Direct {
        base: String,
        head: String,
        kind: String,
    },
    /// Three-dot: the comparison is against the point the head departed the base from, so a base
    /// that moves after the subject is fixed does not change the verdict.
    MergeBase {
        base: String,
        head: String,
        kind: String,
    },
}

impl FreezeBaselineComparison {
    /// The base REF as the authority named it. For printing and locating only: it is not a tree.
    /// A reader that needs base-side content takes `resolve_window`'s `base_tree`, because under
    /// merge-base mode this ref's tree carries every change the base made after the head departed.
    pub(crate) fn base_ref(&self) -> &str {
        match self {
            Self::Direct { base, .. } | Self::MergeBase { base, .. } => base,
        }
    }

    #[cfg(test)]
    /// THE BASE COMMIT, with the relation applied: the one place the arm is read for a tree
    /// (`comparison_window::resolve`).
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

#[cfg(test)]
/// The gate against an explicit repository root and an explicit comparison — the grain the controls
/// execute, so every arm can be proven against a hermetic git history instead of being asserted
/// about the live tree, whose history no test may author.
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
    // THE BASELINE COMMIT is the window's base tree: the relation is applied once, by the
    // comparison itself, for this gate and every floor base-tree reader alike.
    let window = comparison
        .resolve_window(root)
        .map_err(|cause| located(format!("WITNESS ADMISSION REFUSAL {cause} (frozen path-deferral roster: a monotone debt contract, so growth cannot be ruled out)")))?;
    let baseline_commit = window.base_tree().as_str().to_string();
    let head_commit = window.head().to_string();

    // THE CURRENT SIDE IS THE SELECTED HEAD, not an ambient one, and this runs BEFORE any arm that
    // can permit. Reading the live filesystem keeps an uncommitted local roster edit in scope (the
    // check must catch a row added but not yet committed), so the coherence is established rather
    // than assumed: the workspace must BE at the resolved head. An exact replay whose head is some
    // other commit therefore refuses instead of silently answering about whatever is checked out.
    //
    // ORDER IS LOAD-BEARING, and it was wrong when this wall first landed. The confirmed-absence
    // arm below returns `Ok` — a PERMIT — and it sat above this check, so a comparison whose
    // baseline predates the freeze file was blessed without ever establishing which tree was being
    // adjudicated. Discriminating history: base B has no roster, selected head H introduces {X},
    // the actual checkout C is some later commit carrying {X, Y}; the gate saw B lacking the roster
    // and permitted, never noticing it had answered about C rather than H. Bounded in practice
    // (today's push and PR baselines all carry the roster) but reachable through an exact replay or
    // an operator-selected historical baseline — and it contradicted the very law this check
    // states. A validation that any permitting arm can jump over is not a wall, so it is hoisted
    // above every one of them.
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
            // CONFIRMED absent at a valid commit — not a failed read. This is the change that
            // introduces the freeze, the one arm with no baseline to shrink from. Counted, never
            // silent, and unreachable once the roster is on the base branch.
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

#[cfg(test)]
/// Read the roster at a commit, distinguishing CONFIRMED ABSENCE from FAILURE TO OBSERVE.
///
/// `git show <commit>:<path>` cannot tell those apart — it exits nonzero for a path that is not in
/// the tree AND for an unreadable object, a broken repository, or an I/O failure — so treating its
/// nonzero exit as "absent, therefore the introducing change" converts ignorance into permission
/// and admits the entire current roster. `ls-tree` separates them: the command either succeeds (and
/// its emptiness is a positive fact about the tree) or it does not (and that is ignorance).
///
/// `Ok(None)` therefore means "this commit is valid and does not contain the path". Every other
/// unhappy path is an `Err`.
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
        // ls-tree says the path IS there, so a failed blob read is a real failure, never absence.
        return Err(format!(
            "WITNESS ADMISSION REFUSAL cause=FreezeBaselineUnobservable commit={commit} — \
             {WITNESS_DEFERRAL_FREEZE_AUTHORITY_REL} is present at the baseline per ls-tree but \
             its blob could not be read, so the baseline population is unknown: {}",
            String::from_utf8_lossy(&shown.stderr).trim()
        ));
    }
    Ok(Some(String::from_utf8_lossy(&shown.stdout).into_owned()))
}

#[cfg(test)]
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

#[cfg(test)]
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

/// Does this tree hold at least one `.dag` file? EXISTENCE, not inventory.
///
/// `collect_dag_files_tolerant` answers "which files" and costs the whole subtree; this answers
/// "any file" and stops at the first hit. They are different questions and the pool-root gate asks
/// this one -- collecting every file beneath a root in order to call `is_empty` on the result is
/// the copied-accumulator shape, an O(subtree) walk to settle something the first file decides.
/// Directory recursion is depth-first for the same reason: a hit anywhere ends the walk.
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

/// Tolerant of unreadable DIRECTORIES (they are skipped), never of a ledger row directory whose
/// roster cannot be derived: a legacy physical roster or an unreadable row file is returned as a
/// located refusal, because swallowing it would hand the caller a short or stale roster.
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

/// The producer entry above is repo-relative, and every resolve of it ultimately reads the
/// path **cwd-relative** (`entry_source_from_index_or_disk` does a bare `Path::is_file`).
/// The floor runs from the repo root, so that ambient dependency is invisible in production
/// — but it is not invisible under `cargo test`, whose process cwd is the crate directory:
/// the resolve then fails with `entry file does not exist`, and that refusal fires *before*
/// whatever the caller was actually asking about, masking it. `set_current_dir` is not the
/// fix; this crate's harness is multi-threaded and chdir is process-global (the race is
/// already documented at the sibling fixture tests in this file).
///
/// So locate the entry rather than assume a cwd: `process_workspace_root` is git-toplevel
/// derived, hence identical in both worlds. Every workspace-root-relative entry goes through
/// this typed boundary so the resolve sees one anchored spelling per entry —
/// alternate spellings would resolve the same closure twice.
///
/// Part of the `cli_run_runtime_workspace_root_plumbing` scaffold (see
/// `CLI_RUN_RUNTIME_WORKSPACE_ROOT_SCAFFOLD_MARKER`): it dissolves with the rest of the
/// anchoring plumbing when entry resolution stops reading cwd.
#[derive(Clone, Copy)]
struct WorkspaceRootRelativeEntry(&'static str);

const FLOOR_DISCOVERY_PRODUCER_ENTRY: WorkspaceRootRelativeEntry =
    WorkspaceRootRelativeEntry("src/v2/workflow/floor_discovery_source_authority.dag");

impl WorkspaceRootRelativeEntry {
    /// THE anchoring rule for a workspace-root-relative entry spelling: the root is HANDED IN, the
    /// spelling is joined to it, and nothing here reads the process cwd -- so "independent of where
    /// the process happens to stand" is a property of this function's shape rather than a behaviour
    /// a control has to arrange and hope nothing else disturbs. The caller supplies the root from
    /// the same authority the one load route uses for its admission checks and its resolved-program
    /// scope (`process_workspace_root`), so entry spelling, admission and reuse key cannot be
    /// anchored to two different directories (gunbc.design_argument::single_authority: one fact, one
    /// authority). Production discovery and the boundary control both go through here, so a control
    /// cannot pass a spelling production would not produce.
    fn anchored(&self, workspace_root: &std::path::Path) -> String {
        workspace_root.join(self.0).to_string_lossy().to_string()
    }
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

/// One member's result in the claim route -- the route's OWN outcome type, deliberately NOT a
/// `ClaimOutcome` variant. A member either reports what the runner evaluated, or reports the typed
/// reason its entry could not be resolved at all.
///
/// Reusing `ClaimOutcome::NotAttempted` for a resolve failure would give one name two meanings: it is
/// documented as "planned, never reached, because a sibling claim's unwind stopped the line," with
/// `halted_by` naming the claim whose panic stopped it -- which the floor and CI renderers read that
/// way. A resolve refusal is not that (`gunbc.design_argument::single_authority`), so the route carries
/// the `EntryResolveRefusal` itself and the one fold reads it by the rule the resolve authority and the
/// plan set (section 2): EVERY refusal -- a closure diagnostic, a missing entry, or an infrastructure
/// refusal -- is the ABSENCE of an observation (unobserved), the refusal's kind staying on the line as
/// the typed `outcome=` and its text as `detail=`. A resolve finding is not evidence the claim evaluated
/// and did not hold. No new public `ClaimOutcome` variant is added, so the seed's surface does not grow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ClaimMemberOutcome {
    /// The runner reached the claim and evaluated it.
    Evaluated(ClaimOutcome),
    /// The claim's entry could not be resolved; the typed refusal says what kind of failure this is.
    Unresolved(EntryResolveRefusal),
}

/// THE CLOSED OUTCOME-KIND VOCABULARY for the route's per-claim line. One name per `ClaimOutcome`
/// variant; the line prints `outcome=<name>` and NEVER Rust `Debug` output (Debug is not a schema and
/// changes whenever a field does). This is the SINGLE source -- it lives on the route, which is the
/// thing that prints the line, cross-checked against
/// `v2.workflow.floor_terminal_ledger_wire`'s `outcome_kind_roster`. `claim_batch` consumes it; it
/// owns no copy (`gunbc.design_argument::single_authority`).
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

/// One selected claim and what its evaluation observed. `module_path` is the entry's AUTHORED
/// module name (read off the `module` line by the module index), which is what the claim's label
/// is minted from (`gunbc.discovery_census` `site_label`).
/// One member's result in the claim route -- the route's OWN outcome type, deliberately NOT a
/// `ClaimOutcome` variant. A member either reports what the runner evaluated, or reports the typed
/// reason its entry could not be resolved at all.
///
/// Reusing `ClaimOutcome::NotAttempted` for a resolve failure would give one name two meanings: it is
/// documented as "planned, never reached, because a sibling claim's unwind stopped the line," with
/// `halted_by` naming the claim whose panic stopped it -- which the floor and CI renderers read that
/// way. A resolve refusal is not that (`gunbc.design_argument::single_authority`), so the route carries
/// the `EntryResolveRefusal` itself and the one fold reads it by the rule the resolve authority already
/// sets: a closure diagnostic is a finding (did not hold); a missing entry or infrastructure refusal is
/// no observation. No new public `ClaimOutcome` variant is added, so the seed's surface does not grow.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ClaimRouteMember {
    pub module_path: String,
    pub function: String,
    pub outcome: ClaimMemberOutcome,
    pub eval_steps: u64,
    pub cpu_ms: u128,
}

/// `<root>/test/claim`: the claim route's universe, where module `test.claim.x` is stored.
fn claim_root_of(anchored_root: &str) -> PathBuf {
    Path::new(anchored_root).join("test").join("claim")
}

/// Repo-relative where the path sits under the workspace root, so the refusal is located and
/// host-independent (the module index keys sources the same way).
fn claim_source_location(path: &Path) -> String {
    path.strip_prefix(workspace_root())
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// `gunbc.target_invocation` `ClaimSourceRefusalCause`, mirrored arm for arm. Hand-written beside
/// the carrier like `target_invocation_host`; `tests/claim_route_unreadable_source.rs` pins the
/// rendered text of every arm against the same literals the `.dag` witness
/// `a_claim_source_refusal_names_the_file_and_its_cause` pins, so either side drifting reds one.
pub enum ClaimSourceRefusalCause {
    Unparseable { diagnostic: String },
    ModuleHeaderAbsent,
    Unreadable { reason: String },
    RootUnreadable { reason: String },
    DirectoryNamedDag,
    ModuleCollision { other: String },
}

/// `gunbc.target_invocation` `claim_source_refusal_rendered`, mirrored.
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

/// THE CLAIM ROUTE'S EXECUTOR: the floor's discovery authority over the modules the operand can
/// reach, then the floor's claim evaluation over the claims it selects.
///
/// NOTHING HERE DECIDES WHAT A CLAIM IS. Which `test` declarations a source enrolls is
/// `floor_discovery_rows_over_sources` -- the same per-file authority fold the required floor runs,
/// over a narrower subject -- and whether a claim held is `run_claim_measured`, the evaluation
/// `claim_batch` and the floor share. The caller supplies two predicates: `module_selected`
/// narrows the SUBJECT before discovery (an operand naming one module never pays for a corpus
/// walk), and `claim_selected` narrows discovery's rows to the operand's own population.
///
/// One context per ENTRY, as `claim_batch` builds it: every claim of a module shares that module's
/// resolved graph, and the eval-call memo is released at each claim's frame exit. Floor ADMISSION
/// policy -- gate prefixes, prepared-subject exclusions, eval-step budget tiers -- is deliberately
/// not applied: that is the `//:required` aggregate's question, and this route answers what a
/// named claim OBSERVED, the distinction `gunbc.target_invocation` keeps for every direct
/// invocation.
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
    // Markers come from the same parse the selected program will consume.
    // Only a source with policy inputs demands the policy program. Keep its
    // validation ahead of every evaluation, including for an unmatched label.
    let session = EntrySession::shared(acquisition);
    let mut policy_sources = Vec::new();
    let mut entries = std::collections::HashMap::<String, Vec<String>>::new();
    for (_, source) in &selected {
        let path = source.path.replace('\\', "/");
        if acquisition.needs_source_policy(source) {
            policy_sources.push(source);
        } else {
            let marked = acquisition.marked_decls(source, &path)?;
            let names = marked.into_iter().map(|d| d.name).collect();
            entries.insert(path, names);
        }
    }
    let rows = if policy_sources.is_empty() {
        Vec::new()
    } else {
        let anchored = FLOOR_DISCOVERY_PRODUCER_ENTRY.anchored(&process_workspace_root());
        let (_discovery_graph, discovery_ctx, _discovery_subject) = load_entry_for_functions(
            &session,
            ProgramEntry::Path(&anchored),
            &FLOOR_DISCOVERY_FUNCTIONS,
            v1_interpreter::ExecutionMode::Wet,
            // Reuse the discovery program under its own entry and roots.
            // The fold below still judges the current selected sources.
            resolved_program_store_root,
            None,
        )
        .map_err(|refusal| {
            let cause = match &refusal {
                LoadEntryRefusal::Resolve(cause) => {
                    format!("{}: {}", cause.kind(), cause.message())
                }
                other => other.to_string(),
            };
            format!("floor discovery authority resolve: {cause}")
        })?;
        floor_discovery_rows_over_sources(&discovery_ctx, acquisition, policy_sources)
            .map_err(|refusal| refusal.rendered())?
    };
    for row in rows {
        entries.entry(row.entry).or_default().push(row.function);
    }
    let mut groups = Vec::new();
    for (module, source) in &selected {
        let path = source.path.replace('\\', "/");
        let Some(mut functions) = entries.remove(&path) else {
            continue;
        };
        functions.retain(|name| claim_selected(module, name));
        if !functions.is_empty() {
            groups.push((module, source, functions));
        }
    }
    if let Some(path) = entries.keys().min() {
        return Err(format!(
            "cause=FloorDiscoveryEntryOutsideSubject entry={path} — the discovery authority enrolled an entry the selected subject does not hold"
        ));
    }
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
        // Keep the public label for budgets and reporting. Loading and evaluation
        // must agree on the declaration, including when two entries share a name.
        let designations: Vec<_> = functions
            .iter()
            .map(|function| format!("{module_path}.{function}"))
            .collect();
        let loaded = load_entry_for_functions(
            &session,
            ProgramEntry::Read {
                module: module_path,
                source: entry_source,
            },
            &designations,
            execution_mode,
            resolved_program_store_root,
            fixture_store.clone(),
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
            Ok((_, ctx, _subject)) => {
                for (function, designation) in functions.into_iter().zip(designations) {
                    let (outcome, receipt) = run_claim_measured_at(&ctx, &function, &designation);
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

// ITEM 2 (reference grounding): the construction->authority graph witness.
//
// `WallNow.construction` was free-text prose; it is now
// `WallNow { mechanism: ConstructionMechanism, authority: DeclarationRef }`, so "this
// lens chains to a real construction" becomes a WALKABLE graph property: every WallNow
// authority must resolve to a real top-level decl in the corpus. The witness below proves
// that graph is TOTAL and goes RED if any binding dangles.
//
// SCAFFOLD (gunbc.design_argument::how_to_work): resolution is done HOST-SIDE here (extract authority refs from
// source + the kind-agnostic `extract_top_level_decls` over the resolved module), standing
// in for a not-yet-exposed unified .dag decl-resolution primitive. It keys on identity
// (module_path + decl_name), kind-agnostically — NOT a per-kind union (no fn-index ∪
// type-index fork). Dissolve-on: item (ii) "unified kind-agnostic decl-resolution authority
// exposed to .dag" (coordinator-tracked, resolver/spine lane) — when it lands, this witness
// re-expresses over the .dag primitive and the host-side resolution is deleted.

#[cfg(test)]
/// Extract every `authority: DeclarationRef { module_path: "..", decl_name: ".." }` in a
/// source file as `(module_path, decl_name)`. The field name `authority` typed
/// `DeclarationRef` is unique to `WallNow`, so this captures exactly the WallNow authorities.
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

#[cfg(test)]
/// The string literal following `<field>` (the next `"..."`), whitespace/newline tolerant.
fn quoted_field_value(s: &str, field: &str) -> Option<String> {
    let start = s.find(field)? + field.len();
    let rest = &s[start..];
    let open = rest.find('"')? + 1;
    let tail = &rest[open..];
    let close = tail.find('"')?;
    Some(tail[..close].to_string())
}

#[cfg(test)]
/// Resolve WallNow authorities against the kind-agnostic top-level decl table of their
/// declaring module. Returns the unresolved refs as `(declaring_file, module_path, decl_name)`;
/// empty = the construction->authority graph is TOTAL.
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

#[cfg(test)]
/// Walk the corpus, collect WallNow authorities + the module->source map, and return the
/// unresolved refs (empty = total). The live driver behind the witness test.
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

#[cfg(test)]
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
    // Pure storage path only — prose/doc values that mention a path must not classify.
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
    // Bare callee tokens (`Read`, `Run`): match call-site shapes only — naive
    // `contains("Read")` false-positives on `ReadsLiveTree` disposition imports.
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

/// True when `name` is declared as a `data` item at `file_norm`, verified against the entry's
/// own resolved import closure (`ctx.modules`) rather than by bare name — `item_registry` is
/// flat-namespace-keyed (name only, no origin file), so a homonym declared in some unrelated
/// file must not be mistaken for the diff-changed declaration. Because `ctx.modules` already
/// contains only this entry's resolved import closure, a `file_norm` the entry does not import
/// yields no match here regardless of name collisions elsewhere in the corpus.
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

// SCAFFOLD: folds into a .dag execution witness when the discovery/diff seed plumbing
// migrates off the v1 host layer (gunbc.design_argument::how_to_work dissolution trigger)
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
    // File outside FIXTURE's import closure — precondition asserted at runtime in green control.
    // If a future import edge adds this file to FIXTURE's closure, the precondition assertion
    // fails loudly rather than letting the control silently degrade (gunbc.design_argument::single_authority anti-drift).
    const OUTSIDE_FILE: &str = "src/v2/lens/affected_set.dag";
    // A known data-declaration line in OUTSIDE_FILE.
    // If this line shifts the test may fail seed collection — a loud failure, not a silent pass.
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

    // Discriminating RED control (gunbc.design_argument::fail_closed never-skip tooth): a `ReadsLiveTree` entry must NEVER
    // qualify for skip-before-resolve, even in the exact unaffected-diff case that WOULD skip
    // a substrate-only entry. If the `reads_live_tree` guard in
    // `entry_qualifies_for_skip_without_resolve` is removed/bypassed, this goes red — the
    // fail-open (a live-tree witness predicted-skipped → never runs → false green) is caught.
    // gunbc.design_argument::fail_closed deferred-discovery receipt: long-lane witnesses (s1_closure class) are excluded
    // from per-PR discovery but must be COUNTED in the floor log — never a silent skip.
    // The live floor gate, and the claim is deliberately NOT "every deferred row has a consumer" —
    // that is what the first shape of this test asserted, and it was false the moment the freeze
    // started tolerating rows. What holds is: no row REFUSES, and the tolerated population is
    // counted as UNCOVERED rather than folded into the green.
    // THE WALL, and its discriminator. The row, the offline path policy and the rosters are held
    // identical across both halves; only freeze membership moves. Before 2026-08-04 the offline
    // pattern alone admitted this row, so the refusing half could not have been written.
    // A sibling function under the same frozen ENTRY is a different identity: the freeze is a
    // join over (entry, function), so adding a test decl to an already-frozen file still refuses.
    // An exact admission is total for the row it covers and needs no freeze row — the precedence
    // witness_row_excluded_two_kinds_note states, exercised at the grain the wall reads.
    // Scope control: FixtureExplicitRoster patterns are deliberately untouched by this wall.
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

    // DISCRIMINATING RED: a frozen row whose qualified identity is also enrolled in
    // floor_expected_red_roster must be caught, by identity, not by count — planting one
    // colliding row beside one non-colliding row proves the join is selective rather than
    // vacuously "any freeze row plus any roster makes a hit."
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

    // POSITIVE CONTROL: disjoint rosters must produce no collision and no refusal text — the
    // wall's ordinary, contradiction-free path stays silent rather than firing on every run.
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

    // The third pair in the pairwise-disjoint roster contract. A typed route gap proves the
    // required floor consumed the identity far enough to produce a route receipt; it therefore
    // cannot simultaneously be frozen as a witness with no executing consumer.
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

    // The monotone half. Held fixed: the baseline. Moved: one identity, in each direction.
    // A REMOVAL is the whole point of the contract and must never refuse; an ADDITION is the
    // escape hatch reappearing inside the mechanism that closed it, and must.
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

    // The git read path, executed rather than mocked: comparing the roster against a baseline that
    // IS this commit must find no additions. It exercises rev-parse, `git show` and the parse of
    // the base blob — the arms a pure fixture cannot reach.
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

    // THE DISCRIMINATING CASE, over the REAL roster rather than a hand-made pair: perturb the
    // live authority's source by exactly the edit the escape hatch requires — one appended freeze
    // row for a relocated witness — and the gate must name it. Perturbing the SOURCE rather than
    // the file keeps the control hermetic; the git read path is proven separately.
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

        // The green control on the same pair: unperturbed, the live roster reports no growth.
        assert!(super::frozen_path_deferral_additions_in(&base, &base).is_empty());
    }

    // The third consumer source, and the surface filter that keeps it honest. `GitPrePushHook` is
    // fmt-only since 2026-07-25 and runs no witness, so an enrollment naming only that surface is
    // not a consumer and must not admit — otherwise the wall would be satisfied by an enrollment
    // on a surface that executes nothing, which is the coverage-by-illusion tier one enum apart.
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

    // THE DIFFERENTIAL PIN. The seed cannot call the .dag fact, so it mirrors it; this reads the
    // authority's own body and refuses if the two surface sets ever differ. A mirror with no pin is
    // a second authority that drifts silently (the fail-open this list once carried: it credited
    // FalsifierCadenceJob after the predicate's executor was deleted).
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

    // The live half of the same fact: an enrolled witness under an offline path is admitted, and
    // it is admitted by its ENROLLMENT rather than by the freeze — proven by its absence from the
    // frozen population. Without the enrollment reader this row would refuse.
    // Fail-closed on the baseline: unreadable is a refusal, never an unchecked pass.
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

    // ONE HISTORY BUILDER for every comparison-window control below. Each case needs a real git
    // history — the defects being walled are about WHICH COMMIT gets read, which no pure fixture
    // can reach — so the shape is authored once and each test plants its own topology into it.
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

        /// Write the roster carrying exactly these identities. Absent-roster states are modelled by
        /// deleting the file, never by writing an empty one — the gate distinguishes them.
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

    // CONTROL 2 — THE BLOCKING FALSE NEGATIVE the first cut of this repair shipped. A rewritten
    // (non-fast-forward) push: `before` is NOT an ancestor of the pushed head, and the push
    // REINTRODUCES a frozen row that `before` had removed.
    //
    //   A: roster = {X}
    //   ├── B: push.before, roster = {}
    //   └── H: pushed head, roster = {X}
    //
    // The repository's push-baseline law is `before .. head`, two-dot, and it explicitly holds for
    // non-ancestor force pushes: the endpoint trees stay directly comparable. So the true answer is
    // roster(H) - roster(B) = {X} and this must REFUSE. Imposing merge-base computes
    // roster(H) - roster(A) = {} and passes real growth — a fail-open strictly worse than the
    // false refusal the repair set out to fix. Both are asserted, so a regression in either
    // direction is red.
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

        // The merge-base reading of the same history is the fail-open, asserted so the contrast is
        // executed rather than argued: it reports nothing added.
        assert!(
            repo.collect(&repo.merge_base(&before, "HEAD"))
                .expect("readable")
                .is_empty(),
            "this is the state the blanket merge-base rule produced — kept as the executed contrast"
        );
    }

    // CONTROL 5/6 — unrelated histories are ignorance under MERGE-BASE mode (no departure point
    // exists, so refuse) and are perfectly comparable under DIRECT mode (two trees, two rosters, a
    // set difference). One history, both modes, opposite verdicts — which is the whole content of
    // "the rule is per comparison mode, not universal".
    #[test]
    fn frozen_roster_unrelated_history_refuses_only_under_merge_base_mode() {
        let repo = FreezeRepo::new("unrelated");
        // `main` must carry a commit before an orphan branch is cut, or there is no branch to
        // return to — a fresh repository has no `main` until something lands on it.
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

    // CONTROL 7 — the freeze-introduction arm. CONFIRMED absence of the roster at a valid commit is
    // the one permitting arm, because a change that introduces the freeze has nothing to shrink
    // from. Paired with control 7b below, which holds the permitting arm fixed and moves only the
    // reason the roster could not be read.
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

        // A baseline that does not resolve at all is ignorance, not the introducing change. This
        // arm is caught by the endpoint resolve, one guard earlier than the roster read — stated
        // so the two are not confused for each other.
        let err = repo
            .collect(&repo.direct("0000000000000000000000000000000000000000", "HEAD"))
            .expect_err("an unresolvable baseline must refuse, never read as absence");
        assert!(err.contains("FreezeBaselineUnobservable"), "{err}");
    }

    // CONTROL 7c — THE CROSS-PRODUCT, and the fail-open it closes. Each of these two facts is
    // individually handled: an absent baseline roster PERMITS (the freeze-introduction arm) and a
    // checkout that is not the selected head REFUSES. Their conjunction was the hole, because the
    // permitting arm returned first and the endpoint check never ran — so a comparison naming head
    // H was silently answered from checkout C.
    //
    // This is the shape review found after #7953 merged. It is bounded in practice, since today's
    // push and PR baselines all carry the roster, and reachable through an exact replay or an
    // operator-selected historical baseline. Reordering the endpoint check back below the absence
    // arm must make this control red; that mutation is the proof it is load-bearing.
    #[test]
    fn frozen_roster_absent_baseline_still_refuses_a_mismatched_checkout() {
        let repo = FreezeRepo::new("absent-baseline-mismatched-head");
        std::fs::write(repo.dir.join("unrelated.txt"), "no roster yet\n").expect("write");
        let base_without_roster = repo.commit("B: baseline predating the freeze");

        repo.write_roster(&["introduced_here"]);
        let selected_head = repo.commit("H: the selected head introduces the roster");

        repo.write_roster(&["introduced_here", "added_later"]);
        repo.commit("C: the actual checkout, a different subject");

        // The permitting arm is genuinely reachable: this baseline really has no roster.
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

        // The same absent baseline, with the checkout AT the selected head, still permits — the
        // repair tightened the order, it did not delete the freeze-introduction arm.
        repo.git(&["checkout", "--quiet", &selected_head]);
        assert!(
            repo.collect(&repo.direct(&base_without_roster, &selected_head))
                .expect("confirmed absence at a coherent endpoint is readable")
                .is_empty(),
            "the introducing change must still pass when the checkout IS the selected head"
        );
    }

    // CONTROL 7b — THE ABSENCE/IGNORANCE SPLIT, at the only grain that actually discriminates it.
    //
    // This control exists because its first version did not. That version asked the question with
    // an all-zero SHA, which `rev-parse` rejects one guard earlier, so it proved the endpoint
    // resolve while its name claimed it proved the roster read: reverting the `ls-tree` split left
    // it GREEN. A control whose name outruns its evidence is the same defect as a status row
    // claiming a rung it does not occupy, and the sweep that reverts each wall in turn is what
    // caught it.
    //
    // The discriminating state is a commit that RESOLVES, whose tree LISTS the roster, and whose
    // blob cannot be read. `git show` exits nonzero there — identically to a path that is genuinely
    // absent — so deciding absence from that exit code permits, and permitting means admitting the
    // ENTIRE current roster on an unreadable repository. `ls-tree` separates them: it answers about
    // the tree, so its success plus an empty result is a positive fact, and a failed blob read
    // afterwards is unambiguously a failure rather than an absence.
    #[test]
    fn frozen_roster_unreadable_baseline_blob_refuses_instead_of_reading_as_absence() {
        let repo = FreezeRepo::new("unreadable-blob");
        repo.write_roster(&["already_frozen"]);
        let baseline = repo.commit("baseline carrying the roster");
        repo.write_roster(&["already_frozen", "added_here"]);
        repo.commit("head adds a row");

        // Destroy only the baseline's roster BLOB. The commit and tree objects survive, so the
        // repository still resolves the endpoint and still lists the path.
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

        // The fixture must actually reach the wall: endpoint resolves, tree lists the path, blob
        // read fails. Asserted, so this cannot quietly degrade into testing an earlier guard the
        // way its predecessor did.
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

    // The current side is the SELECTED head, not whatever is checked out. An exact replay whose
    // head is a different commit cannot be answered from this working tree, so it refuses rather
    // than silently substituting one endpoint for another.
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
        // POSITIVE CONTROL FIRST: without it a `false` below proves only that the fixture never
        // reached the derivation at all.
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

    // Control 5 (structural-∅, not fail-closed): an exclusively non-.dag diff is a nominal
    // empty .dag frontier, NOT a refusal (#6269 dropped the saw_non_dag arm). This behavior is
    // asserted, CWD-safely, by `non_dag_only_diff_is_structural_empty_frontier_not_refusal`
    // above; the former `fail_closed_non_dag_file_forces_run_all` here tested the pre-#6269
    // fail-closed semantics and was deleted as a stale, contradictory twin (2026-07-07).
}

#[cfg(test)]
mod module_graph_read_refusal_tests {
    use super::{
        build_import_adjacency, build_module_graph_facts_live, default_source_roots,
        ModuleGraphFactsLive,
    };
    use std::path::PathBuf;

    fn workspace_root() -> PathBuf {
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .ancestors()
            .nth(3)
            .expect("workspace root")
            .to_path_buf()
    }

    /// Synthetic `ModuleGraphFactsLive` through the SAME construction path the live
    /// build uses (`build_import_adjacency`), so the walk tests exercise real
    /// adjacency construction, not a parallel hand map.
    fn synthetic_facts(nodes: &[(&str, &str)], edges: &[(&str, &str)]) -> ModuleGraphFactsLive {
        build_import_adjacency(nodes.iter().copied(), edges.iter().copied(), Vec::new())
    }

    // BLOCKER-1 RED (operator review 2026-07-28): a module PRESENT in the
    // source inventory whose content cannot be read must surface as a counted read
    // refusal — never vanish from the facts. The bad file is invalid UTF-8, so
    // `read_to_string` refuses for every uid (a chmod-based probe would pass under
    // root).
    #[test]
    fn unreadable_source_is_a_read_refusal_not_an_absence() {
        // Scratch roots live INSIDE the workspace (gitignored target/): the walk's
        // path keys are workspace-anchored and an outside-tree root panics by design.
        // Pool root and importer root are SEPARATE dirs because the pool's
        // module-binding walk (`for_each_parsed_module_binding`) panics loudly on an
        // unreadable file — that panic remains the pool-side backstop; the arm under
        // test here is the importer walk's recorded refusal, which previously was a
        // silent `continue`.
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
        // Invalid UTF-8, so `read_to_string` refuses for every uid (a chmod-based
        // probe would pass under root).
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
        // End-to-end: a facts value carrying this observation must STOP the build —
        // the file is present in the inventory, produced no module declaration, and
        // the refusal (not absence) is the surfaced state.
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

    // Discriminating control: the resolver detects a dangling authority and clears on a real one.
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
        // a Scaffold `bind: DeclarationRef { .. }` has no `authority:` field -> not captured.
        let other = "  bind: DeclarationRef { module_path: \"x.y\", decl_name: \"Z\", field: WholeDeclaration }\n";
        assert!(wall_now_authority_refs(other).is_empty());
    }
}

#[cfg(test)]
mod workspace_entry_boundary_tests {
    /// THE POSITIVE CONTROL FOR THE ONE ANCHORING RULE: `gunbc run` and `gunbc test` resolve a
    /// workspace-root-relative entry through `WorkspaceRootRelativeEntry::anchored`, which takes the
    /// workspace root AS A PARAMETER and reads no cwd -- so independence from where the process
    /// happens to stand is a property of the function's shape, not a behaviour a test has to arrange.
    /// `run_claims` used to join the same path a second time itself, and the entry boundary resolved
    /// path-shaped entries on its own; both copies are deleted, so exactly one place turns an entry
    /// into something the one load route can consume.
    ///
    /// THE CONTROL MOVES NOTHING. It exercises the rule against a root that is not the process cwd
    /// rather than by moving the process, so it holds no process-global state that a test running
    /// beside it could read: no `set_current_dir`, and therefore no restore that a concurrent reader
    /// could observe half-applied.
    #[test]
    fn workspace_entry_boundary_cwd_independence_positive_control() {
        let entry = super::FLOOR_DISCOVERY_PRODUCER_ENTRY;
        let handed = std::env::temp_dir();
        let stood = std::env::current_dir()
            .expect("the control reads the process cwd only to prove it is not the handed root");
        // NON-VACUOUS BY CONSTRUCTION: the root handed to the rule is a different directory from the
        // one the process stands in, so a rule that read the cwd would have to answer differently,
        // and the two assertions below would disagree. If a harness ever runs this test with the
        // process already standing in the handed root, the control says so instead of passing quietly.
        assert_ne!(
            stood.as_path(),
            handed.as_path(),
            "the process already stands in the root this control hands the rule, so the control could \
             not tell an anchoring rule that reads the process cwd from one that does not"
        );
        // THE RULE USES WHAT IT WAS HANDED. Production discovery hands `anchored` the root from
        // `process_workspace_root`, resolved here before any assertion so nothing in this test can
        // initialise the checkout-root authority from anywhere else.
        let root = super::process_workspace_root();
        assert_eq!(
            entry.anchored(&handed),
            handed.join(entry.0).to_string_lossy().to_string(),
            "the one anchoring rule did not join the root it was handed ({}) to the entry's own \
             spelling ({}), so the entry is anchored on something other than its parameter",
            handed.display(),
            entry.0
        );
        // AND THE RED: a rule that read the process cwd would answer THIS instead, and the control
        // fails with both spellings printed.
        assert_ne!(
            entry.anchored(&handed),
            stood.join(entry.0).to_string_lossy().to_string(),
            "the one anchoring rule answered as if it had read the process cwd ({}), which is the \
             behaviour this control exists to retire",
            stood.display()
        );
        assert_eq!(
            entry.anchored(&root),
            root.join(entry.0).to_string_lossy().to_string(),
            "the one anchoring rule did not join the workspace root production discovery hands it ({}) \
             to the entry's own spelling ({})",
            root.display(),
            entry.0
        );
        assert_eq!(
            entry.0,
            "src/v2/workflow/floor_discovery_source_authority.dag",
            "the production entry behind this control is no longer the one the discovery call site \
             anchors, so the control is no longer exercising the rule production uses"
        );
        // AND ITS NEGATIVE HALF: the boundary itself adds no anchoring. `ProgramEntry` is the whole
        // boundary between a caller's spelling and the one route -- `load_entry_for_functions`
        // destructures it and hands `spelling` to the resolver -- and a path-shaped entry is carried
        // through unchanged, so the route is never handed a spelling the caller did not give it.
        let outside = "/tmp/gunbc-outside-entry.dag";
        assert_eq!(
            super::ProgramEntry::Path(outside).spelling(),
            outside,
            "the entry boundary rewrote a caller's path-shaped spelling, so the one route would be \
             handed an anchored path it was never given"
        );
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
    // An OUT-OF-TREE absolute path -- a temp fixture tree, or the graph-tree checkout of a
    // witness instance whose repository lives under the scratch prefix -- has no
    // workspace-relative spelling. The module index already accepts such a path's absolute
    // spelling as its canonical, readable key (`module_index_path_key`, and the corpus uses
    // that key at its own fact sites); the importer walk must key the SAME files the SAME way
    // instead of aborting the process on the panic arm. A RELATIVE spelling anchored outside
    // the process root stays the panicking refusal -- that one is the fabricated-key hazard
    // this guard was written for.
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

#[cfg(test)]
fn normalize_decl_body(source: &str) -> String {
    source
        .lines()
        .map(|line| line.split("//").next().unwrap_or(line).trim())
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("\n")
}

#[cfg(test)]
fn decl_body_hash(body: &str) -> String {
    crate::v1_rt::atom_identity_hash(normalize_decl_body(body))
}

#[cfg(test)]
/// Kind-agnostic top-level decl extraction (name, content-hash) for cross-tree cardinality.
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
    /// Workspace-relative `.dag` paths seen by the importer walk (post-exclusion),
    /// whether or not their content produced facts.
    pub(crate) observed_paths: HashSet<String>,
    /// (path, error) for every observed file whose content read refused — sorted by
    /// walk order (deterministic: the walk sorts per root).
    pub(crate) read_refusals: Vec<(String, String)>,
}

#[cfg(test)]
/// The native realization of `v2.lens.module_graph` `dependency_resolution_facts_live`: both
/// leaves, unioned reference-first through the one dedup authority below, projected to the
/// dependency-edge triple. `target_module` is the fact's `import_module` — the same renaming the
/// `.dag` `import_fact_to_dependency_edge` performs, and the reason this returns the raw fact rows
/// rather than a second edge struct is that the projection is a rename, not a transformation.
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

// THE PER-FILE UNION AND THE PROGRAM-CLOSURE WALK MOVED INTO THE COMPILER THAT
// LOADED THE PROGRAM (gunbc.plans.interpreter_back_doors::running-program-closure-is-compiler-generated,
// manager P1-1 ruling msg_f2535636). `dependency_resolution_facts_at` and
// `program_source_closure` re-derived the entry's source closure BESIDE the loader -- a second
// derivation, keyed by the census, silently incomplete for unreadable importers. The closure is
// now the demand acquisition's admitted result itself: `close_over_layout` records the import
// capture and the reference demands of its own parses, and
// `cli_run/demand_acquire.rs::admitted_program_closure` walks THOSE tables per settle round and
// hands the list to the realization pass. The 1949-vs-1950 census note this function carried is
// retired with it: the admitted acquisition has one population, and the walk has one authority.
/// THE SAME UNION, AS AN ACCOUNTED OUTCOME. The review census needs more than rows: it must be
/// able to tell "this tree's modules import nothing" from "the acquisition refused," and it must
/// never die at the module-index refusal boundary on the way. This composes the SAME authorities
/// `dependency_resolution_facts` composes -- the try-variant of the module index, the one importer
/// walk over that index, the reference producer and its accounted refusals -- and returns either
/// the complete row list or ONE located refusal. Only a complete successful acquisition is rows;
/// any refusal (index, an unreadable importer, an unaccounted reference file) is the outcome, and
/// the consumer containing it decides. The reference half's edge list alone is never an answer:
/// its refusals arrive here too, so one module's vanished edges cannot hide behind another's.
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
    // v2.lens.module_graph's reference-derived dependencies ride the SAME acquisition, and the
    // reference half is observed FIRST: it is total (it never exits), so a file whose edges it
    // cannot account for is reported at its OWN stage even when the module index would refuse
    // the same file moments later. A reference-accounting refusal is carried, never parked
    // beside the facts.
    let reference_edges =
        reference_resolution_facts(pool_roots, importer_roots, exclude_substrings);
    if let Some(r) =
        reference_accounting_refusals(pool_roots, importer_roots, exclude_substrings).first()
    {
        return refused("reference_accounting", r.path.clone(), r.cause.clone());
    }
    // The module index, asked the non-fatal way: a refusal is a located outcome, never a process
    // exit. `refuse_module_index` stays exactly where it was for every other caller.
    let index = match entry_resolve::try_build_module_path_index(&entry_resolve::pool_roots_abs(
        pool_roots,
    )) {
        Ok(index) => index,
        Err(refusals) => {
            let first = refusals
                .first()
                .unwrap_or_else(|| unreachable!("nonempty refusal set"));
            // rendered() carries the source path for every variant; the location is the refusal's
            // own path when it carries one directly, and the rendered line otherwise.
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
        // Under the workspace `target/` (gitignored), like the reference-producer fixtures: the
        // census normalizes pool paths repo-relative and refuses one outside the workspace.
        super::process_workspace_root()
            .join("target")
            .join(format!("gunbc-acct-{tag}-{}", std::process::id()))
    }

    fn write(root: &std::path::Path, rel: &str, content: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).expect("mkdir");
        std::fs::write(&p, content).expect("write dag");
    }

    // RED CONTROL (side chat, review 6321508255 item 3): a candidate carrying a PHYSICAL
    // `dag/gunbc/rung_drop/roster.dag` — the legacy artifact `acquire_dir_files` refuses — used to
    // reach `reference_pool_names`' `unwrap_or_else(panic)` BEFORE the accounted outcome existed,
    // so the process died instead of answering. The builder must now hand back ONE located
    // refusal (the reference half, observed first, carries it) whose cause names the reserved
    // derived-roster identity. On the pre-fix binary this test does not merely fail: the process
    // panics, which is exactly the behavior this control was demanded for.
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

/// THE SAME UNION, KEYED BY IMPORTER, BUILT FROM THE SAME PER-FILE HALVES. This answers the edges
/// whose importer is `importer_path` by composing, for that one file, exactly what
/// `dependency_resolution_facts` composes for every
/// file: `import_facts_for_file` (the import half's per-file function) and
/// `reference_edges_for_file_on_demand` (the reference half's), strict-filtered by
/// `reference_edges_as_import_facts` and unioned by `union_dedup_import_facts_reference_first`.
/// Any row returned is the row the population read carries for that path, in the same order.
///
/// Import membership is keyed by module. Bare-reference classification requires the
/// pool's full name population. Excluded, out-of-root and unreadable importers
/// contribute no rows, as in the population query.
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

/// THE RUNNING PROGRAM'S SOURCE CLOSURE, ANSWERED BY THE COMPILER THAT LOADED IT.
///
/// One walk over one edge relation: the module-file paths reachable from `entry_path`, where each
/// importer's edges are the rows [`dependency_resolution_facts_at`] produces for that one file
/// (the keyed narrowing of [`dependency_resolution_facts`] — import half plus strict-tier reference
/// half, reference-first deduped, rows in the order the population read carries them), and each
/// edge's target module is resolved to a path by the keyed module census
/// [`keyed_module_lookup::keyed_module_path`]. Nothing here re-derives an edge relation or a tier:
/// it composes the compiler's own definitions and is the only place the walk exists.
///
/// THE RESULT IS AN ORDERED LIST AND THE ORDER IS THE CONTRACT. The BFS seeds `[entry_path]` and
/// appends first-seen targets in discovery order, neighbour order being the edge order above.
/// `gunbc.fleet.fleet_converge_plan_cli` hands exactly this list to
/// `FleetConvergePlanSourceClosure { paths, .. }`, and `dag/gunbc/fleet/fleet_converge_receipt.dag`
/// `fleet_converge_plan_receipt_closure_identity_suffix` joins `paths` WITH `join(paths, ",")` in
/// recorded order into the v2 receipt's identity hash. A re-sort — or any other normalization —
/// is a different receipt, and the decoder refuses it. So this returns discovery order, not sorted
/// order, and a consumer that wants a set sorts for itself and says so.
///
/// A target the keyed census does not carry contributes no edge. That is not a smoothing: it is
/// the whole difference between this closure (1949 on the fleet-converge plan CLI entry) and the
/// loader's import adjacency (1950), the extra module being
/// `dag/gunbc/layout_namespace_row/gunbc_tree.dag`, which no file imports and which the keyed
/// census refuses at that path while the pool-index census accepts it. Both findings are on the
/// record as `gunbc.integration_concern` rows; neither is fixed here, because fixing one would
/// move a receipt this function must leave untouched.
///
/// REACH. This is reached from the compiler-realized realization row (`v1.compiler.infer`
/// `synthesize_realization`, the argument-free row keyed by
/// `v2.lens.module_graph::running_program_source_closure`) and from nothing else: a program asks
/// for its own source closure by CONTAINING the call, and the compiler answers with a synthesized
/// item — `gunbc.plans.interpreter_back_doors`, layer 1. It is deliberately not registered as a
/// user-facing primitive: at run time a pool scan answering "what is in the program" is the tree
/// answering for a program, which is the back door this item closes.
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

/// THE UNION, ONCE. Reference-first exact dedup over `{path, import_module, target_declared}`,
/// keeping first occurrence and therefore a stable order.
///
/// This is the single authority for a union that had two independent spellings: the `.dag`
/// `union_import_resolution_fact_lists` (reference-first, exact dedup, interpreted) and the host
/// selection-graph twin's `selection_edges` (import-first, dedup deferred to adjacency
/// construction). Two spellings of one concept is the gunbc.design_argument::single_authority fork; one helper consumed by both is the
/// repair, and it is what lets the interpreted composition be retired without the native producer
/// answering a different question.
///
/// WHY IT IS NATIVE. Measured on the live corpus in one process: the two host leaves cost 146ms
/// and 5ms, while the interpreted union+dedup over the ~18.5k unioned facts cost 104,943ms — the
/// whole of `dependency_resolution_facts_live`'s 112,261ms, and effectively the whole of the
/// partition-closure census that consumes it. The cost is the interpreted composition, not the
/// corpus scan, so caching the leaves recovers 151ms of 112,000ms and the fold has to go.
///
/// EXACTNESS IS THE CONTRACT, not a nicety: the partition-closure census judges unresolved targets,
/// so `target_declared: false` rows must survive, and equality is the same three-field identity the
/// `.dag` `import_resolution_fact_eq` decides. Nothing here may collapse to a coarser adjacency.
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

// ── Reference-derived module edges (namespace terminal step, DESIGN "deps via container.member") ──
//
// SCAFFOLD (gunbc.design_argument::self_hosting). Replaces the import-parse module graph (`extract_import_paths` /
// `import_resolution_facts`) with edges derived from where a module's body/type REFERENCES resolve,
// so the module graph survives corpus-wide `import` deletion (namespace-only resolution, operator-
// signed 2026-07-06; the reference is the sole representation of usage, Rule 1). One O(corpus) parse
// pass over the pool (reusing the real front-end `tokenize` + `parse` — no substring scan), cached.
// Consumers (`build_module_graph_facts_live`, affected-set selection) union these edges onto the import
// edges during the transition; when the import grammar is deleted (parent's terminal step) the import
// term is empty and the module graph is reference-only, the `src/v2/lens/module_graph.dag`
// single-swap-point end state. Every closure/loader/lens consumer is edge-source-agnostic (reads edge
// rows as data, never import syntax).
//
// Confidence tag (parent ruling, 2026-07-14; gunbc.design_argument::fail_closed): the LOADER closure and affected-set read
// ALL edges (over-load is safe — a superset only compiles extra modules). SELECTION reads
// Qualified + UniqueBare only (dropping AmbiguousBare), so an over-connected graph cannot silently
// widen the selection tier. (The inert-lens reach was the other reader of that tier until gunbc#8141
// deleted it.) AmbiguousBare is a bare identifier declared in >1
// module; under namespace-only that is a Rule-2 ambiguity the source should qualify.
//
// Dissolve-on: `symbol_index_fill` (SymbolIndex lane) projects exact, scope-aware reference edges from
// the filled containment tree; when that lands, this parse-and-index approximation (which is liberal
// on bare-name reference collection — a local binder that shadows a globally-unique declared name
// yields a spurious UniqueBare edge, safe for the loader, tolerated at the selection grain) deletes.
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

/// The names a module EXPORTS (what an `import M { X }` could once have listed): every top-level
/// item name, plus coproduct variant constructors (not record field labels — those are not
/// importable symbols and poison the name→module index when record literals use them as labels).
/// Precise by construction — fn-body locals and params are never descended into — so the
/// name→module index is not poisoned by incidental identifiers.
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

/// SUBSTRATE VOCABULARY IS NOT A MODULE MEMBER: the kernel type names
/// (`std_types::kernel_type_set`) and the container carrier spellings
/// (`std_types::container_type_arity`) are resolved by the type env as primitives and pull no
/// declaring module. ONE rule, read by every producer that turns a bare name into a module edge --
/// the census pull and the reference-derived dependency producer -- so neither can bind `String`
/// to whichever module happens to declare the spelling nearest the reader.
pub(crate) fn is_substrate_vocabulary(name: &str) -> bool {
    crate::std_types::kernel_type_set().contains_key(name)
        || crate::std_types::container_type_arity().contains_key(name)
}

/// Read a dotted field or method chain and its head variable in one pass.
/// A computed base such as `f(x).field` has no qualified name.
fn ref_field_chain(
    node: &Rc<crate::v1_std_core::Node>,
) -> Option<(Vec<String>, Rc<crate::v1_std_core::Node>)> {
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
    Some((segs, cur))
}

/// `collect_type_ref_names`, recording each name as an undotted position as well.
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
    bare.extend(names);
}

/// Walk a type subtree collecting identifier names at type positions (type constructors, type
/// parameters referenced in signatures). Used for import-less reference edges; over-collects local
/// type-param binders, which is safe for the loader and tolerated at the strict selection tier.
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

/// Walk a declaration subtree collecting cross-module reference use sites: value calls/vars,
/// variant constructors, qualified-name chains, and type-annotation identifiers. Binders (params,
/// `let` bindings, lambda parameters, match-pattern fields, record-literal labels) are excluded,
/// because the liberal `node.name` scan this replaced was attributing local names like `items`
/// and `r` to unrelated extdeps modules.
///
/// EXCLUDING BINDERS BY BINDING KIND WAS THE DEFECT, AND IT FAILED SILENTLY FOR THE LIFETIME OF
/// THE FUNCTION. The previous form kept an `ExprVar` only when its `binding_kind` was
/// `Some(FunctionValueBinding)`, which reads as "keep the references, drop the locals" and does
/// nothing at all: `binding_kind` is stamped by `infer_var_binding_kind` on inference's own
/// representation and is `None` on every node of the PREPARED tree this walk reads. Measured on
/// the prepared corpus: 205,609 `ExprVar` nodes, 205,609 of them unstamped, zero of any other
/// kind. So the predicate matched nothing, no bare variable reference ever produced a reference
/// edge, and every edge this index has ever carried came from `ExprCall`, `ExprRecordLit`, field
/// chains and type annotations.
///
/// THE FAILURE DIRECTION IS WHAT MADE IT INVISIBLE. A predicate matching on a field its input
/// never populates is indistinguishable from a correct one by reading, by typecheck and by grep;
/// it does not refuse, it returns an empty set. The consumer gets a smaller closure and the
/// damage surfaces as a runtime throw somewhere else entirely — measured on floor run
/// 32621117917, 170 enrolled claims that threw `no such function: <a data row in another module>`
/// instead of reaching a verdict.
///
/// SO THE SEPARATION IS STRUCTURAL, because the stamp carries no information here. `bound` holds
/// the names an enclosing binder introduced and a name in it is never a reference. The remaining
/// failure directions are deliberately asymmetric: over-binding drops an edge and silently
/// reproduces exactly the defect above, while under-binding admits a local name and widens
/// the acquired closure.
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

/// Account for every variable before resolution. A lexical binder takes precedence
/// over a module prefix. Resolution decides what each remaining free name denotes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum ExprVarClass {
    /// Bound by an enclosing declaration's or lambda's parameter.
    BoundByParameter,
    /// Bound by a `let` earlier in the same block.
    BoundByLet,
    /// Bound by an enclosing match pattern.
    BoundByMatchPattern,
    /// Bound by an enclosing `for` over its body.
    BoundByForEach,
    /// Free in this scope and available to the resolver.
    FreeReference,
    /// The innermost receiver of a dotted chain (`extdeps` in `extdeps.browser.chromium`). The
    /// chain is recorded WHOLE by the dotted scan at the field-access node above, so the head is
    /// already accounted for; classifying it again as a bare name would ask the wrong question of
    /// it — a chain head names a module path segment, not a declaration this module could hold.
    QualifiedChainHead,
}

/// The collector must reconcile every occurrence before publishing the reading.
struct ExprVarClassification<'a> {
    occurrences: usize,
    free_reference_edges: usize,
    bound_occurrences_suppressed: usize,
    chain_head_occurrences: usize,
    refusals: Vec<String>,
    module_exists: &'a mut dyn FnMut(&str) -> bool,
    /// The head `ExprVar` of every dotted chain whose prefix names a declared module, marked when
    /// the chain is recorded. Such a head is the ROOT SEGMENT OF A MODULE PATH -- `v2` in
    /// `v2.std.node.Node` -- and never a reference to a declaration that happens to share its
    /// spelling anywhere in the pool.
    module_path_heads: std::collections::HashSet<*const crate::v1_std_core::Node>,
    /// The head `ExprVar` nodes of field chains and method receivers, marked by the enclosing
    /// node so the head is recorded as a dotted head. Walk scratch: pointers into the tree being
    /// walked, so they live here and never in the `BarePositions` a reading retains.
    dotted_head_nodes: std::collections::HashSet<*const crate::v1_std_core::Node>,
    tally: BTreeMap<ExprVarClass, usize>,
    /// Module name for diagnostics from this reference walk.
    module: String,
    /// Where each free name of `bare` stood, for the bare-provider gate
    /// (`parsed_bare_candidates`), which asks a narrower question than the union does.
    bare_positions: BarePositions,
}

#[derive(Default)]
pub(crate) struct BarePositions {
    /// Free names at any position OTHER than a dotted head: a free variable, an unbound callee, a
    /// record literal's type, a variant pattern's constructor, a type annotation.
    pub(crate) undotted: BTreeSet<String>,
    /// Free variables standing as the head of a field chain or a method call's receiver.
    pub(crate) dotted_heads: BTreeSet<String>,
    /// Unbound callee names (`f` in `f(x)`).
    pub(crate) callees: BTreeSet<String>,
    pub(crate) free_chains: Vec<Vec<String>>,
}

impl ExprVarClassification<'_> {
    /// Unsupported binders would leave the reading incomplete.
    fn refuse_binder(&mut self, construct: &str, detail: &str) {
        self.refusals.push(format!(
            "{}: unsupported binder syntax {construct} ({detail})",
            self.module
        ));
    }

    fn classify(&mut self, bound_as: Option<ExprVarClass>, module_path_head: bool) -> bool {
        self.occurrences += 1;
        let class = bound_as.unwrap_or(if module_path_head {
            ExprVarClass::QualifiedChainHead
        } else {
            ExprVarClass::FreeReference
        });
        *self.tally.entry(class).or_default() += 1;
        match class {
            ExprVarClass::BoundByParameter
            | ExprVarClass::BoundByLet
            | ExprVarClass::BoundByMatchPattern
            | ExprVarClass::BoundByForEach => self.bound_occurrences_suppressed += 1,
            ExprVarClass::QualifiedChainHead => self.chain_head_occurrences += 1,
            ExprVarClass::FreeReference => self.free_reference_edges += 1,
        }
        class == ExprVarClass::FreeReference
    }

    fn reconciles(&self) -> bool {
        self.occurrences
            == self.free_reference_edges
                + self.bound_occurrences_suppressed
                + self.chain_head_occurrences
    }
}

/// The names one node's own binder introduces, in the shapes the prepared tree uses: a
/// declaration's or lambda's parameters, and a match arm's pattern bindings. A `let` is NOT here
/// — it binds over its later SIBLINGS rather than over its own subtree, so it is handled where
/// the child list is walked.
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
    // A LAMBDA'S PARAMETERS ARE ITS CHILDREN, NOT ITS `params`. `lambda_param_names_at` reads
    // them as children[1..] with the body at child 0, and recovers each name from its authored
    // span — so the same producer the compiler uses answers here rather than a second reading of
    // the shape.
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

/// A match pattern binds names at every depth, so the binder walk is a recursion over the
/// pattern tree rather than a single level of it. A `VariantPattern`'s `field_bindings` carry
/// the FIELD name on the node and the actual binder in that node's own `match_pattern` — for
/// `Present { value: v }` the node is named `value` and its nested pattern is `Bind { v }`, and
/// for the shorthand `Present { value }` the parser synthesises `Bind { value }`. Reading the
/// field name as the binder therefore binds the wrong name in the general case and misses the
/// real one; nested patterns of any depth are handled by the same recursion. A field binding
/// with no nested pattern at all is not a shape this walk understands, so it refuses.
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
    // `chain_receiver`: true when this node is the receiver position of an enclosing dotted
    // chain that the scan above already recorded WHOLE. It propagates down the receiver spine
    // only, so the head `ExprVar` it terminates at is classified as the chain head it is rather
    // than as a bare name the module fails to declare.
    chain_receiver: bool,
    bound: &mut Vec<(String, ExprVarClass)>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
    classify: &mut ExprVarClassification<'_>,
) {
    use crate::v1_std_core::{ExprData, MatchPattern};
    let mut receiver_spine = false;
    if let ExprData::ExprFieldAccess { .. } = &*node.expr_data {
        if let Some((chain, head)) = ref_field_chain(node) {
            if longest_declared_module_prefix(&chain, &mut *classify.module_exists).is_some() {
                classify.module_path_heads.insert(Rc::as_ptr(&head));
            }
            classify.dotted_head_nodes.insert(Rc::as_ptr(&head));
            // ONLY THE MAXIMAL CHAIN IS A REFERENCE. On the receiver spine of a chain the
            // enclosing field access already recorded whole, this node's chain is a strict
            // prefix of that one: `a.b.c.d` also reaches here as `a.b.c` and `a.b`, and a prefix
            // resolved by longest declared module names the PARENT module (`a.b`), which the
            // source never referenced. Every consumer of `chains` resolves chains that way, so
            // the prefix is withheld here, once, rather than filtered by each reader.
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
        // A METHOD NAME IS NOT A BARE REFERENCE. `xs.length()` and `xs |> filter(f)` parse to
        // the same node, and infer resolves its name through the RECEIVER's type -- a structural
        // (algebra) method, else a service operation (`resolve_known_method_node`) -- never through
        // a bare free-function lookup, so no import could ever be owed for it. Only the chain is
        // kept, for the services-prefix lookup.
        if let Some((chain, _)) = ref_field_chain(node) {
            if !bound.iter().any(|(n, _)| n == &chain[0]) {
                classify.bare_positions.free_chains.push(chain);
            }
        }
        if let Some(receiver) = node.children.get(0) {
            if let ExprData::ExprVar { .. } = &*receiver.expr_data {
                classify.dotted_head_nodes.insert(Rc::as_ptr(receiver));
            }
        }
    }
    // This node's own binder — parameters and match-pattern bindings — is in scope for
    // everything below it and is popped on the way out.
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
                    if classify.classify(bound_as, module_path_head) {
                        bare.insert(node.name.clone());
                        let dotted_head = classify.dotted_head_nodes.contains(&Rc::as_ptr(node));
                        let positions = &mut classify.bare_positions;
                        if dotted_head {
                            positions.dotted_heads.insert(node.name.clone());
                        } else {
                            positions.undotted.insert(node.name.clone());
                        }
                    }
                }
            }
            ExprData::ExprCall { .. } => {
                if !node.name.is_empty() {
                    // A call through a parameter or a local binding needs no module edge.
                    let bound_as = bound.iter().rev().find(|(n, _)| n == &node.name);
                    if bound_as.is_none() {
                        bare.insert(node.name.clone());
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
                }
            }
        }
    }
    // A `let` BINDS OVER ITS LATER SIBLINGS, WHICH IS WHY THIS LOOP IS NOT A PLAIN `for`.
    // On the prepared tree a block is a child list and a `let` is one of its members, carrying
    // its bound name on the node and its VALUE as its only child. So the value is walked in the
    // scope that precedes the binding — `let x = x` reads the outer `x`, as it must — and the
    // name enters scope for the members that follow it. A `for` binds the same way over its
    // body, the member after its collection.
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

fn pick_importless_bare<'a>(
    referencing_module: &str,
    declarers: impl IntoIterator<Item = &'a str>,
) -> Rc<crate::v1_compiler_infer_occurrence_binding::ModulePathBindingProjection> {
    let on_chain = declarers
        .into_iter()
        .filter(|owner| {
            crate::v1_compiler_infer_env::type_ref_module_path_is_containment_prefix(
                owner.to_string(),
                referencing_module.to_string(),
            )
        })
        .map(str::to_owned)
        .collect();
    crate::v1_compiler_infer_occurrence_binding::module_path_owner_binding_decide(Rc::new(on_chain))
}

#[cfg(test)]
mod closure_bare_disposition_tests {
    use super::pick_importless_bare;
    use crate::v1_compiler_infer_occurrence_binding::ModulePathBindingProjection::*;
    use std::rc::Rc;

    #[test]
    fn one_on_chain_and_one_off_chain_resolves_to_the_on_chain_declaration() {
        assert_eq!(
            *pick_importless_bare("a.b.c", ["a.b", "x.y"]),
            ModulePathBindingHit {
                owner: "a.b".into()
            }
        );
    }

    #[test]
    fn two_on_chain_candidates_refuse_and_name_the_whole_on_chain_population() {
        assert_eq!(
            *pick_importless_bare("a.b.c", ["a", "a.b", "x.y"]),
            ModulePathBindingAmbiguous {
                owners: Rc::new(im::vector!["a".into(), "a.b".into()])
            }
        );
    }

    #[test]
    fn zero_on_chain_pulls_nothing_rather_than_refusing_or_choosing() {
        assert_eq!(
            *pick_importless_bare(
                "gunbc.instruments.ci_run_step_roster",
                ["std.nat", "v2.std.nat"]
            ),
            ModulePathBindingMiss
        );
    }

    #[test]
    fn a_segment_boundary_is_respected_so_a_bc_is_not_on_a_b_c_s_chain() {
        assert_eq!(
            *pick_importless_bare("a.b.c", ["a.bc"]),
            ModulePathBindingMiss
        );
    }

    #[test]
    fn the_referencing_module_is_on_its_own_chain() {
        assert_eq!(
            *pick_importless_bare("a.b.c", ["a.b.c"]),
            ModulePathBindingHit {
                owner: "a.b.c".into()
            }
        );
    }

    #[test]
    fn two_distinct_bindings_at_one_module_path_are_ambiguous_not_a_free_choice() {
        let bindings = [("a.b", "Target"), ("a.b", "TargetAgain")];
        let owners = bindings.iter().map(|(owner, _)| *owner);
        assert_eq!(
            *pick_importless_bare("a.b.c", owners),
            ModulePathBindingAmbiguous {
                owners: Rc::new(im::vector!["a.b".into(), "a.b".into()])
            }
        );
    }
}

/// Longest module-path prefix of a qualified chain that names a declared module.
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
    /// Import-less files the reference producer could NOT account for. Keyed identically to
    /// `REFERENCE_EDGE_CACHE` and populated in the same pass.
    ///
    /// This set is what separates the two states an empty adjacency used to conflate
    /// (gunbc.design_argument::fail_closed, ⊤-as-answer vs ⊤-as-ignorance). An import-less file the producer PARSED and
    /// found no outgoing references in genuinely has no dependencies — its closure is `{self}`
    /// and "affected iff my own file is touched" is a precise answer, not a gap. An import-less
    /// file that failed to read/parse is a gap: the producer never got to ask. Only the second
    /// may refuse, and because it is a list rather than a boolean it is typed, located, and
    /// countable.
    static REFERENCE_UNACCOUNTED_CACHE: RefCell<HashMap<String, Vec<ReferenceAccountingRefusal>>> =
        RefCell::new(HashMap::new());
}

/// An import-less file the reference-edge producer could not answer for, with the located cause.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceAccountingRefusal {
    pub path: String,
    pub cause: String,
}

/// Import-less files `reference_resolution_facts` could not account for, with located causes.
/// Shares the producer's cache key, so calling this after the producer is free.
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
    // Cold: run the producer, which populates both caches in one pass.
    let _ = reference_resolution_facts(pool_roots, importer_roots, exclude_substrings);
    REFERENCE_UNACCOUNTED_CACHE.with(|c| c.borrow().get(&cache_key).cloned().unwrap_or_default())
}

#[cfg(test)]
mod reference_edge_producer_tests {
    use super::*;

    fn fixture_root(tag: &str) -> std::path::PathBuf {
        // Under the workspace `target/` (gitignored): `rel_path_for_layer_import` fail-closes on
        // paths outside the workspace root, and `target/` keeps the fixture out of version control.
        super::process_workspace_root()
            .join("target")
            .join(format!("gunbc-refedge-{tag}-{}", std::process::id()))
    }

    fn write(root: &std::path::Path, rel: &str, content: &str) {
        let p = root.join(rel);
        std::fs::create_dir_all(p.parent().unwrap()).expect("mkdir");
        std::fs::write(&p, content).expect("write dag");
    }

    // Green-by-execution + discriminating RED: the producer must derive a cross-module edge from a
    // bare reference in an import-LESS file (the stripped case), resolve a same-module name LOCALLY
    // (no edge — the live_tree_disposition fan-out guard), and emit NOTHING for an import-bearing
    // file (import-covered). A reader that ignored the parsed references would fail the first assert.
    #[test]
    fn reference_edges_derived_from_bare_refs_local_and_import_aware() {
        let root = fixture_root("core");
        let _ = std::fs::remove_dir_all(&root);
        // Declares the shared name.
        write(
            &root,
            "decl.dag",
            "module test.decl\n\nfn shared_fn() -> Bool {\n  true\n}\n",
        );
        // Import-LESS file that references it → edge to test.decl.
        write(
            &root,
            "refless.dag",
            "module test.refless\n\nfn use_it() -> Bool {\n  shared_fn()\n}\n",
        );
        // Declares its OWN shared_fn and references it → resolves locally, NO edge.
        write(
            &root,
            "reflocal.dag",
            "module test.reflocal\n\nfn shared_fn() -> Bool {\n  true\n}\n\nfn use_it() -> Bool {\n  shared_fn()\n}\n",
        );
        // Import-bearing file → covered by import facts, producer emits nothing for it.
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

    /// THE IMPORT-LESS WRONG-EDGE RED on the real `dependency_resolution_facts` union
    /// (`reference_edges_for_file` inside it — not a mutant of the producer).
    ///
    /// `frontier.child.consumer` calls `duplicated`. The lexical binder is the ancestor
    /// `frontier`. A sibling `frontier.child.plant` also declares the spelling and shares a
    /// longer module-path prefix, so proximity UniqueBare-binds the plant. After the climb the
    /// edge is the ancestor, never the sibling.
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

    /// Positive control: an import-less bare name whose only declarer is an ancestor still
    /// produces a UniqueBare edge (lexical binding, not pool uniqueness).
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

    // The list decode is the interpreter's one authority, which reads every List<T> realization
    // (host Value::List and the FreeMonoid Cons/Empty spelling); a local Cons-only decoder here
    // went stale when dependency_resolution_facts moved to the host and returned Value::List.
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

    // The one observation-stack wildcard site (ci_hold_cause_text over SchedulerHold, rostered via
    // #7168) was enumerated by gunbc#13277, which drained its row. A dissolved site must stay
    // unrostered: a row for a site with no wildcard is the stale arm the floor's
    // NonFoldResidueRosterDiverged refuses. Reds if the row returns, or if the reader panics on a
    // malformed frontier list.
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

// ── Non-fold-residue census (gunbc.design_argument::how_to_work) ──────────────────────────────────────────────────────────
//
// The frontier reader is built only for the unit tests that check the live rows. The floor-scoped
// typed match walk is deleted with `run_required_floor`.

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
             // `data non_fold_residue_frontier: List<FrontierRow>` in a comment\n\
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
        // Semantic discovery floor: every rostered row resolves to a declaration the
        // module it names actually declares, AND every file under the two roots that
        // declares the frontier contributes its rows to the union. Replaces the former
        // count floor (entries.len() >= 64) which passed while a subtree was missing.
        //
        // Red control: drop src/v2/compiler carriers → 70 remain (passes old >= 64),
        // carrier completeness catches it. Rename a target → resolution catches it.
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

    // THE PUBLIC ENTRY POINT, which every planted-history control deliberately bypasses in order
    // to reach a topology it authored. This one enters through
    // `collect_frozen_path_deferral_additions()` so the modeled seam — resolve
    // `floor_observe_diff_comparison_readout_for_ci`, project base/head/mode/kind, cross into the
    // seed — is proven to execute end to end, which is the half no fixture can establish. It lives
    // in this module because it mutates the environment the resolver reads, and this is where that
    // mutation is serialized against other tests.
    //
    // `GUNBC_CI_DIFF_BASE` selects the OperatorOverride arm whatever the ambient CI event is, so the
    // control is deterministic on a runner and on a laptop alike; pointed at HEAD, the live roster
    // is compared against itself and cannot have grown.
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

    // THE PAYLOAD ROUTE, end to end, which the OperatorOverride control beside it deliberately does
    // not cover. The repository already proves `GITHUB_EVENT_PATH` parses into a before SHA, and the
    // recut proves a resolved comparison decides correctly once it reaches Rust; nothing joined the
    // two. This composes the whole chain on the production route:
    //
    //   GITHUB_EVENT_NAME=push + real payload file + GITHUB_SHA
    //     -> resolve_diff_baseline -> PushBeforeBaseline -> DirectComparison -> the Rust bridge
    //
    // Direct mode is the load-bearing assertion. A push resolving to merge-base is exactly the
    // fail-open that shipped in gunbc#7953's first cut, and this is the only control that reaches
    // that conclusion through the real payload rather than through a hand-built comparison.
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
            // SAFETY: `with_env_test_lock` serializes env mutation across parallel tests.
            unsafe { std::env::set_var(key, value) };
            Self { key, prior }
        }
        fn remove(key: &'static str) -> Self {
            let prior = std::env::var(key).ok();
            // SAFETY: `with_env_test_lock` serializes env mutation across parallel tests.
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

    /// The baseline read-back is a live consumer of the modeled projection
    /// (`v2.workflow.floor_diff_observe.floor_observe_diff_baseline_readout_for_ci`),
    /// executed here rather than asserted: it must ANSWER for a push-shaped event and
    /// must REFUSE — carrying the model's reason — when the event names a merge target
    /// it cannot derive. The refusal arm is the discriminating one: a readout that
    /// fabricated a base would answer both times.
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

    /// P1(b) discriminating control: `graph: None` must NOT read as
    /// `symbol_resolves: false` with zero blocking diagnostics — that vacuously passes row 3.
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

    /// The accidental-coverage roster's EXECUTING evidence, positive control and
    /// discriminating REDs together (review 50728).
    ///
    /// The authority row claims "planting a fourth unresolved type in that same file
    /// returns the gate to false while the three named rows stay exempt". I had run that
    /// by hand and reported it, which is not the same thing as it being enrolled: a manual
    /// run proves the behaviour once, on one tree, for as long as someone remembers doing
    /// it. Under gunbc.design_argument::guarantee_ladder the discriminating RED stays enrolled as the evidence that the
    /// exemption is still exactly as narrow as the row says — otherwise the roster could
    /// widen, or the predicate could stop matching on file, and nothing would notice.
    ///
    /// Three cases, because the roster is a pair and either half can fail independently:
    /// the named pair is exempt; a DIFFERENT type in the SAME file is not; the SAME type in
    /// a DIFFERENT file is not.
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

        // Positive control: both named rows are exempt, or the roster does nothing.
        for (file, ty) in CLASS_B_ACCIDENTAL_COVERAGE_EXCEPTIONS {
            assert!(
                class_b_diagnostic_is_named_exception(&unresolved_at(ty, file)),
                "named roster row ({file}, {ty}) must be exempt"
            );
        }

        // Discriminating RED 1: a different unresolved type in the SAME file still refuses.
        // This is the one that separates a named row from a per-file pattern.
        assert!(
            !class_b_diagnostic_is_named_exception(&unresolved_at(
                "v2.std.host_run.NotARealTypeControl",
                "src/v2/std/grounding.dag",
            )),
            "an unnamed type in the exempted file must NOT be exempt — otherwise the roster \
             is a file pattern that would absorb any future breakage in that file"
        );

        // Discriminating RED 2: the same type in a DIFFERENT file still refuses, so the
        // exemption cannot leak to another module that happens to name the same type.
        assert!(
            !class_b_diagnostic_is_named_exception(&unresolved_at(
                "v2.std.host_run.EmitHostRunReceipt",
                "src/v2/std/some_other_module.dag",
            )),
            "a named type in an unnamed file must NOT be exempt"
        );

        // A non-UnresolvedType hard diagnostic is never exempt, whatever its file.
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

    /// Producer control: graph-present compile with an unrelated hard diagnostic must refuse
    /// observation — not populate `blocking_hard_diagnostic_count: 0` on an unresolved symbol.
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

    /// #7915 receipt: repair PR touched only nvidia.dag and generated_artifact_drift_test.dag;
    /// broad stop-line must block skip for compile_clean_shard_a (import-closure would miss it).
    #[test]
    fn stop_line_repair_receipt_blocks_shard_a_skip() {
        let touched = repair_receipt_touched_paths();
        assert!(compile_clean_broad_stop_line_blocks_skip(
            COMPILE_CLEAN_SHARD_A_VALIDATING_ENTRY,
            &touched
        ));
    }

    /// Mechanism-touch pair (7933A): same .dag touch blocks shard_a skip under the broad rule.
    #[test]
    fn stop_line_mechanism_touch_dag_blocks_shard_a_skip() {
        let touched = vec!["src/v2/lens/module_graph.dag".to_string()];
        assert!(compile_clean_broad_stop_line_blocks_skip(
            COMPILE_CLEAN_SHARD_A_VALIDATING_ENTRY,
            &touched
        ));
    }

    /// Docs-only touches must not trigger the broad stop-line.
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
        // RED control: same module declared in two files refuses with a located Err.
        let refusal = super::try_build_module_index(&roots);
        // GREEN control: distinct modules build fine.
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
        // With a Cargo.toml beside it, target/ is build output: the corpus
        // copy is skipped and the source file indexes alone (the CI regression:
        // target/func_env_semantic_baseline_corpus tripped the collision wall).
        std::fs::write(root.join("Cargo.toml"), "[package]\n").unwrap();
        let indexed = super::try_build_module_index(&roots);
        // RED control: without Cargo.toml the same layout is two source files
        // declaring one module — the wall must still refuse.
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
        // The 400-byte scan window is a BYTE budget over UTF-8 prose. This fixture puts an
        // em dash so that the window edge falls strictly INSIDE it, which is what made the
        // slice panic and kill the floor worker (exit 101, no terminal receipt). The pad is
        // computed rather than eyeballed so the straddle is a property of the fixture, not
        // of anyone's byte counting: the em dash starts one byte before the edge, so bytes
        // 399..402 span it and 400 is not a boundary.
        // `entry:` and `function:` come FIRST, mirroring the real rows: the scanner
        // deliberately panics when it cannot find `entry:` within the window, and that
        // refusal is correct behaviour, not the bug under test. Keeping them early isolates
        // this test to the slice.
        //
        // The prose that follows is a long run of em dashes, so every byte in the window's
        // neighbourhood belongs to a 3-byte char. The exact window edge depends on where the
        // scanner sets `search_from`, an internal this test deliberately does NOT model —
        // pinning it would make the fixture fail for the wrong reason the moment the scanner
        // moves. Shifting the run by 0/1/2 ASCII bytes covers every residue class mod 3, so
        // at least one iteration is guaranteed to put the edge strictly inside a character.
        // That is what makes the sweep discriminating rather than merely likely.
        for shift in 0..3 {
            let synthetic = format!(
                "module gunbc.ci.ci_layer_roots\n\n  SubstrateLongLaneRow {{\n    \
                 entry: \"dag/test/claim/long/x_test.dag\",\n    \
                 function: \"w_x\",\n    \
                 reason: \"{pad}{dashes} tail\",\n  }}\n",
                pad = "x".repeat(shift),
                dashes = "\u{2014}".repeat(200),
            );
            // Must not panic for any shift. The prose is truncated mid-run by design, so the
            // claim is survival plus correct extraction of the keys that precede it.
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
        // THE DISCRIMINATING RED on the host side, run against SYNTHETIC source rather than
        // the live authority. Under the representation this lane replaced, the admission's
        // FILE carried the exclusion, so a green sibling was hidden with it and executed
        // nowhere while the reconciliation still passed. Exact grain must produce a key for
        // the admitted function and none for its sibling.
        //
        // Anchoring this to a live admission was tried and rejected in review: it binds the
        // evidence to the defect's continued existence, which is the one thing the wall
        // exists to end, so the assertion loses its subject the moment a quarantine climbs
        // out (gunbc#7688 dissolves one tonight). The `.dag` witness carries the same
        // reasoning at its own grain.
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
    /// Content-keyed memo for `parse_extdeps_module_items`. Keyed on the file's own
    /// bytes (hashed), never on the path alone, so a mutated file re-parses and the
    /// memo cannot serve a stale tree — the cache-purity rule DESIGN names (key on
    /// declared-input content). The corpus argv census folds every operation row
    /// through this reader, which without the memo re-parses one module per row.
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

/// One shell-transport operation's *declaration*: the argv expression nodes and the
/// inputs the operation itself declares (name + optional default expression).
///
/// This is the single authority the generic argv materializer binds against
/// (`std.operation_argv`): the binding vocabulary is the operation's own
/// `input { .. }` block, never a fixed list the seed happens to know.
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
            // `make_param_node` lays children out as [type_expr] or [type_expr, default].
            let default = p.children.get(1).cloned();
            (name, default)
        })
        .collect()
}

/// The declaration of `service.operation` in `path`, when it carries a shell transport.
/// `None` when the module, service, operation, or shell transport is absent — the
/// caller turns that into a typed refusal rather than a panic.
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

/// One row of the corpus's shell-transport operation census, derived from the
/// declarations themselves. The witness corpus folds over these rows rather than a
/// hand-authored roster, so a newly authored operation enrolls by existing and
/// coverage is a corpus fact rather than a claim (gunbc.design_argument::single_authority, gunbc.design_argument::how_to_work).
pub struct ShellTransportOperationCensusRow {
    pub path: String,
    pub service: String,
    pub operation: String,
    pub declared_inputs: Vec<String>,
    pub argv_input_refs: Vec<String>,
    /// Declared-input names (variables intersected with `declared_inputs`) read anywhere inside `argv[0]`, calls and field accesses
    /// included. Empty means the executable position reads no input.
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

/// Every variable read anywhere under `node` (call arguments, field accesses, interpolations),
/// in first-seen order. Unlike `collect_argv_input_refs` it descends through every expression
/// form, because its question is "can an input reach this position", not "which inputs does
/// this element interpolate".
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

/// Whether a source *could* declare a shell transport: the literal keyword `transport`
/// followed, on the SAME line, by `shell`.
///
/// This is a sound necessary condition rather than a heuristic, and it is read off the
/// parser rather than guessed: `parse_transport_binding` inspects the token
/// immediately after `transport` with no `skip_newlines`, so the kind keyword cannot be
/// on a following line. Horizontal whitespace between the two is admitted because the
/// tokenizer skips it. A string literal mentioning the phrase makes this a superset,
/// which costs one parse and misses nothing.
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

/// Every shell-transport operation declared under the corpus source roots.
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

// --- REST transport fact projection (folded from rest_transport_facts.rs) ---
// Pure Node-tree reader over transport annotations — zero host I/O.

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

// --- Wire value serialization (folded from wire_value_serialize.rs) ---
// Pure coproduct wire-policy projection for interpreter REST bodies — zero host I/O.

type WireSerializeResult<T> = Result<T, String>;

/// Whether a variant is std Optional's, whose wire form is its payload. The value carries only the
/// name, so where another loaded module declares an `Optional` with the same arm, it refuses.
pub(crate) fn is_std_optional(
    type_name: &str,
    variant_name: &str,
    ctx: &v1_interpreter::InterpContext,
) -> WireSerializeResult<bool> {
    if type_name != "Optional" || !matches!(variant_name, "Present" | "Absent") {
        return Ok(false);
    }
    let foreign: Vec<String> = wire_candidates_with_arm(type_name, variant_name, ctx)
        .into_iter()
        .map(|(module, _)| module)
        .filter(|module| module != "std.optional")
        .collect();
    if foreign.is_empty() {
        return Ok(true);
    }
    Err(format!(
        "`Optional::{variant_name}` may be std.optional's or that of {}; rename the latter's type or arm",
        foreign.join(", ")
    ))
}

/// Whether a value that encodes as null is an arm whose declared form is null: a record sends it,
/// while an absent `T?` is left out.
fn is_arm_sent_as_null(
    val: &v1_interpreter::Value,
    ctx: &v1_interpreter::InterpContext,
) -> WireSerializeResult<bool> {
    let v1_interpreter::Value::Variant {
        type_name,
        variant_name,
        fields,
    } = val
    else {
        return Ok(false);
    };
    let arm = wire_resolve_sym(ctx, *variant_name);
    if !is_std_optional(&wire_resolve_sym(ctx, *type_name), &arm, ctx)? {
        return Ok(true);
    }
    match fields
        .iter()
        .find(|(k, _)| arm == "Present" && wire_resolve_sym(ctx, *k) == "value")
    {
        Some((_, payload)) => {
            crate::v1_interpreter::value_depth_guarded(|| is_arm_sent_as_null(payload, ctx))
        }
        None => Ok(false),
    }
}

fn wire_candidates_with_arm(
    type_name: &str,
    variant_name: &str,
    ctx: &v1_interpreter::InterpContext,
) -> Vec<(String, Rc<crate::v1_std_core::Node>)> {
    v1_interpreter::wire_type_candidates(ctx, type_name)
        .into_iter()
        .filter(|(_, item)| {
            item.connective == crate::v1_std_core::Connective::Disj
                && item.children.iter().any(|arm| {
                    crate::v1_std_core::authored_name_at(ctx.si(), arm.clone()) == variant_name
                })
        })
        .collect()
}

/// The wire policy of a coproduct value at a place that declares no type: its label decides when it
/// names one declaration with this arm, or several that all agree. Anything else refuses, naming
/// the type, because the default form would replace a declared one silently.
pub fn wire_coproduct_policy_for_value(
    type_name: &str,
    variant_name: &str,
    ctx: &v1_interpreter::InterpContext,
) -> WireSerializeResult<Rc<crate::v1_compiler_emit_rust::RustEnumWireSerde>> {
    let candidates = wire_candidates_with_arm(type_name, variant_name, ctx);
    let mut policies = candidates.iter().map(|(module, item)| {
        let leaf = crate::v1_std_core::authored_name_at(ctx.si(), item.clone());
        v1_interpreter::wire_coproduct_policy(ctx, module, &leaf, item)
    });
    let Some(first) = policies.next() else {
        return Err(format!(
            "no declaration of `{type_name}` with the arm `{variant_name}` is loaded, so its declared wire encoding cannot be applied"
        ));
    };
    if policies.all(|other| other == first) {
        return Ok(first);
    }
    Err(format!(
        "the coproduct `{type_name}` is declared by more than one module in this closure ({}), and they declare different wire encodings",
        candidates
            .iter()
            .map(|(module, _)| module.as_str())
            .collect::<Vec<_>>()
            .join(", ")
    ))
}

fn wire_resolve_sym(ctx: &v1_interpreter::InterpContext, sym: v1_interpreter::Symbol) -> String {
    ctx.resolve(sym)
}

pub fn value_to_wire_json(
    val: &v1_interpreter::Value,
    ctx: &v1_interpreter::InterpContext,
) -> WireSerializeResult<serde_json::Value> {
    value_to_wire_json_at(val, ctx, v1_interpreter::WirePlace::Undeclared)
}

/// Encode a value at a place whose declared type is known. That type decides the field keys and the
/// coproduct encodings all the way down; the value's own label decides only where nothing is
/// declared.
pub fn value_to_wire_json_at(
    val: &v1_interpreter::Value,
    ctx: &v1_interpreter::InterpContext,
    place: v1_interpreter::WirePlace,
) -> WireSerializeResult<serde_json::Value> {
    crate::v1_interpreter::value_depth_guarded(|| {
        // A present `T?` is a std Optional when a program built it and the bare payload when a
        // reply was decoded; the place's payload type applies to both.
        let is_optional = match val {
            v1_interpreter::Value::Variant {
                type_name,
                variant_name,
                ..
            } => is_std_optional(
                &wire_resolve_sym(ctx, *type_name),
                &wire_resolve_sym(ctx, *variant_name),
                ctx,
            )?,
            _ => false,
        };
        let place = match place.optional_payload(ctx) {
            Some(payload) if is_optional => payload,
            Some(payload) => return value_to_wire_json_at(val, ctx, payload),
            None => place,
        };
        match val {
            // `T?` is std Optional, whose wire shape is the payload itself: Present encodes its
            // `value`, Absent encodes as null, which a record field omits (proto3 JSON / serde's
            // `Option`). Routing it through the coproduct policy emitted `{"_variant":"Present",
            // "value":...}`, which Google's IAM setIamPolicy refuses at policy.bindings[].condition.
            v1_interpreter::Value::Variant {
                variant_name,
                fields,
                ..
            } if is_optional => match wire_resolve_sym(ctx, *variant_name).as_str() {
                "Absent" => Ok(serde_json::Value::Null),
                "Present" => match fields
                    .iter()
                    .find(|(k, _)| wire_resolve_sym(ctx, *k) == "value")
                {
                    Some((_, v)) => value_to_wire_json_at(v, ctx, place),
                    None => Err("Optional.Present carries no `value` field".to_string()),
                },
                other => Err(format!("Optional has no variant `{other}`")),
            },
            v1_interpreter::Value::Variant {
                type_name,
                variant_name,
                fields,
            } => serialize_variant_to_wire_json(
                &wire_resolve_sym(ctx, *type_name),
                &wire_resolve_sym(ctx, *variant_name),
                fields,
                ctx,
                place,
            ),
            v1_interpreter::Value::Null => Ok(serde_json::Value::Null),
            v1_interpreter::Value::Bool(b) => Ok(serde_json::Value::Bool(*b)),
            v1_interpreter::Value::Int(n) => Ok(serde_json::json!(*n)),
            v1_interpreter::Value::Float(f) => Ok(serde_json::json!(*f)),
            Value::Str(s) => {
                if s.starts_with('[') || s.starts_with('{') {
                    if let Ok(parsed) = serde_json::from_str::<serde_json::Value>(s) {
                        // An inlined JSON string counts at its own depth, and refuses here rather
                        // than handing the reader a document deeper than it reads.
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
                    arr.push(value_to_wire_json_at(item, ctx, place.element(ctx))?);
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
                let names: Vec<String> = m
                    .iter()
                    .filter_map(|(k, _)| match k.value_ref() {
                        Value::Str(s) => Some(s.to_string()),
                        _ => None,
                    })
                    .collect();
                for (k, v) in m.iter() {
                    let key = match k.value_ref() {
                        Value::Str(s) => s.to_string(),
                        other => {
                            return Err(format!(
                                "cannot serialize map with non-string key to JSON (got {} key)",
                                other.type_label_public()
                            ))
                        }
                    };
                    let _at = crate::v1_interpreter::claim_json_nesting(0, "[*]")?;
                    // A declared Map's keys are data. Any other map is a record a reply was decoded
                    // into, so its keys are the authored names of the place's fields.
                    let (value_place, out_key) = match place.map_value(ctx) {
                        Some(value_place) => (value_place, key),
                        None => match place.field(&key, ctx) {
                            Some(declared) => declared,
                            None if matches!(place, v1_interpreter::WirePlace::Undeclared) => (
                                v1_interpreter::WirePlace::Undeclared,
                                v1_interpreter::unowned_field_wire_key(ctx, &key, &names)?,
                            ),
                            None => (v1_interpreter::WirePlace::Undeclared, key),
                        },
                    };
                    let sent = value_to_wire_json_at(v, ctx, value_place)?;
                    insert_wire_key(&mut obj, out_key, sent, "a record")?;
                }
                Ok(serde_json::Value::Object(obj))
            }
            v1_interpreter::Value::Record { type_name, fields } => {
                let record_type = wire_resolve_sym(ctx, *type_name);
                let names: Vec<String> = fields
                    .iter()
                    .map(|(k, _)| wire_resolve_sym(ctx, *k))
                    .collect();
                let _object = crate::v1_interpreter::claim_json_nesting(1, "")?;
                let mut obj = serde_json::Map::new();
                for (k, v) in fields.iter() {
                    let _at = crate::v1_interpreter::claim_json_nesting(
                        0,
                        &format!(".{}", wire_resolve_sym(ctx, *k)),
                    )?;
                    let authored = wire_resolve_sym(ctx, *k);
                    let (field_place, key) = match place.field(&authored, ctx) {
                        Some(declared) => declared,
                        None => (
                            v1_interpreter::WirePlace::Undeclared,
                            v1_interpreter::record_field_wire_key(
                                ctx,
                                &record_type,
                                &authored,
                                &names,
                            )
                            .map_err(|reason| {
                                format!("cannot serialize record {record_type}: {reason}")
                            })?,
                        ),
                    };
                    let encoded = value_to_wire_json_at(v, ctx, field_place)?;
                    if encoded.is_null() && !is_arm_sent_as_null(v, ctx)? {
                        continue;
                    }
                    insert_wire_key(&mut obj, key, encoded, &record_type)?;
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
    place: v1_interpreter::WirePlace,
) -> WireSerializeResult<serde_json::Value> {
    use crate::v1_compiler_emit_rust::{
        data_path_wire_variant_tag, policy_is_string_variant, policy_is_untagged,
        policy_serde_tag_field,
    };
    let place = match place {
        v1_interpreter::WirePlace::Undeclared => {
            match wire_candidates_with_arm(type_name, variant_name, ctx).as_slice() {
                [(_, item)] => v1_interpreter::WirePlace::at_declaration(item),
                several => {
                    // Which of them built the value is unknown, so none may rename a payload field.
                    let renames = |item: &Rc<crate::v1_std_core::Node>| {
                        let owner = v1_interpreter::WirePlace::at_declaration(item);
                        fields.iter().any(|(k, _)| {
                            let name = wire_resolve_sym(ctx, *k);
                            owner.arm_field(variant_name, &name, ctx).1 != name
                        })
                    };
                    if several.iter().any(|(_, item)| renames(item)) {
                        return Err(format!(
                            "`{type_name}::{variant_name}` is declared by more than one module in this closure ({}), and a declaration renames its payload; give the place a type",
                            several
                                .iter()
                                .map(|(module, _)| module.as_str())
                                .collect::<Vec<_>>()
                                .join(", ")
                        ));
                    }
                    place
                }
            }
        }
        declared => declared,
    };
    let (policy, spelled) = match place.declaration(ctx) {
        Some((module, leaf, item)) => (
            v1_interpreter::wire_coproduct_policy(ctx, &module, &leaf, &item),
            format!("{module}.{leaf}"),
        ),
        None => (
            wire_coproduct_policy_for_value(type_name, variant_name, ctx)?,
            type_name.to_string(),
        ),
    };
    let value_type_name = type_name;
    let type_name = spelled.as_str();

    if policy.error_message.is_some() {
        return Err(policy
            .error_message
            .clone()
            .unwrap_or_else(|| format!("wire policy error for coproduct {type_name}")));
    }

    if policy_is_untagged(policy.clone()) {
        return serialize_untagged_variant(fields, ctx, &place, value_type_name, variant_name);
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
            let (field_place, out_key) = place.arm_field(variant_name, &name, ctx);
            let sent = value_to_wire_json_at(v, ctx, field_place)?;
            insert_wire_key(
                &mut obj,
                out_key,
                sent,
                &format!("{type_name}::{variant_name}"),
            )?;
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
        let (field_place, out_key) = place.arm_field(variant_name, &name, ctx);
        let sent = value_to_wire_json_at(v, ctx, field_place)?;
        insert_wire_key(
            &mut obj,
            out_key,
            sent,
            &format!("{type_name}::{variant_name}"),
        )?;
    }
    Ok(serde_json::Value::Object(obj))
}

fn insert_wire_key(
    obj: &mut serde_json::Map<String, serde_json::Value>,
    key: String,
    value: serde_json::Value,
    of: &str,
) -> WireSerializeResult<()> {
    if obj.contains_key(&key) {
        return Err(format!(
            "{of}: two values would be sent under the key `{key}`"
        ));
    }
    obj.insert(key, value);
    Ok(())
}

fn serialize_untagged_variant(
    fields: &[(v1_interpreter::Symbol, v1_interpreter::Value)],
    ctx: &v1_interpreter::InterpContext,
    place: &v1_interpreter::WirePlace,
    type_name: &str,
    variant_name: &str,
) -> WireSerializeResult<serde_json::Value> {
    let mut values: Vec<serde_json::Value> = fields
        .iter()
        .filter(|(_, v)| !matches!(v, v1_interpreter::Value::Null))
        .map(|(k, v)| {
            let (field_place, _) = place.arm_field(variant_name, &wire_resolve_sym(ctx, *k), ctx);
            value_to_wire_json_at(v, ctx, field_place)
        })
        .collect::<Result<Vec<_>, _>>()?;
    // serde counts the arm's declared fields, not those that carry a value.
    let arities: std::collections::BTreeSet<usize> = match place.arm_arity(variant_name, ctx) {
        Some(arity) => [arity].into(),
        None => wire_candidates_with_arm(type_name, variant_name, ctx)
            .iter()
            .filter_map(|(_, item)| {
                v1_interpreter::WirePlace::at_declaration(item).arm_arity(variant_name, ctx)
            })
            .collect(),
    };
    if arities.len() > 1 {
        return Err(format!(
            "`{type_name}::{variant_name}` is declared by more than one module in this closure with a different number of fields; give the place a type"
        ));
    }
    match arities.first().copied().unwrap_or(values.len()) {
        1 if values.is_empty() => Ok(serde_json::Value::Null),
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
                let (field_place, out_key) = place.arm_field(variant_name, &name, ctx);
                let sent = value_to_wire_json_at(v, ctx, field_place)?;
                insert_wire_key(&mut obj, out_key, sent, variant_name)?;
            }
            Ok(serde_json::Value::Object(obj))
        }
    }
}

#[cfg(test)]
mod peel_alias_fixpoint_termination {
    // Seed-retention receipt (gunbc.design_argument::self_hosting): the bounded wall-clock timeout,
    // !Send fixture thread, and in-memory CompileResult RED harness are host
    // test orchestration, retained in cli_run.rs until ROADMAP row
    // `v1-test-migration` moves these witnesses into test data.
    // That row gates "Get hand-written Rust in this repository down to zero";
    // migrate/delete this module when its executing witness is data-driven.
    // gunbc.design_argument::closed_grounded_substrate boundedness witness for the peel_alias_once_for_field_access fixpoint
    // guard (04_infer.dag the peel_alias_fixpoint_guard_note annotation). Discriminating RED:
    // pre-guard, resolve returning the input node itself re-enters the recurse
    // arm forever (measured 3M+ iterations / 396M resolve calls on the #6640
    // total-census witness); post-guard, once == n breaks at the first repeat.
    // The fixture binds a NoConnective/1-child/inferred=None name to its OWN
    // node — resolve then yields the identical node, the exact self-resolving
    // shape (e.g. `List`) from the strip-tree measurement. Rc types are !Send,
    // so the worker thread builds everything itself and reports a projection;
    // the timeout converts a regression from a suite hang into a located red.
    //
    // COVERAGE GAP, INHERITED (side-chat review of #16084): since #13939 stamps the one-child
    // resolver result's `inferred` field, this fixture leaves the peel after ONE resolver call
    // and never reaches the `once == n` guard, so deleting that guard would leave this test
    // green. What it still discriminates is the child-refusal conservation asserted below. The
    // guard's discriminating RED needs a fixture whose resolve is a true fixed point with an
    // unstamped result; until one exists, this test is not evidence for the guard.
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
            // The strip-tree mechanism: the name resolves via SymbolIndex.global_bare
            // to an unresolved stub that IS the same parameterized shape
            // (build_symbol_index_census stores unresolved stubs), so
            // resolve_node(n) == n — the resolve fixed point the recurse arm
            // loops on (measured: 3M+ iterations of one peel call pre-guard).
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
            // No files in this probe: the peel tree is synthetic, module_path is empty.
            // file_modules / module_named_imports / alias_cycles therefore come from empty_symbol_index,
            // the same constructor every other empty SymbolIndex uses.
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
                // EMPTY, NOT OMITTED. `TypeEnv` gained this field without this test site
                // being updated, which broke `cargo test --lib` outright -- invisible because
                // the Rust suite was removed from CI in 2026-07 and runs locally only. The
                // fixture asserts resolution over authored bindings, so no authored import
                // name is in play here and the empty map is the fixture's real value.
                authored_import_names: crate::v1_rt::rc_empty_map(),
                symbol_index,
                unit_variant_index: crate::v1_rt::rc_empty_map(),
                unit_variant_index_observed: false,
                equality_by_target: crate::v1_rt::rc_empty_map(),
            });
            // The pre-fix firing set: the old peel called this same resolver,
            // projected `.resolved`, and discarded these diagnostics. The fix
            // may REVEAL identities from this set; it must never RETIRE one by
            // changing which resolver judgments fire.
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

            // Positive control for the legitimate quiet probe-miss half: a
            // non-alias kernel leaf has nothing to peel and no refusal to
            // report. Keeping this at zero prevents the typed carrier change
            // from turning ordinary speculative misses into false reds.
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

            // The refusal count alone is only a change-detector; pin WHICH typed
            // refusal the peel must keep so a regression that drops the genuine
            // child refusal cannot pass on a coincidental count. The fixture's one
            // genuinely unresolvable name is the child `PeelFixpointElem` (it is not
            // a global bare name), so it must surface as the unobserved-marker-census
            // refusal. The head `PeelFixpointProbe` resolves via `global_bare` to
            // itself (the fixpoint) and must not fire a refusal at all.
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
        // Termination IS the property under test (the pre-guard control run for
        // this fixture is recorded in the PR body; the strip-tree integration
        // RED — whole-tree completion + bounded peel iterations on the #6640
        // witness — is owned by the namespace-migration lane). Strict `out == n`
        // identity is deliberately NOT asserted: resolve re-stamps node
        // decorations on return, so identity is env-shape-dependent while
        // termination + name preservation are not.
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
    // gunbc.design_argument::how_to_work cost-shape witnesses for the flat sigs-env closure
    // (04_sigs.dag the sigs_env_flat_parents_note annotation). The prior shape nested each
    // parent env recursively and lookup walked the shared import DAG as a
    // TREE with no visited state — probes multiplied per PATH (measured:
    // identical 541 signature requests cost 53.3M env probes, 902.8M after
    // #6750 widened one closure by 54 modules), with a quadratic
    // parents-prefix copy per step. These witnesses pin the two properties
    // the flat invariant rests on: (1) the flat list is bounded by DISTINCT
    // closure modules, never paths (the name dedup is load-bearing — without
    // it construction itself re-becomes path-counted and the watchdog fires);
    // (2) linearization preserves the old walk's shadowing order exactly
    // (own local, then closure-of-last-import before earlier imports).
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

    // Diamond tower, depth 64: at each level two mids (a_i, b_i) import the
    // previous join; the next join imports both. Path count to the base is
    // 2^64; distinct ancestors of the top join are exactly 3*K (a_i + b_i +
    // lower joins + base). Pre-fix, a single MISS lookup walked per-path and
    // never returned; without the name dedup, construction itself doubles
    // per level. Either regression trips the 30s watchdog; the length assert
    // is the structural tooth.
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

    // Shadowing linearization: the old walk was deep-first, LAST import
    // first. Flat order must reproduce all three consequences: (a) among
    // direct imports both defining f, the last import wins; (b) a name in
    // the LAST import's transitive closure beats the same name directly in
    // an EARLIER import; (c) own local beats every parent.
    #[test]
    fn flat_parents_preserve_deep_first_last_import_first_shadowing() {
        // (a) and (b) are properties of the *ImportScoped* linearization, not of
        // resolution in general. `NAME_RESOLUTION_POLICY_NAMESPACE_ONLY` now defaults
        // to true (§13 unique-on-chain, v1_rt.rs), under which a name defined by two
        // parents is a typed AmbiguousReference instead of a first-hit pick — so both
        // read None on the default policy, which is what made this test red. Pin the
        // policy the assertions are about, then cover the default's refusal explicitly
        // at the end rather than leaving it unstated.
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

        // Default policy (§13 NamespaceOnlyY): the same two-parent homonyms must
        // REFUSE rather than silently pick a winner by import order. Own-local still
        // resolves — it is unique on the chain, so nothing is ambiguous about it.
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

    // The .dag-level constructor threads the invariant: resolve_func_sigs
    // flattens its direct parent envs before the topo loop stores them.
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
mod annotation_erased_scan_projection {
    //! gunbc.design_argument::source_annotations: a semantic pass reads the annotation-erased projection. The module-path
    //! reader takes it from the parse, which routes annotations through their own lexical channel
    //! and reads string literals as data; these pin the discriminating direction -- a module path
    //! inside an annotation or a string must not become a reference, while the same path in
    //! program text must.

    use super::*;

    fn paths(src: &str) -> Vec<String> {
        let module_names: HashSet<String> = ["std.decl_ref".to_string()].into_iter().collect();
        referenced_module_paths_of_source("fixture/m.dag", src, &module_names)
            .unwrap_or_else(|e| panic!("fixture must parse: {e}"))
    }

    /// The second, independently discovered route into the same defect
    /// (loyal-ram-550, found by writing a dotted module path in an annotation and
    /// watching it become a real dependency edge in the source-loading fixpoint).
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

    /// The receiver of a qualified name is not a reference of its own: `std.decl_ref.child.f`
    /// names `std.decl_ref.child`, and must not also pull the parent module `std.decl_ref`.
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

    /// The over-pull at its producer: the walk records the chain `std.decl_ref.child.k` once,
    /// never its receiver prefix `std.decl_ref`, so a consumer resolving every recorded chain
    /// by longest declared prefix -- the reference-edge producer does, with no filter of its
    /// own -- names only the child module. Red before the producer withheld receiver prefixes:
    /// the edge set also held the parent `std.decl_ref`.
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

    /// RED for the dropped span: the closure-load parse refusal must name `file:line:col`.
    /// Reproducer from W7 PR #14155 -- a `data` with a String base and variant arms.
    #[test]
    fn a_closure_load_parse_refusal_names_file_line_col() {
        let module_names: HashSet<String> = HashSet::new();
        let src = "module m\n\ndata VerifiedBinaryInstallPlan: String = Planned { steps: List<ArgvCommand> } | RefusedToInstall { reason: String }\n";
        let cause = referenced_module_paths_of_source("fixture/m.dag", src, &module_names)
            .expect_err("the fixture line is a parse refusal");
        let located = regex_free_located(&cause, "fixture/m.dag");
        assert!(located, "refusal must carry file:line:col, got: {cause}");
    }

    /// Positive control: a well-formed module still reads.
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

    // matches! rather than assert_eq! deliberately: OutputDecision carries no Debug,
    // and deriving one on an interpreter carrier so a test can print it would be the
    // test dictating the shape of the thing it observes.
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

    // The discriminating control: before this repair an unrecognised variant answered
    // Full, which is the pre-funnel behaviour — so an arm added to the .dag authority
    // would have decoded as "unchanged" with no diagnostic. The refusal must name the
    // channel and the variant, because those are the two facts needed to locate the
    // drift between authority and seed.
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
    //! An `import` line does not own a module's edge set: the producer unions reference edges for
    //! every importer. Supplied fixture (pool names handed in), no corpus resolve.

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

    /// RED: the qualified reference to a module the file does not import is an edge.
    #[test]
    fn an_import_bearing_file_carries_its_unimported_reference_edge() {
        let t = edge_targets(IMPORTING, false);
        assert!(t.contains(&"v2.std.refinement".to_string()), "{t:?}");
        assert!(t.contains(&"v2.std.node".to_string()), "{t:?}");
    }

    /// The imports-only mutant is the pre-fix producer; the RED must reject it.
    #[test]
    fn the_imports_only_mutant_fails_the_red() {
        let t = edge_targets(IMPORTING, true);
        assert!(!t.contains(&"v2.std.refinement".to_string()));
    }

    /// Control: an import-less file's reference edges are the same under both producers.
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

    /// RED (reader defect): `Present` is bound by the file's own `import std.optional { Present }`.
    /// A fixture module declaring the same spelling and nearer in the containment tree must not
    /// become a phantom dependency of the importer; in a file that imports, a bare name is
    /// lexically bound, never resolved by proximity.
    #[test]
    fn a_bare_name_in_an_import_bearing_file_is_not_resolved_to_a_pool_homonym() {
        let src =
            "module test.claim.a\nimport std.optional { Present }\nfn g() -> Int { Present }\n";
        let t = homonym_edges(src);
        assert!(!t.contains(&"test.fixture.planted".to_string()), "{t:?}");
    }

    /// After the proximity climb: neither homonym is on `test.claim.a`'s ancestor chain, so
    /// the import-less file must not UniqueBare-bind the nearer planted fixture.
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
    //! The dedup that carries the edge population's identity and order law, tested on synthetic
    //! rows so the law is decided by a controlled fixture rather than by whatever the live corpus
    //! happens to contain. The live-corpus check is a separate receipt: the native producer was
    //! held to the interpreted spelling row-for-row in order before that spelling was deleted.

    use super::*;

    fn fact(path: &str, module: &str, declared: bool) -> ImportResolutionFactRaw {
        ImportResolutionFactRaw {
            path: path.to_string(),
            import_module: module.to_string(),
            target_declared: declared,
        }
    }

    /// Reference-first is not cosmetic: `module_impact_query` derives edge provenance by
    /// membership in the import-only population, so which copy of a dual-backed fact survives
    /// decides how that edge classifies.
    #[test]
    fn reference_copy_survives_when_both_sides_carry_the_same_fact() {
        let out = union_dedup_import_facts_reference_first(
            vec![fact("a.dag", "m.one", true)],
            vec![fact("a.dag", "m.one", true)],
        );
        assert_eq!(out.len(), 1, "the duplicate must collapse: {out:?}");
        assert_eq!(out[0].path, "a.dag");
    }

    /// Order is observable downstream — `module_target_index_from` conses targets in arrival
    /// order — so the union must be reference rows first, then import rows, each in input order.
    #[test]
    fn order_is_reference_rows_then_import_rows_each_in_input_order() {
        let out = union_dedup_import_facts_reference_first(
            vec![fact("r1.dag", "m.r1", true), fact("r2.dag", "m.r2", true)],
            vec![fact("i1.dag", "m.i1", true), fact("i2.dag", "m.i2", true)],
        );
        let seen: Vec<&str> = out.iter().map(|f| f.path.as_str()).collect();
        assert_eq!(seen, vec!["r1.dag", "r2.dag", "i1.dag", "i2.dag"]);
    }

    /// THE FIELD THE CENSUS EXISTS TO JUDGE. An unresolved target is a `target_declared: false`
    /// row; identity is the full triple, so the two declared-ness variants of one (path, module)
    /// pair are DIFFERENT facts and both must survive. A dedup keyed on (path, module) alone
    /// would pass every other assertion here and silently destroy the census's subject.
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

    /// First occurrence wins, and later duplicates never reorder what already landed.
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

pub fn release_process_caches_at_exit() {
    use std::mem::{forget, take};
    let whole = std::time::Instant::now();
    entry_resolve::PROCESS_RESOLVE_INDEX.with(|s| forget(take(&mut *s.borrow_mut())));
    MODULE_PATH_INDEX_CACHE.with(|c| forget(take(&mut *c.borrow_mut())));
    MODULE_GRAPH_FACTS_CACHE.with(|c| forget(take(&mut *c.borrow_mut())));
    REFERENCE_EDGE_CACHE.with(|c| forget(take(&mut *c.borrow_mut())));
    eprintln!(
        "[floor-teardown] released process caches without freeing them in {} ms (the residue after \
         this line is whatever main's return still drops)",
        whole.elapsed().as_millis()
    );
}

/// THE ONE EXCLUSION PREDICATE: which row of a prepared-subject exclusion list drops a module,
/// asked over the module's path and its authored name. Every consumer of an exclusion list --
/// the closure assembly, the whole-tree strict resolve, the floor's inventory walk, and the
/// planning receipt that names the row a seed will be dropped under -- reads this and nothing
/// else, so a receipt cannot name a row the assembly did not honour (review 66411).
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

/// THE PREPARED GRAPH KEEPS WHAT EVALUATION READS, NOT WHAT TYPECHECKING NEEDED ON THE WAY.
///
/// `TypedModule.type_env_cache`, `TypedModule.interface`, `TypedModule.occurrence_transport`, and
/// every field of `TypedModule.type_env` but its `module_path` are frontend/typecheck-time
/// carriers: their consumers run during parse, occurrence resolution, and importer typechecking,
/// and no reader of a `LoadedProgram` (`InterpContext`) touches them. A module's type environment
/// points at the types of every module it imports, so it was most of a stored program's bytes and
/// most of its decode; the one evaluator read of it, the coproduct fallback in
/// `v1_interpreter::resolve_coproduct_type_node`, is replaced by a located refusal.
fn prepared_graph_without_typecheck_caches(
    graph: &Rc<v1_compiler_compile::ResolvedGraph>,
) -> Rc<v1_compiler_compile::ResolvedGraph> {
    let empty_cache = crate::v1_compiler_infer_env::empty_type_env_cache();
    let empty_env = crate::v1_compiler_infer_env::empty_type_env();
    let empty_exports = Rc::new(im::Vector::new());
    let modules: Vec<Rc<crate::v1_compiler_infer_items::TypedModule>> = graph
        .modules
        .iter()
        .map(|m| {
            Rc::new(crate::v1_compiler_infer_items::TypedModule {
                type_env_cache: empty_cache.clone(),
                interface: Rc::new(crate::v1_compiler_infer_items::ModuleInterface {
                    summary: Rc::new(crate::std_interface_summary::InterfaceSummary {
                        exports: empty_exports.clone(),
                        ..(*m.interface.summary).clone()
                    }),
                    env: empty_env.clone(),
                    cache: empty_cache.clone(),
                }),
                occurrence_transport: None,
                type_env: Rc::new(crate::v1_compiler_infer_env::TypeEnv {
                    module_path: m.type_env.module_path.clone(),
                    ..(*empty_env).clone()
                }),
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

/// The non-verdict admission, as a PURE FUNCTION OF TWO IDENTITY SETS.
///
/// It is written this way so it can be exercised without a floor run, a fixture, or a witness
/// that actually throws — the thing that decides admission should be a pure function of two
/// sets, and the seed's discriminating red lives in `tests` below rather than only in the
/// modeled admission it mirrors.
///
/// `added` is what the run observed and the roster does not carry: the growth this wall exists
/// to refuse. `repaid` is what the roster carries and the run did not observe: a debt paid,
/// REPORTED and never refused, because refusing it makes the merge that repairs the population
/// the merge that reds the floor.
///
/// SETS, NEVER COUNTS. The case that decides the shape is a swap — one identity repaired while a
/// different identity begins producing no verdict — where `added` and `repaid` are both nonempty
/// and every count in the run is unchanged. A length comparison admits exactly that trade, which
/// is a repaired witness buying permission for an unrelated witness to lose its verdict.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct NonVerdictAdmission {
    pub added: Vec<String>,
    pub repaid: Vec<String>,
}

/// Identity-grain set difference, deterministically ordered for diagnostics and receipts.
///
/// This is deliberately not a count comparison. Equal-size sets can have different members,
/// and that swap is the load-bearing case for every roster whose rows are permissions or debt:
/// repairing one identity must not buy room for an unrelated identity to appear or disappear.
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

/// The admission itself: `added` AND `repaid` are both empty. Kept separate from the sets so a
/// caller reads the rule rather than reconstructing it. Both arms refuse for different reasons: a
/// row in `added` is an unenrolled non-verdict, and a row in `repaid` is a STALE ROW — the
/// identity answers again while the roster still names it, which is a live exemption if it later
/// regresses. Repaying and deleting the row are one act, so the repaired population is admitted
/// only once the roster row goes with it.
///
/// CORRECTED 2026-08-24 (review 55577): this docstring and the body both described an asymmetry in
/// which `repaid` was admitted, while the executing gate already refused it via
/// `stale_non_verdict`.
pub fn non_verdict_admits(admission: &NonVerdictAdmission) -> bool {
    admission.added.is_empty() && admission.repaid.is_empty()
}

#[cfg(test)]
/// `None` for an outcome the roster-join's GENERATED verdict vocabulary cannot spell.
///
/// The option is not a convenience and it is not a default: `WitnessEvalVerdict` is emitted from
/// `src/v1/expected_red_roster_join.dag`, so a new arm there is a regeneration rather than an edit
/// here. `ExitFailure` has its own arm as of the regeneration this change carries — it IS a
/// verdict: the claim reached its subject and the subject's process refused — and the join
/// classifies it StillRed, the same verdict `expected_red_arm` already holds it under. The two
/// outcomes below have no honest existing arm to borrow. Returning `None` says
/// "this seed cannot state this verdict in that vocabulary", which the caller records by NOT
/// recording — leaving the roster join's own `NotEvaluated { reason: "not_observed" }`, whose
/// disposition is exactly right and whose reason is generic. Borrowing `RuntimeError` to carry a
/// panic instead would have published a specific claim that is false, which is strictly worse
/// than a true claim that is coarse.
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
        // ITS OWN ARM, NOT A BORROWING. `ExitFailure` IS a verdict — the claim reached its
        // subject and the subject's process refused — and the generated vocabulary now spells it
        // (src/v1/expected_red_roster_join.dag, regenerated with this change), where the join
        // classifies it StillRed with the reason in the detail. Returning `None` here instead
        // would let finalize_not_observed rewrite the row into
        // `NotEvaluated { reason: "not_in_executed_manifest" }` — a fabricated claim, since the
        // claim executed and reached a verdict. The absent-reason spelling at this site is the
        // same prose claim_batch prints: a statement about what the failing site authored, not
        // an invented observation.
        ClaimOutcome::ExitFailure { code, reason } => {
            crate::v1_compiler_expected_red_roster_join::WitnessEvalVerdict::ExitFailure {
                code: *code as i64,
                reason: reason
                    .clone()
                    .unwrap_or_else(|| "no reason given".to_string()),
            }
        }
        // NO HONEST ARM TO BORROW, for the reason the two below have none. The runner could not
        // compile the fixture, so there is no compile verdict for the roster join to classify; the
        // generated `WitnessEvalVerdict` vocabulary has no arm for "the runner declined to compile
        // this", and borrowing `RuntimeError` would publish a specific claim that is false. Leaving
        // `None` keeps the join's own `NotEvaluated { reason: "not_observed" }`, whose disposition
        // is right: an uncompiled fixture is not an expected red that held.
        ClaimOutcome::Panicked { .. }
        | ClaimOutcome::NotAttempted { .. }
        | ClaimOutcome::FixtureCheckRefused { .. }
        | ClaimOutcome::CacheNamespaceUnobserved { .. } => return None,
    })
}

/// THE FALSIFIER'S ONE ENTRY AND ITS ONE PREDICATE, re-exported for the generated #[ignore] test.
///
/// The predicate is here rather than in the test body because a test that pattern-matched the
/// outcome itself would be a second adjudication of the same terminal: RefusedWithCleanupFailure
/// is a refusal, and a reader writing `matches!(_, Passed(_) | ...)` by hand is one edit away from
/// treating a cleanup failure as a pass.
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

/// The seed's emission entry and normalizer for the `.dag` fixed-point check (`gunbc.heal_check`).
pub use required_regen_host::{run_emit_generated, run_normalize_rust};

/// The derived stage0 partition's crate boundary files, produced from the authority.
///
/// Re-exported here rather than reached directly so the `gunbc stage0 emit-partition-crates`
/// operation addresses the producer through one surface, the way the regen path does.
pub use partition_crate_boundary_host::{
    run_partition_crate_boundary, BoundaryFileDisposition, PartitionCrateBoundaryOutcome,
    RenderedBoundaryFile,
};

/// The probe machinery the native route's emitted-build leg addresses: the per-job probe root
/// and the cargo/mutation verdict types a build's receipt is written from.
///
/// Re-exported here rather than reached directly so the lane addresses the producer through one
/// surface, the way the regen and partition-crate paths do.
pub use emitted_closure_compile_host::{
    lane_emit_compile_probe_root, local_emit_compile_probe_root, CargoVerdict, MutationVerdict,
    PrivateProbeRoot,
};

/// THE FIXTURE ROUTE IS TEST-FACING ONLY, AND THAT IS WHY IT HAS ITS OWN `use` RATHER THAN A LINE
/// IN THE LIST ABOVE.
///
/// `pub(crate)` under `#[cfg(test)]`: the generated `compiler_tests` module is a sibling module in
/// this crate, so it needs crate visibility to reach the route and needs nothing wider. Putting
/// these names in the production list would place them on the emitted seed's exported surface --
/// PublicSurfaceGrowth against a seed frozen for growth. An internal test function does not become
/// public surface merely because Rust needs a path to it.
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

/// The authority's own declared module path, for consumers outside this module.
///
/// Exposed rather than re-implemented: a second parser for `module <path>` would be a second
/// answer to a question this one already answers, and the two would drift.
pub fn extract_module_path_public(content: &str) -> Option<String> {
    extract_module_path(content)
}

/// THE REFERENCE COLLECTOR'S DISCRIMINATING EVIDENCE.
///
/// WHERE THIS RUNS, STATED WITHOUT FLATTERY: `cargo test` locally. The Rust suite was removed
/// from CI on 2026-07-11 (operator ruling, `gunbc.commit_workflow`
/// `commit_gate_rust_suite_removed_disposition`), so these rows are evidence that the
/// classification HOLDS, never evidence that CI re-checks it. The CI-executing half of this
/// change's evidence is the floor itself: the expected-red identities whose verdict moves
/// because the closure is corrected.
///
/// THE TWO MUTATION CONTROLS ARE WHAT MAKE THE REST NON-VACUOUS. Rows asserting "a free name is
/// an edge" and "a bound name is not" can both be satisfied by a collector that is simply wrong
/// in a compensating way, so `mutation_*` re-runs the same fixtures with binder tracking forced
/// to one answer and requires the opposite family to go red. Without them the fixtures above are
/// green-by-construction, which is the failure this whole change is about.
#[cfg(test)]
mod reference_collector_binder_fixtures {
    use super::entry_resolve::{parse_module_node_located, parsed_file_references_in_tree};
    use std::collections::BTreeSet;
    use std::rc::Rc;

    /// How the mutation controls defeat binder tracking. `Real` is production; the other two
    /// force the classification to one answer so the fixtures above must go red.
    #[derive(Clone, Copy, PartialEq)]
    enum BinderPolicy {
        Real,
        EverythingBound,
        EverythingFree,
    }

    fn free_names(source: &str) -> BTreeSet<String> {
        free_names_under(source, BinderPolicy::Real, &[])
    }

    fn free_names_under(source: &str, policy: BinderPolicy, modules: &[&str]) -> BTreeSet<String> {
        let (tree, lines) = parse_module_node_located("fixture/binder_fixture.dag", source)
            .expect("fixture parses");
        let bare = parsed_file_references_in_tree(
            "fixture",
            &mut |name| modules.contains(&name),
            &tree,
            &lines,
        )
        .expect("supported binders and reconciled occurrences")
        .bare;
        // THE MUTATION IS APPLIED TO THE RESULT, NOT TO THE PRODUCTION PATH. Forcing the answer
        // here rather than behind a flag inside `collect_node_refs` keeps the shipped collector
        // free of a test-only mode — a toggle whose only effect is "classify differently" is the
        // escape hatch gunbc.design_argument::fail_closed forbids, and it would be reachable in production.
        let bare: std::collections::HashSet<String> = match policy {
            BinderPolicy::Real => bare,
            // Everything bound: no occurrence is ever an edge.
            BinderPolicy::EverythingBound => std::collections::HashSet::new(),
            // Everything free: every occurrence is an edge, binders ignored.
            BinderPolicy::EverythingFree => {
                let mut all: std::collections::HashSet<String> = bare;
                collect_every_var_name(&tree, &mut all);
                all
            }
        };
        bare.into_iter().collect()
    }

    /// Every `ExprVar` name in the tree, binders ignored — the "everything free" mutation.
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

    /// MUTATION CONTROL 1. Treat every occurrence as bound and the free-reference family must go
    /// red. Without this, "a free name is an edge" is satisfiable by a collector that is wrong in
    /// a compensating way.
    #[test]
    fn mutation_everything_bound_reds_the_free_reference_family() {
        for source in FREE_REFERENCE_FIXTURES {
            let real = free_names_under(source, BinderPolicy::Real, &[]);
            assert!(
                real.contains("elsewhere_row"),
                "control precondition: {source:?} -> {real:?}"
            );
            let mutated = free_names_under(source, BinderPolicy::EverythingBound, &[]);
            assert!(
                !mutated.contains("elsewhere_row"),
                "mutation did not flip {source:?}"
            );
        }
    }

    /// MUTATION CONTROL 2. Treat every occurrence as free and the bound family must go red.
    #[test]
    fn mutation_everything_free_reds_the_bound_reference_family() {
        for source in BOUND_REFERENCE_FIXTURES {
            let real = free_names_under(source, BinderPolicy::Real, &[]);
            assert!(
                !real.contains("elsewhere_row"),
                "control precondition: {source:?} -> {real:?}"
            );
            let mutated = free_names_under(source, BinderPolicy::EverythingFree, &[]);
            assert!(
                mutated.contains("elsewhere_row"),
                "mutation did not flip {source:?}"
            );
        }
    }

    /// A PARAMETER USED THROUGH A FIELD ACCESS IS STILL BOUND. `rgb.r` reads the parameter
    /// `rgb`; if the field-access base escapes binder tracking, every record-shaped parameter in
    /// the corpus is misfiled.
    #[test]
    fn a_parameter_read_through_a_field_access_is_not_an_edge() {
        let names =
            free_names("module fixture\n\nfn f(rgb: RgbScaled) -> Int {\n  g(c: rgb.r)\n}\n");
        assert!(!names.contains("rgb"), "{names:?}");
    }

    /// A VARIANT PATTERN'S FIELD BINDING IS A BINDER. `Present { value: v } => v` binds `v`.
    #[test]
    fn a_variant_pattern_field_binding_is_not_an_edge() {
        let names = free_names(
            "module fixture\n\nfn f(o: Int?) -> Int {\n  match o {\n    Present { value: v } => v\n    Absent => 0\n  }\n}\n",
        );
        assert!(!names.contains("v"), "{names:?}");
    }

    #[test]
    fn a_qualified_chain_head_is_not_a_bare_reference() {
        let source = "module fixture\n\nfn f() -> Bool {\n  extdeps.browser.chromium\n}\n";
        let names = free_names_under(source, BinderPolicy::Real, &["extdeps.browser"]);
        assert!(!names.contains("extdeps"), "{names:?}");
        assert!(free_names(source).contains("extdeps"));
    }

    /// A dotted value remains a reference when its prefix names no module.
    #[test]
    fn a_chain_head_that_a_module_declares_is_still_an_edge() {
        let names = free_names(
            "module fixture\n\ntype Row { field: Bool }\ndata some_data_row: Row = Row { field: true }\n\nfn f() -> Bool {\n  some_data_row.field\n}\n",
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

    /// A LET BINDS OVER WHAT FOLLOWS IT, NOT OVER ITS OWN VALUE. `let x = x` reads the OUTER `x`,
    /// so the value position is still an edge while the later occurrence is not — the one case a
    /// flat "bound somewhere in this function" set gets wrong in the losing direction.
    #[test]
    fn a_let_value_reads_the_outer_binding() {
        let names = free_names(
            "module fixture\n\nfn f() -> Bool {\n  let elsewhere_row = elsewhere_row\n  true\n}\n",
        );
        assert!(names.contains("elsewhere_row"), "{names:?}");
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
        // THE SETUP MUST BE ABLE TO FAIL: the raw `ru_maxrss` the old reader returned has to show the
        // parent's peak here, or this host/harness no longer inherits and the pass below shows nothing.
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
