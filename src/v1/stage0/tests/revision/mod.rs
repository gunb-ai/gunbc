//! Revision fixtures exercise the same resolver and interpreter as a named run.
//! Only the Git snapshot and the historical wire format are specific to these tests.

mod git;

pub use git::Tree;
use serde_json::{json, Value};
use std::collections::BTreeSet;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::rc::Rc;
use v1_compiler::cli_run::{
    make_eval_context, resolve_entry_graph_demand_acquired, value_to_wire_json, workspace_root,
};
use v1_compiler::std_syntax::ParseEnvironment;
use v1_compiler::v1_interpreter::{
    eval_declaration_expr, with_active_context, Env, ExecutionMode, InterpContext,
};
use v1_compiler::v1_std_core::Connective;

pub const SYNTAX: &str = "dag/extdeps/languages/dag/syntax.dag";

impl Tree {
    // A module can move between files. Let the resolver discover its path
    // in this revision after extracting the complete dag/ directory.
    fn extract(&self, repo: &Path, revision: &str) {
        let tar = self.root().join("dag.tar");
        git::stdout(
            repo,
            &[
                "archive",
                "--format=tar",
                "-o",
                tar.to_str().unwrap(),
                revision,
                "dag",
            ],
        );
        let status = Command::new("tar")
            .current_dir(self.root())
            .args(["-xf", "dag.tar"])
            .status()
            .expect("extract revision");
        assert!(
            status.success(),
            "extracting dag/ at {revision} failed: {status}"
        );
        fs::remove_file(tar).unwrap();
    }

    pub fn fixture() -> Self {
        let repo = Self::repository();
        repo.extract(&workspace_root(), "HEAD");
        repo
    }

    // The resolver requires workspace-relative paths. Only the extracted
    // source files go under target/. The fixture repository stays separate.
    pub fn at(repo: &Path, revision: &str) -> Self {
        let snapshot = Self::new_in(&workspace_root().join("target"));
        snapshot.extract(repo, revision);
        snapshot
    }

    pub fn environment_at(
        &self,
        revision: &str,
    ) -> Result<(Rc<ParseEnvironment>, BTreeSet<PathBuf>), String> {
        let tree = Self::at(self.root(), revision);
        let (environment, ctx) =
            environment_in(tree.root()).map_err(|e| format!("{revision}: {e}"))?;
        let workspace = workspace_root();
        let mut sources = BTreeSet::new();
        for file in ctx.source_indices.keys() {
            let path = workspace.join(file);
            let relative = path.strip_prefix(tree.root()).map_err(|_| {
                format!("{revision} resolved a source outside its snapshot: {file}")
            })?;
            sources.insert(relative.to_owned());
        }
        Ok((environment, sources))
    }
}

pub fn evaluate(root: &Path, entry: &str, item: &str) -> Result<(Value, InterpContext), String> {
    let path = root.join(entry);
    let roots = [root.join("dag").display().to_string()];
    // The tests also inspect dependencies outside the one data item's demand.
    let (graph, indices) =
        resolve_entry_graph_demand_acquired(&roots, &path.display().to_string())?;
    let ctx = make_eval_context(&graph, indices, ExecutionMode::Hermetic);
    let node = ctx
        .lookup_fn_node(item)
        .ok_or_else(|| format!("{item} is not declared by {entry}"))?;
    if workspace_root().join(&node.span.file) != path {
        return Err(format!(
            "{item} belongs to {}, expected {entry}",
            node.span.file
        ));
    }
    use v1_compiler::v1_compiler_infer_items::{item_kind, ItemKind};
    let Some(body) = node
        .body
        .as_ref()
        .filter(|_| item_kind(node.clone()) == ItemKind::DataItem)
    else {
        return Err(format!("{item} is not data"));
    };
    let value = with_active_context(&ctx, || eval_declaration_expr(body, &Env::empty(), &ctx))
        .map_err(|e| e.to_string())?;
    Ok((
        value_to_wire_json(&value, &ctx).map_err(|e| e.to_string())?,
        ctx,
    ))
}

pub fn environment_in(root: &Path) -> Result<(Rc<ParseEnvironment>, InterpContext), String> {
    let (wire, ctx) = evaluate(
        root,
        SYNTAX,
        "extdeps.languages.dag.syntax.dag_parse_environment",
    )?;
    // Missing bytes alone cannot authorize historical binding powers. Ask the
    // declaration from the very same revision that supplied the value.
    let module = ctx
        .typed_module_for_authored_path("std.syntax")
        .ok_or("missing std.syntax")?;
    let spec = module
        .module
        .children
        .iter()
        .find(|node| {
            node.name == "SyntaxSpec"
                && node.body.is_none()
                && matches!(node.connective, Connective::Conj)
        })
        .ok_or("missing std.syntax.SyntaxSpec")?;
    let declares = |name: &str| spec.children.iter().any(|f| f.name == name);
    let rows = match (declares("prefix_operators"), declares("postfix_operators")) {
        (true, true) => OperatorRows::Declared,
        (false, false) => OperatorRows::Historical,
        _ => return Err("SyntaxSpec declares only one operator row field".into()),
    };
    Ok((decode(wire, rows)?, ctx))
}

pub enum OperatorRows {
    Declared,
    Historical,
}

pub fn decode(mut wire: Value, rows: OperatorRows) -> Result<Rc<ParseEnvironment>, String> {
    if let OperatorRows::Historical = rows {
        let spec = wire
            .get_mut("syntax_spec")
            .and_then(Value::as_object_mut)
            .ok_or("missing syntax_spec")?;
        let row = |symbol: &str, power: i64| json!({ "symbol": symbol, "binding_power": power });
        spec.entry("prefix_operators")
            .or_insert_with(|| json!([row("-", 12), row("!", 12)]));
        spec.entry("postfix_operators")
            .or_insert_with(|| json!([row("(", 21), row("[", 21), row("as", 13), row("{", 13)]));
    }
    serde_json::from_value(wire)
        .map(Rc::new)
        .map_err(|e| e.to_string())
}
