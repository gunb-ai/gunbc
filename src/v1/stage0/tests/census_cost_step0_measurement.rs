// Local cost and isolation control for compile_dag_diagnostic_census. The required CI lane
// does not run the v1 seed's Cargo integration tests (v1_required_lanes_withdrawn).
// Run this test explicitly with --nocapture to record wall time, CPU, Linux I/O, resolver
// phases and the diagnostic digest for each call.
//
// The ordinary fixture imports a real module. It must acquire its closure on each call
// without cloning a corpus index or scratch source map. A virtual fixture named after a
// real module runs in the same process between ordinary calls to detect leaked source state.
use std::time::Instant;
use v1_compiler::cli_run::{
    compile_dag_diagnostic_census, compile_dag_diagnostic_census_cost_counts, pre_entry_phase,
    reset_compile_dag_diagnostic_census_cost_counts, resolve_stage_totals,
};

/// module header / blank / one corpus import / one data. 4 lines, per the brief.
const FIXTURE: &str =
    "module c4.census_cost_fixture\n\nimport std.algebra { FreeMonoid }\ndata measured: Int = 1\n";

/// The supplied source shadows std.algebra during this call, including its self-import.
const FIXTURE_COLLIDE: &str =
    "module std.algebra\n\nimport std.algebra { FreeMonoid }\ndata collision_marker: Int = 1\n";

fn proc_io(field: &str) -> u64 {
    let Ok(io) = std::fs::read_to_string("/proc/self/io") else {
        return 0;
    };
    for line in io.lines() {
        let mut it = line.split_whitespace();
        if it.next() == Some(field) {
            return it.next().and_then(|v| v.parse().ok()).unwrap_or(0);
        }
    }
    0
}

fn cpu_micros() -> u64 {
    // utime+stime in clock ticks, from /proc/self/stat — no libc needed. The host is the
    // test process itself; per-thread and per-process agree here because the measurement
    // is single-threaded through the census call.
    let Ok(stat) = std::fs::read_to_string("/proc/self/stat") else {
        return 0;
    };
    // field 14 utime, field 15 stime (1-based); field 2 is comm, which may contain spaces
    // and parentheses — split after the last ')'. Fields after ')' start at field 3 = index 0,
    // so utime is index 11 and stime is index 12.
    let after = stat
        .rfind(')')
        .map(|i| &stat[i + 1..])
        .unwrap_or(stat.as_str());
    let fields: Vec<&str> = after.split_whitespace().collect();
    let ticks = fields
        .get(11)
        .and_then(|v| v.parse::<u64>().ok())
        .unwrap_or(0)
        .saturating_add(
            fields
                .get(12)
                .and_then(|v| v.parse::<u64>().ok())
                .unwrap_or(0),
        );
    ticks * 1_000_000 / 100 // USER_HZ == 100 on Linux
}

fn sample(calls: usize, fixture: &'static str, tag: &str) -> Vec<String> {
    let _ = reset_compile_dag_diagnostic_census_cost_counts();
    let mut out = Vec::new();
    let mut prev = (0u64, 0u64, 0u64, 0u64, 0u64, 0u64, 0u64);
    for i in 1..=calls {
        let rchar0 = proc_io("rchar:");
        let blk0 = proc_io("read_bytes:");
        let cpu0 = cpu_micros();
        // Drain the phase receipt before the call so what prints below is THIS call's rows,
        // and snapshot the cumulative stage account so the call's delta is readable as the
        // difference between consecutive STAGE lines (the account is monotonic per process).
        let _ = pre_entry_phase::take_rows_with_attribution();
        let t0 = Instant::now();
        let census = compile_dag_diagnostic_census(fixture);
        let wall_us = t0.elapsed().as_micros() as u64;
        let cpu_us = cpu_micros().saturating_sub(cpu0);
        let phase_rows = pre_entry_phase::take_rows_with_attribution();
        let stage = resolve_stage_totals();
        let (ic, ie, vc, vl, r, b, refusals) = compile_dag_diagnostic_census_cost_counts();
        let (pic, pie, pvc, pvl, pr, pb, pref) = prev;
        prev = (ic, ie, vc, vl, r, b, refusals);
        let (ic, ie, vc, vl, r, b, refusals) = (
            ic - pic,
            ie - pie,
            vc - pvc,
            vl - pvl,
            r - pr,
            b - pb,
            refusals - pref,
        );
        if fixture == FIXTURE {
            assert!(
                r > 0 && b > 0,
                "{tag} call {i} read {r} files and {b} bytes"
            );
            assert!(
                matches!(&census, v1_compiler::cli_run::CompileDiagnosticCensus::Observed(rows) if !rows.is_empty()),
                "{tag} call {i} must observe diagnostics for the ordinary fixture"
            );
        }
        out.push(format!(
            "{tag} CALL {i} WALL_US={wall_us} CPU_US={cpu_us} INDEX_CLONES={ic} INDEX_ENTRIES={ie} \
             VEC_CLONES={vc} VEC_LEN={vl} READS={r} DISK_BYTES={b} ID_REFUSALS={refusals} PROC_RCHAR={} PROC_BLK_BYTES={} \
             STAGE{{load={}us parse={}us resolve={}us normalize={}us typecheck={}us \
             reconcile_assembly={}us schedule={}us probe={}us graph={}us sym={}us}} \
             CENSUS={}",
            proc_io("rchar:").saturating_sub(rchar0),
            proc_io("read_bytes:").saturating_sub(blk0),
            stage.load / 1000,
            stage.parse / 1000,
            stage.resolve / 1000,
            stage.normalize / 1000,
            stage.typecheck_compute / 1000,
            stage.reconcile_assembly / 1000,
            stage.assembly_schedule / 1000,
            stage.assembly_probe / 1000,
            stage.assembly_graph / 1000,
            stage.assembly_symbol_index / 1000,
            match &census {
                v1_compiler::cli_run::CompileDiagnosticCensus::Observed(rows) => {
                    // Include every diagnostic so a changed row with the same count is visible.
                    use std::hash::{Hash, Hasher};
                    let mut h = std::collections::hash_map::DefaultHasher::new();
                    rows.len().hash(&mut h);
                    for row in rows {
                        format!("{row:?}").hash(&mut h);
                    }
                    format!("Observed({} rows DIGEST={:016x})", rows.len(), h.finish())
                }
                v1_compiler::cli_run::CompileDiagnosticCensus::NotRunnable(cause) =>
                    format!("NotRunnable(len {} DIGEST={:016x})", cause.len(), {
                        use std::hash::{Hash, Hasher};
                        let mut h = std::collections::hash_map::DefaultHasher::new();
                        cause.hash(&mut h);
                        h.finish()
                    }),
            }
        ));
        for row in phase_rows {
            out.push(format!("  PHASE {i}: {row}"));
        }
    }
    out
}

/// The digest token of a printed CALL line — everything a stability comparison must match on,
/// stripped of the cost fields that legitimately differ between runs.
fn digest_of(line: &str) -> &str {
    line.split("CENSUS=").nth(1).unwrap_or("<none>")
}

#[test]
fn step0_census_cost_one_and_four_calls() {
    // N=1 then N=4 of the ordinary fixture: the before/after cost series.
    let n1 = sample(1, FIXTURE, "STD");
    for line in &n1 {
        println!("N=1 {line}");
    }
    let n4 = sample(4, FIXTURE, "STD");
    for line in &n4 {
        println!("N=4 {line}");
    }
    // sample resets its counters once per series. Save the warm totals before the collision.
    let warm = compile_dag_diagnostic_census_cost_counts();
    let col = sample(2, FIXTURE_COLLIDE, "COLLIDE");
    for line in &col {
        println!("COLLIDE {line}");
    }
    let post = sample(1, FIXTURE, "STD-POST");
    for line in &post {
        println!("N=1-POST {line}");
    }
    let pre_digest = digest_of(n1.first().expect("N=1 line"));
    let post_digest = digest_of(post.first().expect("N=1-POST line"));
    println!(
        "STABILITY pre={pre_digest} post={post_digest} stable={}",
        pre_digest == post_digest
    );
    assert_eq!(
        pre_digest, post_digest,
        "the ordinary fixture's census digest changed after a module-name-colliding fixture ran \
         in the same process: a shared pool cache depends on (or absorbs) the fixture"
    );
    let post_cost = compile_dag_diagnostic_census_cost_counts();
    for (series, cost) in [("warm", warm), ("post-collision", post_cost)] {
        let (indices, entries, maps, map_entries, _, _, refusals) = cost;
        assert_eq!((indices, entries), (0, 0), "{series} cloned a corpus index");
        assert_eq!(
            (maps, map_entries),
            (0, 0),
            "{series} cloned a scratch source map"
        );
        assert_eq!(refusals, 0, "{series} recorded a source-identity refusal");
    }
    for (series, calls) in [(&n1, 1), (&n4, 4), (&post, 1)] {
        for call in 1..=calls {
            let phase = format!("  PHASE {call}: [pre-entry] phase=demand_layout_acquire ");
            assert!(
                series.iter().any(|line| line.starts_with(&phase)),
                "missing demand acquisition for call {call} in {series:?}"
            );
        }
    }
    println!("STEP0-DONE");
}
