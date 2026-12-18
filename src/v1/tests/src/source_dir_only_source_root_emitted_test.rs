//! `--source-dir` is gone from the shipped CLI surface: the compile command declares
//! `--source-root` and no longer declares `--source-dir`, and the bound field the host
//! reads is `source_roots` (plural), never `source_dir`.
//!
//! WHY THIS IS THE RIGHT PLACE TO PROVE IT. The refusal of `--source-dir` is not a
//! hand-written check: it falls out of the generated surface, which declares options from
//! `dag/gunbc/cli_dispatch_surface.dag`. An end-to-end run shows the refusal (rc=2) but not
//! WHY it holds; these rows pin the declaration itself, so a re-added `source_dir` row in the
//! authority fails here instead of silently resurrecting a second path input.
//!
//! PART OF: node://emitter-produces-main-rs supporting work (the `--source-dir` ->
//! `--source-root` cutover, PR #18109). Paired with
//! `source_dir_repeated_declared_once_test`.

use v1_compiler::gunbc_cli_dispatch_surface::{
    gunbc_cli_qualified_option_names, gunbc_cli_subcommands, modeled_subcommand_bound_fields,
};

fn compile_subcommand() -> std::rc::Rc<v1_compiler::gunbc_cli_dispatch_surface::CliSubcommandRow> {
    gunbc_cli_subcommands()
        .iter()
        .cloned()
        .find(|sub| sub.verb == "compile".to_string())
        .expect("the compile subcommand is declared in the CLI surface authority")
}

#[test]
fn compile_declares_source_root_and_never_source_dir() {
    let names = gunbc_cli_qualified_option_names();
    assert!(
        names.iter().any(|n| n == "compile.source-root"),
        "compile must declare --source-root; declared options: {names:?}"
    );
    let lingering: Vec<String> = names
        .iter()
        .cloned()
        .filter(|n| n.ends_with(".source-dir"))
        .collect();
    assert!(
        lingering.is_empty(),
        "no command may declare --source-dir after the cutover, found: {lingering:?}"
    );
}

#[test]
fn compile_binds_source_roots_not_source_dir() {
    let fields = modeled_subcommand_bound_fields(compile_subcommand());
    assert!(
        fields.iter().any(|f| f == "source_roots"),
        "the compile host body must read source_roots; bound fields: {fields:?}"
    );
    assert!(
        !fields.iter().any(|f| f == "source_dir"),
        "the compile host body must not read source_dir; bound fields: {fields:?}"
    );
}
