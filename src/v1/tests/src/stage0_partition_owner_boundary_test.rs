//! The emit half of `stage0-partition-owner-has-one-relation`.
//!
//! One relation — `gunbc.stage0.stage0_emitted_edge_admission`
//! `stage0_partition_module_owner_package_name` — decides which package owns a
//! stage0 partition module. The emit boundary consumes it twice: the shell crate's
//! reexport lines embed the relation's owner ident, and a module the relation
//! answers `Ambiguous` for refuses the boundary emit with a message naming the
//! module and both claimants. This file runs those two host functions through the
//! tree's own compiler crate (`v1_compiler::v1_compiler_stage0_crates`), following
//! the precedent of `native_context_partition_row_test.rs`: these are the exact
//! hosts the dag route cannot load (a claim route that stores only its own
//! closure refuses `no module is stored for v1.compiler.stage0_crates`), so the
//! behavior is witnessed where its imports resolve on their own route — a Rust
//! test against the crate that declares them.
//!
//! RED (this leaf's red control, `red-control/nullary-inhabitants-is-compiler-generated-spor-r2-12170518`
//! at 6f9dd023c90): replacing the relation's `>1 claimants → Ambiguous` arm with a
//! fold-first `Present(head)` answer — so the second claimant is silently dropped —
//! reds `shell_reexports_refuse_an_ambiguous_owner` and
//! `boundary_refusal_message_names_the_module_and_both_packages` (and the dag half's
//! `the_relation_answers_ambiguous_for_a_module_claimed_twice` plus the
//! edge-admission refusal witnesses). Reintroducing any of the deleted deciders
//! beside the relation is the other control: the census witnesses in
//! `dag/test/claim/stage0_partition_owner_relation_witness.dag` enumerate the
//! declaration text and fail when a second owner relation reappears.

use im::{vector as vec, Vector as Vec};
use std::rc::Rc;
use v1_compiler::gunbc_rust_crate_package_ident::PackageIdentBinding;
use v1_compiler::gunbc_stage0_stage0_crate_partition_generated::{
    GeneratedPartitionCrateKind, GeneratedPartitionCrateRow,
};
use v1_compiler::v1_compiler_stage0_crates::{
    stage0_crate_boundary_emit_refusal_message, stage0_emit_shell_module_reexports_outcome,
    Stage0CrateBoundaryEmitRefusalCause, Stage0EmitShellReexportsOutcome,
    Stage0ModuleOwnerRefusalCause,
};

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

fn binding(package_name: &str, ident: &str) -> Rc<PackageIdentBinding> {
    Rc::new(PackageIdentBinding {
        package_name: package_name.to_string(),
        ident: ident.to_string(),
    })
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

/// Two module-bearing claimants is a refusal, naming the module and both packages
/// — the fold-first probe (6f9dd023c90) that drops the second claimant and reports
/// `Present(head)` fails this witness instead of emitting a silently-wrong crate.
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
