//! Seed trampoline for `gunbc.compute.unit_bounds` `gunbc_user_work_scope_command`.
//! Prefix argv: `user_work_scope_wrap_prefix_argv`. Standing: `user_work_scope_standing` /
//! `user_work_scope_standing_effect`. Seed cannot eval those folds at wrap time; the join is
//! `the_seed_trampoline_mirrors_the_declared_wrap_prefix` and
//! `the_seed_trampoline_mirrors_the_declared_wrap_standing`.
//! Retention: `v2.compiler.self_host.seed_retention_frontier` `retained_support_dir_member`
//! (`src/cli_run/user_work_scope.rs`); trigger: Test/Run wrap is emitted, this file deletes.

use crate::extdeps_linux_cgroup_v2_memory::CgroupFileRead;
use crate::gunbc_compute_user_work_standing::{
    cgroup_bound_fallthrough_wire, last_cgroup_unit_with_dot_suffix, live_modeled_slice_standing,
    namespaced_root_standing, namespaced_root_without_systemd, root_memory_from_file,
    system_service_unit_from_cgroup, tighter_memory_bound, user_work_scope_scope_unit_suffix,
    user_work_scope_service_unit_suffix, user_work_scope_standing_wire, BuildBuddyRunIdRead,
    CgroupBound, MemoryBound, RootCgroupMemoryRead, SystemServiceCgroup, UserWorkScopeCgroupRead,
    UserWorkScopeStanding,
};
use crate::std_measure::{byte_size, byte_size_count};
use std::os::unix::process::CommandExt;
use std::path::Path;
use std::process::Command;
use std::rc::Rc;

// SEED MIRROR of `gunbc.live_deploy.slice_bounds user_work_slice_unit_name`
const USER_WORK_SLICE: &str = "gunbc-user-work.slice";
// SEED MIRROR of `gunbc.live_deploy.slice_bounds user_work_slice_memory_swap_max`
const USER_WORK_SLICE_MEMORY_SWAP_MAX_BYTES: u64 = 0;
// SEED MIRROR of `gunbc.compute.unit_bounds user_work_scope_ci_env_name`
const USER_WORK_SCOPE_CI_ENV: &str = "GITHUB_ACTIONS";
// SEED MIRROR of `gunbc.runner.runner_unit runner_unit_prefix`
const RUNNER_SLOT_CGROUP_NEEDLE: &str = "actions-runner@";
// SEED MIRROR of `gunbc.compute.unit_bounds user_work_scope_xdg_runtime_dir_env_name`
const USER_WORK_SCOPE_XDG_RUNTIME_DIR_ENV: &str = "XDG_RUNTIME_DIR";
// SEED MIRROR of `gunbc.compute.unit_bounds user_work_scope_systemd_manager_dir`
const SYSTEMD_MANAGER_DIR: &str = "/run/systemd/system";
// SEED MIRROR of `gunbc.compute.unit_bounds user_work_scope_buildbuddy_run_id_env_name`
const BUILDBUDDY_RUN_ID_ENV: &str = "BUILDBUDDY_RUN_ID";
// SEED MIRROR of `gunbc.compute.unit_bounds recognized_system_slice`
// (the capped rows of `gunbc.live_deploy.spec declared_system_slice_memory_maxes_including_deployment`
// -- the slice_bounds fleet roster plus the derived srv1 daily-workspace deployment slice, whose name
// deployment_slice_unit_name derives from the instance's DeploymentNames -- plus
// `gunbc.oomd_install` `gunbc_oomd_sessions_slice`). Wrap cannot eval the DAG;
// this list is seed-retained with user_work_scope.rs. A census name missing here
// is a RED in `the_seed_slice_list_equals_the_declared_capped_rows_plus_sessions`. The
// gunbc-roadmap.slice entry is the belt-oneshot census row: the deployment slice is capped at boot
// (MemoryMax= live_deploy_slice_memory_max) yet was absent, so gunbc-roadmap-belt-exit.service refused
// UncappedSystemSlice under a finite live cap. It is derived in the DAG, never hand-typed there.
const RECOGNIZED_SYSTEM_SLICES: &[&str] = &[
    "gunbc-repository-convergence.slice",
    "gunbc-approval-broker.slice",
    "gunbc-attempt-worker.slice",
    "gunbc-fci1-controls.slice",
    "gunbc-roadmap.slice",
    "sessions.slice",
];

pub fn reexec_into_user_work_slice_if_owed() {
    let standing = user_work_scope_standing();
    match standing {
        UserWorkScopeStanding::UserManagerOwed => match standing_for_wrap() {
            UserWorkScopeStanding::UserManagerOwed => wrap_now(),
            gated => {
                eprintln!(
                    "error: cannot wrap into {USER_WORK_SLICE} ({})",
                    user_work_scope_standing_wire(Rc::new(gated))
                );
                std::process::exit(2);
            }
        },
        UserWorkScopeStanding::CgroupUnreadable
        | UserWorkScopeStanding::UserManagerProbeFailed
        | UserWorkScopeStanding::UserSessionAbsent
        | UserWorkScopeStanding::UncappedSystemSlice { .. }
        | UserWorkScopeStanding::UserWorkSliceAbsent
        | UserWorkScopeStanding::UserWorkSliceUncapped
        | UserWorkScopeStanding::CallerEnvelopeUnreadable
        | UserWorkScopeStanding::BoundedContainerUncapped
        | UserWorkScopeStanding::BoundedContainerUnreadable => {
            eprintln!(
                "error: cannot wrap into {USER_WORK_SLICE} ({})",
                user_work_scope_standing_wire(Rc::new(standing))
            );
            std::process::exit(2);
        }
        UserWorkScopeStanding::AlreadyInSlice => {}
        UserWorkScopeStanding::UnitTestExempt => {}
        standing => {
            eprintln!(
                "user_work_scope: skip wrap into {USER_WORK_SLICE} ({})",
                user_work_scope_standing_wire(Rc::new(standing))
            );
        }
    }
}

struct SliceInstall {
    memory_max: crate::std_measure::ByteSize,
    memory_high: MemoryBound,
}

enum SliceInstallRead {
    NotInstalled,
    Uncapped,
    Installed(SliceInstall),
}

struct CallerEnvelope {
    memory_max: MemoryBound,
    memory_high: MemoryBound,
}

fn parse_memory_bound(raw: &str) -> Option<MemoryBound> {
    let t = raw.trim();
    if t.is_empty() {
        return Some(MemoryBound::MemoryUnbounded);
    }
    if t == "max" || t == "infinity" || t == "Infinity" || t == "-1" {
        return Some(MemoryBound::MemoryUnbounded);
    }
    t.parse::<u64>().ok().map(|n| MemoryBound::MemoryCapped {
        bytes: byte_size(n as i64),
    })
}

fn systemctl_user_show(unit: &str, prop: &str) -> Option<String> {
    let out = Command::new("systemctl")
        .args(["--user", "show", "--value", "-p", prop, unit])
        .output()
        .ok()?;
    if !out.status.success() {
        return None;
    }
    Some(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

fn read_slice_install() -> SliceInstallRead {
    let load = match systemctl_user_show(USER_WORK_SLICE, "LoadState") {
        Some(s) => s,
        None => return SliceInstallRead::NotInstalled,
    };
    if load == "not-found" || load == "stub" {
        return SliceInstallRead::NotInstalled;
    }
    match systemctl_user_show(USER_WORK_SLICE, "MemoryMax").and_then(|s| parse_memory_bound(&s)) {
        Some(MemoryBound::MemoryCapped { bytes }) if byte_size_count(bytes.clone()) > 0 => {
            match systemctl_user_show(USER_WORK_SLICE, "MemoryHigh")
                .and_then(|s| parse_memory_bound(&s))
            {
                Some(high) => SliceInstallRead::Installed(SliceInstall {
                    memory_max: bytes,
                    memory_high: high,
                }),
                None => SliceInstallRead::Uncapped,
            }
        }
        Some(MemoryBound::MemoryCapped { .. }) | Some(MemoryBound::MemoryUnbounded) => {
            SliceInstallRead::Uncapped
        }
        None => SliceInstallRead::NotInstalled,
    }
}

fn cgroup_v2_rel_path(text: &str) -> Option<String> {
    for line in text.lines() {
        let line = line.trim();
        if let Some(rest) = line.strip_prefix("0::") {
            return Some(rest.to_string());
        }
    }
    None
}

fn read_cgroup_memory_file(rel: &str, name: &str) -> Option<MemoryBound> {
    match crate::memory_governor::cgroup_file_read(
        &Path::new(&format!("/sys/fs/cgroup{rel}")),
        name,
    ) {
        CgroupFileRead::CgroupFileBody { body } => parse_memory_bound(&body),
        CgroupFileRead::CgroupFileAbsent => None,
        CgroupFileRead::CgroupFileIOFailed { kind: _, cause: _ } => None,
    }
}

fn read_caller_envelope() -> Option<CallerEnvelope> {
    let cg = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let rel = cgroup_v2_rel_path(&cg)?;
    let memory_max = read_cgroup_memory_file(&rel, "memory.max")?;
    let memory_high = read_cgroup_memory_file(&rel, "memory.high")?;
    Some(CallerEnvelope {
        memory_max,
        memory_high,
    })
}

// SEED MIRROR of `gunbc.compute.unit_bounds user_work_scope_standing_for_wrap`
fn standing_for_wrap() -> UserWorkScopeStanding {
    match read_slice_install() {
        SliceInstallRead::NotInstalled => UserWorkScopeStanding::UserWorkSliceAbsent,
        SliceInstallRead::Uncapped => UserWorkScopeStanding::UserWorkSliceUncapped,
        SliceInstallRead::Installed(install) => match read_caller_envelope() {
            None => UserWorkScopeStanding::CallerEnvelopeUnreadable,
            Some(_) => {
                if byte_size_count(install.memory_max.clone()) == 0 {
                    UserWorkScopeStanding::UserWorkSliceUncapped
                } else {
                    UserWorkScopeStanding::UserManagerOwed
                }
            }
        },
    }
}

fn wrap_envelope_args(
    install: &SliceInstall,
    caller: &CallerEnvelope,
) -> Option<(u64, Option<u64>)> {
    let max = match &*tighter_memory_bound(
        Rc::new(caller.memory_max.clone()),
        Rc::new(MemoryBound::MemoryCapped {
            bytes: install.memory_max.clone(),
        }),
    ) {
        MemoryBound::MemoryUnbounded => return None,
        MemoryBound::MemoryCapped { bytes } if byte_size_count(bytes.clone()) == 0 => return None,
        MemoryBound::MemoryCapped { bytes } => byte_size_count(bytes.clone()),
    };
    let high = match &*tighter_memory_bound(
        Rc::new(caller.memory_high.clone()),
        Rc::new(install.memory_high.clone()),
    ) {
        MemoryBound::MemoryUnbounded => None,
        MemoryBound::MemoryCapped { bytes } => Some(byte_size_count(bytes.clone()).min(max)),
    };
    Some((max as u64, high.map(|h| h as u64)))
}

fn wrap_now() {
    let exe = match std::env::current_exe() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("error: current_exe unreadable; cannot wrap into {USER_WORK_SLICE}: {e}");
            std::process::exit(2);
        }
    };
    let (memory_max, memory_high) = match (read_slice_install(), read_caller_envelope()) {
        (SliceInstallRead::Installed(install), Some(caller)) => {
            match wrap_envelope_args(&install, &caller) {
                Some(pair) => pair,
                None => {
                    eprintln!(
                        "error: cannot wrap into {USER_WORK_SLICE} ({})",
                        user_work_scope_standing_wire(Rc::new(
                            UserWorkScopeStanding::UserWorkSliceUncapped,
                        ))
                    );
                    std::process::exit(2);
                }
            }
        }
        _ => {
            eprintln!(
                "error: cannot wrap into {USER_WORK_SLICE} ({})",
                user_work_scope_standing_wire(Rc::new(
                    UserWorkScopeStanding::CallerEnvelopeUnreadable,
                ))
            );
            std::process::exit(2);
        }
    };
    let mut cmd = Command::new("systemd-run");
    cmd.args([
        "--user",
        "--scope",
        &format!("--property=Slice={USER_WORK_SLICE}"),
        &format!("--property=MemorySwapMax={USER_WORK_SLICE_MEMORY_SWAP_MAX_BYTES}"),
        &format!("--property=MemoryMax={memory_max}"),
    ]);
    if let Some(high) = memory_high {
        cmd.arg(format!("--property=MemoryHigh={high}"));
    }
    cmd.args(["--"]);
    cmd.arg(&exe);
    cmd.args(std::env::args().skip(1));
    let err = cmd.exec();
    eprintln!("error: systemd-run exec into {USER_WORK_SLICE} failed: {err}");
    std::process::exit(1);
}

fn cgroup_rel_through_segment(text: &str, segment: &str) -> Option<String> {
    let rel = cgroup_v2_rel_path(text)?;
    let mut acc = String::new();
    for seg in rel.split('/') {
        if seg.is_empty() {
            continue;
        }
        acc.push('/');
        acc.push_str(seg);
        if seg == segment {
            return Some(acc);
        }
    }
    None
}

// SEED MIRROR of `gunbc.compute.unit_bounds innermost_modeled_capped_slice`
fn innermost_modeled_capped_slice(text: &str) -> Option<String> {
    text.split(['/', '\n'])
        .map(str::trim)
        .rfind(|seg| RECOGNIZED_SYSTEM_SLICES.contains(seg))
        .map(str::to_string)
}

// SEED MIRROR of `gunbc.compute.unit_bounds user_work_scope_standing`
// SEED MIRROR of `gunbc.compute.unit_bounds user_work_scope_standing_with_root_memory`
// FROZEN until the Test/Run wrap is emitted natively: the trampoline must decide before the
// corpus is resolved, so it cannot evaluate those two folds. Every RULE they apply is the emitted
// `gunbc.compute.user_work_standing`; only the arm ORDER below is hand-written, and it is held to
// the `.dag` order by `the_seed_trampoline_mirrors_the_declared_wrap_standing`.
fn standing_from_supplied(
    github_actions: bool,
    cgroup: Option<&str>,
    systemd_manager_present: bool,
    user_manager_reachable: bool,
    xdg_runtime_dir: bool,
    root_memory: RootCgroupMemoryRead,
    slice_memory: RootCgroupMemoryRead,
    buildbuddy_run_id: BuildBuddyRunIdRead,
    bound: CgroupBound,
) -> UserWorkScopeStanding {
    if namespaced_root_without_systemd(
        Rc::new(match cgroup {
            Some(text) => UserWorkScopeCgroupRead::CgroupText {
                text: text.to_string(),
            },
            None => UserWorkScopeCgroupRead::CgroupReadFailed,
        }),
        systemd_manager_present,
    ) {
        return (*namespaced_root_standing(Rc::new(root_memory), Rc::new(buildbuddy_run_id)))
            .clone();
    }
    if github_actions {
        return UserWorkScopeStanding::CiExempt;
    }
    let Some(cg) = cgroup else {
        return UserWorkScopeStanding::CgroupUnreadable;
    };
    if cg.contains(USER_WORK_SLICE) {
        return UserWorkScopeStanding::AlreadyInSlice;
    }
    if cg.contains(RUNNER_SLOT_CGROUP_NEEDLE) {
        return UserWorkScopeStanding::RunnerSlotExempt;
    }
    if let Some(slice) = innermost_modeled_capped_slice(cg) {
        let unit =
            last_cgroup_unit_with_dot_suffix(cg.to_string(), user_work_scope_scope_unit_suffix())
                .or_else(|| {
                    last_cgroup_unit_with_dot_suffix(
                        cg.to_string(),
                        user_work_scope_service_unit_suffix(),
                    )
                })
                .unwrap_or_default();
        return (*live_modeled_slice_standing(unit, slice, Rc::new(slice_memory))).clone();
    }
    match bound {
        CgroupBound::CgroupBoundedBy { cgroup, memory_max } => {
            return UserWorkScopeStanding::BoundedByObservedCgroup { cgroup, memory_max }
        }
        fallthrough => eprintln!(
            "user_work_scope: observed-bound arm did not admit ({})",
            cgroup_bound_fallthrough_wire(Rc::new(fallthrough))
        ),
    }
    match &*system_service_unit_from_cgroup(cg.to_string()) {
        SystemServiceCgroup::SystemServiceNamed { unit, slice } => {
            if RECOGNIZED_SYSTEM_SLICES.contains(&slice.as_str()) {
                return (*live_modeled_slice_standing(
                    unit.clone(),
                    slice.clone(),
                    Rc::new(slice_memory),
                ))
                .clone();
            }
            return UserWorkScopeStanding::UncappedSystemSlice {
                unit: unit.clone(),
                slice: slice.clone(),
            };
        }
        SystemServiceCgroup::NotSystemService => {}
    }
    if user_manager_reachable {
        UserWorkScopeStanding::UserManagerOwed
    } else if xdg_runtime_dir {
        UserWorkScopeStanding::UserManagerProbeFailed
    } else {
        UserWorkScopeStanding::UserSessionAbsent
    }
}

// SEED MIRROR of `gunbc.compute.unit_bounds observed_cgroup_bound`, which reads the chain through
// `extdeps.linux.cgroup_v2_memory`: the process's unified-hierarchy cgroup (`0::<path>`) and every
// ancestor below the hierarchy root. Bounded when some level carries a finite memory.max (decimal,
// within u64 -- `parse_cgroup_memory_limit`'s "Limited") AND some level sets memory.swap.max to 0:
// any ancestor's limit binds and a swap ceiling of 0 anywhere forbids swap below it. A chain with
// neither file readable is unread; anything else is unbounded.
// RETAINED, with this file: the reason is that the trampoline must decide before the corpus is
// resolved, so it cannot evaluate the `.dag` fold; the migration trigger is the file's own (Test/Run
// wrap emitted natively, this file deletes). Executed by the unit tests below over fixture trees, not
// only by the `.dag` witness's text join.
fn observed_cgroup_bound(proc_self_cgroup: &str) -> CgroupBound {
    observed_cgroup_bound_in(proc_self_cgroup, std::path::Path::new("/sys/fs/cgroup"))
}

fn observed_cgroup_bound_in(proc_self_cgroup: &str, sysfs_root: &std::path::Path) -> CgroupBound {
    let Some(path) = proc_self_cgroup.lines().find_map(|l| l.strip_prefix("0::")) else {
        return CgroupBound::CgroupChainNotObserved {
            detail: "no 0:: line in /proc/self/cgroup".to_string(),
        };
    };
    let mut any_read = false;
    let mut binding: Option<(String, i64)> = None;
    let mut zero_limit = false;
    let mut swap_forbidden = false;
    let mut current = path.trim().trim_end_matches('/').to_string();
    while !current.is_empty() {
        let dir = format!("{}{current}", sysfs_root.display());
        let dir_path = std::path::Path::new(&dir);
        match crate::memory_governor::cgroup_file_read(dir_path, "memory.max") {
            CgroupFileRead::CgroupFileBody { body } => {
                any_read = true;
                match parse_memory_bound(&body) {
                    Some(MemoryBound::MemoryCapped { bytes }) => {
                        let count = byte_size_count(bytes);
                        if count == 0 {
                            zero_limit = true;
                        } else {
                            binding = Some(match binding {
                                Some((_, smallest)) if smallest <= count => {
                                    (current.clone(), smallest)
                                }
                                _ => (current.clone(), count),
                            });
                        }
                    }
                    Some(MemoryBound::MemoryUnbounded) => {}
                    None => {}
                }
            }
            CgroupFileRead::CgroupFileAbsent => {}
            CgroupFileRead::CgroupFileIOFailed { kind: _, cause: _ } => {}
        }
        match crate::memory_governor::cgroup_file_read(dir_path, "memory.swap.max") {
            CgroupFileRead::CgroupFileBody { body } => {
                any_read = true;
                if matches!(
                    parse_memory_bound(&body),
                    Some(MemoryBound::MemoryCapped { bytes })
                        if byte_size_count(bytes.clone()) == 0
                ) {
                    swap_forbidden = true;
                }
            }
            CgroupFileRead::CgroupFileAbsent => {}
            CgroupFileRead::CgroupFileIOFailed { kind: _, cause: _ } => {}
        }
        match current.rfind('/') {
            Some(i) => current.truncate(i),
            None => current.clear(),
        }
    }
    match binding {
        Some((cgroup, bytes)) if !zero_limit && swap_forbidden => CgroupBound::CgroupBoundedBy {
            cgroup,
            memory_max: byte_size(bytes),
        },
        _ if any_read => CgroupBound::CgroupChainUnbounded,
        _ => CgroupBound::CgroupChainNotObserved {
            detail: "no memory.max readable below the hierarchy root".to_string(),
        },
    }
}

#[cfg(test)]
mod observed_cgroup_bound_tests {
    use super::{cgroup_bound_fallthrough_wire, observed_cgroup_bound_in};
    use std::path::PathBuf;
    use std::rc::Rc;
    use std::sync::atomic::{AtomicUsize, Ordering};

    static NEXT: AtomicUsize = AtomicUsize::new(0);

    // Plain functions rather than a struct with impls: an impl method is not citable as a
    // DeclarationRef, and this module's items are enumerated in
    // gunbc.user_work_observed_bound_seed_growth.
    fn fixture_root() -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "gunbc-cgroup-bound-{}-{}",
            std::process::id(),
            NEXT.fetch_add(1, Ordering::SeqCst)
        ));
        std::fs::create_dir_all(&dir).expect("fixture root");
        dir
    }

    fn tree(levels: &[(&str, &str, &str)]) -> PathBuf {
        let root = fixture_root();
        for (path, max, swap) in levels {
            let dir = root.join(path.trim_start_matches('/'));
            std::fs::create_dir_all(&dir).expect("mkdir");
            std::fs::write(dir.join("memory.max"), format!("{max}\n")).expect("max");
            std::fs::write(dir.join("memory.swap.max"), format!("{swap}\n")).expect("swap");
        }
        root
    }

    // Reads the verdict through the emitted fall-through wire and removes the fixture, so each
    // tree is read exactly once and the wire's arm mapping is executed by every row below.
    fn verdict(root: PathBuf, leaf: &str) -> String {
        let v = cgroup_bound_fallthrough_wire(Rc::new(observed_cgroup_bound_in(
            &format!("0::{leaf}\n"),
            &root,
        )));
        let _ = std::fs::remove_dir_all(&root);
        v
    }
    #[test]
    fn a_finite_max_with_no_swap_on_the_unit_bounds_it() {
        let t = tree(&[
            ("/system.slice/job.service", "21474836480", "0"),
            ("/system.slice", "max", "max"),
        ]);
        assert_eq!(
            verdict(t, "/system.slice/job.service"),
            "chain-bounded".to_string()
        );
    }

    #[test]
    fn a_limit_on_one_level_and_no_swap_on_another_bounds_the_leaf() {
        let t = tree(&[
            ("/system.slice/job.service", "max", "0"),
            ("/system.slice", "8589934592", "max"),
        ]);
        assert_eq!(
            verdict(t, "/system.slice/job.service"),
            "chain-bounded".to_string()
        );
    }

    #[test]
    fn a_bound_on_an_ancestor_bounds_the_leaf() {
        let t = tree(&[
            ("/system.slice/job.service", "max", "max"),
            ("/system.slice", "8589934592", "0"),
        ]);
        assert_eq!(
            verdict(t, "/system.slice/job.service"),
            "chain-bounded".to_string()
        );
    }

    #[test]
    fn unlimited_max_or_allowed_swap_or_out_of_range_never_bounds() {
        let unlimited = tree(&[("/system.slice/job.service", "max", "0")]);
        assert_eq!(
            verdict(unlimited, "/system.slice/job.service"),
            "chain-unbounded".to_string()
        );
        let swap = tree(&[("/system.slice/job.service", "21474836480", "max")]);
        assert_eq!(
            verdict(swap, "/system.slice/job.service"),
            "chain-unbounded".to_string()
        );
        let huge = tree(&[("/system.slice/job.service", "99999999999999999999999", "0")]);
        assert_eq!(
            verdict(huge, "/system.slice/job.service"),
            "chain-unbounded".to_string()
        );
        let zero = tree(&[("/system.slice/job.service", "0", "0")]);
        assert_eq!(
            verdict(zero, "/system.slice/job.service"),
            "chain-unbounded".to_string()
        );
        let zero_ancestor = tree(&[
            ("/system.slice/job.service", "21474836480", "0"),
            ("/system.slice", "0", "max"),
        ]);
        assert_eq!(
            verdict(zero_ancestor, "/system.slice/job.service"),
            "chain-unbounded".to_string()
        );
    }

    #[test]
    fn an_unreadable_chain_or_missing_line_is_unread_not_bounded() {
        let empty = fixture_root();
        assert_eq!(
            cgroup_bound_fallthrough_wire(Rc::new(observed_cgroup_bound_in(
                "1:name=systemd:/x\n",
                &empty
            )))
            .as_str(),
            "chain-unread"
        );
        assert_eq!(
            verdict(empty, "/system.slice/job.service"),
            "chain-unread".to_string()
        );
    }
}

fn live_slice_memory(cg: &str, slice: &str) -> RootCgroupMemoryRead {
    let rel = cgroup_rel_through_segment(cg, slice).unwrap_or_else(|| format!("/{slice}"));
    (*root_memory_from_file(read_cgroup_memory_file(&rel, "memory.max").map(Rc::new))).clone()
}

fn user_manager_reachable() -> bool {
    Command::new("systemctl")
        .args(["--user", "show-environment"])
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .status()
        .map(|s| s.success())
        .unwrap_or(false)
}

pub(crate) fn buildbuddy_run_id_from_env() -> Option<String> {
    std::env::var(BUILDBUDDY_RUN_ID_ENV)
        .ok()
        .filter(|id| !id.is_empty())
}

pub(crate) fn user_work_scope_standing() -> UserWorkScopeStanding {
    if cfg!(test) {
        return UserWorkScopeStanding::UnitTestExempt;
    }
    let cg_read = std::fs::read_to_string("/proc/self/cgroup");
    let cg = cg_read.as_deref().ok();
    let systemd_manager = Path::new(SYSTEMD_MANAGER_DIR).exists();
    let github_actions = std::env::var_os(USER_WORK_SCOPE_CI_ENV).is_some();
    // SEED MIRROR of `gunbc.compute.unit_bounds user_work_host_facility_standing`.
    if cfg!(target_os = "macos") {
        return if !github_actions && std::io::IsTerminal::is_terminal(&std::io::stdin()) {
            UserWorkScopeStanding::OperatorHostWithoutCgroups
        } else {
            UserWorkScopeStanding::CgroupUnreadable
        };
    }
    let xdg_runtime_dir = std::env::var_os(USER_WORK_SCOPE_XDG_RUNTIME_DIR_ENV).is_some();
    let namespaced_root = namespaced_root_without_systemd(
        Rc::new(match cg {
            Some(text) => UserWorkScopeCgroupRead::CgroupText {
                text: text.to_string(),
            },
            None => UserWorkScopeCgroupRead::CgroupReadFailed,
        }),
        systemd_manager,
    );
    let root_memory = if namespaced_root {
        (*root_memory_from_file(read_cgroup_memory_file("/", "memory.max").map(Rc::new))).clone()
    } else {
        RootCgroupMemoryRead::RootMemoryUnreadable
    };
    let modeled = cg.and_then(innermost_modeled_capped_slice);
    let service_slice =
        cg.and_then(
            |text| match &*system_service_unit_from_cgroup(text.to_string()) {
                SystemServiceCgroup::SystemServiceNamed { slice, .. } => Some(slice.clone()),
                SystemServiceCgroup::NotSystemService => None,
            },
        );
    let slice_for_live = modeled.or_else(|| {
        service_slice.filter(|s: &String| RECOGNIZED_SYSTEM_SLICES.contains(&s.as_str()))
    });
    let slice_memory = match (cg, slice_for_live.as_deref()) {
        (Some(text), Some(slice)) => live_slice_memory(text, slice),
        _ => RootCgroupMemoryRead::RootMemoryUnreadable,
    };
    let need_user_manager = !namespaced_root
        && !github_actions
        && cg.is_some_and(|text| {
            !text.contains(USER_WORK_SLICE)
                && !text.contains(RUNNER_SLOT_CGROUP_NEEDLE)
                && innermost_modeled_capped_slice(text).is_none()
                && matches!(
                    &*system_service_unit_from_cgroup(text.to_string()),
                    SystemServiceCgroup::NotSystemService
                )
        });
    standing_from_supplied(
        github_actions,
        cg,
        systemd_manager,
        need_user_manager && user_manager_reachable(),
        xdg_runtime_dir,
        root_memory,
        slice_memory,
        match buildbuddy_run_id_from_env() {
            Some(id) => BuildBuddyRunIdRead::BuildBuddyRunIdPresent { id },
            None => BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        },
        cg.map(observed_cgroup_bound)
            .unwrap_or(CgroupBound::CgroupChainNotObserved {
                detail: "/proc/self/cgroup unreadable".to_string(),
            }),
    )
}

#[cfg(test)]
mod standing_fixture_tests {
    use super::*;

    // The observed-bound arm sits after the modeled-slice arm and BEFORE the system-unit refusal:
    // a guest's job unit under an unmodeled system.slice is admitted only by its observed chain.
    #[test]
    fn a_system_service_with_an_observed_bound_chain_admits_and_without_one_refuses() {
        let cg = "0::/system.slice/gunbc-revision-job.service";
        let run = |bound| {
            user_work_scope_standing_wire(Rc::new(standing_from_supplied(
                false,
                Some(cg),
                true,
                false,
                false,
                RootCgroupMemoryRead::RootMemoryUnreadable,
                RootCgroupMemoryRead::RootMemoryUnreadable,
                BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
                bound,
            )))
        };
        assert_eq!(
            run(CgroupBound::CgroupBoundedBy {
                cgroup: "/system.slice".to_string(),
                memory_max: byte_size(21474836480),
            }),
            "BoundedByObservedCgroup"
        );
        assert_eq!(
            run(CgroupBound::CgroupChainUnbounded),
            "UncappedSystemSlice:system.slice:gunbc-revision-job.service"
        );
        assert_eq!(
            run(CgroupBound::CgroupChainNotObserved {
                detail: "fixture: no chain read".to_string(),
            }),
            "UncappedSystemSlice:system.slice:gunbc-revision-job.service"
        );
    }

    fn wire(
        github_actions: bool,
        cgroup: Option<&str>,
        systemd_manager_present: bool,
        user_manager_reachable: bool,
        xdg_runtime_dir: bool,
        root_memory: RootCgroupMemoryRead,
        slice_memory: RootCgroupMemoryRead,
        buildbuddy_run_id: BuildBuddyRunIdRead,
    ) -> String {
        user_work_scope_standing_wire(Rc::new(standing_from_supplied(
            github_actions,
            cgroup,
            systemd_manager_present,
            user_manager_reachable,
            xdg_runtime_dir,
            root_memory,
            slice_memory,
            buildbuddy_run_id,
            CgroupBound::CgroupChainNotObserved {
                detail: "fixture: no chain read".to_string(),
            },
        )))
    }

    #[test]
    fn sessions_slice_scope_refuses_as_uncapped_system_slice() {
        let cg = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/sessions.slice/docker-deadbeef.scope";
        let got = wire(
            false,
            Some(cg),
            true,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(
            got,
            "UncappedSystemSlice:sessions.slice:docker-deadbeef.scope"
        );
    }

    #[test]
    fn system_slice_service_refuses_uncapped() {
        let cg = "0::/system.slice/gunbc-tree-sync.service";
        let got = wire(
            false,
            Some(cg),
            true,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(
            got,
            "UncappedSystemSlice:system.slice:gunbc-tree-sync.service"
        );
    }

    #[test]
    fn namespaced_root_finite_memory_max_skips() {
        let got = wire(
            false,
            Some("0::/"),
            false,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryCapped {
                bytes: byte_size(25769803776),
            },
            RootCgroupMemoryRead::RootMemoryUnreadable,
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(got, "ExemptBoundedContainer:25769803776");
    }

    #[test]
    fn namespaced_root_unbounded_memory_max_refuses() {
        let got = wire(
            false,
            Some("0::/"),
            false,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnbounded,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(got, "BoundedContainerUncapped");
    }

    #[test]
    fn namespaced_root_unbounded_memory_max_refuses_even_with_a_buildbuddy_run_id() {
        let got = wire(
            false,
            Some("0::/"),
            false,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnbounded,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            BuildBuddyRunIdRead::BuildBuddyRunIdPresent {
                id: "measured-rbe-run".to_string(),
            },
        );
        assert_eq!(got, "BoundedContainerUncapped");
    }

    #[test]
    fn namespaced_root_zero_memory_max_refuses_even_with_a_buildbuddy_run_id() {
        let got = wire(
            false,
            Some("0::/"),
            false,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryCapped {
                bytes: byte_size(0),
            },
            RootCgroupMemoryRead::RootMemoryUnreadable,
            BuildBuddyRunIdRead::BuildBuddyRunIdPresent {
                id: "measured-rbe-run".to_string(),
            },
        );
        assert_eq!(got, "BoundedContainerUncapped");
    }

    #[test]
    fn namespaced_root_unreadable_memory_max_with_buildbuddy_run_id_is_externally_bounded() {
        let got = wire(
            false,
            Some("0::/"),
            false,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            BuildBuddyRunIdRead::BuildBuddyRunIdPresent {
                id: "measured-rbe-run".to_string(),
            },
        );
        assert_eq!(got, "ExternallyBoundedExecutor:measured-rbe-run");
    }

    #[test]
    fn modeled_slice_with_finite_memory_max_skips() {
        let cg = "0::/gunbc-repository-convergence.slice/gunbc-tree-sync.service";
        let got = wire(
            false,
            Some(cg),
            true,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryCapped {
                bytes: byte_size(1),
            },
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(
            got,
            "ExemptSystemUnit:gunbc-repository-convergence.slice:gunbc-tree-sync.service:1"
        );
    }

    // The srv1 daily-workspace belt oneshot runs as a named .service under the deployment slice
    // (gunbc-roadmap.slice), which is capped at boot. The seed list must carry the derived deployment
    // slice so the runtime classification skips on a finite live cap instead of refusing
    // UncappedSystemSlice -- the refusal that stopped gunbc-roadmap-belt-exit.service at start.
    #[test]
    fn belt_exit_under_the_deployment_slice_skips() {
        let cg = "0::/gunbc-roadmap.slice/gunbc-roadmap-belt-exit.service";
        let got = wire(
            false,
            Some(cg),
            true,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryCapped {
                bytes: byte_size(1),
            },
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(
            got,
            "ExemptSystemUnit:gunbc-roadmap.slice:gunbc-roadmap-belt-exit.service:1"
        );
    }

    #[test]
    fn modeled_slice_with_zero_memory_max_refuses() {
        let cg = "0::/gunbc-repository-convergence.slice/gunbc-tree-sync.service";
        let got = wire(
            false,
            Some(cg),
            true,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryCapped {
                bytes: byte_size(0),
            },
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(
            got,
            "UncappedSystemSlice:gunbc-repository-convergence.slice:gunbc-tree-sync.service"
        );
    }

    #[test]
    fn sessions_slice_with_finite_local_memory_max_skips() {
        let cg = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/sessions.slice/docker-deadbeef.scope";
        let got = wire(
            false,
            Some(cg),
            true,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryCapped {
                bytes: byte_size(137438953472),
            },
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(
            got,
            "ExemptSystemUnit:sessions.slice:docker-deadbeef.scope:137438953472"
        );
    }

    #[test]
    fn sessions_slice_with_unbounded_local_memory_max_refuses() {
        let cg = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/sessions.slice/docker-deadbeef.scope";
        let got = wire(
            false,
            Some(cg),
            true,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryUnbounded,
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(
            got,
            "UncappedSystemSlice:sessions.slice:docker-deadbeef.scope"
        );
    }

    #[test]
    fn sessions_slice_with_unreadable_local_memory_max_refuses() {
        let cg = "0::/user.slice/user-1000.slice/user@1000.service/app.slice/sessions.slice/docker-deadbeef.scope";
        let got = wire(
            false,
            Some(cg),
            true,
            false,
            false,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            RootCgroupMemoryRead::RootMemoryUnreadable,
            BuildBuddyRunIdRead::BuildBuddyRunIdAbsent,
        );
        assert_eq!(
            got,
            "UncappedSystemSlice:sessions.slice:docker-deadbeef.scope"
        );
    }
}
