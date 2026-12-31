//! Inverted control for primitive-backed `map_insert`: a record-shaped Map TypeErrors.
//!
//! Floor Bool witnesses cannot enroll a throw (`ExpectedRedArm::RuntimeErrored`). This module
//! is the expecting-error harness: `evaluate_entry` of a record-shaped insert must be
//! `InterpError::TypeError` naming the HostRealizedSeam. The cost witness is the same fixture
//! family: n native inserts increment `map_insert_calls` by n (the wrap body never takes the
//! HAMT arm), and first-key lookup eval-steps at n=8 vs n=64 stay sublinear in n — citing
//! `std.primitives` `map_insert_contract` `CarrierSensitive { ephemeral_work: "n",
//! persistent_work: "log32 n" }`.
//!
//! Clippy `--all-targets` compiles this crate. `gunbc.rung_drop` `rust_unit_tests_off_the_merge_path`
//! means no required lane runs the assertions today; `cargo test -p v1-compiler-tests` does.

use crate::helpers::interpreter_fixture;
use v1_compiler::v1_interpreter::{
    evaluate_entry, evaluator_steps, fields_get, map_insert_calls, symbol_text, InterpError, Value,
};

const PROBE: &str = r#"
module test.map_insert_record_shaped_refusal

import std.types { Map }
import std.algebra { empty_map, map_insert, map_lookup }
import std.optional { Absent, Present, Optional }

fn record_shaped_insert() -> Map<String, String> {
  map_insert(m: Map { lookup: fn(_) { Absent } }, key: "k", value: "v")
}

fn insert_from(m: Map<Int, Int>, i: Int, n: Int) -> Map<Int, Int> {
  if i >= n {
    m
  } else {
    insert_from(m: map_insert(m, i, i), i: i + 1, n: n)
  }
}

fn map_of_size(n: Int) -> Map<Int, Int> {
  insert_from(m: empty_map(), i: 0, n: n)
}

fn map_size_8() -> Map<Int, Int> { map_of_size(n: 8) }
fn map_size_64() -> Map<Int, Int> { map_of_size(n: 64) }

fn lookup_zero(m: Map<Int, Int>) -> Optional<Int> {
  map_lookup(m: m, key: 0)
}
"#;

#[test]
fn record_shaped_map_insert_is_located_type_error() {
    let ctx = interpreter_fixture(PROBE);
    let result = evaluate_entry(&ctx, "record_shaped_insert", &[]);
    assert!(
        matches!(&result, Err(InterpError::TypeError { msg })
        if msg.contains("map_insert") && msg.contains("HostRealizedSeam")),
        "expected a located map_insert refusal, got {result:?}"
    );
}

#[test]
fn native_inserts_take_the_hamt_arm_and_first_key_lookup_is_sublinear() {
    let lookup_steps = |n| {
        let ctx = interpreter_fixture(PROBE);
        let map = evaluate_entry(&ctx, &format!("map_size_{n}"), &[]).unwrap();
        assert_eq!(map_insert_calls(&ctx), n, "one native insert per key");
        assert!(matches!(&map, Value::Map(m) if m.len() as u64 == n));
        let before = evaluator_steps();
        let looked = evaluate_entry(&ctx, "lookup_zero", &[(Some("m".to_string()), map)]).unwrap();
        assert!(
            matches!(&looked, Value::Variant { variant_name, fields, .. }
            if symbol_text(variant_name) == "Present" && matches!(fields_get(fields, "value"), Some(Value::Int(0)))),
            "expected the first key with value 0, got {looked:?}"
        );
        evaluator_steps().saturating_sub(before)
    };
    let lookup_steps_8 = lookup_steps(8);
    let lookup_steps_64 = lookup_steps(64);

    // 8× keys. A wrap-chain lookup of the earliest key is Θ(n). HAMT lookup is log32 n
    // (`map_insert_contract` persistent_work). Refuse linear growth.
    assert!(
        lookup_steps_64
            < lookup_steps_8
                .saturating_mul(4)
                .max(lookup_steps_8.saturating_add(64)),
        "first-key lookup steps must not scale with n like a wrap chain \
         (n=8 steps={lookup_steps_8}, n=64 steps={lookup_steps_64})"
    );
}
