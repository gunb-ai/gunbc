#![allow(clippy::disallowed_macros)]

//! Host-physics floor witness for essential v1 compiler diagnostic behavior
//! (curated from `src/v1/tests/src/diagnostics.rs`; not 1:1 test-count parity).
//! Exercises compile-time diagnostic variants, grounded messages, and span
//! mapping via `compile_multi` until that harness is witness-layer importable.

use im::HashMap;
use std::env;
use std::process::ExitCode;
use std::rc::Rc;

use v1_compiler::cli_run::workspace_root;
use v1_compiler::gunbc_namespace_cut_reference_derived_candidate::{
    ReferenceDerivedCandidateDisposition, ReferenceDerivedCandidateRow,
};
use v1_compiler::v1_compiler_artifact::RenderTarget;
use v1_compiler::v1_compiler_compile::{compile_sources, PipelineResult, SourceFile};
use v1_compiler::v1_compiler_emit_rust::{
    reference_derived_name_occurrence, reference_derived_occurrence_index,
    reference_derived_row_diagnostics,
};
use v1_compiler::v1_std_core::{
    build_newline_index, byte_to_line_col, diagnostic_to_message, diagnostic_to_span,
    CompilerDiagnostic, ErrorNode, SourceSpan,
};

type WitnessCase = (&'static str, fn());

const SUITE_IMPORT_RESOLUTION: &str = "import_resolution";
const SUITE_REEXPORT_SURFACE: &str = "reexport_surface";
const SUITE_TYPE_AND_ARITY: &str = "type_and_arity";
const SUITE_EMPTY_LIST_CONTEXT: &str = "empty_list_context";
const SUITE_CONSTRUCTOR_OWNER: &str = "constructor_owner";
const SUITE_RECORD_FIELD_WALLS: &str = "record_field_walls";
const SUITE_ESTABLISHMENT: &str = "establishment";

fn fail(msg: impl std::fmt::Display) -> ExitCode {
    eprintln!("diagnostics_witness: {msg}");
    ExitCode::from(1)
}

fn source_roots() -> [std::path::PathBuf; 2] {
    let ws = workspace_root();
    [ws.join("src/v1"), ws.join("dag")]
}

fn pool_root_strings() -> Vec<String> {
    source_roots()
        .iter()
        .map(|p| p.to_string_lossy().into_owned())
        .collect()
}

/// Compile-subject closure of a witness entry. Not an import-line BFS.
fn resolve_over_roots(
    entry_path: &str,
    entry_content: &str,
    pool_roots: &[String],
) -> Vec<Rc<SourceFile>> {
    v1_compiler::cli_run::resolve_seeded_compile_closure(
        vec![Rc::new(SourceFile {
            path: entry_path.to_string(),
            content: entry_content.to_string(),
        })],
        pool_roots,
    )
    .unwrap_or_else(|e| panic!("witness compile-subject closure: {e}"))
}

fn resolve_imports_transitively(entry_path: &str, entry_content: &str) -> Vec<Rc<SourceFile>> {
    resolve_over_roots(entry_path, entry_content, &pool_root_strings())
}

fn compile_multi(files: &[(&str, &str)]) -> Rc<PipelineResult> {
    let mut all_sources: HashMap<String, Rc<SourceFile>> = HashMap::new();
    for (path, content) in files {
        let resolved = resolve_imports_transitively(path, content);
        for src in resolved {
            all_sources.entry(src.path.clone()).or_insert(src);
        }
    }
    let sources: Vec<Rc<SourceFile>> = all_sources.into_iter().map(|(_, v)| v).collect();
    compile_sources(Rc::new(sources.into()), RenderTarget::Rust)
}

fn diag_line_col(diag: &ErrorNode, source: &str, file: &str) -> (i64, i64) {
    let span = diagnostic_to_span(diag.diagnostic.clone());
    diag_line_col_of(source, file, span.start)
}

fn diag_line_col_of(source: &str, file: &str, byte: i64) -> (i64, i64) {
    let idx = build_newline_index(file.to_string(), source.to_string());
    let lc = byte_to_line_col(idx, byte);
    (lc.line, lc.col)
}

/// Every standalone occurrence of `token` in `source`, as (line, column) pairs.
fn standalone_token_sites(source: &str, file: &str, token: &str) -> Vec<(i64, i64)> {
    let mut sites = Vec::new();
    let bytes: Vec<char> = source.chars().collect();
    let mut at = 0usize;
    while let Some(found) = source[at..].find(token) {
        let start = at + found;
        let before_ok =
            start == 0 || !matches!(bytes[start - 1], c if c.is_alphanumeric() || c == '_');
        let after = start + token.chars().count();
        let after_ok =
            after >= bytes.len() || !matches!(bytes[after], c if c.is_alphanumeric() || c == '_');
        if before_ok && after_ok {
            sites.push(diag_line_col_of(source, file, start as i64));
        }
        at = start + token.chars().count();
    }
    sites
}

/// The span of the first occurrence of `needle` at or after `from`, in CHAR offsets, as the
/// compiler counts them. Derived from the fixture text, never hand-counted.
fn fixture_span(source: &str, file: &str, needle: &str, from: usize) -> Rc<SourceSpan> {
    let byte = source[from..].find(needle).unwrap_or_else(|| {
        panic!("fixture source must contain {needle:?} at or after offset {from}")
    });
    let start = source[..from + byte].chars().count() as i64;
    let end = start + needle.chars().count() as i64;
    Rc::new(SourceSpan {
        file: file.to_string(),
        start,
        end,
    })
}

fn type_mismatch_count(result: &PipelineResult) -> usize {
    result
        .diagnostics
        .iter()
        .filter(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. }))
        .count()
}

fn establishment_report() {
    let probes: &[(&str, &str, &str)] = &[
        (
            "distinct_record_at_arg",
            "establish_distinct.dag",
            "module establish_distinct\n\
             type Box { label: String }\n\
             type Other { x: Int }\n\
             fn takes_other(o: Other) -> Bool { true }\n\
             fn bad() -> Bool { takes_other(o: Box { label: \"x\" }) }\n",
        ),
        (
            "record_at_node_arg",
            "establish_node.dag",
            "module establish_node\n\
             type Node { kind: Int, children: List<Int>, occurrence_id: Int }\n\
             type Box { label: String }\n\
             fn takes_node(n: Node) -> Bool { true }\n\
             fn bad() -> Bool { takes_node(n: Box { label: \"x\" }) }\n",
        ),
        (
            "alias_normalized_tree_at_node",
            "establish_alias.dag",
            "module establish_alias\n\
             type Node { kind: Int, children: List<Int>, occurrence_id: Int }\n\
             type NormalizedTree = Node\n\
             fn takes_node(n: Node) -> Bool { true }\n\
             fn via_alias() -> Bool {\n\
               takes_node(n: NormalizedTree { kind: 0, children: [], occurrence_id: 0 })\n\
             }\n",
        ),
        (
            "record_at_coproduct_field",
            "establish_union.dag",
            "module establish_union\n\
             type Ev = EvA | EvB { n: Int, m: Int }\n\
             type Box { label: String }\n\
             type Prov { id: String, ev: Ev }\n\
             data bad: Prov = Prov { id: \"x\", ev: Box { label: \"y\" } }\n",
        ),
        (
            "wrong_coproduct_variant_field",
            "establish_wrong_variant.dag",
            "module establish_wrong_variant\n\
             type Ev = EvA | EvB { n: Int, m: Int }\n\
             type Other = OtherA | OtherB { k: Int }\n\
             type Prov { id: String, ev: Ev }\n\
             data bad: Prov = Prov { id: \"x\", ev: OtherA { k: 1 } }\n",
        ),
        (
            "optional_present_at_product_field",
            "establish_opt_product.dag",
            "module establish_opt_product\n\
             type AnnotationSubject { span: Int }\n\
             type Pick { following: AnnotationSubject? }\n\
             fn f() -> Pick { Pick { following: Present { value: AnnotationSubject { span: 1 } } } }\n",
        ),
    ];
    for (label, path, source) in probes {
        let result = compile_multi(&[(path, source)]);
        eprintln!(
            "establishment {label}: type_mismatch={} total_diags={}",
            type_mismatch_count(&result),
            result.diagnostics.len()
        );
    }
}

fn diagnostic_messages(result: &PipelineResult) -> Vec<String> {
    result
        .diagnostics
        .iter()
        .map(|d| diagnostic_to_message(d.diagnostic.clone()))
        .collect()
}

fn has_arity_mismatch(result: &PipelineResult) -> bool {
    result
        .diagnostics
        .iter()
        .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::ArityMismatch { .. }))
}

fn first_arity_mismatch_message(result: &PipelineResult) -> Option<String> {
    result.diagnostics.iter().find_map(|d| {
        if matches!(&*d.diagnostic, CompilerDiagnostic::ArityMismatch { .. }) {
            Some(diagnostic_to_message(d.diagnostic.clone()))
        } else {
            None
        }
    })
}

/// Golden: MissingExport names export/module/importer and span points at the missing name.
/// Also covers UnresolvedImport variant + grounded message.
fn import_resolution_variants_and_span() {
    let provider = "module provider\ntype User { name: String }\n";
    let missing_export = "module consumer\nimport provider { NonExistent }\n";
    let missing_result =
        compile_multi(&[("provider.dag", provider), ("consumer.dag", missing_export)]);
    assert_eq!(missing_result.diagnostics.len(), 1);
    let missing = &missing_result.diagnostics[0];
    assert!(
        matches!(
            &*missing.diagnostic,
            CompilerDiagnostic::MissingExport { .. }
        ),
        "expected MissingExport, got: {:?}",
        missing.diagnostic
    );
    let missing_msg = diagnostic_to_message(missing.diagnostic.clone());
    assert!(
        missing_msg.contains("NonExistent"),
        "missing export: {missing_msg}"
    );
    assert!(
        missing_msg.contains("provider"),
        "target module: {missing_msg}"
    );
    assert!(
        missing_msg.contains("consumer"),
        "importing module: {missing_msg}"
    );
    let (line, col) = diag_line_col(missing, missing_export, "consumer.dag");
    assert_eq!(line, 2, "span should be on import line");
    assert_eq!(
        col, 19,
        "span should point at missing name, not import keyword"
    );

    let unresolved = "module consumer\nimport nonexistent { Thing }\n";
    let unresolved_result = compile_multi(&[("consumer.dag", unresolved)]);
    assert!(
        !unresolved_result.diagnostics.is_empty(),
        "expected UnresolvedImport diagnostic"
    );
    let unresolved_diag = &unresolved_result.diagnostics[0];
    assert!(
        matches!(
            &*unresolved_diag.diagnostic,
            CompilerDiagnostic::UnresolvedImport { .. }
        ),
        "expected UnresolvedImport, got: {:?}",
        unresolved_diag.diagnostic
    );
    let unresolved_msg = diagnostic_to_message(unresolved_diag.diagnostic.clone());
    assert!(unresolved_msg.contains("nonexistent"), "{unresolved_msg}");
    assert!(unresolved_msg.contains("consumer"), "{unresolved_msg}");
}

/// Golden: variant not re-exported through a type-only import surface.
fn reexport_surface_missing_variant() {
    let files = &[
        ("def.dag", "module self_gen8_def\ntype E = A | B\n"),
        (
            "proxy.dag",
            "module self_gen8_proxy\nimport self_gen8_def { E }\n",
        ),
        (
            "use_mod.dag",
            "module self_gen8_use\nimport self_gen8_proxy { B }\n",
        ),
    ];
    let result = compile_multi(files);
    assert_eq!(result.diagnostics.len(), 1);
    let d = &result.diagnostics[0];
    assert!(
        matches!(&*d.diagnostic, CompilerDiagnostic::MissingExport { .. }),
        "expected MissingExport for variant not in proxy export surface, got: {:?}",
        d.diagnostic
    );
    let msg = diagnostic_to_message(d.diagnostic.clone());
    assert!(msg.contains("B"), "missing variant export: {msg}");
    assert!(msg.contains("self_gen8_proxy"), "proxy module: {msg}");
}

/// Golden: UnresolvedType names the unknown type; ArityMismatch fires on bare containers
/// but not on parameterized std containers or user-defined types.
fn type_and_arity_discrimination() {
    let unresolved_source = "module types\ntype Wrapper { inner: Bogus }\n";
    let unresolved_result = compile_multi(&[("types.dag", unresolved_source)]);
    let unresolved: Vec<_> = unresolved_result
        .diagnostics
        .iter()
        .filter(|d| matches!(&*d.diagnostic, CompilerDiagnostic::UnresolvedType { .. }))
        .collect();
    assert!(
        !unresolved.is_empty(),
        "expected UnresolvedType, got: {:?}",
        diagnostic_messages(&unresolved_result)
    );
    let unresolved_msg = diagnostic_to_message(unresolved[0].diagnostic.clone());
    assert!(unresolved_msg.contains("Bogus"), "{unresolved_msg}");

    let bare = "module bare\nimport std.types { List }\ntype Foo { items: List }\n";
    let bare_result = compile_multi(&[("bare.dag", bare)]);
    assert!(
        has_arity_mismatch(&bare_result),
        "bare List should trigger ArityMismatch, got: {:?}",
        diagnostic_messages(&bare_result)
    );
    let bare_msg = first_arity_mismatch_message(&bare_result).expect("arity message");
    assert!(bare_msg.contains("List"), "ArityMismatch should name List");

    let parameterized = "module param\nimport std.types { List }\ntype Foo { items: List<Int> }\n";
    let parameterized_result = compile_multi(&[("param.dag", parameterized)]);
    assert!(
        !has_arity_mismatch(&parameterized_result),
        "parameterized List<Int> should not trigger ArityMismatch, got: {:?}",
        diagnostic_messages(&parameterized_result)
    );

    let user_defined = "module custom\ntype Widget { label: String }\ntype Bag { item: Widget }\n";
    let user_defined_result = compile_multi(&[("custom.dag", user_defined)]);
    assert!(
        !has_arity_mismatch(&user_defined_result),
        "user-defined type should not trigger ArityMismatch, got: {:?}",
        diagnostic_messages(&user_defined_result)
    );
}

/// Golden: empty list literal fails without collection context; succeeds with List<T> context.
fn empty_list_literal_context() {
    let wrong = "module elist\nfn make_stuff() -> String {\n  []\n}\n";
    let wrong_result = compile_multi(&[("elist.dag", wrong)]);
    let wrong_diags: Vec<_> = wrong_result
        .diagnostics
        .iter()
        .filter(|d| {
            d.module_name == "elist"
                && match &*d.diagnostic {
                    CompilerDiagnostic::InternalError { message, .. } => {
                        message.contains("empty list literal")
                    }
                    _ => false,
                }
        })
        .collect();
    assert!(
        !wrong_diags.is_empty(),
        "empty list with non-collection expected type should diagnose, got: {:?}",
        diagnostic_messages(&wrong_result)
    );

    let ok =
        "module elist_ok\nimport std.types { List }\nfn make_list() -> List<String> {\n  []\n}\n";
    let ok_result = compile_multi(&[("elist_ok.dag", ok)]);
    let ok_diags: Vec<_> = ok_result
        .diagnostics
        .iter()
        .filter(|d| {
            d.module_name == "elist_ok"
                && match &*d.diagnostic {
                    CompilerDiagnostic::InternalError { message, .. } => {
                        message.contains("empty list literal")
                    }
                    _ => false,
                }
        })
        .collect();
    assert!(
        ok_diags.is_empty(),
        "empty list with List<String> context should not diagnose, got: {:?}",
        diagnostic_messages(&ok_result)
    );
}

/// Constructor-owner ruling (§1c) walls. RED control: the retired CI canary
/// fixture (two local coproducts sharing SharedVariant, disambiguated by the
/// deleted expected-type pick) must now raise VariantCollision. RED control:
/// an unbound constructor literal must raise UnresolvedType. GREEN control:
/// a sole-owner arm constructs clean.
fn constructor_owner_ruling_walls() {
    let collided = "module test.claim.variant_owner_expected_type\n\
        import std.logic { Bool }\n\
        type AEarlyOwner = SharedVariant | AOnlyVariant\n\
        type ZLaterOwner = SharedVariant | ZOnlyVariant\n\
        fn make_z_variant() -> ZLaterOwner { SharedVariant }\n";
    let collided_result = compile_multi(&[("variant_owner.dag", collided)]);
    assert!(
        collided_result.diagnostics.iter().any(|d| matches!(
            &*d.diagnostic,
            CompilerDiagnostic::VariantCollision { variant, .. } if variant == "SharedVariant"
        )),
        "retired canary fixture must raise VariantCollision, got: {:?}",
        diagnostic_messages(&collided_result)
    );

    let unbound = "module test.claim.unbound_ctor\n\
        fn mk() -> Int { let g = GhostArm { x: 1 } 2 }\n";
    let unbound_result = compile_multi(&[("unbound_ctor.dag", unbound)]);
    assert!(
        unbound_result.diagnostics.iter().any(|d| matches!(
            &*d.diagnostic,
            CompilerDiagnostic::UnresolvedType { name, .. } if name == "GhostArm"
        )),
        "unbound constructor literal must raise UnresolvedType, got: {:?}",
        diagnostic_messages(&unbound_result)
    );

    let sole = "module test.claim.sole_owner\n\
        type OnlyOwner = SoleArm | OtherArm\n\
        fn mk() -> OnlyOwner { SoleArm }\n";
    let sole_result = compile_multi(&[("sole_owner.dag", sole)]);
    let sole_hard: Vec<String> = diagnostic_messages(&sole_result)
        .into_iter()
        .filter(|m| !m.starts_with("complexity: "))
        .collect();
    assert!(
        sole_hard.is_empty(),
        "sole-owner construction must stay clean, got: {sole_hard:?}"
    );
}

/// AMBIGUITY REFUSALS ARE SITED AT THE REFERENCE, NOT AT THE MODULE HEAD
/// (node://adhoc-c4f2b004-dfc slice 1, `compiler-closure-names-homed-and-types-merged`).
///
/// A bare spelling resolved through a scope carrying two declarers is refused by the emitter's
/// reference-derived pass. That pass walks authored NODES, and until this change it dropped every
/// node on the way into a refusal: the candidate walk collapsed to names, `unique_strings`
/// collapsed them further, and the row's carrier had no field for a site -- so the refusal was
/// stamped with the MODULE node's span, byte zero of the file, and readers of a 336-source closure
/// were handed `entry.dag:1:1` for a read the compiler had held in hand. The sibling advisory of
/// the same walk (`UnlistedImportUse`, raised at resolve time from the node) was correctly located
/// in the very same compile, which is what pins the defect to the carrier rather than to the
/// resolver or to the renderer.
///
/// Two specimens, because the walk has two producers of the ambiguous leaf and each reads a
/// different node family: a bare reference in a FUNCTION SIGNATURE, and a bare reference in a
/// DATA ANNOTATION plus its record literal. Each asserts the class still refuses (the fix must not
/// silence it), the exact authored token, and -- the RED this case was written against -- that the
/// answer is not the module head.
fn ambiguous_reference_refusal_is_sited_at_the_occurrence() {
    let peer_a =
        "module ambloc.a\ntype Leaf { field: Int }\nfn a_probe(x: Leaf) -> Int { x.field }\n";
    let peer_b =
        "module ambloc.b\ntype Leaf { field: Int }\nfn b_probe(x: Leaf) -> Int { x.field }\n";

    let signature_entry = "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n\nfn entry_probe(x: Leaf) -> Int { x.field }\n\ndata entry_leaf: Int = entry_probe(Leaf { field: 1 })\n";
    let data_entry = "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n\nfn entry_probe(x: Leaf) -> Int { 0 }\n";

    // SHAPE-MATCHED TO THE REPORTED OCCURRENCE: the real refusal is a bare spelling nested inside a
    // generic application in a PARAMETER annotation -- dag/gunbc/auth/oidc_id_token_verification.dag
    // `fn der_tlv(tag: Int, content: List<UInt8>) -> DerOctets`, where UInt8 is declared in both
    // dag/std/integer.dag and src/v2/std/integer.dag. A bare read in that position is sited by two
    // producers with different granularity, so this shape is pinned separately from the two above:
    // the refusal must land on the token, not on the enclosing declaration's first column.
    let generic_parameter_entry = "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n\nfn entry_probe(xs: List<Leaf>) -> Int { 0 }\n\ndata entry_count: Int = entry_probe([])\n";

    // The expected sites are DERIVED from the fixture text, never hand-counted: every standalone
    // spelling of `Leaf` in the entry module is a token the walk could legitimately have been
    // holding, and the refusal must land on one of them, on that token's exact bytes. Which one
    // is the first witness the walk met, in the walk's own order -- the case does not pin a
    // walk-internal ordering it does not own, and it does not accept anything that is not the
    // token itself.
    for (label, entry) in [
        (
            "bare_read_in_a_signature_alongside_a_record_literal_call_argument",
            signature_entry,
        ),
        ("bare_read_in_a_signature_with_an_inert_body", data_entry),
        ("generic_parameter_annotation", generic_parameter_entry),
    ] {
        let sites = standalone_token_sites(entry, "ambloc/entry.dag", "Leaf");
        assert!(
            !sites.is_empty(),
            "{label}: the fixture must contain the bare spelling it refuses"
        );
        let result = compile_multi(&[
            ("ambloc/a.dag", peer_a),
            ("ambloc/b.dag", peer_b),
            ("ambloc/entry.dag", entry),
        ]);
        let refusals: Vec<&ErrorNode> = result
            .diagnostics
            .iter()
            .map(|d| &**d)
            .filter(|d| {
                matches!(
                    &*d.diagnostic,
                    CompilerDiagnostic::AmbiguousReference { .. }
                )
            })
            .collect();
        assert!(
            !refusals.is_empty(),
            "{label}: the ambiguous bare spelling must still refuse; a silence here is the consuming-position
            defect, which this arm does not pin (see the pinned arm below), got: {:?}",
            diagnostic_messages(&result)
        );
        let refusal = refusals[0];
        let message = diagnostic_to_message(refusal.diagnostic.clone());
        assert!(
            message.contains("Leaf")
                && message.contains("ambloc.a")
                && message.contains("ambloc.b"),
            "{label}: the refusal must name the spelling and both declarers: {message}"
        );
        let (line, col) = diag_line_col(refusal, entry, "ambloc/entry.dag");
        assert_ne!(
            (line, col),
            (1, 1),
            "{label}: an ambiguity refusal sited at the module head is the defect this case exists to retire: {message}"
        );
        let refusal_span = diagnostic_to_span(refusal.diagnostic.clone());
        let sited = &entry[refusal_span.start as usize..refusal_span.end as usize];
        assert_eq!(
            sited, "Leaf",
            "{label}: the sited span must be exactly the bare spelling, not a wider node and not the module head; sited span was (file {:?}, start {}, end {}) -> {:?}: {}",
            refusal_span.file, refusal_span.start, refusal_span.end, sited, message
        );
        assert!(
            sites.contains(&(line, col)),
            "{label}: the refusal must be sited at an authored occurrence of the bare spelling; sited at ({line}, {col}), authored occurrences: {sites:?}: {message}"
        );
    }
}

/// THE REFUSAL IS LOST AT A CONSUMING POSITION - PINNED, NOT ENDORSED
/// (node://adhoc-c4f2b004-dfc slice 1; pinned to
/// `gunbc.recurring_failure_mode::a_bare_type_name_binds_the_wrong_declaration`).
///
/// Two specimens, byte-identical to the fixtures whose readings are recorded in
/// `deep-hawk-342-evidence/logs/fx_MAINb_E2.log` and `fx_MAINb_E4.log`: the ambiguous spelling is
/// authored in a position whose value is ALSO consumed - as the argument of direct calls in a function
/// body, or as a `data` annotation whose value is later passed to both peers. On main's own binary and
/// on this head's binary those modules raise NO ambiguous-reference row at all, and the compile refuses
/// terminally instead with a self-equal inhabitance comparison, `declared 'Product(Leaf)', produced
/// 'Product(Leaf)'`, whose two renderings are the same text for two distinct declarations (that second
/// fact is its own row,
/// `gunbc.recurring_failure_mode::two_distinct_declarations_render_under_one_display_name`).
///
/// THIS IS AN EXPECTED-RED PIN, AND IT IS NOT AN ENDORSEMENT. It asserts today's behaviour so the
/// silence stays visible: when the binding row's trigger lands, ambiguity rows return, these assertions
/// stop holding, and THE AUTHOR OF THAT FIX UPDATES THIS ARM AND THE ROW IN THE SAME CHANGE. The arm is
/// never deleted to make a suite green. The self-equal rendering keeps its own trigger and stays open
/// after the binding fix, so this arm pins both facts and names which one survives.
fn ambiguous_name_at_a_consuming_position_loses_the_refusal_pinned_by_the_binding_row() {
    let peer_a =
        "module ambloc.a\ntype Leaf { field: Int }\nfn a_probe(x: Leaf) -> Int { x.field }\n";
    let peer_b =
        "module ambloc.b\ntype Leaf { field: Int }\nfn b_probe(x: Leaf) -> Int { x.field }\n";

    for (label, entry) in [
        (
            "parameter_consumed_by_direct_calls_in_the_body",
            "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n\nfn entry_probe(x: Leaf) -> Int { x.field + a_probe(x) + b_probe(x) }\n\ndata entry_leaf: Int = entry_probe(Leaf { field: 1 })\n",
        ),
        (
            "data_annotation_consumed_by_both_peers",
            "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n\ndata entry_leaf: Leaf = Leaf { field: 7 }\n\ndata entry_used: Int = a_probe(entry_leaf) + b_probe(entry_leaf)\n",
        ),
    ] {
        let sites = standalone_token_sites(entry, "ambloc/entry.dag", "Leaf");
        assert!(
            !sites.is_empty(),
            "{label}: the fixture must author the bare spelling it declines to refuse"
        );
        let result = compile_multi(&[
            ("ambloc/a.dag", peer_a),
            ("ambloc/b.dag", peer_b),
            ("ambloc/entry.dag", entry),
        ]);
        let refusals: Vec<&ErrorNode> = result
            .diagnostics
            .iter()
            .map(|d| &**d)
            .filter(|d| {
                matches!(
                    &*d.diagnostic,
                    CompilerDiagnostic::AmbiguousReference { .. }
                )
            })
            .collect();
        assert!(
            refusals.is_empty(),
            "{label}: today the ambiguity refusal is LOST at a consuming position, so a refusal here means the binding row has been fixed -- update this arm together with gunbc.recurring_failure_mode::a_bare_type_name_binds_the_wrong_declaration rather than deleting it; got: {:?}",
            diagnostic_messages(&result)
        );
        let inhabitant: Vec<&ErrorNode> = result
            .diagnostics
            .iter()
            .map(|d| &**d)
            .filter(|d| {
                diagnostic_to_message(d.diagnostic.clone())
                    .contains("does not inhabit its declared type")
            })
            .collect();
        assert!(
            !inhabitant.is_empty(),
            "{label}: the silence is replaced by a terminal inhabitance refusal; neither appeared, which means the shape stopped being diagnosed at all: {:?}",
            diagnostic_messages(&result)
        );
        let rendered = diagnostic_to_message(inhabitant[0].diagnostic.clone());
        assert!(
            rendered.contains("declared 'Product(Leaf)', produced 'Product(Leaf)'"),
            "{label}: the replacement refusal is the self-equal comparison named in the row, which stays open after the binding fix; got: {rendered}"
        );
        let (line, col) = diag_line_col(inhabitant[0], entry, "ambloc/entry.dag");
        assert_ne!(
            (line, col),
            (1, 1),
            "{label}: the replacement refusal must at least be sited at its own authored position, not the module head: {rendered}"
        );
    }
}

/// A BARE READ IN A SIGNATURE REFUSES AT ITS OWN TOKEN EVEN WHEN A LOCAL BINDER SHARES THE NAME
/// (node://adhoc-c4f2b004-dfc slice 1, approved re-scope, authored from the probe reading recorded in
/// `deep-hawk-342-evidence/logs/probe_PC.log` rather than asserted blind).
///
/// The specimen authors the ambiguous spelling three times: as a parameter annotation in a signature,
/// as a LOCAL BINDER (`let Leaf: Int = 41`) inside another function, and as a record-literal
/// construction in a call argument. A same-name local binder is precisely the shape that could steal
/// the reference-derived walk's binding for the bare read, so this is the position-sensitive case: a
/// binder that shadows a globally ambiguous name must not swallow the refusal. It does not - the
/// refusals the compiler reports are sited on authored `Leaf` tokens of the entry module, on the
/// token's exact bytes, never at the module head. The record-literal occurrence in a consuming
/// position is the class the arm above pins as a known defect; the assertions here concern only the
/// refusals that ARE reported, so this arm neither pre-judges nor duplicates that class.
fn ambiguous_bare_name_beside_a_same_name_local_binder_is_refused_at_its_own_token() {
    let peer_a =
        "module ambloc.a\ntype Leaf { field: Int }\nfn a_probe(x: Leaf) -> Int { x.field }\n";
    let peer_b =
        "module ambloc.b\ntype Leaf { field: Int }\nfn b_probe(x: Leaf) -> Int { x.field }\n";
    let entry = "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n\nfn entry_probe(x: Leaf) -> Int { x.field }\n\nfn entry_shadow() -> Int {\n  let Leaf: Int = 41\n  Leaf\n}\n\ndata entry_count: Int = entry_probe(Leaf { field: 1 }) + entry_shadow()\n";
    position_siting_assertions(
        "signature_read_beside_same_name_local_binder",
        peer_a,
        peer_b,
        entry,
    );
}

/// The shared assertions of the position-sensitive arms: the class still refuses, no refusal is
/// stamped with the module head, every sited span is exactly the bare spelling, and every site is an
/// authored occurrence of that spelling in the entry module. The COUNT of rows the walk emits for one
/// module is walk-internal and is deliberately not pinned here - multiplicity is the per-token arm's
/// to hold, and an exactly-one count would let a walk-internal regrouping break a siting case.
fn position_siting_assertions(label: &str, peer_a: &str, peer_b: &str, entry: &str) {
    let sites = standalone_token_sites(entry, "ambloc/entry.dag", "Leaf");
    assert!(
        !sites.is_empty(),
        "{label}: the fixture must contain the bare spelling it refuses"
    );
    let result = compile_multi(&[
        ("ambloc/a.dag", peer_a),
        ("ambloc/b.dag", peer_b),
        ("ambloc/entry.dag", entry),
    ]);
    let refusals: Vec<&ErrorNode> = result
        .diagnostics
        .iter()
        .map(|d| &**d)
        .filter(|d| {
            matches!(
                &*d.diagnostic,
                CompilerDiagnostic::AmbiguousReference { .. }
            )
        })
        .collect();
    assert!(
        !refusals.is_empty(),
        "{label}: this position must still refuse the ambiguous bare spelling; a silence here is the consuming-position defect pinned by gunbc.recurring_failure_mode::a_bare_type_name_binds_the_wrong_declaration, not a pass: {:?}",
        diagnostic_messages(&result)
    );
    for refusal in refusals {
        let (line, col) = diag_line_col(refusal, entry, "ambloc/entry.dag");
        assert_ne!(
            (line, col),
            (1, 1),
            "{label}: an ambiguity refusal sited at the module head is the defect this case exists to retire"
        );
        let refusal_span = diagnostic_to_span(refusal.diagnostic.clone());
        let sited = &entry[refusal_span.start as usize..refusal_span.end as usize];
        assert_eq!(
            sited, "Leaf",
            "{label}: the sited span must be exactly the bare spelling, not a wider node and not the module head; sited span was (file {:?}, start {}, end {}) -> {:?} sited at ({line}, {col})",
            refusal_span.file, refusal_span.start, refusal_span.end, sited
        );
        assert!(
            sites.contains(&(line, col)),
            "{label}: the refusal must be sited at an authored occurrence of the bare spelling; sited at ({line}, {col}), authored occurrences: {sites:?}"
        );
    }
}

/// EVERY REFUSAL IS SITED AT ITS OWN AUTHORED TOKEN, AND NEVER AT THE MODULE HEAD
/// (node://adhoc-c4f2b004-dfc slice 1, `compiler-closure-names-homed-and-types-merged`).
///
/// The case above refuses ONE ambiguous spelling. This one authors the same ambiguous spelling at
/// two separate occurrences, so the siting rule is shown to be a rule about tokens and not a
/// one-per-module coincidence: every refusal the compiler reports must land on a standalone
/// authored `Leaf` token of the entry module, on that token's exact bytes, and no refusal may be
/// stamped with the module head. How many rows the walk emits for repeated spellings inside one
/// module is walk-internal and deliberately NOT pinned here -- the count is reported by the probe
/// and pinned separately once the walk's own granularity is known.
fn ambiguous_reference_refusals_are_sited_per_token() {
    let peer_a =
        "module ambloc.a\ntype Leaf { field: Int }\nfn a_probe(x: Leaf) -> Int { x.field }\n";
    let peer_b =
        "module ambloc.b\ntype Leaf { field: Int }\nfn b_probe(x: Leaf) -> Int { x.field }\n";
    let entry = "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n\nfn first_probe(x: Leaf) -> Int { x.field }\n\nfn second_probe(y: Leaf) -> Int { y.field }\n\ndata entry_count: Int = 0\n";
    let sites = standalone_token_sites(entry, "ambloc/entry.dag", "Leaf");
    assert!(
        sites.len() >= 2,
        "the fixture must author the ambiguous spelling at two distinct occurrences, got {sites:?}"
    );
    let result = compile_multi(&[
        ("ambloc/a.dag", peer_a),
        ("ambloc/b.dag", peer_b),
        ("ambloc/entry.dag", entry),
    ]);
    let refusals: Vec<&ErrorNode> = result
        .diagnostics
        .iter()
        .map(|d| &**d)
        .filter(|d| {
            matches!(
                &*d.diagnostic,
                CompilerDiagnostic::AmbiguousReference { .. }
            )
        })
        .collect();
    assert!(
        !refusals.is_empty(),
        "an ambiguous bare spelling must still refuse, got: {:?}",
        diagnostic_messages(&result)
    );
    for refusal in refusals.iter() {
        let message = diagnostic_to_message(refusal.diagnostic.clone());
        let (line, col) = diag_line_col(refusal, entry, "ambloc/entry.dag");
        assert_ne!(
            (line, col),
            (1, 1),
            "a refusal sited at the module head is the defect this case retires: {message}"
        );
        let span = diagnostic_to_span(refusal.diagnostic.clone());
        assert_eq!(
            &entry[span.start as usize..span.end as usize],
            "Leaf",
            "every refusal must be sited on the bare spelling's own bytes, got ({:?}, {}, {}) -> {:?}: {message}",
            span.file,
            span.start,
            span.end,
            &entry[span.start as usize..span.end as usize]
        );
        assert!(
            sites.contains(&(line, col)),
            "every refusal must sit at an authored occurrence of the bare spelling; sited at ({line}, {col}), authored occurrences: {sites:?}: {message}"
        );
    }
}

/// A LOCAL BINDER NAMED LIKE AN AMBIGUOUS GLOBAL IS NOT AN AMBIGUITY
/// (node://adhoc-c4f2b004-dfc slice 1, `compiler-closure-names-homed-and-types-merged`).
///
/// Bare names are lexical: a parameter or a `let` that spells the same name two modules also
/// exports must still bind to the local scope, and must not be refused because two modules export
/// that spelling. This is the negative control that keeps the refusal a refusal of an unresolved
/// BARE READ, and stops it from reaching into scope-bound occurrences.
fn ambiguous_global_name_shadowed_by_local_binder_compiles_clean() {
    let peer_a =
        "module ambloc.a\ntype Leaf { field: Int }\nfn a_probe(x: Leaf) -> Int { x.field }\n";
    let peer_b =
        "module ambloc.b\ntype Leaf { field: Int }\nfn b_probe(x: Leaf) -> Int { x.field }\n";
    let imports = "module ambloc.entry\nimport ambloc.a { a_probe }\nimport ambloc.b { b_probe }\n";
    for (label, entry) in [
        (
            "parameter_named_like_the_ambiguous_global",
            format!("{imports}\nfn entry_probe(Leaf: Int) -> Int {{ Leaf + 1 }}\n\ndata entry_count: Int = entry_probe(1)\n"),
        ),
        (
            "let_named_like_the_ambiguous_global",
            format!("{imports}\nfn entry_probe() -> Int {{\n  let Leaf = 3\n  Leaf + 1\n}}\n\ndata entry_count: Int = entry_probe()\n"),
        ),
    ] {
        let result = compile_multi(&[
            ("ambloc/a.dag", peer_a),
            ("ambloc/b.dag", peer_b),
            ("ambloc/entry.dag", entry.as_str()),
        ]);
        let refusals: Vec<String> = result
            .diagnostics
            .iter()
            .filter(|d| matches!(&*(&**d).diagnostic, CompilerDiagnostic::AmbiguousReference { .. }))
            .map(|d| diagnostic_to_message((&**d).diagnostic.clone()))
            .collect();
        assert!(
            refusals.is_empty(),
            "{label}: a local binder must win over two global declarers, got: {refusals:?}"
        );
        let hard: Vec<String> = diagnostic_messages(&result)
            .into_iter()
            .filter(|m| !m.starts_with("complexity: "))
            .collect();
        assert!(
            hard.is_empty(),
            "{label}: a local binder named like an ambiguous global must compile clean, got: {hard:?}"
        );
    }
}

/// AN UNSITED AMBIGUOUS LEAF IS A WALK DEFECT, NOT AN AMBIGUITY IN THE PROGRAM
/// (node://adhoc-c4f2b004-dfc slice 1, `compiler-closure-names-homed-and-types-merged`).
///
/// The site a refusal is sited at is carried BY THE ROW the walk produces
/// (`ReferenceDerivedCandidateRow::occurrence`), so the row is where the invariant lives: a
/// `CandidateLeafAmbiguous` row with no occurrence cannot have come from an authored reference,
/// only from a walk that dropped the node it was holding. Such a row must be refused as an
/// internal compiler error -- the author did not write an ambiguity, the compiler lost a witness --
/// and must not be laundered into an `AmbiguousReference` at whatever span happens to be at hand.
/// Both halves are asserted from ONE row shape and ONE disposition, so the branch is shown to be
/// driven by the occurrence and by nothing else. The authored-token side end to end is covered by
/// `ambiguous_reference_refusal_is_sited_at_the_occurrence`.
fn unsited_ambiguous_leaf_is_refused_as_a_walk_defect() {
    let module_span = Rc::new(SourceSpan {
        file: "fixture/consumer.dag".to_string(),
        start: 0,
        end: 12,
    });
    let occurrence = Rc::new(SourceSpan {
        file: "fixture/consumer.dag".to_string(),
        start: 137,
        end: 145,
    });
    let row = |at: Option<Rc<SourceSpan>>| {
        Rc::new(ReferenceDerivedCandidateRow {
            module_name: "test.fixture.consumer".to_string(),
            name: "BitWidth".to_string(),
            disposition: Rc::new(ReferenceDerivedCandidateDisposition::CandidateLeafAmbiguous),
            occurrence: at,
        })
    };
    let empty_registry = Rc::new(HashMap::new());

    let sited = reference_derived_row_diagnostics(
        Rc::new(im::vector![row(Some(occurrence.clone()))]),
        empty_registry.clone(),
        module_span.clone(),
    );
    let sited: Vec<_> = sited.iter().cloned().collect();
    assert_eq!(
        sited.len(),
        1,
        "a sited ambiguous leaf must produce exactly one diagnostic"
    );
    match &*sited[0].diagnostic {
        CompilerDiagnostic::AmbiguousReference { name, span, .. } => {
            assert_eq!(name, "BitWidth", "the sited refusal must name the spelling");
            assert_eq!(
                (span.file.as_str(), span.start, span.end),
                (occurrence.file.as_str(), occurrence.start, occurrence.end),
                "the sited refusal must be sited at the row's occurrence, not at the module head"
            );
        }
        other => panic!("expected AmbiguousReference for a sited ambiguous leaf, got: {other:?}"),
    }

    let unsited = reference_derived_row_diagnostics(
        Rc::new(im::vector![row(None)]),
        empty_registry,
        module_span.clone(),
    );
    let unsited: Vec<_> = unsited.iter().cloned().collect();
    assert_eq!(
        unsited.len(),
        1,
        "an unsited ambiguous leaf must still be refused, not silently dropped"
    );
    let message = diagnostic_to_message(unsited[0].diagnostic.clone());
    assert!(
        matches!(
            &*unsited[0].diagnostic,
            CompilerDiagnostic::InternalError { .. }
        ),
        "an unsited ambiguous leaf must be refused as an internal compiler error, got: {message}"
    );
    assert!(
        message.contains("carries no authored occurrence"),
        "the refusal must name the invariant it enforces, got: {message}"
    );
    assert!(
        !message.contains("ambiguous reference"),
        "an unsited row must not be reported to the author as an ambiguity they wrote, got: {message}"
    );
}

/// WHEN TWO PRODUCERS SITE THE SAME REFERENCE, THE NARROWEST SPAN THAT SPELLS IT WINS
/// (node://adhoc-c4f2b004-dfc slice 1, `compiler-closure-names-homed-and-types-merged`).
///
/// More than one walk can site the same bare spelling in one module: `group_unlisted_type_names`
/// folds the resolver's `UnlistedImportUse` witnesses, `collect_value_ref_occurrences` walks the
/// expression tree, `signature_leaves_bound_to_another_declaration_occurrences` walks signature
/// type nodes. Their spans are not equally precise, and they are not all spans OF THE THING NAMED:
/// a producer that has a declaration in hand but not the token offers the declaration's own span,
/// whose first two bytes are the `fn` keyword. So the rule is stated in the index itself, in two
/// clauses, and no caller has to know the walks' order: a witness counts only if the source text
/// under its span is exactly the name (`v1.std.core.source_text_at`), and among those the narrowest
/// span in the same file is the site, a tie keeping the first. Length alone is not precision -- the
/// keyword span is shorter than the token it was mistaken for, which is how a 2-byte `fn` came to be
/// reported as the site of a 4-byte `UInt8` before this clause existed.
///
/// Both orders are run: order must not be observable. The case also pins that the rule is siting
/// only -- the key set is exactly the names the producers offered, so a span can be rejected without
/// a candidate being dropped -- and that a name with no spelling witness is left UNSITED rather than
/// given a plausible-looking site, which is the precondition `unsited_ambiguous_leaf_is_refused_as_a_walk_defect`
/// turns into an internal compiler error.
fn siting_prefers_the_narrowest_span_independent_of_producer_order() {
    let file = "fixture/consumer.dag";
    let source = "module fixture.consumer\n\nfn use_bits(width: UInt8, m: MachineWidth) -> Int { width.bits + m.bits }\n";
    let indices = Rc::new(im::HashMap::unit(
        file.to_string(),
        build_newline_index(file.to_string(), source.to_string()),
    ));

    let token = fixture_span(source, file, "UInt8", 0);
    let keyword = fixture_span(source, file, "fn", 0);
    let whole_declaration = fixture_span(source, file, "fn use_bits", 0);
    let bystander_token = fixture_span(source, file, "MachineWidth", 0);
    assert!(
        (keyword.end - keyword.start) < (token.end - token.start),
        "the fixture must keep the trap: a shorter span spelling a different word"
    );

    let coarse_first = im::vector![
        reference_derived_name_occurrence("UInt8".to_string(), whole_declaration.clone()),
        reference_derived_name_occurrence("UInt8".to_string(), token.clone()),
    ];
    let trap_first = im::vector![
        reference_derived_name_occurrence("UInt8".to_string(), keyword.clone()),
        reference_derived_name_occurrence("UInt8".to_string(), token.clone()),
    ];
    let fine_first = im::vector![
        reference_derived_name_occurrence("UInt8".to_string(), token.clone()),
        reference_derived_name_occurrence("UInt8".to_string(), keyword.clone()),
    ];

    for (label, entries) in [
        ("coarse_producer_first", coarse_first),
        ("keyword_span_first", trap_first),
        ("fine_producer_first", fine_first),
    ] {
        let index = reference_derived_occurrence_index(Rc::new(entries), indices.clone());
        let site = index
            .get(&"UInt8".to_string())
            .unwrap_or_else(|| panic!("{label}: the index must site the name it was given"));
        assert_eq!(
            (site.file.as_str(), site.start, site.end),
            (token.file.as_str(), token.start, token.end),
            "{label}: the site must be the narrowest span that spells the name, whichever producer offered it first; got ({}, {}, {})",
            site.file, site.start, site.end
        );
    }

    let with_bystander = im::vector![
        reference_derived_name_occurrence("UInt8".to_string(), whole_declaration.clone()),
        reference_derived_name_occurrence("MachineWidth".to_string(), bystander_token.clone()),
        reference_derived_name_occurrence("UInt8".to_string(), token.clone()),
    ];
    let index = reference_derived_occurrence_index(Rc::new(with_bystander), indices.clone());
    let mut keys: Vec<&String> = index.keys().collect();
    keys.sort();
    assert_eq!(
        keys,
        vec!["MachineWidth", "UInt8"],
        "the siting rule must not add or drop a candidate name"
    );
    let kept = index
        .get(&"MachineWidth".to_string())
        .expect("the un-contested name keeps a site");
    assert_eq!(
        (kept.start, kept.end),
        (bystander_token.start, bystander_token.end),
        "a name with one spelling witness keeps that witness's span untouched"
    );

    let unspellable = im::vector![
        reference_derived_name_occurrence("UInt8".to_string(), whole_declaration.clone()),
        reference_derived_name_occurrence("UInt8".to_string(), keyword.clone()),
    ];
    let index = reference_derived_occurrence_index(Rc::new(unspellable), indices);
    assert!(
        !index.contains_key(&"UInt8".to_string()),
        "a name whose only witnesses do not spell it is left unsited, not sited at a plausible span; got {:?}",
        index.get(&"UInt8".to_string()).map(|s| (s.file.clone(), s.start, s.end))
    );
}

fn suite_cases(suite: &str) -> Result<Vec<WitnessCase>, String> {
    match suite {
        SUITE_IMPORT_RESOLUTION => Ok(vec![
            (
                "import_resolution_variants_and_span",
                import_resolution_variants_and_span,
            ),
            (
                "ambiguous_reference_refusal_is_sited_at_the_occurrence",
                ambiguous_reference_refusal_is_sited_at_the_occurrence,
            ),
            (
                "ambiguous_name_at_a_consuming_position_loses_the_refusal_pinned_by_the_binding_row",
                ambiguous_name_at_a_consuming_position_loses_the_refusal_pinned_by_the_binding_row,
            ),
            (
                "ambiguous_reference_refusals_are_sited_per_token",
                ambiguous_reference_refusals_are_sited_per_token,
            ),
            (
                "ambiguous_bare_name_beside_a_same_name_local_binder_is_refused_at_its_own_token",
                ambiguous_bare_name_beside_a_same_name_local_binder_is_refused_at_its_own_token,
            ),
            (
                "ambiguous_global_name_shadowed_by_local_binder_compiles_clean",
                ambiguous_global_name_shadowed_by_local_binder_compiles_clean,
            ),
            (
                "unsited_ambiguous_leaf_is_refused_as_a_walk_defect",
                unsited_ambiguous_leaf_is_refused_as_a_walk_defect,
            ),
            (
                "siting_prefers_the_narrowest_span_independent_of_producer_order",
                siting_prefers_the_narrowest_span_independent_of_producer_order,
            ),
        ]),
        SUITE_REEXPORT_SURFACE => Ok(vec![(
            "reexport_surface_missing_variant",
            reexport_surface_missing_variant,
        )]),
        SUITE_TYPE_AND_ARITY => Ok(vec![(
            "type_and_arity_discrimination",
            type_and_arity_discrimination,
        )]),
        SUITE_EMPTY_LIST_CONTEXT => Ok(vec![(
            "empty_list_literal_context",
            empty_list_literal_context,
        )]),
        SUITE_CONSTRUCTOR_OWNER => Ok(vec![(
            "constructor_owner_ruling_walls",
            constructor_owner_ruling_walls,
        )]),
        SUITE_RECORD_FIELD_WALLS => Ok(vec![(
            "record_literal_field_walls",
            record_literal_field_walls,
        )]),
        SUITE_ESTABLISHMENT => Ok(vec![("establishment_report", establishment_report)]),
        _ => Err(format!(
            "unknown suite '{suite}'; expected one of: {SUITE_IMPORT_RESOLUTION}, \
             {SUITE_REEXPORT_SURFACE}, {SUITE_TYPE_AND_ARITY}, {SUITE_EMPTY_LIST_CONTEXT}, \
             {SUITE_CONSTRUCTOR_OWNER}, {SUITE_RECORD_FIELD_WALLS}"
        )),
    }
}

/// P0 field walls (witness-realization plan P0 / memory-control audit F1): a record
/// literal must carry every required declared field (MissingField), and a kernel-typed
/// value cannot fill a differently-named declared formal (TypeMismatch) — in record
/// fields and direct call args alike. Greens pin the sanctioned skips: optional
/// fields and dag_can_cast pairs (Int->Float).
fn record_literal_field_walls() {
    // RED: omitted required field on a record literal
    let missing = "module fieldwall_missing\n\
        type Ev = EvA | EvB { n: Int, m: Int }\n\
        type Prov { id: String, ev: Ev }\n\
        data p: Prov = Prov { id: \"x\" }\n";
    let missing_result = compile_multi(&[("fieldwall_missing.dag", missing)]);
    let missing_diags: Vec<_> = missing_result
        .diagnostics
        .iter()
        .filter(|d| matches!(&*d.diagnostic, CompilerDiagnostic::MissingField { .. }))
        .collect();
    assert!(
        !missing_diags.is_empty(),
        "expected MissingField for omitted 'ev', got: {:?}",
        diagnostic_messages(&missing_result)
    );
    let missing_msg = diagnostic_to_message(missing_diags[0].diagnostic.clone());
    assert!(missing_msg.contains("ev"), "field name: {missing_msg}");
    assert!(missing_msg.contains("Prov"), "type name: {missing_msg}");

    // RED: omitted required field on a coproduct-variant literal
    let variant_missing = "module fieldwall_variant\n\
        type Ev = EvA | EvB { n: Int, m: Int }\n\
        data v: Ev = EvB { n: 1 }\n";
    let variant_result = compile_multi(&[("fieldwall_variant.dag", variant_missing)]);
    let variant_diags: Vec<_> = variant_result
        .diagnostics
        .iter()
        .filter(|d| matches!(&*d.diagnostic, CompilerDiagnostic::MissingField { .. }))
        .collect();
    assert!(
        !variant_diags.is_empty(),
        "expected MissingField for omitted 'm' on variant literal, got: {:?}",
        diagnostic_messages(&variant_result)
    );

    // RED: kernel value where a declared coproduct is expected (field)
    let wrong_typed = "module fieldwall_wrongtype\n\
        type Ev = EvA | EvB { n: Int, m: Int }\n\
        type Prov { id: String, ev: Ev }\n\
        data q: Prov = Prov { id: \"x\", ev: 42 }\n";
    let wrong_result = compile_multi(&[("fieldwall_wrongtype.dag", wrong_typed)]);
    let wrong_diags: Vec<_> = wrong_result
        .diagnostics
        .iter()
        .filter(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. }))
        .collect();
    assert!(
        !wrong_diags.is_empty(),
        "expected TypeMismatch for ev: 42, got: {:?}",
        diagnostic_messages(&wrong_result)
    );

    // RED: kernel-vs-kernel mismatch (Int where String declared)
    let kernel_kernel = "module fieldwall_kernel\n\
        type Prov2 { id: String }\n\
        data k: Prov2 = Prov2 { id: 7 }\n";
    let kernel_result = compile_multi(&[("fieldwall_kernel.dag", kernel_kernel)]);
    assert!(
        kernel_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "expected TypeMismatch for id: 7 where String declared, got: {:?}",
        diagnostic_messages(&kernel_result)
    );

    // RED (original wall specimen, enrolled): record literal at a Node parameter.
    let record_at_node = "module fieldwall_node_arg\n\
        type Node { kind: Int, children: List<Int>, occurrence_id: Int }\n\
        type Box { label: String }\n\
        fn takes_node(n: Node) -> Bool { true }\n\
        fn bad_node_arg() -> Bool { takes_node(n: Box { label: \"x\" }) }\n";
    let node_arg_result = compile_multi(&[("fieldwall_node_arg.dag", record_at_node)]);
    assert!(
        node_arg_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "expected TypeMismatch for Box at Node param, got: {:?}",
        diagnostic_messages(&node_arg_result)
    );

    // RED (original wall specimen, enrolled): record literal at a coproduct field.
    let record_at_union = "module fieldwall_record_at_union\n\
        type Ev = EvA | EvB { n: Int, m: Int }\n\
        type Box { label: String }\n\
        type Prov { id: String, ev: Ev }\n\
        data r: Prov = Prov { id: \"x\", ev: Box { label: \"y\" } }\n";
    let record_union_result = compile_multi(&[("fieldwall_record_at_union.dag", record_at_union)]);
    assert!(
        record_union_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "expected TypeMismatch for Box at Ev field, got: {:?}",
        diagnostic_messages(&record_union_result)
    );

    // RED: variant from the wrong coproduct at a union field
    let wrong_variant = "module fieldwall_wrong_variant\n\
        type Ev = EvA | EvB { n: Int, m: Int }\n\
        type Other = OtherA | OtherB { k: Int }\n\
        type Prov { id: String, ev: Ev }\n\
        data w: Prov = Prov { id: \"x\", ev: OtherA { k: 1 } }\n";
    let wrong_variant_result = compile_multi(&[("fieldwall_wrong_variant.dag", wrong_variant)]);
    assert!(
        wrong_variant_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "expected TypeMismatch for OtherA at Ev field, got: {:?}",
        diagnostic_messages(&wrong_variant_result)
    );

    // RED (permanent regression control — review 52087): pre-wall decl_facts
    // missing_variant specimen inlined Terminal at a ConstructionMechanism field.
    let missing_variant_mechanism = "module fieldwall_missing_variant_mechanism\n\
        type ConstructionMechanism = SingleAuthority | RealizationDispatch\n\
        type Disposition\n\
          = Terminal { reason: String }\n\
          | Scaffold { dissolves_to: ConstructionMechanism, bind: String }\n\
        data missing_variant_specimen: Disposition = Scaffold {\n\
          dissolves_to: Terminal { reason: \"phantom-mechanism\" },\n\
          bind: \"anchor\",\n\
        }\n";
    let missing_variant_mechanism_result = compile_multi(&[(
        "fieldwall_missing_variant_mechanism.dag",
        missing_variant_mechanism,
    )]);
    assert!(
        missing_variant_mechanism_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "expected TypeMismatch for Terminal at ConstructionMechanism field, got: {:?}",
        diagnostic_messages(&missing_variant_mechanism_result)
    );

    // GREEN (positive control — review 52087): valid mechanism arm at same site.
    let missing_variant_mechanism_green = "module fieldwall_missing_variant_mechanism_green\n\
        type ConstructionMechanism = SingleAuthority | RealizationDispatch\n\
        type Disposition\n\
          = Terminal { reason: String }\n\
          | Scaffold { dissolves_to: ConstructionMechanism, bind: String }\n\
        data missing_variant_specimen: Disposition = Scaffold {\n\
          dissolves_to: SingleAuthority,\n\
          bind: \"anchor\",\n\
        }\n";
    let missing_variant_mechanism_green_result = compile_multi(&[(
        "fieldwall_missing_variant_mechanism_green.dag",
        missing_variant_mechanism_green,
    )]);
    assert!(
        !missing_variant_mechanism_green_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "SingleAuthority at ConstructionMechanism field must stay green, got: {:?}",
        diagnostic_messages(&missing_variant_mechanism_green_result)
    );

    // RED: kernel value where a declared coproduct is expected (direct call arg)
    let call_arg = "module fieldwall_callarg\n\
        type Ev = EvA | EvB { n: Int, m: Int }\n\
        fn wants(e: Ev) -> Int { 7 }\n\
        fn call_bad() -> Int { wants(e: 9) }\n";
    let call_result = compile_multi(&[("fieldwall_callarg.dag", call_arg)]);
    assert!(
        call_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "expected TypeMismatch for wants(e: 9), got: {:?}",
        diagnostic_messages(&call_result)
    );

    // GREEN: complete literal compiles with neither wall firing
    let complete = "module fieldwall_green\n\
        type Ev = EvA | EvB { n: Int, m: Int }\n\
        type Prov { id: String, ev: Ev }\n\
        data g: Prov = Prov { id: \"x\", ev: EvA }\n";
    let complete_result = compile_multi(&[("fieldwall_green.dag", complete)]);
    assert!(
        !complete_result.diagnostics.iter().any(|d| matches!(
            &*d.diagnostic,
            CompilerDiagnostic::MissingField { .. } | CompilerDiagnostic::TypeMismatch { .. }
        )),
        "complete literal must stay green, got: {:?}",
        diagnostic_messages(&complete_result)
    );

    // GREEN (exclusion boundary): Optional wrapper at a CardOptional formal.
    let optional_wrapper_green = "module fieldwall_optional_wrapper_green\n\
        type Payload { n: Int }\n\
        type Holder { value: Payload? }\n\
        data h: Holder = Holder { value: Present { value: Payload { n: 1 } } }\n";
    let optional_wrapper_green_result = compile_multi(&[(
        "fieldwall_optional_wrapper_green.dag",
        optional_wrapper_green,
    )]);
    assert!(
        !optional_wrapper_green_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "Present wrapper at CardOptional formal must stay green, got: {:?}",
        diagnostic_messages(&optional_wrapper_green_result)
    );

    // RED (exclusion boundary): same wrapper shape at a Required formal.
    let optional_wrapper_red = "module fieldwall_optional_wrapper_red\n\
        type NonEmptyDiagnostics { head: Int, tail: List<Int> }\n\
        type Rejected { diagnostics: NonEmptyDiagnostics }\n\
        fn bad() -> Rejected {\n\
          Rejected {\n\
            diagnostics: Some {\n\
              diagnostics: NonEmptyDiagnostics { head: 1, tail: [] }\n\
            }\n\
          }\n\
        }\n";
    let optional_wrapper_red_result =
        compile_multi(&[("fieldwall_optional_wrapper_red.dag", optional_wrapper_red)]);
    assert!(
        optional_wrapper_red_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "Some wrapper at required NonEmptyDiagnostics must stay red, got: {:?}",
        diagnostic_messages(&optional_wrapper_red_result)
    );

    // GREEN: optional field may be omitted
    let optional = "module fieldwall_opt\n\
        type Opt { a: Int, b: Int? }\n\
        data o: Opt = Opt { a: 1 }\n";
    let optional_result = compile_multi(&[("fieldwall_opt.dag", optional)]);
    assert!(
        !optional_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::MissingField { .. })),
        "optional field omission must stay green, got: {:?}",
        diagnostic_messages(&optional_result)
    );

    // GREEN: dag_can_cast pair (Int literal for Float field) is sanctioned
    let cast_ok = "module fieldwall_cast\n\
        type Fl { x: Float }\n\
        data f: Fl = Fl { x: 3 }\n";
    let cast_result = compile_multi(&[("fieldwall_cast.dag", cast_ok)]);
    assert!(
        !cast_result
            .diagnostics
            .iter()
            .any(|d| matches!(&*d.diagnostic, CompilerDiagnostic::TypeMismatch { .. })),
        "Int-for-Float must stay green via dag_can_cast, got: {:?}",
        diagnostic_messages(&cast_result)
    );
}

fn run_suite(suite: &str) -> Result<(), String> {
    for (name, test) in suite_cases(suite)? {
        if std::panic::catch_unwind(std::panic::AssertUnwindSafe(test)).is_err() {
            return Err(format!("{name} panicked"));
        }
    }
    Ok(())
}

fn main() -> ExitCode {
    let args: Vec<String> = env::args().skip(1).collect();
    let suite = args.first().map(String::as_str).unwrap_or("");
    if suite.is_empty() {
        return fail("usage: diagnostics_witness <suite>");
    }

    match run_suite(suite) {
        Ok(()) => ExitCode::SUCCESS,
        Err(msg) => fail(msg),
    }
}
