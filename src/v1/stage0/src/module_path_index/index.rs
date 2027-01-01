use std::path::Path;
use std::rc::Rc;

use crate::v1_std_core::{
    diagnostic_to_message, diagnostic_to_span, node_name_span, CompilerDiagnostic, SourceSpan,
};

/// A keyed read needs the whole declaration, including its value. Keep
/// malformed input distinct from a file with no module header.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum DagParseRefusal {
    ParseDiagnostic {
        file: String,
        message: String,
        located: String,
    },
    ModuleHeadAbsent {
        file: String,
    },
}

/// Unlike the module binding walk, a literal reader must parse bodies.
/// Use the token artifact for both parsing and diagnostics.
pub fn parse_dag_content_checked(
    content: &str,
    filename: &str,
) -> Result<Rc<crate::v1_std_core::Node>, DagParseRefusal> {
    use crate::v1_compiler_tokenize::{module_tokens, tokenize_artifact};
    use crate::v1_std_core::{byte_to_line_col, newline_index_from_chars};

    let lexed = tokenize_artifact(
        content.to_string(),
        filename.to_string(),
        crate::extdeps_languages_dag_syntax::dag_parse_environment(),
    );
    let source_index = newline_index_from_chars(filename.to_string(), lexed.source_chars.clone());
    let source_indices = Rc::new(im::hashmap! { filename.to_string() => source_index.clone() });
    let result = crate::v1_compiler_parse::parse(module_tokens(lexed), source_indices);
    if let Some(error) = result.error.as_ref() {
        // Preserve the parser's message and span. Only locate spans from
        // this file, since a synthetic position would misidentify the error.
        let message = diagnostic_to_message(error.diagnostic.clone());
        let span = diagnostic_to_span(error.diagnostic.clone());
        let located = if span.file == filename {
            let lc = byte_to_line_col(source_index, span.start);
            format!("{filename}:{}:{}", lc.line, lc.col)
        } else {
            filename.to_string()
        };
        return Err(DagParseRefusal::ParseDiagnostic {
            file: filename.to_string(),
            message,
            located,
        });
    }
    result
        .module
        .clone()
        .ok_or_else(|| DagParseRefusal::ModuleHeadAbsent {
            file: filename.to_owned(),
        })
}

/// One parse-derived module⇄path row for manifest emission (host binding authority).
#[derive(Debug, Clone, PartialEq)]
pub struct ParsedModuleBinding {
    pub module_path: String,
    pub ident_span: Rc<SourceSpan>,
}

/// A non-refusing outcome of the module-index walk.
///
/// `ModuleBindingUnclassified` is deliberately NOT called "valid moduleless". Its
/// inhabitants include admitted PARSE FAILURES — a file whose leading `module `
/// header the legacy scan did not recognize is placed here whether it is a genuine
/// fragment or unparseable source, and the two are indistinguishable (see
/// `module_declaration_line_present`). Naming it "valid" would assert a semantic
/// classification the index cannot observe, which is the same conflation this
/// change exists to expose. The name reports what was observed: no binding was
/// produced, and why is unclassified.
#[derive(Debug, Clone, PartialEq)]
pub enum ModuleBindingOutcome {
    Bound(ParsedModuleBinding),
    ModuleBindingUnclassified,
}

/// A parse that FAILED: typed, located, and carrying the parser's own diagnostic
/// rather than a rendered string (gunbc.design_argument::fail_closed — the line stops with a located refusal).
#[derive(Debug, Clone)]
pub struct ModuleBindingRefusal {
    /// Repository-relative where derivable, so two same-basename files are
    /// distinguishable and the location stays host-independent.
    pub source_path: String,
    /// The file's own text, carried so the location can be RENDERED rather than guessed. Without it
    /// this host site had no way to ask the seed where the span is, and printed byte offsets
    /// instead -- see `rendered`.
    pub source: String,
    pub diagnostic: Rc<CompilerDiagnostic>,
}

impl ModuleBindingRefusal {
    pub fn span(&self) -> Rc<SourceSpan> {
        diagnostic_to_span(self.diagnostic.clone())
    }

    /// THE LOCATION IS THE AUTHORITY'S. This is host Rust, and it used to own its own format:
    /// `format!("{}:{}-{}: {}", path, span.start, span.end, message)` -- two byte offsets wearing a
    /// `file:line:col` shape, which is why a refusal whose span landed past a trailing comment was
    /// unlocatable: the reader has no line for the number and no way to find what it means. It now
    /// CALLS the function emitted from `00_core.dag`'s span authority, so the CLI, the compile lane,
    /// the parse sweep and this line share one renderer. A second renderer written here in Rust is
    /// the fork that work removes.
    ///
    /// The index is built from the file's own text, so coordinates are computed against the same
    /// bytes the span indexes into; a refusal about a file this site never read comes back as the
    /// authority's typed unlocated line, which is the honest answer.
    pub fn rendered(&self) -> String {
        let span = self.span();
        let index =
            crate::v1_std_core::build_newline_index(self.source_path.clone(), self.source.clone());
        // The generated signature's map is the SEED's map type -- `im::HashMap`, the same map the
        // rest of the host hands to seed functions -- not `std::collections::HashMap`.
        let mut source_indices: im::HashMap<String, std::rc::Rc<crate::v1_std_core::NewlineIndex>> =
            im::HashMap::new();
        source_indices.insert(self.source_path.clone(), index);
        format!(
            "{}: {}",
            // The authority takes `Rc<SourceSpan>` (seed-emitted record parameters are Rc-wrapped),
            // so the span is handed over as the pointer it already is.
            crate::v1_std_core::render_span_location(
                span.clone(),
                std::rc::Rc::new(source_indices),
            ),
            diagnostic_to_message(self.diagnostic.clone())
        )
    }
}

/// Returns true when the first non-blank, non-comment line starts with `module `.
///
/// RETAINED, AND THE REASON MATTERS. The intent was to delete this and decide the
/// moduleless case from the parse result. That is NOT POSSIBLE TODAY, established
/// by execution rather than argued: the bootstrap parser is module-mandatory, so a
/// valid moduleless fragment does not parse-with-no-module — it FAILS, with
/// `expected keyword 'module'`. `Ok(None)` therefore never came from "parsed, no
/// module"; that state is unreachable. Removing this scan refused every moduleless
/// fragment, including `tests/fixtures/fact_cardinality_split_brace.dag`, which sits
/// under `regen_source_roots`.
///
/// Classifying on the typed diagnostic instead does not separate them either: a
/// fragment yields `expected keyword 'module', found keyword 'type'` at offset 0,
/// and a file whose header is preceded by an unsupported block comment yields
/// `expected keyword 'module', found Slash` at offset 0 — the same class at the
/// same position.
///
/// So the conflation below is REAL and stays: a parse failure with no textual
/// header is still read as a moduleless fragment, silently. NEXT-RUNG TRIGGER: a
/// parser affordance that can parse a fragment, or a distinct diagnostic for
/// "no header at all" versus "header did not parse". Both are v1 parser changes and
/// are refused under `gunbc.v1.v1_maintenance_standing` (NewLanguageBehavior /
/// SeedFeatureCompletion), so this does not climb inside the seed.
fn module_declaration_line_present(content: &str) -> bool {
    for line in content.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("module ") {
            return true;
        }
        if !trimmed.is_empty() && !trimmed.starts_with("//") {
            break;
        }
    }
    false
}

/// Repo-relative when the path sits under the workspace root, else the path as
/// given. Keys the tokenizer and newline index so spans name this exact file.
fn source_key(path: &Path) -> String {
    let ws = crate::cli_run::workspace_root();
    path.strip_prefix(&ws)
        .unwrap_or(path)
        .to_string_lossy()
        .into_owned()
}

/// Parse a `.dag` file's module declaration through the v1 bootstrap parser.
///
/// `Err(_)`              — parse failed AND a textual `module ` header is present:
///                         typed, located refusal carrying the parser's own
///                         diagnostic. This arm previously PANICKED with a
///                         rendered string, discarding the span.
/// `Ok(ModuleBindingUnclassified)`
///                       — the leading-header scan recognized no module
///                         declaration and no binding was produced. Inhabitants
///                         include genuine fragments AND parse failures; the index
///                         cannot tell them apart. Unchanged by this PR.
/// `Ok(Bound(_))`        — parsed, declared a module.
///
/// SCOPE: this is the panic arm only. The silent arm is NOT closed here, and the
/// reason is a parser limitation recorded above, not an oversight.
pub fn parse_module_binding(
    path: &Path,
    content: &str,
) -> Result<ModuleBindingOutcome, ModuleBindingRefusal> {
    let key = source_key(path);
    // One acquisition, not one per walk -- see `cli_run::pool_acquire`. Identical bytes and
    // identical spelling, so identical tokens; this walk keeps its own collector and policy.
    // THE DECLARATION HEADS ARE THE WHOLE SUBJECT, so this is the heads reading of the
    // grammar rather than the full one. Every item HEAD is parsed by the same productions,
    // and both facts this walk projects -- `module.name` and its span -- are heads.
    //
    // WHAT THE NARROWING GIVES UP, stated exactly: a well-braced but UNGRAMMATICAL `fn`
    // BODY in a pool file no longer refuses here. That is not a lost refusal, it is one
    // fact losing its second authority. Required-CI phase 1 (`cli_run::run_dag_parse_sweep`
    // over `DAG_PARSE_SWEEP_ROOTS` -- `src/v1`, `dag`, `src/v2`) full-parses exactly these
    // roots and owns that question; and any file this invocation actually COMPILES is
    // full-parsed again by the front end, which refuses there. What still refuses below is
    // unchanged: an unterminated body, and every malformed item head.
    //
    // This is the same cut already taken for the pool census -- see the scope statement at
    // `v1.compiler.parse.parse_heads_with_table`. Building an index was full-parsing the
    // corpus as a side effect, which coupled every pool-derived resolve in the process to
    // the grammaticality of every body in the tree (gunbc.design_argument::single_authority: one fact, one authority).
    let result = crate::cli_run::pool_acquire::heads_reading_for(&key, content);
    if let Some(err) = result.error.as_ref() {
        if module_declaration_line_present(content) {
            return Err(ModuleBindingRefusal {
                source_path: key,
                source: content.to_string(),
                diagnostic: err.diagnostic.clone(),
            });
        }
        // UNCHANGED, and still a conflation: see `module_declaration_line_present`.
        // What this change fixes is the OTHER arm — a header-bearing file that fails
        // to parse now produces a typed located refusal instead of an untyped panic.
        return Ok(ModuleBindingOutcome::ModuleBindingUnclassified);
    }
    let Some(module) = result.module.as_ref() else {
        return Ok(ModuleBindingOutcome::ModuleBindingUnclassified);
    };
    // NOTE: an empty parsed module name is also unclassified, preserving prior
    // behavior exactly. It is a third candidate refusal, deliberately unchanged —
    // this change is bounded to the recognized-header parse-failure arm.
    if module.name.is_empty() {
        return Ok(ModuleBindingOutcome::ModuleBindingUnclassified);
    }
    Ok(ModuleBindingOutcome::Bound(ParsedModuleBinding {
        module_path: module.name.clone(),
        ident_span: node_name_span(module.clone()),
    }))
}

#[cfg(test)]
mod tests {
    //! THESE TESTS DO NOT CURRENTLY EXECUTE, and must not be read as coverage.
    //!
    //! The lib test target does not build: `compiler_tests.rs` imports
    //! `crate::v1_tests_claim_caret_parse_smoke_test`, a module file that does not
    //! exist, so `cargo test -p v1-compiler --lib` fails with E0432 before reaching
    //! anything here. That break is pre-existing and unrelated to this module (the
    //! Rust suite was removed from CI 2026-07-11 and is tolerated-red).
    //!
    //! This notice is in the test module rather than only in the PR body because
    //! two independent reviews of this change read the tests as covering the
    //! discriminating pair. Compiling is not running; a test that cannot execute
    //! establishes nothing (gunbc.design_argument::fail_closed, specification-without-execution).
    //!
    //! The behavior below IS established, by end-to-end runs through `gunbc
    //! compile` recorded on the PR: a recognized-header parse failure refuses typed
    //! and located with no panic; two offenders sharing a basename are both named
    //! and counted; a genuine fragment and a valid module still compile clean.
    //!
    //! DISSOLVE-ON: when the lib test target builds, delete this notice — these
    //! become ordinary executing tests and the end-to-end runs become redundant.
    use super::*;

    // The four cases the partition must keep separate. Cases 1 and 2 are the
    // discriminating pair: BOTH are parse failures, they differ only in whether a
    // textual `module ` header is present, and before this change case 1 panicked
    // while case 2 silently returned absence. They must now be the same class.

    // Case 1 — malformed WITH a module header: located refusal, no panic.
    #[test]
    fn malformed_with_header_refuses_located() {
        let path = Path::new("fixture.dag");
        // A coproduct written with the value keyword: the real specimen shape.
        let src = "module probe.bad\n\ndata BadScope\n  = | OnlyVariant\n";
        let refusal = parse_module_binding(path, src).expect_err("must refuse");
        assert_eq!(refusal.source_path, "fixture.dag");
        assert!(
            refusal.span().end >= refusal.span().start,
            "refusal must carry a located span"
        );
    }

    // Case 2 — malformed WITHOUT a recognized header: lands unclassified.
    //
    // This pins the RESIDUE rather than the fix. It is the silent arm, and it is
    // deliberately still open: the bootstrap parser cannot distinguish this from a
    // genuine fragment (both yield `expected keyword 'module'` at offset 0). If a
    // parser affordance ever separates them, this assertion FLIPS to expect an
    // Err, and it should — that is the signal the next rung became reachable.
    #[test]
    fn malformed_without_header_lands_unclassified_not_refused() {
        let path = Path::new("fixture.dag");
        let src = "/* unsupported */\nmodule probe.silentbad\n\nfn f() -> Int {\n  1\n}\n";
        assert_eq!(
            parse_module_binding(path, src).expect("unclassified today"),
            ModuleBindingOutcome::ModuleBindingUnclassified,
            "residue: a parse failure with no recognized header is not distinguishable \
             from a fragment, so it lands unclassified rather than refusing"
        );
    }

    // Case 3 — a GENUINE fragment: also unclassified. Same arm as case 2, which is
    // precisely the residue: this test and the one above cannot be told apart by
    // the index, and both assertions are identical by necessity, not by accident.
    #[test]
    fn genuine_fragment_also_lands_unclassified() {
        let path = Path::new("fixture.dag");
        assert_eq!(
            parse_module_binding(path, "type Foo { x: Int }\n").expect("must parse"),
            ModuleBindingOutcome::ModuleBindingUnclassified
        );
    }

    // Case 4 — valid module: binding with identity and location.
    #[test]
    fn valid_module_binds_with_location() {
        let path = Path::new("fixture.dag");
        match parse_module_binding(path, "module v1.test.fixture\n").expect("must parse") {
            ModuleBindingOutcome::Bound(b) => {
                assert_eq!(b.module_path, "v1.test.fixture");
                assert_eq!(b.ident_span.start, 7);
            }
            other => panic!("expected a binding, got {:?}", other),
        }
    }

    // Same-basename files must not produce indistinguishable locations.
    #[test]
    fn refusal_path_distinguishes_same_basename_files() {
        let src = "module probe.bad\n\ndata BadScope\n  = | OnlyVariant\n";
        let a = parse_module_binding(Path::new("/w/alpha/types.dag"), src).expect_err("refuse");
        let b = parse_module_binding(Path::new("/w/beta/types.dag"), src).expect_err("refuse");
        assert_ne!(
            a.source_path, b.source_path,
            "two same-basename files must be distinguishable"
        );
    }

    #[test]
    fn parse_orchestration_dag_binding() {
        let manifest_dir = Path::new(env!("CARGO_MANIFEST_DIR"));
        let path = manifest_dir.join("../../../src/v2/std/orchestration.dag");
        let content = std::fs::read_to_string(&path).expect("read orchestration.dag");
        match parse_module_binding(&path, &content).expect("orchestration.dag must parse") {
            ModuleBindingOutcome::Bound(b) => assert_eq!(b.module_path, "v2.std.orchestration"),
            other => panic!("unexpected: {:?}", other),
        }
    }
}
