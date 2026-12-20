#![allow(clippy::disallowed_macros)]

//! Red controls for the SEEDED ADVANCE shape of `stage0 seed advance`
//! (gunbc.plans.seed_bootstrap_pin; decision accepted by stern-ant-257 msg_c6839e31 and
//! fierce-dove-781 msg_c1596feb). Every row runs the REAL verb
//! (`v1_compiler::cli_run::seed_pin_host::seed_advance`) against a disposable `--shared`
//! clone of the checkout, so the tracked pin is never the test bench:
//!
//!   seeded_advance_without_full_sha_refuses          refusal names the explicit-sha rule
//!   seeded_advance_revision_not_head_refuses         refusal names the checked-out-revision rule
//!   seeded_advance_dirty_tree_refuses                refusal names the dirty path
//!   seeded_advance_non_fixed_point_emission_refuses  refusal says 'not a fixed point' and names the mirror
//!   seeded_advance_true_fixed_point_accepted         the accepted twin: Done, 'fixed point confirmed'
//!
//! Usage: seeded_advance_witness [row <name>]   (no row: run all five; exit nonzero if any fails)

use std::fs;
use std::path::{Path, PathBuf};
use std::process::{Command, ExitCode};

use v1_compiler::cli_run::seed_pin_host::{seed_advance, SeedOutcome};

fn git(cwd: &Path, args: &[&str]) -> String {
    let out = Command::new("git")
        .args(args)
        .current_dir(cwd)
        .output()
        .unwrap_or_else(|e| panic!("git {args:?}: {e}"));
    if !out.status.success() {
        panic!(
            "git {args:?} failed: {}",
            String::from_utf8_lossy(&out.stderr)
        );
    }
    String::from_utf8_lossy(&out.stdout).trim().to_string()
}

fn fresh_clone(checkout: &Path, work: &Path, name: &str) -> PathBuf {
    let dest = work.join(name);
    if dest.exists() {
        fs::remove_dir_all(&dest).unwrap_or_else(|e| panic!("rm {}: {e}", dest.display()));
    }
    fs::create_dir_all(work).unwrap_or_else(|e| panic!("mkdir {work:?}: {e}"));
    let status = Command::new("git")
        .args(["clone", "--shared", "--no-hardlinks", "-q"])
        .arg(checkout)
        .arg(&dest)
        .status()
        .unwrap_or_else(|e| panic!("git clone: {e}"));
    if !status.success() {
        panic!("git clone --shared failed for {name}");
    }
    dest
}

fn copy_dir(from: &Path, to: &Path) -> usize {
    fs::create_dir_all(to).unwrap_or_else(|e| panic!("mkdir {}: {e}", to.display()));
    let mut n = 0;
    for entry in fs::read_dir(from).unwrap_or_else(|e| panic!("read {}: {e}", from.display())) {
        let entry = entry.expect("entry");
        let path = entry.path();
        if path.is_file() {
            let dest = to.join(entry.file_name());
            fs::copy(&path, &dest).unwrap_or_else(|e| panic!("copy {}: {e}", path.display()));
            n += 1;
        }
    }
    n
}

fn smallest_rs(dir: &Path) -> PathBuf {
    let mut best: Option<(u64, PathBuf)> = None;
    for entry in fs::read_dir(dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display())) {
        let entry = entry.expect("entry");
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let len = fs::metadata(&path).map(|m| m.len()).unwrap_or(u64::MAX);
            if best.as_ref().map_or(true, |(l, _)| len < *l) {
                best = Some((len, path));
            }
        }
    }
    best.map(|(_, p)| p)
        .expect("emitted directory carries at least one .rs mirror")
}

enum Expectation {
    RefusedContaining(Vec<String>),
    DoneContaining(&'static str),
}

fn judge(row: &str, outcome: SeedOutcome, expectation: Expectation) -> bool {
    match (outcome, expectation) {
        (SeedOutcome::Refused(reason), Expectation::RefusedContaining(needles)) => {
            let missing: Vec<String> = needles
                .into_iter()
                .filter(|needle| !reason.contains(needle.as_str()))
                .collect();
            if missing.is_empty() {
                println!("ok   {row}: refused as required ({reason})");
                true
            } else {
                println!("FAIL {row}: refusal lacks {missing:?}; got: {reason}");
                false
            }
        }
        (SeedOutcome::Done { summary, .. }, Expectation::DoneContaining(needle)) => {
            if summary.contains(needle) {
                println!("ok   {row}: accepted ({summary})");
                true
            } else {
                println!("FAIL {row}: Done summary lacks {needle:?}; got: {summary}");
                false
            }
        }
        (SeedOutcome::Done { summary, .. }, Expectation::RefusedContaining(_)) => {
            println!("FAIL {row}: expected refusal, the verb accepted: {summary}");
            false
        }
        (SeedOutcome::Refused(reason), Expectation::DoneContaining(needle)) => {
            println!("FAIL {row}: expected acceptance with {needle:?}, refused: {reason}");
            false
        }
    }
}

pub fn main() -> ExitCode {
    let argv: Vec<String> = std::env::args().collect();
    let checkout = std::env::current_dir().expect("cwd");
    let work = checkout.join("target").join("seeded-advance-witness");
    let emitted = std::env::var("SEEDED_ADVANCE_WITNESS_EMITTED")
        .map(PathBuf::from)
        .unwrap_or_else(|_| checkout.join("target").join("heal-check-latest-emitted"));
    let emitted = if emitted.is_absolute() {
        emitted
    } else {
        checkout.join(emitted)
    };
    if !emitted.is_dir() {
        eprintln!(
            "seeded_advance_witness: refused: no normalized emission directory at {} (set SEEDED_ADVANCE_WITNESS_EMITTED)",
            emitted.display()
        );
        return ExitCode::FAILURE;
    }
    let only_row: Option<String> = argv
        .iter()
        .position(|a| a == "row")
        .and_then(|i| argv.get(i + 1))
        .cloned();
    let mut results: Vec<bool> = Vec::new();
    let run = |name: &str| only_row.as_deref().map_or(true, |r| r == name);

    if run("seeded_advance_without_full_sha_refuses") {
        let clone = fresh_clone(&checkout, &work, "no-full-sha");
        let outcome = seed_advance(&clone, "HEAD", Some(emitted.clone()), &clone);
        results.push(judge(
            "seeded_advance_without_full_sha_refuses",
            outcome,
            Expectation::RefusedContaining(vec!["explicit full commit sha".to_string()]),
        ));
    }

    if run("seeded_advance_revision_not_head_refuses") {
        let clone = fresh_clone(&checkout, &work, "not-head");
        let parent = git(&clone, &["rev-parse", "HEAD~1"]);
        let outcome = seed_advance(&clone, parent.as_str(), Some(emitted.clone()), &clone);
        results.push(judge(
            "seeded_advance_revision_not_head_refuses",
            outcome,
            Expectation::RefusedContaining(vec!["pins the checked-out revision".to_string()]),
        ));
    }

    if run("seeded_advance_dirty_tree_refuses") {
        let clone = fresh_clone(&checkout, &work, "dirty");
        let head = git(&clone, &["rev-parse", "HEAD"]);
        let dirty = clone.join("src/v1/stage0/src/zz_seeded_advance_witness_dirty.rs");
        fs::write(&dirty, "// witness scratch, never a registered host file\n").expect("write");
        let outcome = seed_advance(&clone, head.as_str(), Some(emitted.clone()), &clone);
        let _ = fs::remove_file(&dirty);
        results.push(judge(
            "seeded_advance_dirty_tree_refuses",
            outcome,
            Expectation::RefusedContaining(vec![
                "is dirty under src/v1".to_string(),
                "zz_seeded_advance_witness_dirty.rs".to_string(),
            ]),
        ));
    }

    if run("seeded_advance_non_fixed_point_emission_refuses") {
        let clone = fresh_clone(&checkout, &work, "non-fixed-point");
        let head = git(&clone, &["rev-parse", "HEAD"]);
        let mutated_dir = work.join("emitted-mutated");
        let mutated = copy_dir(&emitted, &mutated_dir);
        if mutated == 0 {
            panic!("nothing copied from the emission");
        }
        let victim = smallest_rs(&mutated_dir);
        let mut bytes = fs::read(&victim).expect("read victim");
        bytes.extend_from_slice(b"\n/* seeded advance witness mutation */\n");
        fs::write(&victim, bytes).expect("mutate victim");
        let victim_name = victim
            .file_name()
            .expect("name")
            .to_string_lossy()
            .into_owned();
        let outcome = seed_advance(&clone, head.as_str(), Some(mutated_dir), &clone);
        let ok = judge(
            "seeded_advance_non_fixed_point_emission_refuses",
            outcome,
            Expectation::RefusedContaining(vec![
                "not a fixed point".to_string(),
                victim_name.clone(),
            ]),
        );
        results.push(ok);
    }

    if run("seeded_advance_true_fixed_point_accepted") {
        let clone = fresh_clone(&checkout, &work, "accepted-twin");
        let head = git(&clone, &["rev-parse", "HEAD"]);
        let outcome = seed_advance(&clone, head.as_str(), Some(emitted.clone()), &clone);
        results.push(judge(
            "seeded_advance_true_fixed_point_accepted",
            outcome,
            Expectation::DoneContaining("fixed point confirmed"),
        ));
    }

    if results.iter().all(|ok| *ok) {
        println!("seeded_advance_witness: {} row(s) green", results.len());
        ExitCode::SUCCESS
    } else {
        println!(
            "seeded_advance_witness: {}/{} row(s) FAILED",
            results.iter().filter(|ok| !**ok).count(),
            results.len()
        );
        ExitCode::FAILURE
    }
}
