use std::rc::Rc;
use v1_compiler::v1_compiler_artifact::RenderTarget;
use v1_compiler::v1_compiler_compile::{
    compile_to_resolved, PipelineResult, ResolvedPipelineResult, SourceFile,
};
use v1_compiler::v1_std_core::{diagnostic_to_message, is_error_diagnostic};

pub fn workspace_root() -> std::path::PathBuf {
    let manifest_dir = std::path::PathBuf::from(env!("CARGO_MANIFEST_DIR"));
    manifest_dir
        .ancestors()
        .nth(3)
        .expect("could not find workspace root")
        .to_path_buf()
}

pub fn source_file(path: &str, content: &str) -> Rc<SourceFile> {
    Rc::new(SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    })
}

pub fn resolve_one(path: &str, content: &str) -> Rc<ResolvedPipelineResult> {
    compile_to_resolved(Rc::new(im::vector![source_file(path, content)]))
}

pub fn error_diag_messages(sources: Vec<Rc<SourceFile>>) -> Vec<String> {
    let resolved = compile_to_resolved(Rc::new(sources.into()));
    resolved
        .diagnostics
        .iter()
        .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect()
}

pub fn interpreter_fixture(source: &str) -> v1_compiler::v1_interpreter::InterpContext {
    use v1_compiler::{cli_run, v1_interpreter::ExecutionMode};
    let ws = workspace_root();
    let roots = [ws.join("src/v2"), ws.join("dag")];
    let sources = resolve_imports_transitively_with_source_roots("test.dag", source, &roots);
    let resolved = compile_to_resolved(Rc::new(sources.into()));
    let hard: Vec<_> = resolved
        .diagnostics
        .iter()
        .filter(|d| cli_run::compile_clean_diagnostic_is_hard(d))
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect();
    assert!(hard.is_empty(), "fixture must resolve, got {hard:?}");
    cli_run::make_eval_context(
        resolved.graph.as_ref().expect("resolved fixture graph"),
        resolved.source_indices.clone(),
        ExecutionMode::Wet,
    )
}

pub fn resolve_imports_transitively_with_source_roots(
    entry_path: &str,
    entry_content: &str,
    source_roots: &[std::path::PathBuf],
) -> Vec<Rc<SourceFile>> {
    let roots: Vec<String> = source_roots
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect();
    v1_compiler::cli_run::resolve_virtual_entry_compile_closure(entry_path, entry_content, &roots)
        .unwrap_or_else(|e| panic!("compile closure from source roots: {e}"))
}

pub fn compile_dag_named_with_source_roots(
    filename: &str,
    source: &str,
    target: RenderTarget,
    source_roots: &[std::path::PathBuf],
) -> Rc<PipelineResult> {
    let sources = resolve_imports_transitively_with_source_roots(filename, source, source_roots);
    v1_compiler::v1_compiler_compile::compile_sources(Rc::new(sources.into()), target)
}

/// Run the standalone entry transaction. A failure to load the entry must
/// never pass a negative check on the compiler's diagnostics or output.
pub fn compile_rust_entry(entry: &str, roots: &[&str]) -> Rc<PipelineResult> {
    use v1_compiler::cli_run::{compile_entry_emission, CompileDisposition};
    use v1_compiler::v1_compiler_artifact::RustEmitOutputForm;

    std::env::set_current_dir(workspace_root()).expect("cwd");
    let run = compile_entry_emission(
        &roots.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        entry,
        true,
        RenderTarget::Rust,
        RustEmitOutputForm::StandaloneAssembly,
    );
    let [emission] = run.emissions.as_slice() else {
        panic!(
            "{entry}: expected a single Rust emission, got {:?}",
            run.disposition
        );
    };
    assert!(
        !matches!(run.disposition, CompileDisposition::NotExecuted { .. }),
        "{entry}: {:?}",
        run.disposition
    );
    emission.result.clone()
}

pub fn emit_fixture(entry: &str) -> Rc<PipelineResult> {
    let (dir, _) = entry.rsplit_once('/').expect("fixture directory");
    compile_rust_entry(entry, &["dag", "src/v2", dir])
}

pub fn emitted_file<'a>(result: &'a PipelineResult, name: &str) -> &'a str {
    let mut hits = result
        .files
        .iter()
        .filter(|f| std::path::Path::new(&f.path).ends_with(name));
    let file = hits.next().unwrap_or_else(|| {
        panic!(
            "{name} missing from {:?}: {:?}",
            result.files.iter().map(|f| &f.path).collect::<Vec<_>>(),
            diagnostic_messages(result)
        )
    });
    assert!(hits.next().is_none(), "multiple files named {name}");
    &file.content
}

pub fn diagnostic_messages(result: &PipelineResult) -> Vec<String> {
    result
        .diagnostics
        .iter()
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect()
}

pub fn assert_no_diagnostics(result: &PipelineResult) {
    let msgs: Vec<_> = diagnostic_messages(result)
        .into_iter()
        .filter(|m| !m.starts_with("complexity: ") && !m.starts_with("unlisted import use "))
        .collect();
    assert!(
        msgs.is_empty(),
        "expected 0 hard diagnostics, got {}: {:?}",
        msgs.len(),
        msgs,
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(name: &str) -> std::path::PathBuf {
        let unique = format!(
            "v2-helper-tests-{}-{}",
            name,
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock before unix epoch")
                .as_nanos()
        );
        let dir = workspace_root().join("target").join(unique);
        std::fs::create_dir_all(&dir).expect("create temp dir");
        dir
    }

    #[test]
    fn duplicate_modules_refuse_within_one_root_and_across_roots_in_either_order() {
        let dir = temp_dir("duplicate-modules");
        let a = dir.join("first");
        let b = dir.join("second");
        for (root, file) in [(&a, "a.dag"), (&b, "b.dag")] {
            std::fs::create_dir(root).unwrap();
            std::fs::write(root.join(file), "module duplicate.test\n").unwrap();
        }
        for roots in [vec![&dir], vec![&a, &b], vec![&b, &a]] {
            let roots: Vec<_> = roots
                .iter()
                .map(|p| p.to_string_lossy().into_owned())
                .collect();
            let error = v1_compiler::cli_run::resolve_virtual_entry_compile_closure(
                "entry.dag",
                "module fixture.entry\nimport duplicate.test { item }\n",
                &roots,
            )
            .expect_err("a duplicate must refuse before compilation");
            for detail in ["duplicate.test", "a.dag", "b.dag"] {
                assert!(error.contains(detail), "missing {detail} in {error}");
            }
        }
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn resolver_imports_ephemeral_generated_source_root() {
        let entry_root = temp_dir("entry-root");
        let generated_root = temp_dir("generated-root");
        let generated_dir = generated_root.join("generated");
        std::fs::create_dir_all(&generated_dir).expect("create generated dir");
        std::fs::write(
            generated_dir.join("method_template_projection.dag"),
            "module generated.method_template_projection\n\nfn generated_answer() -> Int { 41 }\n",
        )
        .expect("write generated module");

        let entry_source = "\
module ephemeral.entry

import generated.method_template_projection { generated_answer }

fn main() -> Int { generated_answer() }
";
        let result = compile_dag_named_with_source_roots(
            "ephemeral/entry.dag",
            entry_source,
            RenderTarget::Dag,
            &[entry_root.clone(), generated_root.clone()],
        );

        assert_no_diagnostics(&result);
        let loaded_paths: Vec<_> = result
            .newline_indices
            .iter()
            .map(|index| index.file.as_str())
            .collect();
        assert!(
            loaded_paths
                .iter()
                .any(|path| path.contains("generated/method_template_projection.dag")),
            "expected generated temp-root module to be loaded, got: {loaded_paths:?}"
        );
        assert!(
            !loaded_paths.iter().any(|path| path.starts_with("src/")),
            "ephemeral generated dependency must not be committed under src/: {loaded_paths:?}"
        );

        let _ = std::fs::remove_dir_all(entry_root);
        let _ = std::fs::remove_dir_all(generated_root);
    }
}
