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
//!   (2) the import-side and candidate readers in `v1.compiler.emit_rust` that used to skip a name
//!       whenever it (or its LAST SEGMENT) spelled a kernel type (`is_kernel_type(name: ...)`) now ask
//!       that OLD population by identity: the name must still be one of `is_kernel_type`'s kernel
//!       scalars AND its resolved declaring module must be that name's `std.kernel_spelling` home --
//!       reached through the re-export chain when the module only re-exports it. So a user type named
//!       `Bool` is imported rather than silently dropped as if it were the kernel, a re-export of the
//!       kernel's own `Bool` (v2.std.logic re-exports std.types Bool) still counts as the builtin, and
//!       the fifteen-row question `resolved_reference_is_kernel_name` answers is kept out of emission
//!       decisions that were never asking about Witness, the containers, or the optionals.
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
use v1_compiler::v1_compiler_artifact::{RenderTarget, RustEmitOutputForm};

use crate::helpers::workspace_root;

const PROBE_ENTRY: &str = "fixtures/kernel_spelling_alias/fx_client.dag";

fn emit_client() -> String {
    std::env::set_current_dir(workspace_root()).expect("cwd");
    let roots = vec![
        "dag".to_string(),
        "src/v2".to_string(),
        "fixtures/kernel_spelling_alias".to_string(),
    ];
    let run = compile_entry_emission(
        &roots,
        PROBE_ENTRY,
        true,
        RenderTarget::Rust,
        RustEmitOutputForm::StandaloneAssembly,
    );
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

// THE v2.std.text String CONTROL (side-chat P2 on 4ce92866998, CONFIRMED). The identity gate was
// missing at the declaration-side entrance (v1.compiler.coercion declaration_realization), so with
// the structural guard deleted, `v2.std.text type String = FreeMonoid<Char>` -- not a String home --
// emitted `pub type String = std::string::String;` (RED at 4ce92866998 only: main's binary and the
// fixed binary both emit `pub type String = Rc<Vec<i64>>;`, receipts in the PR run comment). The
// full-path REFERENCE (take_text) is a NON-REGRESSION CONTROL, not a RED: aliases render
// structurally, so it emits the named declaration's structural carrier on ALL THREE binaries
// (main, 4ce92866998, fixed). Accepted twin: the bare `String` (the kernel's own) still emits the
// host carrier.

fn emit_text_pair() -> (String, String) {
    std::env::set_current_dir(workspace_root()).expect("cwd");
    let roots = vec![
        "dag".to_string(),
        "src/v2".to_string(),
        "fixtures/kernel_spelling_alias".to_string(),
    ];
    let run = compile_entry_emission(
        &roots,
        "fixtures/kernel_spelling_alias/fx_text_client.dag",
        true,
        RenderTarget::Rust,
        RustEmitOutputForm::StandaloneAssembly,
    );
    let emission = run.emissions.first().unwrap_or_else(|| {
        panic!(
            "the text control entry must reach emission; disposition: {}",
            run.measurement_line("kernel-spelling-text-probe")
        )
    });
    let client = emission
        .result
        .files
        .iter()
        .find(|f| f.path.contains("fx_text_client"))
        .unwrap_or_else(|| {
            panic!(
                "the text probe client must emit a file; emitted paths: {:?}",
                emission
                    .result
                    .files
                    .iter()
                    .map(|f| f.path.clone())
                    .collect::<Vec<_>>()
            )
        })
        .content
        .clone();
    let text_file = emission
        .result
        .files
        .iter()
        .find(|f| f.path.ends_with("v2_std_text.rs"))
        .unwrap_or_else(|| {
            panic!(
                "v2.std.text must emit a file; emitted paths: {:?}",
                emission
                    .result
                    .files
                    .iter()
                    .map(|f| f.path.clone())
                    .collect::<Vec<_>>()
            )
        })
        .content
        .clone();
    (client, text_file)
}

#[test]
fn red_v2_std_text_string_declaration_must_not_collapse_to_host_string() {
    let (_client, text_file) = emit_text_pair();
    assert!(
        !text_file.contains("pub type String = std::string::String;"),
        "RED: v2.std.text String (FreeMonoid<Char>, not a kernel_spelling String home) must NOT \
         emit the host carrier; emitted text file:\n{text_file}"
    );
    assert!(
        text_file.contains("FreeMonoid"),
        "RED: v2.std.text String must emit as its named declaration (FreeMonoid); got:\n{text_file}"
    );
}

#[test]
fn non_regression_full_path_text_reference_keeps_structural_carrier() {
    let (client, _text_file) = emit_text_pair();
    let sig = signature(&client, "take_text");
    // NON-REGRESSION CONTROL (not a RED): aliases render structurally, so this signature is the
    // named declaration's structural carrier (FreeMonoid<Char> expands to Rc<Vec<i64>>) on ALL
    // THREE binaries -- main, the ungated head 4ce92866998, and the fixed head (receipts in the PR
    // run comment). It guards the reference route against the host collapse that the DECLARATION
    // side showed at 4ce92866998. Requiring the literal text `FreeMonoid` here would assert a
    // rendering that gunbc does not do (aliases render structurally).
    assert!(
        !sig.contains("std::string::String") && !sig.contains(": String)") && !sig.contains("-> String"),
        "control: a full-path reference to v2.std.text.String must NOT render the host String carrier; got: {sig}"
    );
    assert!(
        sig.contains("Rc<") || sig.contains("Vec<"),
        "control twin-check: the full-path reference must render the named declaration's structural carrier; got: {sig}"
    );
}

#[test]
fn accepted_twin_bare_string_still_emits_host_carrier() {
    let (client, _text_file) = emit_text_pair();
    let sig = signature(&client, "use_kernel");
    assert!(
        sig.contains("String") && !sig.contains("FreeMonoid"),
        "accepted twin `use_kernel` (bare kernel String) must still emit the host carrier; got: {sig}"
    );
}

// THE ALIAS-HOP ENTRANCE (side chat P1a on 89cdfa2e26a). v1_item_alias_hop_type_exprs asks
// v1.compiler.coercion declaration_realization whether a bare-leaf TYPE ALIAS has a native Rust
// realization -- and its map-key caller fetched the alias item FROM TypeDeclIndex BY its
// owner-qualified identity, then DROPPED it. A parsed alias carries declaration: none, so the
// entrance read the alias as identity-ABSENT and the bare-name checkpoint row answered Realized:
// the right-hand-side hop was skipped and the keyed-map key derives never reached the struct.
// The control below pins the population: a STRUCTURAL alias with a KERNEL-SPELLED name
// (`type String = StringKeyPair`, foreign home -- not a std.kernel_spelling String row) in keyed-map
// KEY position. It keeps its RHS traversal and the Eq/Hash the keyed map imposes.

fn emit_alias() -> String {
    std::env::set_current_dir(workspace_root()).expect("cwd");
    let roots = vec![
        "dag".to_string(),
        "src/v2".to_string(),
        "fixtures/kernel_spelling_alias".to_string(),
    ];
    let run = compile_entry_emission(
        &roots,
        "fixtures/kernel_spelling_alias/fx_alias.dag",
        true,
        RenderTarget::Rust,
        RustEmitOutputForm::StandaloneAssembly,
    );
    let emission = run.emissions.first().unwrap_or_else(|| {
        panic!(
            "the alias control entry must reach emission; disposition: {}",
            run.measurement_line("kernel-spelling-alias-hop-probe")
        )
    });
    emission
        .result
        .files
        .iter()
        .find(|f| f.path.contains("fx_alias"))
        .unwrap_or_else(|| {
            panic!(
                "the alias control module must emit a file; emitted paths: {:?}",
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

#[test]
fn red_kernel_spelled_structural_alias_keeps_rhs_traversal_and_key_derives() {
    let text = emit_alias();
    let marker = "struct StringKeyPair";
    let start = text.find(marker).unwrap_or_else(|| {
        panic!("the alias right-hand side must emit as a named struct; file:\n{text}")
    });
    let head_start = text[..start]
        .rfind("#[derive")
        .unwrap_or_else(|| panic!("no derive attribute precedes `{marker}`; file:\n{text}"));
    let derives = &text[head_start..start];
    // RED pre-fix: the alias hop was skipped (identity dropped at the entrance), so these derives
    // never propagated from the keyed-map key position onto the right-hand side.
    assert!(
        derives.contains("Eq") && derives.contains("Hash"),
        "RED: a structural alias with a kernel-spelled name in keyed-map key position must carry \
         the Eq/Hash key derives onto its right-hand side; derives before `{marker}`: {derives}"
    );
}
