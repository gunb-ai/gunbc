//! test.claim.native_driver_cost_partition owns the fold and child-state cases.
//! Exercise the host clock here and verify the emitted driver measures the same rows.

use v1_compiler::std_compiler_entry::{
    native_driver_cost_account, native_driver_cost_remainder_tolerance_nanos,
    native_driver_exclusive_rows, NativeDriverCostAccounting, NativeDriverExclusiveRowKey,
};
use v1_compiler::std_measure::nanosecond;
use v1_compiler::v1_compiler_rust_render::emit_source_root_eval_driver_main_rs;

fn driver_main() -> String {
    emit_source_root_eval_driver_main_rs(
        "v1_compiled".to_string(),
        "v2.compiler.compile".to_string(),
    )
    .content
    .clone()
}

#[test]
fn emitted_driver_refuses_over_attribution_instead_of_clamping_and_fails_the_process() {
    let main_rs = driver_main();
    assert!(
        !main_rs.contains("saturating_sub(exclusive_sum)") && !main_rs.contains("checked_sub("),
        "remainder is the fold residual — not a second subtraction that can clamp or fork OverAttributed; emitted:\n{main_rs}"
    );
    assert!(
        main_rs.contains("NativeDriverCostReconciled { residual, .. }")
            || main_rs.contains("NativeDriverCostReconciled { residual, ..}"),
        "remainder_nanos must come from native_driver_cost_account residual; emitted:\n{main_rs}"
    );
    assert!(!main_rs.contains("[native-prepare]"));
    assert!(!main_rs.contains("[native-prepare-split]"));
    let mut lines = main_rs.split("[native-cost-partition]");
    lines.next();
    let report = lines.next().expect("cost partition");
    assert!(lines.next().is_none(), "duplicate cost partition");
    let (receipt, decision) = report.split_once("match accounting.as_ref()").unwrap();
    assert!(receipt.contains(r#""exclusive": exclusive.rows.iter()"#));
    assert!(receipt.contains(r#""remainder_nanos": remainder_nanos"#));
    for verdict in ["OverAttributed", "RemainderExceedsTolerance"] {
        let (_, arm) = decision
            .split_once(&format!("NativeDriverCost{verdict} "))
            .unwrap();
        let (body, _) = arm.split_once("\n        }").expect("end of refusal arm");
        assert!(body.contains(&format!("REFUSED: native driver cost {verdict}")));
        assert!(body.trim_end().ends_with("std::process::exit(1);"));
    }
}

#[test]
fn the_preparation_span_closes_before_any_declaration_is_evaluated() {
    // The driver prepares the input. The engine measures preparation and
    // evaluation within the call and returns those two charges separately.
    let main_rs = driver_main();
    let start = main_rs
        .find("let tested_tree_started = cpu_mark();")
        .unwrap();
    let input = main_rs
        .find("let tested_tree_input = native_demand_tested_tree_input(")
        .unwrap();
    let close = main_rs
        .find("prepare_total_nanos += cpu_span_nanos(tested_tree_started);")
        .unwrap();
    let call = main_rs.find("let schedule_started = cpu_mark();").unwrap();
    assert!(start < input && input < close && close < call);
    assert_eq!(main_rs.matches("prepare_total_nanos +=").count(), 2);
    assert_eq!(main_rs.matches("evaluate_total_nanos +=").count(), 1);
    for (key, total, charge) in [
        ("Prepare", "prepare", "prepare"),
        ("Eval", "evaluate", "eval"),
    ] {
        let driver = &main_rs[call..];
        assert!(driver.contains(&format!(
            "let engine_{charge}_nanos = native_demand_{charge}_nanos(run.clone())"
        )));
        assert!(driver.contains(&format!("{total}_total_nanos += engine_{charge}_nanos;")));
        assert!(driver.contains(&format!("NativeDriverExclusiveRowKey::Exclusive{key} => nanosecond(native_cost_i64({total}_total_nanos))")));
    }
}

fn thread_cpu() -> u128 {
    v1_compiler::v1_interpreter::thread_cpu_nanos_checked()
        .expect("CLOCK_THREAD_CPUTIME_ID must be readable on a host that judges the partition")
}

/// Spin until this thread has spent `nanos` of its own CPU. Bounded by CPU, not by iterations,
/// so the injected work is the same quantity on a quiet and a contended host.
fn burn_thread_cpu(nanos: u128) {
    let started = thread_cpu();
    let mut x: u64 = 1;
    while thread_cpu() - started < nanos {
        x = std::hint::black_box(x.wrapping_mul(6364136223846793005).wrapping_add(1));
    }
}

fn account_one_row(parent: u128, row: u128) -> NativeDriverCostAccounting {
    let row = row as i64;
    (*native_driver_cost_account(
        nanosecond(parent as i64),
        native_driver_exclusive_rows(move |k| match k {
            NativeDriverExclusiveRowKey::ExclusiveLoad => nanosecond(row),
            _ => nanosecond(0),
        }),
        native_driver_cost_remainder_tolerance_nanos(),
    ))
    .clone()
}

const INJECTED_NANOS: u128 = 300_000_000;

#[test]
fn a_host_stall_outside_every_row_reconciles_on_thread_cpu() {
    let parent_started = thread_cpu();
    let wall_started = std::time::Instant::now();
    let row_started = thread_cpu();
    burn_thread_cpu(20_000_000);
    let row = thread_cpu() - row_started;
    // The stall: the thread is off-CPU for longer than the tolerance, as under host contention.
    std::thread::sleep(std::time::Duration::from_nanos(INJECTED_NANOS as u64));
    let parent = thread_cpu() - parent_started;
    let wall = wall_started.elapsed().as_nanos();
    // The stall is real: judged on the wall, this same run would have refused.
    assert!(
        matches!(account_one_row(wall, row), NativeDriverCostAccounting::NativeDriverCostRemainderExceedsTolerance { .. }),
        "control is vacuous unless the stall exceeds the tolerance on the wall: wall={wall} row={row}"
    );
    match account_one_row(parent, row) {
        NativeDriverCostAccounting::NativeDriverCostReconciled { .. } => {}
        other => panic!(
            "a stall is not driver work and must not refuse on thread CPU: parent={parent} row={row} -> {other:?}"
        ),
    }
}

#[test]
fn uninstrumented_driver_work_refuses_on_thread_cpu() {
    let parent_started = thread_cpu();
    let row_started = thread_cpu();
    burn_thread_cpu(20_000_000);
    let row = thread_cpu() - row_started;
    // Real work outside every row: the residual the tolerance exists to catch.
    burn_thread_cpu(INJECTED_NANOS);
    let parent = thread_cpu() - parent_started;
    match account_one_row(parent, row) {
        NativeDriverCostAccounting::NativeDriverCostRemainderExceedsTolerance {
            residual, ..
        } => {
            assert!(nanosecond_count_of(&residual) >= INJECTED_NANOS);
        }
        other => {
            panic!("uninstrumented CPU work must refuse: parent={parent} row={row} -> {other:?}")
        }
    }
}

fn nanosecond_count_of(n: &v1_compiler::std_measure::Nanosecond) -> u128 {
    v1_compiler::std_measure::nanosecond_count(n.clone()) as u128
}

/// The emitted driver judges on that clock: the parent and every row are CPU spans, and the one
/// wall read is printed as an observation and never reaches the fold.
#[test]
fn the_emitted_driver_judges_the_partition_on_thread_cpu_and_only_observes_the_wall() {
    let main_rs = driver_main();
    let start = main_rs
        .find("fn run_adjudication(")
        .expect("adjudication fn");
    let body = &main_rs[start..];
    let body = &body[..body.find("\n}\n").expect("adjudication fn end")];
    assert!(body.contains("let driver_start = cpu_mark();"));
    assert!(body.contains("let parent_span_nanos = cpu_span_nanos(driver_start);"));
    assert!(body.contains("nanosecond(native_cost_i64(parent_span_nanos))"));
    assert_eq!(
        body.matches("Instant::now()").count(),
        1,
        "exactly one wall read in adjudication -- the observation around the run"
    );
    assert!(
        !body.contains("parent_wall_nanos)),"),
        "the wall must not enter the fold"
    );
    assert!(body.contains("\"basis\": \"native_driver_thread_cpu\""));
    assert!(main_rs.contains("observed_thread_cpu_nanos(String::new())"));
}

/// The scheduling row is the engine CALL's measured span minus the demand time the engine
/// attributed, and the driver's collection after the call is its own row. The bookkeeping-only
/// realization -- summing the engine's internal spans -- is what left the work between them timed by
/// no row, so its spelling is refused here; and an over-attribution inside the call refuses rather
/// than clamping scheduling to zero.
#[test]
fn scheduling_is_the_engine_call_span_and_collection_is_its_own_row() {
    let main_rs = driver_main();
    let call = main_rs
        .find("let schedule_started = cpu_mark();")
        .expect("the engine call is spanned");
    let run = main_rs
        .find("let run = native_demand_schedule_universe(")
        .expect("engine call");
    let close = main_rs
        .find("let schedule_span_nanos = cpu_span_nanos(schedule_started);")
        .expect("engine call span closes");
    assert!(call < run && run < close, "the span must bracket the call");
    assert!(
        main_rs.contains("let demand_scheduling_nanos = schedule_span_nanos - attributed_in_call;")
    );
    // Every engine-attributed demand row leaves the call span, the occurrence census included:
    // leaving one out would count its windows in scheduling AND in its own row.
    assert!(main_rs.contains(
        "let attributed_in_call = engine_prepare_nanos + engine_eval_nanos + occurrence_census_nanos;"
    ));
    assert!(
        !main_rs.contains("let demand_scheduling_nanos = native_demand_scheduling_nanos("),
        "the bookkeeping-only sum must not be the scheduling row"
    );
    assert!(main_rs.contains("REFUSED: native driver cost OverAttributed inside the engine call"));
    let collect = main_rs
        .find("let collection_started = cpu_mark();")
        .expect("collection span");
    let push = main_rs
        .find("population.push(row.clone());")
        .expect("population collection");
    let collect_close = main_rs
        .find("let driver_collection_nanos = cpu_span_nanos(collection_started);")
        .expect("collection span closes");
    assert!(close < collect && collect < push && push < collect_close);
    assert!(main_rs.contains(
        "NativeDriverExclusiveRowKey::ExclusiveDriverCollection => nanosecond(native_cost_i64(driver_collection_nanos))"
    ));
}
