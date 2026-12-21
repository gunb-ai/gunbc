//! Host memory budgets, admission, stall detection and cgroup binding.
//!
//! The AIMD admission controller that lived here is deleted. The fixed-width scheduler that
//! replaced it (`derived_realization_schedule`) is deleted too, with the discovery-corpus path
//! that was its only consumer.

// CLIPPY ROSTER -- 3 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::single_element_loop,  // 1
    dead_code,  // 2
)]

use crate::extdeps_linux_cgroup_v2_memory::CgroupCountResult::{
    CgroupCountRead, CgroupCountRefused,
};
use crate::extdeps_linux_cgroup_v2_memory::CgroupFileRead::{
    CgroupFileAbsent, CgroupFileBody, CgroupFileIOFailed,
};
use crate::extdeps_linux_cgroup_v2_memory::CgroupMemorySnapshotReading::{
    CgroupMemorySnapshotRead, CgroupMemorySnapshotRefused,
};
use crate::extdeps_linux_cgroup_v2_memory::CgroupSwapSnapshotReading::{
    CgroupSwapSnapshotRead, CgroupSwapSnapshotRefused,
};
use crate::extdeps_linux_cgroup_v2_memory::{
    cgroup_limit_display, cgroup_memory_snapshot, cgroup_read_count, cgroup_swap_snapshot,
    CgroupFileRead, CgroupMemoryReadRefusal, CgroupMemorySnapshot, CgroupSwapSnapshot,
};
use crate::gunbc_host_memory_policy as policy;
use std::path::{Path, PathBuf};
use std::rc::Rc;

/// THE IDENTITY A WHOLE-ROOT COMPILE IS ADMITTED UNDER — the seed realization of
/// `gunbc.whole_corpus_compile_admission` `WholeCorpusCompileRootIdentity`. Repository, primary
/// root and ORDERED dependency pools, compared verbatim: a spelling that differs is a different
/// root, which refuses as unmeasured rather than joining a row it resembles.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct WholeCorpusCompileRootIdentity {
    pub repository: String,
    pub primary_root: String,
    pub dependency_pools: Vec<String>,
}

impl WholeCorpusCompileRootIdentity {
    fn label(&self) -> String {
        if self.dependency_pools.is_empty() {
            format!(
                "{} primary-root {} (no dependency pools)",
                self.repository, self.primary_root
            )
        } else {
            format!(
                "{} primary-root {} + dependency pools {}",
                self.repository,
                self.primary_root,
                self.dependency_pools.join(", ")
            )
        }
    }
}

/// One projected `BudgetDeclaredForRoot` row: the identity key and the declared budget the admission compares to.
/// The census and receipt travel in the projection for the reader and are not re-typed here.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MeasuredRootDemandRow {
    pub root: WholeCorpusCompileRootIdentity,
    pub budget_bytes: u64,
}

/// Where the rows were read from, as an outcome — the seed realization of
/// `gunbc.whole_corpus_compile_admission` `WholeCorpusCompileDemandsRead`. The admission runs
/// before any source resolves, so the rows cannot be `.dag` values: they arrive as the
/// repository's generated projection (`gunbc.whole_corpus_compile_demand_projection`) from a
/// location the run is handed. There is no default location and no compiled-in row.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WholeCorpusCompileDemandsRead {
    NotDeclared,
    Unreadable {
        location: String,
        reason: String,
    },
    Read {
        location: String,
        rows: Vec<MeasuredRootDemandRow>,
    },
}

/// The schema the projection emitter writes (`gunbc.whole_corpus_compile_demand_projection`
/// `whole_corpus_compile_demand_projection_schema`). A projection naming another schema does not
/// read: its rows are not known to mean what this reader would take them to mean.
pub const WHOLE_CORPUS_COMPILE_DEMAND_PROJECTION_SCHEMA: &str =
    "gunbc.whole_corpus_compile_demand_projection/1";

/// Parse projection bytes already in hand. Pure, so the discriminating cases are unit-testable
/// without a file; `read_whole_corpus_compile_demands` is the effect around it. Any shape it cannot
/// decode is `Unreadable` with the reason — never a row with a guessed field.
pub fn parse_whole_corpus_compile_demand_projection(
    location: &str,
    text: &str,
) -> WholeCorpusCompileDemandsRead {
    let unreadable = |reason: String| WholeCorpusCompileDemandsRead::Unreadable {
        location: location.to_string(),
        reason,
    };
    let value: serde_json::Value = match serde_json::from_str(text) {
        Ok(v) => v,
        Err(e) => return unreadable(format!("not JSON: {e}")),
    };
    match value.get("schema").and_then(|v| v.as_str()) {
        Some(WHOLE_CORPUS_COMPILE_DEMAND_PROJECTION_SCHEMA) => {}
        other => {
            return unreadable(format!(
                "schema is {other:?}, expected {WHOLE_CORPUS_COMPILE_DEMAND_PROJECTION_SCHEMA:?}"
            ))
        }
    }
    let Some(raw_rows) = value.get("rows").and_then(|v| v.as_array()) else {
        return unreadable("no rows array".to_string());
    };
    let mut rows = Vec::with_capacity(raw_rows.len());
    for (index, row) in raw_rows.iter().enumerate() {
        let text_field = |key: &str| row.get(key).and_then(|v| v.as_str()).map(str::to_string);
        let (Some(repository), Some(primary_root)) =
            (text_field("repository"), text_field("primary_root"))
        else {
            return unreadable(format!("row {index} lacks repository or primary_root"));
        };
        let Some(pools) = row.get("dependency_pools").and_then(|v| v.as_array()) else {
            return unreadable(format!("row {index} lacks dependency_pools"));
        };
        let mut dependency_pools = Vec::with_capacity(pools.len());
        for pool in pools {
            match pool.as_str() {
                Some(p) => dependency_pools.push(p.to_string()),
                None => return unreadable(format!("row {index} has a non-string pool")),
            }
        }
        let Some(budget_bytes) = row.get("budget_bytes").and_then(|v| v.as_u64()) else {
            return unreadable(format!("row {index} lacks an unsigned budget_bytes"));
        };
        rows.push(MeasuredRootDemandRow {
            root: WholeCorpusCompileRootIdentity {
                repository,
                primary_root,
                dependency_pools,
            },
            budget_bytes,
        });
    }
    WholeCorpusCompileDemandsRead::Read {
        location: location.to_string(),
        rows,
    }
}

/// The effect: read the projection at the location the run was handed. `None` is `NotDeclared`;
/// a location that does not read is `Unreadable` naming it.
pub fn read_whole_corpus_compile_demands(location: Option<&str>) -> WholeCorpusCompileDemandsRead {
    let Some(location) = location else {
        return WholeCorpusCompileDemandsRead::NotDeclared;
    };
    match std::fs::read_to_string(location) {
        Ok(text) => parse_whole_corpus_compile_demand_projection(location, &text),
        Err(e) => WholeCorpusCompileDemandsRead::Unreadable {
            location: location.to_string(),
            reason: e.to_string(),
        },
    }
}

/// Why a root is unmeasured — the seed realization of `WholeCorpusCompileUnmeasuredCause`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WholeCorpusCompileUnmeasuredCause {
    NoDemandsProjectionDeclared,
    DemandsProjectionNotRead { location: String, reason: String },
    NoRowForRoot { location: String },
}

/// Arm-time admission for a WHOLE-ROOT compile — the seed mirror of
/// `gunbc.whole_corpus_compile_admission` `whole_corpus_compile_admission`, arm for arm.
///
/// Exists because the budget was read and printed but joined to nothing: a whole-tree run started
/// a resolve it could not hold and was SIGKILLed on the BuildBuddy runner (invocations
/// a39713da-8cfb-415d-a8f6-1e0ef150d075 and 13cf8d2e-173a-42d2-9a56-101bb3332740), exit 137 with no
/// diagnostic. The demand it compares against is the ROOT's own measured peak, joined on the root's
/// identity; this seed carries no demand figure of its own.
///
/// What it does NOT claim: an admitted budget is not certified sufficient. A row is one tree's
/// peak, so admission means "not provably doomed at the tree that was measured" (mitigatable,
/// gunbc.design_argument::guarantee_ladder), never "will fit".
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum WholeCorpusCompileAdmission {
    Admitted {
        budget_bytes: u64,
        required_bytes: u64,
    },
    RefusedBudgetBelowDeclaredDemand {
        budget_bytes: u64,
        required_bytes: u64,
        source: String,
    },
    RefusedBudgetUnreadable {
        source: String,
    },
    RefusedNoBudgetForRoot {
        root: WholeCorpusCompileRootIdentity,
        cause: WholeCorpusCompileUnmeasuredCause,
    },
    RefusedDemandsForAnotherRepository {
        root: WholeCorpusCompileRootIdentity,
        location: String,
        projected_repositories: Vec<String>,
    },
}

/// The root is resolved against the projection BEFORE the budget is read, as in the model: a
/// missing row is the deficit no larger host fixes, so it refuses even where the budget is
/// unreadable. No arm falls back to another root's row.
pub fn whole_corpus_compile_admission(
    budget: &Rc<HostBudgetResolution>,
    root: &WholeCorpusCompileRootIdentity,
    read: &WholeCorpusCompileDemandsRead,
) -> WholeCorpusCompileAdmission {
    let unmeasured = |cause| WholeCorpusCompileAdmission::RefusedNoBudgetForRoot {
        root: root.clone(),
        cause,
    };
    let (location, rows) = match read {
        WholeCorpusCompileDemandsRead::NotDeclared => {
            return unmeasured(WholeCorpusCompileUnmeasuredCause::NoDemandsProjectionDeclared)
        }
        WholeCorpusCompileDemandsRead::Unreadable { location, reason } => {
            return unmeasured(
                WholeCorpusCompileUnmeasuredCause::DemandsProjectionNotRead {
                    location: location.clone(),
                    reason: reason.clone(),
                },
            )
        }
        WholeCorpusCompileDemandsRead::Read { location, rows } => (location, rows),
    };
    if policy::foreign_demand_projection(
        !rows.is_empty(),
        rows.iter().any(|r| r.root.repository == root.repository),
    ) {
        return WholeCorpusCompileAdmission::RefusedDemandsForAnotherRepository {
            root: root.clone(),
            location: location.clone(),
            projected_repositories: rows.iter().map(|r| r.root.repository.clone()).collect(),
        };
    }
    let Some(row) = rows.iter().find(|r| &r.root == root) else {
        return unmeasured(WholeCorpusCompileUnmeasuredCause::NoRowForRoot {
            location: location.clone(),
        });
    };
    let required_bytes = row.budget_bytes;
    // A DECLARED budget refuses exactly as an unreadable one does, as in the model
    // (`whole_corpus_compile_admission` maps HostBudgetDeclaredUnverified to the unreadable
    // refusal). This arm once took `(Option<u64>, label)`, which admitted on a declared
    // GUNBC_MEMORY_BUDGET_BYTES the model refuses.
    let (budget_bytes, source) = match budget.as_ref() {
        HostBudgetResolution::HostBudgetResolved {
            effective_bytes, ..
        } => (
            crate::std_measure::byte_size_count(effective_bytes.clone()) as u64,
            host_budget_resolution_label(budget.clone()),
        ),
        HostBudgetResolution::HostBudgetDeclaredUnverified { .. }
        | HostBudgetResolution::HostBudgetUnreadable { .. }
        | HostBudgetResolution::HostBudgetExternallyBounded { .. } => {
            return WholeCorpusCompileAdmission::RefusedBudgetUnreadable {
                source: host_budget_resolution_label(budget.clone()),
            };
        }
    };
    if !policy::compile_budget_sufficient(budget_bytes, required_bytes, |a, b| a < b) {
        WholeCorpusCompileAdmission::RefusedBudgetBelowDeclaredDemand {
            budget_bytes,
            required_bytes,
            source,
        }
    } else {
        WholeCorpusCompileAdmission::Admitted {
            budget_bytes,
            required_bytes,
        }
    }
}

/// The remedy an unmeasured root names — the seed rendering of
/// `gunbc.whole_corpus_compile_admission` `whole_corpus_compile_measurement_recipe`. The figures
/// are frozen DECLARED budgets, not measurements: nothing re-measures a root, so the remedy is an
/// authored row, never a measurement run.
fn whole_corpus_compile_measurement_recipe(root: &WholeCorpusCompileRootIdentity) -> String {
    format!(
        "this root has no declared budget row; author a BudgetDeclaredForRoot row for {} with a declared \
         peak in gunbc.whole_corpus_compile_admission whole_corpus_compile_measured_root_demands \
         (a declared budget, not a measured peak and not proof that a whole-root compile fits), \
         regenerate the repository's demand projection, and hand its location to the compile",
        root.label()
    )
}

/// `Some(diagnostic)` on every refusal arm, `None` when admitted. Each names the disagreeing
/// quantities or the missing fact and a remedy — a refusal proposing none is a stopped line nobody
/// can restart.
///
/// Deliberately a free function, not an inherent method: `std.decl_ref` `DeclField` offers
/// `WholeDeclaration` or `NamedField`, neither naming an impl-block method, so an impl method
/// cannot be cited in the `SeedGrowthJustification` this change owes.
pub fn whole_corpus_compile_refusal_diagnostic(
    admission: &WholeCorpusCompileAdmission,
) -> Option<String> {
    match admission {
        WholeCorpusCompileAdmission::Admitted { .. } => None,
        WholeCorpusCompileAdmission::RefusedBudgetBelowDeclaredDemand {
            budget_bytes,
            required_bytes,
            source,
        } => Some(format!(
            "WholeCorpusCompileBudgetBelowDeclaredDemand: host memory budget={budget_bytes} \
             bytes (source={source}) is below this root's measured whole-root compile demand of \
             {required_bytes} bytes (its BudgetDeclaredForRoot row, gunbc.whole_corpus_compile_admission). \
             Refusing to start a run that is provably below measured demand — the previous \
             behaviour was to start it and be SIGKILLed, which reports as a silent exit-137 zero \
             rather than a diagnostic. Remedy: scope the compile with --entry <file.dag>, or run \
             it where a larger budget is readable."
        )),
        WholeCorpusCompileAdmission::RefusedBudgetUnreadable { source } => Some(format!(
            "WholeCorpusCompileBudgetUnreadable: no modeled host memory source answered \
             ({source}), so the bound on a whole-root compile is UNKNOWN. Refusing rather than \
             admitting against the widest cap available — an unbounded resolve on an unbounded \
             host is the OOM-kill this arm exists to prevent. Model this platform's memory source \
             (dag/gunbc/host/host_budget_source.dag)."
        )),
        WholeCorpusCompileAdmission::RefusedNoBudgetForRoot { root, cause } => {
            let why = match cause {
                WholeCorpusCompileUnmeasuredCause::NoDemandsProjectionDeclared => {
                    "no demand projection was declared (--measured-root-demands)".to_string()
                }
                WholeCorpusCompileUnmeasuredCause::DemandsProjectionNotRead { location, reason } => {
                    format!("the demand projection at {location} did not read: {reason}")
                }
                WholeCorpusCompileUnmeasuredCause::NoRowForRoot { location } => {
                    format!("the demand projection at {location} holds no row for this root")
                }
            };
            Some(format!(
                "WholeCorpusCompileNoBudgetForRoot: {} has no declared whole-root compile budget — \
                 {why}. Refusing rather than admitting on another root's number or extrapolating \
                 one. Remedy: {}.",
                root.label(),
                whole_corpus_compile_measurement_recipe(root)
            ))
        }
        WholeCorpusCompileAdmission::RefusedDemandsForAnotherRepository {
            root,
            location,
            projected_repositories,
        } => Some(format!(
            "WholeCorpusCompileDemandsForAnotherRepository: the demand projection at {location} \
             carries rows for {} and none for repository {}, so it is another repository's \
             projection, not this one's. Refusing: admitting {} on it would decide this root on a \
             population it does not describe. Remedy: hand the compile this repository's own \
             projection.",
            projected_repositories.join(", "),
            root.repository,
            root.label()
        )),
    }
}

// The seed measures u64 counters. Only compare their saturated Nat projections to
// the generated thresholds, retaining the original measurements for diagnostics.
fn stall_count(n: u64) -> i64 {
    i64::try_from(n).unwrap_or(i64::MAX)
}

/// Seed mirror of `gunbc.host.memory_stall_refusal` `MemoryStallObservation`: one windowed
/// sample of the process's own eviction/readmission behaviour — its major-fault counter
/// (the kernel's record of this process re-reading its own evicted pages) and its own CPU
/// time for the same wall, beside the typed cache's own eviction and readmission counts.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct MemoryStallObservation {
    pub window_wall_ms: u64,
    pub major_faults_in_window: u64,
    pub self_user_cpu_ms_in_window: u64,
    pub cache_evictions_in_window: u64,
    pub cache_readmissions_in_window: u64,
}

/// Seed mirror of `gunbc.host.memory_stall_refusal` `MemoryStallVerdict`. Three states, none
/// conflated: an open window is not evidence in either direction, a computable window with
/// the fault counter flat is progress however slow the arithmetic (time enters only as the
/// rate's denominator — never a refusal condition), and a computable window over the line
/// is the refusal, carrying the whole observation so the diagnostic names what was seen.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MemoryStallVerdict {
    StallWindowOpen {
        window_wall_ms: u64,
        minimum_wall_ms: u64,
    },
    ProgressUnderMemoryAdmissible {
        major_faults_per_minute: u64,
        self_cpu_share_basis_points: u64,
    },
    StallRefusedPageThrash {
        major_faults_per_minute: u64,
        threshold_per_minute: u64,
        self_cpu_share_basis_points: u64,
        cpu_share_floor_basis_points: u64,
        observation: MemoryStallObservation,
    },
}

/// Mirror of `memory_stall_major_faults_per_minute`. Callers reach it through
/// `memory_stall_verdict`, which guards the zero-wall window behind `StallWindowOpen`.
pub fn memory_stall_major_faults_per_minute(o: &MemoryStallObservation) -> u64 {
    o.major_faults_in_window.saturating_mul(60000) / o.window_wall_ms.max(1)
}

/// Mirror of `memory_stall_self_cpu_share` — the progress half of the conjunction, in
/// basis points of the window's wall (the `BasisPoint` grain of the authority row).
pub fn memory_stall_self_cpu_share_basis_points(o: &MemoryStallObservation) -> u64 {
    o.self_user_cpu_ms_in_window.saturating_mul(10_000) / o.window_wall_ms.max(1)
}

/// Mirror of `gunbc.host.memory_stall_refusal` `memory_stall_verdict`: the refusal is a
/// CONJUNCTION — fault rate above its line AND the process's own CPU share of the window
/// below its floor. Rate alone over-refuses (the CI floor runner sustains 12431 majflt/min
/// through a CPU-bound typecheck under a memory.high reclaim throttle and completes —
/// `memory_stall_admitted_under_pressure_receipt_note`); CPU share is what the "not
/// computing" claim in the refusal actually measures.
pub fn memory_stall_verdict(o: MemoryStallObservation) -> MemoryStallVerdict {
    if policy::stall_window_open(stall_count(o.window_wall_ms)) {
        return MemoryStallVerdict::StallWindowOpen {
            window_wall_ms: o.window_wall_ms,
            minimum_wall_ms: policy::stall_minimum_wall_ms() as u64,
        };
    }
    let rate = memory_stall_major_faults_per_minute(&o);
    let cpu_share_bp = memory_stall_self_cpu_share_basis_points(&o);
    if policy::stall_is_page_thrash(stall_count(rate), stall_count(cpu_share_bp)) {
        MemoryStallVerdict::StallRefusedPageThrash {
            major_faults_per_minute: rate,
            threshold_per_minute: policy::stall_faults_per_minute() as u64,
            self_cpu_share_basis_points: cpu_share_bp,
            cpu_share_floor_basis_points: policy::stall_cpu_floor_basis_points() as u64,
            observation: o,
        }
    } else {
        MemoryStallVerdict::ProgressUnderMemoryAdmissible {
            major_faults_per_minute: rate,
            self_cpu_share_basis_points: cpu_share_bp,
        }
    }
}

/// Mirror of `memory_stall_refusal_pressure_text`: the pressure clause of the refusal —
/// what was observed, against what line, from which counter, and the remedy. The LOCATION
/// half (which module, which budget and source) is composed by the consumer that holds
/// those facts. Non-refusing verdicts render nothing: a consumer logging the clause
/// unconditionally must not fabricate pressure prose for a window that admitted.
pub fn memory_stall_refusal_pressure_text(v: &MemoryStallVerdict) -> String {
    match v {
        MemoryStallVerdict::StallWindowOpen { .. }
        | MemoryStallVerdict::ProgressUnderMemoryAdmissible { .. } => String::new(),
        MemoryStallVerdict::StallRefusedPageThrash {
            major_faults_per_minute,
            threshold_per_minute,
            self_cpu_share_basis_points,
            cpu_share_floor_basis_points,
            observation,
        } => format!(
            "MemoryStallRefusedPageThrash: this process refaulted its own evicted pages at \
             {major_faults_per_minute} major faults/minute while computing for only \
             {}% of the wall, over the last {} ms ({} major faults; \
             rate line {threshold_per_minute}/minute, CPU-share floor \
             {}%; source /proc/self/stat majflt and utime; \
             typed-cache evictions in window {}, readmissions {}). The wall clock is being \
             spent re-reading resident pages the kernel evicted, not computing: the machine \
             underneath cannot deliver the admitted budget beside its own page cache, and \
             with swap disabled this treadmill holds indefinitely instead of failing. \
             Refusing rather than holding. Remedy: run where the admitted budget is \
             genuinely available (a larger runner), or scope the compile with --entry to a \
             smaller closure.",
            self_cpu_share_basis_points / 100,
            observation.window_wall_ms,
            observation.major_faults_in_window,
            cpu_share_floor_basis_points / 100,
            observation.cache_evictions_in_window,
            observation.cache_readmissions_in_window,
        ),
    }
}

/// This process's cumulative major-fault count — `/proc/self/stat` majflt, proc.5 field 12
/// (index 9 after the comm field, whose parentheses force the split on the LAST `)` —
/// the same parse discipline as `v1_rt::trace_process_tree_cpu_ms`). `None` where the file
/// is absent or unparsable (Darwin has no procfs): the stall check is inert for that
/// sample and never fabricates a zero.
pub fn self_major_faults() -> Option<u64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let after_comm = stat.rsplit(')').next()?;
    after_comm.split_whitespace().nth(9)?.parse().ok()
}

/// This process's own cumulative USER-CPU milliseconds — utime alone (`/proc/self/stat`
/// field 14, index 11 after comm). Deliberately WITHOUT stime: the measured treadmill
/// runs 34% stime while computing nothing, because the kernel bills reclaim and
/// fault-handling labour to the faulting process as system time — utime is the only
/// component that measures this program's own instructions retiring. And deliberately
/// WITHOUT the reaped-child fields `v1_rt::trace_process_tree_cpu_ms` adds: a child's CPU
/// landing at reap time would spike the share of a window the parent spent waiting. Same
/// `None`-when-unreadable discipline as `self_major_faults`.
pub fn self_user_cpu_ms() -> Option<u64> {
    let stat = std::fs::read_to_string("/proc/self/stat").ok()?;
    let after_comm = stat.rsplit(')').next()?;
    after_comm
        .split_whitespace()
        .nth(11)?
        .parse::<u64>()
        .ok()
        .map(|t| t * 1000 / 100)
}

pub use crate::gunbc_host_host_budget_resolution::{
    host_budget_join, host_budget_resolution_bytes, host_budget_resolution_label,
    host_budget_source_bounds_this_process, host_budget_source_is_degraded,
    host_budget_source_label, host_budget_with_external_executor, HostBudgetCgroupReading,
    HostBudgetResolution, HostBudgetSource, HostBudgetV1Reading,
};
/// The budget TYPES and every DECISION over them are `gunbc.host.host_budget_source`, emitted
/// into the seed as `crate::gunbc_host_host_budget_resolution` (its population membership is
/// `src/v1/seed_host_policy.dag`'s import of the module). This file keeps only the host IO that
/// produces the authority's typed readings, the naming of which file each number was read from,
/// and the one call into the authority's fold.
pub use crate::gunbc_host_memory_cgroup_binding::{
    cgroup_bind_decision, CgroupBindDecision, CgroupBindRefusalCause, CgroupBindRequest,
};

/// The host's raw reads lifted into the authority's typed readings at the IO boundary. Which file
/// a number came from is the only thing that names its SOURCE, so that naming is here; every
/// ordering, verification, degradation and refusal question is `host_budget_join`'s.
pub fn resolve_host_budget(
    env_override: Option<u64>,
    cgroup_high: Option<(String, u64)>,
    cgroup_max: Option<(String, u64)>,
    cgroup_v1_limit: Option<(String, CgroupV1MemoryLimitValue)>,
    darwin_physical: Option<u64>,
) -> Rc<HostBudgetResolution> {
    host_budget_join(
        env_override.map(|bytes| bytes as i64),
        cgroup_high.map(|(cgroup_dir, bytes)| {
            Rc::new(HostBudgetCgroupReading::HostBudgetCgroupObserved {
                source: Rc::new(HostBudgetSource::BudgetSourceCgroupMemoryHigh { cgroup_dir }),
                bytes: bytes as i64,
            })
        }),
        cgroup_max.map(|(cgroup_dir, bytes)| {
            Rc::new(HostBudgetCgroupReading::HostBudgetCgroupObserved {
                source: Rc::new(HostBudgetSource::BudgetSourceCgroupMemoryMax { cgroup_dir }),
                bytes: bytes as i64,
            })
        }),
        cgroup_v1_limit.map(|(cgroup_dir, limit)| {
            Rc::new(match limit {
                CgroupV1MemoryLimitValue::Limited(bytes) => {
                    HostBudgetV1Reading::HostBudgetV1Observed {
                        cgroup_dir,
                        bytes: bytes as i64,
                    }
                }
                CgroupV1MemoryLimitValue::Unlimited => HostBudgetV1Reading::HostBudgetV1Unlimited,
                CgroupV1MemoryLimitValue::Unparseable(body) => {
                    HostBudgetV1Reading::HostBudgetV1Unparseable { cgroup_dir, body }
                }
            })
        }),
        darwin_physical.map(|bytes| bytes as i64),
        std::env::consts::OS.to_string(),
    )
}

/// The host memory planning ceiling, as the authority's typed resolution. The reads are here; the
/// precedence, the labels and the refusals are `gunbc.host.host_budget_source`'s. An executor that
/// already holds the bound is reported by the standing fold (`cli_run::user_work_scope`), which is
/// the only place that decides it; this reads the run id out of the arm it chose.
pub fn read_host_budget_resolution() -> Rc<HostBudgetResolution> {
    let env_override = std::env::var("GUNBC_MEMORY_BUDGET_BYTES")
        .ok()
        .and_then(|s| s.trim().parse::<u64>().ok());
    let standing = crate::cli_run::user_work_scope::user_work_scope_standing();
    host_budget_with_external_executor(
        resolve_host_budget(
            env_override,
            crate::v1_rt::host_budget_tightest_cgroup("memory.high"),
            crate::v1_rt::host_budget_tightest_cgroup("memory.max"),
            crate::v1_rt::host_budget_cgroup_v1(),
            crate::v1_rt::host_budget_darwin_physical(),
        ),
        crate::cli_run::user_work_scope::externally_bounded_executor_run_id(&standing)
            .map(|run_id| run_id.to_string()),
    )
}

/// `(budget, source label)` view of `read_host_budget_resolution` for the log lines and
/// diagnostics that render the source as text. A consumer deciding anything about the
/// SOURCE must use the resolution, never this label (gunbc.design_argument::single_authority: the label is a rendering, not a
/// second representation of the discriminant).
/// INHERITED DEFECT, DECLARED HERE RATHER THAN LEFT FOR THE NEXT READER TO TRIP OVER
/// (found by review 2026-09-12; NOT introduced by the slot-sizing change that surfaced it).
///
/// THE MISMATCH: `gunbc.whole_corpus_compile_admission`'s `.dag` surface explicitly REFUSES a
/// `HostBudgetDeclaredUnverified` resolution -- an unverified request is not an observation of any
/// host, so it may not license a whole-corpus compile. This function reduces the typed resolution
/// to `(Option<u64>, String)`, and `HostBudgetResolution::bytes()` returns the REQUESTED number for
/// the unverified arm. The Rust admission decision then checks the number and never asks whether it
/// was verified, so a sufficiently large unverified request can admit through the composition that
/// the model refuses.
///
/// WHAT IS AND IS NOT CLAIMED. The mechanism is read from source. It is NOT established that this
/// has occurred on any host, and it is NOT the desired-row substitution it superficially resembles:
/// the runtime path passes no value sourced from the fleet's declared slot ceiling
/// (`gunbc.runner.runner_slot_desired` field `memory_high`, whose hand copy in this seed is deleted),
/// and the budget resolver
/// limits an environment request by the observed bound where one is readable. Conflating the two
/// would attach this defect to the wrong change and leave it unowned when that change lands.
///
/// NEXT-RUNG TRIGGER: carry the typed `HostBudgetResolution` into the real admission decision so the
/// unverified arm is refused where the model refuses it. Reconstructing verification by parsing the
/// rendered `label()` string is explicitly NOT the repair -- that would make a second authority for
/// a fact the type already holds, which is how this seam lost the distinction in the first place.
///
/// RUNG: *mitigatable*. The `.dag` authority states the correct rule and the Rust path does not
/// enforce it; nothing detects the divergence today.
pub fn read_host_budget_bytes() -> (Option<u64>, String) {
    let resolution = read_host_budget_resolution();
    (
        host_budget_resolution_bytes(resolution.clone())
            .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
        host_budget_resolution_label(resolution.clone()),
    )
}

/// leaf→root walk — the effective budget the OOM-killer enforces. `None` when unreadable
/// or no ancestor sets a numeric cap.
pub fn binding_cap_cgroup_dir() -> Option<PathBuf> {
    crate::v1_rt::host_budget_tightest_cgroup("memory.max").map(|(dir, _)| PathBuf::from(dir))
}

#[cfg(test)]
pub fn tightest_cgroup_dir_under(self_cg: &str, root: &Path, limit_file: &str) -> Option<PathBuf> {
    crate::v1_rt::host_budget_tightest_cgroup_under(self_cg, root, limit_file)
        .map(|(dir, _)| PathBuf::from(dir))
}

/// The process's own deepest (leaf) cgroup from `/proc/self/cgroup`.
pub fn leaf_cgroup_dir() -> Option<PathBuf> {
    let self_cg = std::fs::read_to_string("/proc/self/cgroup").ok()?;
    let rel = self_cg
        .lines()
        .find_map(|l| l.strip_prefix("0::"))
        .map(|p| p.trim().trim_start_matches('/').to_string())?;
    Some(Path::new("/sys/fs/cgroup").join(rel))
}

#[cfg(test)]
/// The cgroup-v1 memory controller's directory for this process: the `cgroup` mount whose super
/// options carry `memory` (proc_pid_mountinfo(5): field 4 is the mount's root within the
/// hierarchy, field 5 the mount point, then optional fields up to `-`, fstype, source, super
/// options), joined with the process's path on that hierarchy (`N:...memory...:path` in
/// `/proc/self/cgroup`) relative to the mount's root. `None` when no v1 memory hierarchy is
/// mounted, the process has no line on it, or its path is outside the mounted subtree — each of
/// which leaves the budget to the other sources or to `Unreadable`, never to a guess.
pub fn cgroup_v1_memory_dir(self_cg: &str, mountinfo: &str) -> Option<PathBuf> {
    crate::v1_rt::host_budget_cgroup_v1_memory_dir(self_cg, mountinfo).map(PathBuf::from)
}

// Retain the runtime's distinction between unlimited and unreadable through the budget join.
pub use crate::v1_rt::{
    host_budget_cgroup_v1_from_stat as cgroup_v1_hierarchical_limit_from_stat,
    host_budget_cgroup_v1_under as cgroup_v1_hierarchical_limit_under,
    host_budget_cgroup_v1_unlimited_bytes as cgroup_v1_unlimited_bytes,
    HostBudgetCgroupV1 as CgroupV1MemoryLimitValue,
};

pub fn cgroup_file_read(dir: &Path, name: &str) -> CgroupFileRead {
    match std::fs::read_to_string(dir.join(name)) {
        Ok(body) => CgroupFileBody {
            body: body.trim().to_string(),
        },
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => CgroupFileAbsent,
        Err(error) => CgroupFileIOFailed {
            kind: format!("{:?}", error.kind()),
            cause: error.to_string(),
        },
    }
}

pub fn read_cgroup_u64(dir: &Path, file: &str) -> Option<u64> {
    let read_one = |name: String| Rc::new(cgroup_file_read(dir, &name));
    let read = cgroup_read_count(
        read_one,
        dir.to_string_lossy().to_string(),
        file.to_string(),
    );
    match (*read).clone() {
        CgroupCountRead { value: v } => Some(v as u64),
        CgroupCountRefused { refusal: _ } => None,
    }
}

pub fn cgroup_file_or_absent(dir: &Path, file: &str) -> String {
    cgroup_limit_display(Rc::new(cgroup_file_read(dir, file)))
}

pub fn read_cgroup_memory(
    dir: &Path,
) -> Result<Rc<CgroupMemorySnapshot>, Rc<CgroupMemoryReadRefusal>> {
    let read_one = |name: String| Rc::new(cgroup_file_read(dir, &name));
    let read = cgroup_memory_snapshot(dir.to_string_lossy().to_string(), read_one.clone());
    match (*read).clone() {
        CgroupMemorySnapshotRead { snapshot: s } => Ok(s),
        CgroupMemorySnapshotRefused { refusal: r } => Err(r),
    }
}

pub fn read_cgroup_swap(dir: &Path) -> Result<Rc<CgroupSwapSnapshot>, Rc<CgroupMemoryReadRefusal>> {
    let read_one = |name: String| Rc::new(cgroup_file_read(dir, &name));
    let read = cgroup_swap_snapshot(dir.to_string_lossy().to_string(), read_one.clone());
    match (*read).clone() {
        CgroupSwapSnapshotRead { snapshot: s } => Ok(s),
        CgroupSwapSnapshotRefused { refusal: r } => Err(r),
    }
}

/// Total physical RAM in bytes from Darwin's `sysctl` MIB `hw.memsize`.
///
/// Authority: `dag/extdeps/darwin/sysctl.dag` (`HwMemsize`), cited to Apple's sysctl.3. Darwin's
/// answer to `/proc/meminfo` MemTotal, denominated in BYTES where meminfo's fields are kibibytes
/// — the detail a shared parser would get wrong by 1024x. Observed live on macOS 15:
/// 17179869184 (exactly 16 GiB).
///
/// Exists because the governor previously had NO source on Darwin and fell back to the most
/// permissive cap it could name; macOS's memory facts were never asked for.
pub fn darwin_physical_memory_bytes() -> Option<u64> {
    crate::v1_rt::host_budget_darwin_physical()
}

/// The bind request an executor may carry, read from `GUNBC_BIND_MEMORY_CGROUP_BYTES`.
///
/// DELIBERATELY NOT `GUNBC_MEMORY_BUDGET_BYTES`, and the separation is the point rather than
/// naming taste. That variable is a PLANNING request: it asks consumers to plan against a
/// smaller number and constrains no allocation (measured inert — halving it moved resident
/// memory by 0.05%), while remaining live as a refusal trigger. This one asks the KERNEL for a
/// limit, and once granted it is enforced against every allocation whether or not any consumer
/// consults it. One is a wish and the other is a wall; reading both from one variable would
/// make a run's boundedness depend on which reader looked.
///
/// Authority: `gunbc.host.memory_cgroup_binding` `CgroupBindRequest`.
pub const BIND_MEMORY_CGROUP_ENV: &str = "GUNBC_BIND_MEMORY_CGROUP_BYTES";

/// The cgroup this executor creates for itself when it binds. One fixed leaf under the tree
/// root, because a per-run name would leave a growing population of empty groups behind on a
/// reused runner and nothing in this repository would own deleting them.
pub const BIND_MEMORY_CGROUP_LEAF: &str = "gunbc.bound";

/// This process's own resident set in bytes, from `/proc/self/status` `VmRSS`.
///
/// Read for one question: whether the requested bound would be fatal the instant it is written.
/// A `memory.max` at or below what the process already holds kills the run before any later
/// admission arm could report the bound as too small, so "an undersized bound refuses loudly
/// later" is false at the bottom of the range unless this is checked first. Like
/// `machine_memory_total_bytes`, it never becomes anybody's budget.
pub fn self_resident_bytes() -> Option<u64> {
    let status = std::fs::read_to_string("/proc/self/status").ok()?;
    status.lines().find_map(|line| {
        let rest = line.strip_prefix("VmRSS:")?;
        let kib: u64 = rest.split_whitespace().next()?.parse().ok()?;
        kib.checked_mul(1024)
    })
}

/// `/proc/meminfo` MemTotal in bytes.
///
/// READ FOR ONE QUESTION ONLY and it is not a budget question: whether a requested bound could
/// bind at all. `resolve_host_budget` deleted its meminfo arms deliberately — a host-shared
/// reading standing in for a process-scoped bound is gunbc.design_argument::fail_closed's absorbing substitution, and it
/// is what got `main_wet` SIGKILLed with no diagnostic. Nothing here reverses that: this number
/// never becomes anybody's budget, and when it is absent the bind REFUSES rather than assuming
/// the request fits.
pub fn machine_memory_total_bytes() -> Option<u64> {
    let meminfo = std::fs::read_to_string("/proc/meminfo").ok()?;
    meminfo.lines().find_map(|line| {
        let rest = line.strip_prefix("MemTotal:")?;
        let kib: u64 = rest.split_whitespace().next()?.parse().ok()?;
        kib.checked_mul(1024)
    })
}

/// Whether the cgroup2 tree root lists the `memory` controller.
fn cgroup_memory_controller_available() -> bool {
    match cgroup_file_read(Path::new("/sys/fs/cgroup"), "cgroup.controllers") {
        CgroupFileBody { body } => body
            .split_whitespace()
            .any(|controller| controller == "memory"),
        CgroupFileAbsent => false,
        CgroupFileIOFailed { kind: _, cause: _ } => false,
    }
}

/// Whether this process may create the child group this bind would use, and whether THIS call is
/// what created it. Probed by performing the creation rather than by inspecting permission bits:
/// the question is whether the write succeeds, and anything short of performing it is a
/// prediction.
///
/// AN ALREADY-EXISTING LEAF IS NOT EVIDENCE OF ANYTHING, which is the correction this signature
/// carries (reported by tidy-swift-334 on #10465). The previous form mapped `AlreadyExists` to
/// `true`, so a run that created the leaf and then refused left residue that the NEXT run read
/// back as proof of its own writability — a prediction sourced from an earlier failure instead
/// of from permission bits, and blind to permissions revoked in between. Existence is therefore
/// reported as `created: false` and settles nothing; the only writability evidence this module
/// accepts is a write it performed, and the `memory.max` write that follows is the one that
/// decides.
fn cgroup_leaf_create(dir: &Path) -> Option<bool> {
    match std::fs::create_dir(dir) {
        Ok(()) => Some(true),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Some(false),
        Err(_) => None,
    }
}

/// Undo a leaf THIS call created. Only ever asked about a directory `cgroup_leaf_create` reported
/// creating, so a group that was already there — another run's, or an operator's — is never
/// removed by a refusal.
fn cgroup_leaf_remove_if_created(dir: &Path, created: bool) {
    if created {
        let _ = std::fs::remove_dir(dir);
    }
}

/// Create the bound, move this process into it, and return the executed decision.
///
/// THE ORDER IS THE SAFETY PROPERTY, AND IT IS STRONGER THAN THE FIRST REVISION CLAIMED. The
/// decision is taken first from an observation read through the ordinary budget path, so a
/// machine that already binds this process is never written to; NO ARM THAT REFUSES TOUCHES THE
/// CGROUP TREE AT ALL, and any failure after the first write unwinds the group this call
/// created, so a refusal leaves the tree exactly as it found it; and afterwards every consumer
/// still reads its budget through `read_host_budget_resolution` exactly as before. This
/// function supplies no number to anybody — a successful bind is invisible except as an
/// observation that now exists, which is what keeps `gunbc.host.host_budget_source` the single
/// authority for what the limit IS.
///
/// AND IT DOES NOT DISARM ANY REFUSAL. The stall verdict still watches this process's own major
/// faults and user-CPU share; the whole-corpus admission still compares the resulting budget
/// against measured demand. A bound that is too small refuses through those arms, loudly, which
/// is the correct ending — this function's job is to make a bound EXIST, never to make one fit.
///
/// Authority: `gunbc.host.memory_cgroup_binding`.
pub fn apply_memory_cgroup_bind() -> Rc<CgroupBindDecision> {
    // ABSENT AND UNREADABLE ARE DIFFERENT ANSWERS. The first revision read this through
    // `.ok().and_then(|s| s.trim().parse().ok())`, so an empty, nonnumeric or overflowing value
    // became `None` and `None` meant "not requested" — an operator who asked to be bounded, with
    // a malformed value, proceeded unbounded and was told nothing (review 5117628699).
    let request = match std::env::var(BIND_MEMORY_CGROUP_ENV) {
        Err(_) => None,
        Ok(raw) => Some(Rc::new(match raw.trim().parse::<u64>() {
            // A bound the authority's byte domain cannot denote is UNREADABLE, not wrapped:
            // `ByteSize` is a `Nat`, so `as i64` on a value above `Nat::MAX` would turn the
            // largest request ever made into the smallest bound ever written.
            Ok(bound) if bound <= i64::MAX as u64 => CgroupBindRequest::CgroupBindRequested {
                bound: crate::std_measure::byte_size(bound as i64),
            },
            _ => CgroupBindRequest::CgroupBindRequestUnreadable { raw },
        })),
    };
    if request.is_none() {
        return Rc::new(CgroupBindDecision::BindNotRequested);
    }
    let existing = match read_host_budget_resolution().as_ref() {
        HostBudgetResolution::HostBudgetResolved { observation, .. } => Some(observation.clone()),
        _ => None,
    };
    let controller = cgroup_memory_controller_available();

    // ASK THE DECISION WHAT IT WOULD ANSWER IF THE TREE WERE WRITABLE, BEFORE TOUCHING THE TREE.
    // Writability is the one input that cannot be read without performing a write; every other
    // input can refuse on its own. If the answer is already not `Applicable` it does not depend
    // on writability, so no probe happens and the tree is left untouched.
    let hypothetical = cgroup_bind_decision(
        request,
        existing,
        machine_memory_total_bytes().map(|bytes| crate::std_measure::byte_size(bytes as i64)),
        self_resident_bytes().map(|bytes| crate::std_measure::byte_size(bytes as i64)),
        controller,
        true,
    );
    let CgroupBindDecision::BindApplicable { bound } = hypothetical.as_ref() else {
        return hypothetical;
    };
    let bound = crate::std_measure::byte_size_count(bound) as u64;

    // ONLY NOW IS THE TREE TOUCHED, and every failure from here unwinds what this call created.
    // A REFUSAL LEAVES THE TREE EXACTLY AS IT FOUND IT.
    let leaf = Path::new("/sys/fs/cgroup").join(BIND_MEMORY_CGROUP_LEAF);
    let Some(created) = cgroup_leaf_create(&leaf) else {
        return Rc::new(CgroupBindDecision::BindRefused {
            cause: CgroupBindRefusalCause::CgroupTreeNotWritable,
        });
    };

    // THE `+memory` ERROR IS DISCARDED DELIBERATELY AND THE REASON IS THE WHOLE POINT: this write
    // fails with EBUSY when the controller is ALREADY enabled on the subtree, which is a success
    // condition wearing an error's clothes, and it can fail for permissions, which is not. The
    // two are not distinguishable from the error alone — so nothing is CONCLUDED from this call
    // in either direction. What decides is the read-back below: the controller is enabled if and
    // only if `memory.max` accepts the value and reports it back.
    let _ = std::fs::write("/sys/fs/cgroup/cgroup.subtree_control", "+memory");

    // A FAILED WRITE IS A REFUSAL, NOT A DEGRADED SUCCESS, AND SUCCESS IS PROVEN RATHER THAN
    // ASSUMED (review 5117628699). Every arm below leaves the process exactly as unbounded as it
    // was, so reporting anything but a refusal would be the escape hatch this module closes.
    if std::fs::write(leaf.join("memory.max"), bound.to_string()).is_err() {
        cgroup_leaf_remove_if_created(&leaf, created);
        return Rc::new(CgroupBindDecision::BindRefused {
            cause: CgroupBindRefusalCause::CgroupTreeNotWritable,
        });
    }
    // READ THE LIMIT BACK. A write that returned Ok is not proof the kernel took the value: the
    // claim being published is that this process now runs under `bound`, and only the file says
    // so.
    if read_cgroup_u64(&leaf, "memory.max") != Some(bound) {
        cgroup_leaf_remove_if_created(&leaf, created);
        return Rc::new(CgroupBindDecision::BindRefused {
            cause: CgroupBindRefusalCause::CgroupTreeNotWritable,
        });
    }
    if std::fs::write(leaf.join("cgroup.procs"), std::process::id().to_string()).is_err() {
        cgroup_leaf_remove_if_created(&leaf, created);
        return Rc::new(CgroupBindDecision::BindRefused {
            cause: CgroupBindRefusalCause::CgroupTreeNotWritable,
        });
    }
    // AND PROVE MEMBERSHIP, for the same reason: a limit this process is not IN bounds nothing.
    // `binding_cap_cgroup_dir` walks `/proc/self/cgroup` leaf-to-root, so it answers about this
    // process rather than about the file that was written.
    if binding_cap_cgroup_dir().is_none() {
        cgroup_leaf_remove_if_created(&leaf, created);
        return Rc::new(CgroupBindDecision::BindRefused {
            cause: CgroupBindRefusalCause::CgroupTreeNotWritable,
        });
    }
    Rc::new(CgroupBindDecision::BindApplicable {
        bound: crate::std_measure::byte_size(bound as i64),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The SOURCE a resolved budget observed, taken through the authority's own accessor on its
    /// observation type. Tests ask a source the questions the authority answers about sources
    /// (`host_budget_source_is_degraded`); the arm with no source has none to hand back, which is
    /// why this panics instead of answering.
    fn resolved_source(resolution: &Rc<HostBudgetResolution>) -> Rc<HostBudgetSource> {
        match resolution.as_ref() {
            HostBudgetResolution::HostBudgetResolved { observation, .. } => observation.source(),
            other => panic!("expected a resolved budget, got {other:?}"),
        }
    }

    /// THE DISCRIMINATING RED for the 2026-08-30 BuildBuddy SIGKILL: every observation absent
    /// — what that runner presents, `/proc/self/cgroup` reading `0::/` with no `memory.max` or
    /// `memory.high` anywhere under `/sys/fs/cgroup` — must refuse and carry NO number. Before
    /// this change the same observations produced a budget: MemAvailable (a host reading)
    /// capped at the fleet's declared slot line (a declaration about different machines).
    ///
    /// The refusal must name what was unreadable and explain that the env var can only narrow
    /// an observation — since a stop that does not say how to restart cannot be
    /// analyzed.
    #[test]
    #[allow(non_snake_case)]
    fn RED_no_readable_bound_refuses_and_carries_no_number() {
        let refused = resolve_host_budget(None, None, None, None, None);
        assert!(matches!(
            refused.as_ref(),
            HostBudgetResolution::HostBudgetUnreadable { .. }
        ));
        assert_eq!(
            host_budget_resolution_bytes(refused.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            None
        );
        let label = host_budget_resolution_label(refused.clone());
        assert!(label.contains("memory.high"), "{label}");
        assert!(label.contains("memory.max"), "{label}");
        assert!(label.contains("GUNBC_MEMORY_BUDGET_BYTES"), "{label}");
    }

    #[test]
    fn a_buildbuddy_run_id_classifies_unreadable_as_externally_bounded_with_no_bytes() {
        let refused = resolve_host_budget(None, None, None, None, None);
        let classified = host_budget_with_external_executor(
            refused,
            Some("bb77f2ae-888b-4f04-9bef-6dab045b1548".to_string()),
        );
        assert!(matches!(
            classified.as_ref(),
            HostBudgetResolution::HostBudgetExternallyBounded { run_id }
                if run_id == "bb77f2ae-888b-4f04-9bef-6dab045b1548"
        ));
        assert_eq!(
            host_budget_resolution_bytes(classified.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            None
        );
        assert_eq!(
            host_budget_resolution_label(classified.clone()),
            "ExternallyBoundedExecutor:bb77f2ae-888b-4f04-9bef-6dab045b1548"
        );
        let still = host_budget_with_external_executor(
            resolve_host_budget(None, None, None, None, None),
            None,
        );
        assert!(matches!(
            still.as_ref(),
            HostBudgetResolution::HostBudgetUnreadable { .. }
        ));
        let observed = resolve_host_budget(
            None,
            None,
            Some(("/sys/fs/cgroup/runner.slice".to_string(), 9_663_676_416)),
            None,
            None,
        );
        let unchanged = host_budget_with_external_executor(observed, Some("bb-id".to_string()));
        assert_eq!(
            host_budget_resolution_bytes(unchanged.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(9_663_676_416)
        );
    }

    /// THE POSITIVE CONTROLS, without which the RED above is satisfied by a resolver refusing
    /// everything. Observed lines are admitted at the tightest applicable value; an operator
    /// request can narrow that value but cannot widen it or establish one by itself.
    #[test]
    fn a_readable_bound_is_admitted_at_its_own_value_and_source() {
        let env = resolve_host_budget(Some(10_737_418_240), None, None, None, None);
        assert!(matches!(
            env.as_ref(),
            HostBudgetResolution::HostBudgetDeclaredUnverified { .. }
        ));
        // The request remains usable by planning consumers (cache entry count and
        // concurrency); the variant prevents any consumer from calling it observed or enforced.
        assert_eq!(
            host_budget_resolution_bytes(env.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(10_737_418_240)
        );

        let high = resolve_host_budget(
            None,
            Some(("/sys/fs/cgroup/runner.slice".to_string(), 8_589_934_592)),
            Some(("/sys/fs/cgroup/runner.slice".to_string(), 9_663_676_416)),
            None,
            None,
        );
        assert_eq!(
            host_budget_resolution_bytes(high.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(8_589_934_592)
        );
        assert!(!host_budget_source_is_degraded(resolved_source(&high)));
        assert!(host_budget_resolution_label(high.clone()).contains("memory.high"));

        let max = resolve_host_budget(
            None,
            None,
            Some(("/sys/fs/cgroup/runner.slice".to_string(), 9_663_676_416)),
            None,
            None,
        );
        assert_eq!(
            host_budget_resolution_bytes(max.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(9_663_676_416)
        );
        assert!(host_budget_resolution_label(max.clone()).contains("memory.max"));

        // A declaration cannot widen an observed throttle.
        let both = resolve_host_budget(
            Some(10_737_418_240),
            Some(("/sys/fs/cgroup/runner.slice".to_string(), 8_589_934_592)),
            None,
            None,
            None,
        );
        assert_eq!(
            host_budget_resolution_bytes(both.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(8_589_934_592)
        );

        // It can request a narrower planning ceiling once an observed limit verifies the
        // process is actually bounded.
        let narrowed = resolve_host_budget(
            Some(5_368_709_120),
            Some(("/sys/fs/cgroup/runner.slice".to_string(), 8_589_934_592)),
            None,
            None,
            None,
        );
        assert_eq!(
            host_budget_resolution_bytes(narrowed.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(5_368_709_120)
        );
    }

    /// Darwin's physical-memory read stays a source and stays DEGRADED, and it is the only
    /// arm that is both. It is reachable only where the Darwin probe answers,
    /// i.e. only on a kernel with no cgroups — so a host-shared reading can serve as the
    /// budget exactly where no private bound could have been expressed, and nowhere else.
    #[test]
    fn darwin_physical_memory_is_a_degraded_source_and_the_only_one() {
        let darwin = resolve_host_budget(None, None, None, None, Some(17_179_869_184));
        assert_eq!(
            host_budget_resolution_bytes(darwin.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(17_179_869_184)
        );
        assert!(host_budget_source_is_degraded(resolved_source(&darwin)));
        assert_eq!(
            host_budget_resolution_label(darwin.clone()),
            "sysctl hw.memsize"
        );
        assert!(!host_budget_source_bounds_this_process(Rc::new(
            HostBudgetSource::BudgetSourceDarwinPhysicalMemory,
        )));
        for bounding in [HostBudgetSource::BudgetSourceCgroupMemoryMax {
            cgroup_dir: "/sys/fs/cgroup".to_string(),
        }] {
            assert!(
                host_budget_source_bounds_this_process(Rc::new(bounding.clone())),
                "{bounding:?}"
            );
            assert!(
                !host_budget_source_is_degraded(Rc::new(bounding.clone())),
                "{bounding:?}"
            );
        }
        let high = HostBudgetSource::BudgetSourceCgroupMemoryHigh {
            cgroup_dir: "/sys/fs/cgroup".to_string(),
        };
        assert!(!host_budget_source_bounds_this_process(Rc::new(
            high.clone()
        )));
        assert!(!host_budget_source_is_degraded(Rc::new(high.clone())));
    }

    /// A cgroup-v1 hybrid host as Docker-on-v1 presents it: the unified mount carries no memory
    /// files, and the memory controller is its own `cgroup` mount rooted at the container's
    /// cgroup. Written under a fixture root so the real locate-read-parse route runs.
    fn cgroup_v1_fixture(stat: &str) -> (std::path::PathBuf, &'static str, &'static str) {
        let root = std::env::temp_dir().join(format!(
            "gunbc-cgv1-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        let mem = root.join("sys/fs/cgroup/memory");
        std::fs::create_dir_all(&mem).unwrap();
        std::fs::create_dir_all(root.join("sys/fs/cgroup/unified/docker/abc")).unwrap();
        std::fs::write(mem.join("memory.stat"), stat).unwrap();
        std::fs::write(mem.join("memory.limit_in_bytes"), "9223372036854771712\n").unwrap();
        let self_cg = "12:pids:/docker/abc\n4:memory:/docker/abc\n1:name=systemd:/docker/abc\n0::/docker/abc\n";
        let mountinfo = "1 0 0:50 / / rw - overlay overlay rw\n\
             30 1 0:26 /docker/abc /sys/fs/cgroup/unified rw - cgroup2 cgroup2 rw\n\
             34 1 0:30 /docker/abc /sys/fs/cgroup/memory rw,nosuid - cgroup cgroup rw,memory\n";
        (root, self_cg, mountinfo)
    }

    /// THE DISCRIMINATING RED for the census run on a cgroup-v1 host: the v2-only reader finds no
    /// bound in this hierarchy and the resolution refuses `HostBudgetUnreadable` (what the seed
    /// answered before the v1 arm existed); the v1 reader, over the SAME fixture, reads the
    /// kernel's hierarchical limit and the resolution is an enforced bound at that value.
    #[test]
    #[allow(non_snake_case)]
    fn RED_cgroup_v1_hierarchy_refuses_without_the_v1_reader_and_resolves_with_it() {
        let (root, self_cg, mountinfo) =
            cgroup_v1_fixture("cache 4096\nrss 8192\nhierarchical_memory_limit 2147483648\n");
        let unified = root.join("sys/fs/cgroup/unified");
        let v2_high = tightest_cgroup_dir_under(self_cg, &unified, "memory.high");
        let v2_max = tightest_cgroup_dir_under(self_cg, &unified, "memory.max");
        assert_eq!((v2_high.as_ref(), v2_max.as_ref()), (None, None));
        let before = resolve_host_budget(None, None, None, None, None);
        assert!(matches!(
            before.as_ref(),
            HostBudgetResolution::HostBudgetUnreadable { .. }
        ));

        let v1 = cgroup_v1_hierarchical_limit_under(&root, self_cg, mountinfo, 4096);
        let after = resolve_host_budget(None, None, None, v1, None);
        let _ = std::fs::remove_dir_all(&root);
        assert_eq!(
            host_budget_resolution_bytes(after.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(2_147_483_648)
        );
        match after.as_ref() {
            HostBudgetResolution::HostBudgetResolved { observation, .. } => {
                let source = observation.source();
                assert!(host_budget_source_bounds_this_process(source.clone()));
                assert!(!host_budget_source_is_degraded(source.clone()));
                assert!(
                    host_budget_source_label(source.clone()).contains("hierarchical_memory_limit"),
                    "{}",
                    host_budget_source_label(source.clone())
                );
                assert!(
                    host_budget_source_label(source.clone()).contains("sys/fs/cgroup/memory"),
                    "{}",
                    host_budget_source_label(source.clone())
                );
            }
            other => panic!("v1 hierarchy must resolve: {other:?}"),
        }
    }

    /// An unlimited v1 hierarchy is NOT a bound: the sentinel (derived from the page size) reads
    /// as no limit, so the resolution still refuses rather than admitting against 8 EiB.
    #[test]
    fn cgroup_v1_unlimited_sentinel_is_no_bound() {
        let (root, self_cg, mountinfo) =
            cgroup_v1_fixture("hierarchical_memory_limit 9223372036854771712\n");
        let v1 = cgroup_v1_hierarchical_limit_under(&root, self_cg, mountinfo, 4096);
        let _ = std::fs::remove_dir_all(&root);
        assert!(
            matches!(&v1, Some((_, CgroupV1MemoryLimitValue::Unlimited))),
            "the kernel sentinel must be classified as unlimited"
        );
        assert!(matches!(
            resolve_host_budget(None, None, None, v1, None).as_ref(),
            HostBudgetResolution::HostBudgetUnreadable { .. }
        ));
        assert_eq!(cgroup_v1_unlimited_bytes(4096), 9_223_372_036_854_771_712);
        assert_eq!(cgroup_v1_unlimited_bytes(65536), 9_223_372_036_854_710_272);
        assert!(matches!(
            cgroup_v1_hierarchical_limit_from_stat(
                "hierarchical_memory_limit 9223372036854644736",
                65536
            ),
            CgroupV1MemoryLimitValue::Limited(9_223_372_036_854_644_736)
        ));
    }

    /// THE RED for the collapse review 74325 found: a malformed or missing v1 limit is NOT "no
    /// limit". It refuses even when a looser v2 reading is available, because the unread v1
    /// limit may be the tighter one.
    #[test]
    #[allow(non_snake_case)]
    fn RED_a_malformed_v1_limit_refuses_rather_than_reading_as_unlimited() {
        for stat in [
            "rss 1\n",
            "hierarchical_memory_limit -1",
            "hierarchical_memory_limit x",
        ] {
            let v = cgroup_v1_hierarchical_limit_from_stat(stat, 4096);
            assert!(
                matches!(v, CgroupV1MemoryLimitValue::Unparseable(_)),
                "expected an unparseable limit for {stat:?}"
            );
            let r = resolve_host_budget(
                None,
                None,
                Some(("/sys/fs/cgroup/runner.slice".to_string(), 8_589_934_592)),
                Some(("/sys/fs/cgroup/memory".to_string(), v)),
                None,
            );
            assert!(
                matches!(
                    r.as_ref(),
                    HostBudgetResolution::HostBudgetUnreadable { .. }
                ),
                "{stat}: {r:?}"
            );
            assert!(
                host_budget_resolution_label(r.clone()).contains("hierarchical_memory_limit"),
                "{}",
                host_budget_resolution_label(r.clone())
            );
        }
    }

    /// THE v2 CONTROL: a unified-only host still resolves through memory.max, and the v1 reader
    /// finds no v1 memory hierarchy there — so the new arm neither shadows nor invents a bound.
    #[test]
    fn cgroup_v2_host_resolves_through_memory_max_and_has_no_v1_reading() {
        let root = std::env::temp_dir().join(format!("gunbc-cgv2-{}", std::process::id()));
        let leaf = root.join("runner.slice/job");
        std::fs::create_dir_all(&leaf).unwrap();
        std::fs::write(root.join("runner.slice/memory.max"), "8589934592\n").unwrap();
        std::fs::write(leaf.join("memory.max"), "max\n").unwrap();
        let self_cg = "0::/runner.slice/job\n";
        let mountinfo = "30 1 0:26 / /sys/fs/cgroup rw - cgroup2 cgroup2 rw\n";
        let max_dir = tightest_cgroup_dir_under(self_cg, &root, "memory.max").unwrap();
        let max =
            read_cgroup_u64(&max_dir, "memory.max").map(|v| (max_dir.display().to_string(), v));
        assert_eq!(cgroup_v1_memory_dir(self_cg, mountinfo), None);
        let _ = std::fs::remove_dir_all(&root);
        let r = resolve_host_budget(None, None, max, None, None);
        assert_eq!(
            host_budget_resolution_bytes(r.clone())
                .map(|bytes| crate::std_measure::byte_size_count(bytes) as u64),
            Some(8_589_934_592)
        );
        assert!(
            host_budget_resolution_label(r.clone()).contains("memory.max"),
            "{}",
            host_budget_resolution_label(r.clone())
        );
    }

    /// The v1 mount must contain the process's path: a path outside the mounted subtree is not
    /// readable from here and must not be joined onto the mount point as if it were.
    #[test]
    fn cgroup_v1_path_outside_the_mounted_subtree_is_no_reading() {
        let mountinfo =
            "34 1 0:30 /docker/abc /sys/fs/cgroup/memory rw - cgroup cgroup rw,memory\n";
        assert_eq!(
            cgroup_v1_memory_dir("4:memory:/docker/abcdef\n", mountinfo),
            None
        );
        assert_eq!(cgroup_v1_memory_dir("4:memory:/other\n", mountinfo), None);
        assert_eq!(
            cgroup_v1_memory_dir("4:memory:/docker/abc/inner\n", mountinfo),
            Some(std::path::PathBuf::from("/sys/fs/cgroup/memory/inner"))
        );
    }

    /// No arm reports a `/proc` path it did not read. The fabricated-provenance bug this
    /// mirrors (`(None, "/proc/meminfo MemTotal")` on a machine with no `/proc`) is now
    /// unwritable rather than merely absent: the label is a total match on the discriminant,
    /// and no discriminant names meminfo.
    #[test]
    fn no_source_label_names_a_file_the_resolver_did_not_read() {
        for source in [
            HostBudgetSource::BudgetSourceCgroupMemoryHigh {
                cgroup_dir: "/sys/fs/cgroup".to_string(),
            },
            HostBudgetSource::BudgetSourceCgroupMemoryMax {
                cgroup_dir: "/sys/fs/cgroup".to_string(),
            },
            HostBudgetSource::BudgetSourceCgroupV1HierarchicalMemoryLimit {
                cgroup_dir: "/sys/fs/cgroup/memory".to_string(),
            },
            HostBudgetSource::BudgetSourceDarwinPhysicalMemory,
        ] {
            assert!(
                !host_budget_source_label(Rc::new(source.clone())).contains("/proc/meminfo"),
                "{source:?}"
            );
        }
        assert!(
            !host_budget_resolution_label(resolve_host_budget(None, None, None, None, None,))
                .contains("/proc/meminfo")
        );
    }

    /// THE COMMITTED PROJECTION, read as the compile reads it. Pinning the tests to the generated
    /// file rather than to a retyped figure is what keeps the seed joined to the row: a re-measure
    /// moves the row, regen moves the file, and these tests follow without an edit.
    const PUBLIC_DEMAND_PROJECTION: &str =
        include_str!("../../../../tools/whole_corpus_compile_measured_root_demands.json");

    fn public_root() -> WholeCorpusCompileRootIdentity {
        WholeCorpusCompileRootIdentity {
            repository: "gunbc".to_string(),
            primary_root: "dag".to_string(),
            dependency_pools: vec!["src/v2".to_string()],
        }
    }

    fn public_read() -> WholeCorpusCompileDemandsRead {
        parse_whole_corpus_compile_demand_projection(
            "tools/whole_corpus_compile_measured_root_demands.json",
            PUBLIC_DEMAND_PROJECTION,
        )
    }

    fn public_peak() -> u64 {
        match public_read() {
            WholeCorpusCompileDemandsRead::Read { rows, .. } => {
                rows.iter()
                    .find(|r| r.root == public_root())
                    .expect("the committed projection carries the public root's row")
                    .budget_bytes
            }
            other => panic!("committed projection must read: {other:?}"),
        }
    }

    fn admit(
        budget: Option<u64>,
        root: &WholeCorpusCompileRootIdentity,
    ) -> WholeCorpusCompileAdmission {
        whole_corpus_compile_admission(&cgroup_budget(budget), root, &public_read())
    }

    /// A budget observed on a cgroup memory.high line, or unreadable when absent.
    fn cgroup_budget(bytes: Option<u64>) -> Rc<HostBudgetResolution> {
        resolve_host_budget(
            None,
            bytes.map(|b| ("/sys/fs/cgroup/runner.slice".to_string(), b)),
            None,
            None,
            None,
        )
    }

    /// The SIGKILLed run's budget and the CI runner slot's `memory.high` are both refused below the
    /// public root's measured peak; twins of the `.dag` witness arms of the same names.
    #[test]
    fn whole_corpus_compile_refuses_the_budget_that_was_sigkilled_and_refuses_the_ci_runner() {
        let doomed = whole_corpus_compile_admission(
            &cgroup_budget(Some(5_269_094_400)),
            &public_root(),
            &public_read(),
        );
        assert!(matches!(
            doomed,
            WholeCorpusCompileAdmission::RefusedBudgetBelowDeclaredDemand { .. }
        ));
        let msg = whole_corpus_compile_refusal_diagnostic(&doomed).expect("refusal must diagnose");
        assert!(msg.contains("WholeCorpusCompileBudgetBelowDeclaredDemand"));
        assert!(msg.contains("cgroup memory.high (/sys/fs/cgroup/runner.slice)"));
        assert!(msg.contains("--entry"));
        // THE OLD EFFECTIVE SLOT STILL REFUSES, AND THIS IS THE CONTROL THAT MUST SURVIVE THE
        // 2026-09-12 SIZING CHANGE. 16106127360 is what every runner slot in the fleet actually
        // carries today; it sits below the measured demand and is refused, which is the property
        // this test was written for and the one a desired-row edit must not quietly retire.
        let old_effective_slot = admit(Some(16_106_127_360), &public_root());
        assert!(matches!(
            old_effective_slot,
            WholeCorpusCompileAdmission::RefusedBudgetBelowDeclaredDemand { .. }
        ));
        assert!(whole_corpus_compile_refusal_diagnostic(&old_effective_slot).is_some());
    }

    /// Positive control and its one-byte-below red, at the public root's own row.
    #[test]
    fn whole_corpus_compile_admission_is_tight_at_the_measured_demand() {
        let peak = public_peak();
        assert!(
            whole_corpus_compile_refusal_diagnostic(&admit(Some(peak), &public_root())).is_none()
        );
        assert!(matches!(
            admit(Some(peak - 1), &public_root()),
            WholeCorpusCompileAdmission::RefusedBudgetBelowDeclaredDemand { required_bytes, .. }
                if required_bytes == peak
        ));
    }

    /// A root with no row refuses at a budget four times the public peak, naming the recipe —
    /// never admitted on the public root's number. The same budget admits the public root.
    #[test]
    fn whole_corpus_compile_no_budget_root_refuses_naming_the_recipe() {
        let ample = Some(public_peak() * 4);
        assert!(matches!(
            admit(ample, &public_root()),
            WholeCorpusCompileAdmission::Admitted { .. }
        ));
        for root in [
            WholeCorpusCompileRootIdentity {
                dependency_pools: vec![],
                ..public_root()
            },
            WholeCorpusCompileRootIdentity {
                dependency_pools: vec!["src/v2".to_string(), "extdeps".to_string()],
                ..public_root()
            },
            WholeCorpusCompileRootIdentity {
                primary_root: "src/v2".to_string(),
                dependency_pools: vec!["dag".to_string()],
                ..public_root()
            },
        ] {
            let refused = admit(ample, &root);
            assert!(
                matches!(
                    &refused,
                    WholeCorpusCompileAdmission::RefusedNoBudgetForRoot {
                        cause: WholeCorpusCompileUnmeasuredCause::NoRowForRoot { .. },
                        ..
                    }
                ),
                "{root:?}: {refused:?}"
            );
            let msg =
                whole_corpus_compile_refusal_diagnostic(&refused).expect("refusal must diagnose");
            assert!(msg.contains("WholeCorpusCompileNoBudgetForRoot"));
            assert!(msg.contains("BudgetDeclaredForRoot"), "{msg}");
            assert!(!msg.contains("measure-root-demand"), "{msg}");
        }
    }

    /// The public projection handed to another repository's compile of the SAME root spelling is
    /// refused as another repository's projection — the defect re-entered through the location.
    #[test]
    fn whole_corpus_compile_another_repositorys_projection_refuses() {
        let private_spelling = WholeCorpusCompileRootIdentity {
            repository: "gunbc-private".to_string(),
            ..public_root()
        };
        let refused = admit(Some(public_peak() * 4), &private_spelling);
        // One entry per projected row, as the model's `whole_corpus_compile_demand_repositories`
        // yields, so the assertion is the witness twin `refuses_as_another_repository`: non-empty
        // and every entry the public repository -- not a count of today's rows.
        assert!(
            matches!(
                &refused,
                WholeCorpusCompileAdmission::RefusedDemandsForAnotherRepository { projected_repositories, .. }
                    if !projected_repositories.is_empty()
                        && projected_repositories.iter().all(|r| r == "gunbc")
            ),
            "{refused:?}"
        );
        assert!(whole_corpus_compile_refusal_diagnostic(&refused)
            .expect("refusal must diagnose")
            .contains("WholeCorpusCompileDemandsForAnotherRepository"));
    }

    /// No declared location, an unreadable one, and malformed or wrong-schema bytes each refuse as
    /// unmeasured with their own cause, before the budget is consulted.
    #[test]
    fn whole_corpus_compile_undeclared_or_unreadable_projection_refuses() {
        let ample = Some(public_peak() * 4);
        let root = public_root();
        assert!(matches!(
            whole_corpus_compile_admission(
                &cgroup_budget(ample),
                &root,
                &read_whole_corpus_compile_demands(None)
            ),
            WholeCorpusCompileAdmission::RefusedNoBudgetForRoot {
                cause: WholeCorpusCompileUnmeasuredCause::NoDemandsProjectionDeclared,
                ..
            }
        ));
        let missing = read_whole_corpus_compile_demands(Some("/nonexistent/demands.json"));
        assert!(matches!(
            whole_corpus_compile_admission(&cgroup_budget(ample), &root, &missing),
            WholeCorpusCompileAdmission::RefusedNoBudgetForRoot {
                cause: WholeCorpusCompileUnmeasuredCause::DemandsProjectionNotRead { .. },
                ..
            }
        ));
        for bad in [
            "not json",
            r#"{"schema":"other/1","rows":[]}"#,
            r#"{"schema":"gunbc.whole_corpus_compile_demand_projection/1","rows":[{"repository":"gunbc"}]}"#,
        ] {
            assert!(
                matches!(
                    parse_whole_corpus_compile_demand_projection("x", bad),
                    WholeCorpusCompileDemandsRead::Unreadable { .. }
                ),
                "{bad}"
            );
        }
        // A budget that cannot be read does not rescue a root with no row: the row is asked first.
        assert!(matches!(
            whole_corpus_compile_admission(
                &cgroup_budget(None),
                &WholeCorpusCompileRootIdentity {
                    repository: "gunbc".into(),
                    primary_root: "x".into(),
                    dependency_pools: vec![]
                },
                &public_read()
            ),
            WholeCorpusCompileAdmission::RefusedNoBudgetForRoot { .. }
        ));
    }

    /// A DECLARED budget at four times the public peak refuses a measured root exactly as an
    /// unreadable one does. Before this change the seed took `(Option<u64>, label)` and admitted it.
    #[test]
    fn whole_corpus_compile_declared_budget_refuses_as_the_model_does() {
        let declared = resolve_host_budget(Some(public_peak() * 4), None, None, None, None);
        assert!(matches!(
            declared.as_ref(),
            HostBudgetResolution::HostBudgetDeclaredUnverified { .. }
        ));
        assert!(matches!(
            whole_corpus_compile_admission(&declared, &public_root(), &public_read()),
            WholeCorpusCompileAdmission::RefusedBudgetUnreadable { .. }
        ));
    }

    /// THE DISCRIMINATING RED for the 2026-08-30 default-VM treadmill: a window shaped like
    /// the measured specimen — two minutes of wall spent almost entirely refaulting — must
    /// refuse with the typed class name, the observed rate against the declared line, the
    /// counter it was read from, and the remedy. Before this change no arm existed: the
    /// budget was readable and admitted, and the run held for hours with no diagnostic.
    #[test]
    #[allow(non_snake_case)]
    fn RED_a_treadmill_window_refuses_and_names_the_pressure() {
        let verdict = memory_stall_verdict(MemoryStallObservation {
            window_wall_ms: 120_000,
            major_faults_in_window: 120_000,
            self_user_cpu_ms_in_window: 4_800,
            cache_evictions_in_window: 4_213,
            cache_readmissions_in_window: 388,
        });
        assert!(matches!(
            verdict,
            MemoryStallVerdict::StallRefusedPageThrash {
                major_faults_per_minute: 60_000,
                self_cpu_share_basis_points: 400,
                ..
            }
        ));
        let text = memory_stall_refusal_pressure_text(&verdict);
        assert!(text.contains("MemoryStallRefusedPageThrash"), "{text}");
        assert!(text.contains("/proc/self/stat"), "{text}");
        assert!(text.contains("--entry"), "{text}");
        assert!(text.contains("readmissions 388"), "{text}");
    }

    /// The measured specimen the rate-only form of this verdict wrongly refused on its own
    /// first CI execution (run 33319823294, required-witnesses-floor): 163296 major faults
    /// over 788140 ms — 12431/minute, over the rate line — during one 13-minute CPU-bound
    /// typecheck under srv3's memory.high reclaim throttle, a configuration that completes
    /// green on main daily. It must ADMIT, or the floor's own slow phases red every
    /// crowded runner.
    #[test]
    fn the_ci_runner_progressing_under_pressure_specimen_is_admitted() {
        let verdict = memory_stall_verdict(MemoryStallObservation {
            window_wall_ms: 788_140,
            major_faults_in_window: 163_296,
            self_user_cpu_ms_in_window: 552_000,
            cache_evictions_in_window: 0,
            cache_readmissions_in_window: 0,
        });
        assert_eq!(
            verdict,
            MemoryStallVerdict::ProgressUnderMemoryAdmissible {
                major_faults_per_minute: 12_431,
                self_cpu_share_basis_points: 7003,
            }
        );
    }

    /// THE POSITIVE CONTROLS, without which the RED is satisfied by a verdict that refuses
    /// everything — and the acceptance distinction itself: a slow-but-progressing resolve
    /// (an hour of wall, fault counter flat) and a thrashing one are different states, and
    /// no amount of elapsed time alone may refuse. A burst below the minimum window is an
    /// OPEN window, not a verdict in either direction; the line is tight at the declared
    /// rate (at the line admits, one more refuses); non-refusing arms carry no pressure
    /// prose.
    #[test]
    fn a_slow_but_progressing_resolve_is_admitted_however_long_it_runs() {
        let slow = memory_stall_verdict(MemoryStallObservation {
            window_wall_ms: 3_600_000,
            major_faults_in_window: 60,
            self_user_cpu_ms_in_window: 3_200_000,
            cache_evictions_in_window: 0,
            cache_readmissions_in_window: 0,
        });
        assert_eq!(
            slow,
            MemoryStallVerdict::ProgressUnderMemoryAdmissible {
                major_faults_per_minute: 1,
                self_cpu_share_basis_points: 8888,
            }
        );
        assert_eq!(memory_stall_refusal_pressure_text(&slow), "");

        let burst = memory_stall_verdict(MemoryStallObservation {
            window_wall_ms: policy::stall_minimum_wall_ms() as u64 - 1,
            major_faults_in_window: 1_000_000,
            self_user_cpu_ms_in_window: 0,
            cache_evictions_in_window: 0,
            cache_readmissions_in_window: 0,
        });
        assert!(matches!(burst, MemoryStallVerdict::StallWindowOpen { .. }));
        assert_eq!(memory_stall_refusal_pressure_text(&burst), "");
    }

    /// Tight at BOTH declared lines: with CPU share pinned to zero, a fault count at the
    /// rate line admits and one more refuses; with the rate pinned far over its line, a
    /// CPU share at the floor admits and one point under refuses.
    #[test]
    fn the_refusal_is_tight_at_both_declared_lines() {
        let at_rate_line = memory_stall_verdict(MemoryStallObservation {
            window_wall_ms: 60_000,
            major_faults_in_window: policy::stall_faults_per_minute() as u64,
            self_user_cpu_ms_in_window: 0,
            cache_evictions_in_window: 0,
            cache_readmissions_in_window: 0,
        });
        assert!(matches!(
            at_rate_line,
            MemoryStallVerdict::ProgressUnderMemoryAdmissible { .. }
        ));
        let over_rate_line = memory_stall_verdict(MemoryStallObservation {
            window_wall_ms: 60_000,
            major_faults_in_window: policy::stall_faults_per_minute() as u64 + 1,
            self_user_cpu_ms_in_window: 0,
            cache_evictions_in_window: 0,
            cache_readmissions_in_window: 0,
        });
        assert!(matches!(
            over_rate_line,
            MemoryStallVerdict::StallRefusedPageThrash { .. }
        ));
        let at_cpu_floor = memory_stall_verdict(MemoryStallObservation {
            window_wall_ms: 100_000,
            major_faults_in_window: 100_000,
            self_user_cpu_ms_in_window: policy::stall_cpu_floor_basis_points() as u64 * 10,
            cache_evictions_in_window: 0,
            cache_readmissions_in_window: 0,
        });
        assert!(matches!(
            at_cpu_floor,
            MemoryStallVerdict::ProgressUnderMemoryAdmissible { .. }
        ));
        let under_cpu_floor = memory_stall_verdict(MemoryStallObservation {
            window_wall_ms: 100_000,
            major_faults_in_window: 100_000,
            self_user_cpu_ms_in_window: policy::stall_cpu_floor_basis_points() as u64 * 10 - 10,
            cache_evictions_in_window: 0,
            cache_readmissions_in_window: 0,
        });
        assert!(matches!(
            under_cpu_floor,
            MemoryStallVerdict::StallRefusedPageThrash { .. }
        ));
    }

    /// A measured root whose budget is unreadable refuses rather than admitting against the widest
    /// cap available.
    #[test]
    fn whole_corpus_compile_unreadable_budget_refuses_rather_than_widening() {
        let unreadable = admit(None, &public_root());
        assert!(matches!(
            unreadable,
            WholeCorpusCompileAdmission::RefusedBudgetUnreadable { .. }
        ));
        assert!(whole_corpus_compile_refusal_diagnostic(&unreadable)
            .expect("refusal must diagnose")
            .contains("WholeCorpusCompileBudgetUnreadable"));
    }

    /// The seam's own bound: a request that the authority cannot denote is unreadable, never
    /// wrapped. `ByteSize` is a `Nat`, so a count above `Nat::MAX` has no value to take; reading
    /// it through `as` would have made the largest possible request the smallest possible bound.
    #[test]
    fn a_bound_the_byte_domain_cannot_denote_refuses_rather_than_wrapping() {
        std::env::set_var(BIND_MEMORY_CGROUP_ENV, u64::MAX.to_string());
        let decision = apply_memory_cgroup_bind();
        std::env::remove_var(BIND_MEMORY_CGROUP_ENV);
        assert!(matches!(
            decision.as_ref(),
            CgroupBindDecision::BindRefused {
                cause: CgroupBindRefusalCause::RequestUnreadable { .. }
            }
        ));
    }
}
