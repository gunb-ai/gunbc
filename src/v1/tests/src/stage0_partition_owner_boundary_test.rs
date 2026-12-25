//! The emit half of `stage0-partition-owner-has-one-relation`.
//!
//! One relation — `gunbc.stage0.stage0_emitted_edge_admission`
//! `stage0_partition_module_owner_package_name` — decides which package owns a
//! stage0 partition module. Every boundary that needs an owner consumes it, and
//! an `Ambiguous` answer refuses the boundary rather than being rendered:
//!
//! * the shell crate's reexport lines embed the relation's owner ident, and an
//!   ambiguous owner refuses (`stage0_emit_shell_module_reexports_outcome`);
//! * the boundary refusal message names the module and every claimant
//!   (`stage0_crate_boundary_emit_refusal_message`);
//! * the emitted crate lib.rs writes no host-shell `pub mod` for a module the
//!   relation answers `Ambiguous` for — it refuses with the module and the
//!   claimants (`admit_lib_rs_module_owners`,
//!   `EmitLibRsAdmission::EmitLibRsAdmissionRefused`);
//! * the crate-boundary plan refuses a directly-rendered (foundation or
//!   layered-core) module whose relation answer is not `Owned` by the rendering
//!   package (`partition_crate_boundary_emit_outcome_over`).
//!
//! These are host functions of `v1.compiler.stage0_crates` and
//! `v1.compiler.emit_rust`; a dag claim route that stores only its own closure
//! cannot load them (the claim routes refused `no module is stored for
//! v1.compiler.stage0_crates`, observed 2026-12-17 on an earlier head of this
//! PR), so
//! this file runs them the way `native_context_partition_row_test.rs` does —
//! as Rust tests against the crate that declares them, compiled from the tree's
//! committed stage0 mirrors.
//!
//! RED CONTROLS. The dag half
//! (`dag/test/claim/stage0_partition_owner_relation_witness.dag`) carries the
//! relation's own red pair (probe
//! `red-control/stage0-partition-owner-has-one-relation-spor-r9-12190217` at
//! 0be983f0a74: a fold-first mutation of the relation's `>1 claimants` arm,
//! reds two dag claims, green at head). That probe changes only `.dag`, and the
//! mirrors this file runs were unchanged by it, so these tests passed there —
//! it does not control this file. The refusal tests below run the committed
//! stage0 mirrors, so they exercise the healed rendering; they are owed an
//! executed run against the healed head.

use im::{vector as vec, HashMap, Vector as Vec};
use std::rc::Rc;
use v1_compiler::gunbc_rust_crate_package_ident::PackageIdentBinding;
use v1_compiler::gunbc_stage0_stage0_crate_partition_generated::{
    GeneratedPartitionCrateKind, GeneratedPartitionCrateRow,
};
use v1_compiler::v1_compiler_artifact::{RustEmitOutputForm, RustModuleRenderSelection};
use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_compiler_emit_rust::{
    admit_lib_rs_module_owners, emit_rust_selected, rust_source_root, EmitLibRsAdmission,
};
use v1_compiler::v1_compiler_infer_items::ResolvedGraph;
use v1_compiler::v1_compiler_stage0_crates::{
    partition_crate_boundary_emit_outcome_over, stage0_crate_boundary_emit_refusal_message,
    stage0_direct_render_admission, stage0_emit_shell_module_reexports_outcome,
    stage0_map_module_owner_refusal_to_boundary, Stage0CrateBoundaryEmitOutcome,
    Stage0CrateBoundaryEmitRefusalCause, Stage0DirectRenderAdmission,
    Stage0EmitShellReexportsOutcome, Stage0ModuleOwnerRefusalCause,
};
use v1_compiler::v1_std_core::{diagnostic_to_message, is_error_diagnostic, CompilerDiagnostic};

fn row(
    package_name: &str,
    kind: GeneratedPartitionCrateKind,
    modules: &[&str],
) -> Rc<GeneratedPartitionCrateRow> {
    Rc::new(GeneratedPartitionCrateRow {
        package_name: package_name.to_string(),
        crate_dir: format!("src/fixture/{package_name}"),
        kind,
        modules: Rc::new(
            modules
                .iter()
                .map(|m| m.to_string())
                .collect::<Vec<String>>(),
        ),
        reexport_packages: Rc::new(Vec::new()),
        carries_non_empty_wrappers: false,
    })
}

/// One module, one module-bearing claimant: the relation answers `Owned("alpha")`.
fn single_owner_rows() -> Rc<Vec<Rc<GeneratedPartitionCrateRow>>> {
    Rc::new(vec![
        row(
            "alpha",
            GeneratedPartitionCrateKind::GeneratedLayeredCoreCrate,
            &["alpha_module", "probe_module"],
        ),
        row(
            "beta",
            GeneratedPartitionCrateKind::GeneratedFoundationCrate,
            &["beta_module"],
        ),
    ])
}

/// The same module claimed by two module-bearing packages: the relation answers
/// `Ambiguous` with both names, in row order.
fn two_owner_rows() -> Rc<Vec<Rc<GeneratedPartitionCrateRow>>> {
    Rc::new(vec![
        row(
            "alpha",
            GeneratedPartitionCrateKind::GeneratedLayeredCoreCrate,
            &["alpha_module", "probe_module"],
        ),
        row(
            "beta",
            GeneratedPartitionCrateKind::GeneratedFoundationCrate,
            &["beta_module", "probe_module"],
        ),
    ])
}

/// Two foundation rows that both render `probe_module` directly.
/// Two layered-core rows claiming one module — exercises the LayeredCoreCrate
/// lib-render admission independently of the foundation rows.
fn two_layered_core_claim_rows() -> Rc<Vec<Rc<GeneratedPartitionCrateRow>>> {
    Rc::new(vec![
        row(
            "alpha",
            GeneratedPartitionCrateKind::GeneratedLayeredCoreCrate,
            &["probe_module", "alpha_module"],
        ),
        row(
            "beta",
            GeneratedPartitionCrateKind::GeneratedLayeredCoreCrate,
            &["probe_module"],
        ),
    ])
}

fn two_foundation_claim_rows() -> Rc<Vec<Rc<GeneratedPartitionCrateRow>>> {
    Rc::new(vec![
        row(
            "alpha",
            GeneratedPartitionCrateKind::GeneratedFoundationCrate,
            &["alpha_module", "probe_module"],
        ),
        row(
            "beta",
            GeneratedPartitionCrateKind::GeneratedFoundationCrate,
            &["beta_module", "probe_module"],
        ),
    ])
}

fn binding(package_name: &str, ident: &str) -> Rc<PackageIdentBinding> {
    Rc::new(PackageIdentBinding {
        package_name: package_name.to_string(),
        ident: ident.to_string(),
    })
}

fn emitted_path_for(mod_name: &str) -> String {
    format!("{}{}.rs", rust_source_root(), mod_name)
}

/// The shell crate's reexport line embeds the owner the relation named, not a
/// guessed or first-seen package.
#[test]
fn shell_reexports_embed_the_relation_owner() {
    let outcome = stage0_emit_shell_module_reexports_outcome(
        Rc::new(vec!["probe_module".to_string()]),
        Rc::new(vec![binding("alpha", "alpha")]),
        single_owner_rows(),
    );
    match &*outcome {
        Stage0EmitShellReexportsOutcome::Stage0EmitShellReexportsOk { lines } => {
            assert_eq!(lines.len(), 1, "one module in, one reexport line out");
            assert!(
                lines.iter().any(|line| line.as_str()
                    == "pub mod probe_module {\n    pub use alpha::probe_module::*;\n}"),
                "the reexport line embeds the relation's owner ident: {lines:?}"
            );
        }
        other => panic!("single-owner reexport must be Ok, got {other:?}"),
    }
}
/// Two module-bearing claimants is a refusal, naming the module and both
/// packages, instead of emitting a silently-wrong crate.
#[test]
fn shell_reexports_refuse_an_ambiguous_owner() {
    let outcome = stage0_emit_shell_module_reexports_outcome(
        Rc::new(vec!["probe_module".to_string()]),
        Rc::new(vec![binding("alpha", "alpha"), binding("beta", "beta")]),
        two_owner_rows(),
    );
    match &*outcome {
        Stage0EmitShellReexportsOutcome::Stage0EmitShellReexportsRefused { cause } => {
            match &**cause {
                Stage0ModuleOwnerRefusalCause::Stage0ModuleOwnerAmbiguous {
                    module_basename,
                    packages,
                } => {
                    assert_eq!(module_basename, "probe_module");
                    assert_eq!(packages.len(), 2, "both claimants are named");
                    assert!(
                        packages.iter().any(|p| p.as_str() == "alpha")
                            && packages.iter().any(|p| p.as_str() == "beta"),
                        "the refusal names both packages: {packages:?}"
                    );
                }
                other => panic!("expected Stage0ModuleOwnerAmbiguous, got {other:?}"),
            }
        }
        other => panic!("two-owner reexport must be Refused, got {other:?}"),
    }
}

/// A module claimed by no module-bearing row has no owner: the emission guard
/// refuses instead of silently emitting an unowned reexport. This is the M4
/// mutation pin — removing the Missing arm of
/// `stage0_emit_shell_module_reexports_outcome` (src/v1/stage0_crates.dag)
/// turns this test red.
#[test]
fn probe_missing_owner_is_refused() {
    let outcome = stage0_emit_shell_module_reexports_outcome(
        Rc::new(vec!["ghost_module".to_string()]),
        Rc::new(vec![binding("alpha", "alpha")]),
        single_owner_rows(),
    );
    match &*outcome {
        Stage0EmitShellReexportsOutcome::Stage0EmitShellReexportsRefused { cause } => {
            match &**cause {
                Stage0ModuleOwnerRefusalCause::Stage0ModuleOwnerMissing { module_basename } => {
                    assert_eq!(module_basename, "ghost_module");
                }
                other => panic!("expected Stage0ModuleOwnerMissing, got {other:?}"),
            }
        }
        other => panic!("missing-owner reexport must be Refused, got {other:?}"),
    }
}

/// The boundary refusal carries the relation's answer into the message a human
/// reads: the module and both packages appear.
#[test]
fn boundary_refusal_message_names_the_module_and_both_packages() {
    let message = stage0_crate_boundary_emit_refusal_message(Rc::new(
        Stage0CrateBoundaryEmitRefusalCause::Stage0CrateBoundaryEmitModuleOwnerAmbiguous {
            module_basename: "probe_module".to_string(),
            packages: Rc::new(vec!["alpha".to_string(), "beta".to_string()]),
        },
    ));
    assert!(message.contains("probe_module"), "{message}");
    assert!(message.contains("alpha"), "{message}");
    assert!(message.contains("beta"), "{message}");
}

/// lib.rs emits host-shell declarations only for modules outside every
/// module-bearing partition row; relation-owned modules are not re-declared.
#[test]
fn lib_rs_emits_host_shell_only_for_unpartitioned_modules() {
    let admission = admit_lib_rs_module_owners(
        Rc::new(vec![
            emitted_path_for("probe_module"),
            emitted_path_for("alpha_module"),
            emitted_path_for("host_only_module"),
        ]),
        Rc::new(vec![]),
        true,
        single_owner_rows(),
    );
    match &*admission {
        EmitLibRsAdmission::EmitLibRsAdmissionAdmitted { shell_names } => {
            assert!(
                shell_names.iter().any(|n| n == "host_only_module"),
                "the unpartitioned module keeps its host-shell declaration: {shell_names:?}"
            );
            assert!(
                !shell_names.iter().any(|n| n == "probe_module"),
                "the relation-owned module is not re-declared in the host shell: {shell_names:?}"
            );
            assert!(
                !shell_names.iter().any(|n| n == "alpha_module"),
                "the relation-owned module is not re-declared in the host shell: {shell_names:?}"
            );
        }
        other => panic!("single-owner lib.rs admission must be Admitted, got {other:?}"),
    }
}

/// An ambiguous owner refuses the lib.rs emit outright — it is not treated like
/// `Missing` and rendered into the host shell.
#[test]
fn lib_rs_refuses_an_ambiguously_claimed_partition_module() {
    let admission = admit_lib_rs_module_owners(
        Rc::new(vec![
            emitted_path_for("probe_module"),
            emitted_path_for("host_only_module"),
        ]),
        Rc::new(vec![]),
        true,
        two_owner_rows(),
    );
    match &*admission {
        EmitLibRsAdmission::EmitLibRsAdmissionRefused {
            module_basename,
            packages,
        } => {
            assert_eq!(module_basename, "probe_module");
            assert_eq!(packages.len(), 2, "both claimants are named");
            assert!(
                packages.iter().any(|p| p.as_str() == "alpha")
                    && packages.iter().any(|p| p.as_str() == "beta"),
                "the refusal names both packages: {packages:?}"
            );
        }
        other => panic!("ambiguous-owner lib.rs admission must be Refused, got {other:?}"),
    }
}

/// A WRITTEN file (one the emit writes without declaring it `pub mod`) is
/// checked too: only shared_codec_impls has two claimants and nothing is
/// declared ambiguously — the admission still refuses, naming both packages.
#[test]
fn lib_rs_refuses_an_ambiguously_claimed_written_file() {
    let rows = Rc::new(vec![
        row(
            "alpha",
            GeneratedPartitionCrateKind::GeneratedFoundationCrate,
            &["shared_codec_impls"],
        ),
        row(
            "beta",
            GeneratedPartitionCrateKind::GeneratedLayeredCoreCrate,
            &["shared_codec_impls"],
        ),
    ]);
    let admission = admit_lib_rs_module_owners(
        Rc::new(vec![emitted_path_for("host_only_module")]),
        Rc::new(vec![emitted_path_for("shared_codec_impls")]),
        true,
        rows,
    );
    match &*admission {
        EmitLibRsAdmission::EmitLibRsAdmissionRefused {
            module_basename,
            packages,
        } => {
            assert_eq!(module_basename, "shared_codec_impls");
            assert_eq!(packages.len(), 2, "both claimants are named");
            assert!(
                packages.iter().any(|p| p.as_str() == "alpha")
                    && packages.iter().any(|p| p.as_str() == "beta"),
                "the refusal names both packages: {packages:?}"
            );
        }
        other => panic!("ambiguously-claimed written file must be Refused, got {other:?}"),
    }
}

/// The control: with every written file singly owned, the admission accepts,
/// the declared host-shell module keeps its name and no written file ever
/// enters `shell_names`.
#[test]
fn lib_rs_admits_written_files_with_single_owners() {
    let rows = Rc::new(vec![row(
        "alpha",
        GeneratedPartitionCrateKind::GeneratedFoundationCrate,
        &["shared_codec_impls"],
    )]);
    let admission = admit_lib_rs_module_owners(
        Rc::new(vec![emitted_path_for("host_only_module")]),
        Rc::new(vec![emitted_path_for("shared_codec_impls")]),
        true,
        rows,
    );
    match &*admission {
        EmitLibRsAdmission::EmitLibRsAdmissionAdmitted { shell_names } => {
            assert!(
                shell_names.iter().any(|n| n == "host_only_module"),
                "the declared host-shell module is admitted: {shell_names:?}"
            );
            assert!(
                !shell_names.iter().any(|n| n == "shared_codec_impls"),
                "a written file never enters the host shell: {shell_names:?}"
            );
        }
        other => panic!("singly-owned written files must be Admitted, got {other:?}"),
    }
}

/// The crate-boundary plan admits a directly-rendered module only when the
/// relation says the rendering package owns it.
#[test]
fn crate_boundary_admits_directly_rendered_owned_modules() {
    let outcome =
        partition_crate_boundary_emit_outcome_over(single_owner_rows(), Rc::new(Vec::new()));
    match &*outcome {
        Stage0CrateBoundaryEmitOutcome::Stage0CrateBoundaryEmitOk { files } => {
            assert_eq!(files.len(), 4, "two crates, each a manifest and a lib.rs");
        }
        other => panic!("single-owner boundary emit must be Ok, got {other:?}"),
    }
}

/// A module claimed directly (foundation-style `pub mod`) by two packages
/// refuses the crate-boundary emit with the ambiguous-owner cause — the crate
/// boundary does not render both owners.
#[test]
fn crate_boundary_refuses_a_directly_rendered_ambiguously_claimed_module() {
    let outcome = partition_crate_boundary_emit_outcome_over(
        two_foundation_claim_rows(),
        Rc::new(Vec::new()),
    );
    match &*outcome {
        Stage0CrateBoundaryEmitOutcome::Stage0CrateBoundaryEmitRefused { cause } => match &**cause {
            Stage0CrateBoundaryEmitRefusalCause::Stage0CrateBoundaryEmitModuleOwnerAmbiguous {
                module_basename,
                packages,
            } => {
                assert_eq!(module_basename, "probe_module");
                assert_eq!(packages.len(), 2, "both claimants are named");
                assert!(
                    packages.iter().any(|p| p.as_str() == "alpha")
                        && packages.iter().any(|p| p.as_str() == "beta"),
                    "the refusal names both packages: {packages:?}"
                );
            }
            other => {
                panic!("expected boundary ModuleOwnerAmbiguous, got {other:?}")
            }
        },
        other => panic!("ambiguous boundary emit must be Refused, got {other:?}"),
    }
}

/// The same ambiguity carried only by layered-core rows (no foundation rows):
/// removing the LayeredCoreCrate admission alone must go red — this test is
/// that check.
#[test]
fn crate_boundary_refuses_a_directly_rendered_ambiguously_claimed_layered_core_module() {
    let outcome = partition_crate_boundary_emit_outcome_over(
        two_layered_core_claim_rows(),
        Rc::new(Vec::new()),
    );
    match &*outcome {
        Stage0CrateBoundaryEmitOutcome::Stage0CrateBoundaryEmitRefused { cause } => match &**cause {
            Stage0CrateBoundaryEmitRefusalCause::Stage0CrateBoundaryEmitModuleOwnerAmbiguous {
                module_basename,
                packages,
            } => {
                assert_eq!(module_basename, "probe_module");
                assert_eq!(packages.len(), 2, "both claimants are named");
                assert!(
                    packages.iter().any(|p| p.as_str() == "alpha")
                        && packages.iter().any(|p| p.as_str() == "beta"),
                    "the refusal names both packages: {packages:?}"
                );
            }
            other => {
                panic!("expected boundary ModuleOwnerAmbiguous, got {other:?}")
            }
        },
        other => panic!("ambiguous layered-core boundary emit must be Refused, got {other:?}"),
    }
}

/// A module owned ALONE by another package is refused with its own cause:
/// the relation answered exactly one owner, so "claimed by several" was a
/// false message for this refusal. The boundary message names the module,
/// the asking package and the owning package.
/// OWED: this executes after the stage0 mirror regeneration (heal) emits
/// Stage0ModuleOwnedByAnotherPackage into v1_compiler_stage0_crates; until
/// then the mirror predates the cause and the test cannot link.
#[test]
fn direct_render_refuses_a_module_owned_by_another_package() {
    let admission = stage0_direct_render_admission(
        Rc::new(vec!["probe_module".to_string()]),
        "beta".to_string(),
        single_owner_rows(),
    );
    match &*admission {
        Stage0DirectRenderAdmission::Stage0DirectRenderModuleRefused { cause } => match &**cause {
            Stage0ModuleOwnerRefusalCause::Stage0ModuleOwnedByAnotherPackage {
                module_basename,
                asked,
                owner,
            } => {
                assert_eq!(module_basename, "probe_module");
                assert_eq!(asked, "beta", "the refusal names the asking package");
                assert_eq!(owner, "alpha", "the refusal names the true owner");
                let message = stage0_crate_boundary_emit_refusal_message(
                    stage0_map_module_owner_refusal_to_boundary(cause.clone()),
                );
                assert!(message.contains("probe_module"), "{message}");
                assert!(
                    message.contains("owned by package alpha"),
                    "the message must name the true owner: {message}"
                );
                assert!(
                    message.contains("not the asking package beta"),
                    "the message must name the asking package: {message}"
                );
            }
            other => panic!("expected Stage0ModuleOwnedByAnotherPackage, got {other:?}"),
        },
        other => panic!("direct render by another package must be refused, got {other:?}"),
    }
}

/// The written-file control for `written_module_paths` (source review point 5):
/// the call site inside `emit_rust_selected` passes the names the emit WRITES;
/// if it passed `[]` nothing else would fall. `shared_codec_impls` is one of
/// those written names; with two module-bearing rows claiming it and NO
/// pipeline (an empty typed graph has no retained compiler-pipeline host, so
/// `has_compiler_tests` is false), the emission must refuse with the blocking
/// diagnostic naming the file and BOTH packages, and hand back no files.
#[test]
fn emit_rust_selected_refuses_ambiguously_claimed_written_file_without_pipeline() {
    let typed = Rc::new(ResolvedGraph {
        modules: Rc::new(vec![]),
        item_registry: Rc::new(HashMap::new()),
        item_leaf_owner_modules: Rc::new(HashMap::new()),
        diagnostics: Rc::new(vec![]),
    });
    let rows = Rc::new(vec![
        row(
            "alpha",
            GeneratedPartitionCrateKind::GeneratedLayeredCoreCrate,
            &["shared_codec_impls"],
        ),
        row(
            "beta",
            GeneratedPartitionCrateKind::GeneratedFoundationCrate,
            &["shared_codec_impls"],
        ),
    ]);
    let outcome = emit_rust_selected(
        typed,
        None,
        Rc::new(RustModuleRenderSelection::RenderEveryModule),
        rows,
        RustEmitOutputForm::StandaloneAssembly,
    );
    let messages: Vec<String> = outcome
        .diagnostics
        .iter()
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect();
    assert!(
        outcome.files.is_empty(),
        "a refused emission hands back no files, got {} files",
        outcome.files.len()
    );
    assert!(
        outcome.diagnostics.iter().any(|d| {
            matches!(
                &*d.diagnostic,
                CompilerDiagnostic::Stage0PartitionOwnerEmissionRefused {
                    module_basename,
                    packages,
                    ..
                } if module_basename == "shared_codec_impls"
                    && packages.iter().any(|p| p == "alpha")
                    && packages.iter().any(|p| p == "beta")
            ) && is_error_diagnostic(d.diagnostic.clone())
        }),
        "the emission must refuse with the VARIANT Stage0PartitionOwnerEmissionRefused naming the file and both packages, blocking by the seed's own judgment (is_error_diagnostic), got {messages:?}"
    );
}

/// Source review point 3: when lib.rs admission refuses, `emit_rust_selected`
/// must still report the module-level refusals of the same run — main kept
/// `module_refusals` in every result. With BOTH faults at once the report
/// carries BOTH messages: the module fault (a bare name whose leaf owners are
/// ambiguous across two provider modules) and the written-file lib.rs refusal
/// naming both packages.
#[test]
fn emit_rust_selected_reports_module_and_lib_refusals_together() {
    // The module fault is the shape main already witnesses in
    // src/v1/stage0/src/bin/diagnostics_witness.rs
    // (ambiguous_reference_refusal_is_sited_at_the_occurrence, #18140): two
    // peers declare `Leaf` and a probe each; the entry imports ONLY the two
    // probes, never the type, and reads `Leaf` bare in a signature with an
    // inert body. That is a CandidateLeafAmbiguous row, so the module
    // emission refuses with AmbiguousReference - a module_refusal. A body
    // that consumes the parameter (x.field, a_probe(x)) loses the refusal to
    // an earlier one; the body stays at 0.
    let resolved = compile_to_resolved(Rc::new(vec![
        src(
            "ambloc/a.dag",
            "module ambloc.a\ntype Leaf { field: Int }\nfn a_probe(x: Leaf) -> Int { x.field }\n",
        ),
        src(
            "ambloc/b.dag",
            "module ambloc.b\ntype Leaf { field: Int }\nfn b_probe(x: Leaf) -> Int { x.field }\n",
        ),
        src(
            "ambloc/entry.dag",
            "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n\nfn entry_probe(x: Leaf) -> Int { 0 }\n",
        ),
    ]));
    let typed = resolved
        .graph
        .clone()
        .expect("the ambiguous-leaf fixture must still resolve to a typed graph");
    let rows = Rc::new(vec![
        row(
            "alpha",
            GeneratedPartitionCrateKind::GeneratedLayeredCoreCrate,
            &["shared_codec_impls"],
        ),
        row(
            "beta",
            GeneratedPartitionCrateKind::GeneratedFoundationCrate,
            &["shared_codec_impls"],
        ),
    ]);
    let outcome = emit_rust_selected(
        typed,
        resolved.declarations.clone(),
        Rc::new(RustModuleRenderSelection::RenderEveryModule),
        rows,
        RustEmitOutputForm::StandaloneAssembly,
    );
    let messages: Vec<String> = outcome
        .diagnostics
        .iter()
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect();
    assert!(
        outcome.files.is_empty(),
        "a refused emission hands back no files, got {} files",
        outcome.files.len()
    );
    assert!(
        outcome.diagnostics.iter().any(|d| {
            matches!(
                &*d.diagnostic,
                CompilerDiagnostic::Stage0PartitionOwnerEmissionRefused {
                    module_basename,
                    packages,
                    ..
                } if module_basename == "shared_codec_impls"
                    && packages.iter().any(|p| p == "alpha")
                    && packages.iter().any(|p| p == "beta")
            ) && is_error_diagnostic(d.diagnostic.clone())
        }),
        "the lib.rs refusal must arrive as the VARIANT Stage0PartitionOwnerEmissionRefused naming the module and both packages, blocking by the seed's own judgment (is_error_diagnostic), got {messages:?}"
    );
    assert!(
        outcome.diagnostics.iter().any(|d| {
            matches!(
                &*d.diagnostic,
                CompilerDiagnostic::AmbiguousReference {
                    name,
                    candidates,
                    ..
                } if name == "Leaf"
                    && candidates.iter().any(|c| c.contains("ambloc.a"))
                    && candidates.iter().any(|c| c.contains("ambloc.b"))
            ) && is_error_diagnostic(d.diagnostic.clone())
        }),
        "the module-level refusal must arrive alongside it as the VARIANT AmbiguousReference naming the ambiguous spelling and both declarers, blocking by the seed's own judgment, got {messages:?}"
    );
}

fn src(path: &str, content: &str) -> Rc<SourceFile> {
    Rc::new(SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    })
}
