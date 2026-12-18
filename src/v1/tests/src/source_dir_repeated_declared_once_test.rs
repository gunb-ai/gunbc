//! `--source-root` is declared exactly ONCE, which is why passing it twice is a refusal
//! rather than a last-wins override: there is one row, so repetition has no second slot to
//! land in. `--source-dir` is declared zero times across every verb, so no spelling of the
//! old flag can be smuggled back under another command.
//!
//! PART OF: the `--source-dir` -> `--source-root` cutover (PR #18109), sibling of
//! `source_dir_only_source_root_emitted_test`.

use v1_compiler::gunbc_cli_dispatch_surface::gunbc_cli_qualified_option_names;

#[test]
fn source_root_is_declared_exactly_once_for_compile() {
    let names = gunbc_cli_qualified_option_names();
    let declared = names
        .iter()
        .filter(|n| n.as_str() == "compile.source-root")
        .count();
    assert_eq!(
        declared, 1,
        "compile.source-root must be declared exactly once; all declared options: {names:?}"
    );
}

#[test]
fn source_dir_is_declared_zero_times_across_every_verb() {
    let names = gunbc_cli_qualified_option_names();
    let declared = names.iter().filter(|n| n.ends_with(".source-dir")).count();
    assert_eq!(
        declared, 0,
        "--source-dir must not be declared by any verb after the cutover; all declared \
         options: {names:?}"
    );
}
