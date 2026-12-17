//! PREDICATE-LEVEL (INTERMEDIATE) EVIDENCE for the three import-side readers in
//! `v1.compiler.emit_rust` that switched from the leaf-spelling test `is_kernel_type(<leaf>)` to the
//! identity read `std.kernel_spelling::kernel_spelling_holds_home(module_path, decl_name)`:
//!   - `reference_derived_use_line_plan`  (candidate filter, now `candidate_path_is_kernel_home`)
//!   - `qualified_type_reference_rows`    (now `kernel_spelling_holds_home(qualifier, leaf)`)
//!   - `emit_specific_import_use_lines`   (now `kernel_spelling_holds_home(import_module, name)`)
//!
//! WHY PREDICATE-LEVEL. The observable effect of these readers (an emitted `use` line) is not
//! reachable through a program fixture on this path: a full-path reference to a user kernel-named
//! type emits the named type QUALIFIED (`fx_shadow::Bool`) and needs no import, so no `use` line is
//! produced either way. The bare-reference import path (`import fx.shadow { Bool }` + a bare `Bool`)
//! is entangled with the separate, still-open "imports deliver the kernel for a kernel-spelled leaf"
//! behaviour (layer a of gunbc.recurring_failure_mode::alias_resolution_collides_with_kernel_spelling),
//! so it is not a clean program fixture yet. Per the work-item rule ("predicate-level host tests are
//! accepted as intermediate evidence for sites with no program-observable effect"), the predicate is
//! pinned here and labelled intermediate; it is NOT the RED (the emit-test signatures are the RED).
//!
//! THE RULE THE OLD TEST VIOLATED. `is_kernel_type(leaf)` keyed on the LAST SEGMENT alone, so a user
//! type whose name is a kernel spelling (`fx.shadow.Bool`) or a foreign alias whose leaf is a kernel
//! spelling (`v2.std.text.String`, which binds `FreeMonoid<Char>`) was answered "kernel". Kernel-ness
//! is the IDENTITY of the resolved declaration: `kernel_spelling_holds_home` answers true only for a
//! row's declared kernel home (from std.kernel_spelling), never for a matching leaf.

use v1_compiler::std_kernel_spelling::kernel_spelling_holds_home;

/// A reference to a row's declared kernel home IS kernel. These are the accepted twins: the same
/// verdict a bare kernel reference gets, so genuine kernel references are unchanged by the switch.
#[test]
fn declared_kernel_homes_answer_true() {
    assert!(kernel_spelling_holds_home(
        "std.types".into(),
        "Bool".into()
    ));
    assert!(kernel_spelling_holds_home(
        "std.integer".into(),
        "Int".into()
    ));
    assert!(kernel_spelling_holds_home(
        "v2.std.node".into(),
        "String".into()
    ));
    assert!(kernel_spelling_holds_home(
        "std.host_text".into(),
        "HostText".into()
    ));
    assert!(kernel_spelling_holds_home(
        "std.float".into(),
        "Float".into()
    ));
    assert!(kernel_spelling_holds_home(
        "std.types".into(),
        "Unit".into()
    ));
}

/// A kernel-SPELLED leaf that is NOT a row's home is NOT kernel. These are the cases the old
/// `is_kernel_type(leaf)` answered true for and got wrong -- the miscompile class for the import side.
#[test]
fn kernel_spelled_lookalikes_are_not_kernel_homes() {
    // The user's Bool: leaf spells the kernel Bool, but the identity is not std.types::Bool.
    assert!(!kernel_spelling_holds_home(
        "fx.shadow".into(),
        "Bool".into()
    ));
    // The collapsed integer home: one-standard-library deleted v2.std.integer's declaration of Int,
    // so the (module, decl) that used to be the kernel Int home now answers as a lookalike does.
    assert!(!kernel_spelling_holds_home(
        "v2.std.integer".into(),
        "Int".into()
    ));
    // The collapsed cardinality home: one-standard-library deleted v2.std.cardinality's
    // declaration of Unit, so that (module, decl) answers as a lookalike does.
    assert!(!kernel_spelling_holds_home(
        "v2.std.cardinality".into(),
        "Unit".into()
    ));
    // The foreign String alias: leaf spells the kernel String, but it binds FreeMonoid<Char>, so its
    // (module, decl) is not a kernel home.
    assert!(!kernel_spelling_holds_home(
        "v2.std.text".into(),
        "String".into()
    ));
    assert!(!kernel_spelling_holds_home(
        "some.user.mod".into(),
        "Int".into()
    ));
    // Right module, wrong name for that row's home (std.types is Bool's home, not Int's or String's).
    assert!(!kernel_spelling_holds_home(
        "std.types".into(),
        "Int".into()
    ));
    assert!(!kernel_spelling_holds_home(
        "std.types".into(),
        "String".into()
    ));
    // HostText is String's home, but the leaf must match the declared name, not the spelling.
    assert!(!kernel_spelling_holds_home(
        "std.host_text".into(),
        "String".into()
    ));
}

/// THE TWO HOST-TEXT READERS, `is_host_text_carrier_type` and `closed_alias_peel_verdict`, now answer
/// "is this String the kernel's?" through the single shared predicate `string_reference_is_kernel_host_text`,
/// which reads the identity of the reference's carried declaration via `kernel_spelling_holds_home`. This
/// case pins that decision for the two `String` declarations whose distinction the readers exist to make:
/// the kernel host-text homes answer host-text (do-not-peel / emit the host `String`), and the foreign
/// `v2.std.text::String` alias — which binds `FreeMonoid<Char>` — answers NOT host-text (peels / renders
/// as its named type). Under the deleted `provenance_declares_structurally` roster (keyed on the file
/// `src/v2/std/text.dag`) the foreign alias was answered "kernel" because its leaf spelled `String`; this
/// is the intermediate-evidence pin for those two sites (no program fixture reaches their verdict here).
#[test]
fn host_text_carrier_decision_follows_identity() {
    // Kernel host-text homes: a reference carrying one of these is the kernel String.
    assert!(kernel_spelling_holds_home(
        "v2.std.node".into(),
        "String".into()
    ));
    assert!(kernel_spelling_holds_home(
        "std.host_text".into(),
        "HostText".into()
    ));
    // The foreign alias: carries its own declaration v2.std.text::String (FreeMonoid<Char>), NOT a
    // kernel home, so it is not the host-text carrier and must peel/render as its named type.
    assert!(!kernel_spelling_holds_home(
        "v2.std.text".into(),
        "String".into()
    ));
}
