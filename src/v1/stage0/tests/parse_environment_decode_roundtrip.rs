//! Compare the parser built into the compiler with environments read from
//! declarations at a selected revision, including the older operator schema.

mod revision;

use revision::{decode, environment_in, evaluate, OperatorRows, Tree, SYNTAX};
use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use v1_compiler::cli_run::workspace_root;
use v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment;

#[test]
fn comment_policy_belongs_to_the_revision_being_parsed() {
    use std::rc::Rc;
    use v1_compiler::v1_compiler_compile::{
        parse_revision_declarations_with_environment, SourceFile,
    };
    use v1_compiler::v1_std_core::diagnostic_to_message;

    let live = dag_parse_environment();
    let mut wire = serde_json::to_value(&*live).unwrap();
    assert!(wire
        .as_object_mut()
        .unwrap()
        .remove("source_comment_ban")
        .is_some());
    let old = decode(wire, OperatorRows::Declared).unwrap();
    let files = Rc::new(im::vector![Rc::new(SourceFile {
        path: "probe.dag".into(),
        content: "module gunbc.roadmap.probe\n// legacy\ndata x: Int = 1".into(),
    })]);
    let before = parse_revision_declarations_with_environment(files.clone(), old);
    assert!(before.diagnostics.is_empty());
    assert_eq!(before.modules.len(), 1);
    let after = parse_revision_declarations_with_environment(files, live);
    assert!(after.modules.is_empty());
    assert_eq!(after.diagnostics.len(), 1);
    assert_eq!(
        diagnostic_to_message(after.diagnostics[0].diagnostic.clone()),
        "source_comment_forbidden"
    );
}

#[test]
fn the_decoder_reproduces_the_compiled_in_environment() {
    let (decoded, _) = environment_in(&workspace_root()).unwrap();
    assert_eq!(decoded, dag_parse_environment());
}

#[test]
fn the_compiled_in_environment_is_not_empty() {
    let compiled = dag_parse_environment();
    assert!(!compiled.syntax_spec.item_forms.is_empty());
    assert!(!compiled.syntax_spec.operators.is_empty());
    assert!(!compiled.non_name_keywords.is_empty());
}

#[test]
fn the_loader_reads_the_revision_not_the_worktree() {
    let repo = Tree::fixture();
    let baseline = repo.commit("baseline environment");
    let entry = repo.root().join(SYNTAX);
    let original = fs::read_to_string(&entry).unwrap();
    let edited = original.replacen("keyword: \"fn\"", "keyword: \"zzfnzz\"", 1);
    assert_ne!(original, edited);
    fs::write(entry, edited).unwrap();

    let (loaded, _) = repo.environment_at(&baseline).unwrap();
    let forms = &loaded.syntax_spec.item_forms;
    assert!(forms.iter().any(|f| f.keyword == "fn"));
    assert!(!forms.iter().any(|f| f.keyword == "zzfnzz"));
}

const TYPES: &str = "dag/std/types.dag";

#[test]
fn the_entry_cannot_claim_data_declared_by_a_dependency() {
    let item = "std.types.kernel_type_set";
    let Err(cause) = evaluate(&workspace_root(), SYNTAX, item) else {
        panic!("{SYNTAX} was credited with a declaration from {TYPES}");
    };
    assert_eq!(
        cause,
        format!("{item} belongs to {TYPES}, expected {SYNTAX}")
    );
}

fn kernel_names(repo: &Tree, revision: &str) -> Result<BTreeSet<String>, String> {
    let tree = Tree::at(repo.root(), revision);
    let (wire, _) = evaluate(tree.root(), TYPES, "std.types.kernel_type_set")
        .map_err(|e| format!("{revision}: {e}"))?;
    serde_json::from_value::<BTreeMap<String, bool>>(wire)
        .map(|m| m.into_keys().collect())
        .map_err(|e| format!("{revision}: {e}"))
}

#[test]
fn the_kernel_guard_compares_names_not_bytes() {
    let repo = Tree::fixture();
    let baseline = repo.commit("baseline");
    let path = repo.root().join(TYPES);
    let source = fs::read_to_string(&path).unwrap();
    let variant = |label: &str, before: &str, after: &str| {
        let edited = source.replace(before, after);
        assert_ne!(source, edited, "could not produce {label}");
        fs::write(&path, edited).unwrap();
        repo.commit(label)
    };
    let body = variant(
        "body only",
        "std.optional.Absent => false",
        "std.optional.Absent => (1 == 2)",
    );
    let widened = variant(
        "new kernel",
        "\"Bytes\": true",
        "\"Bytes\": true, \"ZzProbe\": true",
    );
    let renamed = variant(
        "missing declaration",
        "kernel_type_set",
        "zz_kernel_type_set",
    );
    fs::remove_file(&path).unwrap();
    let absent = repo.commit("no types module");

    let names = kernel_names(&repo, &baseline).unwrap();
    assert_eq!(
        names,
        v1_compiler::std_types::kernel_type_set()
            .keys()
            .cloned()
            .collect()
    );
    assert_eq!(kernel_names(&repo, &body).unwrap(), names);
    let mut expected = names.clone();
    assert!(expected.insert("ZzProbe".into()));
    assert_eq!(kernel_names(&repo, &widened).unwrap(), expected);
    let missing = kernel_names(&repo, &renamed).unwrap_err();
    assert!(
        missing.contains(&renamed)
            && missing.contains("std.types.kernel_type_set is not declared by dag/std/types.dag"),
        "{missing}"
    );
    let missing = kernel_names(&repo, &absent).unwrap_err();
    assert!(
        missing.contains(&absent) && missing.contains(TYPES),
        "{missing}"
    );
}

#[test]
fn the_loader_decodes_a_pre_declaration_revision_with_historical_rows() {
    let repo = Tree::fixture();
    let spec = repo.root().join("dag/std/syntax.dag");
    let entry = repo.root().join(SYNTAX);
    let mut declaration = fs::read_to_string(&spec).unwrap();
    let mut source = fs::read_to_string(&entry).unwrap();
    // Revert both fields, both constructor arguments and their two list
    // declarations. Require every edit so this cannot silently test live rows.
    for (field, ty) in [
        ("prefix_operators", "PrefixOperatorSpec"),
        ("postfix_operators", "PostfixOperatorSpec"),
    ] {
        let member = format!("  {field}: std.types.List<{ty}>\n");
        let argument = format!("  {field}: dag_{field},\n");
        assert!(
            declaration.contains(&member) && source.contains(&argument),
            "{field}"
        );
        declaration = declaration.replacen(&member, "", 1);
        source = source.replacen(&argument, "", 1);
        let start = source.find(&format!("data dag_{field}:")).unwrap();
        let end = start + source[start..].find("\n]\n").unwrap() + 3;
        source.replace_range(start..end, "");
        fs::write(&spec, &declaration).unwrap();
        fs::write(&entry, &source).unwrap();
        if field == "prefix_operators" {
            let partial = repo.commit("only the postfix rows remain");
            let Err(error) = repo.environment_at(&partial) else {
                panic!("a partial declaration was accepted as historical");
            };
            assert!(
                error.contains("SyntaxSpec declares only one operator row field"),
                "{error}"
            );
        }
    }
    let historical = repo.commit("before operator rows were declared");
    let (loaded, _) = repo.environment_at(&historical).unwrap();
    let parsed = &loaded.syntax_spec;
    assert_eq!(
        parsed
            .prefix_operators
            .iter()
            .map(|r| (r.symbol.as_str(), r.binding_power))
            .collect::<Vec<_>>(),
        [("-", 12), ("!", 12)]
    );
    assert_eq!(
        parsed
            .postfix_operators
            .iter()
            .map(|r| (r.symbol.as_str(), r.binding_power))
            .collect::<Vec<_>>(),
        [("(", 21), ("[", 21), ("as", 13), ("{", 13)]
    );
    let live = dag_parse_environment();
    assert_eq!(parsed.operators, live.syntax_spec.operators);
    assert_eq!(parsed.item_forms, live.syntax_spec.item_forms);
}

#[test]
fn the_wire_migration_fills_only_absent_row_fields() {
    let live = dag_parse_environment();
    let mut wire = serde_json::to_value(&*live).unwrap();
    let current = decode(wire.clone(), OperatorRows::Declared).unwrap();
    assert_eq!(current, live);
    let prefix = |env: &v1_compiler::std_syntax::ParseEnvironment| {
        env.syntax_spec
            .prefix_operators
            .iter()
            .map(|r| r.binding_power)
            .collect::<Vec<_>>()
    };
    let postfix = |env: &v1_compiler::std_syntax::ParseEnvironment| {
        env.syntax_spec
            .postfix_operators
            .iter()
            .map(|r| r.binding_power)
            .collect::<Vec<_>>()
    };
    assert_eq!(prefix(&current), [18, 18]);
    assert_eq!(postfix(&current), [21, 21, 19, 18]);

    wire["syntax_spec"]
        .as_object_mut()
        .unwrap()
        .remove("prefix_operators")
        .unwrap();
    let partial = decode(wire.clone(), OperatorRows::Historical).unwrap();
    assert_eq!(prefix(&partial), [12, 12]);
    assert_eq!(postfix(&partial), postfix(&current));
    wire["syntax_spec"]
        .as_object_mut()
        .unwrap()
        .remove("postfix_operators")
        .unwrap();
    let filled = decode(wire.clone(), OperatorRows::Historical).unwrap();
    assert_eq!(prefix(&filled), [12, 12]);
    assert_eq!(postfix(&filled), [21, 21, 13, 13]);
    assert_eq!(filled.syntax_spec.operators, live.syntax_spec.operators);

    // The same bytes are a decoding error for a revision declaring both fields.
    assert!(decode(serde_json::json!({}), OperatorRows::Historical).is_err());
    let error = decode(wire, OperatorRows::Declared).unwrap_err();
    assert!(
        error.contains("prefix_operators") || error.contains("postfix_operators"),
        "{error}"
    );
}
