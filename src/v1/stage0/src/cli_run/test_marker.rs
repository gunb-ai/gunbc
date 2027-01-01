//! The seed's ONE reading of the authored `test` marker.
//!
//! A test is a declaration carrying the authored `test` marker and nothing else (operator
//! override: the `*_test.dag` file-name convention and every text-line scanner for `test fn` are
//! retired). The marker is captured by the grammar, not by a line scanner: `v1.compiler.parse`
//! `test_marked_item_result` sets `declaration_marker` on the parsed item for both the `fn` and
//! the `data` form, and the v2 side reads the same channel through `v2.std.declaration_marker`
//! `TestMarkerChannel`. `v1.gunbc.parsed_module_heads` reads the mark off a parse; this module
//! supplies it the parse, and a caller that wants "which declarations of this source are tests"
//! asks here and never re-derives it from text.
//!
//! BASIS. The full parse, then the pooled heads reading (`pool_acquire::heads_reading_for`) for a
//! source whose body does not parse, so a bad body still has a readable test head. The heads
//! reading alone is not enough: it skips a data value to the end of its line, and an item that
//! begins on that line is skipped with it. Neither the tokens nor the tree is retained, because a
//! selection may read every claim file.
//!
//! A PARSE FAILURE REFUSES. There is no fallback to a text scan and no partial answer: a source
//! that does not parse has no determinable set of test declarations, and a caller that proceeded
//! on an empty or approximate set would be deciding about tests it could not read.

use crate::cli_run::pool_acquire;
use crate::std_module_heads::{marked_test_names, ModuleHeads};
use crate::v1_compiler_parse::ParseResult;
use crate::v1_gunbc_parsed_module_heads::parsed_module_heads;
use crate::v1_std_core::{NewlineIndex, Node};
use std::rc::Rc;

/// The module name and declaration heads of `source`, read as `file`.
pub(crate) fn module_heads(file: &str, source: &str) -> Rc<ModuleHeads> {
    let artifact = crate::v1_compiler_tokenize::tokenize_artifact(
        source.to_owned(),
        file.to_owned(),
        crate::extdeps_languages_dag_syntax::dag_parse_environment(),
    );
    let lines = crate::v1_std_core::newline_index_from_chars(
        file.to_owned(),
        artifact.source_chars.clone(),
    );
    let parsed = crate::v1_compiler_parse::parse(
        crate::v1_compiler_tokenize::module_tokens(artifact),
        Rc::new(im::hashmap! { file.to_owned() => lines.clone() }),
    );
    match parsed.error {
        None => parsed_module_heads(parsed, lines),
        Some(_) => heads_of_unparsed(file, source),
    }
}

/// The heads of a source whose full parse refused, or the refusal of the heads themselves.
pub(super) fn heads_of_unparsed(file: &str, source: &str) -> Rc<ModuleHeads> {
    let reading = pool_acquire::heads_reading_for(file, source);
    parsed_module_heads(
        Rc::new(ParseResult {
            module: reading.module.clone(),
            error: reading.error.clone(),
        }),
        reading.lines.clone(),
    )
}

/// The names of the declarations carrying the authored `test` marker, in source order.
pub(crate) fn marked_names(heads: &ModuleHeads) -> Result<Vec<String>, String> {
    match heads {
        ModuleHeads::ModuleHeadsRead { declarations, .. } => {
            Ok(marked_test_names(declarations.clone())
                .iter()
                .cloned()
                .collect())
        }
        ModuleHeads::ModuleHeadsRefused { cause } => Err(cause.clone()),
    }
}

pub(super) fn heads_in_tree(module: &Rc<Node>, lines: Rc<NewlineIndex>) -> Rc<ModuleHeads> {
    parsed_module_heads(
        Rc::new(ParseResult {
            module: Some(module.clone()),
            error: None,
        }),
        lines,
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    const TWO_MARKED_TWO_PLAIN: &str = "module marker_fixture\n\
\n\
fn plain_fn() -> Bool { true }\n\
data plain_data: Bool = false\n\
test fn marked_fn_holds() -> Bool { true }\n\
test data marked_data_fixture: Bool = true\n";

    /// The seed's grammar recurses deeply on real corpus modules; every reading runs on the
    /// stack the production callers run on, so a pass here is not borrowed from the 2 MB test
    /// thread default.
    fn on_big_stack<T: Send + 'static>(f: impl FnOnce() -> T + Send + 'static) -> T {
        std::thread::Builder::new()
            .stack_size(8 * 1024 * 1024)
            .spawn(f)
            .expect("spawn the 8 MB reader thread")
            .join()
            .expect("reader thread must not panic")
    }

    fn names(source: &str, file: &str) -> Result<Vec<String>, String> {
        marked_names(&module_heads(file, source))
    }

    #[test]
    fn marker_found_for_test_fn_and_test_data_and_nothing_else() {
        let marked = on_big_stack(|| names(TWO_MARKED_TWO_PLAIN, "fixtures/marker_fixture.dag"))
            .expect("the fixture parses");
        assert_eq!(marked, ["marked_fn_holds", "marked_data_fixture"]);
    }

    #[test]
    fn marker_is_read_off_the_declaration_never_the_file_name() {
        // The retired convention keyed on the `_test.dag` suffix. The same source under a
        // `_test.dag` spelling and under a plain spelling reads identically, and a plain
        // source spelled `_test.dag` declares no test at all.
        let (suffixed, plain, no_marker) = on_big_stack(|| {
            (
                names(TWO_MARKED_TWO_PLAIN, "fixtures/a_test.dag"),
                names(TWO_MARKED_TWO_PLAIN, "fixtures/a.dag"),
                names(
                    "module no_marker\n\nfn only_plain() -> Bool { true }\n",
                    "fixtures/no_marker_test.dag",
                ),
            )
        });
        assert_eq!(suffixed.expect("parses"), plain.expect("parses"));
        assert!(no_marker.expect("parses").is_empty());
    }

    #[test]
    fn parse_failure_refuses_and_never_falls_back_to_a_text_scan() {
        // An unterminated body: a line scanner would still find `test fn marked_fn_holds`
        // here. The marker reading refuses, naming the file.
        let source = "module broken\n\ntest fn marked_fn_holds() -> Bool {\n  true\n";
        let err = on_big_stack(move || names(source, "fixtures/broken.dag"))
            .expect_err("an unparseable source has no determinable test set");
        assert!(
            err.contains("fixtures/broken.dag"),
            "must name the file: {err}"
        );
        assert!(
            err.contains("cannot be read"),
            "must say what could not be read: {err}"
        );
    }
}
