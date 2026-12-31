//! The narrow std.types overlay has no algebra dependency. The real std.types
//! reaches std.algebra without putting its trim function in the consumer's scope.

use std::rc::Rc;
use v1_compiler::v1_compiler_compile::PipelineResult;
use v1_compiler::v1_std_core::{diagnostic_to_message, diagnostic_to_span};

use crate::helpers::{compile_rust_entry, diagnostic_messages, emit_fixture, emitted_file};

const SPECIMEN_ENTRY: &str = "fixtures/class_b_trim/specimen.dag";
const COINCIDENCE_ENTRY: &str = "fixtures/class_b_trim/coincidence_specimen.dag";
const FIXTURES: &str = "fixtures/class_b_trim";
const NARROW: &str = "fixtures/class_b_trim/narrow_pool";
const BARE: &str = "function 'trim' not found in scope";

fn refused(entry: &str, roots: &[&str], cause: &str, count: usize) -> Rc<PipelineResult> {
    let result = compile_rust_entry(entry, roots, true);
    assert!(result.files.is_empty(), "{entry}: emitted despite refusal");
    let hits = result
        .diagnostics
        .iter()
        .filter(|d| {
            v1_compiler::cli_run::compile_clean_diagnostic_is_hard(d)
                && std::path::Path::new(&diagnostic_to_span(d.diagnostic.clone()).file)
                    .ends_with(entry)
                && diagnostic_to_message(d.diagnostic.clone()).contains(cause)
        })
        .count();
    assert_eq!(hits, count, "{entry}: {:?}", diagnostic_messages(&result));
    result
}

fn reached_algebra(result: &PipelineResult) -> bool {
    result
        .source_indices
        .keys()
        .any(|p| p.ends_with("dag/std/algebra.dag"))
}

#[test]
fn trim_free_call_refuses_in_narrow_pool_without_algebra_in_closure() {
    let result = refused(COINCIDENCE_ENTRY, &[NARROW, FIXTURES], BARE, 2);
    assert!(!reached_algebra(&result));
}

#[test]
fn trim_free_call_refuses_when_algebra_in_pool_without_listed_import() {
    let result = refused(COINCIDENCE_ENTRY, &["dag/std", FIXTURES], BARE, 2);
    assert!(reached_algebra(&result));
}

#[test]
fn trim_free_call_refuses_in_narrow_pool_without_algebra_authority() {
    let result = refused(
        SPECIMEN_ENTRY,
        &[NARROW, FIXTURES],
        "unresolved qualified reference 'std.algebra.trim'",
        2,
    );
    assert!(!reached_algebra(&result));
}

fn qualified_calls(roots: &[&str]) -> String {
    let result = compile_rust_entry(SPECIMEN_ENTRY, roots, true);
    assert!(reached_algebra(&result));
    let source = emitted_file(&result, "test_claim_class_b_trim_specimen.rs");
    assert_eq!(source.matches("v1_rt::trim(s)").count(), 2, "{source}");
    source.to_owned()
}

#[test]
fn qualified_trim_compiles_in_narrow_pool() {
    qualified_calls(&[NARROW, FIXTURES, "dag/std"]);
}

#[test]
fn trim_ambient_perturbation_preserves_qualified_calls() {
    assert_eq!(
        qualified_calls(&["dag/std", FIXTURES]),
        qualified_calls(&[
            "fixtures/class_b_trim/perturbation_overlay",
            "dag/std",
            FIXTURES
        ]),
    );
}

#[test]
fn trim_method_form_fails_on_freemonoid_receiver() {
    refused(
        "fixtures/class_b_trim/monoid_specimen.dag",
        &["dag/std", FIXTURES],
        "method 'trim' not found on receiver type 'Node(std.algebra.FreeMonoid",
        1,
    );
}

#[test]
fn wire_projection_method_form_compiles_on_service_op_string_field() {
    let result = emit_fixture("fixtures/class_b_trim/wire_projection_specimen.dag", true);
    let source = emitted_file(
        &result,
        "test_claim_class_b_trim_wire_projection_specimen.rs",
    );
    assert_eq!(
        source.matches("v1_rt::trim(read.0.clone())").count(),
        2,
        "{source}"
    );
}
