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
    .and_then(|(_, result)| strict_graph_from_resolved_sources(&result))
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

pub(crate) fn fixture_diagnostic_key(d: &ErrorNode) -> (String, String) {
    use crate::v1_std_core::CompilerDiagnostic;

    macro_rules! project {
        ($($variant:ident { $($fields:tt)* } => $subject:expr;)*) => {
            match d.diagnostic.as_ref() {
                $(CompilerDiagnostic::$variant { $($fields)* } =>
                    (stringify!($variant).to_owned(), $subject),)*
            }
        };
    }

    project! {
        UnresolvedImport { module_path, .. } => module_path.clone();
        MissingExport { name, .. } => name.clone();
        ImportShadowedByLocalDefinition { name, .. } => name.clone();
        ImportCollidesWithKernelName { name, .. } => name.clone();
        KernelMintDeclarationAmbiguousAtImport { name, .. } => name.clone();
        UnresolvedType { name, .. } => name.clone();
        UnresolvedQualifiedReference { path, .. } => path.clone();
        TypeRefMeasureBindingDisagreement { name, .. } => name.clone();
        UnitVariantPhantomIdentityEvidenceUnavailable { name, .. } => name.clone();
        TypeMismatch { got, .. } => got.clone();
        ArityMismatch { name, .. } => name.clone();
        VariantNotFound { variant, .. } => variant.clone();
        FieldNotFound { field, .. } => field.clone();
        MethodNotFound { method, .. } => method.clone();
        MethodExistenceUndecided { method, .. } => method.clone();
        MethodExistenceFrontierAdmitted { method, .. } => method.clone();
        ReceiverTypeUnestablished { method, .. } => method.clone();
        TextRepresentationUnidentifiedAtBoundary { position, .. } => position.clone();
        TextCrossingHasNoImplicitRoute { route, .. } =>
            route.clone();
        GeneratedProviderUnavailable { declaration, .. } =>
            format!("{}.{}", declaration.module_path, declaration.decl_name);
        FrontierOccurrenceBudgetExceeded { method, .. } => method.clone();
        TestCodeReferenced { referrer, .. } => referrer.clone();
        MissingField { field, .. } => field.clone();
        NonExhaustiveMatch { .. } => "(non-exhaustive)".to_string();
        CircularDependency { .. } => "(cycle)".to_string();
        DuplicateModule { name, .. } => name.clone();
        TypeAliasCycle { .. } => "(alias cycle)".to_string();
        DuplicateDeclaration { name, .. } => name.clone();
        MissingAnnotation { fn_name, .. } => fn_name.clone();
        ParseError { message, .. } => fixture_message_subject(message);
        InternalError { message, .. } => [("function '", "function"), ("undefined variable '", "variable")]
            .into_iter()
            .find_map(|(prefix, kind)| {
                let (name, _) = message.strip_prefix(prefix)?.split_once('\'')?;
                Some(format!("{kind}:{name}"))
            })
            .unwrap_or_else(|| fixture_message_subject(message));
        ComplexityUnknown { func_name, .. } => func_name.clone();
        WhereRefinementUnenforced { predicate, reason, .. } => format!("{predicate}: {reason}");
        VariantCollision { variant, .. } => variant.clone();
        SoleConstructorViolation { type_name, .. } => type_name.clone();
        KernelMintShapeMismatch { declaration_name, .. } => declaration_name.clone();
        OptionalCastNotEliminated { source_type, .. } => source_type.clone();
        BareNoneNotAdmittedByFieldType { field, .. } => field.clone();
        ConstructorCallAdmissionRefused { constructor_decl_name, .. } => constructor_decl_name.clone();
        AdmitCallersEntryNotDeclRef { constructor_decl_name, .. } => constructor_decl_name.clone();
        DeclaredTypeNotInhabited { position, .. } =>
            position.clone();
        DeclaredTypeInhabitanceUndecided { position, .. } => position.clone();
        DeclaredTypeInhabitanceUnmodeled { position, .. } => position.clone();
        ArithmeticWithoutCarrier { operation, .. } => operation.clone();
        ArithmeticAmbiguousCarrier { operation, .. } => operation.clone();
        ArithmeticUndecidedCarrier { operation, .. } => operation.clone();
        UnlistedImportUse { name, .. } => name.clone();
        UnlistedVariantValueUse { name, .. } => name.clone();
        ReferenceDerivedImportProviderUnknown { name, .. } => name.clone();
        ReferenceDerivedImportExportUnproven { name, .. } => name.clone();
        AmbiguousReference { name, .. } => name.clone();
        SharedTypeSharingDisagreement { name, .. } => name.clone();
        AmbiguousAnonymousRecordLiteral { candidates, .. } =>
            candidates.iter().cloned().collect::<Vec<_>>().join("|");
        EffectfulSelfRecursionUnrealized { name, .. } => name.clone();
        ModuleFilenameCollision { filename, .. } => filename.clone();
        EmittedSymbolCollision { symbol, .. } => symbol.clone();
        NativeEffectRealizationRefused { entry, refusals, .. } =>
            format!("{entry}: {}", refusals.iter().cloned().collect::<Vec<_>>().join("; "));
        NativeIngressProgramRefused { program, reasons, .. } =>
            format!("{program}: {}", reasons.iter().cloned().collect::<Vec<_>>().join("; "));
        CompilerPipelineEntryAmbiguous { modules, .. } =>
            modules.iter().cloned().collect::<Vec<_>>().join(", ");
        CompilerPipelineEntryDriverUnrecognised { module, driver_reading, .. } =>
            format!("{module}: {driver_reading}");
        EffectSummaryIncompleteAtFunctionValue { caller, .. } => caller.clone();
        EffectSummaryIncompleteAtLocalBinding { caller, .. } => caller.clone();
        CallArgumentNameUnknown { argument, .. } => argument.clone();
        CallPositionalSurplus { callee, .. } => callee.clone();
        CallPositionalDeficit { parameter, .. } => parameter.clone();
        CallArgumentDuplicate { argument, .. } => argument.clone();
        CallNamedArgOnFunctionValue { argument, .. } => argument.clone();
        TypeArgumentArityMismatch { type_name, .. } => type_name.clone();
        TypeArgumentKindMismatch { type_name, .. } => type_name.clone();
        TypeParameterInValuePosition { name, .. } => name.clone();
        EqualityOnFunctionMember { type_name, .. } => type_name.clone();
        EqualityMemberUnjudgeable { type_name, .. } => type_name.clone();
        EqualityOnInadmissibleType { type_name, .. } => type_name.clone();
        EqualityOptionalityMismatch { optional_side, .. } => optional_side.clone();
        EqualityInstantiationBlindGenericSite { declaration, .. } => declaration.clone();
        CollectionKeyReachesEqualityRoute { declaration, .. } => declaration.clone();
        OccurrenceTransportViolation { .. } => "(occurrence-transport-refusal)".to_string();
        ContainerSpellingUnrecognized { name, .. } => name.clone();
        TransportEmissionNotModeled { service, operation, .. } => format!("{service}.{operation}");
        RefinementCastRefused { target, .. } => target.clone();
        CastRealizationRefused { missing_realization_fact, .. } => missing_realization_fact.clone();
        ServiceConfigReferenceJudgmentDeferred { field, .. } => field.clone();
        AlgebraApplicationEvidenceUnavailable { receiver_type, .. } => receiver_type.clone();
        SiblingOperandEffectOrderUndetermined { construct, .. } => construct.clone();
        PresentArmScrutineeTypeUnresolved { pattern, .. } => pattern.clone();
        TypeNameCarriesNoRecordConstructor { type_name, .. } => type_name.clone();
        DeclarationRealizationGap { name, .. } => name.clone();
        DeclarationRealizationProfile { grain, .. } => grain.clone();
        // The module a partition refused to adopt is the identity of the refusal.
        Stage0PartitionOwnerEmissionRefused { module_basename, .. } => module_basename.clone();
    }
}

fn fixture_message_subject(message: &str) -> String {
    const LIMIT: usize = 80;
    if message.len() <= LIMIT {
        return message.to_owned();
    }
    let end = message.floor_char_boundary(LIMIT - '…'.len_utf8());
    format!("{}…", &message[..end])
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
    fn fixture_message_subject_respects_utf8_boundaries() {
        let at_limit = "é".repeat(40);
        assert_eq!(fixture_message_subject(&at_limit), at_limit);
        assert_eq!(
            fixture_message_subject(&"é".repeat(41)),
            format!("{}…", "é".repeat(38))
        );
        assert_eq!(
            fixture_message_subject(&"a".repeat(81)),
            format!("{}…", "a".repeat(77))
        );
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
