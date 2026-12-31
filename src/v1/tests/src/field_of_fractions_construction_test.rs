use crate::helpers::interpreter_fixture;
use v1_compiler::v1_interpreter::{self, fields_get, symbol_text, Value};

// FieldOfFractions has no scalar Rust representation. The seed must retain
// both fields of the declared record through construction and evaluation.
const RECEIPTS_SOURCE: &str = r#"
module test.field_of_fractions_construction

import std.algebra { FieldOfFractions }

fn one_half() -> FieldOfFractions<Int> { FieldOfFractions { num: 1, denom: 2 } }
fn three_quarters() -> FieldOfFractions<Int> { FieldOfFractions { num: 3, denom: 4 } }
"#;

#[test]
fn field_of_fractions_pair_stays_boxed_record_not_native_collapse() {
    let ctx = &interpreter_fixture(RECEIPTS_SOURCE);
    for (f, expected_num, expected_denom) in
        [("one_half", 1i64, 2i64), ("three_quarters", 3i64, 4i64)]
    {
        match v1_interpreter::evaluate_entry(ctx, f, &[]) {
            Ok(Value::Record {
                ref type_name,
                ref fields,
            }) => {
                assert!(
                    symbol_text(type_name) == "FieldOfFractions",
                    "{f}: expected type_name FieldOfFractions, got {}",
                    symbol_text(type_name)
                );
                match fields_get(fields, "num") {
                    Some(Value::Int(n)) if *n == expected_num => {}
                    other => panic!("{f}: num field mismatch, got {other:?}"),
                }
                match fields_get(fields, "denom") {
                    Some(Value::Int(n)) if *n == expected_denom => {}
                    other => panic!("{f}: denom field mismatch, got {other:?}"),
                }
            }
            other => panic!(
                "{f}: expected a boxed Value::Record{{num, denom}} — FieldOfFractions has \
                     no native Rust scalar to collapse into, so a regression that special-cases \
                     it into any native Value variant (Int, Float, or otherwise) surfaces here; \
                     got {other:?}"
            ),
        }
    }
}
