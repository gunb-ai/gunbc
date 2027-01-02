//! Each root imports the provider and the consumer. Only the consumer's
//! import changes between a refusal and its clean control. Check that the
//! messages name the missing type, value and constructor in that consumer.
//! Independent successful programs run in test.claim.bare_name_ambiguity_wall_witness.

use crate::helpers::{error_diag_messages, source_file};

fn record_and_value_messages(with_import: bool) -> Vec<String> {
    let import = if with_import {
        "import probe.floor.a { FloorProbeRecord, floor_probe_label }\n"
    } else {
        ""
    };
    error_diag_messages(vec![
        source_file("probe_floor_a.dag", "module probe.floor.a\ntype FloorProbeRecord { tag: Int }\ndata floor_probe_label: String = \"hit\"\n"),
        source_file("probe_floor_b.dag", &format!("module probe.floor.b\n{import}fn floor_probe_tag(x: FloorProbeRecord) -> Int {{ x.tag }}\nfn floor_probe_name() -> String {{ floor_probe_label }}\n")),
        source_file("probe_floor_c.dag", "module probe.floor.c\nimport probe.floor.a { FloorProbeRecord }\nimport probe.floor.b { floor_probe_tag, floor_probe_name }\nfn floor_probe_go() -> Int { floor_probe_tag(x: FloorProbeRecord { tag: 1 }) }\nfn floor_probe_show() -> String { floor_probe_name() }\n"),
    ])
}

#[test]
fn unimported_bare_type_reference_refuses() {
    let messages = record_and_value_messages(false);
    assert!(
        messages.iter().any(|m| m.contains("FloorProbeRecord")),
        "{messages:?}"
    );
}

#[test]
fn unimported_bare_data_value_reference_refuses() {
    let messages = record_and_value_messages(false);
    assert!(
        messages.iter().any(|m| m.contains("floor_probe_label")),
        "{messages:?}"
    );
}

#[test]
fn imported_bare_reference_compiles_clean() {
    let messages = record_and_value_messages(true);
    assert!(messages.is_empty(), "{messages:?}");
}

fn constructor_messages(with_import: bool) -> Vec<String> {
    let import = if with_import {
        "import probe.ctor.a { FloorCtorKind }\n"
    } else {
        ""
    };
    error_diag_messages(vec![
        source_file("probe_ctor_a.dag", "module probe.ctor.a\ntype FloorCtorKind = FloorCtorAlpha | FloorCtorBeta\n"),
        source_file("probe_ctor_b.dag", &format!("module probe.ctor.b\n{import}fn ctor_probe_pick() -> Int {{\n  let k = FloorCtorAlpha\n  1\n}}\n")),
        source_file("probe_ctor_c.dag", "module probe.ctor.c\nimport probe.ctor.a { FloorCtorKind }\nimport probe.ctor.b { ctor_probe_pick }\nfn ctor_probe_go() -> Int { ctor_probe_pick() }\n"),
    ])
}

#[test]
fn unimported_bare_constructor_refuses() {
    let messages = constructor_messages(false);
    assert!(
        messages.iter().any(|m| m.contains("FloorCtorAlpha")),
        "{messages:?}"
    );
}

#[test]
fn imported_bare_constructor_compiles_clean() {
    let messages = constructor_messages(true);
    assert!(messages.is_empty(), "{messages:?}");
}
