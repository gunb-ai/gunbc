//! A USER TYPE NAMED A KERNEL SPELLING MUST NOT BE EMITTED AS THE KERNEL PRIMITIVE.
//!
//! SILENT MISCOMPILE (executed, exit 0). A full-path type reference `fx.shadow.Bool` in
//! annotation position binds the correct declaration at the read (see the (a) measurement:
//! lookup_type_for returns the user's `Bool` in `fx.shadow`), yet the EMITTER's `is_kernel_type(name)`
//! consumers read the LAST SEGMENT "Bool" and collapse it to the kernel primitive `bool`. So
//! `fn use_shadow(b: fx.shadow.Bool) -> fx.shadow.Bool` emitted `pub fn use_shadow(b: bool) -> bool`
//! on the pre-fix binary (sha256 recorded in the PR body / ledger row
//! gunbc.recurring_failure_mode::alias_resolution_collides_with_kernel_spelling).
//!
//! THIS IS LAYER (b) of that failure mode, not layer (a): the read is correct, the reader collapses.
//! The fix is one rule -- kernel-ness is the IDENTITY of the resolved declaration, never the leaf
//! spelling -- applied at the two readers that decide emission:
//!   (1) the realization mint (`v1.compiler.coercion::type_reference_realization`): a reference
//!       realizes as a checkpoint primitive only when its resolved declaration is that row's kernel
//!       home in `std.kernel_spelling`; any other (e.g. corpus) declaration renders as its named type;
//!   (2) the import-side readers in `v1.compiler.emit_rust` that used to skip a candidate whenever its
//!       LAST SEGMENT spelled a kernel type (`is_kernel_type(name: <leaf>)`) now ask
//!       `std.kernel_spelling::kernel_spelling_holds_home(module_path, leaf)`, so a user type named
//!       `Bool` is imported rather than silently dropped as if it were the kernel.
//!
//! THE DISCRIMINATOR. Three references sit in ONE emitted file so the fix cannot be satisfied by a
//! blanket "never emit bool": the accepted twins keep emitting `bool`.
//!   - `use_kernel` (bare `Bool`) and `use_home` (`std.types.Bool`, the kernel's own home) are
//!     ACCEPTED: their ident_span IS the kernel mint, so the identity read keeps `bool`.
//!   - `use_shadow` (`fx.shadow.Bool`) is the RED: the identity read says NOT kernel, so it must
//!     emit the named user type, not `bool`.
//!   - `use_pair` (`fx.shadow.BoolRec`, a non-kernel-spelling alias) is the control that already
//!     emits the named type; it guards against a fix that only handles the spelling path.

use v1_compiler::cli_run::compile_entry_emission;
use v1_compiler::v1_compiler_artifact::RenderTarget;

use crate::helpers::workspace_root;

const PROBE_ENTRY: &str = "fixtures/kernel_spelling_alias/fx_client.dag";

fn emit_client() -> String {
    std::env::set_current_dir(workspace_root()).expect("cwd");
    let roots = vec![
        "dag".to_string(),
        "src/v2".to_string(),
        "fixtures/kernel_spelling_alias".to_string(),
    ];
    let run = compile_entry_emission(&roots, PROBE_ENTRY, true, RenderTarget::Rust);
    let emission = run.emissions.first().unwrap_or_else(|| {
        panic!(
            "the probe entry must reach emission; disposition: {}",
            run.measurement_line("kernel-spelling-alias-probe")
        )
    });
    emission
        .result
        .files
        .iter()
        .find(|f| f.path.contains("fx_client"))
        .unwrap_or_else(|| {
            panic!(
                "the probe client module must emit a file; emitted paths: {:?}",
                emission
                    .result
                    .files
                    .iter()
                    .map(|f| f.path.clone())
                    .collect::<Vec<_>>()
            )
        })
        .content
        .clone()
}

/// The emitted signature line of a `pub fn <name>(...) ... {` (everything before the body brace).
fn signature(text: &str, name: &str) -> String {
    let marker = format!("pub fn {name}(");
    let start = text
        .find(&marker)
        .unwrap_or_else(|| panic!("emitted file missing `{marker}`; text:\n{text}"));
    let rest = &text[start..];
    let brace = rest
        .find('{')
        .unwrap_or_else(|| panic!("no body brace after `{marker}`"));
    rest[..brace].trim().to_string()
}

#[test]
fn accepted_twin_bare_bool_still_emits_kernel_primitive() {
    let text = emit_client();
    let sig = signature(&text, "use_kernel");
    assert!(
        sig.contains(": bool)") && sig.contains("-> bool"),
        "accepted twin `use_kernel` (bare kernel Bool) must still emit the primitive bool; got: {sig}"
    );
}

#[test]
fn accepted_twin_kernel_home_path_still_emits_kernel_primitive() {
    let text = emit_client();
    let sig = signature(&text, "use_home");
    assert!(
        sig.contains(": bool)") && sig.contains("-> bool"),
        "accepted twin `use_home` (std.types.Bool home) must still emit the primitive bool; got: {sig}"
    );
}

#[test]
fn control_non_kernel_alias_emits_named_type() {
    let text = emit_client();
    let sig = signature(&text, "use_pair");
    assert!(
        sig.contains("BoolRec") && !sig.contains("bool"),
        "control `use_pair` (non-kernel alias) must emit the named type; got: {sig}"
    );
}

#[test]
fn red_user_bool_by_full_path_must_not_collapse_to_kernel_primitive() {
    let text = emit_client();
    let sig = signature(&text, "use_shadow");
    // The collapse to `bool` is the miscompile: it must not appear on this signature, and the
    // named user type must appear instead (the fix routes through the identity read).
    assert!(
        !sig.contains("bool"),
        "RED: `use_shadow` (fx.shadow.Bool) must NOT be emitted as the kernel primitive bool; got: {sig}"
    );
    assert!(
        sig.contains("Bool"),
        "RED: `use_shadow` must emit the named user Bool type; got: {sig}"
    );
}
