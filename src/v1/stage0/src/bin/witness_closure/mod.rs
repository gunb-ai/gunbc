use std::path::PathBuf;
use std::rc::Rc;
use v1_compiler::cli_run::{resolve_seeded_compile_closure, workspace_root};
use v1_compiler::v1_compiler_compile::SourceFile;

pub(super) fn source_roots() -> [PathBuf; 2] {
    let ws = workspace_root();
    [ws.join("src/v1"), ws.join("dag")]
}

pub(super) fn resolve_imports_transitively(path: &str, content: &str) -> Vec<Rc<SourceFile>> {
    let roots = source_roots().map(|p| p.to_string_lossy().into_owned());
    let entry = SourceFile {
        path: path.into(),
        content: content.into(),
    };
    resolve_seeded_compile_closure(vec![Rc::new(entry)], &roots)
        .unwrap_or_else(|e| panic!("witness compile-subject closure: {e}"))
}
