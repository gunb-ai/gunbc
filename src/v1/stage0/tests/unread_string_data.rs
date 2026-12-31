#[path = "revision/git.rs"]
mod git;

use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::Path;
use std::rc::Rc;
use v1_compiler::cli_run::declaration_index::{record_from_module, ModuleDeclarationRecord};
use v1_compiler::cli_run::derived_row_roster::{acquire_dir_files, DERIVED_ROW_ROSTERS};
use v1_compiler::cli_run::{extract_module_path_public, DAG_PARSE_SWEEP_ROOTS};
use v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment;
use v1_compiler::v1_compiler_compile::{parse_revision_declarations_with_environment, SourceFile};
use v1_compiler::v1_std_core::{
    expr_literal_string_optional, field_init_node_value, module_items, DeclarationMarker, ExprData,
    Node, ParsedModuleItemKind,
};

type Identity = (String, String);

struct Module {
    record: ModuleDeclarationRecord,
    strings: BTreeMap<String, String>,
}

fn string_type(ty: &Node) -> bool {
    match ty.name.as_str() {
        "String" => true,
        "List" => ty.children.len() == 1 && string_type(&ty.children[0]),
        _ => false,
    }
}

fn string_literal_tree(node: &Rc<Node>) -> bool {
    match node.expr_data.as_ref() {
        ExprData::ExprListLit => {
            !node.children.is_empty() && node.children.iter().all(string_literal_tree)
        }
        ExprData::ExprRecordLit { .. } => {
            !node.children.is_empty()
                && node
                    .children
                    .iter()
                    .all(|field| string_literal_tree(&field_init_node_value(field.clone())))
        }
        ExprData::ExprLiteral { .. } => expr_literal_string_optional(node.clone()).is_some(),
        _ => false,
    }
}

fn observe(path: &str, content: &str) -> Module {
    let source = Rc::new(SourceFile {
        path: path.to_owned(),
        content: content.to_owned(),
    });
    let parsed = parse_revision_declarations_with_environment(
        Rc::new(vec![source].into()),
        dag_parse_environment(),
    );
    assert!(
        parsed.diagnostics.is_empty(),
        "cannot inspect {path}: {:?}",
        parsed.diagnostics
    );
    assert_eq!(parsed.modules.len(), 1, "{path}");
    let indices = Rc::new(
        parsed
            .newline_indices
            .iter()
            .map(|i| (i.file.clone(), i.clone()))
            .collect(),
    );
    let module = &parsed.modules[0];
    let record = record_from_module(module, &indices, path, &parsed.occurrence_transport);
    let items = module_items(module.clone());
    let mut strings = BTreeMap::new();
    let chars: Vec<_> = content.chars().collect();
    for (i, item) in items.iter().enumerate() {
        if item.module_item_kind != ParsedModuleItemKind::ModuleItemDataValue
            || item.declaration_marker == DeclarationMarker::TestMarked
            || !(item.type_annotation.as_deref().is_some_and(string_type)
                || item.body.as_ref().is_some_and(string_literal_tree))
        {
            continue;
        }
        let start = item.span.start as usize;
        let end = items
            .get(i + 1)
            .map_or(chars.len(), |next| next.span.start as usize);
        let source: String = chars[start..end].iter().collect();
        let mut text = source.trim_end();
        if items
            .get(i + 1)
            .is_some_and(|n| n.declaration_marker == DeclarationMarker::TestMarked)
        {
            text = text.strip_suffix("test").unwrap_or(text).trim_end();
        }
        assert!(
            strings.insert(item.name.clone(), text.to_owned()).is_none(),
            "duplicate data {} in {path}",
            item.name
        );
    }
    Module { record, strings }
}

fn visit_reads(record: &ModuleDeclarationRecord, mut visit: impl FnMut(&str, &str, &str)) {
    for (owner, word) in &record.value_occurrences {
        if record.declared.contains(word) {
            visit(&record.module_path, word, owner);
        } else {
            for import in &record.imports {
                if import.members.is_empty()
                    || import.members.iter().any(|(member, _)| member == word)
                {
                    visit(&import.target, word, owner);
                }
            }
        }
        let prefix = format!("{word}.");
        for (_, name) in record
            .referenced
            .range((owner.clone(), prefix.clone())..)
            .take_while(|(id, name)| id == owner && name.starts_with(&prefix))
        {
            if let Some((module, field)) = name.rsplit_once('.') {
                visit(module, field, owner);
            }
        }
    }
}

fn candidates(old: Option<&Module>, new: &Module) -> BTreeSet<Identity> {
    let prior = old.filter(|m| m.record.module_path == new.record.module_path);
    new.strings
        .iter()
        .filter(|(name, text)| prior.and_then(|m| m.strings.get(*name)) != Some(*text))
        .map(|(name, _)| (new.record.module_path.clone(), name.clone()))
        .collect()
}

fn unread(changed: &BTreeSet<Identity>, modules: &[Module]) -> BTreeSet<Identity> {
    let mut pending = changed.clone();
    let mut edges = BTreeMap::<Identity, BTreeSet<Identity>>::new();
    let mut reached = Vec::new();
    for m in modules {
        visit_reads(&m.record, |module, name, reader| {
            let key = (module.to_owned(), name.to_owned());
            if !changed.contains(&key) {
                return;
            }
            let owner = (m.record.module_path.clone(), reader.to_owned());
            if changed.contains(&owner) {
                edges.entry(owner).or_default().insert(key);
            } else if pending.remove(&key) {
                reached.push(key);
            }
        });
    }
    while let Some(k) = reached.pop() {
        for child in edges.remove(&k).unwrap_or_default() {
            if pending.remove(&child) {
                reached.push(child);
            }
        }
    }
    pending
}

fn lost_reads(
    old: &ModuleDeclarationRecord,
    new: Option<&ModuleDeclarationRecord>,
) -> BTreeSet<Identity> {
    let mut removed = BTreeSet::new();
    visit_reads(old, |module, name, _| {
        removed.insert((module.to_owned(), name.to_owned()));
    });
    if let Some(current) = new {
        visit_reads(current, |module, name, _| {
            removed.remove(&(module.to_owned(), name.to_owned()));
        });
    }
    removed
}

fn in_sweep_scope(path: &str) -> bool {
    path.ends_with(".dag")
        && DAG_PARSE_SWEEP_ROOTS.iter().any(|root| {
            path.strip_prefix(root)
                .is_some_and(|tail| tail.starts_with('/'))
        })
        && !path.contains("/target/")
        && !path.contains("/tests/fixtures/")
}

fn inspect_changes(root: &Path) -> Vec<(String, String)> {
    let git = |args: &[&str]| git::stdout(root, args);
    let base = git(&["merge-base", "origin/main", "HEAD"]);
    let base = base.trim();
    // Each status has one path. A rename is a deletion and an addition, so
    // either side can cross a sweep boundary independently.
    let diff = git(&[
        "diff",
        "--no-renames",
        "--name-status",
        "-z",
        base,
        "--",
        "*.dag",
    ]);
    let mut fields = diff.split_terminator('\0');
    let mut changed = BTreeSet::new();
    let mut modules = BTreeMap::new();
    let mut lost = BTreeSet::new();
    let mut deleted = BTreeSet::new();
    while let Some(status) = fields.next() {
        let path = fields.next().expect("missing path after git diff status");
        if !in_sweep_scope(path) {
            continue;
        }
        let old =
            (status != "A").then(|| observe(path, &git(&["show", &format!("{base}:{path}")])));
        if status == "D" {
            deleted.insert(path);
            lost.extend(lost_reads(&old.unwrap().record, None));
            continue;
        }
        let new = observe(path, &fs::read_to_string(root.join(path)).unwrap());
        if let Some(before) = &old {
            lost.extend(lost_reads(&before.record, Some(&new.record)));
        }
        changed.extend(candidates(old.as_ref(), &new));
        modules.insert(path.to_owned(), new);
    }
    if changed.is_empty() && lost.is_empty() {
        return Vec::new();
    }
    let files = git(&["ls-files", "-z", "--", "*.dag"]);
    let paths: Vec<_> = files
        .split_terminator('\0')
        .filter(|p| in_sweep_scope(p) && !deleted.contains(p))
        .collect();
    let lost_homes: BTreeSet<_> = lost.iter().map(|(home, _)| home.as_str()).collect();
    let read = |path: &str| fs::read_to_string(root.join(path)).unwrap();
    if !lost.is_empty() {
        for &path in &paths {
            if modules.contains_key(path) {
                continue;
            }
            let content = read(path);
            if extract_module_path_public(&content).is_some_and(|m| lost_homes.contains(m.as_str()))
            {
                modules.insert(path.to_owned(), observe(path, &content));
            }
        }
        for module in modules.values() {
            for name in module.strings.keys() {
                let id = (module.record.module_path.clone(), name.clone());
                if lost.contains(&id) {
                    changed.insert(id);
                }
            }
        }
    }
    if changed.is_empty() {
        return Vec::new();
    }
    let homes: BTreeSet<_> = changed.iter().map(|(m, _)| m.as_str()).collect();
    for &path in &paths {
        if modules.contains_key(path) {
            continue;
        }
        let content = read(path);
        if homes.iter().any(|m| content.contains(*m)) {
            modules.insert(path.to_owned(), observe(path, &content));
        }
    }
    for roster in DERIVED_ROW_ROSTERS {
        if !homes.iter().any(|m| {
            m.rsplit_once('.')
                .is_some_and(|(ns, _)| ns == roster.row_module)
        }) {
            continue;
        }
        let dir = root.join("dag").join(roster.row_dir_rel);
        let files = paths
            .iter()
            .map(|p| root.join(p))
            .filter(|p| p.parent() == Some(dir.as_path()))
            .collect();
        for file in acquire_dir_files(&dir, files)
            .unwrap()
            .into_iter()
            .filter(|f| f.is_derived())
        {
            let path = file.path().strip_prefix(root).unwrap().to_str().unwrap();
            modules.insert(path.to_owned(), observe(path, &file.read().unwrap()));
        }
    }
    let files: BTreeMap<_, _> = modules
        .iter()
        .map(|(p, m)| (m.record.module_path.clone(), p.clone()))
        .collect();
    let population: Vec<_> = modules.into_values().collect();
    unread(&changed, &population)
        .into_iter()
        .map(|(m, n)| (files[&m].clone(), n))
        .collect()
}

#[test]
fn changed_string_data_has_an_executing_reader() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let refused = std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(move || inspect_changes(&root))
        .unwrap()
        .join()
        .unwrap();
    for (path, name) in &refused {
        println!("\nunread\t{path}\t{name}");
    }
    println!("\nchecked-string-data\t{}", refused.len());
    assert!(refused.is_empty(), "unread string data: {refused:?}");
}

fn probe(base: &str, source: &str, other: &str) -> Vec<String> {
    let old = observe("lib.dag", &format!("module lib.source\n{base}\n"));
    let new = observe("lib.dag", &format!("module lib.source\n{source}\n"));
    let users = observe("use.dag", &format!("module app.users\n{other}\n"));
    let names = candidates(Some(&old), &new);
    unread(&names, &[new, users])
        .into_iter()
        .map(|k| k.1)
        .collect()
}

#[test]
fn arbitrary_names_multiline_values_and_nested_text_are_checked() {
    let rows = r#"
    data account: String =
        "the rule"
    data timeline: List<String> = ["before", "after"]
    type Entry { label: String }
    data entries: List<Entry> = [Entry { label: "the rule" }]
    data empty: List<List<String>> = []
    test data sample: String = "input"
    data amount: Int = 42
    "#;
    assert_eq!(
        probe("", rows, ""),
        ["account", "empty", "entries", "timeline"]
    );
}

#[test]
fn an_import_a_binder_a_label_or_a_quoted_name_is_not_a_read() {
    let rows = r#"
    data reason: String = "the rule"
    fn echo(reason: String) -> String { reason }
    fn label() -> String { echo(reason: "reason") }
    "#;
    let unused = "import lib.source { reason }\nfn echo() -> String { \"lib.source.reason\" }";
    assert_eq!(probe("", rows, unused), ["reason"]);
    assert_eq!(
        probe(
            "",
            rows,
            "data reason: String = \"other\"\nfn f() -> String { reason }"
        ),
        ["reason"]
    );
}

#[test]
fn reads_can_be_local_imported_qualified_or_through_another_value() {
    let one = "data display_note: String = \"no stored email\"";
    for reader in [
        "import lib.source { display_note }\nfn f() -> String { display_note }",
        "fn f() -> String { lib.source.display_note }",
    ] {
        assert!(probe("", one, reader).is_empty());
    }
    let chain = format!("{one}\ndata relay: String = display_note");
    assert_eq!(probe("", &chain, ""), ["display_note", "relay"]);
    assert!(probe("", &format!("{chain}\nfn show() -> String {{ relay }}"), "").is_empty());
    assert_eq!(
        probe("", "data x: String = y\ndata y: String = x", ""),
        ["x", "y"]
    );
}

#[test]
fn a_change_to_the_value_is_checked_and_an_adjacent_edit_is_not() {
    let row = "data a: String = \"old\"";
    assert!(probe(
        row,
        &format!("{row}\ntest fn control() -> Bool {{ true }}"),
        ""
    )
    .is_empty());
    assert_eq!(probe(row, "data a: String = \"new\"", ""), ["a"]);
    assert_eq!(probe(row, "data b: String = \"old\"", ""), ["b"]);
}

#[test]
fn removing_the_last_reader_reopens_the_check_even_if_the_data_is_unchanged() {
    let source = "module app.reader\nimport lib.source { label }\n";
    let old = observe(
        "reader.dag",
        &format!("{source}fn show() -> String {{ label }}"),
    );
    let empty = observe("reader.dag", source);
    let name = ("lib.source".to_owned(), "label".to_owned());
    assert!(lost_reads(&old.record, Some(&empty.record)).contains(&name));
    assert!(lost_reads(&old.record, None).contains(&name));
    assert!(lost_reads(&old.record, Some(&old.record)).is_empty());
}

#[test]
fn moving_the_last_reader_across_the_sweep_boundary_reopens_the_check() {
    let repo = git::Tree::repository();
    let root = repo.root();
    fs::create_dir_all(root.join("dag/tests/fixtures")).unwrap();
    let home = "dag/lib.dag";
    fs::write(
        root.join(home),
        "module lib.source\ndata label: String = \"old\"\n",
    )
    .unwrap();
    let reader = root.join("dag/test/fixture/unit_variant_binding/reader with spaces.dag");
    fs::create_dir_all(reader.parent().unwrap()).unwrap();
    let excluded = root.join("dag/tests/fixtures/reader.dag");
    fs::write(
        &reader,
        "module app.reader\nfn show() -> String { lib.source.label }\n",
    )
    .unwrap();
    let base = repo.commit("a data item and its only reader");
    git::stdout(root, &["update-ref", "refs/remotes/origin/main", &base]);

    fs::rename(&reader, &excluded).unwrap();
    // The index still lists the removed path until the change is staged.
    let expected = [(home.to_owned(), "label".to_owned())];
    assert_eq!(inspect_changes(root), expected);
    repo.commit("move the reader out of scope");
    assert_eq!(inspect_changes(root), expected);

    fs::rename(excluded, reader).unwrap();
    fs::write(
        root.join(home),
        "module lib.source\ndata label: String = \"new\"\n",
    )
    .unwrap();
    repo.commit("the restored reader consumes the change");
    assert!(inspect_changes(root).is_empty());
}
