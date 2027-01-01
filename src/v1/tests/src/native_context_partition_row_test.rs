//! The emitted native driver's context partition prints only what the run counted
//! (roadmap leaf `native-context-partition-prints-only-what-it-counted`).
//!
//! `[native-context-partition]` reports exclusive phase spans beside the call counts those spans
//! are read against. The per-file rows ride `phase_calls`, which the ingest loop increments once
//! per file, so each count is an observation the driver made while it ran. `front_end_prepare_calls`
//! was a string literal `1` printed in that company. The driver does author exactly one context-stage
//! preparation before the loop, so the literal agreed with it -- but it counted nothing, so it said
//! nothing about preparation demanded later during claim evaluation, while reading to a human or an
//! instrument as a measurement of all preparation in the run (`gunbc.design_argument::fail_closed`,
//! `gunbc.design_argument::epistemic_humility`). Nothing consumed the field: at main 7a34b6ecb217
//! `git grep front_end_prepare_calls` returns the emitted text in `v1.compiler.emit_rust`, its stage0
//! mirror, and the roadmap row's own prose. It is removed rather than renamed for exactly that reason
//! (`gunbc.design_argument::consumption`: a declaration no consumer reads earns no name), and the
//! preparation it purported to count is untouched -- asserted below, so the field cannot be "fixed"
//! by deleting the work it described.
//!
//! The driver source is `v1.compiler.emit_rust` `emit_source_root_eval_driver_main_rs`, read here
//! through the compiler the tree carries (`v1_compiler::v1_compiler_emit_rust`), which is the text a
//! native run prints.
//!
//! RED (this leaf's red control): re-adding a `front_end_prepare_calls` row -- or any count row whose
//! value is not a variable the driver counted -- reds
//! `context_partition_prints_no_call_count_the_run_did_not_observe`. Deleting or duplicating the
//! authored context-stage preparation, moving it into the ingest loop, or unspanning it reds
//! `the_authored_context_stage_preparation_is_still_called_once_before_the_loop_and_timed`.

use v1_compiler::v1_compiler_rust_render::emit_source_root_eval_driver_main_rs;

/// The count rows the context partition owes, each read against a span of the same run. Named one by
/// one rather than pattern-matched loosely, so a new count row is judged by this witness before it is
/// printed: an uncounted constant cannot hide in a row nobody listed.
const COUNT_ROWS: [&str; 5] = [
    "files",
    "tokenize_calls",
    "parse_calls",
    "normalize_calls",
    "absorb_calls",
];

fn driver_main() -> String {
    emit_source_root_eval_driver_main_rs(
        "v1_compiled".to_string(),
        "v2.compiler.compile".to_string(),
    )
    .content
    .clone()
}

/// The emitted `[native-context-partition]` row, from its tag to the close of its `json!` value.
fn context_partition_row(main_rs: &str) -> String {
    let tag = main_rs
        .find("[native-context-partition] ")
        .unwrap_or_else(|| {
            panic!("the driver must print its context partition; emitted:\n{main_rs}")
        });
    let close = main_rs[tag..]
        .find("});")
        .unwrap_or_else(|| panic!("the context partition row must close; emitted:\n{main_rs}"));
    main_rs[tag..tag + close].to_string()
}

/// Every count member of the partition row, as (key, printed value), read from the emitted `json!`
/// structure: `"key": value,`. Members are taken one at a time, so the value a key prints is that
/// key's own value and never a neighbour's.
fn count_members_of(row: &str) -> Vec<(String, String)> {
    let mut members = Vec::new();
    let mut from = 0;
    while let Some(relative) = row[from..].find("\": ") {
        let key_end = from + relative;
        let key_start = row[..key_end].rfind('"').map(|i| i + 1).unwrap_or(0);
        let key = &row[key_start..key_end];
        if COUNT_ROWS.contains(&key) || key.ends_with("_calls") {
            let value_start = key_end + "\": ".len();
            let value: String = row[value_start..]
                .chars()
                .take_while(|c| c.is_alphanumeric() || *c == '_' || *c == '.')
                .collect();
            members.push((key.to_string(), value));
        }
        from = key_end + 1;
    }
    members
}

/// Every call count the partition prints is a value the driver counted while it ran. A literal beside
/// the measured spans is fabricated evidence, whatever number it happens to agree with.
#[test]
fn context_partition_prints_no_call_count_the_run_did_not_observe() {
    let main_rs = driver_main();
    assert!(
        !main_rs.contains("front_end_prepare_calls"),
        "the partition must not print a preparation count the run did not observe \
         (roadmap leaf native-context-partition-prints-only-what-it-counted); emitted:\n{main_rs}"
    );

    let row = context_partition_row(&main_rs);
    let members = count_members_of(&row);
    let printed: Vec<&str> = members.iter().map(|(key, _)| key.as_str()).collect();

    for name in COUNT_ROWS {
        assert!(
            printed.contains(&name),
            "the context partition owes the count row {name}, read against the span of the same run; \
             count rows actually printed: {printed:?}; emitted row:\n{row}"
        );
        let value = members
            .iter()
            .find(|(key, _)| key == name)
            .map(|(_, value)| value.clone())
            .unwrap_or_default();
        let first = value.chars().next().unwrap_or(' ');
        assert!(
            !value.is_empty() && !first.is_ascii_digit(),
            "the count row {name} prints {value:?}: a count must be the variable the driver counted \
             while it ran, never a literal and never nothing; emitted row:\n{row}"
        );
    }

    let unjudged: Vec<&str> = printed
        .iter()
        .copied()
        .filter(|key| !COUNT_ROWS.contains(key))
        .collect();
    assert!(
        unjudged.is_empty(),
        "the context partition prints count rows this witness has not judged: {unjudged:?}; a count is \
         printed only when the run observed it, so a new count row is named here and judged before it \
         is emitted; emitted row:\n{row}"
    );
}

/// Removing the fabricated count leaves the work it described standing: the driver authors its one
/// context-stage preparation before the ingest loop and times it, so `front_end_prepare_nanos` is
/// still the span of a call this run made.
#[test]
fn the_authored_context_stage_preparation_is_still_called_once_before_the_loop_and_timed() {
    let main_rs = driver_main();
    assert_eq!(
        main_rs.matches("native_test_front_end_prepare()").count(),
        1,
        "the driver authors exactly one context-stage preparation per run; a second call inside the \
        ingest loop re-derives per file what the fold hoisted out, and none leaves the timed row \
        without its call; emitted:\n{main_rs}"
    );
    let prepare = main_rs
        .find("native_test_front_end_prepare()")
        .expect("the authored preparation call");
    let loop_start = main_rs
        .find("for read in closure_ingest.iter()")
        .expect("the context ingest loop");
    assert!(
        prepare < loop_start,
        "the one authored preparation must precede the ingest loop it hands its front end to; call \
         at {prepare}, loop opens at {loop_start}; emitted:\n{main_rs}"
    );

    let row = context_partition_row(&main_rs);
    assert!(
        row.contains("\"front_end_prepare_nanos\": front_end_nanos,"),
        "the preparation keeps its measured row; emitted row:\n{row}"
    );
    let span_open = main_rs
        .find("let context_started = cpu_mark();")
        .expect("the context stage is spanned");
    let span_close = main_rs
        .find("let front_end_nanos = cpu_span_nanos(context_started);")
        .expect("the preparation span closes");
    assert!(
        span_open < prepare && prepare < span_close,
        "front_end_prepare_nanos must be the span of the authored call; open at {span_open}, call at \
         {prepare}, close at {span_close}; emitted:\n{main_rs}"
    );
}
