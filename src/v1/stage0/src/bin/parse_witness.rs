#![allow(clippy::disallowed_macros)]

//! Host-physics floor witness for parse/tokenize oracle suite
//! (migrated from `src/v1/tests/src/parse.rs`).
//! Exercises syntax parsing, span grounding, strict corpus parses, tokenizer
//! behavior, and lookup/performance invariants until v1.compiler.parse/tokenize
//! are witness-layer importable.

use im::HashMap;
use std::process::ExitCode;
use std::rc::Rc;
use std::time::Instant;

use v1_compiler::cli_run::workspace_root;
use v1_compiler::std_types::SourceSpan;
use v1_compiler::v1_compiler_compile::{parse_frontend_files, FrontendAccum, SourceFile};
use v1_compiler::v1_compiler_parse::ParseResult;
use v1_compiler::v1_compiler_tokenize::{source_code_point, source_len, SourceRef};
use v1_compiler::v1_rt::{
    reset_host_text_chars_conversions, reset_text_lookup_chars_walked,
    take_host_text_chars_conversions, take_text_lookup_chars_walked,
};
use v1_compiler::v1_std_core::{
    build_newline_index, diagnostic_to_message, diagnostic_to_span, source_text_at, InferredNode,
    Token, TokenShape,
};

type WitnessCase = (&'static str, fn());

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("parse_witness: {msg}");
    ExitCode::from(1)
}

fn read_v2_file(relative_path: &str) -> String {
    let path = workspace_root().join(relative_path);
    std::fs::read_to_string(&path)
        .unwrap_or_else(|e| panic!("failed to read {}: {}", path.display(), e))
}

fn tokenize(source: &str) -> Rc<im::Vector<Rc<Token>>> {
    v1_compiler::v1_compiler_tokenize::tokenize(
        source.to_string(),
        "test.dag".to_string(),
        v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment(),
    )
}

fn parse_source(source: &str) -> Rc<ParseResult> {
    let tokens = v1_compiler::v1_compiler_tokenize::tokenize_module(
        source.to_string(),
        "test.dag".to_string(),
        v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment(),
    );
    let source_index =
        v1_compiler::v1_std_core::build_newline_index("test.dag".to_string(), source.to_string());
    let mut source_indices = HashMap::new();
    source_indices.insert("test.dag".to_string(), source_index);
    v1_compiler::v1_compiler_parse::parse(tokens, Rc::new(source_indices))
}

fn assert_parses(source: &str, label: &str) {
    let result = parse_source(source);
    if let Some(ref err) = result.error {
        panic!(
            "{} had parse error: {}",
            label,
            diagnostic_to_message(err.diagnostic.clone())
        );
    }
    assert!(result.module.is_some(), "{} produced no module", label);
}

fn assert_parses_strict(relative_path: &str) {
    let source = read_v2_file(relative_path);
    let result = parse_source(&source);
    if let Some(ref err) = result.error {
        let span = {
            let s = diagnostic_to_span(err.diagnostic.clone());
            let line = source[..s.start.max(0) as usize]
                .chars()
                .filter(|c| *c == '\n')
                .count()
                + 1;
            format!(" (line {})", line)
        };
        panic!(
            "{} had parse error: {}{}",
            relative_path,
            diagnostic_to_message(err.diagnostic.clone()),
            span
        );
    }
    assert!(
        result.module.is_some(),
        "{} produced no module and no error",
        relative_path
    );
}

fn median_tokenize_secs(source: &str) -> (f64, usize) {
    const RUNS: usize = 5;
    let mut samples = Vec::with_capacity(RUNS);
    let mut last_len = 0usize;
    for _ in 0..RUNS {
        let t0 = std::time::Instant::now();
        let toks = tokenize(source);
        last_len = toks.len();
        samples.push(t0.elapsed().as_secs_f64());
    }
    samples.sort_by(|a, b| a.total_cmp(b));
    (samples[RUNS / 2], last_len)
}

fn tokenizer_source_ref(source: &str) -> Rc<SourceRef> {
    let chars = Rc::new(source.chars().map(|c| c as i64).collect::<im::Vector<_>>());
    Rc::new(SourceRef {
        file: "tokenizer_lookup_flat.v3".to_string(),
        text: source.to_string(),
        source_chars: chars,
    })
}

fn source_code_point_chars_walked(source: &Rc<SourceRef>, pos: i64, lookups: usize) -> u64 {
    reset_text_lookup_chars_walked();
    for _ in 0..lookups {
        let _ = source_code_point(source.clone(), pos);
    }
    take_text_lookup_chars_walked()
}

fn source_text_at_chars_walked(
    index: &Rc<v1_compiler::v1_std_core::NewlineIndex>,
    span: &Rc<SourceSpan>,
    lookups: usize,
) -> u64 {
    reset_text_lookup_chars_walked();
    for _ in 0..lookups {
        let _ = source_text_at(index.clone(), span.clone());
    }
    take_text_lookup_chars_walked()
}

fn name_lookup_padding_fixture(k: usize, pad: usize) -> (String, Vec<Rc<SourceSpan>>) {
    let filler = "§".repeat(pad);
    let mut source = String::from("module pad_test\n");
    let mut spans = Vec::with_capacity(k);
    let file = "pad_test.dag".to_string();
    for i in 0..k {
        if i > 0 {
            source.push_str(&filler);
            source.push('\n');
        }
        let name = format!("fn_{i}");
        let start = source.chars().count() as i64;
        source.push_str(&name);
        let end = source.chars().count() as i64;
        spans.push(Rc::new(SourceSpan {
            file: file.clone(),
            start,
            end,
        }));
        source.push_str(": Int = 0\n");
    }
    (source, spans)
}

fn total_source_text_at_chars_walked(
    index: &Rc<v1_compiler::v1_std_core::NewlineIndex>,
    spans: &[Rc<SourceSpan>],
    lookups_per_span: usize,
) -> u64 {
    reset_text_lookup_chars_walked();
    for _ in 0..lookups_per_span {
        for span in spans {
            let _ = source_text_at(index.clone(), span.clone());
        }
    }
    take_text_lookup_chars_walked()
}

fn fn_lambda_syntax() {
    let source = r#"module test
fn foo() -> List<Int> {
  fold(enumerate([1, 2, 3]), [], fn(acc, pair) {
    if first(pair) < 2 {
      acc
    } else {
      acc
    }
  })
}"#;
    assert_parses(source, "fn_lambda_syntax");
}

fn pipe_syntax() {
    let source = r#"module test
fn foo(items: List<Int>) -> Int {
  items |> count
}"#;
    assert_parses(source, "pipe_syntax");
}

fn multi_stmt_if_body() {
    let source = r#"module test
fn foo(x: Int) -> Int {
  if x > 0 {
    let y = x + 1
    return y
  }
  x
}"#;
    assert_parses(source, "multi_stmt_if_body");
}

fn match_with_variant_construct() {
    let source = r#"module test
fn foo(ch: String) -> String {
  match lookup(table, key: ch) {
    Some { value: kind } => kind
    None => Unknown { char: ch }
  }
}"#;
    assert_parses(source, "match_with_variant_construct");
}

fn fold_with_fn_lambda_and_pipe() {
    let source = r#"module test
fn drop_last(stack: List<Int>) -> List<Int> {
  let len = count(stack)
  fold(enumerate(stack), [], fn(result, pair) {
    if first(pair) < len - 1 {
      append(result, items: last(pair))
    } else {
      result
    }
  })
}"#;
    assert_parses(source, "fold_with_fn_lambda_and_pipe");
}

fn nested_match_with_pipe() {
    let source = r#"module test
fn foo(item: String) -> List<String> {
  match item {
    TypeDef { body: body } => {
      match body {
        Sum { variants: vs } => []
        _ => []
      }
    }
    _ => []
  }
}"#;
    assert_parses(source, "nested_match_with_pipe");
}

fn implicit_block_match_arms() {
    let source = r#"module test
fn foo(item: String) -> String {
  match item {
    TypeDef { name: name, body: body } =>
      let x = name
      x + body

    FuncDef { name: name, params: params } =>
      let y = name
      y
  }
}"#;
    assert_parses(source, "implicit_block_match_arms");
}

fn typecheck_match_with_itemresult() {
    let source = r#"module test
fn foo(item: String) -> String {
  match item {
    FnDef { name: name } =>
      let ret_result = resolve_type(expr: name)
      ret_result

    FuncDef { name: name, params: params, uses: uses } =>
      name
  }
}"#;
    assert_parses(source, "typecheck_match_with_itemresult");
}

fn parse_generic_fn() {
    let source = r#"module test
fn identity<T>(x: T) -> T {
  x
}"#;
    assert_parses(source, "generic fn");
}

fn parse_multi_type_param_fn() {
    let source = r#"module test
fn fold_stack<T, B>(stack: List<T>, init: B, f: fn(B, T) -> B) -> B {
  init
}"#;
    assert_parses(source, "multi-type-param generic fn");
}

fn parse_fn_expression_body() {
    let source = r#"module test
type Color = Red | Green
fn is_red(c: Color) -> Bool =
  match c {
    Red => true
    Green => false
  }
fn code_point(c: Int) -> Int = c + 0
"#;
    assert_parses(source, "expression-bodied fn");
}

fn parse_fn_brace_body_still_accepted() {
    let source = r#"module test
fn add(x: Int, y: Int) -> Int { x + y }
"#;
    assert_parses(source, "brace-bodied fn (legacy)");
}

fn item_ident_spans_point_at_identifiers_not_keywords() {
    let source = r#"module test
type Widget = String
fn make_widget() -> Widget {
  Widget
}
service weather.api {
}"#;
    let result = parse_source(source);
    assert!(
        result.error.is_none(),
        "parse error: {:?}",
        result.error.as_ref().map(|e| e.diagnostic.clone())
    );

    let module = result.module.clone().expect("module");
    assert_eq!(module.children.len(), 3, "expected three top-level items");

    let type_item = module.children[0].clone();
    let type_ident = type_item.ident_span.clone().expect("type ident span");
    assert_eq!(
        type_item.span.start,
        source.find("type Widget").unwrap() as i64
    );
    assert_eq!(type_ident.start, source.find("Widget").unwrap() as i64);
    assert!(type_ident.start > type_item.span.start);

    let fn_item = module.children[1].clone();
    let fn_ident = fn_item.ident_span.clone().expect("fn ident span");
    assert_eq!(
        fn_item.span.start,
        source.find("fn make_widget").unwrap() as i64
    );
    assert_eq!(fn_ident.start, source.find("make_widget").unwrap() as i64);
    assert!(fn_ident.start > fn_item.span.start);

    let service_item = module.children[2].clone();
    let service_ident = service_item.ident_span.clone().expect("service ident span");
    assert_eq!(
        service_item.span.start,
        source.find("service weather.api").unwrap() as i64
    );
    assert_eq!(
        service_ident.start,
        source.find("weather.api").unwrap() as i64
    );
    assert!(service_ident.start > service_item.span.start);
}

fn module_node_ident_is_populated_by_parser() {
    let source = r#"module my.test.module
import std.types { String }
type Foo { value: String }
"#;
    let result = parse_source(source);
    assert!(result.error.is_none(), "parse error: {:?}", result.error);

    let module = result.module.clone().expect("module");
    assert!(
        module.ident.is_some(),
        "module ident should be Some after parsing"
    );
    assert_ne!(module.ident.unwrap(), 0, "module ident should be non-zero");

    let imports = module.params.clone();
    assert_eq!(imports.len(), 1);
    let import_node = imports[0].clone();
    assert!(import_node.ident.is_some(), "import ident should be Some");
    assert_ne!(
        import_node.ident.unwrap(),
        0,
        "import ident should be non-zero"
    );
}

fn type_alias_rhs_ident_span_points_at_authored_type_name() {
    let source = r#"module test
type Alias = ResultType
"#;
    let result = parse_source(source);
    assert!(
        result.error.is_none(),
        "parse error: {:?}",
        result.error.as_ref().map(|e| e.diagnostic.clone())
    );

    let module = result.module.clone().expect("module");
    let alias_item = module.children[0].clone();
    let rhs = match alias_item
        .inferred
        .as_ref()
        .expect("alias inferred")
        .as_ref()
    {
        InferredNode::Resolved { node, .. } => node.clone(),
        other => panic!("expected resolved alias rhs, got {:?}", other),
    };
    let rhs_ident = rhs.ident_span.clone().expect("rhs ident span");
    assert_eq!(
        &source[rhs_ident.start as usize..rhs_ident.end as usize],
        "ResultType"
    );
    assert_eq!(rhs_ident.start, source.find("ResultType").unwrap() as i64);
    assert!(rhs_ident.start > alias_item.span.start);
}

fn type_param_spans_point_at_identifiers_not_delimiters() {
    let source = r#"module test
type Pair<KeyT, ValueU> = Map<KeyT, ValueU>
"#;
    let result = parse_source(source);
    assert!(
        result.error.is_none(),
        "parse error: {:?}",
        result.error.as_ref().map(|e| e.diagnostic.clone())
    );

    let module = result.module.clone().expect("module");
    let type_item = module.children[0].clone();
    assert_eq!(type_item.params.len(), 2, "expected two type params");

    let key_param = type_item.params[0].clone();
    let key_type = key_param.children[0].clone();
    let key_ident = key_type.ident_span.clone().expect("key type ident span");
    assert_eq!(
        &source[key_ident.start as usize..key_ident.end as usize],
        "KeyT"
    );
    assert_eq!(key_ident.start, source.find("KeyT").unwrap() as i64);

    let value_param = type_item.params[1].clone();
    let value_type = value_param.children[0].clone();
    let value_ident = value_type
        .ident_span
        .clone()
        .expect("value type ident span");
    assert_eq!(
        &source[value_ident.start as usize..value_ident.end as usize],
        "ValueU"
    );
    assert_eq!(value_ident.start, source.find("ValueU").unwrap() as i64);
}

fn stack_parses_strict() {
    assert_parses_strict("dag/std/stack.dag");
}

fn core_parses_strict() {
    assert_parses_strict("src/v1/00_core.dag");
}

fn tokenize_parses_strict() {
    assert_parses_strict("src/v1/01_tokenize.dag");
}

fn parse_parses_strict() {
    assert_parses_strict("src/v1/02_parse.dag");
}

fn resolve_parses_strict() {
    assert_parses_strict("src/v1/03_resolve.dag");
}

fn typecheck_parses_strict() {
    assert_parses_strict("src/v1/04_infer.dag");
}

fn emit_parses_strict() {
    assert_parses_strict("src/v1/05_emit.dag");
}

fn pipeline_parses_strict() {
    assert_parses_strict("src/v1/compile.dag");
}

fn artifact_parses_strict() {
    assert_parses_strict("src/v1/artifact.dag");
}

fn complexity_parses_strict() {
    assert_parses_strict("src/v1/complexity.dag");
}

fn ownership_parses_strict() {
    assert_parses_strict("src/v1/ownership.dag");
}

fn shared_behavioral_parses_strict() {
    assert_parses_strict("dag/std/behavioral.dag");
}

fn shared_primitives_parses_strict() {
    assert_parses_strict("dag/std/primitives.dag");
}

fn tokenizer_non_ascii_performance_regression() {
    let source = read_v2_file("src/v1/tests/fixtures/non_ascii_perf.dag");
    assert!(!source.is_ascii(), "test requires non-ASCII source file");

    let ascii_source: String = source
        .chars()
        .map(|c| if c.is_ascii() { c } else { '-' })
        .collect();
    assert!(ascii_source.is_ascii());

    let start = Instant::now();
    let _ = tokenize(&ascii_source);
    let ascii_time = start.elapsed();

    let start = Instant::now();
    let _ = tokenize(&source);
    let non_ascii_time = start.elapsed();

    let ratio = non_ascii_time.as_secs_f64() / ascii_time.as_secs_f64().max(0.001);
    eprintln!(
        "tokenize non_ascii_perf.dag: ascii={:.3}s, non-ascii={:.3}s, ratio={:.1}x",
        ascii_time.as_secs_f64(),
        non_ascii_time.as_secs_f64(),
        ratio,
    );

    assert!(
        ratio < 3.0,
        "non-ASCII tokenization is {:.1}x slower than ASCII — likely O(n²) regression in v1_rt::substring",
        ratio,
    );

    assert!(
        non_ascii_time.as_secs_f64() < 2.0,
        "tokenize took {:.3}s — budget is 2s for ~48KB fixture",
        non_ascii_time.as_secs_f64(),
    );
}

fn tokenizer_text_lookup_flat_in_file_size() {
    const LOOKUPS: usize = 1_000;
    let large_source = read_v2_file("src/v1/02_parse.dag");
    let source = tokenizer_source_ref(&large_source);
    let tail_pos = source_len(source.clone()) - 1;

    let head_walked = source_code_point_chars_walked(&source, 0, LOOKUPS);
    let tail_walked = source_code_point_chars_walked(&source, tail_pos, LOOKUPS);

    eprintln!(
        "tokenizer lookup chars walked: head={head_walked} tail={tail_walked} ({}B source, {LOOKUPS} lookups each)",
        large_source.len(),
    );

    assert_eq!(
        head_walked, LOOKUPS as u64,
        "head lookups should be one index op each"
    );
    assert_eq!(
        tail_walked, LOOKUPS as u64,
        "tail lookups should be one index op each (flat in file offset)"
    );
}

fn source_text_at_lookup_flat_in_file_size() {
    let source = read_v2_file("src/v1/tests/fixtures/non_ascii_perf.dag");
    assert!(
        !source.is_ascii(),
        "fixture must include non-ASCII so a reintroduced substring slow path would be caught"
    );
    let index = build_newline_index("lookup_flat.dag".to_string(), source.clone());
    let char_len = source.chars().count() as i64;
    let tail = char_len - 4;
    let head_span = Rc::new(SourceSpan {
        file: "lookup_flat.dag".to_string(),
        start: 0,
        end: 4,
    });
    let tail_span = Rc::new(SourceSpan {
        file: "lookup_flat.dag".to_string(),
        start: tail,
        end: tail + 4,
    });

    const LOOKUPS: usize = 200;
    let head_walked = source_text_at_chars_walked(&index, &head_span, LOOKUPS);
    let tail_walked = source_text_at_chars_walked(&index, &tail_span, LOOKUPS);

    eprintln!(
        "source_text_at chars walked: head={head_walked} tail={tail_walked} ({}B, {LOOKUPS} lookups each)",
        source.len(),
    );

    assert_eq!(head_walked, 800, "head span 0..4 × {LOOKUPS} lookups");
    assert_eq!(
        tail_walked, head_walked,
        "tail span near EOF must walk the same as head — flat in file offset"
    );
}

fn source_text_at_lookup_flat_in_file_padding() {
    const K: usize = 8;
    const SMALL_PAD: usize = 32;
    const LARGE_PAD: usize = SMALL_PAD * 10;

    let (small_source, small_spans) = name_lookup_padding_fixture(K, SMALL_PAD);
    let (large_source, large_spans) = name_lookup_padding_fixture(K, LARGE_PAD);
    let small_len = small_source.len();
    let large_len = large_source.len();
    assert!(
        large_len > small_len * 5,
        "large fixture should be >> small (got {large_len} vs {small_len} bytes)"
    );

    let small_index = build_newline_index("small_pad.dag".to_string(), small_source);
    let large_index = build_newline_index("large_pad.dag".to_string(), large_source);

    const LOOKUPS_PER_SPAN: usize = 50;
    let small_walked =
        total_source_text_at_chars_walked(&small_index, &small_spans, LOOKUPS_PER_SPAN);
    let large_walked =
        total_source_text_at_chars_walked(&large_index, &large_spans, LOOKUPS_PER_SPAN);

    eprintln!(
        "source_text_at K={K} names: small {small_len}B walked={small_walked} | large {large_len}B walked={large_walked}"
    );

    assert_eq!(
        small_walked, 1_600,
        "K={K} names × 4 chars × {LOOKUPS_PER_SPAN}"
    );
    assert_eq!(
        large_walked, small_walked,
        "10× padding must not change source_text_at work — flat in file length"
    );
}

fn tokenizer_scales_linearly_with_file_size() {
    let small_source = read_v2_file("src/v1/ownership.dag"); // ~23KB
    let large_source = read_v2_file("src/v1/02_parse.dag"); // ~271KB

    let _ = tokenize(&small_source);
    let _ = tokenize(&large_source);

    let (small_time, small_count) = median_tokenize_secs(&small_source);
    let (large_time, large_count) = median_tokenize_secs(&large_source);

    let size_ratio = large_source.len() as f64 / small_source.len() as f64;
    let time_ratio = large_time / small_time.max(0.001);

    eprintln!(
        "small: {}B, {} tokens, {:.3}s (median of 5) | large: {}B, {} tokens, {:.3}s (median of 5) | size ratio: {:.1}x, time ratio: {:.1}x",
        small_source.len(), small_count, small_time,
        large_source.len(), large_count, large_time,
        size_ratio, time_ratio,
    );

    const LINEAR_MARGIN: f64 = 3.2;
    assert!(
        time_ratio < size_ratio * LINEAR_MARGIN,
        "tokenization appears super-linear: size ratio {:.1}x but time ratio {:.1}x (expected < {:.1}x)",
        size_ratio,
        time_ratio,
        size_ratio * LINEAR_MARGIN,
    );
}

fn tokenizer_scanning_scales_linearly() {
    let small_source = read_v2_file("src/v1/ownership.dag");
    let large_source = read_v2_file("src/v1/02_parse.dag");

    let _ = tokenize(&small_source);
    let _ = tokenize(&large_source);

    let (small_time, small_count) = median_tokenize_secs(&small_source);
    let (large_time, large_count) = median_tokenize_secs(&large_source);

    let size_ratio = large_source.len() as f64 / small_source.len() as f64;
    let time_ratio = large_time / small_time.max(0.001);

    eprintln!(
        "scan-only: small: {}B, {} tokens, {:.3}s (median of 5) | large: {}B, {} tokens, {:.3}s (median of 5) | size ratio: {:.1}x, time ratio: {:.1}x",
        small_source.len(), small_count, small_time,
        large_source.len(), large_count, large_time,
        size_ratio, time_ratio,
    );

    const LINEAR_MARGIN: f64 = 3.2;
    assert!(
        time_ratio < size_ratio * LINEAR_MARGIN,
        "scanning appears super-linear: size ratio {:.1}x but time ratio {:.1}x (expected < {:.1}x)",
        size_ratio,
        time_ratio,
        size_ratio * LINEAR_MARGIN,
    );
}

fn parser_scales_linearly_with_token_count() {
    let small_source = read_v2_file("src/v1/ownership.dag");
    let large_source = read_v2_file("src/v1/02_parse.dag");

    let tokenize_for_parse = |source: String| {
        v1_compiler::v1_compiler_tokenize::tokenize_module(
            source,
            "test.dag".to_string(),
            v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment(),
        )
    };
    let small_tokens = tokenize_for_parse(small_source);
    let large_tokens = tokenize_for_parse(large_source);

    let start = Instant::now();
    let _small_result =
        v1_compiler::v1_compiler_parse::parse(small_tokens.clone(), Rc::new(im::HashMap::new()));
    let small_time = start.elapsed();

    let start = Instant::now();
    let _large_result =
        v1_compiler::v1_compiler_parse::parse(large_tokens.clone(), Rc::new(im::HashMap::new()));
    let large_time = start.elapsed();

    let token_ratio = large_tokens.tokens.len() as f64 / small_tokens.tokens.len() as f64;
    let time_ratio = large_time.as_secs_f64() / small_time.as_secs_f64().max(0.001);

    eprintln!(
        "parse: small: {} tokens, {:.3}s | large: {} tokens, {:.3}s | token ratio: {:.1}x, time ratio: {:.1}x",
        small_tokens.tokens.len(), small_time.as_secs_f64(),
        large_tokens.tokens.len(), large_time.as_secs_f64(),
        token_ratio, time_ratio,
    );

    assert!(
        time_ratio < token_ratio * 2.0,
        "parsing appears super-linear: token ratio {:.1}x but time ratio {:.1}x (expected < {:.1}x)",
        token_ratio, time_ratio, token_ratio * 2.0,
    );
}

fn tokenizer_smoke() {
    let tokens = tokenize("fn add(a: Int) -> Int { a }");
    assert!(!tokens.is_empty(), "should produce at least one token");
}

fn tokenizer_empty_input() {
    let tokens = tokenize("");
    assert!(
        !tokens.is_empty(),
        "empty input should still produce Eof token"
    );
}

fn tokenizer_keywords() {
    let tokens = tokenize("module fn type import data");
    assert!(
        tokens.len() >= 5,
        "should produce at least 5 keyword tokens, got {}",
        tokens.len()
    );
}

fn tokenizer_two_char_operators() {
    let tokens = tokenize("== -> => !=");
    assert!(
        tokens.len() >= 4,
        "should produce at least 4 operator tokens, got {}",
        tokens.len()
    );
}

fn tokenizer_scans_pipe_arrow() {
    let tokens = tokenize("items |> count");
    assert!(
        tokens
            .iter()
            .any(|t| matches!(t.shape, TokenShape::ShPipeArrow)),
        "should contain PipeArrow token"
    );
}

fn tokenizer_scans_null_coalesce() {
    let tokens = tokenize("x ?? y");
    assert!(
        tokens
            .iter()
            .any(|t| matches!(t.shape, TokenShape::ShNullCoalesce)),
        "should contain NullCoalesce token"
    );
}

fn tokenize_produces_correct_kinds() {
    let tokens = tokenize("fn add(a: Int) -> Int { a }");
    assert!(
        tokens
            .iter()
            .any(|t| matches!(t.shape, TokenShape::ShKeyword) && t.text == "fn"),
        "should contain keyword 'fn' token"
    );
    assert!(
        tokens
            .iter()
            .any(|t| matches!(t.shape, TokenShape::ShIdent)),
        "should contain Ident token"
    );
}

fn parser_e2e() {
    let result = parse_source("module test");
    assert!(result.error.is_none(), "should parse 'module test'");
    let module = result.module.as_ref().expect("should produce module");
    assert_eq!(module.name, "test");
}

fn uppercase_condition_does_not_consume_then_branch_as_record_literal() {
    let source = "module test\nfn choose(flag: Bool) -> Int {\n  if Present { 1 } else { 2 }\n}";
    let result = parse_source(source);
    assert!(
        result.error.is_none(),
        "uppercase condition should leave the following brace for the then-branch: {:?}",
        result.error
    );
}

fn uppercase_rhs_condition_does_not_consume_then_branch_as_record_literal() {
    let source =
        "module test\nfn choose(flag: Bool) -> Int {\n  if flag == Present { 1 } else { 2 }\n}";
    let result = parse_source(source);
    assert!(
        result.error.is_none(),
        "uppercase condition RHS should leave the following brace for the then-branch: {:?}",
        result.error
    );
}

fn parse_real_source() {
    let source =
        "module test\ntype Foo { x: Int }\ntype Bar = Foo\nfn identity(x: Int) -> Int { x }";
    let result = parse_source(source);
    assert!(result.error.is_none(), "should parse multi-item source");
    let module = result.module.as_ref().expect("should produce module");
    assert!(!module.children.is_empty(), "should have items");
}

fn parse_fold_with_fn_lambda() {
    let source = r#"module test
fn transform(items: List<Int>) -> List<Int> {
  fold(items, [], fn(acc, item) {
    append(acc, items: item)
  })
}"#;
    let result = parse_source(source);
    assert!(result.error.is_none(), "fold with fn lambda should parse");
}

fn parse_fn_lambda_in_call_arg() {
    let source = "module test\nfn transform(items: List<Int>) -> List<Int> {\n  fold(init: [], f: fn(acc, item) {\n    append(acc, items: item)\n  })\n}";
    let result = parse_source(source);
    assert!(
        result.error.is_none(),
        "fn lambda in call arg should parse: {:?}",
        result.error
    );
}

fn gist_transitive_closure_parse() {
    let files = [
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
    ];
    for path in &files {
        assert_parses_strict(path);
    }
}

fn keyword_as_field_name_allowed() {
    let keywords = [
        "type",
        "fn",
        "func",
        "module",
        "import",
        "service",
        "resource",
        "data",
        "interface",
        "pipeline",
        "pattern",
        "profile",
        "let",
        "return",
        "match",
        "if",
        "else",
        "for",
        "in",
        "where",
        "with",
        "capability",
        "operation",
        "input",
        "output",
        "idempotent",
        "readonly",
        "hermetic",
    ];
    for kw in &keywords {
        let source = format!("module test\ntype Rec {{ {}: String }}", kw);
        let result = parse_source(&source);
        assert!(
            result.error.is_none(),
            "keyword '{}' should be allowed as field name, got error: {:?}",
            kw,
            result
                .error
                .as_ref()
                .map(|e| { diagnostic_to_message(e.diagnostic.clone()) })
        );
    }
}

fn keyword_as_field_name_forbidden() {
    let forbidden = ["true", "false", "none", "null", "acquire", "release"];
    for kw in &forbidden {
        let source = format!("module test\ntype Rec {{ {}: String }}", kw);
        let result = parse_source(&source);
        assert!(
            result.error.is_some(),
            "keyword '{}' should NOT be allowed as field name, but parse succeeded",
            kw,
        );
    }
}

// =============================================================================================
// THE ONE-CONVERSION CONTROL -- roadmap row `v1-source-chars-converted-once`
// (debt-payoff, owner parse; carrier src/v1/01_tokenize.dag).
//
// WHAT THE ROW CLAIMS: v1 tokenization and newline-index construction each converted the same
// source text to characters, so every ingested file paid that conversion twice. The fix converts
// once, in the lex, and the newline index is folded over the characters carried out on the lexical
// artifact (`V1LexArtifact::source_chars` -> `v1_std_core::newline_index_from_chars`).
//
// WHY A COUNT, AND NOT A VALUE OR A POINTER: `chars` is a pure function of the text, so the fixed
// route and the defective one answer IDENTICAL values -- no value-level pin can tell "the index
// consumed the lex's characters" from "the index converted the text again", and a witness built only
// on values cannot go RED at a production-only revert (gunbc.design_argument::fail_closed).
// Allocation identity was tried first and cannot reach the route either: the ingest route publishes
// `FrontendAccum { parse_results, module_inputs, newline_indices, intern_table, occurrence_allocator }`
// and `Token` is `{ text, span, shape }`, so nothing published carries the lex's list -- a witness
// comparing the route's index with the list from its OWN `tokenize_artifact` call was comparing two
// different conversions and refused at the fixed head. Publishing the artifact so a test could see it
// would be a production field whose only reader is the test. What CAN discriminate is how many times
// the route converted, so claim (c) counts conversions at the two sites that convert, through the
// registered measurement builtin `record_host_text_chars_conversion` (see claim (c)'s comment for its
// homes). It rides the existing `text_lookup_work_counter` feature and emits to nothing without it;
// claim (c) calibrates the instrument before it trusts a reading, so a build without the feature
// refuses rather than passing on a zero.
//
// WHY THESE FIXTURES AND NOT THE CORPUS: the control is about the SHAPES under which a converted
// character list could diverge from the text it came from -- line breaks inside and at the edges,
// a carriage return before each line feed, code points above ASCII, and the empty source -- and
// nothing else. A corpus sweep would measure the same property once per file at no added verdict
// (gunbc.design_argument::minimize_redundancy), so this is bounded by design: five files.
//
// HOW TO RUN IT (the feature is what makes the counter non-constant):
//   cargo build --release -p v1-compiler --features text_lookup_work_counter \
//     --bin parse_witness --target-dir target
//   target/release/parse_witness --suite source_chars
// Executed by hand as this row's acceptance evidence; gunbc CI executes no claims, and this suite
// is in neither `floor` nor `perf` nor `all`, so no existing claim's contents moved.

/// One fixture: the file name it is ingested under, its bytes, and whether the route is EXPECTED
/// to parse it. `expected_parse` is asserted, not assumed: a fixture that silently stopped parsing
/// would shrink the work the route does without failing a claim.
struct SourceCharsFixture {
    file: &'static str,
    source: &'static str,
    expected_parse: bool,
}

fn source_chars_fixtures() -> Vec<SourceCharsFixture> {
    vec![
        SourceCharsFixture {
            file: "sc_multiline.dag",
            source: "module sc_multiline\n\nfn one() -> Int { 1 }\n\nfn two() -> Int { 2 }\n\nfn three() -> Int { 3 }\n",
            expected_parse: true,
        },
        SourceCharsFixture {
            file: "sc_crlf.dag",
            source: "module sc_crlf\r\n\r\nfn four() -> Int { 4 }\r\n\r\nfn five() -> Int { 5 }\r\n",
            // MEASURED, not assumed: the route REFUSES this source. The lexer does not skip a bare
            // carriage return, so the parser meets a `\r` token where an item declaration belongs and
            // answers `ParseError { message: "expected item declaration (alias, type, fn, service,
            // resource, data, extern, pattern, interface)", span: { file: "sc_crlf.dag", start: 14,
            // end: 15 } }` — main's behaviour, unchanged by this row (the parse stage is untouched
            // here, and claim (b) pins that the newline index over these bytes is identical to the
            // two-conversion construction, which is what this fixture is in the suite FOR: a `\r\n`
            // pair must count as one line break, not two). Recorded as an observation on the PR.
            expected_parse: false,
        },
        SourceCharsFixture {
            file: "sc_non_ascii.dag",
            source: "module sc_non_ascii\n\ndata note: String = \"\u{1f7e1} section \u{00df} \u{65e5}\u{672c}\u{8a9e}\"\n\nfn six() -> Int { 6 }\n",
            expected_parse: true,
        },
        SourceCharsFixture {
            file: "sc_empty.dag",
            source: "",
            expected_parse: false,
        },
        SourceCharsFixture {
            file: "sc_trailing_newline.dag",
            source: "module sc_trailing_newline\n\nfn seven() -> Int { 7 }\n\n\n",
            expected_parse: true,
        },
    ]
}

/// The ONE digest used by this suite: the rows of a control, each terminated so a boundary between
/// rows cannot be forged by moving a character from one row to the next.
fn source_chars_digest(rows: &[String]) -> String {
    use sha2::{Digest, Sha256};
    let mut hasher = Sha256::new();
    for row in rows {
        hasher.update(row.as_bytes());
        hasher.update([0u8]);
    }
    hex::encode(hasher.finalize())
}

fn token_rows(tokens: &im::Vector<Rc<Token>>) -> Vec<String> {
    tokens
        .iter()
        .map(|token| {
            format!(
                "{:?}\t{}\t{}\t{}\t{:?}",
                token.text, token.span.file, token.span.start, token.span.end, token.shape
            )
        })
        .collect()
}

fn newline_index_rows(index: &v1_compiler::v1_std_core::NewlineIndex) -> Vec<String> {
    vec![
        format!("file\t{}", index.file),
        format!("offsets\t{:?}", index.offsets),
        format!("char_codes\t{:?}", index.char_codes),
    ]
}

/// The ingest route itself -- the production function the row's handback is about, not a stand-in
/// for it: one call ingests every fixture, exactly as the front end ingests a batch.
fn source_chars_ingest(fixtures: &[SourceCharsFixture]) -> Rc<FrontendAccum> {
    let sources: im::Vector<Rc<SourceFile>> = fixtures
        .iter()
        .map(|fixture| {
            Rc::new(SourceFile {
                path: fixture.file.to_string(),
                content: fixture.source.to_string(),
            })
        })
        .collect();
    parse_frontend_files(
        Rc::new(sources),
        v1_compiler::v1_std_core::empty_intern_table(),
        v1_compiler::std_occurrence_identity::occurrence_id_allocator_initial(),
    )
}

/// The pinned token digests, one per fixture. Provenance: measured by THIS suite on the fixed
/// tree, and re-measured by the same suite on the pre-fix tree at the probe commit
/// red-control/v1-source-chars-converted-once -- where claims (a) and (b) must pass against these
/// same constants. That pair, not the pinning, is what makes "tokens and newline indices identical
/// before and after" a checked fact; a change to what the lex produces moves one of these and
/// refuses this suite (the row's out_of_scope is "Changing token or index semantics").
fn golden_token_digest(file: &str) -> &'static str {
    match file {
        "sc_multiline.dag" => "6971944d5ffc4ed976fcb0dfc0e801d76552b9606b4e2eda30e99e15adc03ca5",
        "sc_crlf.dag" => "f715de0f31b1b182505522ae340bf2adaee9be434be888399792293d9b852930",
        "sc_non_ascii.dag" => "f759389d4541aad29a2bee56367623be1767093007a3d163af47555499e56546",
        "sc_empty.dag" => "7d3514590746b4ea07302b5ccb207ead8ec3e1a751ced21d9840b85532b257e2",
        "sc_trailing_newline.dag" => {
            "ecbc54f838832c04afb864902988221559031509bb5617f6bd7f3e026979c94d"
        }
        other => panic!("no golden token digest is pinned for {other}"),
    }
}

/// The pinned newline-index digests, same provenance as the token goldens: offsets and character
/// codes per file.
fn golden_newline_index_digest(file: &str) -> &'static str {
    match file {
        "sc_multiline.dag" => "4efb9f726c93a7262c39c1bde04120b93a4b671e6cba1c3f754494a2884b25e0",
        "sc_crlf.dag" => "79899d8b38104b1ea2e2b7076b9108507440eec802ad5b1598e779e7acd37b63",
        "sc_non_ascii.dag" => "2765cd38f3fcdaf42cbb8662e2eb3dda9c2816a0585488acc6262d83bcbd74bb",
        "sc_empty.dag" => "fe391189809423be745391f1f1e42fb5486c4b2994a2a3e0cff4beedb8d7a4cb",
        "sc_trailing_newline.dag" => {
            "67ec2e5dc6c31f7822544a5b5195a4e2646cdde70928fae758a7df98583d3bdf"
        }
        other => panic!("no golden newline-index digest is pinned for {other}"),
    }
}

/// CLAIM (a) -- TOKENS IDENTICAL BEFORE AND AFTER. The tokens the ingest route parses are the
/// artifact's, so the artifact's tokens are what "before" and "after" must agree on.
///
/// Every fixture is measured before the claim refuses: a claim that stopped at the first fixture
/// would report one digest per run, and the digests it pins are read off the tree, not guessed.
fn source_chars_tokens_identical() {
    let mut mismatched: Vec<String> = Vec::new();
    for fixture in source_chars_fixtures() {
        let artifact = v1_compiler::v1_compiler_tokenize::tokenize_artifact(
            fixture.source.to_string(),
            fixture.file.to_string(),
            v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment(),
        );
        let measured = source_chars_digest(&token_rows(&artifact.tokens));
        let golden = golden_token_digest(fixture.file);
        eprintln!(
            "MEASURE source_chars_tokens_identical {}: digest {measured} ({} tokens), pinned {golden}",
            fixture.file,
            artifact.tokens.len()
        );
        if measured != golden {
            mismatched.push(format!(
                "{}: the lex changed its tokens: digest {measured}, pinned {golden} ({} tokens)",
                fixture.file,
                artifact.tokens.len()
            ));
        } else {
            eprintln!(
                "PASS source_chars_tokens_identical {}: {} tokens, digest {}",
                fixture.file,
                artifact.tokens.len(),
                &measured[..16]
            );
        }
    }
    if !mismatched.is_empty() {
        panic!("{}", mismatched.join("\n"));
    }
}

/// CLAIM (b) -- NEWLINE INDICES IDENTICAL BEFORE AND AFTER, AND EQUAL TO THE TWO-CONVERSION
/// RESULT. Two readings, both required:
///   b1 the index the ROUTE produced equals the result of the two-conversion construction
///      `build_newline_index(file, source)` (the wrapper that converts its own text), and
///   b2 it equals the index folded over THAT file's own characters, and over the characters the
///      lex converted -- one list, read by both consumers.
fn source_chars_newline_indices_identical() {
    let fixtures = source_chars_fixtures();
    let accum = source_chars_ingest(&fixtures);
    if accum.newline_indices.len() != fixtures.len() {
        panic!(
            "the route produced {} newline indices for {} files",
            accum.newline_indices.len(),
            fixtures.len()
        );
    }
    let mut refused: Vec<String> = Vec::new();
    for (position, fixture) in fixtures.iter().enumerate() {
        let route_index = &accum.newline_indices[position];
        let two_conversion =
            build_newline_index(fixture.file.to_string(), fixture.source.to_string());
        if route_index.offsets != two_conversion.offsets
            || route_index.char_codes != two_conversion.char_codes
        {
            refused.push(format!(
                "{}: the route's newline index differs from the two-conversion result: route offsets {:?} char_codes {:?}, two-conversion offsets {:?} char_codes {:?}",
                fixture.file,
                route_index.offsets,
                route_index.char_codes,
                two_conversion.offsets,
                two_conversion.char_codes
            ));
        }
        let artifact = v1_compiler::v1_compiler_tokenize::tokenize_artifact(
            fixture.source.to_string(),
            fixture.file.to_string(),
            v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment(),
        );
        if route_index.char_codes != artifact.source_chars {
            refused.push(format!(
                "{}: the index's characters are not the characters the lex converted",
                fixture.file
            ));
        }
        let measured = source_chars_digest(&newline_index_rows(route_index));
        let golden = golden_newline_index_digest(fixture.file);
        eprintln!(
            "MEASURE source_chars_newline_indices_identical {}: digest {measured} ({} offsets, {} characters, route==two-conversion==lex's own characters), pinned {golden}",
            fixture.file,
            route_index.offsets.len(),
            route_index.char_codes.len()
        );
        if measured != golden {
            refused.push(format!(
                "{}: the newline index changed: digest {measured}, pinned {golden}",
                fixture.file
            ));
        } else {
            eprintln!(
                "PASS source_chars_newline_indices_identical {}: {} offsets, {} characters, digest {}",
                fixture.file,
                route_index.offsets.len(),
                route_index.char_codes.len(),
                &measured[..16]
            );
        }
    }
    if !refused.is_empty() {
        panic!("{}", refused.join("\n"));
    }
}

/// CLAIM (c) -- ONE CONVERSION PER SOURCE FILE ON THE INGEST ROUTE.
///
/// WHAT IT HAS TO SEE, AND WHY ONLY A COUNT CAN. `chars` is a pure function of the text, so a route
/// that folds the newline index over the lex's converted list and a route that converts the text
/// again publish EQUAL values: claims (a) and (b) can pin those values but cannot tell the two
/// routes apart, and no pinning makes them able to. The other candidate was allocation identity
/// (`Rc::ptr_eq` on the index's list against the lex's) -- first draft, then dropped: nothing the
/// ingest route publishes carries the lex's list. `parse_frontend_files` publishes
/// `FrontendAccum { parse_results, module_inputs, newline_indices, intern_table, occurrence_allocator }`
/// and `Token` is `{ text, span, shape }`; `SourceRef.source_chars` exists inside the lex and is not
/// published with the tokens, so a witness holding its own `tokenize_artifact` answer is holding a
/// DIFFERENT conversion, and the pointer test refused at the fixed head on every fixture. Publishing
/// the artifact to make it observable would be a production field whose only reader is the test.
/// So the claim counts the conversions, at the two sites that can convert host text into characters:
/// the lex (`tokenize_artifact` in src/v1/01_tokenize.dag, the one conversion the route should pay
/// per file) and the text-input wrapper (`build_newline_index` in src/v1/00_core.dag, which converts
/// because it is handed text). One conversion per file is the handback; two per file is the probe.
///
/// THE COUNTER IS A REGISTERED BUILTIN, NOT A TEST-LOCAL HACK. `record_host_text_chars_conversion()`
/// is a zero-argument, Unit-result measurement effect following `record_source_chars_index_lookup`
/// home for home -- the builtin signature table (src/v1/04_method.dag), the primitive registry's
/// free-call names (dag/std/primitives.dag), the Rust emit recipe's bridge row
/// (dag/extdeps/languages/rust/emit.dag), its egress disposition
/// (dag/gunbc/primitive_egress/dispositions_text.dag, category MeasurementEffect), the interpreter's
/// dispatch roster (dag/gunbc/v1/v1_interpreter_primitive_surface.dag) and the emitted body
/// (src/v1/runtime_rust.dag). It lives in the SAME existing `text_lookup_work_counter` cargo feature
/// as the four walkers above, so with the feature off the emitted call is an empty function and the
/// seed pays nothing. THIS SUITE IS THAT COUNTER'S ONLY CONSUMER, which is what the row in the
/// egress dispositions names.
fn source_chars_ingest_converts_once() {
    let fixtures = source_chars_fixtures();

    // CALIBRATION, not a fallback. A count of zero would otherwise mean either "the route converted
    // nothing" or "this binary was built without the instrument, so every count reads zero" — and a
    // zero from the second cause would PASS this claim, because a route that converted everything
    // twice also differs from zero. So the claim first asks the instrument to count a conversion it
    // can see: the text-input wrapper on one string. Nothing is asserted about the route before the
    // instrument has answered with the one reading that construction can have.
    reset_host_text_chars_conversions();
    let _ = build_newline_index(
        "source_chars_calibration.dag".to_string(),
        "module calibration\n".to_string(),
    );
    let calibration = take_host_text_chars_conversions();
    if calibration != 1 {
        panic!(
            "source_chars_ingest_converts_once: the conversion instrument did not answer -- building \
             the newline index over one text source counted {calibration} conversions, and one is the \
             only honest reading of a wrapper that converts what it is handed. Rebuild this witness \
             with the existing instrument feature: cargo build --release -p v1-compiler --features \
             text_lookup_work_counter --bin parse_witness",
        );
    }

    reset_host_text_chars_conversions();
    let accum = source_chars_ingest(&fixtures);
    let conversions = take_host_text_chars_conversions();

    let mut refused: Vec<String> = Vec::new();
    if accum.newline_indices.len() != fixtures.len() {
        panic!(
            "the route published {} newline indices for {} fixture sources; it publishes exactly one \
             per source file, so pairing one conversion per file with the file count would be unfounded",
            accum.newline_indices.len(),
            fixtures.len()
        );
    }
    if conversions != fixtures.len() as u64 {
        refused.push(format!(
            "the ingest route converted its {} fixture sources to characters {} times: one conversion \
             per source file is the handback, so a route that pays {} either converts a source its lex \
             already converted or skipped a conversion the route owes",
            fixtures.len(),
            conversions,
            conversions
        ));
    } else {
        eprintln!(
            "PASS source_chars_ingest_converts_once: {} fixture sources ingested, {} conversions \
             counted at the lex and the newline-index wrapper -- one per file",
            fixtures.len(),
            conversions
        );
    }

    for (position, fixture) in fixtures.iter().enumerate() {
        // The standalone module reader also indexes the lexer's characters.
        // Count each file separately so a skipped parse cannot mask a double conversion.
        reset_host_text_chars_conversions();
        let read = v1_compiler::module_path_index::parsed_dag_file::parse_dag_content_checked(
            fixture.source,
            fixture.file,
        );
        let count = take_host_text_chars_conversions();
        if count != 1 || read.is_ok() != fixture.expected_parse {
            refused.push(format!(
                "{}: standalone parse converted the source {count} times, expected one. Expected success {}, got {:?}",
                fixture.file, fixture.expected_parse, read.err()
            ));
        }

        let parsed = &accum.parse_results[position];
        let parsed_ok = parsed.error.is_none() && parsed.module.is_some();
        if parsed_ok != fixture.expected_parse {
            refused.push(format!(
                "{}: expected_parse {} but the route answered error={} module={}{}",
                fixture.file,
                fixture.expected_parse,
                parsed.error.is_some(),
                parsed.module.is_some(),
                parsed
                    .error
                    .as_ref()
                    .map(|e| format!(" diagnostic {:?}", e.diagnostic))
                    .unwrap_or_default()
            ));
        }
    }
    if !refused.is_empty() {
        panic!("{}", refused.join("\n"));
    }
}

fn floor_suite() -> Vec<WitnessCase> {
    vec![
        ("fn_lambda_syntax", fn_lambda_syntax),
        ("pipe_syntax", pipe_syntax),
        ("multi_stmt_if_body", multi_stmt_if_body),
        ("match_with_variant_construct", match_with_variant_construct),
        ("fold_with_fn_lambda_and_pipe", fold_with_fn_lambda_and_pipe),
        ("nested_match_with_pipe", nested_match_with_pipe),
        ("implicit_block_match_arms", implicit_block_match_arms),
        (
            "typecheck_match_with_itemresult",
            typecheck_match_with_itemresult,
        ),
        ("parse_generic_fn", parse_generic_fn),
        ("parse_multi_type_param_fn", parse_multi_type_param_fn),
        ("parse_fn_expression_body", parse_fn_expression_body),
        (
            "parse_fn_brace_body_still_accepted",
            parse_fn_brace_body_still_accepted,
        ),
        (
            "item_ident_spans_point_at_identifiers_not_keywords",
            item_ident_spans_point_at_identifiers_not_keywords,
        ),
        (
            "module_node_ident_is_populated_by_parser",
            module_node_ident_is_populated_by_parser,
        ),
        (
            "type_alias_rhs_ident_span_points_at_authored_type_name",
            type_alias_rhs_ident_span_points_at_authored_type_name,
        ),
        (
            "type_param_spans_point_at_identifiers_not_delimiters",
            type_param_spans_point_at_identifiers_not_delimiters,
        ),
        ("stack_parses_strict", stack_parses_strict),
        ("core_parses_strict", core_parses_strict),
        ("tokenize_parses_strict", tokenize_parses_strict),
        ("parse_parses_strict", parse_parses_strict),
        ("resolve_parses_strict", resolve_parses_strict),
        ("typecheck_parses_strict", typecheck_parses_strict),
        ("emit_parses_strict", emit_parses_strict),
        ("pipeline_parses_strict", pipeline_parses_strict),
        ("artifact_parses_strict", artifact_parses_strict),
        ("complexity_parses_strict", complexity_parses_strict),
        ("ownership_parses_strict", ownership_parses_strict),
        (
            "shared_behavioral_parses_strict",
            shared_behavioral_parses_strict,
        ),
        (
            "shared_primitives_parses_strict",
            shared_primitives_parses_strict,
        ),
        ("tokenizer_smoke", tokenizer_smoke),
        ("tokenizer_empty_input", tokenizer_empty_input),
        ("tokenizer_keywords", tokenizer_keywords),
        ("tokenizer_two_char_operators", tokenizer_two_char_operators),
        ("tokenizer_scans_pipe_arrow", tokenizer_scans_pipe_arrow),
        (
            "tokenizer_scans_null_coalesce",
            tokenizer_scans_null_coalesce,
        ),
        (
            "tokenize_produces_correct_kinds",
            tokenize_produces_correct_kinds,
        ),
        ("parser_e2e", parser_e2e),
        (
            "uppercase_condition_does_not_consume_then_branch_as_record_literal",
            uppercase_condition_does_not_consume_then_branch_as_record_literal,
        ),
        (
            "uppercase_rhs_condition_does_not_consume_then_branch_as_record_literal",
            uppercase_rhs_condition_does_not_consume_then_branch_as_record_literal,
        ),
        ("parse_real_source", parse_real_source),
        ("parse_fold_with_fn_lambda", parse_fold_with_fn_lambda),
        ("parse_fn_lambda_in_call_arg", parse_fn_lambda_in_call_arg),
        (
            "gist_transitive_closure_parse",
            gist_transitive_closure_parse,
        ),
        (
            "keyword_as_field_name_allowed",
            keyword_as_field_name_allowed,
        ),
        (
            "keyword_as_field_name_forbidden",
            keyword_as_field_name_forbidden,
        ),
    ]
}

fn perf_suite() -> Vec<WitnessCase> {
    vec![
        (
            "tokenizer_non_ascii_performance_regression",
            tokenizer_non_ascii_performance_regression,
        ),
        (
            "tokenizer_text_lookup_flat_in_file_size",
            tokenizer_text_lookup_flat_in_file_size,
        ),
        (
            "source_text_at_lookup_flat_in_file_size",
            source_text_at_lookup_flat_in_file_size,
        ),
        (
            "source_text_at_lookup_flat_in_file_padding",
            source_text_at_lookup_flat_in_file_padding,
        ),
        (
            "tokenizer_scales_linearly_with_file_size",
            tokenizer_scales_linearly_with_file_size,
        ),
        (
            "tokenizer_scanning_scales_linearly",
            tokenizer_scanning_scales_linearly,
        ),
        (
            "parser_scales_linearly_with_token_count",
            parser_scales_linearly_with_token_count,
        ),
    ]
}

fn source_chars_suite() -> Vec<WitnessCase> {
    vec![
        (
            "source_chars_tokens_identical",
            source_chars_tokens_identical,
        ),
        (
            "source_chars_newline_indices_identical",
            source_chars_newline_indices_identical,
        ),
        (
            "source_chars_ingest_converts_once",
            source_chars_ingest_converts_once,
        ),
    ]
}

fn all_suite() -> Vec<WitnessCase> {
    let mut tests = floor_suite();
    tests.extend(perf_suite());
    tests
}

fn run_suite(tests: &[WitnessCase]) -> ExitCode {
    for (name, test) in tests {
        let result = std::panic::catch_unwind(std::panic::AssertUnwindSafe(test));
        if result.is_err() {
            return fail(format!("{name} panicked"));
        }
    }
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let suite = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "--suite".to_string());
    let suite_name = if suite == "--suite" {
        std::env::args()
            .nth(2)
            .unwrap_or_else(|| "floor".to_string())
    } else {
        suite
    };

    let tests: Vec<WitnessCase> = match suite_name.as_str() {
        "floor" => floor_suite(),
        "perf" => perf_suite(),
        "source_chars" => source_chars_suite(),
        "all" => all_suite(),
        other => {
            return fail(format!(
                "unknown suite {other:?}; expected floor|perf|source_chars|all"
            ))
        }
    };

    run_suite(&tests)
}
