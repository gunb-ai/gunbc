use std::collections::{BTreeMap, BTreeSet};
use std::fs;
use std::path::{Path, PathBuf};
use std::rc::Rc;
use v1_compiler::cli_run::extract_module_path_public;
use v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment;
use v1_compiler::v1_compiler_parse::parse;
use v1_compiler::v1_compiler_tokenize::tokenize_module;
use v1_compiler::v1_std_core::{
    call_named_arg_string_optional, module_items, record_lit_named_field_value_optional,
    DeclarationMarker, Node,
};

fn parsed(path: &Path) -> Rc<Node> {
    let source =
        fs::read_to_string(path).unwrap_or_else(|error| panic!("{}: {error}", path.display()));
    let tokens = tokenize_module(source, path.display().to_string(), dag_parse_environment());
    let result = parse(tokens, Rc::default());
    result
        .module
        .clone()
        .unwrap_or_else(|| panic!("{}: {:?}", path.display(), result.error))
}

fn dag_files(dir: &Path) -> impl Iterator<Item = PathBuf> {
    fs::read_dir(dir)
        .unwrap()
        .map(|item| item.unwrap().path())
        .filter(|path| path.extension().is_some_and(|ext| ext == "dag"))
}

fn resolves(items: &im::Vector<Rc<Node>>, name: &str, test: bool) -> bool {
    let mut found = items.iter().filter(|item| item.name == name);
    let Some(item) = found.next() else {
        return false;
    };
    found.next().is_none() && (!test || item.declaration_marker == DeclarationMarker::TestMarked)
}

#[test]
fn only_a_unique_test_can_be_a_test_anchor() {
    let source = "module test.claim.example\ntest fn real() -> Bool { true }\nfn helper() -> Bool { true }\ntest data fixture: Bool = true\n";
    let tokens = tokenize_module(source.into(), "example.dag".into(), dag_parse_environment());
    let items = module_items(parse(tokens, Rc::default()).module.clone().unwrap());
    assert!(resolves(&items, "real", true));
    assert!(resolves(&items, "fixture", true));
    assert!(resolves(&items, "helper", false));
    assert!(!resolves(&items, "helper", true));
    assert!(!resolves(&items, "missing", true));
    assert!(!resolves(
        &im::vector![items[0].clone(), items[0].clone()],
        "real",
        true
    ));
}

fn check_live_plan() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).join("../../..");
    let mut cited = BTreeMap::<String, BTreeSet<(String, bool)>>::new();
    for (dir, fields) in [
        ("piece", &["produces", "checks"][..]),
        ("result", &["checks"][..]),
    ] {
        for path in dag_files(&root.join("dag/gunbc/planning").join(dir)) {
            let module = parsed(&path);
            let items = module_items(module.clone());
            let rows: Vec<_> = items
                .iter()
                .filter(|item| module.name == format!("gunbc.planning.{dir}.{}", item.name))
                .collect();
            assert_eq!(rows.len(), 1, "expected one {dir} in {}", module.name);
            let row = rows[0];
            let record = row.body.clone().unwrap();
            let list_of = |field: &str| {
                record_lit_named_field_value_optional(record.clone(), field.into(), Rc::default())
                    .unwrap()
            };
            for field in fields {
                let list = list_of(field);
                if *field == "checks" {
                    let delivers = dir == "piece" && !list_of("delivers").children.is_empty();
                    assert!(
                        delivers || !list.children.is_empty(),
                        "empty checks on {}",
                        row.name
                    );
                }
                for call in list.children.iter() {
                    if matches!(call.name.as_str(), "creates" | "owed_tests") {
                        continue;
                    }
                    let arg = |key: &str| {
                        call_named_arg_string_optional(call.clone(), key.into(), Rc::default())
                            .unwrap()
                    };
                    let home = arg("module_path");
                    let test = match call.name.as_str() {
                        "changes" | "approval" => false,
                        "seed_tests" => {
                            assert!(home.starts_with("test.claim."), "{home}");
                            true
                        }
                        "native_tests" => {
                            assert!(home.starts_with("v2.test."), "{home}");
                            true
                        }
                        other => panic!("unrecognized reference {other} in {}", row.name),
                    };
                    cited
                        .entry(home)
                        .or_default()
                        .insert((arg(if test { "anchor" } else { "decl_name" }), test));
                }
            }
        }
    }
    assert!(!cited.is_empty());
    let legacy: BTreeMap<_, _> = dag_files(&root.join("src/v1"))
        .filter_map(|path| {
            extract_module_path_public(&fs::read_to_string(&path).unwrap())
                .map(|module| (module, path))
        })
        .collect();
    for (home, refs) in cited {
        let path = legacy.get(&home).cloned().unwrap_or_else(|| {
            root.join(if home.starts_with("v2.") {
                "src"
            } else {
                "dag"
            })
            .join(home.replace('.', "/"))
            .with_extension("dag")
        });
        let module = parsed(&path);
        assert_eq!(module.name, home);
        let items = module_items(module);
        for (name, test) in refs {
            assert!(
                resolves(&items, &name, test),
                "invalid plan reference {home}::{name} (test={test})"
            );
        }
    }
}

#[test]
fn existing_plan_references_resolve_in_their_declared_modules() {
    std::thread::Builder::new()
        .stack_size(64 * 1024 * 1024)
        .spawn(check_live_plan)
        .unwrap()
        .join()
        .unwrap();
}
