//! A QUALIFIED PIPELINE-DRIVER READING SELECTS THE ARM IT NAMES, AND THE PRE-FIX SHAPE IS THE RED
//! CONTROL.
//!
//! `v1.compiler.emit_rust` `emit_main_rs` once tested two driver readings by name and treated every
//! other reading as the third, so a reading that matched none rendered the direct-ingest main for a
//! corpus declaring the source-root Eval driver -- a silent wrong answer, rostered as
//! `gunbc.recurring_failure_mode.closed_variant_partition_read_as_a_default_arm`.
//!
//! The fixture is an ORDINARY ACCEPTED PROGRAM: the driver is spelled with its declaring module's
//! qualifier, which resolves to `std.compiler_entry` `SourceRootEvalDriver`. When this test was
//! written the arm selection could not match that spelling, and the wall was a refusal naming the
//! reading. The reading now resolves (the declaration's own name is what `select_pipeline_main`
//! compares), so the correct answer for this program is the source-root Eval main, and that is
//! what this test asserts. The refusal of a reading that names no rendered driver is now an emission
//! diagnostic, `v1.std.core` `CompilerPipelineEntryDriverUnrecognised`, held by
//! `test.claim.unknown_pipeline_driver_refusal` and `test.claim.entry_authority_witness`
//! `an_unmodeled_entry_driver_refuses`.
//!
//! The emission runs at the same precedence `gunbc compile` uses: under primary precedence this
//! fixture's qualified spelling draws a blocking diagnostic and the transaction refuses before any
//! main is rendered, which would measure that refusal rather than the arm selection.

use v1_compiler::cli_run::compile_entry_emission;
use v1_compiler::v1_compiler_artifact::{RenderTarget, RustEmitOutputForm};

use crate::helpers::workspace_root;

const PROBE_ENTRY: &str = "fixtures/unknown_pipeline_driver/probe.dag";

fn emission() -> v1_compiler::cli_run::CompileRun {
    std::env::set_current_dir(workspace_root()).expect("cwd");
    let roots = vec![
        "dag".to_string(),
        "src/v2".to_string(),
        "fixtures/unknown_pipeline_driver".to_string(),
    ];
    compile_entry_emission(
        &roots,
        PROBE_ENTRY,
        false,
        RenderTarget::Rust,
        RustEmitOutputForm::StandaloneAssembly,
    )
}

#[test]
fn a_qualified_driver_reading_selects_the_arm_it_names() {
    let run = emission();
    let emission = run.emissions.first().unwrap_or_else(|| {
        panic!(
            "the probe entry must reach emission; disposition: {}",
            run.measurement_line("unknown-pipeline-driver-probe")
        )
    });
    let main_rs =
        emission
            .result
            .files
            .iter()
            .find(|f| f.path.ends_with("main.rs"))
            .unwrap_or_else(|| {
                panic!(
                "the probe declares a source-root Eval entry, so its emission carries a main.rs; \
                 {:?} emitted paths: {:?}",
                run.disposition,
                emission.result.files.iter().map(|f| f.path.clone()).collect::<Vec<_>>()
            )
            })
            .content
            .clone();
    assert!(
        main_rs.contains("NativeRouteEmittedBuild") && !main_rs.contains("compile_error!"),
        "a reading that resolves to SourceRootEvalDriver must render the source-root Eval main \
         (`v1.compiler.emit_rust` `emit_source_root_eval_driver_main_rs`); emitted main.rs:\n{main_rs}"
    );
    assert!(
        !main_rs.contains("compile_dag_source_to_target_text"),
        "RED CONTROL: before the wall this fixture rendered the DIRECT-INGEST main -- a translator \
         for a corpus declaring the source-root Eval driver, with zero diagnostics. An arm must \
         never be selected as the residue of two string comparisons; emitted main.rs:\n{main_rs}"
    );
}
