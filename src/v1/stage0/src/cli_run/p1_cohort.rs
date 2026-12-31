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
