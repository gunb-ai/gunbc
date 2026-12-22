//! red_control witnesses for `full-path-direct-read` slice 1
//! (gunbc.plans.names_without_imports, PR 2 of the import-cut series; lands with
//! full-path-direct-read / v1-one-type-checker / the v1 part of
//! declaration-identity-switchover).
//!
//! The kind (manager-approved, msg_5f15b4c4): full-path type references in ANNOTATION
//! positions. The rule: the annotation's full path is read from the declaration census
//! DIRECTLY - one provider, one answer - and nothing else answers it. Three verdicts:
//! Found (the census has exactly one declaration under this full path and it is a type),
//! Missing (no declaration under this full path - refused even when some OTHER module
//! declares a name with the same last segment; the chain fallback that could answer from
//! a bare-name search is the hole), and WrongKind (the census has a declaration under
//! this path but it is not a type - e.g. a function; naming the kind found).
//!
//! Accepted twins carry the SAME shape with the annotation pointing at a real type
//! declaration under that exact full path, compiled beside the same decoys, so each
//! refusal is pinned to the missing/wrong-kind fact and not to qualification itself.

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_std_core::{diagnostic_to_message, is_error_diagnostic};

fn src(path: &str, content: &str) -> Rc<SourceFile> {
    Rc::new(SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    })
}

/// B5: a refusal is pinned to ONE OCCURRENCE, not to "some span is present". The expected
/// position is computed here from the authored source text - never from the compiler's answer -
/// as the offset range of `authored` in `file`; the diagnostic's own span must equal it. The
/// located position comes from `v1_compiler::v1_std_core::located_span_of` (the `locate_span` /
/// `byte_to_line_col` authority behind the CLI's printed positions), on the run's own
/// `source_indices`.
///
/// `phrase` narrows which diagnostics count as THE refusal ("" = any error naming `needle`).
/// `pin_end` compares the span's end as well as its start; a diagnostic that belongs to a use
/// site carrying type arguments pins the start only, because its authored head text and the
/// node's own span end differ by the argument list by design.
fn refusal_located_in(
    sources: &[Rc<SourceFile>],
    requested: Option<&[&str]>,
    file: &str,
    needle: &str,
    phrase: &str,
    authored: &str,
    pin_end: bool,
) {
    let resolved = match requested {
        None => {
            v1_compiler::v1_compiler_compile::compile_to_resolved(Rc::new(sources.to_vec().into()))
        }
        Some(requested) => {
            let mut options =
                (*v1_compiler::v1_compiler_compile::default_compile_pipeline_options()).clone();
            options.declaration_scope = Rc::new(
                v1_compiler::v1_compiler_infer::DeclarationScope::ReachableFrom {
                    requested: Rc::new(im::Vector::from(
                        requested
                            .iter()
                            .map(|s| s.to_string())
                            .collect::<Vec<String>>(),
                    )),
                },
            );
            v1_compiler::v1_compiler_compile::compile_to_resolved_with_options(
                Rc::new(sources.to_vec().into()),
                Rc::new(options),
            )
        }
    };
    let hits: Vec<_> = resolved
        .diagnostics
        .iter()
        .filter(|d| v1_compiler::v1_std_core::is_error_diagnostic(d.diagnostic.clone()))
        .filter(|d| {
            let m = v1_compiler::v1_std_core::diagnostic_to_message(d.diagnostic.clone());
            m.contains(needle) && (phrase.is_empty() || m.contains(phrase))
        })
        .collect();
    let content = sources
        .iter()
        .find(|src| src.path.ends_with(file))
        .unwrap_or_else(|| panic!("this row authors no source named {file}"))
        .content
        .clone();
    assert!(
        !authored.is_empty(),
        "a witness row pins a non-empty authored annotation text"
    );
    let chars: Vec<char> = content.chars().collect();
    let want: Vec<char> = authored.chars().collect();
    let occurrences: Vec<usize> = (0..=chars.len().saturating_sub(want.len()))
        .filter(|i| chars[*i..*i + want.len()] == want[..])
        .collect();
    assert!(
        !occurrences.is_empty(),
        "the authored annotation text {authored:?} must appear in {file}; the row is miswritten"
    );
    assert_eq!(
        hits.len(),
        occurrences.len(),
        "one refusal per authored occurrence of {authored:?} in {file}, and no more; \
         refusal texts {hits:?}"
    );
    let mut observed: Vec<(i64, i64)> = Vec::new();
    for d in &hits {
        let span = v1_compiler::v1_std_core::diagnostic_to_span(d.diagnostic.clone());
        assert!(
            span.file.ends_with(file),
            "the refusal naming {needle:?} must be located in {file}, got {}",
            span.file
        );
        let at = v1_compiler::v1_std_core::located_span_of(
            span.clone(),
            resolved.source_indices.clone(),
        )
        .unwrap_or_else(|| {
            panic!(
                "the refusal naming {needle:?} in {} is unlocated; a witness refusal names its author",
                span.file
            )
        });
        assert_eq!(at.file, span.file, "a located refusal keeps its file");
        observed.push((span.start, span.end));
    }
    let expected: Vec<(i64, i64)> = occurrences
        .iter()
        .map(|o| (*o as i64, *o as i64 + want.len() as i64))
        .collect();
    let mut observed_sorted = observed.clone();
    observed_sorted.sort();
    let mut expected_sorted = expected.clone();
    expected_sorted.sort();
    if pin_end {
        assert_eq!(
            observed_sorted, expected_sorted,
            "the refusal naming {needle:?} must sit exactly on the authored {authored:?} in \
             {file} (offset and length); observed {observed:?} vs authored {expected:?}"
        );
    } else {
        let observed_starts: Vec<i64> = observed.iter().map(|o| o.0).collect();
        let expected_starts: Vec<i64> = expected.iter().map(|o| o.0).collect();
        assert_eq!(
            observed_starts, expected_starts,
            "the refusal naming {needle:?} must start on the authored {authored:?} in {file}; \
             observed {observed_starts:?} vs authored {expected_starts:?}"
        );
    }
}

fn error_diag_messages(sources: Vec<Rc<SourceFile>>) -> Vec<String> {
    let resolved = compile_to_resolved(Rc::new(sources.into()));
    resolved
        .diagnostics
        .iter()
        .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect()
}

/// Missing arm (record clause: "A missing path refuses even if another declaration has
/// the same last segment."): the annotation names `sk11.dr.z.Thing`, no census entry has
/// that full path; a decoy module `sk11.dr.q` declares a `Thing` of its own and the real
/// type lives at `sk11.dr.a.Thing`. The direct read must refuse - it may NOT answer from
/// the decoy (last-segment) or from `sk11.dr.a.Thing`.
#[test]
fn missing_full_path_annotation_refuses_despite_same_last_segment_elsewhere() {
    let sources = vec![
        src("dr_a.dag", "module sk11.dr.a\ntype Thing { x: Int }\n"),
        src("dr_q.dag", "module sk11.dr.q\ntype Thing { y: Int }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.z.Thing) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[missing] error messages:\n{}", msgs.join("\n"));

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.z.Thing"))
        .collect();

    assert!(
        refuses.len() == 1,
        "the direct read must be the ONE answerer for a missing full path (exactly one diagnostic naming sk11.dr.z.Thing); got {refuses:?} in {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.z.Thing",
        "declaration-census direct read",
        "sk11.dr.z.Thing",
        true,
    );
}

/// Census-blessed arity (ratified condition on the root cut-over): the census HAS
/// `sk11.dr.g.Box` and it IS a type with one parameter, but the annotation uses it with
/// ZERO type arguments. The direct read finds the declaration; the arity complaint
/// survives - now answered by the census declaration itself, not by search. If the cut
/// had thrown the arity path away, this refusal would disappear.
#[test]
fn found_generic_full_path_with_zero_args_still_yields_arity_mismatch() {
    let sources = vec![
        src("dr_g.dag", "module sk11.dr.g\ntype Box<T> { v: Int }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.g.Box) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[arity-found] error messages:\n{}", msgs.join("\n"));

    let arity: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.g.Box") && m.contains("type arguments"))
        .collect();

    assert!(
        !arity.is_empty(),
        "a full-path generic type used with zero type arguments must still be refused with an arity message; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.g.Box",
        "type arguments",
        "sk11.dr.g.Box",
        true,
    );
}

/// Accepted twin of the missing arm: the identical source set, but the annotation names
/// the full path that IS in the census (`sk11.dr.a.Thing`), with the decoy `sk11.dr.q.Thing`
/// still present. The direct read answers Found and nothing is refused.
#[test]
fn found_full_path_annotation_beside_decoy_is_accepted() {
    let msgs = error_diag_messages(vec![
        src("dr_a.dag", "module sk11.dr.a\ntype Thing { x: Int }\n"),
        src("dr_q.dag", "module sk11.dr.q\ntype Thing { y: Int }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.a.Thing) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[found-twin] error messages:\n{}", msgs.join("\n"));

    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.a.Thing") || m.contains("Thing"))
        .collect();

    assert!(
        refuses.is_empty(),
        "accepted twin must not be refused; got {msgs:?}"
    );
}

/// WrongKind arm: the census HAS `sk11.dr.fnw.Thing`, but it is a FUNCTION. A type
/// annotation naming it must refuse NAMING THE KIND FOUND. Before the direct-read
/// cut-over the probe showed the old path answering with a generic-arity message
/// ("expects 1 type arguments, got 0" for a one-parameter fn) - a refusal whose words
/// describe a TYPE, i.e. the search answering as if the function were a type. The
/// refusal is only correct once it says what `sk11.dr.fnw.Thing` actually is.
#[test]
/// REGRESSION CONTROL, not cut-over evidence: this row was already green on the
/// pre-change compiler - my own measurement, turnI4-witnesses.log at binary
/// fc76e91a23552193594e302e7f1155c010b1b4d2dbe75c1c90fa3fb78f6fe584 (the unhealed build of
/// b81b161442d, so the stage0 mirrors still carried the old reader), where the only FAILED
/// row was missing_full_path_in_a_nested_generic_argument_refuses_exactly_once. It is kept
/// because the cut-over must preserve the behaviour, not because it discriminates the cut.
fn wrong_kind_full_path_annotation_refuses_naming_the_kind() {
    let sources = vec![
        src(
            "dr_fnw.dag",
            "module sk11.dr.fnw\nfn Thing(x: Int) -> Int { x }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.fnw.Thing) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[wrong-kind] error messages:\n{}", msgs.join("\n"));

    // the specimen module is named `fnw`, so a bare "fn" substring is satisfied by the path itself:
    // require the census kind label the direct read renders.
    let kind_named: Vec<&String> = msgs
        .iter()
        .filter(|m| {
            m.contains("sk11.dr.fnw.Thing") && m.contains("it names a function, not a type")
        })
        .collect();

    assert!(
        !kind_named.is_empty(),
        "expected a refusal naming sk11.dr.fnw.Thing AND the census kind label 'it names a function, not a type'; got {msgs:?}"
    );
    let arity_words: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("type arguments"))
        .collect();
    assert!(
        arity_words.is_empty(),
        "the search answered the function as if it were a generic type ({arity_words:?}); the direct read must classify by census kind instead"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.fnw.Thing",
        "declaration-census direct read",
        "sk11.dr.fnw.Thing",
        true,
    );
}

/// Cut-over control (the shadow case): a CONSUMER module declares its own `Thing` with a
/// different shape; the annotation names the full path `sk11.dr.a.Thing`. The direct read
/// binds the one census declaration under that full path - the consumer's local `Thing`
/// must not answer, so passing an `a.Thing` value conforms and NOTHING is refused. If the
/// old per-file search answered for the qualified name, the wrong `Thing` binds and a
/// mismatch appears.
#[test]
fn qualified_annotation_binds_the_census_not_the_local_same_name() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_a.dag",
            "module sk11.dr.a\ntype Thing { x: Int }\nfn make() -> Thing { Thing { x: 1 } }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\ntype Thing { wrong: Bool }\nfn pick(v: sk11.dr.a.Thing) -> Int { v.x }\n",
        ),
    ]);
    eprintln!("[shadow] error messages:\n{}", msgs.join("\n"));

    assert!(
        msgs.is_empty(),
        "qualified annotation must bind sk11.dr.a.Thing (census), not the consumer's local Thing; got {msgs:?}"
    );
}

/// (P1a) the second argument of a NESTED application is a declared type position: the outer
/// path resolves, the nested path resolves, and the innermost missing full path must still be
/// refused exactly once by the direct read with the search silent. This is the side chat's
/// counterexample `Box<Pair<Int, missing.mod.Nope>>`, measured red at c341c975305 (turn R:
/// zero refusals anywhere, the compile reported clean).
#[test]
fn missing_full_path_in_a_nested_generic_argument_refuses_exactly_once() {
    let msgs = error_diag_messages(vec![src(
        "dr_narg.dag",
        "module sk11.dr.narg\ntype Box<T> { v: T }\ntype Pair<A, B> { a: A, b: B }\nfn f(v: sk11.dr.narg.Box<sk11.dr.narg.Pair<Int, sk11.dr.z.Nope>>) -> Int { 1 }\n",
    )]);
    eprintln!("[nested-arg] error messages:\n{}", msgs.join("\n"));

    let direct = direct_read_refusals(&msgs, "sk11.dr.z.Nope");
    assert_eq!(
        direct.len(),
        1,
        "the second argument of a nested type application must be refused exactly once by the direct read; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.z.Nope").is_empty(),
        "the per-name search must answer nothing once the direct read owns the position; got {msgs:?}"
    );
}

/// (P1b pin) the arity of a full-path generic use comes from the census declaration, not from a
/// same-named declaration in the consumer module: the correct-arity use is accepted with zero errors.
#[test]
/// REGRESSION CONTROL, not cut-over evidence: this row was already green on the
/// pre-change compiler - my own measurement, turnI4-witnesses.log at binary
/// fc76e91a23552193594e302e7f1155c010b1b4d2dbe75c1c90fa3fb78f6fe584 (the unhealed build of
/// b81b161442d, so the stage0 mirrors still carried the old reader), where the only FAILED
/// row was missing_full_path_in_a_nested_generic_argument_refuses_exactly_once. It is kept
/// because the cut-over must preserve the behaviour, not because it discriminates the cut.
fn full_path_generic_arity_comes_from_the_census_not_the_local_shadow() {
    let msgs = error_diag_messages(vec![
        src("dr_nb.dag", "module sk11.dr.nb\ntype Box<T> { v: T }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_nb\ntype Box<A, B> { a: A, b: B }\nfn ok(v: sk11.dr.nb.Box<Int>) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[census-arity-accept] error messages:\n{}", msgs.join("\n"));
    assert!(
        msgs.is_empty(),
        "the census Box<T> has arity 1, so sk11.dr.nb.Box<Int> must be accepted with zero errors regardless of the consumer's local Box<A, B>; got {msgs:?}"
    );
}

/// (P1b pin) and the mismatch names the CENSUS arity (1), never the consumer's local arity (2).
#[test]
/// REGRESSION CONTROL, not cut-over evidence: this row was already green on the
/// pre-change compiler - my own measurement, turnI4-witnesses.log at binary
/// fc76e91a23552193594e302e7f1155c010b1b4d2dbe75c1c90fa3fb78f6fe584 (the unhealed build of
/// b81b161442d, so the stage0 mirrors still carried the old reader), where the only FAILED
/// row was missing_full_path_in_a_nested_generic_argument_refuses_exactly_once. It is kept
/// because the cut-over must preserve the behaviour, not because it discriminates the cut.
fn full_path_generic_arity_mismatch_names_the_census_arity() {
    let sources = vec![
        src("dr_nb.dag", "module sk11.dr.nb\ntype Box<T> { v: T }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_nb\ntype Box<A, B> { a: A, b: B }\nfn bad(v: sk11.dr.nb.Box<Int, Bool>) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[census-arity-refuse] error messages:\n{}", msgs.join("\n"));

    let census_arity: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.nb.Box") && m.contains("expects 1 type arguments, got 2"))
        .collect();
    assert!(
        !census_arity.is_empty(),
        "the refusal must name the census arity (expects 1 type arguments, got 2); got {msgs:?}"
    );
    let local_arity: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.nb.Box") && m.contains("expects 2 type arguments"))
        .collect();
    assert!(
        local_arity.is_empty(),
        "the consumer's local Box<A, B> must not be the declaration the answer came from; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.nb.Box",
        "type arguments",
        "sk11.dr.nb.Box<Int, Bool>",
        false,
    );
}

/// (P1a red-control, royal-ibex-569's shape) a FIELD annotated with a full path that names a
/// function must be refused exactly once by the direct read, naming the kind, with the search silent.
#[test]
/// REGRESSION CONTROL, not cut-over evidence: this row was already green on the
/// pre-change compiler - my own measurement, turnI4-witnesses.log at binary
/// fc76e91a23552193594e302e7f1155c010b1b4d2dbe75c1c90fa3fb78f6fe584 (the unhealed build of
/// b81b161442d, so the stage0 mirrors still carried the old reader), where the only FAILED
/// row was missing_full_path_in_a_nested_generic_argument_refuses_exactly_once. It is kept
/// because the cut-over must preserve the behaviour, not because it discriminates the cut.
fn field_full_path_alias_refuses_by_kind() {
    let sources = vec![
        src(
            "dr_al.dag",
            "module sk11.dr.al\nfn Alias(x: Int) -> Int { x }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\ntype Holder { h: sk11.dr.al.Alias }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[field-alias] error messages:\n{}", msgs.join("\n"));

    let direct = direct_read_refusals(&msgs, "sk11.dr.al.Alias");
    assert_eq!(
        direct.len(),
        1,
        "a field annotated with a full path that names a function must be refused exactly once by the direct read; got {msgs:?}"
    );
    assert!(
        direct[0].contains("it names a function, not a type"),
        "the refusal must name the kind found; got {direct:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.al.Alias").is_empty(),
        "the per-name search must answer nothing in a field position; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.al.Alias",
        "declaration-census direct read",
        "sk11.dr.al.Alias",
        true,
    );
}

/// Accepted twin of the wrong-kind arm: same module shape, but `Thing` is a type.
#[test]
/// REGRESSION CONTROL, not cut-over evidence: this row was already green on the
/// pre-change compiler - my own measurement, turnI4-witnesses.log at binary
/// fc76e91a23552193594e302e7f1155c010b1b4d2dbe75c1c90fa3fb78f6fe584 (the unhealed build of
/// b81b161442d, so the stage0 mirrors still carried the old reader), where the only FAILED
/// row was missing_full_path_in_a_nested_generic_argument_refuses_exactly_once. It is kept
/// because the cut-over must preserve the behaviour, not because it discriminates the cut.
fn right_kind_full_path_annotation_is_accepted() {
    let msgs = error_diag_messages(vec![
        src("dr_fnw.dag", "module sk11.dr.fnw\ntype Thing { x: Int }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(v: sk11.dr.fnw.Thing) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[right-kind-twin] error messages:\n{}", msgs.join("\n"));

    assert!(
        msgs.is_empty(),
        "accepted twin must produce ZERO errors, not merely no message naming the type; got {msgs:?}"
    );
}
/// Helpers for the (B') position witnesses: the swept positions must be answered by
/// ONE answerer - the direct read - and the per-name search must add nothing there.
fn direct_read_refusals<'a>(msgs: &'a [String], path: &str) -> Vec<&'a String> {
    msgs.iter()
        .filter(|m| m.contains(path) && m.contains("refused by the declaration-census direct read"))
        .collect()
}

fn search_refusals<'a>(msgs: &'a [String], path: &str) -> Vec<&'a String> {
    msgs.iter()
        .filter(|m| m.contains(&format!("unresolved type '{}'", path)))
        .collect()
}

/// (B') type-argument position. The outer path is in the census; the argument is not.
#[test]
fn missing_full_path_inside_type_arguments_refuses_once_by_the_direct_read() {
    let sources = vec![
        src("dr_garg.dag", "module sk11.dr.garg\ntype Box<T> { v: T }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(o: sk11.dr.garg.Box<sk11.dr.zg.Nope>) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[arg] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.zg.Nope").len(),
        1,
        "the direct read must refuse a missing full path in a type argument exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.zg.Nope").is_empty(),
        "the per-name search must not answer a type argument a second time; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.zg.Nope",
        "declaration-census direct read",
        "sk11.dr.zg.Nope",
        true,
    );
}

/// (B') nested type argument: the outer argument is itself an application, so the
/// walker classifies its own name AND descends into it. If both routes reported, the
/// innermost name would be refused twice.
#[test]
fn missing_full_path_in_a_nested_type_argument_refuses_exactly_once() {
    let sources = vec![
        src("dr_garg.dag", "module sk11.dr.garg\ntype Box<T> { v: T }\n"),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(o: sk11.dr.garg.Box<sk11.dr.garg.Box<sk11.dr.zg.Nope>>) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[nested arg] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.zg.Nope").len(),
        1,
        "a full path two argument levels deep must be refused exactly once, not once per descent; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.zg.Nope").is_empty(),
        "the per-name search must not answer a nested type argument; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.zg.Nope",
        "declaration-census direct read",
        "sk11.dr.zg.Nope",
        true,
    );
}

/// (B') return-type position (`fn bad() -> <full path>`).
#[test]
fn missing_full_path_return_type_refuses_once_by_the_direct_read() {
    let sources = vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\nfn bad() -> sk11.dr.rt.Nope { 1 }\n",
    )];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[return] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.rt.Nope").len(),
        1,
        "the direct read must refuse a missing full-path return type exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.rt.Nope").is_empty(),
        "the per-name search must not answer a return type a second time; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.rt.Nope",
        "declaration-census direct read",
        "sk11.dr.rt.Nope",
        true,
    );
}

/// (B') field position of a `type` declaration.
#[test]
fn missing_full_path_field_refuses_once_by_the_direct_read() {
    let sources = vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\ntype W {\n  w: sk11.dr.fld.Nope\n}\n",
    )];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[field] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.fld.Nope").len(),
        1,
        "the direct read must refuse a missing full path in a field exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.fld.Nope").is_empty(),
        "the per-name search must not answer a field a second time; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.fld.Nope",
        "declaration-census direct read",
        "sk11.dr.fld.Nope",
        true,
    );
}

/// (B') annotation inside a declaration body. Measured before the walk was extended:
/// the per-name search refused it (04_resolve.dag:794) and the sweep was silent, so
/// gating that miss site without extending the walk made this position refuse nowhere.
#[test]
fn missing_full_path_in_a_body_annotation_refuses_once_by_the_direct_read() {
    let sources = vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\nfn f() -> Int {\n  let x: sk11.dr.b.Nope = 1\n  1\n}\n",
    )];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[body annotation] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.b.Nope").len(),
        1,
        "the direct read must refuse a missing full path in a body annotation exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.b.Nope").is_empty(),
        "the gated search site must not answer a body annotation a second time; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.b.Nope",
        "declaration-census direct read",
        "sk11.dr.b.Nope",
        true,
    );
}

/// The record-literal head stays with the search: the head is a NAME STRING on the
/// literal node (02_parse.dag:6204 make_named_expr_node(name: name, children: r.fields)),
/// never a node handed to resolve_node_bounded, so infer_record_lit_structural owns it.
/// Pinned here so gating that site without extending the walk shows up as silence.
#[test]
fn record_literal_head_full_path_is_refused_exactly_once_by_the_search() {
    let sources = vec![src(
        "dr_use.dag",
        "module sk11.dr.use_mod\nfn h() -> Int {\n  sk11.dr.rl.P { x: 1 }.x\n}\n",
    )];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[record-lit head] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        search_refusals(&msgs, "sk11.dr.rl.P").len(),
        1,
        "the record-literal head must keep exactly one answerer (the use-site check); got {msgs:?}"
    );
    assert!(
        direct_read_refusals(&msgs, "sk11.dr.rl.P").is_empty(),
        "the direct read does not own record-literal heads and must not answer one; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_use.dag",
        "sk11.dr.rl.P",
        "",
        "sk11.dr.rl.P",
        true,
    );
}

/// Accepted twin: census-backed full paths in every new position raise nothing, pinning
/// the witnesses above to missingness rather than to qualification.
#[test]
fn found_full_paths_in_the_new_positions_are_accepted() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_ok.dag",
            "module sk11.dr.okall\ntype Box<T> { v: T }\ntype Leaf { x: Int }\n",
        ),
        src(
            "dr_use.dag",
            "module sk11.dr.use_mod\nfn pick(o: sk11.dr.okall.Box<sk11.dr.okall.Leaf>) -> sk11.dr.okall.Leaf { sk11.dr.okall.Leaf { x: 1 } }\ntype W {\n  w: sk11.dr.okall.Leaf\n}\nfn g() -> Int {\n  let y: sk11.dr.okall.Leaf = sk11.dr.okall.Leaf { x: 1 }\n  y.x\n}\n",
        ),
    ]);
    eprintln!("[accepted-new] error messages:\n{}", msgs.join("\n"));
    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("refused by the declaration-census direct read"))
        .collect();
    assert!(
        refuses.is_empty(),
        "census-backed full paths in the new positions must raise nothing from the direct read; got {refuses:?} in {msgs:?}"
    );
}

/// (1b) The alias channel. A single-RHS `type A = <full path>` stores its right-hand side
/// ONLY in the item's `inferred` slot (type_item_from_alias_rhs, and alias_rhs_is_anonymous_record
/// is false for a dotted name), and the item walk read that slot for functions alone - so a
/// missing full path there was accepted by everything. Measured on the pre-change compiler
/// (binary 17e4a79018d00fd77fcd51bafc227153ebb8e6a43b5282cb060384f45ca60781): rc=0, zero
/// diagnostics, i.e. this row was RED before the widening.
#[test]
fn missing_full_path_as_an_alias_rhs_refuses_exactly_once() {
    let sources = vec![
        src(
            "dr_alias_a.dag",
            "module sk11.dr.alias_a\ntype Thing { x: Int }\n",
        ),
        src(
            "dr_alias_use.dag",
            "module sk11.dr.alias_use\ntype A = sk11.dr.alias_z.Nope\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[alias-missing] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.alias_z.Nope").len(),
        1,
        "the direct read must refuse a missing full path used as an alias right-hand side exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.alias_z.Nope").is_empty(),
        "the per-name search must not answer an alias right-hand side a second time; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_alias_use.dag",
        "sk11.dr.alias_z.Nope",
        "declaration-census direct read",
        "sk11.dr.alias_z.Nope",
        true,
    );
}

/// Accepted twin of the alias row, beside the same decoy module: the right-hand side names a
/// real type declaration under that exact full path, so NOTHING may be refused.
#[test]
fn accepted_full_path_as_an_alias_rhs_produces_zero_errors() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_alias_a.dag",
            "module sk11.dr.alias_a\ntype Thing { x: Int }\n",
        ),
        src(
            "dr_alias_use.dag",
            "module sk11.dr.alias_use\ntype A = sk11.dr.alias_a.Thing\n",
        ),
    ]);
    eprintln!("[alias-ok] error messages:\n{}", msgs.join("\n"));
    assert!(
        msgs.is_empty(),
        "accepted alias twin must produce ZERO errors, not merely no message naming the path; got {msgs:?}"
    );
}

/// The same channel must classify by census KIND, not merely by presence: a right-hand side
/// whose full path resolves to a FUNCTION is refused with the kind the census holds.
#[test]
fn alias_rhs_naming_a_function_refuses_by_census_kind() {
    let sources = vec![
        src(
            "dr_alias_f.dag",
            "module sk11.dr.alias_f\nfn Thing(x: Int) -> Int { x }\n",
        ),
        src(
            "dr_alias_use.dag",
            "module sk11.dr.alias_use\ntype A = sk11.dr.alias_f.Thing\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[alias-fn] error messages:\n{}", msgs.join("\n"));
    let kind_named: Vec<&String> = msgs
        .iter()
        .filter(|m| {
            m.contains("sk11.dr.alias_f.Thing") && m.contains("it names a function, not a type")
        })
        .collect();
    assert_eq!(
        kind_named.len(),
        1,
        "the alias channel must refuse by the census kind label, exactly once; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_alias_use.dag",
        "sk11.dr.alias_f.Thing",
        "declaration-census direct read",
        "sk11.dr.alias_f.Thing",
        true,
    );
}

/// (item 3, item 4) An arm of a declared sum is addressed through its OWNER, and the owner is
/// the declaration the use site binds: variant_to_child_node gives every arm params: [], so the
/// owner is the only arity and binder authority. `mod.Sum.Right` is a legal full path and must
/// be accepted with ZERO errors - the row that pins routing an arm path to its owner.
#[test]
fn full_path_to_an_arm_of_a_declared_sum_is_accepted() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_arms.dag",
            "module sk11.dr.arms\ntype Sum = Left | Right\n",
        ),
        src(
            "dr_arm_use.dag",
            "module sk11.dr.arm_use\ntype Holder { h: sk11.dr.arms.Sum.Right }\n",
        ),
    ]);
    eprintln!("[arm-full] error messages:\n{}", msgs.join("\n"));
    assert!(
        msgs.is_empty(),
        "a full path naming an arm through its owner must produce ZERO errors; got {msgs:?}"
    );
}

/// Re-spec of the arm-without-owner row (stern ruling msg_eddd16ba): the old premise was wrong,
/// because the census lists a module-unique variant shortcut (`symbol_index_insert_unique_disj_variant_aliases`,
/// 04_infer.dag:15704, shortcut key at :15727-15738), so `sk11.dr.arms.Right` is genuinely listed and
/// accepted; the shortcut itself is named as an integration concern, not pinned as behaviour. What must
/// refuse exactly once is a dotted name that has NO census listing under a module that IS live: neither
/// a declaration, nor a listed variant shortcut, nor an arm of a Disj owner.
#[test]
fn missing_full_path_under_a_live_module_refuses_once() {
    let sources = vec![
        src(
            "dr_arms.dag",
            "module sk11.dr.arms\ntype Sum = Left | Right\n",
        ),
        src(
            "dr_live_use.dag",
            "module sk11.dr.live_use\ntype Holder { h: sk11.dr.arms.Nope }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[live-module] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.arms.Nope").len(),
        1,
        "a dotted name with no census listing under a live module must refuse exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.arms.Nope").is_empty(),
        "the search must not answer the same path a second time; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_live_use.dag",
        "sk11.dr.arms.Nope",
        "declaration-census direct read",
        "sk11.dr.arms.Nope",
        true,
    );
}

/// (item 4 boundary) A dotted name under a NON-declaration owner: the owner is a function, so
/// its connective is not Disj, so no arm exists and the direct read refuses. This is the row
/// that stands in for a kind gate on the arm branch: `connective: Disj` is built at exactly two
/// parser sites (02_parse.dag:2671, :2690) and both set ModuleItemTypeDeclaration, so an arm
/// owner is type-denoting by construction and nothing else can reach that branch.
#[test]
fn full_path_under_a_non_declaration_owner_refuses_once() {
    let sources = vec![
        src(
            "dr_fown.dag",
            "module sk11.dr.fown\nfn Thing(x: Int) -> Int { x }\n",
        ),
        src(
            "dr_fown_use.dag",
            "module sk11.dr.fown_use\ntype Holder { h: sk11.dr.fown.Thing.x }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[non-type-owner] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.fown.Thing.x").len(),
        1,
        "a dotted name under a function owner must refuse exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.fown.Thing.x").is_empty(),
        "the search must stay silent where the direct read owns the position; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_fown_use.dag",
        "sk11.dr.fown.Thing.x",
        "declaration-census direct read",
        "sk11.dr.fown.Thing.x",
        true,
    );
}

/// (1a) A `where` clause wraps its base type in a node whose CHILDREN hold the base and whose
/// type_annotation slot holds the PREDICATE list. The base is a declared-type position and must
/// refuse; the predicate channel belongs to no type checker.
#[test]
fn where_refined_full_path_base_refuses_exactly_once() {
    let sources = vec![src(
        "dr_where_base.dag",
        "module sk11.dr.where_base\nfn f(v: sk11.dr.wz.Nope where string_non_empty) -> Int { 1 }\n",
    )];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[where-base] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.wz.Nope").len(),
        1,
        "the base type of a where-refined annotation must refuse exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.wz.Nope").is_empty(),
        "the search must not answer a where-refined base a second time; got {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_where_base.dag",
        "sk11.dr.wz.Nope",
        "declaration-census direct read",
        "sk11.dr.wz.Nope",
        true,
    );
}

/// The other half of (1a): a where-predicate is a MARKER, not a type. parse_single_predicate
/// admits only pattern("lit"), format(ident), brand("lit"), content(ident), domain(ident),
/// range(min=,max=) and a bare marker name compiled to a boolean - no type expression at all -
/// so walking that channel would read marker names as types. A dotted marker is not even
/// authorable (the parser refuses it: "expected RParen, found Dot", measured on the pre-change
/// binary), which is why this twin carries markers only.
#[test]
fn where_markers_on_a_full_path_base_produce_zero_errors() {
    let msgs = error_diag_messages(vec![
        src("dr_wa.dag", "module sk11.dr.wa\ntype Thing { x: Int }\n"),
        src(
            "dr_wa_use.dag",
            "module sk11.dr.wa_use\ntype Holder { h: sk11.dr.wa.Thing where string_non_empty }\nfn f(v: sk11.dr.wa.Thing where brand(\"b\")) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[where-marker] error messages:\n{}", msgs.join("\n"));
    assert!(
        msgs.is_empty(),
        "where-markers must not be read as type references: ZERO errors expected; got {msgs:?}"
    );
}

/// (item 2) A generic use site whose brand is a dotted path the census refuses. The direct read
/// answers, once. The consumer declares its OWN `Box` with two parameters: if a dotted brand
/// still reached the by-name route, that local would supply arity and answer a second time.
#[test]
fn absent_full_path_generic_brand_refuses_once_without_the_locals_arity() {
    let sources = vec![src(
        "dr_brand_use.dag",
        "module sk11.dr.brand_use\ntype Box<A, B> { a: A, b: B }\nfn ok(v: sk11.dr.brand_absent.Box<Int>) -> Int { 1 }\n",
    )];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[brand] error messages:\n{}", msgs.join("\n"));
    assert_eq!(
        direct_read_refusals(&msgs, "sk11.dr.brand_absent.Box").len(),
        1,
        "a dotted generic brand the census refuses must refuse exactly once; got {msgs:?}"
    );
    assert!(
        search_refusals(&msgs, "sk11.dr.brand_absent.Box").is_empty(),
        "the per-name search must not answer a dotted brand; got {msgs:?}"
    );
    let by_name_arity: Vec<&String> = msgs
        .iter()
        .filter(|m| m.contains("sk11.dr.brand_absent.Box") && m.contains("type arguments"))
        .collect();
    assert!(
        by_name_arity.is_empty(),
        "the consumer's own two-parameter Box answered a refused dotted brand by spelling ({by_name_arity:?}); a brand the census refuses is never looked up by name"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_brand_use.dag",
        "sk11.dr.brand_absent.Box",
        "declaration-census direct read",
        "sk11.dr.brand_absent.Box",
        false,
    );
}

// ---- positions outside the walker's slot list (side-chat rejection msg_e33d897d) ----------
//
// The parser stores a child TYPE in one of five slots - children, params, type_annotation, body,
// inferred - and the annotation walker's three readers (v1.compiler.infer::
// annotation_type_expr_reference_errors, annotation_param_reference_errors and
// annotation_body_position_errors) visited four of them and never `inferred`, while the resolver
// read that slot for the very same node shapes through v1.compiler.types::resolved_type: the callable
// result, record children and variant fields. The resolver refuses NO dotted name at all (a name that
// contains a dot returns no diagnostics from src/v1/04_resolve.dag), so a position the walker missed
// was silently accepted - the class these rows pin. The repair keeps ONE provider,
// annotation_inferred_type_channel, and the expression reader now calls it for the node's own declared
// channel: for each added position that channel is the node's only slot, so no reference is answered
// twice, and a second reader for the same slot would be a second provider.

fn mentions<'a>(msgs: &'a [String], needle: &str) -> Vec<&'a String> {
    msgs.iter().filter(|m| m.contains(needle)).collect()
}

fn error_diag_messages_scoped(sources: Vec<Rc<SourceFile>>, requested: &[&str]) -> Vec<String> {
    let mut options =
        (*v1_compiler::v1_compiler_compile::default_compile_pipeline_options()).clone();
    options.declaration_scope = Rc::new(
        v1_compiler::v1_compiler_infer::DeclarationScope::ReachableFrom {
            requested: Rc::new(im::Vector::from(
                requested
                    .iter()
                    .map(|s| s.to_string())
                    .collect::<Vec<String>>(),
            )),
        },
    );
    let resolved = v1_compiler::v1_compiler_compile::compile_to_resolved_with_options(
        Rc::new(sources.into()),
        Rc::new(options),
    );
    resolved
        .diagnostics
        .iter()
        .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect()
}

/// RED (P1-a, callable result): `parse_callable_type_expr` src/v1/02_parse.dag:2982-3008 builds the
/// callable type as `children: [], params: <its params>, inferred: Present{Resolved{result}}`, so the
/// result type lives ONLY in the fifth slot. Naming a missing full path there is an annotation and
/// must refuse exactly once.
#[test]
fn callable_result_full_path_annotation_refuses_exactly_once() {
    let sources = vec![
        src("dr_cr_a.dag", "module sk11.dr.cr.a\ntype Nope { x: Int }\n"),
        src(
            "dr_cr_use.dag",
            "module sk11.dr.cr.use_mod\nfn f(cb: fn(Int) -> sk11.dr.cr.z.Nope) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[callable-result] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.cr.z.Nope");
    assert_eq!(
        hits.len(),
        1,
        "a callable type's RESULT is a type annotation position; the census direct read must refuse \
         `sk11.dr.cr.z.Nope` exactly once, got {hits:?} of {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_cr_use.dag",
        "sk11.dr.cr.z.Nope",
        "declaration-census direct read",
        "sk11.dr.cr.z.Nope",
        true,
    );
}

/// Accepted twin of the callable-result row: same shape, real census declaration under the path.
#[test]
fn callable_result_full_path_annotation_accepted_when_the_path_exists() {
    let msgs =
        error_diag_messages(vec![
        src("dr_crt_a.dag", "module sk11.dr.crt.a\ntype Nope { x: Int }\n"),
        src(
            "dr_crt_use.dag",
            "module sk11.dr.crt.use_mod\nfn f(cb: fn(Int) -> sk11.dr.crt.a.Nope) -> Int { 1 }\n",
        ),
    ]);
    eprintln!(
        "[callable-result-twin] error messages:\n{}",
        msgs.join("\n")
    );
    let hits = mentions(&msgs, "sk11.dr.crt.a.Nope");
    assert!(
        hits.is_empty(),
        "the same shape with a real census declaration under the full path must be accepted; got {hits:?} of {msgs:?}"
    );
}

/// RED (P1-a, inline record field): `field_to_child_node` src/v1/02_parse.dag:2489-2494 stores the
/// field's TYPE only at `inferred`, and the walker visits the field node as an expression, where the
/// bare field name is gated out (src/v1/04_infer.dag:16415).
#[test]
fn inline_record_field_full_path_annotation_refuses_exactly_once() {
    let sources = vec![
        src("dr_rf_a.dag", "module sk11.dr.rf.a\ntype Nope { x: Int }\n"),
        src(
            "dr_rf_use.dag",
            "module sk11.dr.rf.use_mod\nfn g(v: { x: sk11.dr.rf.z.Nope }) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[record-field] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.rf.z.Nope");
    assert_eq!(
        hits.len(),
        1,
        "an inline record FIELD type is a type annotation position; the census direct read must refuse \
         `sk11.dr.rf.z.Nope` exactly once, got {hits:?} of {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_rf_use.dag",
        "sk11.dr.rf.z.Nope",
        "declaration-census direct read",
        "sk11.dr.rf.z.Nope",
        true,
    );
}

/// Accepted twin of the record-field row.
#[test]
fn inline_record_field_full_path_annotation_accepted_when_the_path_exists() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_rft_a.dag",
            "module sk11.dr.rft.a\ntype Nope { x: Int }\n",
        ),
        src(
            "dr_rft_use.dag",
            "module sk11.dr.rft.use_mod\nfn g(v: { x: sk11.dr.rft.a.Nope }) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[record-field-twin] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.rft.a.Nope");
    assert!(
        hits.is_empty(),
        "the same shape with a real census declaration under the full path must be accepted; got {hits:?} of {msgs:?}"
    );
}

/// RED (P1-a sibling, variant field): `variant_to_child_node` src/v1/02_parse.dag:2452-2457 is the
/// same node shape as a record field, so the same root must cover it. Pinned as its own row because
/// an unpinned sibling is how this class comes back.
#[test]
fn variant_field_full_path_annotation_refuses_exactly_once() {
    let sources = vec![
        src("dr_vf_a.dag", "module sk11.dr.vf.a\ntype Nope { x: Int }\n"),
        src(
            "dr_vf_use.dag",
            "module sk11.dr.vf.use_mod\ntype Bag = Holds { v: sk11.dr.vf.z.Nope }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[variant-field] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.vf.z.Nope");
    assert_eq!(
        hits.len(),
        1,
        "a variant FIELD type is a type annotation position; the census direct read must refuse \
         `sk11.dr.vf.z.Nope` exactly once, got {hits:?} of {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_vf_use.dag",
        "sk11.dr.vf.z.Nope",
        "declaration-census direct read",
        "sk11.dr.vf.z.Nope",
        true,
    );
}

/// Accepted twin of the variant-field row.
#[test]
fn variant_field_full_path_annotation_accepted_when_the_path_exists() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_vft_a.dag",
            "module sk11.dr.vft.a\ntype Nope { x: Int }\n",
        ),
        src(
            "dr_vft_use.dag",
            "module sk11.dr.vft.use_mod\ntype Bag = Holds { v: sk11.dr.vft.a.Nope }\n",
        ),
    ]);
    eprintln!("[variant-field-twin] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.vft.a.Nope");
    assert!(
        hits.is_empty(),
        "the same shape with a real census declaration under the full path must be accepted; got {hits:?} of {msgs:?}"
    );
}

/// RED (P1-b): the census maps `m.T.V` to the OWNER declaration
/// (`symbol_index_insert_unique_disj_variant_aliases` src/v1/04_infer.dag:15719-15723), and the
/// absent-path fallback of `read_full_path_type` src/v1/04_env.dag:803-817 then splits
/// `m.Sum.Left.Right` into owner `m.Sum.Left` (a census hit) plus arm `Right` (an own child of that
/// owner) and ANSWERS. Exact census membership must refuse the invented path.
#[test]
fn invented_variant_arm_path_refuses_exactly_once() {
    let sources = vec![
        src(
            "dr_ia_m.dag",
            "module sk11.dr.ia.m\ntype Sum = Left | Right\n",
        ),
        src(
            "dr_ia_use.dag",
            "module sk11.dr.ia.use_mod\nfn g(v: sk11.dr.ia.m.Sum.Left.Right) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[invented-arm] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.ia.m.Sum.Left.Right");
    assert_eq!(
        hits.len(),
        1,
        "`m.Sum.Left.Right` is no declaration's full path; the direct read must refuse it exactly \
         once instead of reading an arm of an arm, got {hits:?} of {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_ia_use.dag",
        "sk11.dr.ia.m.Sum.Left.Right",
        "declaration-census direct read",
        "sk11.dr.ia.m.Sum.Left.Right",
        true,
    );
}

/// Accepted spelling: `m.Sum.Left` IS in the census (the qualified variant-alias row), so it stays.
#[test]
fn declared_variant_arm_path_accepted() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_iat_m.dag",
            "module sk11.dr.iat.m\ntype Sum = Left | Right\n",
        ),
        src(
            "dr_iat_use.dag",
            "module sk11.dr.iat.use_mod\nfn g(v: sk11.dr.iat.m.Sum.Left) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[declared-arm] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.iat.m.Sum.Left");
    assert!(
        hits.is_empty(),
        "the census carries `m.Sum.Left` as a spelling of its owner; it must be accepted; got {hits:?} of {msgs:?}"
    );
}

/// Control on the negative side: a name that is not an arm of the owner is refused too, so the
/// deletion of the fallback cannot regress by quietly accepting more.
#[test]
fn invented_variant_arm_path_with_unknown_arm_refuses() {
    let sources = vec![
        src(
            "dr_iab_m.dag",
            "module sk11.dr.iab.m\ntype Sum = Left | Right\n",
        ),
        src(
            "dr_iab_use.dag",
            "module sk11.dr.iab.use_mod\nfn g(v: sk11.dr.iab.m.Sum.Left.Nope) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!(
        "[invented-arm-unknown] error messages:\n{}",
        msgs.join("\n")
    );
    let hits = mentions(&msgs, "sk11.dr.iab.m.Sum.Left.Nope");
    assert_eq!(
        hits.len(),
        1,
        "an arm name the owner does not have must refuse; got {hits:?} of {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_iab_use.dag",
        "sk11.dr.iab.m.Sum.Left.Nope",
        "declaration-census direct read",
        "sk11.dr.iab.m.Sum.Left.Nope",
        true,
    );
}

/// RED (P1-c): `resolve_generic_use_decl` src/v1/04_resolve.dag:465-467 hands a WRONG-KIND census hit
/// (a function) back as the generic declaration, so its VALUE parameters become type-parameter arity
/// (`is_user_generic_use_site` :488-499, `resolve_node_bounded` :691-694 `expected_arity =
/// decl.params |> count`). The census already carries the kind
/// (`is_type_denoting_census_declaration` src/v1/04_env.dag:785-790), so a non-type must never be
/// arity-bearing: one wrong-kind refusal, ZERO arity complaints.
#[test]
fn wrong_kind_full_path_generic_use_refuses_once_without_arity_words() {
    let sources = vec![
        src(
            "dr_ga_f.dag",
            "module sk11.dr.ga.f\nfn Thing(x: Int) -> Int { x }\n",
        ),
        src(
            "dr_ga_use.dag",
            "module sk11.dr.ga.use_mod\nfn pick(v: sk11.dr.ga.f.Thing<Int, Bool>) -> Int { 1 }\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[wrong-kind-generic] error messages:\n{}", msgs.join("\n"));
    let kind_named = msgs
        .iter()
        .filter(|m| {
            m.contains("sk11.dr.ga.f.Thing") && m.contains("it names a function, not a type")
        })
        .collect::<Vec<&String>>();
    assert_eq!(
        kind_named.len(),
        1,
        "expected exactly one wrong-kind refusal naming sk11.dr.ga.f.Thing and the census kind label; got {kind_named:?} of {msgs:?}"
    );
    let arity_words = mentions(&msgs, "type arguments");
    assert!(
        arity_words.is_empty(),
        "a function's VALUE parameters must not become type-parameter arity ({arity_words:?}); the \
         census classifies the kind, so the only refusal is the wrong-kind one"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_ga_use.dag",
        "sk11.dr.ga.f.Thing",
        "declaration-census direct read",
        "sk11.dr.ga.f.Thing",
        false,
    );
}

/// Accepted twin: a real generic type used with its own arity is unaffected by the kind gating.
#[test]
fn real_generic_full_path_with_arity_accepted() {
    let msgs = error_diag_messages(vec![
        src(
            "dr_gat_t.dag",
            "module sk11.dr.gat.t\ntype Box<T> { v: T }\n",
        ),
        src(
            "dr_gat_use.dag",
            "module sk11.dr.gat.use_mod\nfn pick(v: sk11.dr.gat.t.Box<Int>) -> Int { 1 }\n",
        ),
    ]);
    eprintln!("[real-generic] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.gat.t.Box");
    assert!(
        hits.is_empty(),
        "a census type used with its own arity must be accepted; got {hits:?} of {msgs:?}"
    );
}

/// RED (P1-d): the pass-level sweep src/v1/04_infer.dag:19825 reads EVERY item of EVERY module
/// (`graph.modules |> map(rm => rm.module)`) instead of the demanded population
/// (`realized_declaration_items` :19085, the filter `typecheck_module_demanded` already uses at
/// :19100), so an undemanded declaration can block a scoped compile.
#[test]
fn undemanded_declaration_with_missing_full_path_does_not_block_scoped_compile() {
    let msgs = error_diag_messages_scoped(
        vec![
            src("dr_dm_a.dag", "module sk11.dr.dm.a\ntype Good { x: Int }\n"),
            src(
                "dr_dm_use.dag",
                "module sk11.dr.dm.use_mod\nfn entry(v: sk11.dr.dm.a.Good) -> Int { 1 }\nfn hidden(v: sk11.dr.dm.z.Nope) -> Int { 1 }\n",
            ),
        ],
        &["sk11.dr.dm.use_mod.entry"],
    );
    eprintln!("[undemanded] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.dm.z.Nope");
    assert!(
        hits.is_empty(),
        "`hidden` is not in the demanded population of this scoped compile, so its annotation must \
         not be read; got {hits:?} of {msgs:?}"
    );
}

/// Control: when that declaration IS the demand, the refusal is still exact.
#[test]
fn demanded_declaration_with_missing_full_path_still_refuses_once() {
    let sources = vec![
            src("dr_dmt_a.dag", "module sk11.dr.dmt.a\ntype Good { x: Int }\n"),
            src(
                "dr_dmt_use.dag",
                "module sk11.dr.dmt.use_mod\nfn entry(v: sk11.dr.dmt.a.Good) -> Int { 1 }\nfn hidden(v: sk11.dr.dmt.z.Nope) -> Int { 1 }\n",
            ),
        ];
    let msgs = error_diag_messages_scoped(sources.clone(), &["sk11.dr.dmt.use_mod.hidden"]);
    eprintln!("[demanded] error messages:\n{}", msgs.join("\n"));
    let hits = mentions(&msgs, "sk11.dr.dmt.z.Nope");
    assert_eq!(
        hits.len(),
        1,
        "the demanded population includes `hidden`, so the direct read must refuse its annotation \
         exactly once; got {hits:?} of {msgs:?}"
    );
    refusal_located_in(
        &sources,
        Some(&["sk11.dr.dmt.use_mod.hidden"]),
        "dr_dmt_use.dag",
        "sk11.dr.dmt.z.Nope",
        "declaration-census direct read",
        "sk11.dr.dmt.z.Nope",
        true,
    );
}

/// RED (P1-a, body position): an INLINE record used as a `let` annotation stores each field's
/// type ONLY in that field child's `inferred` slot (`field_to_child_node` src/v1/02_parse.dag
/// writes `inferred: Present{Resolved{node}}` with `children: []` and `type_annotation: none`),
/// and the slot is reached here only through `annotation_body_position_errors` - the one reader
/// of the four that visits a body. Pre-change the body reader walked children and params but
/// never read a child's declared channel, so the reference was silently accepted; the repair
/// routes that channel through the single provider `annotation_inferred_type_channel`.
#[test]
fn body_position_inline_record_field_full_path_annotation_refuses_exactly_once() {
    let sources = vec![
        src("dr_bp_a.dag", "module sk11.dr.bp.a\ntype Nope { x: Int }\n"),
        src(
            "dr_bp_use.dag",
            "module sk11.dr.bp.use_mod\nfn f() -> Int {\n  let v: { x: sk11.dr.bp.z.Nope } = { x: 1 }\n  1\n}\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[body-position] error messages:\n{}", msgs.join("\n"));
    let hits: Vec<&String> = msgs
        .iter()
        .filter(|m| {
            m.contains("sk11.dr.bp.z.Nope")
                && m.contains("refused by the declaration-census direct read")
        })
        .collect();
    assert_eq!(
        hits.len(),
        1,
        "a field of an inline record annotation in a function BODY is a type annotation position; \
         the census direct read must refuse `sk11.dr.bp.z.Nope` exactly once, got {hits:?} of {msgs:?}"
    );
    refusal_located_in(
        &sources,
        None,
        "dr_bp_use.dag",
        "sk11.dr.bp.z.Nope",
        "declaration-census direct read",
        "sk11.dr.bp.z.Nope",
        true,
    );
}

/// Accepted twin: the same body-position inline record field naming a census-backed type raises
/// no direct-read refusal, pinning the row above to missingness and not to qualification.
#[test]
fn body_position_inline_record_field_full_path_annotation_accepted_when_the_path_exists() {
    let sources = vec![
        src("dr_bpt_a.dag", "module sk11.dr.bpt.a\ntype Nope { x: Int }\n"),
        src(
            "dr_bpt_use.dag",
            "module sk11.dr.bpt.use_mod\nfn f() -> Int {\n  let v: { x: sk11.dr.bpt.a.Nope } = { x: 1 }\n  1\n}\n",
        ),
    ];
    let msgs = error_diag_messages(sources.clone());
    eprintln!("[body-position-twin] error messages:\n{}", msgs.join("\n"));
    let refuses: Vec<&String> = msgs
        .iter()
        .filter(|m| {
            m.contains("sk11.dr.bpt.a.Nope")
                && m.contains("refused by the declaration-census direct read")
        })
        .collect();
    assert!(
        refuses.is_empty(),
        "a census-backed full path in a body-position inline record field must raise nothing from \
         the direct read; got {refuses:?} of {msgs:?}"
    );
}
