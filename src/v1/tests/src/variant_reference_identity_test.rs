//! RED/GREEN for gunbc.full-path-direct-read's variant-reference slice
//! (gunbc.declaration-identity-switchover, (a) on the manager's PR 2 list):
//! qualified constructor arms bind by DECLARATION IDENTITY, not by the leaf
//! spelling. Fixtures under fixtures/kernel_spelling_variant/:
//!   fx_client_foreign                  RED  same-name foreign constructors under a foreign prefix
//!   fx_client_own                      twin own prefix, binds by identity, must keep compiling
//!   fx_client_wrong_kind               RED  arm head is a top-level record (no constructors)
//!   fx_d2                              RED  foreign declaration SPOOFED as Optional, referenced
//!                                        BARE in its own module: main's old
//!                                        authored_name == "Optional" test synthesized Some/None
//!                                        sugar for the plain record `type Optional { tag: Int }`
//!                                        (executed on the pinned main binary: exit 0, emitted
//!                                        `Some(n) => n`); the identity test sends it to its own
//!                                        constructors, which declare no Present/Absent
//!   fx_client_optional_spelled_foreign CONTROL same spoof reached by FULL PATH: refused on main
//!                                        already, by the declaration-identity census ("ambiguous
//!                                        reference 'Optional'"), before any pattern branch --
//!                                        identical on both binaries, so it pins the pre-existing
//!                                        census wall rather than this PR's branch
//!   fx_client_optional_ok              twin canonical std.optional::Optional sugar keeps working
//!
//! The refusals are located `variant ... not found` diagnostics; emission does
//! not run for a refused entry, so `emissions` is the discriminator. Executed
//! evidence (main vs b2 binaries) is linked from the PR; this test pins it in
//! the suite.

use std::rc::Rc;

use v1_compiler::cli_run::compile_entry_emission;
use v1_compiler::v1_compiler_artifact::RenderTarget;
use v1_compiler::v1_std_core::{
    diagnostic_disposition, diagnostic_to_message, diagnostic_to_span, located_span_of,
    DiagnosticGateDisposition,
};

use crate::helpers::workspace_root;

const ROOTS: [&str; 5] = [
    "dag",
    "src/v2",
    "fixtures/kernel_spelling_variant",
    "fixtures/kernel_spelling_generic",
    "fixtures/sk11_regression",
];

fn compile(entry: &str) -> v1_compiler::cli_run::CompileRun {
    std::env::set_current_dir(workspace_root()).expect("cwd");
    compile_entry_emission(
        &ROOTS.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        entry,
        true,
        RenderTarget::Rust,
    )
}

fn refused(
    entry: &str,
    label: &str,
    expected_diag: &str,
    file_suffix: &str,
    want_line: i64,
    want_col: i64,
) {
    // AN OBSERVED REFUSAL, NOT MERELY AN EMPTY OUTPUT. files.is_empty() alone also
    // passes on NotExecuted (cli_run.rs:5732: emissions holds one record per render
    // target even for a refused transaction) and on any unrelated earlier refusal.
    // An accepted refusal must show: the run reached the subject, it carries the
    // EXPECTED GATE-BLOCKING diagnostic verbatim, located at the expected arm
    // (line and column resolved through the run's own newline indices -- the same
    // authority the CLI prints), and no files.
    let run = compile(entry);
    assert!(
        !matches!(
            &run.disposition,
            v1_compiler::cli_run::CompileDisposition::NotExecuted { .. }
        ),
        "{label}: {entry} must reach the subject to count as an observed refusal; disposition: {}",
        run.measurement_line("variant-identity-probe")
    );
    let mut observed = false;
    for emission in &run.emissions {
        let index: im::HashMap<String, Rc<v1_compiler::v1_std_core::NewlineIndex>> = emission
            .result
            .newline_indices
            .iter()
            .map(|i| (i.file.clone(), i.clone()))
            .collect();
        for d in emission.result.diagnostics.iter() {
            let message = diagnostic_to_message(d.diagnostic.clone());
            if !message.contains(expected_diag) {
                continue;
            }
            assert!(
                matches!(
                    diagnostic_disposition(d.diagnostic.clone()).gate.as_ref(),
                    DiagnosticGateDisposition::GateBlocking
                ),
                "{label}: {entry}: refusal diagnostic must be gate-blocking; got {message:?}"
            );
            let span = diagnostic_to_span(d.diagnostic.clone());
            assert!(
                span.file.ends_with(file_suffix),
                "{label}: {entry}: refusal must be located in {file_suffix}, got {}",
                span.file
            );
            let at = located_span_of(span.clone(), Rc::new(index.clone()))
                .unwrap_or_else(|| panic!("{label}: {entry}: refusal at unlocated span"));
            assert_eq!(at.start_line, want_line, "{label}: {entry}: refusal line");
            assert_eq!(at.start_col, want_col, "{label}: {entry}: refusal column");
            observed = true;
        }
    }
    assert!(
        observed,
        "{label}: {entry} must refuse with {expected_diag:?} in {file_suffix}:{want_line}:{want_col}; disposition: {}",
        run.measurement_line("variant-identity-probe")
    );
    assert!(
        run.emissions.iter().all(|e| e.result.files.is_empty()),
        "{label}: {entry} must be refused (no emitted files); disposition: {}",
        run.measurement_line("variant-identity-probe")
    );
}

fn accepted(entry: &str, label: &str, must_contain: &str) {
    let run = compile(entry);
    let emission = run.emissions.first().unwrap_or_else(|| {
        panic!(
            "{label}: {entry} must reach emission; disposition: {}",
            run.measurement_line("variant-identity-probe")
        )
    });
    let text: String = emission
        .result
        .files
        .iter()
        .map(|f| f.content.clone())
        .collect::<Vec<_>>()
        .join("\n");
    assert!(
        text.contains(must_contain),
        "{label}: emitted output must contain {must_contain:?}"
    );
}

#[test]
fn qualified_ctor_under_foreign_prefix_refuses() {
    refused(
        "fixtures/kernel_spelling_variant/fx_client_foreign.dag",
        "RED same-name foreign constructors",
        "variant 'fixtures.kernel_spelling_variant.fx_b.Leaf' not found in type 'Tree'",
        "fx_client_foreign.dag",
        9,
        5,
    );
}

#[test]
fn qualified_ctor_under_own_prefix_still_binds() {
    accepted(
        "fixtures/kernel_spelling_variant/fx_client_own.dag",
        "accepted twin own prefix",
        "fn pick_own",
    );
}

#[test]
fn wrong_kind_head_refuses() {
    refused(
        "fixtures/kernel_spelling_variant/fx_client_wrong_kind.dag",
        "RED wrong-kind head (record under a constructor arm)",
        "variant 'fixtures.kernel_spelling_variant.fx_b.Rec' not found in type 'Tree'",
        "fx_client_wrong_kind.dag",
        9,
        5,
    );
}

#[test]
fn foreign_declaration_spelled_optional_does_not_get_coproduct_sugar() {
    // fx_d2 declares `type Optional { tag: Int }` in the SAME module as the client,
    // so the scrutinee reference is BARE: main's leaf test (authored name ==
    // "Optional") answered "canonical" and synthesized Some/None sugar for a plain
    // record (executed at pinned main binary 1b6e970f...: exit 0, emitted
    // `Some(n) => n` / `Option::None => 0`). The identity test must refuse it: the
    // declaration is not std.optional::Optional.
    refused(
        "fixtures/kernel_spelling_variant/fx_d2.dag",
        "RED foreign Optional spelling (identity swap discriminator, same-module bare)",
        "variant 'Present' not found in type 'Optional'",
        "fx_d2.dag",
        13,
        5,
    );
}

#[test]
fn qualified_reference_to_foreign_optional_spelling_is_refused_by_census_both_sides() {
    // CONTROL, not a RED: the full-path reference `...fx_d.Optional` is refused on
    // MAIN already, by the declaration-identity census ("ambiguous reference
    // 'Optional': 1 candidates"), BEFORE any pattern branch -- identical refusal on
    // the b2 binary. Recorded to document the census wall over kernel-layer leaf
    // spellings reached by full path (pre-existing, outside this PR's branch).
    refused(
        "fixtures/kernel_spelling_variant/fx_client_optional_spelled_foreign.dag",
        "census-wall control: foreign Optional spelling via full path (asserted separately: its refusal is the census, not the arm gate)",
        "ambiguous reference 'Optional'",
        "fx_client_optional_spelled_foreign.dag",
        1,
        1,
    );
}

#[test]
fn qualified_variant_arms_over_inferred_cross_module_generic_coproduct_are_accepted() {
    // #17586 REGRESSION, reported by still-crab-611 with executed repros (manager msg_d20362a9).
    // A module-qualified variant arm on a scrutinee whose type is INFERRED from a cross-module
    // call returning a generic coproduct refused with "variant not found": the identity gate
    // landed in front of a producer that did not carry identity -- the instantiated call return
    // type. fx_gen_use is the permanent RED (refused on the regressed compiler, must accept on
    // any fixed one); fx_gen_let is the annotated-let twin that already passed. Observed
    // acceptance, not silence: the emitted output must contain the probe.
    accepted(
        "fixtures/sk11_regression/fx_gen_use.dag",
        "inferred generic coproduct scrutinee",
        "fn probe",
    );
    accepted(
        "fixtures/sk11_regression/fx_gen_let.dag",
        "annotated-let generic coproduct scrutinee",
        "fn probe_let",
    );
    // sc611 repro_c shape: the ENUM-qualified head spelling (Module.Outcome.Rejected) over the
    // same inferred scrutinee -- accepted on the seed binary 55c6ac8ed764, refused on b2-only
    // 93bafabe5e77 (2 hard diagnostics); the same carried-identity fix covers it.
    accepted(
        "fixtures/sk11_regression/fx_gen_use_enumq.dag",
        "enum-qualified head over inferred generic coproduct",
        "fn probe",
    );
}

#[test]
fn qualified_arms_over_any_cross_module_generic_coproduct_result_are_accepted() {
    // THE CLASS (manager msg_5edc421f, still-cat-267 measured at dcaa4bbe): qualified variant
    // and constructor arms over ANY cross-module generic coproduct CALL RESULT -- production
    // doors included (std.occurrence_identity.authored_occurrence_of -> Optional<OccurrenceId>,
    // OccurrenceBindingResult<OccurrenceId>). Each fixture below is a leg of that class,
    // refused on the regressed compiler and accepted by the carried-identity fix; acceptance
    // is observed as emitted text, not silence.
    accepted(
        "fixtures/sk11_regression/fx_gen_use3.dag",
        "qualified declared return, full-path spelling",
        "fn probe3",
    );
    accepted(
        "fixtures/sk11_regression/fx_gen_use4.dag",
        "non-generic cross-module coproduct (control class)",
        "fn probe4",
    );
    accepted(
        "fixtures/sk11_regression/fx_gen_same.dag",
        "same-module full-path call and arms",
        "fn probe_same",
    );
    accepted(
        "fixtures/sk11_regression/fx_filter_use.dag",
        "bare kernel helper with zero imports (consequence control)",
        "fn only_pos",
    );
    // sc611 legs 1-2: three nested qualified matches over instantiated coproduct doors plus
    // qualified std.optional.Present/Absent arms over a cross-module Optional door (the manager
    // msg_d68f2100 RED class: qualified OPTIONAL arms over a cross-module Optional call result).
    accepted(
        "fixtures/sk11_regression/fx_gen_doors_use.dag",
        "nested qualified arms over generic and optional doors",
        "fn probe",
    );
}

#[test]
fn qualified_arm_over_call_result_without_declaration_reading_refuses() {
    // THE KEPT REFUSAL (manager check): a cross-module call whose result the identity reading
    // declaration_ref_of_type_node DECLINES -- here pass<Int> returns the instantiated type
    // argument position, read as the kernel Int, which names no corpus declaration. The carry
    // leaves such a node untouched (it never stamps a kernel or binder), and the qualified arm
    // still refuses, located at the arm (executed: "variant
    // 'fixtures.sk11_regression.fx_gen_tv_mod.Leaf' not found in type 'Int'" at fx_gen_tv_use.dag:8:5).
    refused(
        "fixtures/sk11_regression/fx_gen_tv_use.dag",
        "RED reading declines: qualified arm over a call result naming no declaration",
        "variant 'fixtures.sk11_regression.fx_gen_tv_mod.Leaf' not found in type 'Int'",
        "fx_gen_tv_use.dag",
        8,
        5,
    );
}

// P1-a (side-chat review): a callable is never treated as its result. An Arrow's inferred is
// its CODOMAIN (child_type_node / make_callable_type, 04_types), so the carry is restricted to
// the nominal-application subject shape (NoConnective with arguments -- the existing
// pattern_subject_from_node authority); Arrow and other shapes are never stamped. Matching a
// function value that returns Outcome<Int> (cross-module Holder.go handed back by get_fn)
// against qualified Outcome arms REFUSES, both arms located, subject named 'fn'. The accepted
// pair lives in fx_gen_fn_boundary.dag (same arms, declared nominal-application subject).
// The applied-callable twins hit earlier walls OUTSIDE this carry and are documented in
// fx_gen_fn_use.dag rather than asserted: (a) get_fn(h)(k) is refused before the carry (callee
// expression without an established callee identity); (b) a let-bound callable's return is
// minted per call without a carried declaration -- widening the carry to that mint is a
// separate change.
#[test]
fn qualified_arms_over_a_function_value_refuse_not_its_codomain() {
    refused(
        "fixtures/sk11_regression/fx_gen_fn_use.dag",
        "RED P1-a: callable subject against qualified codomain arms",
        "variant 'fixtures.sk11_regression.fx_gen_mod.Rejected' not found in type 'fn'",
        "fx_gen_fn_use.dag",
        10,
        5,
    );
    refused(
        "fixtures/sk11_regression/fx_gen_fn_use.dag",
        "RED P1-a: callable subject against qualified codomain arms (second arm)",
        "variant 'fixtures.sk11_regression.fx_gen_mod.Accepted' not found in type 'fn'",
        "fx_gen_fn_use.dag",
        11,
        5,
    );
    accepted(
        "fixtures/sk11_regression/fx_gen_fn_boundary.dag",
        "P1-a boundary control: declared qualified Outcome<Int> subject, same arms accept",
        "boundary_outcome",
    );
}

// P1-b (side-chat review): accepted controls over the homonym provider's OWN declarations
// prove symbol_index_lookup FINDS fx_gen_hom_mod.Rejected/Accepted/Present/Absent. The gate
// does not distinguish an identity refusal from a lookup miss diagnostically (both paths call
// variant_not_found_result in 04_patterns), so these accepted rows carry that proof; without
// them the homonym negatives below could be an empty-census artifact.
#[test]
fn homonym_provider_own_constructors_resolve_and_accept() {
    accepted(
        "fixtures/sk11_regression/fx_gen_hom_own.dag",
        "P1-b own controls: homonym provider's constructors over subjects of their own module",
        "own_outcome",
    );
}

#[test]
fn qualified_homonym_head_over_inferred_generic_call_result_refuses() {
    // THE OVER-STAMP GUARD (manager #17628 review item 1). Same producer as the accepted
    // inferred-scrutinee row above (fx_gen_mod.compute -> Outcome<Int>), but the arms name a
    // DIFFERENT module's same-leaf homonym variants: fx_gen_hom_mod declares Outcome<T> =
    // Accepted | Rejected, leaf-for-leaf identical to fx_gen_mod.Outcome. The new carry takes
    // identity from the callee's declared signature (fx_gen_mod only), so the homonym heads
    // must keep refusing, located at the arm, with the same "variant ... not found in type
    // ..." diagnostic shape. If this accepts, the carry is stamping by leaf name and the
    // identity gate has been widened from behind. (fx_gen_same.dag is the SAME-MODULE ACCEPT
    // control, not this guard.)
    refused(
        "fixtures/sk11_regression/fx_gen_hom_use.dag",
        "RED over-stamp guard: cross-module homonym heads over an instantiated call result",
        "variant 'fixtures.sk11_regression.fx_gen_hom_mod.Rejected' not found in type",
        "fx_gen_hom_use.dag",
        13,
        5,
    );
}

#[test]
fn qualified_arms_over_optional_field_of_cross_module_record_are_accepted() {
    // THE FIELD CLASS (still-cat-267, #17628 round 2, executed RED on origin/main-with-#17586:
    // "variant 'std.optional.Absent' not found in type 'std.optional.Optional'" at both arms --
    // the field materialization of an instantiated coproduct member never passes a direct-call
    // arm, so the inner node reached the gate bare). The subject-boundary carry stamps the inner
    // instantiated node that pattern_subject_from_inferred hands the gate, from the same
    // resolver-left authorities; the qualified std.optional arms now bind by identity.
    accepted(
        "fixtures/sk11_regression/fx_gen_field_use.dag",
        "field class: qualified arms over an Optional field of a cross-module returned record",
        "fn use_field",
    );
}

#[test]
fn qualified_homonym_heads_over_optional_field_refuse() {
    // OVER-STAMP GUARD, field-class twin (manager condition 2): same instantiated coproduct
    // FIELD scrutinee, arms name fx_gen_hom_mod's same-leaf homonym (Opt = Present | Absent
    // declared in that module). The subject carry reads std.optional.Optional's identity; the
    // homonym heads must keep refusing, located at the arm.
    refused(
        "fixtures/sk11_regression/fx_gen_field_hom_use.dag",
        "RED over-stamp guard (field class): homonym heads over a carried field subject",
        "variant 'fixtures.sk11_regression.fx_gen_hom_mod.Absent' not found in type 'std.optional.Optional'",
        "fx_gen_field_hom_use.dag",
        11,
        5,
    );
}

#[test]
fn qualified_ctor_arm_on_applied_generic_record_is_accepted() {
    // THE QUALIFIED-VS-BARE GENERIC CONTROL (side-chat P2-1). An applied generic record
    // (Box<Int>) carries its declaration with the USE-SITE span, so a span-derived
    // scrutinee identity cannot see it; the gate consumed only the derivation and refused
    // where main admitted the arm (executed: exit 1 "variant ... not found in type ..."
    // on b2 head aa515fa5d7e vs exit 0 on the main twin). The gate now consumes
    // the CARRIED identity first: qualified and bare arms accept alike, on both routes.
    accepted(
        "fixtures/kernel_spelling_generic/fx_generic_client.dag",
        "accepted: qualified arm on applied generic record (carried identity)",
        "pub fn test",
    );
    accepted(
        "fixtures/kernel_spelling_generic/fx_generic_bare.dag",
        "accepted twin: bare arm, never enters the qualified guard",
        "fn accepts",
    );
}

#[test]
fn optional_arms_over_record_named_optional_decide_by_identity() {
    // THE DISCRIMINATING OPTIONAL CONTROL (side-chat P2-3). Scrutinee is a USER RECORD
    // named Optional with optional cardinality; qualified std.optional constructor arms.
    // Payload synthesis must ask the IDENTITY question, not `authored_name != "Optional"`,
    // so the spelling changes nothing: the Present/Absent sugar over T? is admitted for any
    // T and the value binder reads the record payload.
    accepted(
        "fixtures/kernel_spelling_generic/fx_client_optional_spoof.dag",
        "accepted: identity-decided sugar over a record named Optional",
        "fn reads",
    );
}

#[test]
fn canonical_optional_sugar_still_binds() {
    accepted(
        "fixtures/kernel_spelling_variant/fx_client_optional_ok.dag",
        "accepted twin canonical std.optional::Optional",
        "fn optional_ok",
    );
}

#[test]
fn bare_same_module_data_call_entry_is_accepted_and_emitted() {
    // ON-DEMAND EVIDENCE for dag/test/fixture/same_module_data_entry.dag (PR #18015, manager
    // msg_c246c420), NOT standing CI protection: no enrolled job executes the v1-compiler
    // --lib population -- the required lanes were withdrawn at gunbc.rung_drop
    // v1_required_lanes_withdrawn, the Rust unit lane left the merge path at
    // gunbc.rung_drop.rust_unit_tests_off_the_merge_path (its restoration trigger is runner
    // supply sufficient to re-enrol the population), and the v1 Rust test suite left the
    // commit gate at gunbc.commit_workflow::commit_gate_rust_suite_removed_disposition
    // (Terminal, 2026-07-11 operator ruling). The author executes this row with
    // `cargo test --release -p v1-compiler --lib bare_same_module_data_call_entry_is_accepted
    // _and_emitted` at the verification head; `accepted` adjudicates the emitted text, it
    // does not execute the fixture's ProcessExit. The route exercised is the SAME
    // demand-acquired compile route that the #17774 regression broke: the entry-module census
    // corruption (kept authored items re-inserted as second non-equal candidates) made the
    // effect pass refuse the fixture's BARE same-module data-value call -- "call to
    // 'zz_bare_data_rows' ... has no established callee identity" -- a refusal of a program
    // whose callee the module itself declares. fn-to-fn calls and imported data calls
    // escaped, so this row is the compile-route discriminator; the claim twins in
    // test.claim.same_module_data_call_witness pin the check-route legs. Its restoration as
    // standing protection is an enrolled native execution control over the same behaviour,
    // or retirement of the v1 realization.
    accepted(
        "dag/test/fixture/same_module_data_entry.dag",
        "fx_same_module_data_call",
        "zz_bare_data_rows",
    );
}
