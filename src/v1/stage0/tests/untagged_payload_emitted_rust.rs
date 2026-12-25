//! An untagged coproduct's emitted declaration, constructors and matches agree, and its
//! one-field arms travel as the bare payload, also in a generic coproduct. Emits the module,
//! builds it with rustc against this crate's dependencies and runs the round trips.

use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;

use v1_compiler::v1_compiler_artifact::RenderTarget;
use v1_compiler::v1_compiler_compile::{compile_sources, SourceFile};
use v1_compiler::v1_std_core::diagnostic_to_message;

const SOURCE: &str = r#"module untagged_probe

type Reply = Plain { text: String } | Rich { text: String, extra: Int } | Nothing

data reply_contract: std.serialization.CoproductWireContract = {
  coproduct: std.decl_ref.DeclarationRef { module_path: "untagged_probe", decl_name: "Reply", field: std.decl_ref.WholeDeclaration },
  encoding: std.serialization.UntaggedVariant
}

fn plain() -> Reply { Plain { text: "hi" } }

fn text_of(r: Reply) -> String {
  match r {
    Plain { text: t } => t
    Rich { text: t, extra: _ } => t
    Nothing => ""
  }
}

type Boxed<T_value> = Full { value: T_value } | Vacant

data boxed_contract: std.serialization.CoproductWireContract = {
  coproduct: std.decl_ref.DeclarationRef { module_path: "untagged_probe", decl_name: "Boxed", field: std.decl_ref.WholeDeclaration },
  encoding: std.serialization.UntaggedVariant
}
"#;

const MAIN: &str = r#"pub use v1_compiler::*;
pub mod untagged_probe;
use std::rc::Rc;
use untagged_probe::*;
fn round<T: serde::Serialize + serde::de::DeserializeOwned + PartialEq + std::fmt::Debug>(v: T, wire: &str) {
    assert_eq!(serde_json::to_string(&v).unwrap(), wire);
    assert_eq!(serde_json::from_str::<T>(wire).unwrap(), v);
}
fn main() {
    round((*plain()).clone(), "\"hi\"");
    round(Reply::Rich { text: "a".into(), extra: 2 }, "{\"text\":\"a\",\"extra\":2}");
    round(Reply::Nothing, "null");
    round(Boxed::Full { value: 7i64 }, "7");
    assert_eq!(text_of(plain()), "hi");
    let _: Rc<Reply> = plain();
}
"#;

struct Scratch(PathBuf);

impl Drop for Scratch {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.0);
    }
}

fn unique_rlib(deps: &Path, name: &str) -> PathBuf {
    let prefix = format!("lib{name}-");
    let matches: Vec<_> = std::fs::read_dir(deps)
        .expect("read test dependency directory")
        .map(|entry| entry.expect("read dependency entry").path())
        .filter(|path| {
            let filename = path.file_name().unwrap().to_string_lossy();
            filename.starts_with(&prefix) && filename.ends_with(".rlib")
        })
        .collect();
    assert_eq!(
        matches.len(),
        1,
        "ambiguous or absent {name} artifact: {matches:?}"
    );
    matches[0].clone()
}

/// The dag/ modules a source names, with those they name in turn.
fn named_modules(
    content: &str,
    dag: &Path,
    found: &mut std::collections::BTreeMap<String, String>,
) {
    for word in content.split(|c: char| !(c.is_alphanumeric() || c == '_' || c == '.')) {
        let segments: Vec<&str> = word.split('.').collect();
        for end in 2..=segments.len() {
            let relative = format!("{}.dag", segments[..end].join("/"));
            if found.contains_key(&relative) {
                continue;
            }
            if let Ok(text) = std::fs::read_to_string(dag.join(&relative)) {
                found.insert(relative, text.clone());
                named_modules(&text, dag, found);
            }
        }
    }
}

fn emit(source: &str) -> String {
    let dag = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../../dag");
    let mut modules = std::collections::BTreeMap::new();
    named_modules(source, &dag, &mut modules);
    let mut sources = vec![Rc::new(SourceFile {
        path: "untagged_probe.dag".into(),
        content: source.into(),
    })];
    sources.extend(modules.into_iter().map(|(path, content)| {
        Rc::new(SourceFile {
            path: format!("dag/{path}"),
            content,
        })
    }));
    let result = compile_sources(Rc::new(sources.into()), RenderTarget::Rust);
    result
        .files
        .iter()
        .find(|file| file.path.ends_with("untagged_probe.rs"))
        .map(|file| file.content.clone())
        .unwrap_or_else(|| {
            panic!(
                "emission did not produce the specimen: {:?}",
                result
                    .diagnostics
                    .iter()
                    .map(|d| diagnostic_to_message(d.diagnostic.clone()))
                    .collect::<Vec<_>>()
            )
        })
}

#[test]
fn a_data_row_with_an_untagged_arm_refuses() {
    let emitted = emit(&format!(
        "{SOURCE}\ntype Holder {{ reply: Reply }}\n\ndata held: Holder = {{ reply: Rich {{ text: \"hi\", extra: 2 }} }}\n"
    ));
    assert!(
        emitted.contains("does not say which arm it is"),
        "{emitted}"
    );
}

#[test]
fn an_untagged_coproduct_builds_and_round_trips() {
    let emitted = emit(SOURCE);
    let root = std::env::temp_dir().join(format!("gunbc-untagged-{}", std::process::id()));
    std::fs::create_dir(&root).expect("create isolated specimen directory");
    let scratch = Scratch(root);
    std::fs::write(scratch.0.join("untagged_probe.rs"), &emitted).expect("write emitted module");
    std::fs::write(scratch.0.join("main.rs"), MAIN).expect("write harness");
    let executable = std::env::current_exe().expect("locate test executable");
    let deps = executable.parent().expect("test dependency directory");
    let mut rustc = Command::new("rustc");
    rustc
        .arg("--edition=2021")
        .arg(scratch.0.join("main.rs"))
        .arg("-L")
        .arg(format!("dependency={}", deps.display()))
        .arg("-o")
        .arg(scratch.0.join("specimen"));
    for name in ["v1_compiler", "im", "serde", "serde_json"] {
        rustc
            .arg("--extern")
            .arg(format!("{name}={}", unique_rlib(deps, name).display()));
    }
    let output = rustc.output().expect("invoke rustc on emitted specimen");
    assert!(
        output.status.success(),
        "emitted Rust refused: {}\n{emitted}",
        String::from_utf8_lossy(&output.stderr)
    );
    let run = Command::new(scratch.0.join("specimen"))
        .output()
        .expect("execute compiled specimen");
    assert!(
        run.status.success(),
        "round trip failed: {}\n{emitted}",
        String::from_utf8_lossy(&run.stderr)
    );
}
