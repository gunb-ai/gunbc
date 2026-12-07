// SITE 5 (resolve_node_bounded, src/v1/04_resolve.dag ~L868-884): the measure bracket must ask the
// KERNEL IDENTITY OF THE RESOLVED DECLARATION, not of the authored reference node. Before the fix
// the guard read resolved_node_is_kernel_identity_for_name(node: n, ...) on the incoming AUTHORED
// reference; a genuine kernel home path written qualified (std.types.Bool, with std.types
// unimported and not a containment ancestor) carries a SOURCE span, so the kernel-mint pseudo-file
// test on the authored node reads "not kernel", the guard stays armed, and
// type_ref_measure_binding_authority returns TypeRefMeasureDisagreesWithProduction -> a blocking
// diagnostic the leaf-name exemption used to grant. The fix checks the RESOLVED node with
// resolved_reference_is_kernel_name -- the declaration-home check (the node is the kernel mint OR its
// declaring (module_path, decl_name) is a std.kernel_spelling home) -- so a full path to the kernel's
// own home (std.types.Bool, a CORPUS declaration with a source span, not a mint) is exempt exactly as a
// bare kernel is, while a lookalike with no home row (v2.std.text.String) still runs the measure.
//
// The census route (compile_dag_diagnostic_census) arms type_ref_hit_ne_bind_measure_active for the
// nested compile (see gunbc.compile_diagnostic_census: "the census compiles a synthetic single-module
// source ... WITH type_ref_hit_ne_bind_measure_active armed"), so these run the REAL measure path.
//
// RUNG, stated honestly: this is a cargo integration test in the v1 seed; NO CI step runs it
// (gunbc.rung_drop v1_required_lanes_withdrawn). It is executed by
// `cargo test -p v1-compiler --test site5_kernel_home_measure_twin`. The RED (test_one) is
// established at the pre-fix head: qualified std.types.Bool reports a TypeRefMeasureBindingDisagreement
// row; after the fix it reports none.
use v1_compiler::cli_run::{compile_dag_diagnostic_census, CompileDiagnosticCensus};

const CLASS: &str = "TypeRefMeasureBindingDisagreement";

// (1) RED -> GREEN: kernel home path, unimported qualifier. Must report NO disagreement row.
const KERNEL_HOME_PATH: &str =
    "module probe_kernel_home\nfn keep(v: std.types.Bool) -> std.types.Bool { v }\n";
// (2) genuine-kernel twin: the bare kernel, unimported. Must report NO disagreement row, before and
// after the fix (is_kernel_type on the bare name short-circuits the guard).
const BARE_KERNEL: &str = "module probe_bare_kernel\nfn keep(v: Bool) -> Bool { v }\n";
// (3) foreign leaf-Bool, unimported. Must KEEP reporting the disagreement before AND after the fix:
// a match on the last segment alone must never make it the kernel Bool.
const FOREIGN_LEAF_BOOL: &str = "module probe_foreign_leaf_bool\nfn keep(v: test.fixture.kernel_home_foreign_bool.Bool) -> test.fixture.kernel_home_foreign_bool.Bool { v }\n";
// (4) qualified lookalike String (kernel String is v2.std.node.String / std.host_text.HostText, NOT
// v2.std.text.String): a full path to a NON-kernel declaration of the same leaf must NOT be exempt.
// std.host_text.HostText is the kernel String home, so that one is exempt (control 5).
const KERNEL_HOME_STRING: &str =
    "module probe_kernel_home_string\nfn keep(v: std.host_text.HostText) -> std.host_text.HostText { v }\n";

fn disagreement_rows(source: &str) -> (Vec<(String, String, i64)>, usize) {
    match compile_dag_diagnostic_census(source) {
        CompileDiagnosticCensus::Observed(rows) => {
            let total = rows.len();
            let hits = rows
                .into_iter()
                .filter(|r| r.diagnostic_class == CLASS)
                .map(|r| (r.diagnostic_class, r.subject_name, r.count))
                .collect();
            (hits, total)
        }
        CompileDiagnosticCensus::NotRunnable(cause) => {
            panic!("the census refused instead of reporting the compiled graph: {cause}")
        }
    }
}

#[test]
fn one_qualified_kernel_home_path_is_exempt_like_a_bare_kernel() {
    let (hits, total) = disagreement_rows(KERNEL_HOME_PATH);
    assert!(
        hits.is_empty(),
        "qualified std.types.Bool (a full path to the kernel's own home) reported a \
         {CLASS} row; the measure bracket is reading the authored reference, not the resolved \
         declaration. rows_total={total} hits={hits:?}"
    );
}

#[test]
fn two_bare_kernel_twin_reports_no_disagreement() {
    let (hits, _total) = disagreement_rows(BARE_KERNEL);
    assert!(
        hits.is_empty(),
        "the bare kernel Bool reported a {CLASS} row; the bare control must stay exempt. hits={hits:?}"
    );
}

#[test]
fn three_foreign_leaf_bool_is_not_exempted() {
    let (hits, total) = disagreement_rows(FOREIGN_LEAF_BOOL);
    assert!(
        !hits.is_empty(),
        "a foreign declaration with leaf Bool was exempted (no {CLASS} row); the last-segment \
         alone must never make it the kernel Bool. rows_total={total}"
    );
}

#[test]
fn four_qualified_non_kernel_string_lookalike_is_not_exempted() {
    // v2.std.text.String is FreeMonoid<Char>, not the kernel String. A full path to it must NOT be
    // exempt under the kernel-identity rule (it is a real, non-kernel declaration of leaf String).
    let src = "module probe_lookalike_string\nfn keep(v: v2.std.text.String) -> v2.std.text.String { v }\n";
    let (hits, _total) = disagreement_rows(src);
    assert!(
        !hits.is_empty(),
        "v2.std.text.String (FreeMonoid<Char>, not the kernel String) was exempted; the rule must \
         answer kernel only for the kernel's own home."
    );
}

#[test]
fn five_kernel_home_string_is_exempt() {
    let (hits, total) = disagreement_rows(KERNEL_HOME_STRING);
    assert!(
        hits.is_empty(),
        "qualified std.host_text.HostText (the kernel String home) reported a {CLASS} row; it must \
         be exempt like a bare kernel. rows_total={total} hits={hits:?}"
    );
}
