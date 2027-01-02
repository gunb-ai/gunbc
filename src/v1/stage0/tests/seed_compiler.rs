//! Direct checks on the seed's Rust-only surfaces. The corresponding claim
//! selects one test by its exact name and requires one passing result.
use im::HashMap;
use std::rc::Rc;
use v1_compiler::cli_run::workspace_root;
use v1_compiler::v1_std_core::{self as core, diagnostic_to_message, NewlineIndex, Node};

fn leaf(name: &str) -> Rc<Node> {
    use v1_compiler::std_occurrence_identity::NodeOccurrenceIdentity::OccurrenceSynthetic;
    core::leaf_node_with_span(Rc::new(OccurrenceSynthetic), name.into(), core::no_span())
}

fn parse(file: &str, text: &str) -> (Rc<Node>, Rc<HashMap<String, Rc<NewlineIndex>>>) {
    let env = v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment();
    let tokens = v1_compiler::v1_compiler_tokenize::tokenize_module(text.into(), file.into(), env);
    let index = core::build_newline_index(file.into(), text.into());
    let indices = Rc::new(HashMap::unit(file.to_string(), index));
    let parsed = v1_compiler::v1_compiler_parse::parse(tokens, indices.clone());
    if let Some(e) = &parsed.error {
        panic!("{file}: {}", diagnostic_to_message(e.diagnostic.clone()));
    }
    (
        parsed.module.clone().expect("missing parsed module"),
        indices,
    )
}

fn sources(
    files: &[(&str, &str)],
) -> Rc<im::Vector<Rc<v1_compiler::v1_compiler_compile::SourceFile>>> {
    let inputs = files
        .iter()
        .map(|&(path, text)| {
            Rc::new(v1_compiler::v1_compiler_compile::SourceFile {
                path: path.into(),
                content: text.into(),
            })
        })
        .collect();
    let roots = ["src/v1", "dag"].map(|p| workspace_root().join(p).display().to_string());
    Rc::new(
        v1_compiler::cli_run::resolve_seeded_compile_closure(inputs, &roots)
            .unwrap()
            .into(),
    )
}

fn diagnostics(files: &[(&str, &str)]) -> Vec<Rc<core::CompilerDiagnostic>> {
    let result = v1_compiler::v1_compiler_compile::compile_sources(
        sources(files),
        v1_compiler::v1_compiler_artifact::RenderTarget::Rust,
    );
    result
        .diagnostics
        .iter()
        .map(|e| e.diagnostic.clone())
        .collect()
}

// Keep the 1,500-function input outside the seed roots and exercise it here.
const NON_ASCII_PERF: &str = "fixtures/non_ascii_perf.dag";

#[test]
fn parse_syntax() {
    use core::{InferredNode, TokenShape::*};
    use v1_compiler::v1_compiler_tokenize::{tokenize, tokenize_module};
    let env = v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment();
    let lex = |text: &str| tokenize(text.into(), "test.dag".into(), env.clone());
    assert!(!lex("").is_empty());
    assert!(lex("module fn type import data").len() >= 5);
    assert!(lex("== -> => !=").len() >= 4);
    assert!(lex("items |> count")
        .iter()
        .any(|t| matches!(t.shape, ShPipeArrow)));
    assert!(lex("x ?? y")
        .iter()
        .any(|t| matches!(t.shape, ShNullCoalesce)));
    let tokens = lex("fn add(a: Int) -> Int { a }");
    assert!(tokens
        .iter()
        .any(|t| matches!(t.shape, ShKeyword) && t.text == "fn"));
    assert!(tokens.iter().any(|t| matches!(t.shape, ShIdent)));

    let read = |s: &str| parse("test.dag", s).0;
    assert_eq!(read("module test").name, "test");
    for item in [
        "fn foo() -> List<Int> {\n  fold(enumerate([1, 2, 3]), [], fn(acc, pair) {\n    if first(pair) < 2 {\n      acc\n    } else {\n      acc\n    }\n  })\n}",
        "fn foo(items: List<Int>) -> Int {\n  items |> count\n}",
        "fn foo(x: Int) -> Int {\n  if x > 0 {\n    let y = x + 1\n    return y\n  }\n  x\n}",
        "fn foo(ch: String) -> String {\n  match lookup(table, key: ch) {\n    Some { value: kind } => kind\n    None => Unknown { char: ch }\n  }\n}",
        "fn drop_last(stack: List<Int>) -> List<Int> {\n  let len = count(stack)\n  fold(enumerate(stack), [], fn(result, pair) {\n    if first(pair) < len - 1 {\n      append(result, items: last(pair))\n    } else {\n      result\n    }\n  })\n}",
        "fn foo(item: String) -> List<String> {\n  match item {\n    TypeDef { body: body } => {\n      match body {\n        Sum { variants: vs } => []\n        _ => []\n      }\n    }\n    _ => []\n  }\n}",
        "fn foo(item: String) -> String {\n  match item {\n    TypeDef { name: name, body: body } =>\n      let x = name\n      x + body\n\n    FuncDef { name: name, params: params } =>\n      let y = name\n      y\n  }\n}",
        "fn foo(item: String) -> String {\n  match item {\n    FnDef { name: name } =>\n      let ret_result = resolve_type(expr: name)\n      ret_result\n\n    FuncDef { name: name, params: params, uses: uses } =>\n      name\n  }\n}",
        "fn identity<T>(x: T) -> T {\n  x\n}",
        "fn fold_stack<T, B>(stack: List<T>, init: B, f: fn(B, T) -> B) -> B {\n  init\n}",
        "type Color = Red | Green\nfn is_red(c: Color) -> Bool =\n  match c {\n    Red => true\n    Green => false\n  }\nfn code_point(c: Int) -> Int = c + 0\n",
        "fn add(x: Int, y: Int) -> Int { x + y }\n",
        "fn choose(flag: Bool) -> Int {\n  if Present { 1 } else { 2 }\n}",
        "fn choose(flag: Bool) -> Int {\n  if flag == Present { 1 } else { 2 }\n}",
        "type Foo { x: Int }\ntype Bar = Foo\nfn identity(x: Int) -> Int { x }",
        "fn transform(items: List<Int>) -> List<Int> {\n  fold(items, [], fn(acc, item) {\n    append(acc, items: item)\n  })\n}",
        "fn transform(items: List<Int>) -> List<Int> {\n  fold(init: [], f: fn(acc, item) {\n    append(acc, items: item)\n  })\n}",
    ] {
        assert!(!read(&format!("module test\n{item}")).children.is_empty(), "{item}");
    }
    let field = |word: &str| format!("module test\ntype Rec {{ {word}: String }}");
    for word in "type fn func module import service resource data interface pipeline pattern profile let return match if else for in where with capability operation input output idempotent readonly hermetic".split_whitespace() {
        read(&field(word));
    }
    for word in ["true", "false", "none", "null", "acquire", "release"] {
        let text = field(word);
        let tokens = tokenize_module(text.clone(), "test.dag".into(), env.clone());
        let index = core::build_newline_index("test.dag".into(), text);
        let result = v1_compiler::v1_compiler_parse::parse(
            tokens,
            Rc::new(HashMap::unit("test.dag".into(), index)),
        );
        assert!(result.error.is_some(), "{word}");
    }

    let source = "module my.test.module\nimport std.types { String }\ntype Widget = ResultType\nfn make_widget() -> Widget { Widget }\nservice weather.api {}\ntype Pair<KeyT, ValueU> = Map<KeyT, ValueU>\n";
    let module = read(source);
    assert_eq!(module.params.len(), 1);
    assert_ne!(module.ident.unwrap(), 0);
    assert_ne!(module.params[0].ident.unwrap(), 0);
    assert_eq!(module.children.len(), 4);
    let offset = |needle: &str| source.find(needle).unwrap() as i64;
    for (item, (prefix, name)) in module.children.iter().zip([
        ("type Widget", "Widget"),
        ("fn make_widget", "make_widget"),
        ("service weather.api", "weather.api"),
        ("type Pair", "Pair"),
    ]) {
        assert_eq!(item.span.start, offset(prefix));
        assert_eq!(item.ident_span.as_ref().unwrap().start, offset(name));
    }
    let InferredNode::Resolved { node } = &**module.children[0].inferred.as_ref().unwrap() else {
        panic!("missing alias target")
    };
    let param = &module.children[3].params;
    assert_eq!(param.len(), 2);
    for (n, expected) in [
        (node, "ResultType"),
        (&param[0].children[0], "KeyT"),
        (&param[1].children[0], "ValueU"),
    ] {
        let span = n.ident_span.as_ref().unwrap();
        assert_eq!(span.start, offset(expected));
        assert_eq!(&source[span.start as usize..span.end as usize], expected);
    }

    // Cover the standalone fixtures as well as the seed and Gist closure inputs.
    for file in [
        NON_ASCII_PERF,
        "fixtures/whole_tree_wiring_enum/common.dag",
        "fixtures/whole_tree_wiring_enum/mod_a.dag",
        "fixtures/whole_tree_wiring_enum/mod_b.dag",
        "dag/std/stack.dag",
        "src/v1/00_core.dag",
        "src/v1/01_tokenize.dag",
        "src/v1/02_parse.dag",
        "src/v1/03_resolve.dag",
        "src/v1/04_infer.dag",
        "src/v1/05_emit.dag",
        "src/v1/compile.dag",
        "src/v1/artifact.dag",
        "src/v1/complexity.dag",
        "src/v1/ownership.dag",
        "dag/std/behavioral.dag",
        "dag/std/primitives.dag",
        "dag/std/types.dag",
        "dag/std/error_primitives.dag",
        "dag/std/resources.dag",
        "dag/extdeps/cloud/cloud.dag",
        "dag/extdeps/cloud/gcp/errors.dag",
        "dag/extdeps/cloud/gcp/gcp.dag",
        "dag/extdeps/cloud/gcp/secret_manager.dag",
        "dag/extdeps/github/errors.dag",
        "dag/extdeps/github/github.dag",
        "dag/extdeps/github/auth.dag",
        "dag/extdeps/github/gists.dag",
        "dag/extdeps/git.dag",
        "dag/gunbc/auth/credentials.dag",
    ] {
        parse(
            file,
            &std::fs::read_to_string(workspace_root().join(file)).unwrap(),
        );
    }
}

// Pin the lexer and line index independently. CRLF and empty input
// intentionally refuse in both frontend readers.
#[cfg(feature = "text_lookup_work_counter")]
#[test]
fn source_chars() {
    use v1_compiler::v1_compiler_compile::{parse_frontend_files, SourceFile};
    use v1_compiler::v1_rt::{reset_host_text_chars_conversions, take_host_text_chars_conversions};
    let fixtures = [
        (
            "sc_multiline.dag",
            "module sc_multiline\n\nfn one() -> Int { 1 }\n\nfn two() -> Int { 2 }\n\nfn three() -> Int { 3 }\n",
            true,
            "6971944d5ffc4ed976fcb0dfc0e801d76552b9606b4e2eda30e99e15adc03ca5",
            "4efb9f726c93a7262c39c1bde04120b93a4b671e6cba1c3f754494a2884b25e0",
        ),
        (
            "sc_crlf.dag",
            "module sc_crlf\r\n\r\nfn four() -> Int { 4 }\r\n\r\nfn five() -> Int { 5 }\r\n",
            false,
            "f715de0f31b1b182505522ae340bf2adaee9be434be888399792293d9b852930",
            "79899d8b38104b1ea2e2b7076b9108507440eec802ad5b1598e779e7acd37b63",
        ),
        (
            "sc_non_ascii.dag",
            "module sc_non_ascii\n\ndata note: String = \"\u{1f7e1} section \u{00df} \u{65e5}\u{672c}\u{8a9e}\"\n\nfn six() -> Int { 6 }\n",
            true,
            "f759389d4541aad29a2bee56367623be1767093007a3d163af47555499e56546",
            "2765cd38f3fcdaf42cbb8662e2eb3dda9c2816a0585488acc6262d83bcbd74bb",
        ),
        ("sc_empty.dag", "", false, "7d3514590746b4ea07302b5ccb207ead8ec3e1a751ced21d9840b85532b257e2", "fe391189809423be745391f1f1e42fb5486c4b2994a2a3e0cff4beedb8d7a4cb"),
        (
            "sc_trailing_newline.dag",
            "module sc_trailing_newline\n\nfn seven() -> Int { 7 }\n\n\n",
            true,
            "ecbc54f838832c04afb864902988221559031509bb5617f6bd7f3e026979c94d",
            "67ec2e5dc6c31f7822544a5b5195a4e2646cdde70928fae758a7df98583d3bdf",
        ),
    ];
    let digest = |rows: Vec<String>| {
        use sha2::{Digest, Sha256};
        let mut h = Sha256::new();
        for row in rows {
            h.update(row.as_bytes());
            h.update([0u8]);
        }
        hex::encode(h.finalize())
    };
    let files = fixtures
        .iter()
        .map(|&(file, text, _, _, _)| {
            Rc::new(SourceFile {
                path: file.into(),
                content: text.into(),
            })
        })
        .collect();
    reset_host_text_chars_conversions();
    core::build_newline_index("control".into(), "value".into());
    assert_eq!(take_host_text_chars_conversions(), 1);
    let parsed = parse_frontend_files(
        Rc::new(files),
        core::empty_intern_table(),
        v1_compiler::std_occurrence_identity::occurrence_id_allocator_initial(),
    );
    assert_eq!(take_host_text_chars_conversions(), fixtures.len() as u64);
    assert_eq!(parsed.newline_indices.len(), fixtures.len());
    for (i, (file, text, valid, tokens, index)) in fixtures.into_iter().enumerate() {
        let artifact = v1_compiler::v1_compiler_tokenize::tokenize_artifact(
            text.into(),
            file.into(),
            v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment(),
        );
        let rows = artifact
            .tokens
            .iter()
            .map(|t| {
                format!(
                    "{:?}\t{}\t{}\t{}\t{:?}",
                    t.text, t.span.file, t.span.start, t.span.end, t.shape
                )
            })
            .collect();
        assert_eq!(digest(rows), tokens, "{file}");
        let line = &parsed.newline_indices[i];
        let direct = core::build_newline_index(file.into(), text.into());
        assert_eq!(line.offsets, direct.offsets);
        assert_eq!(line.char_codes, direct.char_codes);
        assert_eq!(line.char_codes, artifact.source_chars);
        assert_eq!(
            digest(vec![
                format!("file\t{}", line.file),
                format!("offsets\t{:?}", line.offsets),
                format!("char_codes\t{:?}", line.char_codes),
            ]),
            index,
            "{file}"
        );
        let entry = &parsed.parse_results[i];
        assert_eq!(
            entry.error.is_none() && entry.module.is_some(),
            valid,
            "{file}"
        );
        reset_host_text_chars_conversions();
        let checked = v1_compiler::module_path_index::parse_dag_content_checked(text, file);
        assert_eq!(take_host_text_chars_conversions(), 1, "{file}");
        assert_eq!(checked.is_ok(), valid, "{file}");
    }
}

#[cfg(feature = "text_lookup_work_counter")]
#[test]
fn lookup_work() {
    use v1_compiler::v1_compiler_tokenize::{
        scan_token, source_code_point, source_len, SourceRef, TokPos,
    };
    use v1_compiler::v1_rt::{reset_text_lookup_chars_walked, take_text_lookup_chars_walked};
    let text = std::fs::read_to_string(workspace_root().join("src/v1/02_parse.dag")).unwrap();
    let source = Rc::new(SourceRef {
        file: "lookup.dag".into(),
        source_chars: Rc::new(text.chars().map(|c| c as i64).collect()),
    });
    for pos in [0, source_len(source.clone()) - 1] {
        reset_text_lookup_chars_walked();
        for _ in 0..1000 {
            source_code_point(source.clone(), pos);
        }
        assert_eq!(take_text_lookup_chars_walked(), 1000);
    }
    // A punctuation lookup reads one lookahead and one indexed scalar, even
    // after a long non-ASCII prefix. Include an unknown scalar on the same path.
    let env = v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment();
    for pad in [1, 4096] {
        for ch in [';', '(', '§'] {
            let text = format!("{}{ch} ", "界".repeat(pad));
            let input = Rc::new(SourceRef {
                file: "lookup.dag".into(),
                source_chars: Rc::new(text.chars().map(|c| c as i64).collect()),
            });
            let pos = Rc::new(TokPos {
                pos: pad as i64,
                interp_depth: Rc::new(im::Vector::new()),
            });
            reset_text_lookup_chars_walked();
            let result = scan_token(input, pos, ch as i64, env.clone());
            assert_eq!(take_text_lookup_chars_walked(), 2);
            assert_eq!(result.token.text, ch.to_string());
            assert_eq!(result.token.span.start, pad as i64);
            assert_eq!(result.token.span.end, pad as i64 + 1);
        }
    }
    let check = |text: String, starts: Vec<i64>, repeats: u64| {
        assert!(!text.is_ascii());
        let index = core::build_newline_index("lookup.dag".into(), text);
        for start in starts {
            let span = Rc::new(core::SourceSpan {
                file: index.file.clone(),
                start,
                end: start + 4,
            });
            reset_text_lookup_chars_walked();
            for _ in 0..repeats {
                core::source_text_at(index.clone(), span.clone());
            }
            assert_eq!(take_text_lookup_chars_walked(), repeats * 4);
        }
    };
    let text = std::fs::read_to_string(workspace_root().join(NON_ASCII_PERF)).unwrap();
    let tail = text.chars().count() as i64 - 4;
    check(text, vec![0, tail], 200);
    for pad in [32, 320] {
        let mut text = String::new();
        let mut starts = Vec::new();
        for n in 0..8 {
            text.push_str(&"§".repeat(pad));
            starts.push(text.chars().count() as i64);
            text.push_str(&format!("fn_{n}: Int = 0\n"));
        }
        check(text, starts, 50);
    }
}

// Wall time varies with host load. Separating it from the work counters lets
// the two measurements disagree without hiding either one.
#[test]
#[ignore = "manual parser timing control"]
fn parser_timing() {
    use std::time::Instant;
    use v1_compiler::v1_compiler_tokenize::{tokenize, tokenize_module};
    let read = |path: &str| std::fs::read_to_string(workspace_root().join(path)).unwrap();
    let env = v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment();
    let lex = |text: &str| {
        let start = Instant::now();
        let _tokens = tokenize(text.into(), "test.dag".into(), env.clone());
        start.elapsed().as_secs_f64()
    };
    let unicode = read(NON_ASCII_PERF);
    assert!(!unicode.is_ascii());
    let ascii = unicode
        .chars()
        .map(|c| if c.is_ascii() { c } else { '-' })
        .collect::<String>();
    let a = lex(&ascii);
    let b = lex(&unicode);
    assert!(
        b < 2.0 && b < 3.0 * a.max(0.001),
        "unicode {b}s, ASCII {a}s"
    );
    let sample = |text: &str| {
        lex(text);
        let mut samples = [0.; 5].map(|_| lex(text));
        samples.sort_by(f64::total_cmp);
        let input = tokenize_module(text.into(), "test.dag".into(), env.clone());
        let count = input.tokens.len();
        let start = Instant::now();
        let _parsed = v1_compiler::v1_compiler_parse::parse(input, Rc::new(HashMap::new()));
        (samples[2], start.elapsed().as_secs_f64(), count)
    };
    let small = read("src/v1/ownership.dag");
    let large = read("src/v1/02_parse.dag");
    let (lex_small, parse_small, n) = sample(&small);
    let (lex_large, parse_large, m) = sample(&large);
    let bytes = large.len() as f64 / small.len() as f64;
    let tokens = m as f64 / n as f64;
    let lex_ratio = lex_large / lex_small.max(0.001);
    let parse_ratio = parse_large / parse_small.max(0.001);
    println!(
        "bytes {bytes:.2}x, tokenize {lex_ratio:.2}x, tokens {tokens:.2}x, parse {parse_ratio:.2}x"
    );
    assert!(
        lex_ratio < 3.2 * bytes,
        "tokenization grew {lex_ratio:.2}x for {bytes:.2}x input"
    );
    assert!(
        parse_ratio < 2.0 * tokens,
        "parsing grew {parse_ratio:.2}x for {tokens:.2}x tokens"
    );
}

#[test]
fn fingerprint() {
    use core::Connective::*;
    use v1_compiler::v1_compiler_dag_collect_support::{
        dag_collect_fp_memo_reset, dag_node_bag_hash as bag, dag_node_seq_hash as seq,
        dag_node_surface_fingerprint as fingerprint, dag_node_surface_leaf_mix as shallow,
    };
    use v1_compiler::v1_rt::atom_identity_hash;
    let hashes = |s: &str| {
        Rc::new(
            s.chars()
                .map(|c| atom_identity_hash(c.to_string()))
                .collect(),
        )
    };
    assert_eq!(bag(hashes("abc")), bag(hashes("cba")));
    assert_ne!(seq(hashes("abc")), seq(hashes("cba")));
    assert_ne!(bag(hashes("abc")), bag(hashes("abd")));
    assert_ne!(seq(hashes("abc")), seq(hashes("abd")));
    assert_ne!(bag(hashes("")), seq(hashes("")));

    dag_collect_fp_memo_reset();
    let tree = |connective, children: Vec<_>, params: Vec<_>| {
        Rc::new(Node {
            connective,
            children: Rc::new(children.into()),
            params: Rc::new(params.into()),
            ..(*leaf("root")).clone()
        })
    };
    let xy = vec![leaf("x"), leaf("y")];
    let yx = vec![xy[1].clone(), xy[0].clone()];
    for kind in [Conj, Disj, Arrow] {
        let a = tree(kind, xy.clone(), vec![]);
        let b = tree(kind, yx.clone(), vec![]);
        assert_eq!(fingerprint(a) == fingerprint(b), kind != Arrow, "{kind:?}");
    }
    assert_ne!(
        fingerprint(tree(Arrow, vec![], xy)),
        fingerprint(tree(Arrow, vec![], yx))
    );
    for parent in [Conj, NoConnective] {
        let wrap = |kind| tree(parent, vec![tree(kind, vec![], vec![])], vec![]);
        let (a, b) = (wrap(Conj), wrap(Disj));
        assert_eq!(shallow(a.clone()), shallow(b.clone()));
        assert_ne!(fingerprint(a), fingerprint(b));
    }
}

#[test]
fn rest_effects() {
    use std::collections::{BTreeMap, BTreeSet};
    use v1_compiler::extdeps_uri_path::{parse_path_template, PathTemplateParseResult};
    use v1_compiler::std_effects::{
        derive_op_effect, generate_idempotency_obligations, is_idempotent_effect,
        DeriveOpEffectResult, EffectShape, HttpMethod,
    };
    let mut seen = BTreeSet::new();
    let mut effects = BTreeMap::new();
    for file in [
        "github/pulls",
        "github/issues",
        "github/gists",
        "llm/anthropic_rest",
        "llm/openai_rest",
        "cloud/gcp/iam",
        "cloud/gcp/secret_manager",
        "cloud/gcp/sts",
        "cloud/gcp/gcp",
    ] {
        let path = workspace_root().join(format!("dag/extdeps/{file}.dag"));
        let (module, indices) = parse(file, &std::fs::read_to_string(path).unwrap());
        for svc in module.children.iter() {
            for op in svc.children.iter() {
                let Some(rest) = &op.transport else { continue };
                if !core::is_rest_transport(rest.clone(), indices.clone()) {
                    continue;
                }
                let name = format!("{}.{}", svc.name, op.name);
                let method = core::transport_method(rest.clone(), indices.clone()).unwrap();
                let spelling = &core::field_access_spine(method, indices.clone())
                    .unwrap()
                    .dotted;
                let path = core::find_property_string(
                    rest.properties.clone(),
                    core::transport_path_template_key(),
                    indices.clone(),
                )
                .unwrap_or_else(|| panic!("missing path for {name}"));
                assert!(
                    seen.insert((name.clone(), spelling.clone(), path.clone())),
                    "duplicate {name}"
                );
                let verb = spelling
                    .strip_prefix("extdeps.ietf.http_semantics.")
                    .unwrap_or(spelling);
                let method: HttpMethod =
                    serde_json::from_value(serde_json::json!({"_variant":verb}))
                        .unwrap_or_else(|e| panic!("{name} {spelling}: {e}"));
                let PathTemplateParseResult::ParsedPathTemplate { template } =
                    &*parse_path_template(path.clone())
                else {
                    panic!("{name}: {path}")
                };
                let DeriveOpEffectResult::DerivedEffect { effect } =
                    &*derive_op_effect(op.name.clone(), method, template.clone())
                else {
                    panic!("effect of {name}")
                };
                if name == "github.Issues.CreateComment" {
                    assert!(path.contains("/issues/{issue_number}"));
                    assert!(matches!(&*effect.shape, EffectShape::CreateEffect { .. }));
                }
                assert!(
                    effects.insert(name.clone(), effect.clone()).is_none(),
                    "ambiguous {name}"
                );
            }
        }
    }
    for name in [
        "github.Pulls.List",
        "github.Pulls.Get",
        "github.Pulls.Diff",
        "github.Pulls.ListReviews",
        "github.Pulls.CreateReview",
        "github.Pulls.ListComments",
        "github.Issues.CreateComment",
        "github.Gist.Create",
        "llm.Anthropic.Messages",
        "llm.OpenAI.ChatCompletion",
        "llm.OpenAI.Responses",
        "gcp.IAM.GenerateAccessToken",
        "gcp.SecretManager.AccessVersion",
        "gcp.SecretManager.AddVersion",
        "oauth2.Google.Refresh",
        "gcp.STS.Exchange",
    ] {
        assert!(effects.contains_key(name), "absent {name}");
    }
    let obligations =
        generate_idempotency_obligations(Rc::new(effects.values().cloned().collect()));
    let idempotent = effects
        .values()
        .filter(|d| is_idempotent_effect(d.shape.clone()));
    assert_eq!(obligations.len(), idempotent.clone().count());
    for d in idempotent {
        assert!(
            obligations
                .iter()
                .any(|o| o.operation_name == d.operation_name && o.effect_shape == d.shape),
            "{}",
            d.operation_name
        );
    }
}

#[test]
fn auth_guard() {
    use v1_compiler::cli_run::CliInterpreterContext;
    use v1_compiler::v1_compiler_compile::compile_to_resolved;
    use v1_compiler::v1_interpreter::{
        evaluate_entry, ExecutionMode, InterpContext, InterpError::*,
    };
    let service = |service: &str, body: &str| {
        let config = if body.is_empty() {
            String::new()
        } else {
            format!("config {{\n{body}\n}}")
        };
        format!(
            r#"service test.{service} {{
  {config}
  operation GetData {{
    requires Network
    input {{ token: String }}
    output {{ data: String from "data" }}
    readonly
    transport rest {{ method: GET, path: "/data" }}
  }}
}}
fn probe_{service}() -> Bool {{
  let answer = test.{service}.GetData(token: "")
  true
}}
"#
        )
    };
    let mut text = String::from(
        r#"module auth_guard
import extdeps.transports.rest { RestResult, RestAnswered, RestRefused }
import std.types { AuthScheme, Bearer }
data local: String = "http://127.0.0.1:0"
data empty: String = ""
data port: Int = 123
"#,
    );
    for (name, config) in [
        ("Literal", "endpoint: \"http://127.0.0.1:0\"\nauth: Bearer"),
        ("Reference", "endpoint: local\nauth: Bearer"),
        ("Empty", "endpoint: empty"),
        ("Port", "endpoint: port"),
        ("Absent", ""),
        ("Input", "endpoint: local\nauth: Bearer\nauth_input: token"),
        ("Open", "endpoint: local"),
    ] {
        text.push_str(&service(name, config));
    }
    text.push_str(
        r#"
service test.Mock {
  config { endpoint: "http://127.0.0.1:0" }
  operation GetData {
    requires Network
    output { data: String from "data" }
    readonly
    transport rest { method: GET, path: "/data" }
    response { 200 => String }
    mock_response { 200 => { data: "dry-run-mock" } }
  }
}
fn probe_Mock() -> String {
  let answer = test.Mock.GetData()
  match answer {
    RestAnswered { answer: body } => body.data
    RestRefused { refusal: _ } => ""
  }
}
"#,
    );
    let result = compile_to_resolved(sources(&[("auth_guard.dag", &text)]));
    let errors: Vec<_> = result
        .diagnostics
        .iter()
        .filter(|e| core::is_interpreter_blocking_diagnostic(e.diagnostic.clone()))
        .map(|e| diagnostic_to_message(e.diagnostic.clone()))
        .collect();
    assert!(errors.is_empty(), "{errors:?}");
    let graph = result.graph.as_ref().unwrap();
    let ctx = InterpContext::new(graph, result.source_indices.clone(), ExecutionMode::Wet);
    let run = |name: &str| evaluate_entry(&ctx, &format!("probe_{name}"), &[]);
    for service in ["Literal", "Reference"] {
        let result = run(service);
        assert!(
            matches!(&result, Err(AuthDeclaredButUnwired { service, .. })
                if service.contains("127.0.0.1") && !service.contains("local")),
            "{result:?}"
        );
    }
    for (service, endpoint) in [("Empty", "empty"), ("Port", "port")] {
        let result = run(service);
        assert!(
            matches!(&result, Err(ServiceConfigUnresolved { key, spelled })
                if key == "endpoint" && spelled.contains(endpoint)),
            "{result:?}"
        );
    }
    let absent = run("Absent");
    assert!(
        matches!(&absent, Err(ServiceConfigMissing { key, service })
            if key == "endpoint" && !service.is_empty()),
        "{absent:?}"
    );
    let input = run("Input");
    assert!(
        matches!(&input, Err(AuthDeclaredButUnwired { reason, service })
            if reason.contains("no ambient fallback")
                && !reason.contains("ambient-test-marker")
                && !service.contains("ambient-test-marker")),
        "{input:?}"
    );
    let open = run("Open");
    assert!(
        matches!(open, Ok(v1_compiler::v1_interpreter::Value::Bool(true))),
        "{open:?}"
    );
    let ctx = InterpContext::new(
        graph,
        result.source_indices.clone(),
        ExecutionMode::Hermetic,
    );
    let mock = evaluate_entry(&ctx, "probe_Mock", &[]);
    assert!(
        matches!(&mock, Ok(v1_compiler::v1_interpreter::Value::Str(s))
            if s.as_ref() == "dry-run-mock"),
        "{mock:?}"
    );
    let dual = format!(
        "module dual\n{}",
        service(
            "Dual",
            "endpoint: local\nauth: Bearer\nauth_input: token\nauth_source: \"TEST_UNUSED\""
        )
    );
    let refused = compile_to_resolved(Rc::new(im::vector![Rc::new(
        v1_compiler::v1_compiler_compile::SourceFile {
            path: "auth_guard.dag".into(),
            content: dual
        }
    )]));
    assert!(refused
        .diagnostics
        .iter()
        .any(|e| diagnostic_to_message(e.diagnostic.clone())
            .contains("declares both `auth_input` and `auth_source`")));
}

#[test]
fn recorded_fixture() {
    use std::fs;
    use v1_compiler::cli_run::CliInterpreterContext;
    use v1_compiler::recorded_fixture::{
        FixtureError, RecordedFixture, RecordedFixtureStore, FIXTURE_FRESHNESS_SECS,
    };
    use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
    use v1_compiler::v1_interpreter::{evaluate_entry, ExecutionMode::*, InterpContext, Value};
    let dir = v1_compiler::cli_run::local_emit_compile_probe_root().unwrap();
    let input = dir.join("subject");
    let root = dir.join("fixtures");
    let store = Rc::new(RecordedFixtureStore::open(&root));
    let source = SourceFile {
        path: "fixture.dag".into(),
        content: r#"module fixture
service fixture.Reader {
  operation Read {
    input { path: String }
    output { text: String from "stdout" }
    transport shell { argv: ["cat", "{path}"] }
  }
}
fn probe(path: String) -> String {
  let r=fixture.Reader.Read(path: path)
  r.text
}
fn predicate() -> Bool {
  let r={ success: true, bytes_written: 42 }
  r.success && r.bytes_written == 42
}"#
        .into(),
    };
    let compiled = compile_to_resolved(Rc::new(im::vector![Rc::new(source)]));
    assert!(!compiled
        .diagnostics
        .iter()
        .any(|e| core::is_interpreter_blocking_diagnostic(e.diagnostic.clone())));
    let graph = compiled.graph.as_ref().expect("resolved fixture");
    let ctx = InterpContext::new(graph, compiled.source_indices.clone(), Wet);
    let value = evaluate_entry(&ctx, "predicate", &[]).unwrap();
    let empty = serde_json::json!([]);
    store
        .record("fixture.Predicate", "0123456789abcdef", &empty, &value, 100)
        .unwrap();
    let saved = store
        .lookup("fixture.Predicate", "0123456789abcdef", &empty, 100)
        .unwrap();
    assert_eq!(
        v1_compiler::recorded_fixture::value_from_fixture_json(&saved.response, &ctx).unwrap(),
        value
    );

    let args = [(
        Some("path".into()),
        Value::Str(input.to_str().unwrap().into()),
    )];
    let run = |mode, fixtures| {
        let ctx = InterpContext::with_fixture_store(
            graph,
            compiled.source_indices.clone(),
            mode,
            fixtures,
        );
        evaluate_entry(&ctx, "probe", &args)
    };
    let replay = || run(Hermetic, Some(store.clone()));
    fs::write(&input, "first").unwrap();
    assert!(run(Hermetic, None).is_err());
    assert!(replay().is_err());
    let recorded = run(Record, Some(store.clone())).unwrap();
    assert!(
        matches!(&recorded, Value::Str(s) if s.as_ref() == "first"),
        "{recorded:?}"
    );
    fs::write(&input, "changed").unwrap();
    assert_eq!(replay().unwrap(), recorded);
    let drift = run(Record, Some(store.clone())).unwrap_err();
    assert!(drift.to_string().contains("drift"), "{drift}");
    fs::remove_file(input).unwrap();
    assert_eq!(replay().unwrap(), recorded);

    let file = fs::read_dir(root.join("fixture__Reader__Read"))
        .unwrap()
        .next()
        .unwrap()
        .unwrap()
        .path();
    let row: RecordedFixture = serde_json::from_slice(&fs::read(&file).unwrap()).unwrap();
    let lookup = |inputs: &serde_json::Value, age| {
        store.lookup(
            &row.operation,
            &row.input_hash,
            inputs,
            row.recorded_at + age,
        )
    };
    assert!(lookup(&row.inputs, FIXTURE_FRESHNESS_SECS).is_ok());
    assert!(matches!(
        lookup(&row.inputs, FIXTURE_FRESHNESS_SECS + 1),
        Err(FixtureError::Expired { .. })
    ));
    assert!(matches!(
        lookup(&serde_json::json!([]), 0),
        Err(FixtureError::InputMismatch { .. })
    ));
    for field in ["operation", "input_hash"] {
        let mut broken = serde_json::to_value(&row).unwrap();
        broken[field] = serde_json::json!("wrong");
        fs::write(&file, serde_json::to_vec(&broken).unwrap()).unwrap();
        assert!(
            matches!(lookup(&row.inputs, 0), Err(FixtureError::Stale { .. })),
            "{field}"
        );
    }
    let mut broken = row.clone();
    broken.response = serde_json::json!({"tag":"corrupt"});
    fs::write(&file, serde_json::to_vec(&broken).unwrap()).unwrap();
    assert!(replay().is_err());
}

#[test]
fn import_resolution() {
    use core::CompilerDiagnostic::*;
    let consumer = "module consumer\nimport provider { NonExistent }\n";
    let errors = diagnostics(&[
        (
            "provider.dag",
            "module provider\ntype User { name: String }\n",
        ),
        ("consumer.dag", consumer),
    ]);
    assert_eq!(errors.len(), 1);
    let MissingExport { span, .. } = &*errors[0] else {
        panic!("{errors:?}")
    };
    let text = diagnostic_to_message(errors[0].clone());
    assert!(["provider", "consumer", "NonExistent"]
        .iter()
        .all(|s| text.contains(s)));
    assert_eq!(span.file, "consumer.dag");
    assert_eq!(span.start as usize, consumer.find("NonExistent").unwrap());
    let missing = diagnostics(&[(
        "consumer.dag",
        "module consumer\nimport nonexistent { Thing }\n",
    )]);
    let message = diagnostic_to_message(missing[0].clone());
    assert!(matches!(&*missing[0], UnresolvedImport { .. }));
    assert!(message.contains("nonexistent") && message.contains("consumer"));

    let check = |body: &str| {
        let source = format!("module ambloc.entry\nimport ambloc.a {{ a_probe }}\nimport ambloc.b {{ b_probe }}\n\n{body}\n");
        let errors = diagnostics(&[
            ("ambloc/a.dag", "module ambloc.a\ntype Leaf { field: Int }\nfn a_probe(x: Leaf) -> Int { x.field }\n"),
            ("ambloc/b.dag", "module ambloc.b\ntype Leaf { field: Int }\nfn b_probe(x: Leaf) -> Int { x.field }\n"),
            ("ambloc/entry.dag", &source),
        ]);
        (source, errors)
    };
    for body in [
        "fn entry_probe(x: Leaf) -> Int { x.field }\n\ndata entry_leaf: Int = entry_probe(Leaf { field: 1 })",
        "fn entry_probe(x: Leaf) -> Int { 0 }",
        "fn entry_probe(xs: List<Leaf>) -> Int { 0 }\n\ndata entry_count: Int = entry_probe([])",
        "fn first_probe(x: Leaf) -> Int { x.field }\n\nfn second_probe(y: Leaf) -> Int { y.field }\n\ndata entry_count: Int = 0",
        "fn entry_probe(x: Leaf) -> Int { x.field }\n\nfn entry_shadow() -> Int {\n  let Leaf: Int = 41\n  Leaf\n}\n\ndata entry_count: Int = entry_probe(Leaf { field: 1 }) + entry_shadow()",
    ] {
        let (source, errors) = check(body);
        let mut found = false;
        for diagnostic in &errors {
            if let AmbiguousReference { name, span, .. } = &**diagnostic {
                found = true;
                let msg = diagnostic_to_message(diagnostic.clone());
                assert!(msg.contains("ambloc.a") && msg.contains("ambloc.b") && msg.contains("Leaf"));
                assert_eq!(name, "Leaf");
                assert_eq!(span.file, "ambloc/entry.dag");
                assert_eq!(&source[span.start as usize..span.end as usize], "Leaf");
                // Signatures and constructor reads are eligible, the shadowing let and its use are local.
                let prefix = &source[..span.start as usize];
                assert!([": ", "List<", "entry_probe("].iter().any(|s| prefix.ends_with(s)), "{prefix}");
            }
        }
        assert!(found, "{body} {errors:?}");
    }
    for body in [
        "fn entry_probe(Leaf: Int) -> Int { Leaf + 1 }\n\ndata entry_count: Int = entry_probe(1)",
        "fn entry_probe() -> Int {\n let Leaf = 3\n Leaf + 1\n}\n\ndata entry_count: Int = entry_probe()",
    ] {
        let (_, errors) = check(body);
        assert!(errors.iter().all(|e| diagnostic_to_message(e.clone()).starts_with("complexity: ")), "{errors:?}");
    }
    // Keep the consuming-position defect visible until the binding rule changes.
    for body in [
        "fn entry_probe(x: Leaf) -> Int { x.field + a_probe(x) + b_probe(x) }\n\ndata entry_leaf: Int = entry_probe(Leaf { field: 1 })",
        "data entry_leaf: Leaf = Leaf { field: 7 }\n\ndata entry_used: Int = a_probe(entry_leaf) + b_probe(entry_leaf)",
    ] {
        let (_, errors) = check(body);
        assert!(!errors.iter().any(|d| matches!(&**d, AmbiguousReference { .. })));
        assert!(errors.iter().any(|diagnostic| matches!(
            &**diagnostic,
            DeclaredTypeNotInhabited { expected, got, span, .. }
                if expected == "Product(Leaf)" && got == expected
                    && span.file == "ambloc/entry.dag" && span.start > 0
        )), "{errors:?}");
    }

    use v1_compiler::gunbc_namespace_cut_reference_derived_candidate::{
        ReferenceDerivedCandidateDisposition::CandidateLeafAmbiguous, ReferenceDerivedCandidateRow,
    };
    use v1_compiler::v1_compiler_rust_render::{
        reference_derived_name_occurrence as occurrence,
        reference_derived_occurrence_index as index, reference_derived_row_diagnostics,
    };
    let file = "fixture/consumer.dag";
    let source = "module fixture.consumer\n\nfn use_bits(width: UInt8, m: MachineWidth) -> Int { width.bits + m.bits }\n";
    let indices = Rc::new(HashMap::unit(
        file.to_string(),
        core::build_newline_index(file.into(), source.into()),
    ));
    let site = |s: &str| {
        let start = source.find(s).unwrap() as i64;
        Rc::new(core::SourceSpan {
            file: file.into(),
            start,
            end: start + s.len() as i64,
        })
    };
    let ambiguous = |at| {
        reference_derived_row_diagnostics(
            Rc::new(im::vector![Rc::new(ReferenceDerivedCandidateRow {
                module_name: "fixture.consumer".into(),
                name: "UInt8".into(),
                disposition: Rc::new(CandidateLeafAmbiguous),
                occurrence: at,
            })]),
            Rc::new(HashMap::new()),
            site("module"),
        )
    };
    let yes = ambiguous(Some(site("UInt8")));
    assert_eq!(yes.len(), 1);
    assert!(
        matches!(&*yes[0].diagnostic, AmbiguousReference { name, span, .. }
            if name == "UInt8" && span == &site("UInt8"))
    );
    let no = ambiguous(None);
    assert_eq!(no.len(), 1);
    assert!(matches!(&*no[0].diagnostic, InternalError { message, .. }
            if message.contains("carries no authored occurrence") && !message.contains("ambiguous reference")));
    let narrow = occurrence("UInt8".into(), site("UInt8"));
    let broad = occurrence("UInt8".into(), site("fn use_bits"));
    let unrelated = occurrence("UInt8".into(), site("fn"));
    let bystander = occurrence("MachineWidth".into(), site("MachineWidth"));
    for rows in [
        im::vector![
            broad.clone(),
            narrow.clone(),
            unrelated.clone(),
            bystander.clone()
        ],
        im::vector![unrelated.clone(), bystander, narrow, broad.clone()],
    ] {
        let sites = index(Rc::new(rows), indices.clone());
        assert_eq!(sites.len(), 2);
        for name in ["UInt8", "MachineWidth"] {
            assert_eq!(sites[name], site(name));
        }
    }
    assert!(index(Rc::new(im::vector![broad, unrelated]), indices).is_empty());
}

#[test]
fn reexport_surface() {
    let errors = diagnostics(&[
        ("def.dag", "module self_gen8_def\ntype E = A | B\n"),
        (
            "proxy.dag",
            "module self_gen8_proxy\nimport self_gen8_def { E }\n",
        ),
        (
            "use_mod.dag",
            "module self_gen8_use\nimport self_gen8_proxy { B }\n",
        ),
    ]);
    assert_eq!(errors.len(), 1);
    assert!(
        matches!(&*errors[0], core::CompilerDiagnostic::MissingExport { name, .. }
        if name == "B")
    );
    assert!(diagnostic_to_message(errors[0].clone()).contains("self_gen8_proxy"));
}

#[test]
#[ignore = "whole checkout parse and declaration integrity"]
fn parse_corpus() {
    use v1_compiler::cli_run::{declaration_index, run_dag_parse_sweep, DAG_PARSE_SWEEP_ROOTS};
    let root = workspace_root();
    let sweep = run_dag_parse_sweep(&root, &DAG_PARSE_SWEEP_ROOTS)
        .unwrap_or_else(|errors| panic!("{}", errors.join("\n")));
    let issues = declaration_index::corpus_findings(&sweep.index);
    let population = declaration_index::index_population(&sweep.index);
    println!(
        "{} files parsed, {} modules, {} declarations, {} citations, {} findings",
        sweep.parse_clean,
        population.modules,
        population.declarations,
        population.citations,
        issues.len()
    );
    for issue in &issues {
        println!("{}", declaration_index::render_finding(&root, issue));
    }
    assert!(issues.is_empty());
}

#[test]
fn infer_semantics() {
    collection_types();
    container_names();
    bindings();
    nominal_types();
}
fn applied(name: &str, arguments: &[&str]) -> Rc<Node> {
    let children = arguments
        .iter()
        .enumerate()
        .map(|(i, arg)| {
            let formal = v1_compiler::std_types::container_param_name(name.into(), i as i64)
                .unwrap_or_else(|| name.to_string());
            Rc::new(Node {
                inferred: Some(Rc::new(core::InferredNode::Resolved { node: leaf(arg) })),
                ..(*leaf(&formal)).clone()
            })
        })
        .collect();
    Rc::new(Node {
        children: Rc::new(children),
        ..(*leaf(name)).clone()
    })
}

fn collection_types() {
    use core::{Cardinality::CardOptional, InferredNode::*};
    use v1_compiler::v1_compiler_infer_access::{
        check_index_access_node, check_slice_access_node, keyed_collection_parts,
    };
    use v1_compiler::v1_compiler_infer_lookup::lookup_structural_method;
    use v1_compiler::v1_compiler_infer_types::{
        bare_map_node, is_fully_resolved, node_is_keyed_collection, node_type_compatible,
        resolved_type, TextJudgment, TextNotAskedReason,
    };
    let si = Rc::new(HashMap::new());
    let reason = Rc::new(TextJudgment::TextNotAsked {
        reason: TextNotAskedReason::TextNotAskedForSyntheticWitnessNodes,
    });
    let list = applied("List", &["Int"]);
    let map = applied("Map", &["String", "Int"]);
    let bare = bare_map_node().unwrap();
    let parts = keyed_collection_parts(map.clone(), si.clone()).unwrap();
    assert_eq!(parts.key_type.name, "String");
    assert_eq!(parts.value_type.name, "Int");
    assert!(keyed_collection_parts(bare.clone(), si.clone()).is_some());
    assert!(keyed_collection_parts(list.clone(), si.clone()).is_none());
    assert!(node_is_keyed_collection(map.clone(), si.clone()));
    for node in [list.clone(), leaf("String")] {
        assert!(!node_is_keyed_collection(node, si.clone()));
    }
    assert!(!is_fully_resolved(leaf("List"), si.clone()));
    assert!(is_fully_resolved(list.clone(), si.clone()));
    assert!(is_fully_resolved(leaf("Widget"), si.clone()));
    let index = |receiver, key| {
        check_index_access_node(
            receiver,
            leaf(key),
            core::no_span(),
            "test".into(),
            si.clone(),
            reason.clone(),
        )
    };
    for result in [index(list.clone(), "Int"), index(map.clone(), "String")] {
        assert!(result.diagnostics.is_empty());
        assert!(
            matches!(result.inferred.as_deref(), Some(Resolved { node })
                if node.name == "Int" && node.return_cardinality == CardOptional),
            "{:?}",
            result.inferred
        );
    }
    for result in [index(bare, "String"), index(map.clone(), "Int")] {
        assert_eq!(result.diagnostics.len(), 1);
        assert!(
            matches!(result.inferred.as_deref(), Some(CompilerError { message, .. })
                if message.contains("key type does not match"))
        );
    }
    let slice = |receiver| {
        check_slice_access_node(
            receiver,
            leaf("Int"),
            leaf("Int"),
            core::no_span(),
            "test".into(),
            si.clone(),
            reason.clone(),
        )
    };
    let good = slice(list.clone());
    assert!(good.diagnostics.is_empty());
    assert!(matches!(good.inferred.as_deref(), Some(Resolved { node }) if node.name == "List"));
    let bad = slice(map.clone());
    assert_eq!(bad.diagnostics.len(), 1);
    assert!(
        matches!(bad.inferred.as_deref(), Some(CompilerError { message, .. })
            if message.contains("slice is only supported"))
    );

    let int = leaf("Int");
    let lookup = |node: &Rc<Node>, method: &str| {
        lookup_structural_method(node.clone(), method.into(), si.clone())
            .resolution
            .clone()
    };
    assert!(lookup(&leaf("MyType"), "add").is_none());
    for (receiver, methods) in [
        (&list, "map filter flat_map fold any all count first last skip take sort_by append contains enumerate reverse join concat"),
        (&int, "add zero negate mul one compare"),
        (&map, "get map_get lookup map_insert map_merge map_has map_keys map_values contains length"),
    ] {
        for name in methods.split_whitespace() {
            let found = lookup(receiver, name).unwrap_or_else(|| panic!("{}.{}", receiver.name, name));
            let ty = &found.result_type;
            match name {
                "any" | "all" => assert_eq!(ty.name, "Bool"),
                "sort_by" => assert_eq!(ty.name, "List"),
                "get" | "first" => {
                    assert_eq!(ty.name, "Int");
                    assert_eq!(ty.return_cardinality, CardOptional);
                }
                "compare" => assert_eq!(ty.name, "Ordering"),
                "map_keys" => {
                    assert_eq!(ty.name, "List");
                    assert_eq!(ty.children.len(), 1);
                    assert_eq!(resolved_type(ty.children[0].clone()).name, "String");
                }
                "count" => assert_eq!(ty.name, "Int"),
                _ => {}
            }
        }
    }
    let compatible = |a, b| node_type_compatible(a, b, si.clone(), reason.clone());
    let fm = applied("FreeMonoid", &["Int"]);
    assert!(compatible(list.clone(), fm.clone()));
    assert!(compatible(fm, list.clone()));
    assert!(!compatible(list, applied("FreeMonoid", &["String"])));
}

fn container_names() {
    use core::{authored_container_spelling_verdict, ContainerSpellingVerdict::*};
    use v1_compiler::v1_compiler_infer_types::{type_resolution_verdict, TypeResolutionVerdict::*};
    use v1_compiler::v1_compiler_trait_derive_emit::{
        v1_type_expr_keyed_map_verdict, KeyedMapVerdict::*,
    };
    for (name, arity) in [
        ("List", 1),
        ("std.types.List", 1),
        ("Map", 2),
        ("std.types.Map", 2),
        ("Widget", 0),
        ("cron.Tab.List", 0),
    ] {
        let file = "probe.dag".to_string();
        let si = Rc::new(HashMap::unit(
            file.clone(),
            core::build_newline_index(file.clone(), name.into()),
        ));
        let span = Rc::new(core::SourceSpan {
            file,
            start: 0,
            end: name.len() as i64,
        });
        let node =
            core::leaf_node_with_span(leaf(name).occurrence_identity.clone(), name.into(), span);
        let verdict = authored_container_spelling_verdict(node.clone(), si.clone());
        if arity == 0 {
            assert!(matches!(&*verdict, NotAContainerSpelling));
        } else {
            assert!(matches!(&*verdict, ContainerSpellingDeclared { arity: n } if *n == arity));
            assert!(matches!(
                &*type_resolution_verdict(node.clone(), si.clone()),
                UnderResolved
            ));
            let keyed = v1_type_expr_keyed_map_verdict(node, si);
            assert_eq!(matches!(&*keyed, KeyedMap), arity == 2);
        }
    }
    for op in [
        "cron.Tab.List",
        "Filesystem.List",
        "github.Pulls.List",
        "tmux.Session.List",
        "req.Header.Set",
    ] {
        assert!(matches!(
            &*authored_container_spelling_verdict(leaf(op), Rc::new(HashMap::new())),
            NotAContainerSpelling
        ));
    }
    let list = applied("List", &["Int"]);
    let si = Rc::new(HashMap::new());
    assert!(matches!(
        &*type_resolution_verdict(list.clone(), si.clone()),
        FullyResolved
    ));
    assert!(matches!(
        &*v1_type_expr_keyed_map_verdict(list, si.clone()),
        NotKeyedMap
    ));
    assert!(matches!(
        &*v1_type_expr_keyed_map_verdict(applied("Map", &["String", "Int"]), si),
        KeyedMap
    ));
}

fn patterns(scope: Rc<v1_compiler::v1_compiler_infer::InferScope>) {
    use core::{
        no_span, with_optional_cardinality, Connective::*, InferredNode,
        MatchPattern::VariantPattern,
    };
    use v1_compiler::v1_compiler_infer::annotate_pattern_parent_enums;
    use v1_compiler::v1_compiler_infer_env::empty_type_env;
    use v1_compiler::v1_compiler_infer_patterns::{
        check_match_exhaustiveness, lookup_variant_in_type, pattern_subject_from_inferred,
        pattern_subject_from_node as subject, NodeLookupStatus::*,
    };
    let variant = |name: &str| {
        Rc::new(VariantPattern {
            name: name.into(),
            parent_enum: None,
            field_bindings: Default::default(),
            parent_identity: Rc::new(v1_compiler::std_target_representation::VariantParentIdentity::VariantParentBeforeInference),
        })
    };
    let lookup = |input, name: &str, arity| {
        lookup_variant_in_type(
            input,
            name.into(),
            no_span(),
            "test".into(),
            empty_type_env(),
            arity,
        )
    };
    let error = Rc::new(InferredNode::CompilerError {
        message: "upstream failure".into(),
        span: no_span(),
    });
    let previous = lookup(
        pattern_subject_from_inferred(Some(error.clone())),
        "Some",
        0,
    );
    assert!(matches!(&*previous.status, LookupFailed));
    assert!(previous.diagnostics.is_empty());
    assert!(matches!(
        &*lookup(subject(core::error_type()), "Some", 0).status,
        LookupFailed
    ));
    let field = |name: &str, inferred| {
        Rc::new(Node {
            inferred: Some(inferred),
            ..(*leaf(name)).clone()
        })
    };
    let inner = Rc::new(Node {
        children: Rc::new(im::vector![field(
            "inner",
            Rc::new(InferredNode::Resolved { node: leaf("Int") })
        )]),
        connective: Conj,
        ..(*leaf("Present")).clone()
    });
    let broken = Rc::new(Node {
        children: Rc::new(im::vector![inner.children[0].clone(), field("y", error)]),
        connective: Conj,
        ..(*leaf("Result")).clone()
    });
    assert!(
        v1_compiler::v1_compiler_parse::node_inferred_to_outputs(broken, Default::default())
            .is_empty()
    );

    let sum = |name: &str, children| {
        Rc::new(Node {
            connective: Disj,
            children: Rc::new(children),
            ..(*leaf(name)).clone()
        })
    };
    let optional = with_optional_cardinality(leaf("String"));
    let nested = with_optional_cardinality(sum("Inner", im::vector![inner]));
    let spelled = |name: &str| {
        Rc::new(Node {
            children: Rc::new(im::vector![leaf("Bool")]),
            ..(*leaf(name)).clone()
        })
    };
    let applied = Rc::new(Node {
        ident_span: Some(core::kernel_span("Optional".into())),
        ..(*spelled("Optional")).clone()
    });
    for (node, name) in [
        (&optional, "Some"),
        (&applied, "Some"),
        (&spelled("Optional"), "Present"),
        (&spelled("Outcome"), "Present"),
    ] {
        let miss = lookup(subject(node.clone()), name, 0);
        assert!(
            matches!(&*miss.status, LookupFailed),
            "{name}: {:?}",
            miss.status
        );
        assert_eq!(miss.diagnostics.len(), 1);
    }
    for (node, arity) in [(optional.clone(), 0), (nested, 1), (applied, 1)] {
        let hit = lookup(subject(node.clone()), "Present", arity);
        let LookupResolved { node: found, .. } = &*hit.status else {
            panic!("{:?}", hit.status)
        };
        assert_eq!(found.name, "Present");
        assert_eq!(found.children.len(), 1);
        assert_eq!(found.children[0].name, "value");
        assert!(matches!(
            &*lookup(subject(node), "Absent", 0).status,
            LookupResolved { .. }
        ));
    }
    let real = with_optional_cardinality(sum(
        "Optional",
        im::vector![leaf("Absent"), leaf("Present")],
    ));
    for node in [optional.clone(), real] {
        for expected in ["Present", "Absent"] {
            let pat = annotate_pattern_parent_enums(
                variant(expected),
                subject(node.clone()),
                no_span(),
                scope.clone(),
            );
            assert!(
                matches!(&*pat, VariantPattern { name, parent_enum: Some(parent), .. }
                    if name == expected && parent == "Optional")
            );
        }
    }
    let check = |node, arms: &[&str], expected: &[&str]| {
        let arms = arms
            .iter()
            .map(|name| {
                core::make_arm_node(
                    leaf(name).occurrence_identity.clone(),
                    variant(name),
                    None,
                    leaf("Unit"),
                    no_span(),
                )
            })
            .collect();
        let errors = check_match_exhaustiveness(
            node,
            Rc::new(arms),
            empty_type_env(),
            no_span(),
            "test".into(),
        );
        if expected.is_empty() {
            assert!(errors.is_empty(), "{errors:?}");
            return;
        }
        assert_eq!(errors.len(), 1);
        let core::CompilerDiagnostic::NonExhaustiveMatch { missing, .. } = &*errors[0].diagnostic
        else {
            panic!("{errors:?}")
        };
        assert_eq!(missing.len(), expected.len());
        for name in expected {
            assert!(missing.iter().any(|m| m == name), "{missing:?}");
        }
    };
    check(optional.clone(), &["Present"], &["Absent"]);
    check(optional.clone(), &["Some", "None"], &["Present", "Absent"]);
    check(optional, &["Present", "Absent"], &[]);
    let choice = sum(
        "Probe",
        im::vector![leaf("fixture.probe.Alpha"), leaf("fixture.probe.Beta")],
    );
    check(choice.clone(), &["Alpha", "Beta"], &[]);
    check(choice, &["Alpha"], &["Beta"]);
    let a = "fixture.probe.Alpha".to_string();
    let b = "fixture.other.Alpha".to_string();
    assert!(!core::type_name_compatible(a.clone(), b.clone()));
    assert_eq!(
        core::qualified_last_segment(a),
        core::qualified_last_segment(b)
    );
}

fn bindings() {
    use core::{empty_intern_table, intern, Connective::Conj, InferredNode::Resolved};
    use v1_compiler::std_induction::SubValueRelation::SubValueUnknown;
    use v1_compiler::v1_compiler_infer::{call_target_for_direct_call, InferScope};
    use v1_compiler::v1_compiler_infer_env::{empty_type_env, TypeBinding, TypeEnv};
    use v1_compiler::v1_compiler_infer_lookup::{
        lookup_field_type_node, resolve_scrutinee_type_node,
    };
    use v1_compiler::v1_compiler_infer_resolve::{is_user_generic_use_site, resolve_node};
    use v1_compiler::v1_compiler_infer_sigs::{CallTargetOutcome::*, ResolvedFuncEnv};
    let binding = |name: &str, resolved| {
        Rc::new(TypeBinding {
            name: name.into(),
            resolved,
            provenance: Rc::new(SubValueUnknown),
            alias_rhs: None,
        })
    };
    let env = |decl: Rc<Node>| {
        let name = decl.name.clone();
        let key = intern(empty_intern_table(), name.clone());
        let value = binding(&name, decl);
        Rc::new(TypeEnv {
            bindings: Rc::new(HashMap::unit(key.id, value.clone())),
            str_bindings: Rc::new(HashMap::unit(name, value)),
            intern_table: key.table.clone(),
            ..(*empty_type_env()).clone()
        })
    };
    let user = Rc::new(Node {
        ident_span: Some(core::no_span()),
        ..(*leaf("User")).clone()
    });
    let resolved = resolve_node(user, env(leaf("User")), "test".into());
    assert!(resolved.diagnostics.is_empty());
    assert_eq!(resolved.resolved.name, "User");
    let field = Rc::new(Node {
        inferred: Some(Rc::new(Resolved { node: leaf("T") })),
        ..(*leaf("value")).clone()
    });
    let box_env = env(Rc::new(Node {
        children: Rc::new(im::vector![field]),
        params: Rc::new(im::vector![leaf("T")]),
        connective: Conj,
        ..(*leaf("Box")).clone()
    }));
    let use_site = applied("Box", &["Nat"]);
    assert!(is_user_generic_use_site(use_site.clone(), box_env.clone()));
    let expanded = resolve_node(use_site, box_env.clone(), "test".into())
        .resolved
        .clone();
    assert!(expanded.inferred.is_some());
    let resolved = resolve_scrutinee_type_node(box_env, expanded);
    assert_eq!(resolved.connective, Conj);
    assert!(lookup_field_type_node(resolved, "value".into(), Default::default()).is_some());

    let scope = Rc::new(InferScope {
        type_env: empty_type_env(),
        func_env: Rc::new(ResolvedFuncEnv {
            name: "test".into(),
            local: Default::default(),
            parents: Default::default(),
        }),
        module_name: "test".into(),
        caller_decl_name: String::new(),
        locals: Default::default(),
        body_locals: Default::default(),
        match_bound_names: Default::default(),
        service_registry: Default::default(),
        item_registry: Default::default(),
        lambda_param_provenance: Default::default(),
        in_flight_lambda_param_names: Default::default(),
        enclosing_declared_type_param_names: Default::default(),
    });
    for expected in ["map_insert", "map_contains_key", "get", "empty_map"] {
        let target = call_target_for_direct_call(scope.clone(), expected.into());
        assert!(
            matches!(&*target, BuiltinCallableResolved { primitive_name, declared: None }
                if primitive_name == expected),
            "{target:?}"
        );
    }
    let local = |locals| {
        call_target_for_direct_call(
            Rc::new(InferScope {
                body_locals: Rc::new(HashMap::unit("callee".into(), true)),
                locals: Rc::new(locals),
                ..(*scope).clone()
            }),
            "callee".into(),
        )
    };
    assert!(
        matches!(&*local(HashMap::new()), LocallyBoundBindingMissing { name }
        if name == "callee")
    );
    let bound = local(HashMap::unit(
        "callee".into(),
        binding("callee", leaf("Int")),
    ));
    assert!(matches!(&*bound, LocallyBoundCallee { name, .. } if name == "callee"));
    patterns(scope);
}

fn nominal_types() {
    use v1_compiler::v1_compiler_infer_env::lookup_type_by_name;
    use v1_compiler::v1_compiler_infer_types::{node_type_compatible, TextJudgment};
    let twins = "module probe.twins\ntype UserId = String where brand(\"UserId\")\ntype AccountId = String where brand(\"AccountId\")\n";
    let result =
        v1_compiler::v1_compiler_compile::compile_to_resolved(sources(&[("twins.dag", twins)]));
    assert!(
        result.diagnostics.is_empty(),
        "{:?}",
        result
            .diagnostics
            .iter()
            .map(|d| diagnostic_to_message(d.diagnostic.clone()))
            .collect::<Vec<_>>()
    );
    let module = result
        .graph
        .as_ref()
        .unwrap()
        .modules
        .iter()
        .find(|m| {
            core::authored_name_at(result.source_indices.clone(), m.module.clone()) == "probe.twins"
        })
        .unwrap();
    let lookup = |name: &str| lookup_type_by_name(module.type_env.clone(), name.into()).unwrap();
    let user = lookup("UserId");
    let account = lookup("AccountId");
    assert_eq!(user, lookup("UserId"));
    assert_ne!(user, account);
    assert_ne!(user, lookup("String"));
    assert_ne!(account, lookup("String"));
    let accepts = |other| {
        node_type_compatible(
            user.clone(),
            other,
            result.source_indices.clone(),
            Rc::new(TextJudgment::TextJudgedIn {
                env: module.type_env.clone(),
            }),
        )
    };
    assert!(accepts(user.clone()));
    assert!(!accepts(account));
    for arg in ["UserId", "AccountId"] {
        let source = format!("{twins}fn take_account(id: AccountId) -> String {{ \"\" }}\nfn caller(id: {arg}) -> String {{ take_account(id) }}\n");
        let errors = diagnostics(&[("twins.dag", &source)]);
        if arg == "UserId" {
            assert!(
                errors
                    .iter()
                    .any(|e| matches!(&**e, core::CompilerDiagnostic::TypeMismatch { .. })),
                "{errors:?}"
            );
        } else {
            assert!(errors.is_empty(), "{errors:?}");
        }
    }
}

// #7943, review 49798. A nested match in the emitted Rust once lost the
// lexical case. Exercise the compiled function at all three depths.
#[test]
fn structural_exposure_by_containment() {
    use v1_compiler::std_occurrence_binding_candidates::{
        declaration_exposure_from_containment,
        DeclarationExposure::{LexicalExposure, ModuleExposure, RootExposure},
        DeclarationExposureGrounding::NamespaceStructuralRootExposure,
    };
    use v1_compiler::std_occurrence_identity::{OccurrenceContainmentPath, OccurrenceId};

    let id = |value| OccurrenceId { value };
    let path = |ancestors: &[i64], terminal| {
        Rc::new(OccurrenceContainmentPath {
            ancestors: Rc::new(ancestors.iter().copied().map(id).collect()),
            terminal: id(terminal),
        })
    };
    let module = "witness.module";
    let actual = [path(&[], 1), path(&[10], 11), path(&[20, 21], 22)].map(|input| {
        declaration_exposure_from_containment(
            module.into(),
            input,
            NamespaceStructuralRootExposure,
            None,
        )
    });
    let direct = ModuleExposure {
        module: module.into(),
    };
    let nested = LexicalExposure {
        exposing_scope: path(&[20], 21),
    };
    assert_eq!(actual, [RootExposure, direct, nested].map(Rc::new));
}
