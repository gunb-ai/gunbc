use std::rc::Rc;

use v1_compiler::cli_run::make_eval_context;
use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_interpreter::{evaluate_entry, ExecutionMode, Value};
use v1_compiler::v1_std_core::{diagnostic_to_message, diagnostic_to_span, source_text_at};

fn compile(
    path: &str,
    source: &str,
) -> Rc<v1_compiler::v1_compiler_compile::ResolvedPipelineResult> {
    compile_to_resolved(Rc::new(im::vector![Rc::new(SourceFile {
        path: path.to_string(),
        content: source.to_string(),
    })]))
}

fn evaluate(path: &str, source: &str) -> Value {
    let resolved = compile(path, source);
    let graph = resolved
        .graph
        .clone()
        .unwrap_or_else(|| panic!("explicit fixture must resolve: {:?}", resolved.diagnostics));
    let ctx = make_eval_context(&graph, resolved.source_indices.clone(), ExecutionMode::Wet);
    evaluate_entry(&ctx, "f", &[])
        .unwrap_or_else(|e| panic!("explicit fixture must execute: {e:?}"))
}

#[test]
fn explicit_subtraction_and_unary_statement_keep_their_values() {
    let explicit_infix = "module explicit_infix\nfn f() -> Int {\n  10 -\n    1\n}\n";
    assert!(
        matches!(
            evaluate("explicit_infix.dag", explicit_infix),
            Value::Int(9)
        ),
        "an infix '-' placed before the newline must still evaluate as subtraction"
    );

    // The parenthesized unary line sits in FINAL position, directly after a line ending in `10`,
    // so the newline adjacency the test is about is preserved: `(-1)` is still the line that
    // follows `... 10`, without its value being silently dropped by the value-disposition rule.
    // The binding is `_` (not a name), so the same ruling's "named binding must be read or be `_`"
    // clause is met too. Fusion with the line above would yield 10(-1) (a call error) or 10 - 1;
    // neither is Int(-1), so a passing Int(-1) witnesses the non-fused newline boundary.
    let explicit_unary = "module explicit_unary\nfn f() -> Int {\n  let _ = 10\n  (-1)\n}\n";
    assert!(
        matches!(evaluate("explicit_unary.dag", explicit_unary), Value::Int(-1)),
        "a parenthesized unary-negation statement in final position, directly after a `let` line, must not fuse with that line: it must not become 10(-1) or 10 - 1"
    );

    // The previous fixture put the parenthesized unary in NONFINAL position (its value would be
    // silently dropped), which the checker must still refuse under the value-disposition rule
    // (gunbc.design_ruling::value_disposition_and_named_binding_use_are_explicit_2026_11_23).
    // This keeps that refusal covered; the check in 04_infer.dag is correct and untouched.
    let nonfinal_refused =
        "module explicit_unary_nonfinal\nfn f() -> Int {\n  let a = 10\n  (-1)\n  a\n}\n";
    let refused = compile("explicit_unary_nonfinal.dag", nonfinal_refused);
    assert!(
        refused
            .diagnostics
            .iter()
            .any(|d| diagnostic_to_message(d.diagnostic.clone())
                .contains("statement_precedes_without_binding")),
        "the parenthesized unary in nonfinal position must still refuse with statement_precedes_without_binding, got: {:?}",
        refused.diagnostics
    );
}

#[test]
fn ambiguous_prefix_infix_newline_boundary_refuses_at_both_spans() {
    let ambiguous = "module ambiguous\nfn f() -> Int {\n  10\n  - 1\n}\n";
    let refused = compile("ambiguous.dag", ambiguous);
    let expected_message = "ambiguous newline before prefix/infix operator '-': move the infix operator before the newline or parenthesize the unary expression";
    let matching: Vec<_> = refused
        .diagnostics
        .iter()
        .filter(|d| diagnostic_to_message(d.diagnostic.clone()) == expected_message)
        .collect();
    assert_eq!(
        matching.len(),
        1,
        "expected one exact ambiguity refusal, got: {:?}",
        refused.diagnostics
    );
    let span = diagnostic_to_span(matching[0].diagnostic.clone());
    let index = refused
        .source_indices
        .get("ambiguous.dag")
        .expect("fixture source index");
    assert_eq!(source_text_at(index.clone(), span), "10\n  -");
}
