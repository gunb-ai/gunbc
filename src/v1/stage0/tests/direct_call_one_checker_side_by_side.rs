//! Measurement-harness skeleton for v1-one-type-checker first_slice
//! (gunbc.plans.names_without_imports; piece owner sharp-koi-11, PR2
//! full-path-direct-read). Serves the side-by-side measurement of the OLD
//! direct-call argument rule against the ONE-CHECKER candidate over the two
//! source sets (native-seven closure; the v2-bootstrap emitted closures named
//! by gunbc.emitted_subject_build_gate rows).
//!
//! Spine symbols (04_infer.dag, anchored by symbol not line; verified by grep
//! at 0cd98f3e249):
//! - OLD rule: `direct_call_argument_inhabitance_diags` ->
//!   `declared_type_obligation_diags` ->
//!   `declared_type_conformance_diags_core` (arm order: cardinality ->
//!   text_crossing_by_identity -> kernel inhabitation -> nominal product).
//! - ONE-CHECKER candidate: `type_match_for_direct_call_target`
//!   (DeclaredCallableResolved arm -> `borrowed_callable_sig_call_type` ->
//!   `borrowed_callable_call_type`; identity-resolved arm returns none).
//!
//! Buckets per direct-call argument site:
//! - `same`            both rules accept, or both refuse
//! - `one_checker_only` candidate refuses, old rule accepts (MUST be classed)
//! - `old_only`        old rule refuses, candidate accepts
//!
//! Classes for `one_checker_only`: `optional_at_required`, `brand_alias`,
//! `anonymous_record`, `cardinality`, or `new`. A `new` class inside a gate
//! closure is STOP-rule material: it goes to stern-ant-257 with the sites.
//!
//! print_protocol (one line per site, stdout via --nocapture):
//!   SIDE_BY_SIDE|set=<name>|site=<module.fn#arg_i>|old=<accept|refuse|none>|
//!   one_checker=<accept|refuse|unobserved>|bucket=<same|one_checker_only|
//!   old_only|none>|class=<optional_at_required|brand_alias|anonymous_record|
//!   cardinality|new|none>
//! Run: cargo test -p v1-compiler --test direct_call_one_checker_side_by_side
//!      -- --nocapture
//! Measurement runs are --local from the judging checkout's own build
//! (private target, heavy-fifo, heavy-gate); a remote verdict is not a control
//! for a src/v1 change (fierce-dove-781 ruling 2026-12-17).
//!
//! SKELETON STATE: the entry point and print protocol are stable; the bodies
//! for the two source sets and the per-site old/one-checker pairing are the
//! fill-in (site enumeration over the resolved AST and the candidate call are
//! wired when sharp-koi-11's PR2 hunks land, since the candidate's live call
//! shape moves under them). Until then every set yields exactly one
//! protocol row with one_checker=unobserved and bucket=none, and the tests
//! assert the protocol shape only.

use std::rc::Rc;

use v1_compiler::v1_compiler_compile::{compile_to_resolved, SourceFile};
use v1_compiler::v1_std_core::{diagnostic_to_message, is_error_diagnostic};

#[allow(dead_code)] // used by the source-set fill-in alongside SOURCE_SETS
fn src(path: &str, content: &str) -> Rc<SourceFile> {
    Rc::new(SourceFile {
        path: path.to_string(),
        content: content.to_string(),
    })
}

/// The two source sets the measurement must sweep, keyed by set name. The
/// fixture sources are the fill-in: the native-seven closure list and the
/// on-disk paths named by gunbc.emitted_subject_build_gate rows land here
/// (paths verified to exist before a set is added).
pub const SOURCE_SETS: [&str; 2] = ["native_seven", "emitted_gate_closure"];

/// A side-by-side verdict row for one direct-call argument site.
#[derive(Debug, Clone)]
pub struct SideBySideRow {
    pub set: String,
    pub site: String,
    pub old: String,
    pub one_checker: String,
    pub bucket: String,
    pub class: String,
}

impl SideBySideRow {
    pub fn to_protocol_line(&self) -> String {
        format!(
            "SIDE_BY_SIDE|set={}|site={}|old={}|one_checker={}|bucket={}|class={}",
            self.set, self.site, self.old, self.one_checker, self.bucket, self.class
        )
    }
}

/// Classify a one-checker-only refusal. Keyword-driven in the skeleton; the
/// fill-in keys the classes on the diagnostic's structural cause, not its text.
pub fn classify_one_checker_only(diagnostic_text: &str) -> &'static str {
    let t = diagnostic_text.to_lowercase();
    if t.contains("optional") || t.contains("missing argument") {
        "optional_at_required"
    } else if t.contains("brand") || t.contains("alias") {
        "brand_alias"
    } else if t.contains("record") || t.contains("field") {
        "anonymous_record"
    } else if t.contains("arity") || t.contains("arguments") {
        "cardinality"
    } else {
        "new"
    }
}

/// The stable entry point: one sweep of the side-by-side measurement over a
/// named source set. Skeleton body: compiles the set's fixture sources (empty
/// until the fill-in), collects error diagnostics whose text touches call
/// arguments as old-rule refusals, and marks every row one_checker=unobserved
/// until the candidate call is wired against sharp-koi-11's PR2 call shape.
pub fn side_by_side_direct_call_verdicts(source_set: &str) -> Vec<SideBySideRow> {
    let fixtures: Vec<Rc<SourceFile>> = match source_set {
        // Fill-in: the native-seven closure and the emitted-gate-closure
        // source lists (paths checked against gunbc.emitted_subject_build_gate
        // rows before they are added).
        _ => Vec::new(),
    };

    let msgs: Vec<String> = if fixtures.is_empty() {
        Vec::new()
    } else {
        let resolved = compile_to_resolved(Rc::new(fixtures.into()));
        resolved
            .diagnostics
            .iter()
            .filter(|d| is_error_diagnostic(d.diagnostic.clone()))
            .map(|d| diagnostic_to_message(d.diagnostic.clone()))
            .collect()
    };

    let mut rows: Vec<SideBySideRow> = Vec::new();
    for (i, m) in msgs.iter().enumerate() {
        let lower = m.to_lowercase();
        if !(lower.contains("argument") || lower.contains("call") || lower.contains("type")) {
            continue;
        }
        rows.push(SideBySideRow {
            set: source_set.to_string(),
            site: format!("diag_{}", i),
            old: "refuse".to_string(),
            one_checker: "unobserved".to_string(),
            bucket: "old_only".to_string(),
            class: classify_one_checker_only(m).to_string(),
        });
    }
    if rows.is_empty() {
        rows.push(SideBySideRow {
            set: source_set.to_string(),
            site: "-".to_string(),
            old: "none".to_string(),
            one_checker: "unobserved".to_string(),
            bucket: "none".to_string(),
            class: "none".to_string(),
        });
    }
    rows
}

fn assert_protocol(rows: &[SideBySideRow], expected_set: &str) {
    assert!(!rows.is_empty(), "every swept set emits >= 1 protocol row");
    for r in rows {
        assert_eq!(r.set, expected_set);
        let line = r.to_protocol_line();
        assert!(
            line.starts_with("SIDE_BY_SIDE|set="),
            "malformed row: {line}"
        );
        assert!(line.contains("|site=") && line.contains("|bucket=") && line.contains("|class="));
        assert!(
            ["accept", "refuse", "none"].contains(&r.old.as_str()),
            "bad old verdict: {}",
            r.old
        );
        assert!(
            ["accept", "refuse", "unobserved"].contains(&r.one_checker.as_str()),
            "bad one_checker verdict: {}",
            r.one_checker
        );
        assert!(
            ["same", "one_checker_only", "old_only", "none"].contains(&r.bucket.as_str()),
            "bad bucket: {}",
            r.bucket
        );
        if r.bucket == "one_checker_only" {
            assert!(
                [
                    "optional_at_required",
                    "brand_alias",
                    "anonymous_record",
                    "cardinality",
                    "new",
                ]
                .contains(&r.class.as_str()),
                "one_checker_only rows must be classed: {}",
                r.class
            );
        }
    }
}

#[test]
fn native_seven_set_emits_protocol_rows() {
    let rows = side_by_side_direct_call_verdicts("native_seven");
    for r in rows.iter() {
        println!("{}", r.to_protocol_line());
    }
    assert_protocol(&rows, "native_seven");
}

#[test]
fn emitted_gate_closure_set_emits_protocol_rows() {
    let rows = side_by_side_direct_call_verdicts("emitted_gate_closure");
    for r in rows.iter() {
        println!("{}", r.to_protocol_line());
    }
    assert_protocol(&rows, "emitted_gate_closure");
}

#[test]
fn unknown_set_still_emits_a_no_sites_row() {
    let rows = side_by_side_direct_call_verdicts("no_such_set");
    assert_eq!(rows.len(), 1);
    assert_eq!(rows[0].site, "-");
    assert_eq!(rows[0].bucket, "none");
    assert_eq!(rows[0].one_checker, "unobserved");
}

#[test]
fn classification_names_the_four_classes_and_new() {
    assert_eq!(
        classify_one_checker_only("optional argument at required"),
        "optional_at_required"
    );
    assert_eq!(
        classify_one_checker_only("brand alias mismatch"),
        "brand_alias"
    );
    assert_eq!(
        classify_one_checker_only("anonymous record field"),
        "anonymous_record"
    );
    assert_eq!(
        classify_one_checker_only("wrong arity: 2 arguments"),
        "cardinality"
    );
    assert_eq!(classify_one_checker_only("some other cause"), "new");
}
