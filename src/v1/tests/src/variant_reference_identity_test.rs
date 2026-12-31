//! A constructor belongs to its declaration. Each negative fixture must reach
//! checking, report the offending arm at its authored position and emit no files.

use crate::helpers::{compile_rust_entry, workspace_root};
use v1_compiler::v1_std_core::{
    diagnostic_disposition, diagnostic_to_message, diagnostic_to_span, located_span_of,
    DiagnosticGateDisposition,
};

const ROOTS: [&str; 5] = [
    "dag",
    "src/v2",
    "fixtures/kernel_spelling_variant",
    "fixtures/kernel_spelling_generic",
    "fixtures/sk11_regression",
];

fn refused(entry: &str, ty: &str, arms: &[&str]) {
    let source = std::fs::read_to_string(workspace_root().join(entry)).unwrap();
    let result = compile_rust_entry(entry, &ROOTS, true);
    for arm in arms {
        // Resolve the planted arm independently of the compiler's newline index.
        let mut lines = source.lines().enumerate().filter(|(_, line)| {
            line.contains("=>") && line.split_whitespace().next() == Some(*arm)
        });
        let (line, text) = lines
            .next()
            .unwrap_or_else(|| panic!("{entry}: missing arm {arm}"));
        assert!(
            lines.next().is_none(),
            "{entry}: ambiguous fixture arm {arm}"
        );
        let expected = (
            line as i64 + 1,
            text.chars().take_while(|c| c.is_whitespace()).count() as i64 + 1,
        );
        let message = format!("variant '{arm}' not found in type '{ty}'");
        let mut observed = false;
        for d in result.diagnostics.iter() {
            if !diagnostic_to_message(d.diagnostic.clone()).contains(&message) {
                continue;
            }
            let span = diagnostic_to_span(d.diagnostic.clone());
            assert!(
                std::path::Path::new(&span.file).ends_with(entry),
                "{entry}: wrong file {}",
                span.file
            );
            let at = located_span_of(span, result.source_indices.clone())
                .expect("located constructor diagnostic");
            assert_eq!((at.start_line, at.start_col), expected, "{entry}: {arm}");
            assert!(
                matches!(
                    diagnostic_disposition(d.diagnostic.clone()).gate.as_ref(),
                    DiagnosticGateDisposition::GateBlocking
                ),
                "{entry}: {message} must block"
            );
            observed = true;
        }
        assert!(
            observed,
            "{entry}: expected {message} at {expected:?}, got {:?}",
            crate::helpers::diagnostic_messages(&result)
        );
    }
    assert!(result.files.is_empty(), "{entry}: emitted despite refusal");
}

fn accepted(entry: &str, needle: &str) {
    let result = compile_rust_entry(entry, &ROOTS, true);
    assert!(
        result
            .files
            .iter()
            .any(|file| file.content.contains(needle)),
        "{entry}: expected {needle:?} in the emitted Rust"
    );
}

#[test]
fn qualified_ctor_under_foreign_prefix_refuses() {
    refused(
        "fixtures/kernel_spelling_variant/fx_client_foreign.dag",
        "Tree",
        &["fixtures.kernel_spelling_variant.fx_b.Leaf"],
    );
}

#[test]
fn qualified_ctor_under_own_prefix_still_binds() {
    accepted(
        "fixtures/kernel_spelling_variant/fx_client_own.dag",
        "fn pick_own",
    );
}

#[test]
fn wrong_kind_head_refuses() {
    refused(
        "fixtures/kernel_spelling_variant/fx_client_wrong_kind.dag",
        "Tree",
        &["fixtures.kernel_spelling_variant.fx_b.Rec"],
    );
}

#[test]
fn foreign_declaration_spelled_optional_does_not_get_coproduct_sugar() {
    refused(
        "fixtures/kernel_spelling_variant/fx_d2.dag",
        "Optional",
        &["Present"],
    );
}

#[test]
fn a_qualified_foreign_optional_record_does_not_get_coproduct_sugar() {
    refused(
        "fixtures/kernel_spelling_variant/fx_client_optional_spelled_foreign.dag",
        "Optional",
        &["Present"],
    );
}

#[test]
fn qualified_variant_arms_over_inferred_cross_module_generic_coproduct_are_accepted() {
    accepted("fixtures/sk11_regression/fx_gen_use.dag", "fn probe");
    accepted("fixtures/sk11_regression/fx_gen_let.dag", "fn probe_let");
    accepted("fixtures/sk11_regression/fx_gen_use_enumq.dag", "fn probe");
}

#[test]
fn qualified_arms_over_any_cross_module_generic_coproduct_result_are_accepted() {
    accepted("fixtures/sk11_regression/fx_gen_use3.dag", "fn probe3");
    accepted("fixtures/sk11_regression/fx_gen_use4.dag", "fn probe4");
    accepted("fixtures/sk11_regression/fx_gen_same.dag", "fn probe_same");
    accepted("fixtures/sk11_regression/fx_filter_use.dag", "fn only_pos");
    accepted("fixtures/sk11_regression/fx_gen_doors_use.dag", "fn probe");
}

#[test]
fn qualified_arm_over_call_result_without_declaration_reading_refuses() {
    refused(
        "fixtures/sk11_regression/fx_gen_tv_use.dag",
        "Int",
        &["fixtures.sk11_regression.fx_gen_tv_mod.Leaf"],
    );
}

#[test]
fn qualified_arms_over_a_function_value_refuse_not_its_codomain() {
    refused(
        "fixtures/sk11_regression/fx_gen_fn_use.dag",
        "fn",
        &[
            "fixtures.sk11_regression.fx_gen_mod.Rejected",
            "fixtures.sk11_regression.fx_gen_mod.Accepted",
        ],
    );
    accepted(
        "fixtures/sk11_regression/fx_gen_fn_boundary.dag",
        "boundary_outcome",
    );
}

#[test]
fn homonym_provider_own_constructors_resolve_and_accept() {
    accepted("fixtures/sk11_regression/fx_gen_hom_own.dag", "own_outcome");
}

#[test]
fn qualified_homonym_head_over_inferred_generic_call_result_refuses() {
    refused(
        "fixtures/sk11_regression/fx_gen_hom_use.dag",
        "Outcome",
        &["fixtures.sk11_regression.fx_gen_hom_mod.Rejected"],
    );
}

#[test]
fn qualified_arms_over_optional_field_of_cross_module_record_are_accepted() {
    accepted(
        "fixtures/sk11_regression/fx_gen_field_use.dag",
        "fn use_field",
    );
}

#[test]
fn qualified_homonym_heads_over_optional_field_refuse() {
    refused(
        "fixtures/sk11_regression/fx_gen_field_hom_use.dag",
        "std.optional.Optional",
        &["fixtures.sk11_regression.fx_gen_hom_mod.Absent"],
    );
}

#[test]
fn qualified_ctor_arm_on_applied_generic_record_is_accepted() {
    accepted(
        "fixtures/kernel_spelling_generic/fx_generic_client.dag",
        "pub fn test",
    );
    accepted(
        "fixtures/kernel_spelling_generic/fx_generic_bare.dag",
        "fn accepts",
    );
}

#[test]
fn optional_arms_over_record_named_optional_decide_by_identity() {
    accepted(
        "fixtures/kernel_spelling_generic/fx_client_optional_spoof.dag",
        "fn reads",
    );
}

#[test]
fn canonical_optional_sugar_still_binds() {
    accepted(
        "fixtures/kernel_spelling_variant/fx_client_optional_ok.dag",
        "fn optional_ok",
    );
}

#[test]
fn bare_same_module_data_call_entry_is_accepted_and_emitted() {
    accepted(
        "dag/test/fixture/same_module_data_entry.dag",
        "zz_bare_data_rows",
    );
}
