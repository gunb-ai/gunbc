// Exercise gunbc.design_argument::guarantee_ladder at the fixture boundary.
// A failing case needs a real indexed claim and a control the index accepts.
// The compiler can report MissingExport only in a closure it resolves.
// The index must find the same bad import even in an orphan module.

use std::path::Path;
use std::rc::Rc;

use v1_compiler::citation_site_roster_seed_projection_generated::CitationSiteRow;
use v1_compiler::cli_run::declaration_index::{
    corpus_findings, index_findings, index_get, index_population, DeclarationIndex,
    DeclarationIntegrityFinding, DeclarationIntegrityKind, ModuleDeclarationRecord, RosterCheck,
};
use v1_compiler::cli_run::{
    compile_dag_multi_module_fixture, local_emit_compile_probe_root, run_dag_parse_sweep,
    MultiModuleCompileFixtureOutcome, PrivateProbeRoot,
};

fn author(tree: &PrivateProbeRoot, basename: &str, source: &str) {
    std::fs::write(tree.path().join("probe_root").join(basename), source).expect("fixture source");
}

// Keep a tree only when the test needs to add a file or compile a subset.
fn fixture_tree(files: &[(&str, &str)]) -> PrivateProbeRoot {
    let tree = local_emit_compile_probe_root().expect("private fixture tree");
    std::fs::create_dir(tree.path().join("probe_root")).expect("fixture directory");
    for &(name, source) in files {
        author(&tree, name, source);
    }
    tree
}

fn read_index(tree: &PrivateProbeRoot) -> DeclarationIndex {
    run_dag_parse_sweep(tree.path(), &["probe_root"])
        .expect("fixture must parse")
        .index
}

fn fixture_index(files: &[(&str, &str)]) -> DeclarationIndex {
    read_index(&fixture_tree(files))
}

#[track_caller]
fn only_finding(
    mut issues: Vec<DeclarationIntegrityFinding>,
    kind: DeclarationIntegrityKind,
) -> DeclarationIntegrityFinding {
    assert_eq!(
        issues.len(),
        1,
        "expected one {kind:?} finding, got {issues:?}"
    );
    let finding = issues.pop().unwrap();
    assert_eq!(finding.kind, kind, "{finding:?}");
    finding
}

// A missing target or an unindexed citation can make an admission check
// pass without ever asking the index to resolve the planted reference.
fn plant<'a>(index: &'a DeclarationIndex, module_path: &str) -> &'a ModuleDeclarationRecord {
    index_get(index, module_path)
        .unwrap_or_else(|| panic!("fixture did not index module {module_path}"))
}

fn plant_declares(index: &DeclarationIndex, module_path: &str, name: &str) {
    let record = plant(index, module_path);
    assert!(
        record.declared.contains(name) || record.variants.contains(name),
        "fixture {module_path} did not declare {name}, got {:?} and {:?}",
        record.declared,
        record.variants
    );
}

fn plant_import_target_resolves(index: &DeclarationIndex, importer: &str, target: &str) {
    let record = plant(index, importer);
    assert!(
        record.imports.iter().any(|c| c.target == target),
        "fixture {importer} did not import {target}"
    );
    plant(index, target);
}

fn plant_cites(index: &DeclarationIndex, citer: &str, cited_module: &str, cited_decl: &str) {
    let record = plant(index, citer);
    assert!(
        record
            .cited
            .iter()
            .any(|c| c.module_path == cited_module && c.decl_name == cited_decl),
        "fixture {citer} did not cite {cited_module} {cited_decl}, got {:?}",
        record.cited
    );
}

const AUTHORITY: (&str, &str) = (
    "authority.dag",
    "module probe.authority\n\ndata real_declaration: Bool = true\n",
);

fn import_index(authority: (&str, &str), target: &str, members: &str) -> DeclarationIndex {
    let claimant=format!("module probe.claimant\n\nimport {target} {{ {members} }}\n\ndata claimant_present: Bool = true\n");
    let index = fixture_index(&[authority, ("claimant.dag", &claimant)]);
    plant_import_target_resolves(&index, "probe.claimant", target);
    index
}

#[track_caller]
fn check_absent_import(index: &DeclarationIndex, member: &str, target: &str) {
    let finding = only_finding(
        index_findings(index, &[]),
        DeclarationIntegrityKind::ImportMemberAbsent,
    );
    assert_eq!(finding.rel_path, "probe_root/claimant.dag");
    assert!(finding.offset.is_some(), "{finding:?}");
    assert!(
        finding.message.contains(&format!("`{member}`")) && finding.message.contains(target),
        "{finding:?}"
    );
}

#[test]
fn import_member_absent_is_refused_and_located() {
    let index = import_index(AUTHORITY, "probe.authority", "no_such_declaration");
    check_absent_import(&index, "no_such_declaration", "probe.authority");
}

#[test]
fn import_member_present_stays_clean() {
    let index = import_index(AUTHORITY, "probe.authority", "real_declaration");
    assert!(index_findings(&index, &[]).is_empty());
}

// Only std.types admits an undeclared kernel name. Count each use of that
// exception so a real export with the same name cannot inflate the count.
#[test]
fn kernel_named_import_member_is_admitted_but_counted() {
    let index = import_index(
        (
            "types.dag",
            "module std.types\n\ndata real_declaration: Bool = true\n",
        ),
        "std.types",
        "Int",
    );
    assert!(index_findings(&index, &[]).is_empty());
    assert_eq!(index_population(&index).import_members_kernel_named, 1);
}

#[test]
fn kernel_named_import_member_outside_std_types_is_refused() {
    let index = import_index(
        (
            "logic.dag",
            "module std.logic\n\ntype Classical = True | False\n",
        ),
        "std.logic",
        "Bool",
    );
    check_absent_import(&index, "Bool", "std.logic");
    assert_eq!(index_population(&index).import_members_kernel_named, 0);
}

#[test]
fn a_declared_member_does_not_count_as_kernel_named() {
    let index = import_index(AUTHORITY, "probe.authority", "real_declaration");
    assert_eq!(index_population(&index).import_members_kernel_named, 0);
}

#[test]
fn kernel_named_counter_splits_declared_from_undeclared() {
    let index = import_index(
        (
            "types.dag",
            "module std.types\n\ntype Unit = OnlyInhabitant | OtherInhabitant\n",
        ),
        "std.types",
        "Unit, Int",
    );
    plant_declares(&index, "std.types", "Unit");
    assert!(index_findings(&index, &[]).is_empty());
    assert_eq!(
        index_population(&index).import_members_kernel_named,
        1,
        "only Int needs the exception"
    );
}

// Only the compiled closure produces MissingExport. The index must judge the orphan too.
#[test]
fn orphan_import_claim_is_refused_here_and_nowhere_else() {
    let tree = fixture_tree(&[
        AUTHORITY,
        (
            "in_closure.dag",
            "module probe.in_closure\n\nimport probe.authority { no_such_declaration }\n\n\
             data in_closure_present: Bool = true\n",
        ),
        (
            "orphan.dag",
            "module probe.orphan\n\nimport probe.authority { no_such_declaration }\n\n\
             data orphan_present: Bool = true\n",
        ),
    ]);

    // (a) The index answers for BOTH, because both are authored.
    let found = index_findings(&read_index(&tree), &[]);
    assert_eq!(found.len(), 2, "both claims must refuse, got {found:?}");
    assert!(found
        .iter()
        .all(|f| f.kind == DeclarationIntegrityKind::ImportMemberAbsent));
    assert!(
        found.iter().any(|f| f.message.contains("probe.orphan")),
        "the orphan's claim must be among them: {found:?}"
    );

    // (b) The compiler's own resolve answers ONLY for the closure it is handed — not a defect
    // in `MissingExport` but what a closure-scoped check IS, and why an unreached module's
    // claims are covered by nothing else in the repository.
    let closure_diagnostics =
        missing_export_names(tree.path(), &["authority.dag", "in_closure.dag"]);
    assert_eq!(
        closure_diagnostics,
        vec!["no_such_declaration".to_string()],
        "inside a closure the compiler already refuses; the index agrees with it"
    );
    let without_orphan = missing_export_names(tree.path(), &["authority.dag"]);
    assert!(
        without_orphan.is_empty(),
        "a closure that does not contain the orphan says nothing about it: {without_orphan:?}"
    );
}

/// Resolve exactly the named fixture files as one pool and return the names
/// `MissingExport` fired on. The pool IS the closure — which is the point of the control.
fn missing_export_names(dir: &Path, basenames: &[&str]) -> Vec<String> {
    let mut modules: Vec<Rc<v1_compiler::v1_std_core::Node>> = Vec::new();
    let mut indices = im::HashMap::new();
    for basename in basenames {
        let path = dir.join("probe_root").join(basename);
        let content = std::fs::read_to_string(&path).expect("fixture source");
        let key = basename.to_string();
        let tokens = v1_compiler::v1_compiler_tokenize::tokenize_module(
            content.clone(),
            key.clone(),
            v1_compiler::extdeps_languages_dag_syntax::dag_parse_environment(),
        );
        let index = v1_compiler::v1_std_core::build_newline_index(key.clone(), content);
        indices.insert(key, index);
        let parsed = v1_compiler::v1_compiler_parse::parse(tokens, Rc::new(indices.clone()));
        modules.push(parsed.module.as_ref().expect("fixture must parse").clone());
    }
    let graph = v1_compiler::v1_compiler_resolve::resolve_modules(
        Rc::new(modules.into_iter().collect()),
        Rc::new(indices),
    );
    graph
        .diagnostics
        .iter()
        .filter_map(|d| match &*d.diagnostic {
            v1_compiler::v1_std_core::CompilerDiagnostic::MissingExport { name, .. } => {
                Some(name.clone())
            }
            _ => None,
        })
        .collect()
}

// ARM 2 — the cited-symbol wall. A citation naming a declaration its module does not
// carry is gunbc.design_argument::single_authority's stale-citation class, and it refuses here.
#[test]
fn stale_citation_is_refused() {
    let index = fixture_index(&[
        AUTHORITY,
        (
            "citer.dag",
            "module probe.citer\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
             data citation: DeclarationRef = DeclarationRef {\n  \
             module_path: \"probe.authority\",\n  decl_name: \"deleted_declaration\",\n  \
             field: WholeDeclaration\n}\n",
        ),
    ]);
    let finding = only_finding(
        index_findings(&index, &[]),
        DeclarationIntegrityKind::CitedDeclarationAbsent,
    );
    assert!(
        finding.message.contains("deleted_declaration"),
        "{finding:?}"
    );
}

// A real field must pass beside the missing one on the same declaration.
#[test]
fn citation_to_an_absent_field_is_refused_and_a_present_field_is_not() {
    let index = fixture_index(&[
        (
            "authority.dag",
            "module probe.authority\n\ndata real_declaration: Bool = true\n\n\
             type Carrier {\n  present_field: Bool\n}\n",
        ),
        (
            "citer.dag",
            "module probe.citer\n\nimport std.decl_ref { DeclarationRef, NamedField }\n\n\
             data absent_field_citation: DeclarationRef = DeclarationRef {\n  \
             module_path: \"probe.authority\",\n  decl_name: \"Carrier\",\n  \
             field: NamedField { field_name: \"no_such_field\" }\n}\n\n\
             data present_field_citation: DeclarationRef = DeclarationRef {\n  \
             module_path: \"probe.authority\",\n  decl_name: \"Carrier\",\n  \
             field: NamedField { field_name: \"present_field\" }\n}\n",
        ),
    ]);
    let finding = only_finding(
        index_findings(&index, &[]),
        DeclarationIntegrityKind::CitedFieldAbsent,
    );
    assert!(finding.message.contains("no_such_field"), "{finding:?}");
}

// ARM 2's second red: a citation whose MODULE is gone. It refuses because some swept
// module declares the `probe` namespace root — the decidable line that separates a deleted
// `.dag` module from a citation naming hand-Rust, which no `.dag` namespace covers.
#[test]
fn citation_to_a_deleted_module_is_refused_and_a_foreign_namespace_is_not() {
    let index = fixture_index(&[
        AUTHORITY,
        (
            "citer.dag",
            "module probe.citer\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
             data deleted_module_citation: DeclarationRef = DeclarationRef {\n  \
             module_path: \"probe.deleted\",\n  decl_name: \"anything\",\n  \
             field: WholeDeclaration\n}\n\n\
             data foreign_namespace_citation: DeclarationRef = DeclarationRef {\n  \
             module_path: \"v1_compiler.cli_run\",\n  decl_name: \"run_dag_parse_sweep\",\n  \
             field: WholeDeclaration\n}\n",
        ),
    ]);
    let finding = only_finding(
        index_findings(&index, &[]),
        DeclarationIntegrityKind::CitedModuleAbsent,
    );
    assert!(finding.message.contains("probe.deleted"), "{finding:?}");

    // AND THE ONE THAT IS NOT REFUSED IS COUNTED, never silently dropped: a green that
    // cannot say what it did not cover is the instrument failure gunbc.design_argument::fail_closed names.
    let population = index_population(&index);
    assert_eq!(population.citations, 2);
    assert_eq!(population.citations_outside_index, 1);
}

// DESIGN's third emit-stage escape mode is a JOIN, not a specimen count: a module is in
// the retained population when an ordinary module cites it as an authority and no import
// edge reaches it. Both directions are planted so a collector that merely counts citations,
// or one that mistakes deliberately-false fixture text for authority demand, cannot pass.
#[test]
fn cited_authority_without_an_import_edge_is_named_until_an_edge_reaches_it() {
    let tree = fixture_tree(&[
        AUTHORITY,
        (
            "citer.dag",
            "module probe.citer\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
             data citation: DeclarationRef = DeclarationRef {\n  \
             module_path: \"probe.authority\",\n  decl_name: \"real_declaration\",\n  \
             field: WholeDeclaration\n}\n",
        ),
    ]);
    let index = read_index(&tree);
    assert_eq!(
        index_population(&index).cited_authorities_without_import_edges,
        vec!["probe.authority"],
        "the retained population carries its identity, not only one counted specimen"
    );

    author(
        &tree,
        "consumer.dag",
        "module probe.consumer\n\nimport probe.authority { real_declaration }\n\n\
         data consumes_authority: Bool = real_declaration\n",
    );
    let index = read_index(&tree);
    assert_eq!(
        index_population(&index).cited_authorities_without_import_edges,
        Vec::<String>::new(),
        "one real import edge reaches and therefore removes the authority from the remainder"
    );
}

#[test]
fn retained_authorities_partition_by_a_call_to_the_cited_declaration() {
    let index = fixture_index(&[
        ("invoked.dag", "module probe.invoked\n\nfn probe_call() -> Bool { true }\n"),
        ("data_only.dag", "module probe.data_only\n\ndata authority: Bool = true\n"),
        ("citer.dag", "module probe.citer\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
         data called_ref: DeclarationRef = DeclarationRef { module_path: \"probe.invoked\", decl_name: \"probe_call\", field: WholeDeclaration }\n\n\
         data data_ref: DeclarationRef = DeclarationRef { module_path: \"probe.data_only\", decl_name: \"authority\", field: WholeDeclaration }\n\n\
         fn invokes() -> Bool { probe_call() }\n"),
    ]);
    let population = index_population(&index);
    assert_eq!(
        population.cited_and_called_without_import_edges,
        vec!["probe.invoked"]
    );
    assert_eq!(
        population.cited_not_called_without_import_edges,
        vec!["probe.data_only"]
    );
}

#[test]
fn fixture_citation_does_not_claim_authority_reachability() {
    let index = fixture_index(&[
        AUTHORITY,
        ("citer_fixture.dag", "module probe.test.citer\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
         data citation: DeclarationRef = DeclarationRef {\n  \
         module_path: \"probe.authority\",\n  decl_name: \"real_declaration\",\n  \
         field: WholeDeclaration\n}\n"),
    ]);
    assert_eq!(
        index_population(&index).cited_authorities_without_import_edges,
        Vec::<String>::new(),
        "fixture text is evidence input, not a claim that its target is a live authority"
    );
}

#[test]
fn fixture_import_does_not_fabricate_production_authority_reachability() {
    let index = fixture_index(&[
        AUTHORITY,
        (
            "citer.dag",
            "module probe.citer\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
             data citation: DeclarationRef = DeclarationRef {\n  \
             module_path: \"probe.authority\",\n  decl_name: \"real_declaration\",\n  \
             field: WholeDeclaration\n}\n",
        ),
        (
            "consumer_fixture.dag",
            "module probe.test.consumer\n\nimport probe.authority { real_declaration }\n\n\
             data fixture_consumes_authority: Bool = real_declaration\n",
        ),
    ]);

    assert_eq!(
        index_population(&index).cited_authorities_without_import_edges,
        vec!["probe.authority"],
        "a fixture import is evidence input, not production reachability"
    );
}

// The live credentials defect is intentionally NOT this control: another change may repair it,
// which must not make the evidence permanently green. These two caller-authored modules keep the
// compiler's refusing and accepting directions under the fixture's control.
#[test]
fn orphan_entry_compile_has_a_controlled_red_and_clean_control() {
    let bad = compile_dag_multi_module_fixture(
        &["probe_bad.dag".to_string()],
        &["module probe.bad\n\nfn broken() -> Bool { missing_value }\n".to_string()],
        "probe_bad.dag",
    );
    assert!(
        matches!(bad, MultiModuleCompileFixtureOutcome::CompileRefused { .. }),
        "the controlled orphan with an undefined value must refuse, got {bad:?}"
    );

    let clean = compile_dag_multi_module_fixture(
        &["probe_clean.dag".to_string()],
        &["module probe.clean\n\ndata okay: Bool = true\n".to_string()],
        "probe_clean.dag",
    );
    assert!(
        matches!(
            clean,
            MultiModuleCompileFixtureOutcome::CompileCompleted { .. }
        ),
        "the controlled clean orphan must compile, got {clean:?}"
    );
}

// ARM 3 — module authorship. The live corpus is 72 of 72 green, so this is the arm whose
// red MUST be authorable somewhere or the check is a decoration. It is authorable here.
#[test]
fn lens_without_construction_justification_is_refused() {
    let index = fixture_index(&[(
        "lens.dag",
        "module v2.lens.probe_fixture_lens\n\ndata some_other_declaration: Bool = true\n",
    )]);
    let finding = only_finding(
        index_findings(&index, &[]),
        DeclarationIntegrityKind::LensAuthorshipAbsent,
    );
    assert!(
        finding.message.contains("v2.lens.probe_fixture_lens"),
        "{finding:?}"
    );
}

// ARM 3's positive control, and it is the one that keeps the arm honest: the SAME module
// carrying the declaration must be clean, so the refusal is a function of the authorship
// fact and not of the module's name.
#[test]
fn lens_with_construction_justification_stays_clean() {
    let index = fixture_index(&[(
        "lens.dag",
        "module v2.lens.probe_fixture_lens\n\ndata construction_justification: Bool = true\n",
    )]);
    assert!(index_findings(&index, &[]).is_empty());
    assert_eq!(
        index_population(&index).lens_modules,
        1,
        "the green must name a nonzero denominator, or it covered nothing"
    );
}

fn whole_citation(citer: &str, carrier: &str, target: &str, decl: &str) -> String {
    format!(
        "module {citer}\n\nimport std.decl_ref {{ DeclarationRef, WholeDeclaration }}\n\n\
        data {carrier}: DeclarationRef = DeclarationRef {{\n  module_path: \"{target}\",\n  \
        decl_name: \"{decl}\",\n  field: WholeDeclaration,\n}}\n"
    )
}

// Passing the production roster here would mark unrelated rows as spent.
fn debt_findings(
    index: &DeclarationIndex,
    roster: &[CitationSiteRow],
) -> Vec<DeclarationIntegrityFinding> {
    index_findings(
        index,
        &[(roster, RosterCheck::Debt("PRE_EXISTING_CITATION_DEBT"))],
    )
}

const DEBT_ROSTER: [CitationSiteRow; 1] = [(
    "probe.citer",
    "probe_citation",
    "probe.authority",
    "no_such_declaration",
    "",
)];

#[test]
fn a_debt_row_whose_citation_still_refuses_is_live() {
    let source = whole_citation(
        "probe.citer",
        "probe_citation",
        "probe.authority",
        "no_such_declaration",
    );
    let index = fixture_index(&[AUTHORITY, ("citer.dag", &source)]);
    // PRECONDITION: the citation was extracted at all. A citation the extractor missed is
    // indistinguishable from one the roster suppressed.
    plant_cites(
        &index,
        "probe.citer",
        "probe.authority",
        "no_such_declaration",
    );
    assert_eq!(
        debt_findings(&index, &DEBT_ROSTER),
        Vec::new(),
        "the row is live and suppresses its own citation"
    );
    // The SAME tree with an EMPTY roster must refuse, or the suppression above is not
    // suppression — it is the wall failing to judge the citation at all.
    assert_eq!(
        index_findings(&index, &[]).len(),
        1,
        "unenrolled, the citation must refuse; otherwise the enrolled case proves nothing"
    );
}

#[test]
fn a_debt_row_whose_citation_stopped_refusing_is_spent_and_refuses() {
    let index = fixture_index(&[AUTHORITY]);
    // Nothing cites the roster's target, so the row is spent.
    let issue = only_finding(
        debt_findings(&index, &DEBT_ROSTER),
        DeclarationIntegrityKind::CitationDebtRowStale,
    );
    assert!(issue.message.contains("no_such_declaration"), "{issue:?}");
}

// The empty roster accepts the fixture. The live roster has unrelated rows
// that must appear spent on this small tree.
#[test]
fn the_debt_arm_is_corpus_scoped_not_index_scoped() {
    let index = fixture_index(&[AUTHORITY]);
    assert_eq!(
        index_findings(&index, &[]),
        Vec::new(),
        "the production debt roster must not reach a fixture tree through index_findings"
    );
    assert!(
        !corpus_findings(&index).is_empty(),
        "corpus_findings carries the debt arm, so the production roster is spent over a \
         fixture tree — which is exactly why the arm may not live in index_findings"
    );
}

// A fixture has no implicit exemptions from the live corpus.
#[test]
fn the_production_roster_does_not_reach_an_arbitrary_tree() {
    let source = whole_citation(
        "probe.citer",
        "probe_citation",
        "probe.absent",
        "builtin_function_registry",
    );
    let index = fixture_index(&[
        ("citer.dag", &source),
        (
            "absent.dag",
            "module probe.absent\n\ndata other: Bool = true\n",
        ),
    ]);
    only_finding(
        index_findings(&index, &[]),
        DeclarationIntegrityKind::CitedDeclarationAbsent,
    );
}

#[track_caller]
fn assert_production_suppression(index: &DeclarationIndex) {
    let missing = |findings: Vec<DeclarationIntegrityFinding>| {
        findings
            .into_iter()
            .filter(|f| f.kind == DeclarationIntegrityKind::CitedDeclarationAbsent)
            .collect::<Vec<_>>()
    };
    let unenrolled = missing(index_findings(index, &[]));
    assert_eq!(
        unenrolled.len(),
        1,
        "expected one missing declaration without the roster, got {unenrolled:?}"
    );
    let enrolled = missing(corpus_findings(index));
    assert!(
        enrolled.is_empty(),
        "the production roster must cover the planted citation, got {enrolled:?}"
    );
}

// This reproduces the exact std.encoding exemption. The empty roster must
// report the citation which the live roster suppresses. A second caller
// that names the same target still needs its own exemption.
fn registry_citations(enrolled: &str, extra: &[(&str, &str)]) -> DeclarationIndex {
    let source = whole_citation(
        "std.encoding",
        "utf8_decode_bytes_host_realization_marker",
        "std.bytes",
        "builtin_function_registry",
    );
    let tree = fixture_tree(&[
        (
            "bytes.dag",
            "module std.bytes\n\ndata something_else: Bool = true\n",
        ),
        (enrolled, &source),
    ]);
    for &(basename, contents) in extra {
        author(&tree, basename, contents);
    }
    let index = read_index(&tree);
    plant_cites(
        &index,
        "std.encoding",
        "std.bytes",
        "builtin_function_registry",
    );
    assert!(
        !plant(&index, "std.bytes")
            .declared
            .contains("builtin_function_registry"),
        "PLANT MALFORMED: std.bytes must NOT declare the cited name, or there is nothing to \
         refuse and nothing to suppress"
    );

    index
}

#[test]
fn corpus_findings_is_wired_to_the_production_suppression_roster() {
    assert_production_suppression(&registry_citations("citer.dag", &[]));
}

const CONTROL_ROSTER: [CitationSiteRow; 1] = [(
    "probe.citer",
    "probe_citation",
    "probe.authority",
    "deliberately_absent_RED",
    "",
)];

// Use the same resolving citation to check the two different verdicts.
// The planted control has lost its force. The next-rung trigger has fired.
fn control_index(authority: (&str, &str)) -> DeclarationIndex {
    let source = whole_citation(
        "probe.citer",
        "probe_citation",
        "probe.authority",
        "deliberately_absent_RED",
    );
    let index = fixture_index(&[authority, ("citer.dag", &source)]);
    plant_cites(
        &index,
        "probe.citer",
        "probe.authority",
        "deliberately_absent_RED",
    );
    index
}

fn resolved_control_index() -> DeclarationIndex {
    let index = control_index((
        "authority.dag",
        "module probe.authority\n\ndata deliberately_absent_RED: Bool = true\n",
    ));
    plant_declares(&index, "probe.authority", "deliberately_absent_RED");
    index
}

#[test]
fn a_planted_control_that_still_refuses_is_healthy() {
    let index = control_index(AUTHORITY);
    assert_eq!(
        index_findings(&index, &[(&CONTROL_ROSTER, RosterCheck::Control)]),
        Vec::new(),
        "a control that still refuses is doing its job and must not be reported"
    );
}

#[test]
fn a_planted_control_that_resolves_has_lost_its_power_and_refuses() {
    let index = resolved_control_index();
    only_finding(
        index_findings(&index, &[(&CONTROL_ROSTER, RosterCheck::Control)]),
        DeclarationIntegrityKind::PlantedControlNoLongerRefuses,
    );
}

// Exercise a real trigger site through the corpus entry point.
#[test]
fn corpus_findings_suppresses_outside_modeled_guarantee_trigger_citation_site() {
    let source = whole_citation(
        "v2.lens.grounding",
        "grounding_name_only_residual_boundary",
        "v2.lens.grounding",
        "confirm_judge_should_ground",
    );
    let index = fixture_index(&[("grounding.dag", &source)]);
    plant_cites(
        &index,
        "v2.lens.grounding",
        "v2.lens.grounding",
        "confirm_judge_should_ground",
    );
    assert!(
        !plant(&index, "v2.lens.grounding")
            .declared
            .contains("confirm_judge_should_ground"),
        "PLANT MALFORMED: confirm_judge_should_ground must stay absent or there is nothing to refuse"
    );

    assert_production_suppression(&index);
}

#[test]
fn a_next_rung_trigger_that_resolves_is_the_stamp_firing_not_a_lost_control() {
    let index = resolved_control_index();
    let fired = only_finding(
        index_findings(&index, &[(&CONTROL_ROSTER, RosterCheck::Trigger)]),
        DeclarationIntegrityKind::NextRungTriggerCitationResolved,
    );
    assert!(
        fired.message.contains("stamp's climb has fired"),
        "must not reuse the planted-control lost-power sentence, got {}",
        fired.message
    );
    assert!(
        !fired.message.contains("lost its discriminating power"),
        "meaning fork: a successful climb reported as a lost control, got {}",
        fired.message
    );
}

// Omitting the field once left a real citation unlisted and the exemption for it spent.
#[test]
fn a_roster_row_on_the_wrong_identity_desynchronizes_both_arms() {
    let index = fixture_index(&[
        (
            "authority.dag",
            "module probe.authority\n\ndata real_declaration: Bool = true\n",
        ),
        (
            "citer.dag",
            "module probe.citer\n\nimport std.decl_ref { DeclarationRef, NamedField }\n\n\
             data probe_citation: DeclarationRef = DeclarationRef {\n\
             \u{20}\u{20}module_path: \"probe.authority\",\n\
             \u{20}\u{20}decl_name: \"absent_declaration\",\n\
             \u{20}\u{20}field: NamedField { field_name: \"price\" },\n}\n",
        ),
    ]);
    plant_cites(
        &index,
        "probe.citer",
        "probe.authority",
        "absent_declaration",
    );

    // THE MISMATCH: the row names the same declaration with NO field, the citation has one.
    let mismatched = [(
        "probe.citer",
        "probe_citation",
        "probe.authority",
        "absent_declaration",
        "",
    )];
    let both = debt_findings(&index, &mismatched);
    assert_eq!(
        both.len(),
        2,
        "the citation is unlisted and the wrong row is spent {both:?}"
    );
    assert_eq!(
        both[0].kind,
        DeclarationIntegrityKind::CitedDeclarationAbsent
    );
    assert_eq!(both[1].kind, DeclarationIntegrityKind::CitationDebtRowStale);

    // Looking up the citation once must still report every spent row.
    let repeated = debt_findings(&index, &[mismatched[0]; 2]);
    assert_eq!(
        repeated,
        [both[0].clone(), both[1].clone(), both[1].clone()]
    );

    // At the correct identity both findings disappear.
    let matched = [(
        "probe.citer",
        "probe_citation",
        "probe.authority",
        "absent_declaration",
        "price",
    )];
    assert_eq!(
        debt_findings(&index, &matched),
        Vec::new(),
        "the corrected row suppresses the citation and stays live"
    );
}

// A fixture carrier is still responsible for each citation it makes.
#[test]
fn a_refusing_citation_inside_a_fixture_carrier_is_judged() {
    let index = fixture_index(&[
        AUTHORITY,
        ("witness_fixture.dag", "module probe.test.witness\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
         data cite: DeclarationRef = DeclarationRef {\n\u{20}\u{20}module_path: \
         \"probe.authority\",\n\u{20}\u{20}decl_name: \"no_such_declaration\",\n\u{20}\u{20}\
         field: WholeDeclaration,\n}\n"),
    ]);
    // PRECONDITION 1: the module really is classified as a fixture carrier, or this test
    // proves nothing about the class it is named for.
    let record = plant(&index, "probe.test.witness");
    assert!(
        record.is_fixture_carrier,
        "PLANT MALFORMED: `probe.test.witness` must be a fixture carrier for this arm to bite"
    );
    // PRECONDITION 2: the citation was extracted.
    plant_cites(
        &index,
        "probe.test.witness",
        "probe.authority",
        "no_such_declaration",
    );
    // THE VERDICT: unexempted, a fixture carrier's refusing citation is an ordinary finding.
    only_finding(
        index_findings(&index, &[]),
        DeclarationIntegrityKind::CitedDeclarationAbsent,
    );
}

#[test]
fn a_fixture_citation_exemption_suppresses_only_its_own_identity() {
    let index = fixture_index(&[
        AUTHORITY,
        ("witness_fixture.dag", "module probe.test.witness\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
         data planted: DeclarationRef = DeclarationRef {\n\u{20}\u{20}module_path: \
         \"probe.authority\",\n\u{20}\u{20}decl_name: \"deliberately_absent\",\n\u{20}\u{20}\
         field: WholeDeclaration,\n}\n\ndata stale: DeclarationRef = DeclarationRef {\n\
         \u{20}\u{20}module_path: \"probe.authority\",\n\u{20}\u{20}decl_name: \
         \"accidentally_absent\",\n\u{20}\u{20}field: WholeDeclaration,\n}\n"),
    ]);
    plant_cites(
        &index,
        "probe.test.witness",
        "probe.authority",
        "deliberately_absent",
    );
    plant_cites(
        &index,
        "probe.test.witness",
        "probe.authority",
        "accidentally_absent",
    );
    // Both refuse with no roster — the denominator this test measures against.
    assert_eq!(
        index_findings(&index, &[]).len(),
        2,
        "both planted citations must refuse unenrolled"
    );
    // Exempting ONE leaves the OTHER refusing. This is the whole content of the repair: the
    // exemption is keyed on the citation, so it cannot cover a sibling in the same module.
    let roster = [(
        "probe.test.witness",
        "planted",
        "probe.authority",
        "deliberately_absent",
        "",
    )];
    let issue = only_finding(
        debt_findings(&index, &roster),
        DeclarationIntegrityKind::CitedDeclarationAbsent,
    );
    assert!(issue.message.contains("accidentally_absent"), "{issue:?}");
}

#[test]
fn a_fixture_exemption_whose_citation_resolves_is_spent_and_refuses() {
    let index = fixture_index(&[
        AUTHORITY,
        ("witness_fixture.dag", "module probe.test.witness\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
         data cite: DeclarationRef = DeclarationRef {\n\u{20}\u{20}module_path: \
         \"probe.authority\",\n\u{20}\u{20}decl_name: \"real_declaration\",\n\u{20}\u{20}\
         field: WholeDeclaration,\n}\n"),
    ]);
    // PRECONDITION: the citation RESOLVES — `real_declaration` is declared by AUTHORITY. A
    // roster row over a resolving citation is exactly a spent row.
    plant_cites(
        &index,
        "probe.test.witness",
        "probe.authority",
        "real_declaration",
    );
    assert_eq!(
        index_findings(&index, &[]),
        Vec::new(),
        "PLANT MALFORMED: `real_declaration` must resolve for this to be a SPENT row"
    );
    let roster = [(
        "probe.test.witness",
        "cite",
        "probe.authority",
        "real_declaration",
        "",
    )];
    let issue = only_finding(
        index_findings(
            &index,
            &[(&roster, RosterCheck::Debt("FIXTURE_CARRIER_EXEMPTIONS"))],
        ),
        DeclarationIntegrityKind::CitationDebtRowStale,
    );
    assert!(
        issue.message.contains("FIXTURE_CARRIER_EXEMPTIONS"),
        "{issue:?}"
    );
}

// The live roster must exempt the existing site and refuse a second caller.
#[test]
fn a_new_citation_of_an_enrolled_target_from_another_module_still_refuses() {
    let newcomer = whole_citation(
        "probe.newcomer",
        "fresh_citation",
        "std.bytes",
        "builtin_function_registry",
    );
    let index = registry_citations("enrolled.dag", &[("newcomer.dag", &newcomer)]);
    plant_cites(
        &index,
        "probe.newcomer",
        "std.bytes",
        "builtin_function_registry",
    );
    assert_eq!(
        index_findings(&index, &[]).len(),
        2,
        "unenrolled, both citations must refuse; otherwise the enrolled case proves nothing"
    );

    let missing = corpus_findings(&index)
        .into_iter()
        .filter(|f| f.kind == DeclarationIntegrityKind::CitedDeclarationAbsent)
        .collect();
    let issue = only_finding(missing, DeclarationIntegrityKind::CitedDeclarationAbsent);
    assert!(issue.message.contains("probe.newcomer"), "{issue:?}");
}

// A second module must still answer for a citation of the same target.
#[test]
fn a_roster_row_exempts_its_own_citer_and_no_other() {
    let tree = fixture_tree(&[AUTHORITY]);
    for (basename, module) in [("citer.dag", "probe.citer"), ("other.dag", "probe.other")] {
        let source = whole_citation(module, "cite", "probe.authority", "no_such_declaration");
        author(&tree, basename, &source);
    }
    let index = read_index(&tree);
    for module in ["probe.citer", "probe.other"] {
        plant_cites(&index, module, "probe.authority", "no_such_declaration");
    }
    let roster = [(
        "probe.citer",
        "cite",
        "probe.authority",
        "no_such_declaration",
        "",
    )];
    let issue = only_finding(
        debt_findings(&index, &roster),
        DeclarationIntegrityKind::CitedDeclarationAbsent,
    );
    assert!(issue.message.contains("probe.other"), "{issue:?}");
}

// Two declarations in one module may cite the same target independently.
#[test]
fn a_second_citation_of_an_enrolled_target_in_another_declaration_still_refuses() {
    let index = fixture_index(&[
        AUTHORITY,
        (
            "citer.dag",
            "module probe.citer\n\nimport std.decl_ref { DeclarationRef, WholeDeclaration }\n\n\
             data enrolled: DeclarationRef = DeclarationRef {\n\
             \u{20}\u{20}module_path: \"probe.authority\",\n\
             \u{20}\u{20}decl_name: \"no_such_declaration\",\n\
             \u{20}\u{20}field: WholeDeclaration,\n}\n\n\
             data authored_later: DeclarationRef = DeclarationRef {\n\
             \u{20}\u{20}module_path: \"probe.authority\",\n\
             \u{20}\u{20}decl_name: \"no_such_declaration\",\n\
             \u{20}\u{20}field: WholeDeclaration,\n}\n",
        ),
    ]);
    // PRECONDITION: both citations are indexed, and each is attributed to its OWN declaration.
    // Without this, one finding below could be one citation the extractor missed.
    let record = plant(&index, "probe.citer");
    let homes: Vec<&str> = record
        .cited
        .iter()
        .map(|c| c.in_declaration.as_str())
        .collect();
    assert_eq!(
        homes,
        vec!["enrolled", "authored_later"],
        "PLANT MALFORMED: each citation must be attributed to the declaration that carries it"
    );
    assert_eq!(
        index_findings(&index, &[]).len(),
        2,
        "unenrolled, both citations must refuse"
    );

    let roster = [(
        "probe.citer",
        "enrolled",
        "probe.authority",
        "no_such_declaration",
        "",
    )];
    only_finding(
        debt_findings(&index, &roster),
        DeclarationIntegrityKind::CitedDeclarationAbsent,
    );
}

#[test]
fn an_import_member_only_counts_as_a_type_read_inside_a_declaration() {
    let index = fixture_index(&[(
        "reader.dag",
        "module probe.reader\n\nimport probe.types { Used, Unused }\n\n\
         fn identity(x: Used) -> Used { x }\n",
    )]);
    let record = plant(&index, "probe.reader");
    assert_eq!(
        record.authored_type_references,
        [("identity".into(), "Used".into())].into()
    );
}

#[test]
fn a_local_value_shadows_calls_and_values_but_keeps_the_type_read() {
    let index = fixture_index(&[(
        "reader.dag",
        "module probe.reader\n\n\
         fn local(Tag: fn(Tag) -> Tag) -> Tag { Tag(Tag) }\n",
    )]);
    let record = plant(&index, "probe.reader");
    let read = ("local".into(), "Tag".into());
    assert!(record.authored_type_references.contains(&read));
    assert!(!record.called_occurrences.contains(&read));
    assert!(!record.value_occurrences.contains(&read));
}

#[test]
fn nested_calls_and_value_reads_respect_local_binders_and_argument_labels() {
    let index = fixture_index(&[(
        "reader.dag",
        "module probe.reader\n\n\
         fn outer(x: Int) -> Int { take(label: convert(x)) }\n\
         fn local(convert: fn(Int) -> Int) -> Int { convert(x) }\n",
    )]);
    let record = plant(&index, "probe.reader");
    assert_eq!(
        record.called_occurrences,
        [
            ("outer".into(), "take".into()),
            ("outer".into(), "convert".into()),
        ]
        .into()
    );
    assert_eq!(
        record.value_occurrences,
        [("local".into(), "x".into())].into()
    );
}

#[test]
fn authored_type_reads_include_parameters_and_nested_return_types() {
    let index = fixture_index(&[(
        "reader.dag",
        "module probe.reader\n\n\
         fn both(x: Tag) -> Other { x }\n\
         fn produce_tag() -> Tag { value }\n\
         fn factory() -> fn(Tag) -> Other { identity }\n",
    )]);
    let record = plant(&index, "probe.reader");
    let both = ("both".into(), "Tag".into());
    let output = ("produce_tag".into(), "Tag".into());
    let factory = ("factory".into(), "Tag".into());
    assert!(record.authored_type_references.contains(&both));
    assert!(record.authored_type_references.contains(&output));
    assert!(record.authored_type_references.contains(&factory));
}
