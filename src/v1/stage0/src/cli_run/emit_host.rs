// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 2 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::unneeded_struct_pattern,  // 1
    dead_code,  // 1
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
    clippy::useless_vec,
    unused_mut
)]

use super::*;
use im::HashMap;
use std::cell::Cell;
use std::collections::{BTreeSet, HashSet, VecDeque};
use std::io::Write;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicUsize, Ordering};
use std::sync::RwLock;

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

/// Process-wide counts of corpus-index clones and entries, scratch-map clones and entries,
/// disk reads and bytes, and source-identity refusals. The local census cost test brackets
/// each series of calls with a reset and checks the counters alongside the actual diagnostics.
pub fn compile_dag_diagnostic_census_cost_counts() -> (u64, u64, u64, u64, u64, u64, u64) {
    (
        crate::cli_run::CENSUS_COST_INDEX_CLONES.load(std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_INDEX_CLONED_ENTRIES.load(std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_SHARED_VEC_CLONES.load(std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_SHARED_VEC_LEN.load(std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_DISK_READS.load(std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_DISK_READ_BYTES.load(std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_IDENTITY_REFUSALS.load(std::sync::atomic::Ordering::Relaxed),
    )
}

/// Zero the seven cost counters and return them (read-and-reset, so a caller brackets one
/// census call or a run of them without subtracting an earlier snapshot).
pub fn reset_compile_dag_diagnostic_census_cost_counts() -> (u64, u64, u64, u64, u64, u64, u64) {
    (
        crate::cli_run::CENSUS_COST_INDEX_CLONES.swap(0, std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_INDEX_CLONED_ENTRIES
            .swap(0, std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_SHARED_VEC_CLONES.swap(0, std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_SHARED_VEC_LEN.swap(0, std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_DISK_READS.swap(0, std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_DISK_READ_BYTES.swap(0, std::sync::atomic::Ordering::Relaxed),
        crate::cli_run::CENSUS_COST_IDENTITY_REFUSALS.swap(0, std::sync::atomic::Ordering::Relaxed),
    )
}

/// Each call compiles the supplied source and its demand-acquired closure. The local
/// `census_cost_step0_measurement` test measures repeated calls and checks that a
/// virtual module sharing an existing module's name cannot change the next fixture's result.
///
/// Host realization backing the `compile_dag_diagnostic_census` builtin: compile an in-memory
/// `.dag` program through the v1 pipeline to the Rust render target (the same pipeline the
/// fixture rows compile through), and report the full per-class diagnostic census the
/// compile produced.
///
/// MEASUREMENT ONLY. Nothing here judges acceptance and nothing is filtered: every diagnostic the
/// compile emitted appears, advisories included, with `blocking` carried **as data** read through
/// the existing [`compile_clean_diagnostic_is_hard`] delegation so the severity policy keeps one
/// home. Callers filter. The sibling builtin collapses this same information into a `bool`, which
/// discards class identity, severity, and every advisory — the three facts a guarantee probe needs
/// in order to state which judgment fired rather than merely that something refused.
///
/// Scope, stated so a receipt cannot claim coverage it does not have (gunbc.design_argument::guarantee_ladder): this is the v1
/// pipeline to the Rust render target over a synthetic single-module source — `SyntheticProgram` ×
/// `CompileAccept` × `V1Pipeline` in `GuaranteePath` axes — **with**
/// [`crate::v1_rt::with_type_ref_hit_ne_bind_measure`] armed for the nested compile (N1a). That
/// bracket is census-only: for masked, pool-present, non-authority type refs it can emit blocking
/// `UnresolvedType` while the fixture-row compile (measure off) stays on the production
/// fail-open / `UnlistedImportUse` advisory path. Census receipts therefore must not be read as
/// production compile-clean behavior for those type positions. It observes nothing about the
/// interpreter's disposition of the same program and nothing about other emission targets.
pub fn compile_dag_diagnostic_census(source: &str) -> CompileDiagnosticCensus {
    let compiled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(
        || -> Result<_, FixtureRenderRefusal> {
            crate::v1_rt::with_type_ref_hit_ne_bind_measure(
                || -> Result<_, FixtureRenderRefusal> {
                    let pool = fixture_acquisition()
                        .map_err(|cause| FixtureRenderRefusal::ClosureUnresolvable { cause })?;
                    let sources =
                        resolve_virtual_source_with_imports(FIXTURE_SOURCE_PATH, source, &pool)
                            .map_err(|cause| FixtureRenderRefusal::ClosureUnresolvable { cause })?;
                    // THE CENSUS RUNS ON THE COMPILED GRAPH'S DIAGNOSTICS AND REQUESTS NO
                    // RENDER SUBJECT (mgr ruling msg_546ed998, after the #13037 floor repair
                    // wired a render-selection demand into this route). A census asks "which
                    // located diagnostics did the compile produce"; a render subject is not
                    // one of its inputs, and demanding one made a parse-error fixture -- whose
                    // own module never joins the compiled graph -- refuse the census instead of
                    // reporting the parse diagnostics it exists to report. The route therefore
                    // emits with an EMPTY selection: the fixed-point compile runs in full
                    // (whole-graph checks and graph-level scans included, all before any
                    // per-module work), and the empty selection renders no module, which is
                    // exactly what a census needs and nothing more. It is NOT a catch of the
                    // old refusal and a proceed, and it never widens to RenderEveryModule --
                    // the counter below and the control test make a whole-graph census render
                    // a refused regression rather than a slower pass.
                    compile_fixture_rendering_nothing(sources, &pool)
                },
            )
        },
    ));
    let result = match compiled {
        Ok(Ok(r)) => r,
        Ok(Err(refusal)) => {
            return CompileDiagnosticCensus::NotRunnable(format!(
                "compile_dag_diagnostic_census: {refusal}"
            ));
        }
        Err(_) => {
            return CompileDiagnosticCensus::NotRunnable(
                "compile_dag_diagnostic_census: the compile panicked before producing diagnostics"
                    .to_string(),
            );
        }
    };
    CompileDiagnosticCensus::Observed(compile_diagnostic_census_rows(&result.diagnostics))
}

/// Host realization backing the `compile_dag_multi_module_fixture` builtin: compile a
/// CALLER-AUTHORED SET of `.dag` modules through the v1 pipeline to the Rust render target, with
/// NO corpus roots, NO module index, and no filesystem read of any kind.
///
/// WHY THIS EXISTS BESIDE [`compile_dag_diagnostic_census`] RATHER THAN INSIDE IT. The census
/// takes ONE synthetic module and resolves its imports against
/// [`build_module_path_index_from_witness_roots`], which walks the live checkout. That makes it
/// unable to answer any question whose subject is the RELATIONSHIP BETWEEN TWO MODULES — a
/// cross-module name collision, an import that must not bind, a spelling held by both a local
/// declaration and a corpus one — because the corpus is always in the pool and the second module
/// can never be authored. Three lanes hit that wall independently before this instrument existed:
/// invalid fixtures had to be relocated out of the corpus for want of it, an ambiguity arm was
/// measured and deleted for want of it, and this repository's own DESIGN names the missing
/// multi-module compile fixture as the next-rung trigger for the acyclicity class.
///
/// CORPUS ISOLATION IS BY CONSTRUCTION, not by a flag. The supplied manifest IS the source vector
/// handed to `compile_to_resolved_with_options`; there is no code path here that consults a module
/// index, so a fixture module may reuse a corpus module's spelling and bind its OWN declaration.
/// That is the property control 5 of the witness pins, and it is what makes the instrument usable
/// for resolution questions at all.
///
/// SCOPE, stated so a receipt cannot claim coverage it does not have (gunbc.design_argument::guarantee_ladder): the v1 pipeline
/// to the Rust render target over an authored multi-module subject. It observes nothing about the
/// interpreter's disposition of the same program, nothing about other emission targets, and
/// nothing about corpus-grain prevalence. Unlike the census it does NOT arm
/// `with_type_ref_hit_ne_bind_measure`: the census arms it to sharpen masked type refs against a
/// corpus pool this instrument does not have, so arming it here would be a knob with no subject.
pub fn compile_dag_multi_module_fixture(
    paths: &[String],
    contents: &[String],
    entry: &str,
) -> MultiModuleCompileFixtureOutcome {
    if paths.len() != contents.len() {
        return MultiModuleCompileFixtureOutcome::InstrumentRefused {
            cause: format!(
                "compile_dag_multi_module_fixture: manifest is {} paths against {} contents; \
                 a source is a (path, content) pair and a ragged manifest names no subject",
                paths.len(),
                contents.len()
            ),
        };
    }
    if paths.is_empty() {
        return MultiModuleCompileFixtureOutcome::InstrumentRefused {
            cause: "compile_dag_multi_module_fixture: empty manifest — an empty subject compiles \
                    clean vacuously, which is could-not-measure wearing the subject's verdict"
                .to_string(),
        };
    }
    let sources: Vec<MultiModuleFixtureSource> = paths
        .iter()
        .zip(contents.iter())
        .map(|(p, c)| MultiModuleFixtureSource {
            path: p.clone(),
            content: c.clone(),
        })
        .collect();
    let mut seen: HashSet<&str> = HashSet::new();
    for s in sources.iter() {
        if s.path.trim().is_empty() {
            return MultiModuleCompileFixtureOutcome::InstrumentRefused {
                cause: "compile_dag_multi_module_fixture: a supplied source has an empty path"
                    .to_string(),
            };
        }
        if !seen.insert(s.path.as_str()) {
            return MultiModuleCompileFixtureOutcome::InstrumentRefused {
                cause: format!(
                    "compile_dag_multi_module_fixture: path '{}' supplied twice; which bytes are \
                     at that path is then undecidable and the digest would name neither",
                    s.path
                ),
            };
        }
    }
    if !sources.iter().any(|s| s.path == entry) {
        return MultiModuleCompileFixtureOutcome::InstrumentRefused {
            cause: format!(
                "compile_dag_multi_module_fixture: entry '{entry}' names no supplied source"
            ),
        };
    }
    let source_digest = multi_module_fixture_source_digest(&sources, entry);
    let compiler_digest = crate::closure_identity::transform_content_digest();
    let files: Vec<Rc<v1_compiler_compile::SourceFile>> = sources
        .iter()
        .map(|s| {
            Rc::new(v1_compiler_compile::SourceFile {
                path: s.path.clone(),
                content: s.content.clone(),
            })
        })
        .collect();
    let compiled = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        // A hermetic fixture's pool is empty: its manifest is its whole closure, so a generated
        // provider outside it refuses (GeneratedProviderUnavailable) instead of reaching the tree.
        let resolved = super::provider_acquire::compile_to_provider_fixed_point(
            files,
            &|_: &str| super::provider_acquire::PoolAnswer::Lacks,
            &|module: &str| {
                Err(super::provider_acquire::ClosureOfError::Closure(format!(
                    "hermetic fixture: no pool holds '{module}'"
                )))
            },
        )
        .unwrap_or_else(|cause| unreachable!("an empty pool never asks for acquisition: {cause}"));
        let module_count = match resolved.graph.clone() {
            Some(g) => g.modules.len() as i64,
            None => 0,
        };
        // Resolved-registry projection BEFORE emit consumes the graph. Subject grain: ItemInfo
        // parameter binding (with emit_ident / service_var_name transforms), keyed by source
        // identity — not emitted file bytes. Emit-path fidelity is the declared next-rung climb.
        // Walk per TypedModule registry. Bare Fn/Func names that collide across modules are
        // omitted (Absent) — never InstrumentRefused, never an un-expanded loser row.
        let resolved_rust_functions = project_resolved_rust_fn_signatures(resolved.as_ref());
        let result = emit_resolved_for_target_counting(
            resolved,
            crate::v1_compiler_artifact::RenderTarget::Rust,
            Rc::new(crate::v1_compiler_artifact::RustModuleRenderSelection::RenderEveryModule),
        );
        (module_count, resolved_rust_functions, result)
    }));
    let (module_count, resolved_rust_functions, result) = match compiled {
        Ok(r) => r,
        Err(_) => {
            return MultiModuleCompileFixtureOutcome::InstrumentRefused {
                cause: "compile_dag_multi_module_fixture: the compile panicked before producing \
                        diagnostics"
                    .to_string(),
            };
        }
    };
    let rows = compile_diagnostic_census_rows(&result.diagnostics);
    if rows.iter().any(|r| r.blocking) {
        return MultiModuleCompileFixtureOutcome::CompileRefused {
            module_count,
            diagnostics: rows,
            source_digest,
            compiler_digest,
        };
    }
    MultiModuleCompileFixtureOutcome::CompileCompleted {
        module_count,
        emitted_files: result.files.iter().map(|f| f.path.clone()).collect(),
        emitted_file_contents: result
            .files
            .iter()
            .map(|f| (f.path.clone(), f.content.clone()))
            .collect(),
        resolved_rust_functions,
        diagnostics: rows,
        source_digest,
        compiler_digest,
    }
}

/// Resolved-registry projection for the Rust emit target: one row per `FnItem` in
/// each `TypedModule.item_registry` (not the bare-name-merged `ResolvedGraph.item_registry`).
/// `ordered_parameter_names` applies `emit_ident(..., Rust)` on authored params and resource-use
/// names, then `service_var_name` per service, concatenated in that order — the same per-arm
/// transforms `emit_func_params` uses today. Not a text parse of emitted bytes.
///
/// Rows are keyed `(owner_module, declaration_name)`. When the same bare Fn/Func name appears in
/// two or more modules, those rows are **omitted** (lookup → `ResolvedRustFnAbsent`) — not an
/// instrument refusal, and not a fallback to the un-expanded per-module `ItemInfo`.
///
/// Why omit: `expand_transitive_services` writes only the bare-name-merged `graph.item_registry`,
/// and `emit_func_def` resolves services via `lookup_item` on that same merged map (no module
/// check). Publishing the loser's un-expanded local row would report missing `service_names`
/// while the emitter still binds the survivor's services — a silent wrong answer (gunbc.design_argument::fail_closed). Both
/// present/absent consumers already treat `Absent` as false on both polarities, so omission is
/// fail-closed. Service-name overlay for non-colliding names: use the expanded graph row when it
/// still names this module under that bare name.
///
/// Below ceiling on ORDER and MEMBERSHIP (gunbc.design_argument::conformance middle value — deliberate divergence with stated
/// reason on `ResolvedRustFnSignature`): second walk over ItemInfo, not a consumption of
/// `emit_func_params`. Resource arm reads `info.resource_names`; emit folds `uses` via
/// `resource_use_name_at` — nothing refuses on disagreement. Next-rung trigger: derive from the
/// same source `emit_func_params` reads (or from its emit result). Why unbuilt: emit_rust seed
/// regen would couple this instrument to #10688's live surface. Name spelling via `emit_ident` /
/// `service_var_name` is required at this grain so membership cannot miss a reserved-word or
/// camelCase name the registry arms will hand to emit.
fn project_resolved_rust_fn_signatures(
    resolved: &v1_compiler_compile::ResolvedPipelineResult,
) -> Vec<crate::cli_run::ResolvedRustFnSignature> {
    use crate::v1_compiler_artifact::RenderTarget;
    use crate::v1_compiler_emit::emit_ident;
    use crate::v1_compiler_infer_items::ItemKind;
    use crate::v1_std_core::param_node_name_at;
    use std::collections::HashMap;
    let Some(graph) = resolved.graph.as_ref() else {
        return Vec::new();
    };
    let source_indices = resolved.source_indices.clone();
    // Bare Fn/Func name → how many TypedModules publish it. Count > 1 ⇒ omit every row for
    // that name (see doc above); never publish the un-expanded loser.
    let mut bare_fn_module_count: HashMap<String, usize> = HashMap::new();
    for typed in graph.modules.iter() {
        for local in typed.item_registry.values() {
            if matches!(local.kind, ItemKind::FnItem) {
                *bare_fn_module_count.entry(local.name.clone()).or_insert(0) += 1;
            }
        }
    }
    let mut rows: Vec<crate::cli_run::ResolvedRustFnSignature> = Vec::new();
    for typed in graph.modules.iter() {
        for local in typed.item_registry.values() {
            match local.kind {
                ItemKind::FnItem => {
                    if bare_fn_module_count.get(&local.name).copied().unwrap_or(0) > 1 {
                        continue;
                    }
                    // Prefer the expanded graph registry row when it still names this module —
                    // transitive service expansion is applied there, not on TypedModule.item_registry.
                    // The graph registry is keyed on the DECLARATION IDENTITY (owner.decl), not on
                    // the bare leaf: a leaf spelled the same in two modules occupies two rows, so a
                    // bare-name read here missed every time and silently took the unexpanded local
                    // row, dropping transitive service_names at this seam.
                    let identity = crate::v1_std_core::callable_identity(std::rc::Rc::new(
                        crate::v1_std_core::DeclaredCallableIdentity {
                            owner_module_path: local.module_name.clone(),
                            decl_name: local.name.clone(),
                        },
                    ));
                    let info = match graph.item_registry.get(&identity) {
                        Some(expanded) if expanded.module_name == local.module_name => expanded,
                        _ => local,
                    };
                    let mut ordered: Vec<String> = Vec::new();
                    for p in info.params.iter() {
                        ordered.push(emit_ident(
                            param_node_name_at(p.clone(), source_indices.clone()),
                            RenderTarget::Rust,
                        ));
                    }
                    for r in info.resource_requirements.iter() {
                        ordered.push(emit_ident(r.binding_name.clone(), RenderTarget::Rust));
                    }
                    for sn in info.service_names.iter() {
                        ordered.push(crate::v1_compiler_emit_core_support::service_var_name(
                            sn.clone(),
                        ));
                    }
                    rows.push(crate::cli_run::ResolvedRustFnSignature {
                        owner_module: info.module_name.clone(),
                        declaration_name: info.name.clone(),
                        ordered_parameter_names: ordered,
                    });
                }
                ItemKind::TypeItem
                | ItemKind::DataItem
                | ItemKind::ServiceItem
                | ItemKind::ResourceItem
                | ItemKind::OtherItem => {}
            }
        }
    }
    rows.sort_by(|a, b| {
        (&a.owner_module, &a.declaration_name).cmp(&(&b.owner_module, &b.declaration_name))
    });
    rows
}

// ══════════════════════════════════════════════════════════════════════════════════════════
// THE RUNNER'S FIXTURE COMPILE (gunbc.plans.interpreter_back_doors, layer 1:
// emit-check-fixtures-are-compiled-by-the-test-runner; disposition D2 of
// gunbc.design_ruling::interpreter_back_doors_dispositions_2026_12_03).
//
// THE SAME COMPILE, REPORTED AS DATA. This drives the identical route the deleted untyped
// compile-check builtin drove -- resolve the authored fixture's imports against the
// corpus pool, compile to the Rust render target, read the emitted files -- and returns what the
// compile DECIDED (its blocking rows, or the bytes it emitted) instead of the single Bool the
// builtin returned to `.dag`. That inversion is the whole of the item: the claim is now a row
// (`gunbc.instruments.multi_module_compile_fixture.CompileFixtureRow`) and the compiler runs under
// the test runner, so the program never names a host function to compile its own subject.
//
// WHY THE BLOCKING ROWS ARE RETURNED RATHER THAN COUNTED. The builtin answered `false` for every
// nonzero hard count, so a probe refusing for a typo in its own source read exactly like the wall
// firing (gunbc.compile_diagnostic_census's header records the three costs of that). The runner
// compares the located set the author recorded against the located set the compile produced, which
// is what makes "refused for a different reason" a DID-NOT-HOLD rather than a green.
//
// WHY THIS DOES NOT REACH THE INTERPRETER. Nothing here is dispatched from `.dag`: `cli_run`'s
// claim route calls it directly, under the same `FixtureRenderRefusal` vocabulary, and a refusal is
// reported as the route's own typed refusal -- never as a held claim.
// ══════════════════════════════════════════════════════════════════════════════════════════

/// ONE BLOCKING DIAGNOSTIC OF A FIXTURE COMPILE, in the two halves of the host's own
/// `compile_clean_diagnostic_histogram_key`: the class names the variant, the subject names what it
/// fired on. Severity is not carried because only hard rows reach this type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct FixtureBlockingRow {
    pub diagnostic_class: String,
    pub subject_name: String,
    /// The module the compiler located the diagnostic in. Carried for the report, never compared:
    /// it is what tells an author whether a fixture refused because of ITS source or because of
    /// something the fixture imports — a distinction that decides whether to fix the fixture, the
    /// runner, or nothing.
    pub located_in: String,
    /// The diagnostic's own text, clipped for one line of output. Report only, never compared.
    pub detail: String,
}

impl FixtureBlockingRow {
    /// ONE LINE, for a verdict detail: the pair an expectation names, then where and what.
    pub fn located(&self) -> String {
        format!(
            "({:?}, {:?}) in {} -- {}",
            self.diagnostic_class, self.subject_name, self.located_in, self.detail
        )
    }
}

/// WHAT A FIXTURE COMPILE DECIDED. Two arms, and the third state the builtin conflated with both
/// is absent by construction: a harness refusal is the `Err` below, never a `Refused` (could-not
/// measure standing in for a verdict is the absorbing fallback gunbc.design_argument::fail_closed refuses).
#[derive(Debug, Clone)]
pub enum FixtureCheckReadout {
    /// Zero hard diagnostics. `files` are the emitted `(path, content)` pairs the selection
    /// rendered, in the order the emit produced them.
    Compiled { files: Vec<(String, String)> },
    /// The compile reported hard diagnostics; every one of them, located.
    Refused { rows: Vec<FixtureBlockingRow> },
}

/// THE RUNNER'S FIXTURE COMPILE. `entry_path` is the path the fixture's bytes enter the source
/// vector at (the emit-check surface's is `FIXTURE_SOURCE_PATH`); `read_path` is the emitted file a
/// text expectation will read, and is `None` for a refusal expectation, which reads nothing and so
/// must not widen the render selection to buy a file nobody looks at.
pub fn compile_fixture_check_readout(
    source: &str,
    entry_path: &str,
    read_path: Option<&str>,
) -> Result<FixtureCheckReadout, FixtureRenderRefusal> {
    let module_index = fixture_acquisition()
        .map_err(|cause| FixtureRenderRefusal::ClosureUnresolvable { cause })?;
    let sources = resolve_virtual_source_with_imports(entry_path, source, &module_index)
        .map_err(|cause| FixtureRenderRefusal::ClosureUnresolvable { cause })?;
    let result = compile_fixture_rendering_only_what_is_read(sources, read_path, &module_index)?;
    let rows = fixture_blocking_rows(&result.diagnostics);
    if !rows.is_empty() {
        return Ok(FixtureCheckReadout::Refused { rows });
    }
    Ok(FixtureCheckReadout::Compiled {
        files: result
            .files
            .iter()
            .map(|f| (f.path.clone(), f.content.clone()))
            .collect(),
    })
}

/// The path the census and the emit check give the caller's fixture source in the source vector.
pub(crate) const FIXTURE_SOURCE_PATH: &str = "test.dag";

/// Lookup of a named corpus source and closure of supplied fixture imports.
/// A virtual entry owns its module throughout that closure.
pub(super) trait FixtureSources {
    fn lookup(&self, module: &str) -> Result<Option<Rc<v1_compiler_compile::SourceFile>>, String>;
    fn close(
        &self,
        seeds: Vec<Rc<v1_compiler_compile::SourceFile>>,
        virtual_module: &str,
    ) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String>;
    fn compile(
        &self,
        sources: &[Rc<v1_compiler_compile::SourceFile>],
        options: Rc<v1_compiler_compile::CompilePipelineOptions>,
    ) -> Rc<v1_compiler_compile::ResolvedPipelineResult>;
}

fn fixture_acquisition() -> Result<DemandAcquisition, String> {
    DemandAcquisition::for_entry(
        &default_source_roots(),
        demand_acquire::CustomRootDuplicate::FirstRootWins,
    )
}

impl FixtureSources for DemandAcquisition {
    fn lookup(&self, module: &str) -> Result<Option<Rc<v1_compiler_compile::SourceFile>>, String> {
        self.read_fixture_module(module)
    }

    fn close(
        &self,
        seeds: Vec<Rc<v1_compiler_compile::SourceFile>>,
        virtual_module: &str,
    ) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
        self.seeded_closure_with(seeds, &|module| {
            if module == virtual_module {
                return Ok(None);
            }
            fixture_source(self, module)
        })
    }

    fn compile(
        &self,
        sources: &[Rc<v1_compiler_compile::SourceFile>],
        options: Rc<v1_compiler_compile::CompilePipelineOptions>,
    ) -> Rc<v1_compiler_compile::ResolvedPipelineResult> {
        self.compile_sources(sources, options)
    }
}

// The provider controls can supply an indexed path whose bytes have disappeared.
#[cfg(test)]
impl FixtureSources for HashMap<String, String> {
    fn lookup(&self, module: &str) -> Result<Option<Rc<v1_compiler_compile::SourceFile>>, String> {
        let Some(path) = self.get(module) else {
            return Ok(None);
        };
        let ws = process_workspace_root();
        if let Some(source) =
            demand_acquire::read_derived_roster_module_under(&ws, module, |_| true)?
        {
            return Ok(Some(source));
        }
        let content = std::fs::read_to_string(ws.join(path)).map_err(|e| {
            format!("fixture closure: module {module} at {path} could not be read: {e}")
        })?;
        Ok(Some(Rc::new(v1_compiler_compile::SourceFile {
            path: path.clone(),
            content,
        })))
    }

    fn close(
        &self,
        seeds: Vec<Rc<v1_compiler_compile::SourceFile>>,
        virtual_module: &str,
    ) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
        let session = fixture_acquisition()?;
        session.seeded_closure_with(seeds, &|module| {
            if module == virtual_module {
                return Ok(None);
            }
            match fixture_source(self, module)? {
                Some(source) => Ok(Some(source)),
                None => session.read(module),
            }
        })
    }

    fn compile(
        &self,
        sources: &[Rc<v1_compiler_compile::SourceFile>],
        options: Rc<v1_compiler_compile::CompilePipelineOptions>,
    ) -> Rc<v1_compiler_compile::ResolvedPipelineResult> {
        v1_compiler_compile::compile_to_resolved_with_options(
            Rc::new(sources.iter().cloned().collect()),
            options,
        )
    }
}

fn fixture_source(
    pool: &impl FixtureSources,
    module: &str,
) -> Result<Option<Rc<v1_compiler_compile::SourceFile>>, String> {
    if let Some(source) = pool.lookup(module)? {
        return Ok(Some(source));
    }
    let Some(stem) = module.strip_prefix("fixture.closure.rustc_") else {
        return Ok(None);
    };
    let path = format!("fixtures/fixture_closure_rustc/{stem}.dag");
    demand_acquire::read_source_snapshot(&process_workspace_root().join(&path), &path)
        .map(|bytes| {
            bytes.map(|content| {
                Rc::new(v1_compiler_compile::SourceFile {
                    path: path.clone(),
                    content,
                })
            })
        })
        .map_err(|e| format!("fixture closure: module {module} at {path} could not be read: {e}"))
}

/// Close the fixture's explicitly imported or qualified corpus modules. The virtual entry
/// keeps its authored import manifest and its own parse diagnostics for the fixture compiler.
pub(super) fn resolve_virtual_source_with_imports(
    entry_path: &str,
    content: &str,
    pool: &impl FixtureSources,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, String> {
    let virtual_module = extract_module_path(content).unwrap_or_default();
    let mut names: BTreeSet<_> = extract_import_paths(content).into_iter().collect();
    let owns = |module: &str| !matches!(fixture_source(pool, module), Ok(None));
    if let Ok((tree, lines)) = entry_resolve::parse_module_node_located(entry_path, content) {
        if let Ok(refs) = entry_resolve::parsed_file_references_in_tree(
            &virtual_module,
            &mut |module| owns(module),
            &tree,
            &lines,
        ) {
            names.extend(refs.imports.iter().cloned());
            names.extend(qualified_reference_module_paths(&refs, owns));
        }
    }
    let mut seeds = Vec::new();
    names.remove(&virtual_module);
    for name in names {
        if let Some(source) = fixture_source(pool, &name)? {
            seeds.push(source);
        }
    }
    let mut sources = pool.close(seeds, &virtual_module)?;
    sources.sort_by(|a, b| a.path.cmp(&b.path));
    sources.dedup_by(|a, b| a.path == b.path);
    sources.push(Rc::new(v1_compiler_compile::SourceFile {
        path: entry_path.to_owned(),
        content: content.to_owned(),
    }));
    Ok(sources)
}

// Generated providers on this surface must have authored bytes. An in-memory roster
// is a valid fixture import, but has no physical provider source.
fn fixture_provider_source(
    module: &str,
    pool: &impl FixtureSources,
) -> Result<Option<Rc<v1_compiler_compile::SourceFile>>, String> {
    let source = pool.lookup(module)?;
    if let Some(file) = &source {
        if super::derived_row_roster::is_derived_roster_path(&file.path) {
            let path = process_workspace_root().join(&file.path);
            let content = std::fs::read_to_string(&path)
                .map_err(|e| format!("read {}: {e}", path.display()))?;
            return Ok(Some(Rc::new(v1_compiler_compile::SourceFile {
                path: file.path.clone(),
                content,
            })));
        }
    }
    Ok(source)
}

pub(super) fn fixture_pool_answer(
    module: &str,
    pool: &impl FixtureSources,
) -> super::provider_acquire::PoolAnswer {
    use super::provider_acquire::PoolAnswer;
    match fixture_provider_source(module, pool) {
        Ok(None) => PoolAnswer::Lacks,
        Ok(Some(_)) => PoolAnswer::Holds,
        Err(_) => PoolAnswer::Unreadable,
    }
}

pub(super) fn fixture_pool_closure_of(
    module: &str,
    pool: &impl FixtureSources,
) -> Result<Vec<Rc<v1_compiler_compile::SourceFile>>, super::provider_acquire::ClosureOfError> {
    use super::provider_acquire::ClosureOfError;
    let source = fixture_provider_source(module, pool)
        .ok()
        .flatten()
        .ok_or(ClosureOfError::Unreadable)?;
    resolve_virtual_source_with_imports(
        &workspace_relative_repo_path(&source.path),
        &source.content,
        pool,
    )
    .map_err(ClosureOfError::Closure)
}

/// Select fixture-owned modules and the module that emits the requested path. The
/// judgement still sees the full closure. The agreement control compares against a full render.
fn compile_fixture_rendering_only_what_is_read(
    sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    read_path: Option<&str>,
    pool: &impl FixtureSources,
) -> Result<Rc<v1_compiler_compile::PipelineResult>, FixtureRenderRefusal> {
    // The witness-root module index is this surface's pool for generated providers.
    let resolved = fixture_fixed_point(sources, pool)?;
    // A COMPILE THAT ALREADY REFUSED IS ANSWERED BEFORE ANY RENDER IS ASKED FOR (mgr ruling
    // msg_13bc1b98, on this route's unparseable negative controls).
    //
    // `fixture_render_selection` derives the render subject from the COMPILED graph, and a module
    // that failed to parse never joins it. Asked for a subject on such a compile it refuses --
    // "none of the 0 compiled module(s) is declared in fixture source" -- and the located parse
    // diagnostic the compile had ALREADY PRODUCED goes on the floor with the refusal. That is the
    // RUNNER being unable to compile, delivered as if it were a verdict about the fixture; keeping
    // the two separate is the whole point of `FixtureCheckRefusal` in the route, and of
    // gunbc.design_argument::fail_closed (refuse, and name what you refused, rather than answer a question you
    // did not ask). The census route reached the same place from the other side and says it outright
    // in [`compile_fixture_rendering_nothing`]: a parse-error fixture must REPORT its parse
    // diagnostics rather than refuse for lack of a render subject.
    //
    // So the diagnostics of the compile are read FIRST, and when it produced any the emit request is
    // the EMPTY selection: no module renders, no whole-graph render is bought (the counters at
    // `emit_resolved_for_target_counting` keep that a control failure rather than a slower pass), and
    // the caller reads the refusal off the diagnostics the compile itself attached. Nothing is
    // fabricated -- the rows are `compile_clean_diagnostic_histogram_key` over the compile's own
    // `ErrorNode`s, the same two halves the located expectations are written against.
    if !fixture_blocking_rows(&resolved.diagnostics).is_empty() {
        return Ok(emit_fixture_rendering_nothing(resolved));
    }
    let selection = fixture_render_selection(&resolved, read_path)?;
    Ok(emit_resolved_for_target_counting(
        resolved,
        crate::v1_compiler_artifact::RenderTarget::Rust,
        selection,
    ))
}

/// THE FIXED-POINT COMPILE BOTH FIXTURE INSTRUMENTS SHARE: identical pool, identical closure
/// authority, identical resolve. Split out only so the row route can look at the compile's
/// diagnostics before a render subject is derived from what the compile managed to build.
fn fixture_fixed_point(
    sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    pool: &impl FixtureSources,
) -> Result<Rc<v1_compiler_compile::ResolvedPipelineResult>, FixtureRenderRefusal> {
    let options = v1_compiler_compile::default_compile_pipeline_options();
    super::provider_acquire::compile_to_provider_fixed_point_with(
        sources,
        |sources| pool.compile(sources, options.clone()),
        &|module: &str| fixture_pool_answer(module, pool),
        &|module: &str| fixture_pool_closure_of(module, pool),
        &super::provider_acquire::whole_pool_outside_index,
    )
    .map(|(_, resolved)| resolved)
    .map_err(|cause| FixtureRenderRefusal::ClosureUnresolvable {
        cause: cause.into_message(),
    })
}

/// THE EMPTY-SELECTION EMIT of a compile that already refused, mirroring the selection
/// [`compile_fixture_rendering_nothing`] asks for: crate-level scans run, no module renders. It goes
/// through the counted seam, so a widening to `RenderEveryModule` here would move the whole-graph
/// counter the census control test reads.
fn emit_fixture_rendering_nothing(
    resolved: Rc<v1_compiler_compile::ResolvedPipelineResult>,
) -> Rc<v1_compiler_compile::PipelineResult> {
    emit_resolved_for_target_counting(
        resolved,
        crate::v1_compiler_artifact::RenderTarget::Rust,
        Rc::new(
            crate::v1_compiler_artifact::RustModuleRenderSelection::RenderSelectedMirrors {
                basenames: Rc::new(Vec::<String>::new().into()),
            },
        ),
    )
}

/// THE HARD BLOCKING ROWS OF ONE COMPILE'S DIAGNOSTICS, in the same two halves a located
/// expectation names: the class names the variant, the subject names what it fired on. Soft
/// diagnostics are not refusals and are not carried (`gunbc.rung_drop.compile_clean_soft_hard_erosion`
/// is why the hardness test is this function's and not the caller's).
fn fixture_blocking_rows(diagnostics: &im::Vector<Rc<ErrorNode>>) -> Vec<FixtureBlockingRow> {
    diagnostics
        .iter()
        .filter(|d| compile_clean_diagnostic_is_hard(d))
        .map(|d| {
            let (diagnostic_class, subject_name, _) =
                super::compile_clean::compile_clean_diagnostic_histogram_key(d);
            let detail: String = format!("{:?}", d.diagnostic)
                .chars()
                .filter(|c| *c != '\n' && *c != '\r')
                .take(200)
                .collect();
            FixtureBlockingRow {
                diagnostic_class,
                subject_name,
                located_in: d.module_name.clone(),
                detail,
            }
        })
        .collect()
}

// RENDER-REQUEST COUNTERS AT THE HOST SEAM (floor repair C1 control, mgr ruling msg_546ed998).
// These two thread_local Cells count every render REQUEST that passes through the host seam
// `emit_resolved_for_target_counting`, by the shape requested: `RenderEveryModule` moves the
// whole-graph counter, a `RenderSelectedMirrors` with at least one basename moves the selected
// counter. They exist so the census route's claim "this route requests no render subject" is
// executed evidence, not prose: `compile_fixture_rendering_nothing` -- the only render request
// the census makes -- goes through the counting seam, so a census that widened to a whole-graph
// render (re-buying the cost the empty selection exists to not-pay) moves a counter the control
// test (`src/v1/stage0/tests/census_no_render_subject_control.rs`) reads, and the test's positive
// control (a direct `RenderEveryModule` request through the same seam moves the whole-graph
// counter by exactly one) proves the counter is not stuck at zero.
//
// WHY HERE AND NOT IN THE COMPILER: `v1_compiler_compile.rs` is a GENERATED file (its authority
// is `src/v1/compile.dag`, which cannot express `thread_local`/`Cell`; the seed's hand-item law,
// gunbc.recurring_failure_mode.regen_candidate_reverts_hand_authored_mirror, forbids hand items
// in generated files, and a CI heal round has already executed that revert on this branch). The
// census route's render REQUEST is authored in this hand file, so counting at the request site is
// both law-abiding and exactly the level the control question lives at: what the census ASKED
// for, not what the generated emit internals did internally.
thread_local! {
    static EVERY_MODULE_RENDER_CALLS: Cell<u64> = const { Cell::new(0) };
    static NON_EMPTY_SELECTED_RENDER_CALLS: Cell<u64> = const { Cell::new(0) };
}

/// How many renders through [`emit_resolved_for_target_counting`] requested `RenderEveryModule`.
/// Per-thread; the census and the control test run on the thread that calls them.
pub fn every_module_render_calls() -> u64 {
    EVERY_MODULE_RENDER_CALLS.with(Cell::get)
}

/// How many renders through [`emit_resolved_for_target_counting`] requested a
/// `RenderSelectedMirrors` selection carrying at least one basename.
pub fn non_empty_selected_render_calls() -> u64 {
    NON_EMPTY_SELECTED_RENDER_CALLS.with(Cell::get)
}

/// THE COUNTED RENDER REQUEST SEAM. Records the requested selection's shape in the counters
/// above, then delegates unchanged to `v1_compiler_compile::emit_resolved_for_target_selected`.
/// It adds no decision and changes no verdict -- the delegation is the same call the pre-counter
/// code made directly -- so the counters observe, they do not gate. Every render request made by
/// a fixture instrument in this file goes through this function:
/// `compile_fixture_rendering_only_what_is_read`, `compile_fixture_rendering_nothing` (the census
/// route), the multi-module fixture, the render-selection agreement receipt, and the
/// full-closure emit tests. The production CLI compile paths (the render-requests verb in
/// `cli_run.rs`, the compile command in `main.rs`) are not fixture instruments and do not pass
/// here -- they emit what their request asks for. Within the instruments, a census route that
/// re-widened to a whole-graph render -- by either compiler entry -- therefore moves the
/// whole-graph counter, which the control test forbids.
pub fn emit_resolved_for_target_counting(
    resolved: Rc<v1_compiler_compile::ResolvedPipelineResult>,
    target: crate::v1_compiler_artifact::RenderTarget,
    selection: Rc<crate::v1_compiler_artifact::RustModuleRenderSelection>,
) -> Rc<v1_compiler_compile::PipelineResult> {
    match &*selection {
        crate::v1_compiler_artifact::RustModuleRenderSelection::RenderEveryModule => {
            EVERY_MODULE_RENDER_CALLS.with(|c| c.set(c.get() + 1));
        }
        crate::v1_compiler_artifact::RustModuleRenderSelection::RenderSelectedMirrors {
            basenames,
        } => {
            if !basenames.is_empty() {
                NON_EMPTY_SELECTED_RENDER_CALLS.with(|c| c.set(c.get() + 1));
            }
        }
    }
    // A fixture instrument has no replacement partition in flight -- the corpus it compiles is the
    // fixture itself -- so it renders its crate roots against the seed's own compiled population.
    // The counters above observe the SELECTION, never the population; passing the compiled rows
    // here keeps that separation visible at the one place the render is requested. The output form
    // is the standalone assembly: a fixture instrument reads the emitted files as a single-package
    // population, so it keeps the crate root and the population manifest the workspace route
    // supersedes.
    v1_compiler_compile::emit_resolved_for_target_selected(
        resolved,
        target,
        selection,
        crate::gunbc_stage0_stage0_crate_partition_generated::generated_partition_crate_rows(),
        crate::v1_compiler_artifact::RustEmitOutputForm::StandaloneAssembly,
    )
}

/// COMPILE A FIXTURE CLOSURE AND RENDER NOTHING. The census route: the same fixed-point compile
/// as [`compile_fixture_rendering_only_what_is_read`] (identical pool, identical closure authority,
/// identical resolve), but the emit requests NO render subject instead of deriving one from a read
/// path. The census question -- "which located diagnostics did the compile produce" -- is answered
/// by the diagnostics the compile and the crate-level emit scans attach before per-module work
/// begins, so no module needs to render to answer it, and a fixture whose own module never joins
/// the compiled graph (a parse-error fixture) reports its parse diagnostics instead of refusing for
/// lack of a render subject. The selection is the empty one, never `RenderEveryModule`: widening
/// would re-buy the whole-graph render cost this route exists to not-ask for, and the counter at
/// `emit_resolved_for_target_counting` makes any such widening a control failure.
fn compile_fixture_rendering_nothing(
    sources: Vec<Rc<v1_compiler_compile::SourceFile>>,
    pool: &impl FixtureSources,
) -> Result<Rc<v1_compiler_compile::PipelineResult>, FixtureRenderRefusal> {
    let resolved = fixture_fixed_point(sources, pool)?;
    Ok(emit_fixture_rendering_nothing(resolved))
}

/// Why a fixture compile could not be answered. Typed, so a caller states which arm fired.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum FixtureRenderRefusal {
    /// The compiled graph holds no module whose declaration is spanned in the fixture source.
    NoFixtureModuleInClosure {
        fixture_path: String,
        closure_modules: usize,
    },
    /// A clean compile emitted no file at the read path.
    ReadPathNotEmitted {
        read_path: String,
        emitted: Vec<String>,
    },
    /// The closure authority refused to close the fixture's imported modules
    /// (`resolve_virtual_source_with_imports`), so there is no program to compile.
    ClosureUnresolvable { cause: String },
}

impl std::fmt::Display for FixtureRenderRefusal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            FixtureRenderRefusal::NoFixtureModuleInClosure {
                fixture_path,
                closure_modules,
            } => write!(
                f,
                "render selection refused: none of the {closure_modules} compiled module(s) is \
                 declared in fixture source '{fixture_path}', so there is no fixture module to \
                 render (refused rather than rendering every module)"
            ),
            FixtureRenderRefusal::ReadPathNotEmitted { read_path, emitted } => write!(
                f,
                "read path '{read_path}' names no module of the compiled closure and no \
                 crate-level file; the compile was clean and emitted {} file(s): {}",
                emitted.len(),
                emitted.join(", ")
            ),
            FixtureRenderRefusal::ClosureUnresolvable { cause } => {
                write!(
                    f,
                    "fixture closure refused by the closure authority: {cause}"
                )
            }
        }
    }
}

/// The render selection for a fixture compile, derived from the compiled graph (see
/// [`compile_fixture_rendering_only_what_is_read`]). A graph that did not survive the front end
/// is not emitted at all, so no selection is needed and an empty one is returned.
pub(crate) fn fixture_render_selection(
    resolved: &v1_compiler_compile::ResolvedPipelineResult,
    read_path: Option<&str>,
) -> Result<Rc<crate::v1_compiler_artifact::RustModuleRenderSelection>, FixtureRenderRefusal> {
    use crate::v1_compiler_artifact::RustModuleRenderSelection;
    let selected = |basenames: Vec<String>| {
        Rc::new(RustModuleRenderSelection::RenderSelectedMirrors {
            basenames: Rc::new(basenames.into()),
        })
    };
    let Some(graph) = resolved.graph.as_ref() else {
        return Ok(selected(Vec::new()));
    };
    let root = crate::v1_compiler_emit_rust::rust_source_root();
    let mut fixture: Vec<String> = Vec::new();
    let mut read: Vec<String> = Vec::new();
    for tm in graph.modules.iter() {
        let name = authored_name_at(tm.type_env.source_indices.clone(), tm.module.clone());
        let path = crate::v1_compiler_emit_rust::rust_module_emit_path(name);
        let basename = path
            .strip_prefix(root.as_str())
            .unwrap_or(&path)
            .to_string();
        if tm.module.span.file == FIXTURE_SOURCE_PATH {
            fixture.push(basename.clone());
        }
        if read_path == Some(path.as_str()) {
            read.push(basename);
        }
    }
    if fixture.is_empty() {
        return Err(FixtureRenderRefusal::NoFixtureModuleInClosure {
            fixture_path: FIXTURE_SOURCE_PATH.to_string(),
            closure_modules: graph.modules.len(),
        });
    }
    fixture.extend(read);
    fixture.sort();
    fixture.dedup();
    Ok(selected(fixture))
}

#[cfg(test)]
mod fixture_closure_union_tests {
    pub(super) static INDEX_TEST_LOCK: std::sync::Mutex<()> = std::sync::Mutex::new(());
    use super::*;

    /// The red control's member: a non-tail effectful self-call, which the rust emitter refuses
    /// (`EffectfulSelfRecursionUnrealized`, the derived form exercised by
    /// `test.claim.effectful_item_kind_collapse_witness`).
    const FIXTURE_CLOSURE_UNION_RED_MEMBER: &str = "module efr_member\nimport extdeps.filesystem.filesystem_io { Filesystem }\nfn walk(n: Int) -> Int {\n  let listed = Filesystem.List(path: \".\")\n  if n == 0 { 0 } else if listed.success { n + walk(n: n - 1) } else { 0 }\n}\n";

    /// The positive control's member: the same closure with the self-call in tail position, which is
    /// lowered to a loop and renders clean.
    const FIXTURE_CLOSURE_UNION_CLEAN_MEMBER: &str = "module efr_member\nimport extdeps.filesystem.filesystem_io { Filesystem }\nfn walk(n: Int) -> Int {\n  let listed = Filesystem.List(path: \".\")\n  if n == 0 { 0 } else if listed.success { walk(n: n - 1) } else { 0 }\n}\n";

    const FIXTURE_CLOSURE_UNION_CONTROL_PATH: &str =
        "dag/fixture_closure_union_control/efr_member.dag";

    /// A member reaching `std.graph` only through `std.syllogism`'s bare references.
    const FIXTURE_CLOSURE_REFERENCE_REACH_MEMBER: &str = "module efr_member\nimport std.syllogism { Argument, argument_is_acyclic }\nfn acyclic(a: Argument) -> Bool {\n  argument_is_acyclic(a)\n}\n";

    /// A member reaching `test.fixture.reference_derived_graph.provider` only through that
    /// consumer's dotted qualified reference (no import of the provider, no bare name).
    const FIXTURE_CLOSURE_QUALIFIED_REFERENCE_REACH_MEMBER: &str = "module efr_member\nimport test.fixture.reference_derived_graph.consumer_reference_only { uses_provider }\nfn probe() -> Int {\n  uses_provider()\n}\n";

    /// The same closure with a call to a function nothing declares.
    const FIXTURE_CLOSURE_REAL_ERROR_MEMBER: &str = "module efr_member\nimport std.syllogism { Argument }\nfn broken(a: Argument) -> Bool {\n  no_such_function_anywhere(a)\n}\n";

    /// A member that imports a type from extdeps.gunbc, so the fixture closure contains WitnessBin.Run.
    const FIXTURE_CLOSURE_GUNBC_REACH_MEMBER: &str = "module efr_member\nimport extdeps.gunbc { CrateRole }\nfn keep(r: CrateRole) -> CrateRole {\n  r\n}\n";

    /// The gunbc-reaching closure with a non-tail effectful self-call the rust emitter still refuses.
    const FIXTURE_CLOSURE_GUNBC_AND_REAL_EMIT_ERROR: &str = "module efr_member\nimport extdeps.gunbc { CrateRole }\nimport extdeps.filesystem.filesystem_io { Filesystem }\nfn walk(n: Int) -> Int {\n  let listed = Filesystem.List(path: \".\")\n  if n == 0 { 0 } else if listed.success { n + walk(n: n - 1) } else { 0 }\n}\n";

    // Resolve each control independently so its diagnostics cannot come from a previous fixture.
    fn emit_fixture_closure(content: &str) -> Result<(), String> {
        let module_index = fixture_acquisition()?;
        let sources = resolve_virtual_source_with_imports(
            FIXTURE_CLOSURE_UNION_CONTROL_PATH,
            content,
            &module_index,
        )?;
        emit_members(sources)
    }

    fn emit_members(mut sources: Vec<Rc<v1_compiler_compile::SourceFile>>) -> Result<(), String> {
        if sources.is_empty() {
            return Err("cause=FixtureClosureUnionEmpty".into());
        }
        sources.sort_by(|a, b| a.path.cmp(&b.path));
        for pair in sources.windows(2) {
            if pair[0].path == pair[1].path && pair[0].content != pair[1].content {
                return Err(format!(
                    "cause=FixtureClosureUnionConflict path={}",
                    pair[0].path
                ));
            }
        }
        sources.dedup_by(|a, b| a.path == b.path);
        let refuse = |cause: &str, what: String| format!("cause={cause} -- {what}");
        let resolved = v1_compiler_compile::compile_to_resolved(Rc::new(sources.into()));
        let located = |d: &Rc<ErrorNode>| {
            format!(
                "module={} reason=`{}`",
                d.module_name,
                diagnostic_to_message(d.diagnostic.clone())
            )
        };
        if v1_compiler_compile::emittable_graph(resolved.clone()).is_none() {
            let blocking: Vec<String> = resolved
                .diagnostics
                .iter()
                .filter(|d| {
                    crate::v1_std_core::is_interpreter_blocking_diagnostic(d.diagnostic.clone())
                })
                .map(located)
                .collect();
            return Err(refuse(
                "FixtureClosureUnionUncompilable",
                format!(
                "the union compile produced {} blocking diagnostics, so no member was rendered: {}",
                blocking.len(),
                blocking.join(" | ")
            ),
            ));
        }
        let compile_diagnostics = resolved.diagnostics.len();
        let rendered = emit_resolved_for_target_counting(
            resolved,
            crate::v1_compiler_artifact::RenderTarget::Rust,
            Rc::new(crate::v1_compiler_artifact::RustModuleRenderSelection::RenderEveryModule),
        );
        let emitted: Vec<&Rc<ErrorNode>> = rendered
            .diagnostics
            .iter()
            .skip(compile_diagnostics)
            .collect();
        let refusals: Vec<String> = emitted
            .iter()
            .filter(|d| crate::v1_std_core::is_error_diagnostic(d.diagnostic.clone()))
            .map(|d| located(d))
            .collect();
        if !refusals.is_empty() {
            return Err(refuse(
                "FixtureClosureUnionEmitRefused",
                format!(
                    "{} per-module emit refusals: {}",
                    refusals.len(),
                    refusals.join(" | ")
                ),
            ));
        }

        Ok(())
    }

    #[test]
    fn fixture_closure_union_controls() {
        for source in [
            FIXTURE_CLOSURE_UNION_CLEAN_MEMBER,
            FIXTURE_CLOSURE_REFERENCE_REACH_MEMBER,
            FIXTURE_CLOSURE_QUALIFIED_REFERENCE_REACH_MEMBER,
            FIXTURE_CLOSURE_GUNBC_REACH_MEMBER,
        ] {
            emit_fixture_closure(source).unwrap_or_else(|e| panic!("{source}: {e}"));
        }
        for (source, cause) in [
            (
                FIXTURE_CLOSURE_UNION_RED_MEMBER,
                "FixtureClosureUnionEmitRefused",
            ),
            (
                FIXTURE_CLOSURE_REAL_ERROR_MEMBER,
                "FixtureClosureUnionUncompilable",
            ),
            (
                FIXTURE_CLOSURE_GUNBC_AND_REAL_EMIT_ERROR,
                "FixtureClosureUnionEmitRefused",
            ),
        ] {
            let refusal = emit_fixture_closure(source).expect_err(source);
            assert!(
                refusal.contains(&format!("cause={cause}"))
                    && refusal.contains("module=efr_member"),
                "{source}: {refusal}"
            );
        }
    }

    #[test]
    fn an_empty_union_refuses() {
        assert_eq!(
            emit_members(vec![]).unwrap_err(),
            "cause=FixtureClosureUnionEmpty"
        );
    }

    #[test]
    fn a_path_recorded_with_two_contents_refuses() {
        let sources = ["module a", "module b"].map(|content| {
            Rc::new(v1_compiler_compile::SourceFile {
                path: "dag/x.dag".into(),
                content: content.into(),
            })
        });
        assert_eq!(
            emit_members(sources.into()).unwrap_err(),
            "cause=FixtureClosureUnionConflict path=dag/x.dag"
        );
    }

    const STDERR_CAPTURE_MEMBER: &str = "module efr_member\nimport std.shell_stream_capture { WitnessStderrCapturePolicy, BoundedTail }\nimport std.measure { byte_size }\nservice Bin {\n  operation Run {\n    input {\n      bin_path: String\n      stderr_capture: WitnessStderrCapturePolicy = BoundedTail { bytes: byte_size(count: 16) }\n    }\n    output {\n      success: Bool from \"exit_success\"\n      stderr_truncated: Bool from \"stderr_truncated\"\n      stderr_total_bytes: Int from \"stderr_total_bytes\"\n      stderr_retained_bytes: Int from \"stderr_retained_bytes\"\n    }\n    transport shell { argv: [\"{bin_path}\"] }\n  }\n}\n";

    const STDERR_CAPTURE_UNMODELED_SIBLING: &str = "module efr_member\nimport std.shell_stream_capture { WitnessStderrCapturePolicy, BoundedTail }\nimport std.measure { byte_size }\nservice Bin {\n  operation Run {\n    input {\n      bin_path: String\n      stderr_capture: WitnessStderrCapturePolicy = BoundedTail { bytes: byte_size(count: 16) }\n    }\n    output {\n      success: Bool from \"exit_success\"\n      stderr_truncated: Bool from \"stderr_truncated\"\n      stderr_total_bytes: Int from \"stderr_total_bytes\"\n      stderr_retained_bytes: Int from \"stderr_retained_bytes\"\n    }\n    transport shell { argv: [\"{bin_path}\"] }\n  }\n  operation Weird {\n    input { bin_path: String }\n    output { digest: String from \"stderr_digest_hex\" }\n    transport shell { argv: [\"{bin_path}\"] }\n  }\n}\n";

    const STDERR_CAPTURE_WITHOUT_POLICY: &str = "module efr_member\nservice Bin {\n  operation Run {\n    input { bin_path: String }\n    output {\n      success: Bool from \"exit_success\"\n      stderr_truncated: Bool from \"stderr_truncated\"\n    }\n    transport shell { argv: [\"{bin_path}\"] }\n  }\n}\n";

    const STDERR_CAPTURE_STRING_POLICY: &str = "module efr_member\nservice Bin {\n  operation Run {\n    input {\n      bin_path: String\n      stderr_capture: String\n    }\n    output {\n      success: Bool from \"exit_success\"\n      stderr_truncated: Bool from \"stderr_truncated\"\n    }\n    transport shell { argv: [\"{bin_path}\"] }\n  }\n}\n";

    const STDERR_CAPTURE_OPTIONAL_POLICY: &str = "module efr_member\nimport std.shell_stream_capture { WitnessStderrCapturePolicy }\nservice Bin {\n  operation Run {\n    input {\n      bin_path: String\n      stderr_capture: WitnessStderrCapturePolicy?\n    }\n    output {\n      success: Bool from \"exit_success\"\n      stderr_truncated: Bool from \"stderr_truncated\"\n    }\n    transport shell { argv: [\"{bin_path}\"] }\n  }\n}\n";

    const STDERR_CAPTURE_COLLECTION_POLICY: &str = "module efr_member\nimport std.shell_stream_capture { WitnessStderrCapturePolicy }\nservice Bin {\n  operation Run {\n    input {\n      bin_path: String\n      stderr_capture: List<WitnessStderrCapturePolicy>\n    }\n    output {\n      success: Bool from \"exit_success\"\n      stderr_truncated: Bool from \"stderr_truncated\"\n    }\n    transport shell { argv: [\"{bin_path}\"] }\n  }\n}\n";

    const STDERR_CAPTURE_HOMONYM_POLICY: &str = "module efr_member\ntype WitnessStderrCapturePolicy { mark: String }\nservice Bin {\n  operation Run {\n    input {\n      bin_path: String\n      stderr_capture: WitnessStderrCapturePolicy\n    }\n    output {\n      success: Bool from \"exit_success\"\n      stderr_truncated: Bool from \"stderr_truncated\"\n    }\n    transport shell { argv: [\"{bin_path}\"] }\n  }\n}\n";

    const GUNBC_MODULE_REACH_MEMBER: &str =
        "module efr_member\nimport extdeps.gunbc { packages }\nfn ignore() -> Int { 0 }\n";

    /// RED: extending a fixture through the process-shared index left that fixture's
    /// both-closure in the caches the claim fold reads. GREEN: the same walk still
    /// closes (syllogism reaches its reference provider) and the shared typed cache
    /// and both-closure edge map do not grow.
    #[test]
    fn fixture_closure_extension_does_not_populate_the_process_shared_index() {
        let _serial = INDEX_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let layers = crate::cli_run::witness_layer_roots();
        let shared = super::entry_resolve::try_process_shared_index(&layers)
            .unwrap_or_else(|e| panic!("process-shared index is the subject of this control: {e}"));
        let typed_before = shared.typed_module_cache.borrow().len();
        let edges_before = shared
            .both_closure_edges
            .borrow()
            .as_ref()
            .map(|e| e.ref_out.len())
            .unwrap_or(0);
        let module_index = crate::cli_run::build_module_path_index_from_witness_roots();
        let sources = crate::cli_run::resolve_virtual_source_with_imports(
            FIXTURE_SOURCE_PATH,
            FIXTURE_CLOSURE_REFERENCE_REACH_MEMBER,
            &module_index,
        )
        .unwrap_or_else(|e| panic!("fixture closure must still close: {e}"));
        assert!(
            sources.len() > 1,
            "the syllogism specimen must pull its provider, got {}",
            sources.len()
        );
        let typed_after = shared.typed_module_cache.borrow().len();
        let edges_after = shared
            .both_closure_edges
            .borrow()
            .as_ref()
            .map(|e| e.ref_out.len())
            .unwrap_or(0);
        assert_eq!(
            typed_before, typed_after,
            "fixture closure must not admit typed-cache rows on the process-shared index"
        );
        assert_eq!(
            edges_before, edges_after,
            "fixture closure must not grow both_closure_edges on the process-shared index"
        );
    }

    /// THE DISCRIMINATING RED of the class: the pre-fix loader
    /// (`try_index_for_run_or_owned_pool` over the layer roots) grows `both_closure_edges`
    /// on the process-shared index. If this greens, the green control above has no red.
    #[test]
    fn fixture_closure_extension_via_shared_index_grows_both_closure_edges() {
        let _serial = INDEX_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let layers = crate::cli_run::witness_layer_roots();
        let shared = super::entry_resolve::try_process_shared_index(&layers)
            .unwrap_or_else(|e| panic!("process-shared index is the subject of this control: {e}"));
        let edges_before = shared
            .both_closure_edges
            .borrow()
            .as_ref()
            .map(|e| e.ref_out.len())
            .unwrap_or(0);
        let module_index = crate::cli_run::build_module_path_index_from_witness_roots();
        let sources = crate::cli_run::extend_fixture_imports_on_process_shared_index(
            FIXTURE_CLOSURE_REFERENCE_REACH_MEMBER,
            &module_index,
        )
        .unwrap_or_else(|e| panic!("pre-fix shared-index extension must still close: {e}"));
        assert!(
            sources.len() > 1,
            "the syllogism specimen must pull its provider, got {}",
            sources.len()
        );
        let edges_after = shared
            .both_closure_edges
            .borrow()
            .as_ref()
            .map(|e| e.ref_out.len())
            .unwrap_or(0);
        assert!(
            edges_after > edges_before,
            "the pre-fix route must grow both_closure_edges (before={edges_before} after={edges_after})"
        );
    }

    /// PLAN-TIME CLOSURE of the forged-probe witness module (the changed-witness seed), not
    /// the in-memory probe string. If MegaRAC production paths appear, planning that witness
    /// compiled the string's imports as both-closure edges and the pin at fold-start is that
    /// increment. If they do not, the increment is the typed graph of this module itself.
    #[test]
    fn forged_probe_witness_module_both_closure_excludes_string_literal_imports() {
        let _serial = INDEX_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let layers = crate::cli_run::witness_layer_roots();
        let shared = super::entry_resolve::try_process_shared_index(&layers)
            .unwrap_or_else(|e| panic!("process-shared index is the subject of this control: {e}"));
        let scratch = super::entry_resolve::new_multi_entry_index_scratch_over(
            shared.source_files.clone(),
            &shared.source_roots,
        );
        let rel = "dag/test/claim/host/megarac_managed_host_forged_probe_witness.dag";
        let content = std::fs::read_to_string(process_workspace_root().join(rel))
            .unwrap_or_else(|e| panic!("read {rel}: {e}"));
        let source = Rc::new(v1_compiler_compile::SourceFile {
            path: rel.to_string(),
            content,
        });
        let closed =
            crate::cli_run::extend_sources_to_both_closure_fixpoint(vec![source.clone()], &scratch)
                .unwrap_or_else(|e| panic!("witness-module closure must close: {e}"));
        let megarac: Vec<String> = closed
            .iter()
            .map(|s| s.path.replace('\\', "/"))
            .filter(|p| p.contains("megarac") && p != rel)
            .collect();
        assert!(
            megarac.is_empty(),
            "planning the witness must not both-close MegaRAC production named only inside \
             forged_probe_source; pulled {megarac:?} (closure_len={})",
            closed.len()
        );
    }

    /// Scratch over an already-indexed name set is recorded as `ScratchCachesOverExistingSet`
    /// and must not refuse as a second `NameSetIndex`.
    #[test]
    fn fixture_scratch_shell_is_not_a_second_index_of_the_name_set() {
        let _serial = INDEX_TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        let layers = crate::cli_run::witness_layer_roots();
        let shared = super::entry_resolve::try_process_shared_index(&layers)
            .unwrap_or_else(|e| panic!("process-shared index is the subject of this control: {e}"));
        let before = crate::cli_run::multi_entry_index_builds();
        let _ = super::entry_resolve::new_multi_entry_index_scratch_over(
            shared.source_files.clone(),
            &shared.source_roots,
        );
        let _ = super::entry_resolve::new_multi_entry_index_scratch_over(
            shared.source_files.clone(),
            &shared.source_roots,
        );
        let after = crate::cli_run::multi_entry_index_builds();
        assert_eq!(
            after.len(),
            before.len() + 2,
            "scratches are countable constructions"
        );
        crate::cli_run::multi_entry_index_sharing_control(&after).unwrap_or_else(|e| {
            panic!("scratch kind must not refuse as a second name-set index: {e}")
        });
    }

    #[test]
    fn declared_stderr_capture_channels_do_not_refuse_the_union() {
        emit_fixture_closure(STDERR_CAPTURE_MEMBER)
            .expect("the rust shell handler realizes the declared capture channels");
    }

    #[test]
    fn an_unmodeled_shell_channel_still_refuses_the_union() {
        let refusal = emit_fixture_closure(STDERR_CAPTURE_UNMODELED_SIBLING)
            .expect_err("unmodeled stderr_digest_hex must still refuse");
        assert!(
            refusal.contains("cause=FixtureClosureUnionEmitRefused")
                && refusal.contains("stderr_digest_hex"),
            "{refusal}"
        );
    }

    #[test]
    fn capture_channels_without_stderr_capture_input_refuse_the_union() {
        // Real absent-policy route: rust emit refuses at
        // `unmodeled_shell_transport_operation_diagnostics` /
        // `ShellCapturePolicyInputAbsent` before any program is emitted.
        // `emit_shell_stderr_policy_binding`'s else-arm is not reachable from
        // this harness (the wall fires first; the generated bind fn is not on
        // this mirror). The rustc-decoy that compiled a hand-built `return Err`
        // before spawn was deleted (review 78366).
        let refusal = emit_fixture_closure(STDERR_CAPTURE_WITHOUT_POLICY)
            .expect_err("a capture channel without stderr_capture must refuse");
        assert!(
            refusal.contains("cause=FixtureClosureUnionEmitRefused")
                && refusal.contains("stderr_capture")
                && refusal.contains("transport emission is not modeled"),
            "{refusal}"
        );
    }

    fn capture_channels_refuse_unless_stderr_capture_is_the_required_scalar_policy(
        source: &str,
        label: &str,
    ) {
        let refusal = emit_fixture_closure(source)
            .expect_err("wrong stderr_capture shape must refuse at emit, not rustc");
        assert!(
            refusal.contains("cause=FixtureClosureUnionEmitRefused")
                && refusal.contains("transport emission is not modeled")
                && refusal.contains("stderr_capture"),
            "{label}: {refusal}"
        );
        assert!(
            !refusal.contains("error[E") && !refusal.contains("mismatched types"),
            "typed emission must refuse before rustc: {label}: {refusal}"
        );
    }

    #[test]
    fn capture_channels_with_string_stderr_capture_refuse_the_union() {
        capture_channels_refuse_unless_stderr_capture_is_the_required_scalar_policy(
            STDERR_CAPTURE_STRING_POLICY,
            "String",
        );
    }

    #[test]
    fn capture_channels_with_optional_stderr_capture_refuse_the_union() {
        capture_channels_refuse_unless_stderr_capture_is_the_required_scalar_policy(
            STDERR_CAPTURE_OPTIONAL_POLICY,
            "optional",
        );
    }

    #[test]
    fn capture_channels_with_collection_stderr_capture_refuse_the_union() {
        capture_channels_refuse_unless_stderr_capture_is_the_required_scalar_policy(
            STDERR_CAPTURE_COLLECTION_POLICY,
            "collection",
        );
    }

    #[test]
    fn capture_channels_with_homonym_stderr_capture_refuse_the_union() {
        capture_channels_refuse_unless_stderr_capture_is_the_required_scalar_policy(
            STDERR_CAPTURE_HOMONYM_POLICY,
            "homonym",
        );
    }

    /// Drain fragments from `v1.compiler.emit_rust` (`shell_capture_drain_start`,
    /// `shell_capture_join_project`). These tests inhabit those strings.
    ///
    /// `__stderr_complete_limit` is planted in the specimen. The production
    /// Complete bind (`emit_shell_stderr_policy_binding` →
    /// `v1_rt::read_host_budget_bytes()`) is not compiled here: a standalone
    /// rustc specimen cannot link the crate, and this harness does not call that
    /// function. Deleting the bind's `read_host_budget_bytes` call does not turn
    /// these tests red. That host-budget route is uncovered (review 78366,
    /// review 78373).
    fn rustc_and_run_emitted_capture(
        stem: &str,
        complete_limit: Option<usize>,
        tail_bytes: usize,
        stderr_payload: &str,
        stdin_payload: Option<&str>,
    ) -> std::process::Output {
        let limit = match complete_limit {
            Some(n) => format!("Some({n})"),
            None => "None".to_string(),
        };
        let (script, stdin_prelude) = match stdin_payload {
            Some(stdin) => {
                let n = stderr_payload.len();
                let combined = format!("{}{}", stderr_payload, stdin);
                (
                    format!("head -c {n} 1>&2; cat >/dev/null"),
                    format!(
                        "let __stdin_bytes: Vec<u8> = ({:?}).as_bytes().to_vec();\n\
                         let mut stdin_pipe = output.stdin.take();\n\
                         let __stdin_thread = std::thread::spawn(move || -> std::io::Result<()> {{\n\
                             use std::io::Write;\n\
                             if let Some(mut stdin) = stdin_pipe {{\n\
                                 stdin.write_all(&__stdin_bytes)?;\n\
                             }}\n\
                             Ok(())\n\
                         }});\n",
                        combined
                    ),
                )
            }
            None => (
                "printf %s '{payload}' 1>&2".to_string(),
                "let mut stdin_pipe = output.stdin.take();\n\
                 let __stdin_thread = std::thread::spawn(move || -> std::io::Result<()> {\n\
                     drop(stdin_pipe);\n\
                     Ok(())\n\
                 });\n"
                    .to_string(),
            ),
        };
        let drain = format!(
            "{}{}{}",
            crate::v1_compiler_emit_rust::shell_capture_drain_start(),
            stdin_prelude,
            crate::v1_compiler_emit_rust::shell_capture_join_project()
        );
        let program = format!(
            "fn main() -> Result<(), Box<dyn std::error::Error>> {{\n\
             let __stderr_complete_limit: Option<usize> = {limit};\n\
             let __stderr_complete_source: String = {source};\n\
             let __stderr_tail_bytes: usize = {tail};\n\
             let mut output = std::process::Command::new(\"sh\")\n\
             .args([\"-c\", \"{script}\"])\n\
             .stdin(std::process::Stdio::piped())\n\
             .stdout(std::process::Stdio::piped())\n\
             .stderr(std::process::Stdio::piped())\n\
             .spawn()?;\n\
             {drain}\n\
             print!(\"{{stderr_truncated}}|{{stderr_total_bytes}}|{{stderr_retained_bytes}}|{{stderr}}\");\n\
             Ok(())\n\
             }}\n",
            script = script.replace("{payload}", stderr_payload),
            limit = limit,
            source = if complete_limit.is_some() {
                "\"planted complete limit\".to_string()".to_string()
            } else {
                "String::new()".to_string()
            },
            tail = tail_bytes,
            drain = drain,
        );
        let root = std::env::temp_dir().join(format!(
            "gunbc-emitted-capture-{}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos(),
            stem
        ));
        std::fs::create_dir_all(&root).expect("scratch dir");
        let src = root.join("main.rs");
        let exe = root.join("specimen");
        std::fs::write(&src, program).expect("write emitted capture harness");
        let compiled = std::process::Command::new("rustc")
            .args(["--edition=2021", "-o"])
            .arg(&exe)
            .arg(&src)
            .output()
            .expect("invoke rustc");
        assert!(
            compiled.status.success(),
            "emitted capture body refused to compile: {}",
            String::from_utf8_lossy(&compiled.stderr)
        );
        let run = std::process::Command::new(&exe)
            .output()
            .expect("run emitted capture specimen");
        let _ = std::fs::remove_dir_all(&root);
        run
    }

    #[test]
    fn emitted_bounded_tail_truncates_and_keeps_the_tail() {
        let run = rustc_and_run_emitted_capture(
            "over-tail",
            None,
            16,
            "ABCDEFGHIJKLMNOPQRSTUVWXYZ0123456789",
            None,
        );
        assert!(
            run.status.success(),
            "over-tail specimen failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            "true|36|16|UVWXYZ0123456789"
        );
    }

    #[test]
    fn emitted_bounded_tail_under_cap_is_complete() {
        let run = rustc_and_run_emitted_capture("under-cap", None, 16, "abcdefghij", None);
        assert!(
            run.status.success(),
            "under-cap specimen failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            "false|10|10|abcdefghij"
        );
    }

    #[test]
    fn emitted_complete_over_budget_refuses() {
        let run =
            rustc_and_run_emitted_capture("complete-over", Some(8), 0, "abcdefghijklmnop", None);
        assert!(
            !run.status.success(),
            "Complete overflow must refuse, got stdout {:?}",
            String::from_utf8_lossy(&run.stdout)
        );
        let err = String::from_utf8_lossy(&run.stderr);
        assert!(
            err.contains("WitnessStderrCaptureCompleteBudgetExceeded")
                && err.contains("16")
                && err.contains("8"),
            "{err}"
        );
    }

    #[test]
    fn emitted_complete_under_budget_retains_all() {
        let run = rustc_and_run_emitted_capture("complete-under", Some(64), 0, "abcdefghij", None);
        assert!(
            run.status.success(),
            "under-budget Complete failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            "false|10|10|abcdefghij"
        );
    }

    #[test]
    fn emitted_stdin_and_long_stderr_does_not_deadlock() {
        let stderr = "Y".repeat(80_000);
        let stdin = "X".repeat(80_000);
        let run =
            rustc_and_run_emitted_capture("stdin-long-stderr", None, 16, &stderr, Some(&stdin));
        assert!(
            run.status.success(),
            "stdin+stderr specimen deadlocked or failed: {}",
            String::from_utf8_lossy(&run.stderr)
        );
        assert_eq!(
            String::from_utf8_lossy(&run.stdout),
            format!("true|80000|16|{}", "Y".repeat(16))
        );
    }

    #[test]
    fn reaching_extdeps_gunbc_does_not_refuse_the_union_for_capture_channels() {
        emit_fixture_closure(GUNBC_MODULE_REACH_MEMBER).unwrap_or_else(|refusal| {
            panic!("a compile-probe reach of extdeps.gunbc must emit: {refusal}");
        });
    }
}

#[cfg(test)]
mod qualified_type_reference_row_tests {
    use crate::gunbc_namespace_cut_reference_derived_candidate::ReferenceDerivedCandidateDisposition;
    use crate::v1_compiler_emit_rust::{
        build_module_index, qualified_type_reference_rows, reference_derived_row_diagnostics,
    };
    use crate::v1_compiler_infer_emit_info::{empty_emit_graph_info, EmitGraphInfo, ValueRefIndex};
    use crate::v1_compiler_infer_items::{ItemInfo, ItemKind};
    use crate::v1_std_core::{diagnostic_to_message, no_span, LeafOwner};
    use im::{HashMap, Vector};
    use std::rc::Rc;

    fn type_row(module: &str) -> Rc<ItemInfo> {
        Rc::new(ItemInfo {
            name: "Widget".to_string(),
            module_name: module.to_string(),
            kind: ItemKind::TypeItem,
            service_names: Rc::new(Vector::new()),
            resource_requirements: Rc::new(Vector::new()),
            params: Rc::new(Vector::new()),
            is_self_recursive: false,
            has_non_tail_self_call: false,
        })
    }

    fn rows_for(
        name: &str,
    ) -> Vector<(String, ReferenceDerivedCandidateDisposition, Vector<String>)> {
        let mut registry: HashMap<String, Rc<ItemInfo>> = HashMap::new();
        registry.insert("qai.owner_a.Widget".to_string(), type_row("qai.owner_a"));
        registry.insert("qai.owner_b.Widget".to_string(), type_row("qai.owner_b"));
        let registry = Rc::new(registry);
        let mut owners: HashMap<String, Rc<LeafOwner>> = HashMap::new();
        owners.insert("Widget".to_string(), Rc::new(LeafOwner::LeafAmbiguous));
        let empty = empty_emit_graph_info();
        let emit_info = Rc::new(EmitGraphInfo {
            value_refs: Rc::new(ValueRefIndex {
                item_leaf_owner_modules: Rc::new(owners),
                ..(*empty.value_refs).clone()
            }),
            ..(*empty).clone()
        });
        let mut exported: HashMap<String, bool> = HashMap::new();
        exported.insert("Widget".to_string(), true);
        let mut export_sets: HashMap<String, Rc<HashMap<String, bool>>> = HashMap::new();
        export_sets.insert("qai.owner_a".to_string(), Rc::new(exported));
        let rows = qualified_type_reference_rows(
            Rc::new(Vector::unit(name.to_string())),
            "qai.entry".to_string(),
            emit_info,
            registry.clone(),
            Rc::new(export_sets),
            Rc::new(Vector::new()),
            Rc::new(HashMap::new()),
            build_module_index(Rc::new(Vector::new()), Rc::new(HashMap::new())),
        );
        rows.iter()
            .map(|r| {
                let messages = reference_derived_row_diagnostics(
                    Rc::new(Vector::unit(r.clone())),
                    registry.clone(),
                    no_span(),
                )
                .iter()
                .map(|e| diagnostic_to_message(e.diagnostic.clone()))
                .collect();
                (r.name.clone(), (*r.disposition).clone(), messages)
            })
            .collect()
    }

    #[test]
    fn a_qualified_reference_whose_qualifier_declares_no_such_type_mints_no_ambiguity_row() {
        let rows = rows_for("qai.shapes.Color.Widget");
        assert!(
            rows.is_empty(),
            "a qualified reference is disambiguated by its qualifier, so the leaf's other owners raise no ambiguity: {rows:?}"
        );
        let declared = rows_for("qai.owner_a.Widget");
        assert_eq!(
            declared,
            Vector::unit((
                "qai.owner_a.Widget".to_string(),
                ReferenceDerivedCandidateDisposition::CandidateSurvived {
                    provider_module: "qai.owner_a".to_string()
                },
                Vector::new()
            )),
            "the qualifier that declares and exports the type survives"
        );
    }
}

#[cfg(test)]
mod closure_parse_once_controls {
    use super::super::provider_acquire::{
        parsed_spellings, parses_of, provider_rounds, reset_closure_parse_counts,
    };
    use super::*;

    const CLEAN_MEMBER: &str = "module efr_member\nimport std.syllogism { Argument, argument_is_acyclic }\nfn acyclic(a: Argument) -> Bool {\n  argument_is_acyclic(a)\n}\n";

    const REAL_ERROR_MEMBER: &str = "module efr_member\nimport std.syllogism { Argument }\nfn broken(a: Argument) -> Bool {\n  no_such_function_anywhere(a)\n}\n";

    const PARSE_ERROR_MEMBER: &str = "module efr_member\nimport std.syllogism { Argument }\nfn broken(a: Argument) -> Bool {\n  argument_is_acyclic(a)\n";

    const THREE_ERRORS_MEMBER: &str = "module efr_member\nimport std.syllogism { Argument, argument_is_acyclic }\nfn one(a: Argument) -> Bool {\n  no_such_function_anywhere(a)\n}\nfn two(a: Argument) -> Int {\n  a\n}\nfn three() -> Bool {\n  argument_is_acyclic(0)\n}\n";

    const CROSSING_MEMBER: &str = "module efr_member\nimport v2.std.text { string_is_empty }\nfn take(t: v2.std.text.String) -> Int { 0 }\nfn host_into(s: String) -> Int { take(t: s) }\n";

    fn census_fixed_point(content: &str) -> Rc<v1_compiler_compile::ResolvedPipelineResult> {
        let pool = fixture_acquisition().expect("fixture acquisition");
        let sources = resolve_virtual_source_with_imports(FIXTURE_SOURCE_PATH, content, &pool)
            .expect("fixture closure");
        fixture_fixed_point(sources, &pool).expect("census fixed point")
    }

    fn rows_of(
        result: &v1_compiler_compile::ResolvedPipelineResult,
    ) -> Vec<(String, String, String, Option<(String, String)>, bool)> {
        result
            .diagnostics
            .iter()
            .map(|d| {
                let (diagnostic_class, subject_name, pair) =
                    super::super::compile_clean::compile_clean_diagnostic_histogram_key(d);
                (
                    diagnostic_class,
                    subject_name,
                    d.module_name.clone(),
                    pair.map(|(expected, got)| (expected.to_string(), got.to_string())),
                    crate::v1_std_core::is_interpreter_blocking_diagnostic(d.diagnostic.clone()),
                )
            })
            .collect()
    }

    /// The two sides are compared as MULTISETS, so a report names the rows one side has and
    /// the other lacks; five of each is enough to find the class, and a member with hundreds of
    /// shuffled rows must not bury the report.
    fn row_multiset_report(
        fresh: &[(String, String, String, Option<(String, String)>, bool)],
        repaired: &[(String, String, String, Option<(String, String)>, bool)],
    ) -> Vec<String> {
        let mut only_fresh: Vec<String> = Vec::new();
        let mut only_repaired: Vec<String> = Vec::new();
        let mut i = 0usize;
        let mut j = 0usize;
        while i < fresh.len() && j < repaired.len() {
            match fresh[i].cmp(&repaired[j]) {
                std::cmp::Ordering::Less => {
                    only_fresh.push(format!("{:?}", &fresh[i]));
                    i += 1;
                }
                std::cmp::Ordering::Greater => {
                    only_repaired.push(format!("{:?}", &repaired[j]));
                    j += 1;
                }
                std::cmp::Ordering::Equal => {
                    i += 1;
                    j += 1;
                }
            }
        }
        only_fresh.extend(fresh[i..].iter().map(|row| format!("{row:?}")));
        only_repaired.extend(repaired[j..].iter().map(|row| format!("{row:?}")));
        let mut report = Vec::new();
        for row in only_fresh.into_iter().take(5) {
            report.push(format!("only through the fresh front end: {row}"));
        }
        for row in only_repaired.into_iter().take(5) {
            report.push(format!("only through the acquisition's front end: {row}"));
        }
        report
    }

    fn rendered_texts(rendered: &v1_compiler_compile::PipelineResult) -> Vec<(String, String)> {
        rendered
            .files
            .iter()
            .map(|file| (file.path.clone(), file.content.clone()))
            .collect()
    }

    fn assert_each_source_parsed_once(route: &str) {
        let spellings = parsed_spellings();
        assert!(
            spellings.len() >= 2,
            "{route}: the compile parsed {spellings:?}; a closure of fewer than two sources proves nothing"
        );
        for file in &spellings {
            assert_eq!(
                parses_of(file),
                1,
                "{route}: {file} was tokenized and parsed {} times",
                parses_of(file)
            );
        }
    }

    #[test]
    fn the_census_route_parses_each_closure_file_once() {
        let _serial = super::fixture_closure_union_tests::INDEX_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        reset_closure_parse_counts();
        let resolved = census_fixed_point(CLEAN_MEMBER);
        assert!(
            resolved.graph.is_some() || !resolved.diagnostics.is_empty(),
            "the census compile produced neither a graph nor a diagnostic"
        );
        assert_each_source_parsed_once("census route");
    }

    #[test]
    fn the_row_route_parses_each_closure_file_once_and_renders_the_read_file() {
        let _serial = super::fixture_closure_union_tests::INDEX_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // THE POLICY READ IS ANOTHER QUESTION, asked once per thread from its own entry
        // (dag/gunbc/compile_clean_diagnostic_policy.dag), and only its Bool stays: its graph is dropped
        // again, it does not read this fixture's closure and it does not grow with the rows. It is left
        // as it is (stern-crab-631, msg_427b6599). Asked here, on this thread, before the counting
        // begins, so the control measures the row route and not the policy's own reading.
        super::super::compile_clean::compile_clean_unlisted_import_use_blocks_cached()
            .expect("the compile-clean policy Bool must be readable before the row control counts");
        reset_closure_parse_counts();
        let pool = fixture_acquisition().expect("fixture acquisition");
        let sources = resolve_virtual_source_with_imports(FIXTURE_SOURCE_PATH, CLEAN_MEMBER, &pool)
            .expect("fixture closure");
        let read_path =
            crate::v1_compiler_emit_rust::rust_module_emit_path("efr_member".to_string());
        let rendered = compile_fixture_rendering_only_what_is_read(
            sources.clone(),
            Some(read_path.as_str()),
            &pool,
        )
        .expect("row route compile");
        assert!(
            rendered.files.iter().any(|f| f.path.contains("efr_member")),
            "the row route rendered {:?} for read path {read_path}",
            rendered
                .files
                .iter()
                .map(|f| f.path.clone())
                .collect::<Vec<String>>()
        );
        assert_each_source_parsed_once("row text route");
    }

    #[test]
    fn the_row_route_renders_the_same_text_as_a_fresh_front_end() {
        let _serial = super::fixture_closure_union_tests::INDEX_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        let pool = fixture_acquisition().expect("fixture acquisition");
        let sources = resolve_virtual_source_with_imports(FIXTURE_SOURCE_PATH, CLEAN_MEMBER, &pool)
            .expect("fixture closure");
        let read_path =
            crate::v1_compiler_emit_rust::rust_module_emit_path("efr_member".to_string());
        let rendered = compile_fixture_rendering_only_what_is_read(
            sources.clone(),
            Some(read_path.as_str()),
            &pool,
        )
        .expect("row route compile");
        let fresh_pool = HashMap::<String, String>::new();
        let fresh_rendered = compile_fixture_rendering_only_what_is_read(
            sources,
            Some(read_path.as_str()),
            &fresh_pool,
        )
        .expect("the same sources rendered through a fresh front end");
        assert_eq!(
            rendered_texts(&rendered),
            rendered_texts(&fresh_rendered),
            "the acquisition's retained front end changed the rendered text"
        );
    }

    #[test]
    fn compiling_through_the_acquisition_front_end_changes_no_row() {
        let _serial = super::fixture_closure_union_tests::INDEX_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        // The rows are compared as MULTISETS, blocking ones and advisory ones alike, in the
        // fixture members and in the large real-corpus members the arm below adds. WHY NOT THE
        // LIST: errors of type declarations come in a random order at each start on main as
        // well (im::HashMap, random hasher), so only the set is compared. An ordered
        // comparison here would flicker with nothing changed, as soon as a member has two
        // type-declaration errors in one module; a real change to the diagnostics still shows,
        // because a row that appeared or disappeared is a multiset difference. Every member is
        // judged and the failures reported together, so one run names every bad member instead
        // of stopping at the first.
        let mut mismatched_members: Vec<String> = Vec::new();
        for (name, content) in [
            ("clean member", CLEAN_MEMBER),
            ("real error in the fixture file", REAL_ERROR_MEMBER),
            ("parse error in the fixture file", PARSE_ERROR_MEMBER),
            ("three errors in the fixture file", THREE_ERRORS_MEMBER),
        ] {
            let pool = fixture_acquisition().expect("fixture acquisition");
            let sources = resolve_virtual_source_with_imports(FIXTURE_SOURCE_PATH, content, &pool)
                .expect("fixture closure");
            let fresh = super::super::provider_acquire::compile_to_provider_fixed_point(
                sources.clone(),
                &|module: &str| fixture_pool_answer(module, &pool),
                &|module: &str| fixture_pool_closure_of(module, &pool),
            )
            .map_err(|cause| format!("{name}: fresh-front-end fixed point: {cause}"))
            .expect("fresh-front-end fixed point");
            let repaired = fixture_fixed_point(sources, &pool).expect("pool-front-end fixed point");
            let mut fresh_rows = rows_of(&fresh);
            let mut repaired_rows = rows_of(&repaired);
            fresh_rows.sort();
            repaired_rows.sort();
            let report = row_multiset_report(&fresh_rows, &repaired_rows);
            if !report.is_empty() {
                mismatched_members.push(format!(
                    "{name}: fresh={} repaired={} rows\n  {}",
                    fresh_rows.len(),
                    repaired_rows.len(),
                    report.join("\n  ")
                ));
            }
            if name != "clean member" {
                assert!(
                    !repaired_rows.is_empty(),
                    "{name}: the refusing fixture produced no diagnostic row"
                );
            }
        }
        assert!(
            mismatched_members.is_empty(),
            "compiling through the acquisition's front end changed the diagnostics\n{}",
            mismatched_members.join("\n")
        );
    }

    #[test]
    fn a_generated_provider_second_round_parses_no_file_twice() {
        let _serial = super::fixture_closure_union_tests::INDEX_TEST_LOCK
            .lock()
            .unwrap_or_else(|poisoned| poisoned.into_inner());
        reset_closure_parse_counts();
        census_fixed_point(CROSSING_MEMBER);
        assert!(
            provider_rounds() >= 2,
            "the crossing fixture ran {} provider round(s); it must demand a generated provider and take a second round",
            provider_rounds()
        );
        assert_each_source_parsed_once("census route, second provider round");
    }
}
