//! Edit actual token snapshots, retain the original, and pass the result to
//! the seed parser. Compare the existing vector boundary with a second
//! build of the lexer and parser using typed leaves throughout.
#[path = "sequence_spine/leaves.rs"]
mod leaves;

use im::{HashMap, Vector};
use leaves::Sequence;
use std::hint::black_box;
use std::rc::Rc;
#[path = "sequence_spine/timing.rs"]
mod timing;
use timing::median;
use v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment;
use v1_compiler::v1_compiler_parse::parse;
use v1_compiler::v1_compiler_tokenize::tokenize_module;
use v1_compiler::v1_std_core::{build_newline_index, ModuleTokens, Token};

#[cfg(feature = "sequence_spine_parser")]
include!("sequence_spine/direct.rs");

type Tokens = Vector<Rc<Token>>;

fn check(file: &str, source: &str) {
    let lex = |text: &str| tokenize_module(text.into(), file.into(), dag_parse_environment());
    let original = lex(source);
    let tokens = &*original.tokens;
    let original_index = build_newline_index(source.to_owned(), file.into());
    let original_parse = parse(
        original.clone(),
        Rc::new(HashMap::unit(file.to_owned(), original_index)),
    );
    assert!(
        original_parse.error.is_none(),
        "{file} must parse before editing"
    );
    #[cfg(feature = "sequence_spine_parser")]
    let lex_direct = |text: &str| {
        v1_compiler_tokenize::tokenize_module(text.into(), file.into(), dag_parse_environment())
    };
    #[cfg(feature = "sequence_spine_parser")]
    let tree = {
        let direct = lex_direct(source);
        assert!(direct.tokens.iter().eq(tokens.iter()));
        direct.tokens.0.clone()
    };
    #[cfg(not(feature = "sequence_spine_parser"))]
    let tree = {
        let mut tree = Sequence::new();
        for t in tokens {
            tree.push(t.clone());
        }
        tree
    };
    // Rename a declaration near the middle without shifting subsequent
    // source coordinates, then break the same declaration to exercise errors.
    let (offset, _) = source
        .match_indices("\nfn ")
        .find(|(i, _)| *i >= source.len() / 2)
        .unwrap();
    let start = offset + "\nfn ".len();
    let end = start + source[start..].find(['(', '<']).unwrap();
    assert!(source[start..end].is_ascii());
    for invalid in [false, true] {
        let mut edited = source.to_owned();
        let name = if invalid {
            ")".repeat(end - start)
        } else {
            "z".repeat(end - start)
        };
        edited.replace_range(start..end, &name);
        let fresh = lex(&edited);
        let prefix = tokens
            .iter()
            .zip(fresh.tokens.iter())
            .take_while(|(a, b)| a == b)
            .count();
        let suffix = tokens
            .iter()
            .rev()
            .zip(fresh.tokens.iter().rev())
            .take(tokens.len().min(fresh.tokens.len()) - prefix)
            .take_while(|(a, b)| a == b)
            .count();
        let removed = tokens.len() - prefix - suffix;
        let added = fresh.tokens.len() - prefix - suffix;
        assert_eq!(removed, 1);
        assert!(added > 0);
        // Both native edits and the adapter reuse the parser's old input.
        // Edit discovery and tokenization are outside the timed region.
        let patch = |replacement: &dyn Fn(usize) -> Rc<Token>| {
            let mut next = tokens.clone();
            if added == 1 {
                next.set(prefix, replacement(prefix));
            } else {
                let mut rest = next.split_off(prefix);
                rest.pop_front();
                next.extend((prefix..prefix + added).map(replacement));
                next.append(rest);
            }
            next
        };
        let im_edit = || patch(&|i| fresh.tokens[i].clone());
        let adapt = |version: &Sequence<Token>| patch(&|i| version.handle(i).unwrap().clone());
        let leaf_edit = || {
            let mut next = tree.clone();
            if added == 1 {
                next.replace(prefix, fresh.tokens[prefix].clone());
            } else {
                let mut rest = next.split(prefix);
                let tail = rest.split(1);
                for i in prefix..prefix + added {
                    next.push(fresh.tokens[i].clone());
                }
                next.append(tail);
            }
            next
        };
        let changed = leaf_edit();
        let patched = adapt(&changed);
        for (i, value) in patched.iter().enumerate() {
            // Independent lexers produce distinct allocations outside the patch.
            let retained = if (prefix..prefix + added).contains(&i) {
                changed.handle(i).unwrap()
            } else if i < prefix {
                &tokens[i]
            } else {
                &tokens[i - added + removed]
            };
            assert!(Rc::ptr_eq(value, retained));
        }
        assert!(changed.iter().eq(fresh.tokens.iter().map(Rc::as_ref)));
        assert!(tree.iter().eq(tokens.iter().map(Rc::as_ref)));
        assert!(tree.get(prefix).unwrap() == tokens[prefix].as_ref());
        let indices = Rc::new(HashMap::unit(
            file.to_owned(),
            build_newline_index(edited.clone(), file.into()),
        ));
        let expected = parse(fresh.clone(), indices.clone());
        assert_eq!(
            expected.error.is_some(),
            invalid,
            "{file} {:?}",
            expected
                .error
                .as_ref()
                .map(|e| v1_compiler::v1_std_core::diagnostic_to_message(e.diagnostic.clone()))
        );
        let run = |items: Tokens| {
            let input = Rc::new(ModuleTokens {
                tokens: Rc::new(items),
                first_comment_at: fresh.first_comment_at.clone(),
            });
            parse(input, indices.clone())
        };
        let materialize = |items: Sequence<Token>| items.into_values().collect::<Tokens>();
        for items in [im_edit(), materialize(changed.clone()), patched] {
            assert!(items == *fresh.tokens);
            assert!(run(items) == expected, "parse result mismatch in {file}");
        }
        #[cfg(feature = "sequence_spine_parser")]
        {
            let input = |version| {
                Rc::new(v1_std_core::ModuleTokens {
                    tokens: Rc::new(LeafTokens(version)),
                    first_comment_at: fresh.first_comment_at.clone(),
                })
            };
            let native = v1_compiler::v1_compiler_parse::parse_with_table(
                fresh.clone(),
                indices.clone(),
                v1_std_core::empty_intern_table(),
            );
            let relexed = lex_direct(&edited);
            assert!(relexed.tokens.iter().eq(fresh.tokens.iter()));
            assert!(relexed.first_comment_at == fresh.first_comment_at);
            for candidate in [input(changed.clone()), relexed] {
                let direct = v1_compiler_parse::parse_with_table(
                    candidate,
                    indices.clone(),
                    v1_std_core::empty_intern_table(),
                );
                assert!(direct.result.module == native.result.module);
                assert!(direct.result.error == native.result.error);
                assert!(direct.intern_table == native.intern_table);
                assert!(direct.occurrence_allocator == native.occurrence_allocator);
                assert!(direct.occurrence_transport == native.occurrence_transport);
                assert!(
                    serde_json::to_value(&direct.source_extents).unwrap()
                        == serde_json::to_value(&native.source_extents).unwrap()
                );
            }
            if !invalid {
                let direct_total = median(|| {
                    drop(black_box(v1_compiler_parse::parse(
                        input(leaf_edit()),
                        indices.clone(),
                    )))
                });
                let typed_lex = median(|| drop(black_box(lex(&edited))));
                let direct_lex = median(|| drop(black_box(lex_direct(&edited))));
                let typed_full = median(|| drop(black_box(parse(lex(&edited), indices.clone()))));
                let direct_full = median(|| {
                    drop(black_box(v1_compiler_parse::parse(
                        lex_direct(&edited),
                        indices.clone(),
                    )))
                });
                println!("direct_parser={file} leaves_direct_edit_parse_ns={direct_total} typed_lex_ns={typed_lex} direct_lex_ns={direct_lex} typed_full_ns={typed_full} direct_full_ns={direct_full}");
            }
        }
        if !invalid {
            let typed_edit = median(|| drop(black_box(im_edit())));
            let leaves_edit = median(|| drop(black_box(leaf_edit())));
            let bridge = median(|| drop(black_box(materialize(changed.clone()))));
            let adapter = median(|| drop(black_box(adapt(&changed))));
            let typed_total = median(|| drop(black_box(run(im_edit()))));
            let leaves_total = median(|| drop(black_box(run(adapt(&leaf_edit())))));
            println!("parser={file} tokens={} typed_edit_ns={typed_edit} leaves_edit_ns={leaves_edit} materialize_ns={bridge} adapter_ns={adapter} typed_edit_parse_ns={typed_total} leaves_edit_parse_ns={leaves_total}",tokens.len());
        }
    }
}

#[test]
fn sequence_contract() {
    assert_eq!(
        Sequence::<Token>::slot_bytes(),
        std::mem::size_of::<Rc<Token>>()
    );
    check(
        "dag/std/list.dag",
        include_str!("../../../../dag/std/list.dag"),
    );
    check(
        "src/v1/01_tokenize.dag",
        include_str!("../../../../src/v1/01_tokenize.dag"),
    );
}
