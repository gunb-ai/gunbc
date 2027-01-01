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
            "compile_clean_unlisted_import_use_blocks returned `{other}`, expected Bool"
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
            compile_clean_unlisted_import_use_blocks_cached().unwrap_or(true)
        }
        _ => crate::v1_std_core::is_interpreter_blocking_diagnostic(d.diagnostic.clone()),
    }
}

pub(crate) fn fixture_diagnostic_key(d: &ErrorNode) -> (String, String) {
    use crate::v1_std_core::CompilerDiagnostic;

    // Most subjects are one string field. Group them by the field they expose,
    // keeping the compiler's exhaustive check and the concrete class on each arm.
    macro_rules! project {
        (
            by_field { $($field:ident => [$($direct:ident),+ $(,)?];)* }
            $($variant:ident { $($fields:tt)* } => $subject:expr;)*
        ) => {
            match d.diagnostic.as_ref() {
                $($(CompilerDiagnostic::$direct { $field, .. } =>
                    (stringify!($direct).to_owned(), $field.clone()),)+)*
                $(CompilerDiagnostic::$variant { $($fields)* } =>
                    (stringify!($variant).to_owned(), $subject),)*
            }
        };
    }

    project! {
        by_field {
            module_path => [UnresolvedImport];
            name => [
                MissingExport, ImportShadowedByLocalDefinition, ImportCollidesWithKernelName,
                KernelMintDeclarationAmbiguousAtImport, UnresolvedType,
                TypeRefMeasureBindingDisagreement, UnitVariantPhantomIdentityEvidenceUnavailable,
                ArityMismatch, DuplicateModule, DuplicateDeclaration, UnlistedImportUse,
                UnlistedVariantValueUse, ReferenceDerivedImportProviderUnknown,
                ReferenceDerivedImportExportUnproven, AmbiguousReference,
                SharedTypeSharingDisagreement, EffectfulSelfRecursionUnrealized,
                TypeParameterInValuePosition, ContainerSpellingUnrecognized,
                DeclarationRealizationGap,
            ];
            path => [UnresolvedQualifiedReference];
            got => [TypeMismatch];
            variant => [VariantNotFound, VariantCollision];
            field => [
                FieldNotFound, MissingField, BareNoneNotAdmittedByFieldType,
                ServiceConfigReferenceJudgmentDeferred,
            ];
            method => [
                MethodNotFound, MethodExistenceUndecided, MethodExistenceFrontierAdmitted,
                ReceiverTypeUnestablished, FrontierOccurrenceBudgetExceeded,
            ];
            position => [
                TextRepresentationUnidentifiedAtBoundary, DeclaredTypeNotInhabited,
                DeclaredTypeInhabitanceUndecided, DeclaredTypeInhabitanceUnmodeled,
            ];
            route => [TextCrossingHasNoImplicitRoute];
            referrer => [TestCodeReferenced];
            fn_name => [MissingAnnotation];
            func_name => [ComplexityUnknown];
            type_name => [
                SoleConstructorViolation, TypeArgumentArityMismatch, TypeArgumentKindMismatch,
                EqualityOnFunctionMember, EqualityMemberUnjudgeable, EqualityOnInadmissibleType,
                TypeNameCarriesNoRecordConstructor,
            ];
            declaration_name => [KernelMintShapeMismatch];
            source_type => [OptionalCastNotEliminated];
            constructor_decl_name => [ConstructorCallAdmissionRefused, AdmitCallersEntryNotDeclRef];
            operation => [
                ArithmeticWithoutCarrier, ArithmeticAmbiguousCarrier, ArithmeticUndecidedCarrier,
            ];
            filename => [ModuleFilenameCollision];
            symbol => [EmittedSymbolCollision];
            caller => [
                EffectSummaryIncompleteAtFunctionValue, EffectSummaryIncompleteAtLocalBinding,
            ];
            argument => [
                CallArgumentNameUnknown, CallArgumentDuplicate, CallNamedArgOnFunctionValue,
            ];
            callee => [CallPositionalSurplus];
            parameter => [CallPositionalDeficit];
            optional_side => [EqualityOptionalityMismatch];
            declaration => [
                EqualityInstantiationBlindGenericSite, CollectionKeyReachesEqualityRoute,
            ];
            target => [RefinementCastRefused];
            missing_realization_fact => [CastRealizationRefused];
            receiver_type => [AlgebraApplicationEvidenceUnavailable];
            construct => [SiblingOperandEffectOrderUndetermined];
            pattern => [PresentArmScrutineeTypeUnresolved];
            grain => [DeclarationRealizationProfile];
            // The module a partition refused to adopt is the identity of the refusal.
            module_basename => [Stage0PartitionOwnerEmissionRefused];
        }
        GeneratedProviderUnavailable { declaration, .. } =>
            format!("{}.{}", declaration.module_path, declaration.decl_name);
        NonExhaustiveMatch { .. } => "(non-exhaustive)".to_string();
        CircularDependency { .. } => "(cycle)".to_string();
        TypeAliasCycle { .. } => "(alias cycle)".to_string();
        ParseError { message, .. } => fixture_message_subject(message);
        InternalError { message, .. } => [("function '", "function"), ("undefined variable '", "variable")]
            .into_iter()
            .find_map(|(prefix, kind)| {
                let (name, _) = message.strip_prefix(prefix)?.split_once('\'')?;
                Some(format!("{kind}:{name}"))
            })
            .unwrap_or_else(|| fixture_message_subject(message));
        WhereRefinementUnenforced { predicate, reason, .. } => format!("{predicate}: {reason}");
        NativeEffectRealizationRefused { entry, refusals, .. } =>
            format!("{entry}: {}", refusals.iter().cloned().collect::<Vec<_>>().join("; "));
        NativeIngressProgramRefused { program, reasons, .. } =>
            format!("{program}: {}", reasons.iter().cloned().collect::<Vec<_>>().join("; "));
        CompilerPipelineEntryAmbiguous { modules, .. } =>
            modules.iter().cloned().collect::<Vec<_>>().join(", ");
        CompilerPipelineEntryDriverUnrecognised { module, driver_reading, .. } =>
            format!("{module}: {driver_reading}");
        OccurrenceTransportViolation { .. } => "(occurrence-transport-refusal)".to_string();
        TransportEmissionNotModeled { service, operation, .. } => format!("{service}.{operation}");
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
        let dir = test_source_tree(&process_workspace_root(), &[]);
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
    }
}
