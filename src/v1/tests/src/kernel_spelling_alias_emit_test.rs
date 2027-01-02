//! A user type such as fx_shadow.Bool used to resolve correctly and still
//! emit as bool. Check the named type beside the bare and qualified kernel
//! spellings in one emission. The text and key probes also exercise the
//! structural carrier and its derives after following a user alias.

use crate::helpers::{emit_fixture, emitted_file};
use std::sync::OnceLock;

// Each immutable fixture has one standalone emission per test process.
// Keep only the generated text so every assertion sees the same bytes.
fn emit_client() -> &'static str {
    static CLIENT: OnceLock<String> = OnceLock::new();
    CLIENT.get_or_init(|| {
        let result = emit_fixture("fixtures/kernel_spelling_alias/fx_client.dag");
        emitted_file(&result, "fixtures_kernel_spelling_alias_fx_client.rs").to_owned()
    })
}

fn emit_text_pair() -> &'static (String, String) {
    static PAIR: OnceLock<(String, String)> = OnceLock::new();
    PAIR.get_or_init(|| {
        let result = emit_fixture("fixtures/kernel_spelling_alias/fx_text_client.dag");
        (
            emitted_file(&result, "fixtures_kernel_spelling_alias_fx_text_client.rs").to_owned(),
            emitted_file(&result, "v2_std_text.rs").to_owned(),
        )
    })
}

fn signature<'a>(text: &'a str, name: &str) -> &'a str {
    let marker = format!("pub fn {name}(");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("missing {marker} in {text}"));
    let (head, _) = text[start..]
        .split_once('{')
        .unwrap_or_else(|| panic!("missing body for {name}"));
    head.trim()
}

#[test]
fn accepted_twin_bare_bool_still_emits_kernel_primitive() {
    let sig = signature(emit_client(), "use_kernel");
    assert!(sig.contains(": bool)") && sig.contains("-> bool"), "{sig}");
}

#[test]
fn accepted_twin_kernel_home_path_still_emits_kernel_primitive() {
    let sig = signature(emit_client(), "use_home");
    assert!(sig.contains(": bool)") && sig.contains("-> bool"), "{sig}");
}

#[test]
fn control_non_kernel_alias_emits_named_type() {
    let sig = signature(emit_client(), "use_pair");
    assert!(sig.contains("BoolRec") && !sig.contains("bool"), "{sig}");
}

#[test]
fn red_user_bool_by_full_path_must_not_collapse_to_kernel_primitive() {
    let sig = signature(emit_client(), "use_shadow");
    assert!(sig.contains("Bool") && !sig.contains("bool"), "{sig}");
}

#[test]
fn red_v2_std_text_string_declaration_must_not_collapse_to_host_string() {
    let text = &emit_text_pair().1;
    assert!(
        !text.contains("pub type String = std::string::String;"),
        "{text}"
    );
    assert!(text.contains("FreeMonoid"), "{text}");
}

#[test]
fn non_regression_full_path_text_reference_keeps_structural_carrier() {
    let sig = signature(&emit_text_pair().0, "take_text");
    for host in ["std::string::String", ": String)", "-> String"] {
        assert!(!sig.contains(host), "{sig}");
    }
    assert!(sig.contains("Rc<") || sig.contains("Vec<"), "{sig}");
}

#[test]
fn accepted_twin_bare_string_still_emits_host_carrier() {
    let sig = signature(&emit_text_pair().0, "use_kernel");
    assert!(
        sig.contains("String") && !sig.contains("FreeMonoid"),
        "{sig}"
    );
}

#[test]
fn red_kernel_spelled_structural_alias_keeps_rhs_traversal_and_key_derives() {
    let result = emit_fixture("fixtures/kernel_spelling_alias/fx_alias.dag");
    let text = emitted_file(&result, "fixtures_kernel_spelling_alias_fx_alias.rs");
    let (head, _) = text
        .split_once("struct StringKeyPair")
        .expect("missing key struct");
    let (_, derives) = head.rsplit_once("#[derive").expect("missing key derives");
    assert!(
        derives.contains("Eq") && derives.contains("Hash"),
        "{derives}"
    );
}
