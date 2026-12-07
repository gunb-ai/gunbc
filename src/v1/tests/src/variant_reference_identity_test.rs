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

use v1_compiler::cli_run::compile_entry_emission;
use v1_compiler::v1_compiler_artifact::RenderTarget;

use crate::helpers::workspace_root;

const ROOTS: [&str; 3] = ["dag", "src/v2", "fixtures/kernel_spelling_variant"];

fn compile(entry: &str) -> v1_compiler::cli_run::CompileRun {
    std::env::set_current_dir(workspace_root()).expect("cwd");
    compile_entry_emission(
        &ROOTS.iter().map(|s| s.to_string()).collect::<Vec<_>>(),
        entry,
        true,
        RenderTarget::Rust,
    )
}

fn refused(entry: &str, label: &str) {
    let run = compile(entry);
    // CompileRun.emissions holds ONE record per requested render target even for a
    // refused transaction (cli_run.rs:5732: it is empty only for NotExecuted); the
    // refusal discriminator is that no record carries files.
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
        "census-wall control: foreign Optional spelling via full path",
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
