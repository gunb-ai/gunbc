use std::rc::Rc;
use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_std_core::diagnostic_to_message;

fn diagnostic_messages(kind: &str) -> Vec<String> {
    let sources = [
        (
            "units",
            "type Scale = Second | Minute\ntype Interval<S: Scale> { ticks: Int }".to_owned(),
        ),
        ("other", "type Scale = Byte | Word".to_owned()),
        (
            "consumer",
            format!("type Timer<S: {kind}> {{ interval: units.Interval<S> }}"),
        ),
    ]
    .into_iter()
    .map(|(name, declarations)| {
        Rc::new(SourceFile {
            path: format!("fx/{name}.dag"),
            content: format!("module {name}\n{declarations}\n"),
        })
    })
    .collect();
    compile_to_resolved(Rc::new(sources))
        .diagnostics
        .iter()
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect()
}

#[test]
fn forward_qualified_kind_to_same_bare_declaration() {
    let messages = diagnostic_messages("units.Scale");
    assert!(messages.is_empty(), "{messages:?}");
}

#[test]
fn same_spelling_in_another_module_is_a_different_kind() {
    let messages = diagnostic_messages("other.Scale");
    assert!(
        messages
            .iter()
            .any(|m| m.contains("does not inhabit the declared kind")),
        "{messages:?}"
    );
}
