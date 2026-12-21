// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 18 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::disallowed_macros,  // 14
    clippy::manual_unwrap_or,  // 1
    dead_code,  // 3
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
use crate::v1_interpreter;
use crate::v1_std_core::ErrorNode;
use std::cell::{Cell, RefCell};
use std::rc::Rc;

/// Read the policy row from its entire entry closure, including reference-only providers.
pub fn compile_clean_unlisted_import_use_blocks_from_policy() -> Result<bool, String> {
    compile_clean_policy_blocks_at(
        &default_source_roots(),
        "dag/gunbc/compile_clean_diagnostic_policy.dag",
    )
}

fn compile_clean_policy_blocks_at(roots: &[String], entry: &str) -> Result<bool, String> {
    let entry = resolve_entry_file_under_roots(roots, entry)
        .map_err(|e| format!("compile_clean_diagnostic_policy resolve: {e}"))?;
    let path = process_workspace_root().join(entry);
    let (graph, indices) = demand_acquire::demand_acquired_entry_resolved(
        roots,
        &path.to_string_lossy(),
        demand_acquire::CustomRootDuplicate::Refuse,
        v1_compiler_compile::default_compile_pipeline_options(),
    )
    .and_then(|(sources, result)| strict_graph_from_resolved_sources(&sources, &result))
    .map_err(|e| format!("compile_clean_diagnostic_policy resolve: {e}"))?;
    let ctx = make_eval_context(&graph, indices, v1_interpreter::ExecutionMode::Hermetic);
    match v1_interpreter::evaluate_entry(&ctx, "compile_clean_unlisted_import_use_blocks", &[]) {
        Ok(v1_interpreter::Value::Bool(b)) => Ok(b),
        Ok(other) => Err(format!(
            "compile_clean_unlisted_import_use_blocks returned `{}`, expected Bool",
            ctx.format_value(&other)
        )),
        Err(e) => Err(format!("compile_clean_unlisted_import_use_blocks: {e}")),
    }
}

pub(crate) fn compile_clean_unlisted_import_use_blocks_cached() -> Result<bool, String> {
    thread_local! {
        static CACHED: RefCell<Option<Result<bool, String>>> = const { RefCell::new(None) };
        static LOGGED_REFUSAL: Cell<bool> = const { Cell::new(false) };
    }
    CACHED.with(|c| {
        if let Some(v) = c.borrow().clone() {
            return v;
        }
        let v = compile_clean_unlisted_import_use_blocks_from_policy();
        if let Err(ref e) = v {
            LOGGED_REFUSAL.with(|logged| {
                if !logged.get() {
                    eprintln!(
                        "compile-clean policy: refused to read disposition row ({e}); failing gate"
                    );
                    logged.set(true);
                }
            });
        }
        *c.borrow_mut() = Some(v.clone());
        v
    })
}

/// Single authority (gunbc.design_argument::single_authority, gunbc.design_argument::self_hosting): whether a diagnostic blocks compile-clean.
/// `UnlistedImportUse` is governed by `gunbc.compile_clean_diagnostic_policy` (issue 11);
/// all other classes delegate to `00_core.dag` `is_interpreter_blocking_diagnostic`.
pub fn compile_clean_diagnostic_is_hard(d: &Rc<ErrorNode>) -> bool {
    use crate::v1_std_core::CompilerDiagnostic;
    match d.diagnostic.as_ref() {
        CompilerDiagnostic::UnlistedImportUse { .. } => {
            match compile_clean_unlisted_import_use_blocks_cached() {
                Ok(blocks) => blocks,
                Err(_) => true,
            }
        }
        _ => crate::v1_std_core::is_interpreter_blocking_diagnostic(d.diagnostic.clone()),
    }
}

/// Keep the histogram and fixture labels in one exhaustive projection. The
/// class is the DAG variant spelling. Only rendered type shapes form a pair
/// (an arity also has expected and got fields, but those are counts).
pub(crate) fn compile_clean_diagnostic_histogram_key(
    d: &ErrorNode,
) -> (String, String, Option<(&str, &str)>) {
    use crate::v1_std_core::CompilerDiagnostic;

    macro_rules! project {
        ($($variant:ident { $($fields:tt)* } => $subject:expr, $pair:expr;)*) => {
            match d.diagnostic.as_ref() {
                $(CompilerDiagnostic::$variant { $($fields)* } =>
                    (stringify!($variant).to_owned(), $subject, $pair),)*
            }
        };
    }

    project! {
        UnresolvedImport { module_path, .. } => module_path.clone(), None;
        MissingExport { name, .. } => name.clone(), None;
        ImportShadowedByLocalDefinition { name, .. } => name.clone(), None;
        ImportCollidesWithKernelName { name, .. } => name.clone(), None;
        KernelMintDeclarationAmbiguousAtImport { name, .. } => name.clone(), None;
        UnresolvedType { name, .. } => name.clone(), None;
        UnresolvedQualifiedReference { path, .. } => path.clone(), None;
        TypeRefMeasureBindingDisagreement { name, .. } => name.clone(), None;
        UnitVariantPhantomIdentityEvidenceUnavailable { name, .. } => name.clone(), None;
        TypeMismatch { expected, got, .. } => got.clone(), Some((expected.as_str(), got.as_str()));
        ArityMismatch { name, .. } => name.clone(), None;
        VariantNotFound { variant, .. } => variant.clone(), None;
        FieldNotFound { field, .. } => field.clone(), None;
        MethodNotFound { method, .. } => method.clone(), None;
        MethodExistenceUndecided { method, .. } => method.clone(), None;
        MethodExistenceFrontierAdmitted { method, .. } => method.clone(), None;
        ReceiverTypeUnestablished { method, .. } => method.clone(), None;
        TextRepresentationUnidentifiedAtBoundary { position, .. } => position.clone(), None;
        TextCrossingHasNoImplicitRoute { route, expected, got, .. } =>
            route.clone(), Some((expected.as_str(), got.as_str()));
        GeneratedProviderUnavailable { declaration, .. } =>
            format!("{}.{}", declaration.module_path, declaration.decl_name), None;
        FrontierOccurrenceBudgetExceeded { method, .. } => method.clone(), None;
        TestCodeReferenced { referrer, .. } => referrer.clone(), None;
        MissingField { field, .. } => field.clone(), None;
        NonExhaustiveMatch { .. } => "(non-exhaustive)".to_string(), None;
        CircularDependency { .. } => "(cycle)".to_string(), None;
        DuplicateModule { name, .. } => name.clone(), None;
        TypeAliasCycle { .. } => "(alias cycle)".to_string(), None;
        DuplicateDeclaration { name, .. } => name.clone(), None;
        MissingAnnotation { fn_name, .. } => fn_name.clone(), None;
        ParseError { message, .. } => truncate_histogram_label(message, 80), None;
        InternalError { message, .. } => compile_clean_internal_error_histogram_name(message), None;
        ComplexityUnknown { func_name, .. } => func_name.clone(), None;
        WhereRefinementUnenforced { predicate, reason, .. } => format!("{predicate}: {reason}"), None;
        VariantCollision { variant, .. } => variant.clone(), None;
        SoleConstructorViolation { type_name, .. } => type_name.clone(), None;
        KernelMintShapeMismatch { declaration_name, .. } => declaration_name.clone(), None;
        OptionalCastNotEliminated { source_type, .. } => source_type.clone(), None;
        BareNoneNotAdmittedByFieldType { field, .. } => field.clone(), None;
        ConstructorCallAdmissionRefused { constructor_decl_name, .. } => constructor_decl_name.clone(), None;
        AdmitCallersEntryNotDeclRef { constructor_decl_name, .. } => constructor_decl_name.clone(), None;
        DeclaredTypeNotInhabited { position, expected, got, .. } =>
            position.clone(), Some((expected.as_str(), got.as_str()));
        DeclaredTypeInhabitanceUndecided { position, .. } => position.clone(), None;
        DeclaredTypeInhabitanceUnmodeled { position, .. } => position.clone(), None;
        ArithmeticWithoutCarrier { operation, .. } => operation.clone(), None;
        ArithmeticAmbiguousCarrier { operation, .. } => operation.clone(), None;
        ArithmeticUndecidedCarrier { operation, .. } => operation.clone(), None;
        UnlistedImportUse { name, .. } => name.clone(), None;
        UnlistedVariantValueUse { name, .. } => name.clone(), None;
        ReferenceDerivedImportProviderUnknown { name, .. } => name.clone(), None;
        ReferenceDerivedImportExportUnproven { name, .. } => name.clone(), None;
        AmbiguousReference { name, .. } => name.clone(), None;
        SharedTypeSharingDisagreement { name, .. } => name.clone(), None;
        AmbiguousAnonymousRecordLiteral { candidates, .. } =>
            candidates.iter().cloned().collect::<Vec<_>>().join("|"), None;
        EffectfulSelfRecursionUnrealized { name, .. } => name.clone(), None;
        ModuleFilenameCollision { filename, .. } => filename.clone(), None;
        EmittedSymbolCollision { symbol, .. } => symbol.clone(), None;
        NativeEffectRealizationRefused { entry, refusals, .. } =>
            format!("{entry}: {}", refusals.iter().cloned().collect::<Vec<_>>().join("; ")), None;
        NativeIngressProgramRefused { program, reasons, .. } =>
            format!("{program}: {}", reasons.iter().cloned().collect::<Vec<_>>().join("; ")), None;
        EffectSummaryIncompleteAtFunctionValue { caller, .. } => caller.clone(), None;
        EffectSummaryIncompleteAtLocalBinding { caller, .. } => caller.clone(), None;
        CallArgumentNameUnknown { argument, .. } => argument.clone(), None;
        CallPositionalSurplus { callee, .. } => callee.clone(), None;
        CallPositionalDeficit { parameter, .. } => parameter.clone(), None;
        CallArgumentDuplicate { argument, .. } => argument.clone(), None;
        CallNamedArgOnFunctionValue { argument, .. } => argument.clone(), None;
        TypeArgumentArityMismatch { type_name, .. } => type_name.clone(), None;
        TypeArgumentKindMismatch { type_name, .. } => type_name.clone(), None;
        TypeParameterInValuePosition { name, .. } => name.clone(), None;
        EqualityOnFunctionMember { type_name, .. } => type_name.clone(), None;
        EqualityMemberUnjudgeable { type_name, .. } => type_name.clone(), None;
        EqualityOnInadmissibleType { type_name, .. } => type_name.clone(), None;
        EqualityOptionalityMismatch { optional_side, .. } => optional_side.clone(), None;
        EqualityInstantiationBlindGenericSite { declaration, .. } => declaration.clone(), None;
        CollectionKeyReachesEqualityRoute { declaration, .. } => declaration.clone(), None;
        OccurrenceTransportViolation { .. } => "(occurrence-transport-refusal)".to_string(), None;
        ContainerSpellingUnrecognized { name, .. } => name.clone(), None;
        TransportEmissionNotModeled { service, operation, .. } => format!("{service}.{operation}"), None;
        RefinementCastRefused { target, .. } => target.clone(), None;
        CastRealizationRefused { missing_realization_fact, .. } => missing_realization_fact.clone(), None;
        ServiceConfigReferenceJudgmentDeferred { field, .. } => field.clone(), None;
        AlgebraApplicationEvidenceUnavailable { receiver_type, .. } => receiver_type.clone(), None;
        SiblingOperandEffectOrderUndetermined { construct, .. } => construct.clone(), None;
        PresentArmScrutineeTypeUnresolved { pattern, .. } => pattern.clone(), None;
        TypeNameCarriesNoRecordConstructor { type_name, .. } => type_name.clone(), None;
        DeclarationRealizationGap { name, .. } => name.clone(), None;
        DeclarationRealizationProfile { grain, .. } => grain.clone(), None;
        NonCallableDataValueApplied { name, .. } => name.clone(), None;
    }
}

/// `(class, name)` key for histogram aggregation over hard diagnostics.
///
/// INTERIM hand-Rust scaffold (`CLI_RUN_COMPILE_CLEAN_DIAGNOSTIC_HISTOGRAM_SCAFFOLD_MARKER` / gunbc.design_argument::self_hosting):
/// total match over `CompilerDiagnostic` variants — no silent widening.
/// CENSUS LOCATION/KIND AXES for a diagnostic (P1-b): the rendered diagnostic span label and the
/// selected callee kind a non-callable-application refusal names. Rows carry them so a witness can
/// assert WHERE the diagnostic is and WHICH selection it names; every other class carries the
/// neutral axes (`""`, `None`).
pub fn compile_clean_diagnostic_census_axes(d: &Rc<ErrorNode>) -> (String, Option<String>) {
    let span = crate::v1_std_core::diagnostic_to_span(d.diagnostic.clone());
    let span_label = format!("{}:{}-{}", span.file, span.start, span.end);
    let kind = match &*d.diagnostic {
        crate::v1_std_core::CompilerDiagnostic::NonCallableDataValueApplied {
            selected_kind: crate::v1_std_core::SelectedCalleeKind::ModuleData,
            ..
        } => Some("ModuleData".to_string()),
        crate::v1_std_core::CompilerDiagnostic::NonCallableDataValueApplied {
            selected_kind: crate::v1_std_core::SelectedCalleeKind::LocalBinding,
            ..
        } => Some("LocalBinding".to_string()),
        _ => None,
    };
    (span_label, kind)
}

/// (`CLI_RUN_COMPILE_CLEAN_DIAGNOSTIC_HISTOGRAM_SCAFFOLD_MARKER` / gunbc.design_argument::self_hosting): a TOTAL match over
/// `CompilerDiagnostic` — a variant gains a rendered pair only by its arm being written here, and
/// the census fold reads this one extractor, never a per-consumer guess (gunbc.design_argument::single_authority). The pair TEXT is the
/// STRINGS THE CHECK SITE ALREADY RENDERED (for the inhabitance pair, the output of the type-shape
/// renderer `node_type_shape`, authority src/v1/04_types.dag); this projects those strings and never
/// re-renders (gunbc.design_argument::how_to_work — the producer is named, its output is not re-derived here). An `i64` pair such as
/// `ArityMismatch`'s is an arity count, not a rendered type shape: its arm is `None` like the
/// pairless classes, and the census model's `Absent` is the ONLY honest non-pair reading.
pub fn compile_clean_diagnostic_rendered_pair(d: &Rc<ErrorNode>) -> Option<(String, String)> {
    use crate::v1_std_core::CompilerDiagnostic;
    match d.diagnostic.as_ref() {
        CompilerDiagnostic::AdmitCallersEntryNotDeclRef { .. } => None,
        CompilerDiagnostic::AlgebraApplicationEvidenceUnavailable { .. } => None,
        CompilerDiagnostic::AmbiguousAnonymousRecordLiteral { .. } => None,
        CompilerDiagnostic::AmbiguousReference { .. } => None,
        CompilerDiagnostic::SharedTypeSharingDisagreement { .. } => None,
        CompilerDiagnostic::ArityMismatch { .. } => None,
        CompilerDiagnostic::BareNoneNotAdmittedByFieldType { .. } => None,
        CompilerDiagnostic::CallArgumentDuplicate { .. } => None,
        CompilerDiagnostic::CallArgumentNameUnknown { .. } => None,
        CompilerDiagnostic::CallNamedArgOnFunctionValue { .. } => None,
        CompilerDiagnostic::CallPositionalDeficit { .. } => None,
        CompilerDiagnostic::CallPositionalSurplus { .. } => None,
        // The refusal carries the target NAME and the missing realization FACT, not a rendered
        // type-shape pair: like the pairless classes its arm is None, and the census model's
        // `Absent` is the honest reading.
        CompilerDiagnostic::RefinementCastRefused { .. } => None,
        CompilerDiagnostic::CastRealizationRefused { .. } => None,
        CompilerDiagnostic::CircularDependency { .. } => None,
        CompilerDiagnostic::ComplexityUnknown { .. } => None,
        CompilerDiagnostic::ConstructorCallAdmissionRefused { .. } => None,
        CompilerDiagnostic::ContainerSpellingUnrecognized { .. } => None,
        CompilerDiagnostic::DeclaredTypeInhabitanceUndecided { .. } => None,
        CompilerDiagnostic::DeclaredTypeInhabitanceUnmodeled { .. } => None,
        CompilerDiagnostic::ArithmeticWithoutCarrier { .. } => None,
        CompilerDiagnostic::ArithmeticAmbiguousCarrier { .. } => None,
        CompilerDiagnostic::ArithmeticUndecidedCarrier { .. } => None,
        CompilerDiagnostic::DeclaredTypeNotInhabited { expected, got, .. } => {
            Some((expected.clone(), got.clone()))
        }
        CompilerDiagnostic::DuplicateDeclaration { .. } => None,
        CompilerDiagnostic::DuplicateModule { .. } => None,
        CompilerDiagnostic::EffectfulSelfRecursionUnrealized { .. } => None,
        CompilerDiagnostic::EffectSummaryIncompleteAtFunctionValue { .. } => None,
        CompilerDiagnostic::EffectSummaryIncompleteAtLocalBinding { .. } => None,
        CompilerDiagnostic::EmittedSymbolCollision { .. } => None,
        CompilerDiagnostic::EqualityMemberUnjudgeable { .. } => None,
        CompilerDiagnostic::EqualityOnFunctionMember { .. } => None,
        CompilerDiagnostic::EqualityOnInadmissibleType { .. } => None,
        CompilerDiagnostic::EqualityOptionalityMismatch { .. } => None,
        CompilerDiagnostic::EqualityInstantiationBlindGenericSite { .. } => None,
        CompilerDiagnostic::CollectionKeyReachesEqualityRoute { .. } => None,
        CompilerDiagnostic::FieldNotFound { .. } => None,
        CompilerDiagnostic::FrontierOccurrenceBudgetExceeded { .. } => None,
        CompilerDiagnostic::GeneratedProviderUnavailable { .. } => None,
        CompilerDiagnostic::ImportCollidesWithKernelName { .. } => None,
        CompilerDiagnostic::ImportShadowedByLocalDefinition { .. } => None,
        CompilerDiagnostic::InternalError { .. } => None,
        CompilerDiagnostic::KernelMintDeclarationAmbiguousAtImport { .. } => None,
        CompilerDiagnostic::KernelMintShapeMismatch { .. } => None,
        CompilerDiagnostic::MethodExistenceFrontierAdmitted { .. } => None,
        CompilerDiagnostic::MethodExistenceUndecided { .. } => None,
        CompilerDiagnostic::MethodNotFound { .. } => None,
        CompilerDiagnostic::MissingAnnotation { .. } => None,
        CompilerDiagnostic::MissingExport { .. } => None,
        CompilerDiagnostic::MissingField { .. } => None,
        CompilerDiagnostic::ModuleFilenameCollision { .. } => None,
        CompilerDiagnostic::NativeEffectRealizationRefused { .. } => None,
        CompilerDiagnostic::NativeIngressProgramRefused { .. } => None,
        CompilerDiagnostic::NonExhaustiveMatch { .. } => None,
        CompilerDiagnostic::OccurrenceTransportViolation { .. } => None,
        CompilerDiagnostic::OptionalCastNotEliminated { .. } => None,
        CompilerDiagnostic::ParseError { .. } => None,
        CompilerDiagnostic::PresentArmScrutineeTypeUnresolved { .. } => None,
        CompilerDiagnostic::ReceiverTypeUnestablished { .. } => None,
        CompilerDiagnostic::ReferenceDerivedImportExportUnproven { .. } => None,
        CompilerDiagnostic::ReferenceDerivedImportProviderUnknown { .. } => None,
        CompilerDiagnostic::ServiceConfigReferenceJudgmentDeferred { .. } => None,
        CompilerDiagnostic::SiblingOperandEffectOrderUndetermined { .. } => None,
        CompilerDiagnostic::SoleConstructorViolation { .. } => None,
        CompilerDiagnostic::TestCodeReferenced { .. } => None,
        CompilerDiagnostic::TextCrossingHasNoImplicitRoute { expected, got, .. } => {
            Some((expected.clone(), got.clone()))
        }
        CompilerDiagnostic::TextRepresentationUnidentifiedAtBoundary { .. } => None,
        CompilerDiagnostic::TransportEmissionNotModeled { .. } => None,
        CompilerDiagnostic::TypeAliasCycle { .. } => None,
        CompilerDiagnostic::TypeArgumentArityMismatch { .. } => None,
        CompilerDiagnostic::TypeArgumentKindMismatch { .. } => None,
        CompilerDiagnostic::TypeMismatch { expected, got, .. } => {
            Some((expected.clone(), got.clone()))
        }
        CompilerDiagnostic::TypeNameCarriesNoRecordConstructor { .. } => None,
        CompilerDiagnostic::DeclarationRealizationGap { .. } => None,
        CompilerDiagnostic::DeclarationRealizationProfile { .. } => None,
        CompilerDiagnostic::TypeParameterInValuePosition { .. } => None,
        // INTERIM hand-Rust scaffold, same marker as the pair above
        // (`CLI_RUN_COMPILE_CLEAN_DIAGNOSTIC_HISTOGRAM_SCAFFOLD_MARKER` / gunbc.design_argument::self_hosting): the
        // measure-vs-production disagreement carries a type-reference NAME and the
        // production ROUTE that resolved it (its authority src/v1/00_core.dag
        // render_diagnostic); neither is a rendered expected/got type shape, so the
        // pairless reading is the honest one — the sibling reading `UnresolvedType`
        // already gets. A pair is gained only by this arm being rewritten.
        CompilerDiagnostic::TypeRefMeasureBindingDisagreement { .. } => None,
        CompilerDiagnostic::UnitVariantPhantomIdentityEvidenceUnavailable { .. } => None,
        CompilerDiagnostic::UnlistedImportUse { .. } => None,
        CompilerDiagnostic::UnlistedVariantValueUse { .. } => None,
        CompilerDiagnostic::UnresolvedImport { .. } => None,
        CompilerDiagnostic::UnresolvedType { .. } => None,
        CompilerDiagnostic::UnresolvedQualifiedReference { .. } => None,
        CompilerDiagnostic::VariantCollision { .. } => None,
        CompilerDiagnostic::VariantNotFound { .. } => None,
        CompilerDiagnostic::WhereRefinementUnenforced { .. } => None,
        // The refusal renders a sentence about the applied binding, never an expected/got
        // type shape: the pairless reading is the honest one (its text authority is the
        // NonCallableDataValueApplied render arm in src/v1/00_core.dag).
        CompilerDiagnostic::NonCallableDataValueApplied { .. } => None,
    }
}

pub(crate) fn compile_clean_internal_error_histogram_name(message: &str) -> String {
    if let Some(rest) = message.strip_prefix("function '") {
        if let Some(name) = rest.split_once('\'').map(|(n, _)| n) {
            return format!("function:{name}");
        }
    }
    if let Some(rest) = message.strip_prefix("undefined variable '") {
        if let Some(name) = rest.split_once('\'').map(|(n, _)| n) {
            return format!("variable:{name}");
        }
    }
    truncate_histogram_label(message, 80)
}

pub(crate) fn compile_clean_diags_from_resolved_stages(
    resolve_diags: &Rc<im::Vector<Rc<ErrorNode>>>,
    norm_diags: &Rc<im::Vector<Rc<ErrorNode>>>,
    typed: &Rc<v1_compiler_compile::ResolvedGraph>,
) -> Rc<im::Vector<Rc<ErrorNode>>> {
    let mut acc = im::Vector::new();
    for d in resolve_diags.iter() {
        acc.push_back(d.clone());
    }
    acc.extend(norm_diags.iter().cloned());
    for d in typed.diagnostics.iter() {
        acc.push_back(d.clone());
    }
    Rc::new(acc)
}

#[cfg(test)]
pub(crate) fn compile_clean_touched_path_norm(path: &str) -> &str {
    path.strip_prefix("./").unwrap_or(path)
}

#[cfg(test)]
pub(crate) fn compile_clean_touched_path_is_docs_only(path: &str) -> bool {
    compile_clean_touched_path_norm(path).starts_with("docs/")
}

#[cfg(test)]
pub(crate) fn compile_clean_touched_path_is_dag_source(path: &str) -> bool {
    compile_clean_touched_path_norm(path).ends_with(".dag")
}

#[cfg(test)]
pub(crate) fn compile_clean_verdict_affecting_touch(touched_paths: &[String]) -> bool {
    !touched_paths.is_empty()
        && !touched_paths
            .iter()
            .all(|p| compile_clean_touched_path_is_docs_only(p))
        && touched_paths
            .iter()
            .any(|p| compile_clean_touched_path_is_dag_source(p))
}

#[cfg(test)]
pub(crate) fn compile_clean_broad_stop_line_blocks_skip(
    entry_path: &str,
    touched_paths: &[String],
) -> bool {
    if !compile_clean_verdict_affecting_touch(touched_paths) {
        return false;
    }
    let entry_rel = workspace_relative_repo_path(entry_path);
    [COMPILE_CLEAN_SHARD_A_VALIDATING_ENTRY]
        .iter()
        .any(|check| workspace_relative_repo_path(check) == entry_rel)
}

#[cfg(test)]
mod diagnostic_policy_tests {
    use super::*;

    #[test]
    fn census_counts_distinct_type_pairs_and_excludes_arity_counts() {
        use crate::v1_std_core::{no_span, CompilerDiagnostic::*};
        let mismatch = |expected: &str| TypeMismatch {
            expected: expected.into(),
            got: "Bool".into(),
            span: no_span(),
        };
        let diagnostics = [
            mismatch("Int"),
            mismatch("Int"),
            mismatch("String"),
            DeclaredTypeNotInhabited {
                position: "return".into(),
                expected: "Int".into(),
                got: "Int".into(),
                span: no_span(),
            },
            TextCrossingHasNoImplicitRoute {
                route: "text".into(),
                expected: "String".into(),
                got: "List".into(),
                span: no_span(),
            },
            ArityMismatch {
                name: "f".into(),
                expected: 2,
                got: 1,
                span: no_span(),
            },
        ]
        .into_iter()
        .map(|diagnostic| {
            Rc::new(ErrorNode {
                diagnostic: Rc::new(diagnostic),
                module_name: "fixture".into(),
            })
        })
        .collect();
        let rows = compile_diagnostic_census_rows(&diagnostics);
        assert_eq!(rows.len(), 4);
        assert_eq!(rows[0].diagnostic_class, "TypeMismatch");
        assert_eq!(rows[0].subject_name, "Bool");
        assert_eq!(rows[0].count, 3);
        assert_eq!(
            rows[0].rendered_pair,
            Some(RenderedPair::Varied {
                distinct_pair_count: 2
            })
        );
        for (row, subject, expected, got) in [
            (&rows[1], "return", "Int", "Int"),
            (&rows[2], "text", "String", "List"),
        ] {
            assert_eq!(row.subject_name, subject);
            assert_eq!(
                row.rendered_pair,
                Some(RenderedPair::Uniform {
                    expected: expected.into(),
                    got: got.into()
                })
            );
        }
        assert_eq!(rows[3].rendered_pair, None);
    }

    #[test]
    fn the_policy_reads_its_reference_only_provider_and_checks_every_body() {
        let dir = process_workspace_root()
            .join("target")
            .join(format!("diagnostic-policy-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let roots = [dir.to_string_lossy().into_owned()];
        let entry = dir.join("policy.dag");
        let provider = dir.join("setting.dag");
        let policy = "module probe.policy\nfn compile_clean_unlisted_import_use_blocks() -> Bool { probe.setting.blocks() }\n";
        assert!(extract_import_paths(policy).is_empty());
        std::fs::write(&entry, policy).unwrap();
        for blocks in [false, true] {
            std::fs::write(
                &provider,
                format!("module probe.setting\nfn blocks() -> Bool {{ {blocks} }}\n"),
            )
            .unwrap();
            assert_eq!(
                compile_clean_policy_blocks_at(&roots, &entry.to_string_lossy()),
                Ok(blocks)
            );
        }

        assert!(required_lane_judged_module_identities()
            .iter()
            .any(|m| m == "probe.setting"));
        std::fs::write(&entry, format!("{policy}test fn marked_policy_probe() -> Bool {{ true }}\nfn uncalled() -> Bool {{ marked_policy_probe() }}\n")).unwrap();
        let test_reference =
            compile_clean_policy_blocks_at(&roots, &entry.to_string_lossy()).unwrap_err();
        assert!(
            test_reference.contains("marked_policy_probe")
                && test_reference.contains("blocking_diagnostics=1"),
            "{test_reference}"
        );

        std::fs::write(
            &entry,
            format!("{policy}fn uncalled() -> Bool {{ missing_policy_value() }}\n"),
        )
        .unwrap();
        let refusal = compile_clean_policy_blocks_at(&roots, &entry.to_string_lossy()).unwrap_err();
        assert!(
            refusal.contains("missing_policy_value") && refusal.contains("policy.dag"),
            "{refusal}"
        );
        std::fs::remove_file(&entry).unwrap();
        let missing = compile_clean_policy_blocks_at(&roots, &entry.to_string_lossy()).unwrap_err();
        assert!(missing.contains("policy.dag"), "{missing}");
        std::fs::remove_dir_all(dir).unwrap();
    }
}
