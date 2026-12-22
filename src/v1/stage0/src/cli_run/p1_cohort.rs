// Split from cli_run.rs (pure code motion; no semantic change).
// CLIPPY ROSTER -- 3 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    dead_code,  // 3
)]
// cli_run.rs is this module's PARENT, and an `#![allow]` there reaches every module
// under it -- the same cascade this commit removed at the crate root, one level down.
// These are the names its roster carries that this module does not trip, restored to
// warn so `-D warnings` still judges them here. A name moves from this list to the
// allow list above only with a counted site, never silently.
#![warn(
    unused_imports,
    clippy::assertions_on_constants,
    clippy::clone_on_copy,
    clippy::cloned_ref_to_slice_refs,
    clippy::collapsible_str_replace,
    clippy::disallowed_macros,
    clippy::doc_lazy_continuation,
    clippy::empty_line_after_doc_comments,
    clippy::enum_variant_names,
    clippy::iter_kv_map,
    clippy::manual_is_multiple_of,
    clippy::manual_strip,
    clippy::map_identity,
    clippy::missing_const_for_thread_local,
    clippy::needless_borrow,
    clippy::needless_lifetimes,
    clippy::only_used_in_recursion,
    clippy::ptr_arg,
    clippy::redundant_closure,
    clippy::single_char_add_str,
    clippy::too_many_arguments,
    clippy::type_complexity,
    clippy::unnecessary_to_owned,
    clippy::unneeded_struct_pattern,
    clippy::useless_vec,
    unused_mut
)]

/// Best-effort cgroup `memory.current` / `memory.peak` readback for the P1 cohort
/// receipt (gunbc.design_argument::single_authority reuse of `memory_governor`'s cgroup-walk authority — no second
/// cgroup-path derivation here). Which files are read, how their bytes are parsed, and that a
/// `memory.peak` the kernel does not expose reads absent rather than fabricated
/// (gunbc.design_argument::fail_closed) is `extdeps.linux.cgroup_v2_memory`
/// `cgroup_live_memory_counts`'s rule; this function points it at the walked leaf and supplies the
/// one host read.
pub fn p1_cohort_cgroup_memory() -> (Option<u64>, Option<u64>) {
    match crate::memory_governor::leaf_cgroup_dir() {
        Some(dir) => {
            let read_one = |name: String| {
                std::rc::Rc::new(crate::memory_governor::cgroup_file_read(&dir, &name))
            };
            let counts = crate::extdeps_linux_cgroup_v2_memory::cgroup_live_memory_counts(
                dir.to_string_lossy().to_string(),
                read_one,
            );
            (
                counts.current.map(|bytes| bytes as u64),
                counts.peak.map(|bytes| bytes as u64),
            )
        }
        None => (None, None),
    }
}
