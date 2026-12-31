//! Named predicates must compile at the emitted-Rust boundary, not merely resolve as .dag.
//! Run with cargo test -p v1-compiler --test named_filter_emitted_rust. This test remains
//! enrolled as an integration target; all-target clippy compiles the harness, but required CI
//! does not execute Rust integration tests. Direct execution is not scheduled coverage.

mod emitted;

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::SourceFile;

const SOURCE: &str = r#"module named_filter_probe

type FilterProbeItem { value: Int }

fn keep_record(item: FilterProbeItem) -> Bool { item.value > 0 }
fn keep_scalar(item: Int) -> Bool { item > 0 }

fn records(items: List<FilterProbeItem>) -> List<FilterProbeItem> {
  items |> filter(keep_record)
}

fn scalars(items: List<Int>) -> List<Int> {
  items |> filter(keep_scalar)
}
"#;

#[test]
fn named_filter_predicates_emit_buildable_and_correct_rust() {
    emitted::run(
        "named_filter_probe",
        Rc::new(im::vector![Rc::new(SourceFile {
            path: "named_filter_probe.dag".into(),
            content: SOURCE.into()
        })]),
        |_| {},
        r#"pub use v1_compiler::*;
mod named_filter_probe;
fn main() {
    use std::rc::Rc;
    use named_filter_probe::{FilterProbeItem, records, scalars};
    let input = Rc::new(im::vector![
        FilterProbeItem { value: -1 },
        FilterProbeItem { value: 2 },
        FilterProbeItem { value: 0 },
        FilterProbeItem { value: 3 },
    ]);
    let output = records(input.clone());
    assert_eq!(output.iter().map(|item| item.value).collect::<Vec<_>>(), vec![2, 3]);
    assert_eq!(input.len(), 4);
    assert_eq!(*scalars(Rc::new(im::vector![-1, 2, 0, 3])), im::vector![2, 3]);
}
"#,
    );
}
