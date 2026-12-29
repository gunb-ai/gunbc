//! Run the checks declared by a `CompileFixtureRow`. A fixture that the compiler
//! rejected can satisfy a refusal expectation. A runner that cannot make the
//! requested observation must report it as unobserved.

use super::*;
use crate::gunbc_instruments_multi_module_compile_fixture::{
    self as fixture, CensusCmp, CompileExpectation, CompileFixtureCheck, CompileFixtureRow,
    FixtureAcquisition, RunnerFixtureBody, RunnerFixtureManifest,
};
use crate::v1_interpreter::{InterpContext, Value};

/// Decode through the emitted record. A field lost on the way to wire JSON
/// must not let the runner check a different fixture.
fn decode_fixture_row(ctx: &InterpContext, value: &Value) -> Result<CompileFixtureRow, String> {
    let wire = super::value_to_wire_json(value, ctx)
        .map_err(|cause| format!("the row could not be encoded to wire JSON: {}", cause))?;
    if let Some(place) = wire_departure(ctx, value, &wire, "row") {
        return Err(format!(
            "`{place}` does not reach the wire as the row writes it, so the decoder would read another value in its place"
        ));
    }
    serde_json::from_value::<CompileFixtureRow>(wire).map_err(|cause| {
        format!(
            "the row does not match CompileFixtureRow as the .dag declares it: {}",
            cause
        )
    })
}

fn wire_departure(
    ctx: &InterpContext,
    value: &Value,
    wire: &serde_json::Value,
    place: &str,
) -> Option<String> {
    crate::v1_interpreter::value_depth_guarded(|| {
        let in_fields =
            |fields: &[(_, Value)], sent: &serde_json::Map<String, serde_json::Value>| {
                fields.iter().find_map(|(name, item)| {
                    let name = ctx.resolve(*name);
                    let at = format!("{place}.{name}");
                    match sent.get(&name) {
                        Some(sent) => wire_departure(ctx, item, sent, &at),
                        None => Some(at),
                    }
                })
            };
        match (value, wire) {
            (Value::Str(text), serde_json::Value::String(sent)) if **text == **sent => None,
            (Value::Int(number), serde_json::Value::Number(sent))
                if sent.as_i64() == Some(*number) =>
            {
                None
            }
            (Value::Bool(flag), serde_json::Value::Bool(sent)) if flag == sent => None,
            (Value::List(items), serde_json::Value::Array(sent)) if items.len() == sent.len() => {
                items
                    .iter()
                    .zip(sent)
                    .enumerate()
                    .find_map(|(index, (item, sent))| {
                        wire_departure(ctx, item, sent, &format!("{place}[{index}]"))
                    })
            }
            (Value::Record { fields, .. }, serde_json::Value::Object(sent))
                if fields.len() == sent.len() && !sent.contains_key("_variant") =>
            {
                in_fields(fields, sent)
            }
            (
                Value::Variant {
                    variant_name,
                    fields,
                    ..
                },
                serde_json::Value::Object(sent),
            ) if fields.len() + 1 == sent.len()
                && sent.get("_variant").and_then(|tag| tag.as_str())
                    == Some(ctx.resolve(*variant_name).as_str()) =>
            {
                in_fields(fields, sent)
            }
            _ => Some(place.to_string()),
        }
    })
}

/// THE ONE ARM NAME THIS ROUTE RECOGNIZES. A `test data` declaration of this coproduct is a
/// fixture row and the route owns its verdict; any other value is left to the ordinary
/// claim path untouched. The check is on the evaluated value's OWN type name, so a claim that
/// returns such a row from a function is routed the same way as a data declaration of it: the row
/// is the subject either way.
const COMPILE_FIXTURE_ROW_TYPE: &str = "CompileFixtureRow";

/// Whether this evaluated claim value is a runner-compiled fixture row.
pub(crate) fn is_compile_fixture_row(ctx: &InterpContext, value: &Value) -> bool {
    match value {
        Value::Record { type_name, .. } => ctx.sym_eq(*type_name, COMPILE_FIXTURE_ROW_TYPE),
        _ => false,
    }
}

/// THE VERDICT FOR ONE FIXTURE-ROW CLAIM. Every check must hold; the first failure names itself, so
/// a claim with several checks says which one did not hold rather than only that one did not.
///
/// A refusal is located in the reason the way the claim route's schema asks for: the arm says which
/// class of thing stopped the runner, the detail says where.
pub(crate) fn run_fixture_row_claim(
    ctx: &InterpContext,
    function: &str,
    value: &Value,
) -> ClaimOutcome {
    // THE UNWIND BOUNDARY COVERS THE FIXTURE COMPILE (mgr/operator review of #17579, defect 3).
    //
    // Before this route existed the whole compile sat inside the deleted builtin, which the
    // EVALUATOR called -- so it ran inside `cli_run/claim_execution.rs::run_claim_evaluation`, the
    // seam that turns a host unwind into `ClaimOutcome::Panicked`. Moving the compile out of the
    // program and into the runner moved it out of that catch as well: the row arm of `run_claim`
    // runs AFTER that catch has returned, and there is no catch above `run_claims`, so a panic in
    // the compiler under test unwound out of the whole run -- exit 101, no verdict line for the
    // identity, and nothing downstream of it (terminal ledger, expected-red roster join,
    // disposition TSV) written at all. A row route that reports what the compiler decided must not
    // be able to lose the compiler's own failure, or the run's own record of it.
    //
    // WHAT THIS BOUNDARY SECURES, exactly. (a) CLASSIFICATION: the payload goes to
    // [`super::classify_claim_panic`], the runner's own classifier, so `Panicked` keeps ONE producer
    // -- what the boundary note in `claim_execution.rs` forbids is a site inventing its own
    // could-not-run verdict, and extending the existing classification over work the runner took on
    // is the other side of that rule. (b) A RECEIPT: the identity gets the runner's own
    // `ClaimOutcome::Panicked` and its measured verdict line, instead of the run ending without one.
    // (c) THE PANICKING ROW STOPS: the catch wraps the whole of `run_row_checks`, so no later check
    // of that row is reported as if its compile had happened. It does NOT stop the outer fold --
    // `run_claims` takes the verdict for this identity and continues with the remaining claims, the
    // same as for any other non-verdict outcome.
    match std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
        run_row_checks(ctx, function, value)
    })) {
        Ok(outcome) => outcome,
        Err(payload) => {
            let (payload, payload_kind) = super::classify_claim_panic(payload);
            ClaimOutcome::Panicked {
                payload,
                payload_kind,
            }
        }
    }
}

fn run_row_checks(ctx: &InterpContext, function: &str, value: &Value) -> ClaimOutcome {
    let row = match decode_fixture_row(ctx, value) {
        Ok(row) => row,
        Err(detail) => return malformed_row(function, detail),
    };
    evaluate_row(function, &row)
}

fn malformed_row(function: &str, detail: String) -> ClaimOutcome {
    ClaimOutcome::FixtureCheckRefused {
        cause: FixtureCheckRefusal::RowMalformed {
            decl: function.to_owned(),
            detail,
        },
    }
}

fn evaluate_row(function: &str, row: &CompileFixtureRow) -> ClaimOutcome {
    if row.checks.is_empty() {
        return malformed_row(function, "the row declares no check".to_owned());
    }
    if row.checks.iter().any(|check| {
        matches!(
            check.expectation.as_ref(),
            CompileExpectation::EmittedPathsPresentExpected { paths } if paths.is_empty()
        )
    }) {
        return malformed_row(function, "`EmittedPathsPresentExpected.paths` is empty: a presence obligation that names no path holds on any clean compile and observes nothing; name at least one emitted path".to_owned());
    }
    let mut compiled = ManifestCompiles::new();
    // A disagreement decides the conjunction. Keep looking after a refusal
    // so that an unavailable check cannot hide a disagreement.
    let mut first_refusal = None;
    for (index, check) in row.checks.iter().enumerate() {
        match run_check(check, &mut compiled) {
            CheckVerdict::Held { detail } => {
                if !detail.is_empty() {
                    eprintln!("[fixture-row] claim={function} check={index} verdict=held {detail}");
                }
            }
            CheckVerdict::DidNotHold { detail } => {
                eprintln!(
                    "[fixture-row] claim={function} check={index} verdict=did-not-hold {detail}"
                );
                return ClaimOutcome::Fail;
            }
            CheckVerdict::Refused(cause) => {
                eprintln!(
                    "[fixture-row] claim={function} check={index} verdict=refused cause={} {}",
                    cause.token(),
                    cause
                );
                first_refusal.get_or_insert(cause);
            }
        }
    }
    match first_refusal {
        Some(cause) => ClaimOutcome::FixtureCheckRefused { cause },
        None => ClaimOutcome::Pass,
    }
}

/// A disagreement is evidence about the fixture. A refusal means the
/// runner could not obtain the requested observation.
#[derive(Debug)]
enum CheckVerdict {
    Held { detail: String },
    DidNotHold { detail: String },
    Refused(FixtureCheckRefusal),
}

/// The cache belongs to one row. Manifest equality includes the entry and the
/// ordered module paths and bodies, including the bytes of malformed programs.
type ManifestCompiles = Vec<(Rc<RunnerFixtureManifest>, MultiModuleCompileFixtureOutcome)>;

fn run_check(check: &CompileFixtureCheck, compiled: &mut ManifestCompiles) -> CheckVerdict {
    use CompileExpectation::*;
    let manifest = &check.fixture;
    let expectation = check.expectation.as_ref();
    // Historical declarations can still be decoded. Never read their sources
    // or count an unsupported check as a successful comparison.
    if matches!(
        expectation,
        CensusExpected { .. } | CensusPairExpected { .. }
    ) {
        return CheckVerdict::Refused(FixtureCheckRefusal::RetiredDiagnosticCensus);
    }
    let module_count = manifest.modules.len();
    if module_count == 0 {
        return CheckVerdict::Refused(FixtureCheckRefusal::ManifestNotSingleModule {
            module_count,
        });
    }
    match manifest.acquisition {
        FixtureAcquisition::MeasureArmedSingleSource => run_single_check(manifest, expectation),
        FixtureAcquisition::HermeticRenderedManifest => {
            let arm = match expectation {
                RefusalExpected { .. } => Some("refusal"),
                UnnamedRefusalExpected { .. } => Some("unnamed_refusal"),
                EmittedPathsPresentExpected { .. } => Some("paths"),
                _ => None,
            };
            if let Some(arm) = arm {
                return CheckVerdict::Refused(FixtureCheckRefusal::ManifestArmUnsupported {
                    module_count,
                    arm: arm.to_owned(),
                });
            }
            if let Some((_, result)) = compiled.iter().find(|(key, _)| key == manifest) {
                return check_manifest_result(expectation, result);
            }
            let mut paths = Vec::with_capacity(module_count);
            let mut contents = Vec::with_capacity(module_count);
            for module in manifest.modules.iter() {
                match module.body.as_ref() {
                    RunnerFixtureBody::InlineFixtureContent { content } => {
                        paths.push(module.path.clone());
                        contents.push(content.clone());
                    }
                    RunnerFixtureBody::TreeFileFixtureContent { read_from } => {
                        return CheckVerdict::Refused(
                            FixtureCheckRefusal::MultiModuleTreeFileUnsupported {
                                read_from: read_from.clone(),
                            },
                        );
                    }
                }
            }
            let result = compile_dag_multi_module_fixture(&paths, &contents, &manifest.entry);
            let verdict = check_manifest_result(expectation, &result);
            compiled.push((manifest.clone(), result));
            verdict
        }
    }
}

fn check_manifest_result(
    expectation: &CompileExpectation,
    result: &MultiModuleCompileFixtureOutcome,
) -> CheckVerdict {
    use CompileExpectation::*;
    use MultiModuleCompileFixtureOutcome::*;

    let (module_count, completed, files, blocking) = match result {
        InstrumentRefused { cause } => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CompileRefused {
                cause: cause.clone(),
            });
        }
        CompileRefused {
            module_count,
            diagnostics,
        } => (*module_count, false, 0, diagnostics.len()),
        CompileCompleted {
            module_count,
            emitted_file_contents,
            ..
        } => (*module_count, true, emitted_file_contents.len(), 0),
    };
    match (expectation, result) {
        (ModuleCountExpected { cmp, k }, _) => {
            let holds = match cmp {
                CensusCmp::CountEq => module_count == *k,
                CensusCmp::CountAtLeast => module_count >= *k,
            };
            observed_verdict(
                holds,
                format!("arm=module_count module_count={module_count} cmp={cmp:?} k={k}"),
            )
        }
        (CompletedEmissionExpected, _) => observed_verdict(
            completed && files > 0 && module_count > 0,
            format!(
                "arm=completed_emission completed={completed} module_count={module_count} \
                 emitted_files={files} blocking={blocking}"
            ),
        ),
        (_, CompileRefused { diagnostics, .. }) => {
            CheckVerdict::Refused(FixtureCheckRefusal::CompileRefused {
                cause: format!(
                    "the fixture compile was refused and emitted nothing, so this check \
                     cannot read its result; its blocking diagnostics: {:?}",
                    located_rows(diagnostics)
                ),
            })
        }
        (
            EmittedTextExpected {
                emitted_file,
                includes,
                excludes,
            },
            CompileCompleted {
                emitted_file_contents,
                ..
            },
        ) => check_emitted_text(
            "hermetic_text",
            emitted_file_contents,
            emitted_file,
            includes,
            excludes,
        ),
        (
            ResolvedRustFnsExpected { .. }
            | ResolvedRustFnContainsExpected { .. }
            | ResolvedRustFnLacksExpected { .. },
            CompileCompleted {
                resolved_rust_functions,
                ..
            },
        ) => run_projection_check(expectation, resolved_rust_functions),
        _ => unreachable!("unsupported manifest checks refused before compilation"),
    }
}

fn run_single_check(
    manifest: &RunnerFixtureManifest,
    expectation: &CompileExpectation,
) -> CheckVerdict {
    use CompileExpectation::*;
    if manifest.modules.len() != 1 {
        return CheckVerdict::Refused(FixtureCheckRefusal::ManifestNotSingleModule {
            module_count: manifest.modules.len(),
        });
    }
    let module = &manifest.modules[0];
    if module.path != FIXTURE_SOURCE_PATH || manifest.entry != FIXTURE_SOURCE_PATH {
        return CheckVerdict::Refused(FixtureCheckRefusal::EntryPathNotTheFixturePath {
            entry: manifest.entry.clone(),
            module_path: module.path.clone(),
            fixture_path: FIXTURE_SOURCE_PATH.to_owned(),
        });
    }
    let read_path = match expectation {
        EmittedTextExpected { emitted_file, .. } => Some(emitted_file.as_str()),
        RefusalExpected { rendered_path, .. } | UnnamedRefusalExpected { rendered_path } => {
            Some(rendered_path.as_str())
        }
        EmittedPathsPresentExpected { .. } => None,
        CompletedEmissionExpected
        | ModuleCountExpected { .. }
        | ResolvedRustFnsExpected { .. }
        | ResolvedRustFnContainsExpected { .. }
        | ResolvedRustFnLacksExpected { .. } => {
            return CheckVerdict::Refused(FixtureCheckRefusal::PositiveControlNotHermetic)
        }
        CensusExpected { .. } | CensusPairExpected { .. } => {
            unreachable!("retired before acquisition")
        }
    };
    let from_disk;
    let source = match module.body.as_ref() {
        RunnerFixtureBody::InlineFixtureContent { content } => content,
        RunnerFixtureBody::TreeFileFixtureContent { read_from } => {
            from_disk = match std::fs::read_to_string(process_workspace_root().join(read_from)) {
                Ok(content) => content,
                Err(cause) => {
                    return CheckVerdict::Refused(FixtureCheckRefusal::FixtureFileUnreadable {
                        read_from: read_from.clone(),
                        cause: cause.to_string(),
                    })
                }
            };
            &from_disk
        }
    };
    #[cfg(test)]
    if fixture_compile_panic_probe_armed() {
        panic!("fixture compile panic probe");
    }
    let readout = match compile_fixture_check_readout(source, FIXTURE_SOURCE_PATH, read_path) {
        Ok(readout) => readout,
        Err(refusal) => {
            return CheckVerdict::Refused(FixtureCheckRefusal::CompileRefused {
                cause: refusal.to_string(),
            })
        }
    };
    match (expectation, readout) {
        (
            EmittedTextExpected {
                emitted_file,
                includes,
                excludes,
            },
            FixtureCheckReadout::Compiled { files },
        ) => check_emitted_text("emitted_text", &files, emitted_file, includes, excludes),
        (RefusalExpected { diagnostics, .. }, FixtureCheckReadout::Refused { rows: observed }) => {
            let located = located_rows(&observed);
            let observed: Vec<(String, String)> = observed
                .iter()
                .map(|r| (r.diagnostic_class.clone(), r.subject_name.clone()))
                .collect();
            let expected_pairs: Vec<(String, String)> = diagnostics
                .iter()
                .map(|d| (d.diagnostic_class.clone(), d.subject_name.clone()))
                .collect();
            observed_verdict(
                blocking_sets_match(&expected_pairs, &observed),
                format!("arm=refusal expected={expected_pairs:?} observed={located:?}"),
            )
        }
        // The compile decided the opposite of what the row states: a refusal that did not fire, or
        // text expected from a compile that refused. Both are observations, and both did not hold.
        (EmittedTextExpected { emitted_file, .. }, FixtureCheckReadout::Refused { rows }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=emitted_text expected=accepted refused={:?} emitted_file={emitted_file}",
                    located_rows(&rows)
                ),
            }
        }
        (UnnamedRefusalExpected { .. }, FixtureCheckReadout::Refused { rows }) => {
            // The row asserted only that the compile is refused, and it was. The rows that refused
            // it are printed, because they are what the author of the located expectation reads.
            CheckVerdict::Held {
                detail: format!("arm=unnamed_refusal observed={:?}", located_rows(&rows)),
            }
        }
        (UnnamedRefusalExpected { .. }, FixtureCheckReadout::Compiled { files }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                "arm=unnamed_refusal expected=refused observed=clean_compile emitted={} file(s)",
                files.len()
            ),
            }
        }
        (RefusalExpected { diagnostics, .. }, FixtureCheckReadout::Compiled { files }) => {
            let expected_blocking: Vec<(String, String)> = diagnostics
                .iter()
                .map(|d| (d.diagnostic_class.clone(), d.subject_name.clone()))
                .collect();
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=refusal expected=refused observed=clean_compile emitted={} file(s) \
                     expected_blocking={expected_blocking:?}",
                    files.len()
                ),
            }
        }
        // THE PRESENCE ARM: read the emitted-file list WHOLE from the SAME route compile, and ask
        // only whether every named path was emitted. A clean compile that omitted one is a
        // `DidNotHold` -- the compile answered and the row is wrong -- never the `ReadPathNotEmitted`
        // refusal the text arm raises for a name that may simply be misspelled. A compile that
        // refused is also `DidNotHold`: it rendered no body, so the obligation "the route renders
        // this body" is not met; failing closed toward red is correct for a claim whose subject IS the
        // render, and keeps an unobserved leg from counting on neither side.
        (EmittedPathsPresentExpected { paths }, FixtureCheckReadout::Compiled { files }) => {
            let missing: Vec<&String> = paths
                .iter()
                .filter(|wanted| !files.iter().any(|(path, _)| path == *wanted))
                .collect();
            if missing.is_empty() {
                CheckVerdict::Held {
                    detail: format!(
                        "arm=paths_present expected={paths:?} emitted={} file(s)",
                        files.len()
                    ),
                }
            } else {
                CheckVerdict::DidNotHold {
                    detail: format!(
                        "arm=paths_present missing={missing:?} emitted={} file(s) observed={:?}",
                        files.len(),
                        files
                            .iter()
                            .map(|(path, _)| path.clone())
                            .collect::<Vec<String>>()
                    ),
                }
            }
        }
        (EmittedPathsPresentExpected { paths }, FixtureCheckReadout::Refused { rows }) => {
            CheckVerdict::DidNotHold {
                detail: format!(
                    "arm=paths_present expected=clean_compile_emitting={paths:?} refused={:?}",
                    located_rows(&rows)
                ),
            }
        }
        _ => unreachable!("only single-source expectations reach the readout"),
    }
}

// A missing path is a harness refusal. A misspelling must never count as a discriminating red.
fn check_emitted_text(
    arm: &str,
    files: &[(String, String)],
    emitted_file: &str,
    includes: &im::Vector<String>,
    excludes: &im::Vector<String>,
) -> CheckVerdict {
    let Some((_, content)) = files.iter().find(|(path, _)| path == emitted_file) else {
        return CheckVerdict::Refused(FixtureCheckRefusal::ReadPathNotEmitted {
            read_path: emitted_file.to_string(),
            emitted: files.iter().map(|(p, _)| p.clone()).collect(),
        });
    };
    if emitted_text_matches(content, includes, excludes) {
        CheckVerdict::Held {
            detail: String::new(),
        }
    } else {
        let missing: Vec<&String> = includes
            .iter()
            .filter(|needle| !content.contains(needle.as_str()))
            .collect();
        let present: Vec<&String> = excludes
            .iter()
            .filter(|needle| content.contains(needle.as_str()))
            .collect();
        CheckVerdict::DidNotHold {
            detail: format!(
                "arm={arm} emitted_file={emitted_file} missing_include={missing:?} \
                 present_exclude={present:?}"
            ),
        }
    }
}

/// A missing declaration means that there is no signature to compare.
fn run_projection_check(
    expectation: &CompileExpectation,
    signatures: &ResolvedRustFunctions,
) -> CheckVerdict {
    use CompileExpectation::*;
    let (owner_module, declaration_name) = match expectation {
        ResolvedRustFnsExpected {
            owner_module,
            declaration_name,
            ..
        }
        | ResolvedRustFnContainsExpected {
            owner_module,
            declaration_name,
            ..
        }
        | ResolvedRustFnLacksExpected {
            owner_module,
            declaration_name,
            ..
        } => (owner_module, declaration_name),
        _ => unreachable!("projection checks require a signature expectation"),
    };
    let lookup = fixture::resolved_rust_fn_lookup(
        signatures.clone(),
        owner_module.clone(),
        declaration_name.clone(),
    );
    let fixture::ResolvedRustFnLookup::ResolvedRustFnFound { signature } = lookup.as_ref() else {
        return CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent {
            owner_module: owner_module.clone(),
            declaration_name: declaration_name.clone(),
        });
    };
    let params = &signature.ordered_parameter_names;
    match expectation {
        ResolvedRustFnsExpected { ordered_parameter_names, .. } => observed_verdict(
            params == ordered_parameter_names,
            format!(
                "arm=resolved_rust_fn_fns_expected owner={owner_module} declaration={declaration_name} \
                 observed_params={params:?} expected_params={ordered_parameter_names:?}"
            ),
        ),
        ResolvedRustFnContainsExpected { parameter_name, .. }
        | ResolvedRustFnLacksExpected { parameter_name, .. } => {
            let required = matches!(expectation, ResolvedRustFnContainsExpected { .. });
            let arm = if required {
                "resolved_rust_fn_contains_expected"
            } else {
                "resolved_rust_fn_lacks_expected"
            };
            let contains = fixture::resolved_rust_fn_has_parameter(
                signature.clone(),
                parameter_name.clone(),
            );
            observed_verdict(
                contains == required,
                format!(
                    "arm={arm} owner={owner_module} declaration={declaration_name} \
                     parameter={parameter_name:?} observed_params={params:?} observed_contains={contains}"
                ),
            )
        }
        _ => unreachable!("projection checks require a signature expectation"),
    }
}

fn observed_verdict(held: bool, detail: String) -> CheckVerdict {
    if held {
        CheckVerdict::Held { detail }
    } else {
        CheckVerdict::DidNotHold { detail }
    }
}

/// THE OBSERVED BLOCKING ROWS RENDERED FOR A VERDICT LINE: each as the pair an expectation names,
/// followed by where the compiler located it and what it said. The pair is what comparison uses;
/// the rest is what an author reads to tell a fixture's own refusal from one its imports carry.
fn located_rows(rows: &[super::emit_host::FixtureBlockingRow]) -> Vec<String> {
    rows.iter()
        .map(super::emit_host::FixtureBlockingRow::located)
        .collect()
}

fn blocking_sets_match(expected: &[(String, String)], observed: &[(String, String)]) -> bool {
    let normalized = |rows: &[(String, String)]| {
        let mut normalized_rows: Vec<(String, String)> = rows.to_vec();
        normalized_rows.sort();
        normalized_rows.dedup();
        normalized_rows
    };
    normalized(expected) == normalized(observed)
}

fn emitted_text_matches(
    content: &str,
    includes: &im::Vector<String>,
    excludes: &im::Vector<String>,
) -> bool {
    includes
        .iter()
        .all(|needle| content.contains(needle.as_str()))
        && excludes
            .iter()
            .all(|needle| !content.contains(needle.as_str()))
}

// THE SEAM THE UNWIND-BOUNDARY CONTROL ARMS. Test-only: `#[cfg(test)]` means it is not in a built
// binary, there is no `.dag` spelling of it, and no claim can turn it on.
#[cfg(test)]
thread_local! {
    static FIXTURE_COMPILE_PANIC_PROBE: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

#[cfg(test)]
fn fixture_compile_panic_probe_armed() -> bool {
    FIXTURE_COMPILE_PANIC_PROBE.with(|probe| probe.get())
}

#[cfg(test)]
fn set_fixture_compile_panic_probe(armed: bool) {
    FIXTURE_COMPILE_PANIC_PROBE.with(|probe| probe.set(armed));
}

#[cfg(test)]
mod unwind_boundary_tests {
    use super::{
        is_compile_fixture_row, run_fixture_row_claim, run_row_checks,
        set_fixture_compile_panic_probe,
    };
    use crate::v1_compiler_compile::SourceFile;
    use crate::v1_interpreter::{list_value, ExecutionMode, InterpContext, Value};
    use crate::v1_rt::RcStr;
    use std::rc::Rc;

    /// A context over the smallest program that declares the sum types the row names, because the
    /// route encodes each variant by its loaded declaration. The row itself is handed in as data;
    /// the boundary is about the compile the route runs, not about how the row was authored.
    fn probe_ctx() -> InterpContext {
        let result =
            crate::v1_compiler_compile::compile_to_resolved(Rc::new(im::vector![Rc::new(
                SourceFile {
                    path: "fixture/row_boundary.dag".to_string(),
                    content: "module fixture.row_boundary\n\n\
                              type RunnerFixtureBody = InlineFixtureContent { content: String }\n\n\
                              type FixtureAcquisition = MeasureArmedSingleSource | HermeticRenderedManifest\n\n\
                              type CompileExpectation = UnnamedRefusalExpected { rendered_path: String }\n\n\
                              fn probe() -> Int { 1 }\n"
                        .to_string(),
                }
            )]));
        let graph = result.graph.as_ref().expect("fixture graph");
        InterpContext::new(
            graph,
            result.source_indices.clone(),
            ExecutionMode::Hermetic,
        )
    }

    /// ONE UNNAMED-REFUSAL CHECK, built as the evaluator would build it: one module entering the
    /// compile at `test.dag`, expected to be refused, rendering `src/probe.rs`.
    fn probe_row(ctx: &InterpContext) -> Value {
        let str = |s: &str| Value::Str(RcStr::from(s));
        let fields = |pairs: Vec<(&str, Value)>| {
            Rc::new(
                pairs
                    .into_iter()
                    .map(|(name, value)| (ctx.sym(name), value))
                    .collect::<Vec<_>>(),
            )
        };
        let body = Value::Variant {
            type_name: ctx.sym("RunnerFixtureBody"),
            variant_name: ctx.sym("InlineFixtureContent"),
            fields: fields(vec![(
                "content",
                str("module probe.boundary\n\nfn f() -> Int { 1 }\n"),
            )]),
        };
        let module = Value::Record {
            type_name: ctx.sym("RunnerFixtureModule"),
            fields: fields(vec![("path", str("test.dag")), ("body", body)]),
        };
        let acquisition = Value::Variant {
            type_name: ctx.sym("FixtureAcquisition"),
            variant_name: ctx.sym("MeasureArmedSingleSource"),
            fields: fields(vec![]),
        };
        let fixture = Value::Record {
            type_name: ctx.sym("RunnerFixtureManifest"),
            fields: fields(vec![
                ("modules", list_value(vec![module])),
                ("entry", str("test.dag")),
                ("acquisition", acquisition),
            ]),
        };
        let expectation = Value::Variant {
            type_name: ctx.sym("CompileExpectation"),
            variant_name: ctx.sym("UnnamedRefusalExpected"),
            fields: fields(vec![("rendered_path", str("src/probe.rs"))]),
        };
        let check = Value::Record {
            type_name: ctx.sym("CompileFixtureCheck"),
            fields: fields(vec![("fixture", fixture), ("expectation", expectation)]),
        };
        Value::Record {
            type_name: ctx.sym("CompileFixtureRow"),
            fields: fields(vec![("checks", list_value(vec![check]))]),
        }
    }

    /// THE CONTROL. The route runs the compile; when the compile unwinds, the claim reaches the
    /// runner as the runner's OWN classified panic -- not as an unwind out of the claim route, and
    /// not as a verdict about the fixture. Delete the `catch_unwind` in `run_fixture_row_claim` and
    /// this test does not fail an assertion, it unwinds the test: which is the regression, measured.
    #[test]
    fn a_panicking_fixture_compile_reaches_the_runner_as_a_classified_panic() {
        let ctx = probe_ctx();
        let row = probe_row(&ctx);
        assert!(
            is_compile_fixture_row(&ctx, &row),
            "the probe row must be the shape the route claims to own, or this controls nothing"
        );
        set_fixture_compile_panic_probe(true);
        let outcome = run_fixture_row_claim(&ctx, "w_probe_boundary", &row);
        let classified = match &outcome {
            super::ClaimOutcome::Panicked {
                payload,
                payload_kind,
            } => Ok((payload.clone(), payload_kind.token())),
            other => Err(format!("{other:?}")),
        };
        set_fixture_compile_panic_probe(false);
        let (payload, token) =
            classified.expect("the panicking compile must reach a Panicked outcome");
        assert_eq!(token, "string_payload", "a &str payload is the string arm");
        assert!(
            payload.contains("fixture compile panic probe"),
            "the payload text survives the classification: {payload}"
        );
    }

    /// THE MIRROR, SO THE CONTROL ABOVE IS NOT CATCHING ITS OWN TEST HARNESS. The same call WITHOUT
    /// the boundary's catch unwinds for real: the panic is in the route's compile seam, not in the
    /// test's construction of the row.
    #[test]
    fn the_same_unwind_reaches_the_runner_only_because_the_boundary_catches_it() {
        let ctx = probe_ctx();
        let row = probe_row(&ctx);
        set_fixture_compile_panic_probe(true);
        let escaped = std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| {
            run_row_checks(&ctx, "w_probe_boundary", &row)
        }));
        set_fixture_compile_panic_probe(false);
        assert!(
            escaped.is_err(),
            "without the boundary the row execution unwinds; if this reads Ok the panic seam never \
             fired and the control above proves nothing"
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pair(class: &str, subject: &str) -> (String, String) {
        (class.to_string(), subject.to_string())
    }

    /// THE RED CONTROL OF THE REFUSAL ARM, MEASURED ON THE COMPARISON ITSELF. A fixture whose
    /// expected refusal does not fire, or fires a DIFFERENT refusal, must not read held -- and the
    /// state that makes that authorable is membership ("is my expected row among them?"), which
    /// reads held for both. So the comparison is set equality, and these four cases are the whole
    /// partition it has to get right: agreement, the wall absent, the wall replaced, the wall plus a
    /// stranger.
    #[test]
    fn a_refusal_expectation_holds_only_on_the_exact_blocking_set() {
        let expected = vec![pair("MethodNotFound", "probe")];
        // Agreement.
        assert!(blocking_sets_match(&expected, &expected));
        // A repeat of one located refusal is the same fact stated twice.
        assert!(blocking_sets_match(
            &expected,
            &[
                pair("MethodNotFound", "probe"),
                pair("MethodNotFound", "probe")
            ]
        ));
        // THE WALL DID NOT FIRE: a clean compile is not a refusal, and here the caller has already
        // separated that arm (it never reaches this function with an empty observed set from a
        // Compiled readout), but an empty blocking population must not match a stated refusal.
        assert!(!blocking_sets_match(&expected, &[]));
        // THE WALL FIRED FOR A DIFFERENT REASON -- the class moved.
        assert!(!blocking_sets_match(
            &expected,
            &[pair("FieldNotFound", "probe")]
        ));
        // ...or the subject moved, which the old Bool could not tell apart from agreement.
        assert!(!blocking_sets_match(
            &expected,
            &[pair("MethodNotFound", "other")]
        ));
        // THE WALL FIRED ALONGSIDE A STRANGER: a closure that started refusing is a change in what
        // the fixture proves, not noise to ignore.
        assert!(!blocking_sets_match(
            &expected,
            &[
                pair("MethodNotFound", "probe"),
                pair("UnresolvedType", "std.gone")
            ]
        ));
    }

    /// WHY `UnnamedRefusalExpected` IS AN ARM AND NOT `RefusalExpected { diagnostics: [] }`. The
    /// located arm compares SETS, so an expected set of zero rows matches nothing a refused compile
    /// can report -- it is unsatisfiable, and a claim that meant "this compile is refused" would sit
    /// red forever. The unnamed arm is the one that means it, and a clean compile goes red on it
    /// (the `arm=unnamed_refusal` line of `run_check`). This test pins the unsatisfiability, because
    /// replacing the arm with an empty located list is otherwise a silent one-line edit.
    #[test]
    fn a_located_refusal_expectation_with_no_rows_can_never_hold() {
        assert!(!blocking_sets_match(
            &[],
            &[pair("DeclaredTypeNotInhabited", "probe")]
        ));
        assert!(!blocking_sets_match(
            &[],
            &[pair("UnresolvedType", "std.gone")]
        ));
        // And the only set the empty expectation matches is a compile that reported no blocking row
        // at all -- which the caller routes to `Compiled`, never here.
        assert!(blocking_sets_match(&[], &[]));
    }

    /// THE POSITIVE AND NEGATIVE TEXT ARMS, including the pair that the deleted builtin's single
    /// `Bool` conflated with both: an assertion set that is empty on both sides is satisfied by ANY
    /// emitted text, so an accepted row with nothing to say reads held. That is the row author's
    /// choice on an accepted arm (the compile already had to be clean to reach here), and these
    /// lines record it rather than pretend the instrument catches it.
    #[test]
    fn an_emitted_text_expectation_reads_includes_and_excludes_over_the_one_file() {
        let content = "fn probe() { v1_rt::string_length(&s) }";
        let includes = |needles: &[&str]| -> im::Vector<String> {
            needles.iter().map(|s| s.to_string()).collect()
        };
        assert!(emitted_text_matches(
            content,
            &includes(&["v1_rt::string_length(&"]),
            &includes(&["v2_std_algebra::length("])
        ));
        // The include missing: did not hold.
        assert!(!emitted_text_matches(
            content,
            &includes(&["v2_std_algebra::length("]),
            &im::Vector::new()
        ));
        // The exclude present: did not hold, even with everything else true -- this is the arm that
        // makes an emission regression visible rather than a compile that merely still runs.
        assert!(!emitted_text_matches(
            content,
            &includes(&["fn probe"]),
            &includes(&["string_length"])
        ));
    }

    /// A FIXTURE THE RUNNER CANNOT COMPILE IS THE RUNNER'S REFUSAL, NOT A VERDICT ABOUT THE
    /// SUBJECT. The distinction the red control turns on: `Pass` and `Fail` are both observations of
    /// the compile's decision, and every arm below is the runner saying it never got one. Folding a
    /// refusal into either -- `Fail` most of all, since an expected-red enrollment AGREES with a
    /// `Fail` -- is what would let a fixture nobody compiled read as evidence.
    #[test]
    fn a_runner_refusal_is_never_reported_as_a_verdict() {
        for cause in [
            FixtureCheckRefusal::RowMalformed {
                decl: "a_claim".to_string(),
                detail: "the row declares no check".to_string(),
            },
            FixtureCheckRefusal::ManifestNotSingleModule { module_count: 2 },
            FixtureCheckRefusal::EntryPathNotTheFixturePath {
                entry: "src/elsewhere.dag".to_string(),
                module_path: "src/elsewhere.dag".to_string(),
                fixture_path: FIXTURE_SOURCE_PATH.to_string(),
            },
            FixtureCheckRefusal::FixtureFileUnreadable {
                read_from: "fixtures/absent.dag".to_string(),
                cause: "No such file or directory".to_string(),
            },
            FixtureCheckRefusal::ReadPathNotEmitted {
                read_path: "src/typo.rs".to_string(),
                emitted: vec!["src/real.rs".to_string()],
            },
            FixtureCheckRefusal::CompileRefused {
                cause: "fixture closure refused by the closure authority: unreadable".to_string(),
            },
            FixtureCheckRefusal::RetiredDiagnosticCensus,
            FixtureCheckRefusal::MultiModuleTreeFileUnsupported {
                read_from: "fixtures/absent.dag".to_string(),
            },
        ] {
            let outcome = ClaimOutcome::FixtureCheckRefused { cause };
            assert!(
                !matches!(outcome, ClaimOutcome::Pass | ClaimOutcome::Fail),
                "a runner refusal must not carry a verdict about the subject"
            );
            // And it reads as the route's own kind, which the fold reports as UNOBSERVED.
            assert_eq!(claim_outcome_kind(&outcome), "FixtureCheckRefused");
        }
    }

    #[test]
    fn a_refusal_never_masks_a_later_disagreement_in_the_conjunction() {
        let clean = manifest(CLEAN);
        let unsupported = fixture::row_refused(clean.clone(), "m.rs".into());
        let retired = fixture::row_census(clean.clone(), Rc::new(im::Vector::new()));
        let agreed = fixture::row_completed_emission(clean.clone());
        let disagreed = fixture::row_module_count(clean, fixture::cmp_eq(), 2);
        let run = |checks| evaluate_row("conjunction", &fixture::rows_all(Rc::new(checks)));
        assert!(matches!(
            run(im::vector![unsupported.clone(), disagreed.clone()]),
            ClaimOutcome::Fail
        ));
        assert!(matches!(
            run(im::vector![agreed.clone(), disagreed, unsupported.clone()]),
            ClaimOutcome::Fail
        ));
        assert!(matches!(
            run(im::vector![unsupported, retired]),
            ClaimOutcome::FixtureCheckRefused {
                cause: FixtureCheckRefusal::ManifestArmUnsupported { .. },
            }
        ));
        assert!(matches!(
            run(im::vector![agreed.clone(), agreed]),
            ClaimOutcome::Pass
        ));
    }

    fn projection_fns(owner: &str, declaration: &str, params: Vec<String>) -> CompileExpectation {
        CompileExpectation::ResolvedRustFnsExpected {
            owner_module: owner.to_string(),
            declaration_name: declaration.to_string(),
            ordered_parameter_names: Rc::new(im::Vector::from(params)),
        }
    }

    fn projection_contains(owner: &str, declaration: &str, parameter: &str) -> CompileExpectation {
        CompileExpectation::ResolvedRustFnContainsExpected {
            owner_module: owner.to_string(),
            declaration_name: declaration.to_string(),
            parameter_name: parameter.to_string(),
        }
    }

    fn projection_lacks(owner: &str, declaration: &str, parameter: &str) -> CompileExpectation {
        CompileExpectation::ResolvedRustFnLacksExpected {
            owner_module: owner.to_string(),
            declaration_name: declaration.to_string(),
            parameter_name: parameter.to_string(),
        }
    }

    #[test]
    fn projection_pins_ordered_parameter_names_and_refuses_an_absent_declaration() {
        let sig = super::ResolvedRustFnSignature {
            owner_module: "m".to_string(),
            declaration_name: "f".to_string(),
            ordered_parameter_names: Rc::new(im::vector!["x".to_string(), "y".to_string()]),
        };
        let obs = Rc::new(im::vector![Rc::new(sig)]);
        assert!(matches!(
            run_projection_check(
                &projection_fns("m", "f", vec!["x".to_string(), "y".to_string()]),
                &obs
            ),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check(
            &projection_fns("m", "f", vec!["y".to_string(), "x".to_string()]),
            &obs,
        ) {
            CheckVerdict::DidNotHold { detail } => {
                assert!(
                    detail.contains("observed_params"),
                    "the did-not-hold must print the observed vs expected order: {detail}"
                );
            }
            other => panic!("a wrong parameter ORDER must be did-not-hold, got {other:?}"),
        }
        match run_projection_check(&projection_fns("m", "absent", Vec::new()), &obs) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => {
                panic!("an absent (owner, declaration) must be the typed refusal, got {other:?}")
            }
        }
        // THE OWNER IS LOAD-BEARING: a right declaration NAME under the WRONG OWNER must be the typed
        // refusal, not a held match. The lookup keys on BOTH `owner_module` and `declaration_name`; a
        // projection keyed only on the name would green this, letting a name collision across modules
        // pass as the signature of the named owner. Only `(m, f)` exists, so `(not_m, f)` is absent.
        match run_projection_check(
            &projection_fns("not_m", "f", vec!["x".to_string(), "y".to_string()]),
            &obs,
        ) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => {
                panic!("a right name under a wrong owner must be the typed refusal, got {other:?}")
            }
        }
        // CONTAINMENT is membership of the ONE named parameter, independent of the rest of the list:
        // `Contains("x")` HELD (x is present) while `Contains("z")` is DID-NOT-HOLD (z is absent), and
        // an incidental extra parameter would not flip `Contains("x")`. The `Lacks` form is its dual.
        assert!(matches!(
            run_projection_check(&projection_contains("m", "f", "x"), &obs),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check(&projection_contains("m", "f", "z"), &obs) {
            CheckVerdict::DidNotHold { detail } => {
                assert!(
                    detail.contains("observed_contains=false"),
                    "the did-not-hold must record that the named parameter is absent: {detail}"
                );
            }
            other => panic!("a contained-absent parameter must be did-not-hold, got {other:?}"),
        }
        assert!(matches!(
            run_projection_check(&projection_lacks("m", "f", "z"), &obs),
            CheckVerdict::Held { .. }
        ));
        match run_projection_check(&projection_lacks("m", "f", "x"), &obs) {
            CheckVerdict::DidNotHold { .. } => {}
            other => {
                panic!("a parameter that is present must make lacks did-not-hold, got {other:?}")
            }
        }
        // FAIL-CLOSED: the `Lacks` form on an ABSENT row is the typed refusal, never a did-not-hold and
        // never held — a missing row must not green a "lacks parameter" red (the collision fail-open).
        match run_projection_check(&projection_lacks("m", "absent", "anything"), &obs) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => panic!("lacks on an absent row must be the typed refusal, got {other:?}"),
        }
        match run_projection_check(&projection_contains("m", "absent", "anything"), &obs) {
            CheckVerdict::Refused(FixtureCheckRefusal::ProjectionDeclarationAbsent { .. }) => {}
            other => panic!("contains on an absent row must be the typed refusal, got {other:?}"),
        }
    }

    fn manifest(source: &str) -> Rc<RunnerFixtureManifest> {
        fixture::manifest_fixture(
            Rc::new(im::vector![fixture::inline_fixture_module_at(
                "m.dag".into(),
                source.into()
            )]),
            "m.dag".into(),
        )
    }

    const CLEAN: &str = "module m\n\nfn keep(x: Int) -> Int { x }\n";
    const BAD: &str = "module m\n\nfn keep(x: Int) -> Int { missing_value }\n";

    #[test]
    fn retired_checks_are_unobserved_before_reading_either_operand() {
        let unreadable = fixture::single_module_fixture(fixture::tree_file_fixture_module(
            "fixtures/absent.dag".into(),
        ));
        let mut compiled = ManifestCompiles::new();
        for fixture in [unreadable, manifest(CLEAN)] {
            for row in [
                fixture::row_census(fixture.clone(), Rc::new(im::Vector::new())),
                fixture::row_census_pair(
                    fixture.clone(),
                    BAD.into(),
                    fixture::census_relation_histograms_equal(),
                ),
            ] {
                let wire = serde_json::to_value(row).unwrap();
                let decoded: CompileFixtureRow = serde_json::from_value(wire).unwrap();
                assert!(matches!(
                    run_check(&decoded.checks[0], &mut compiled),
                    CheckVerdict::Refused(FixtureCheckRefusal::RetiredDiagnosticCensus)
                ));
                let outcome = evaluate_row("retired", &decoded);
                assert!(matches!(
                    outcome,
                    ClaimOutcome::FixtureCheckRefused {
                        cause: FixtureCheckRefusal::RetiredDiagnosticCensus
                    }
                ));
            }
        }
        assert!(compiled.is_empty());
    }

    #[test]
    fn a_retired_check_cannot_make_a_mixed_row_pass_or_hide_a_disagreement() {
        let retired = fixture::row_census(manifest(CLEAN), Rc::new(im::Vector::new()));
        let mixed = |n| {
            fixture::rows_all(Rc::new(im::vector![
                retired.clone(),
                fixture::row_module_count(manifest(CLEAN), fixture::cmp_eq(), n),
            ]))
        };
        assert!(matches!(
            evaluate_row("mixed", &mixed(1)),
            ClaimOutcome::FixtureCheckRefused {
                cause: FixtureCheckRefusal::RetiredDiagnosticCensus,
            }
        ));
        assert!(matches!(
            evaluate_row("mixed", &mixed(2)),
            ClaimOutcome::Fail
        ));
    }

    #[test]
    fn file_presence_requires_a_clean_compile_and_every_named_path() {
        let check = |source: &str, second: &str| {
            let fixture =
                fixture::single_module_fixture(fixture::inline_fixture_module(source.into()));
            let paths = Rc::new(im::vector!["src/m.rs".into(), second.into()]);
            evaluate_row("paths", &fixture::row_with_emitted_paths(fixture, paths))
        };
        assert!(matches!(check(CLEAN, "src/lib.rs"), ClaimOutcome::Pass));
        assert!(matches!(check(CLEAN, "src/absent.rs"), ClaimOutcome::Fail));
        assert!(matches!(check(BAD, "src/lib.rs"), ClaimOutcome::Fail));
    }

    #[test]
    fn an_empty_row_or_presence_check_still_refuses_before_any_compile() {
        for row in [
            fixture::compile_fixture_row(Rc::new(im::Vector::new())),
            fixture::row_with_emitted_paths(manifest(CLEAN), Rc::new(im::Vector::new())),
        ] {
            assert!(matches!(
                evaluate_row("empty", &row),
                ClaimOutcome::FixtureCheckRefused {
                    cause: FixtureCheckRefusal::RowMalformed { .. },
                }
            ));
        }
    }

    #[test]
    fn the_manifest_operand_interning_is_structurally_injective() {
        let mut cache = ManifestCompiles::new();
        let wrap = |modules, entry: &str| {
            fixture::row_completed_emission(fixture::manifest_fixture(
                Rc::new(modules),
                entry.into(),
            ))
        };
        let a = fixture::inline_fixture_module_at("m.dag".into(), CLEAN.into());
        let b = fixture::inline_fixture_module_at(
            "other.dag".into(),
            "module other\n\ndata flag: Bool = true\n".into(),
        );
        for row in [
            wrap(im::vector![a.clone(), b.clone()], "m.dag"),
            wrap(im::vector![b.clone(), a.clone()], "m.dag"),
            wrap(im::vector![a.clone(), b.clone()], "other.dag"),
            fixture::row_completed_emission(manifest(CLEAN)),
            fixture::row_completed_emission(manifest(BAD)),
        ] {
            run_check(&row.checks[0], &mut cache);
        }
        assert_eq!(cache.len(), 5);
        let again = fixture::row_module_count(manifest(CLEAN), fixture::cmp_eq(), 1);
        assert!(matches!(
            run_check(&again.checks[0], &mut cache),
            CheckVerdict::Held { .. }
        ));
        assert_eq!(cache.len(), 5);
    }

    #[test]
    fn an_empty_manifest_gets_a_typed_refusal_not_a_panic() {
        let empty = fixture::manifest_fixture(Rc::new(im::Vector::new()), "entry".into());
        let row = fixture::row_completed_emission(empty);
        assert!(matches!(
            evaluate_row("empty", &row),
            ClaimOutcome::FixtureCheckRefused {
                cause: FixtureCheckRefusal::ManifestNotSingleModule { module_count: 0 },
            }
        ));
    }

    #[test]
    fn unsupported_multi_module_arms_refuse_without_registering_a_partial_operand() {
        let mut compiled = ManifestCompiles::new();
        let tree = fixture::tree_file_fixture_module("absent.dag".into());
        let first = fixture::inline_fixture_module_at("m.dag".into(), CLEAN.into());
        let fixture = fixture::manifest_fixture(Rc::new(im::vector![first, tree]), "m.dag".into());
        let row = fixture::row_completed_emission(fixture);
        assert!(matches!(
            run_check(&row.checks[0], &mut compiled),
            CheckVerdict::Refused(FixtureCheckRefusal::MultiModuleTreeFileUnsupported { .. })
        ));
        for row in [
            fixture::row_refused(manifest(CLEAN), "m.rs".into()),
            fixture::row_refused_named(manifest(CLEAN), "m.rs".into(), Rc::new(im::Vector::new())),
            fixture::row_with_emitted_paths(manifest(CLEAN), Rc::new(im::vector!["m.rs".into()])),
        ] {
            assert!(matches!(
                run_check(&row.checks[0], &mut compiled),
                CheckVerdict::Refused(FixtureCheckRefusal::ManifestArmUnsupported { .. })
            ));
        }
        assert!(compiled.is_empty());
    }

    #[test]
    fn a_manifest_the_host_refuses_projects_to_not_runnable() {
        let repeated = fixture::inline_fixture_module_at("m.dag".into(), CLEAN.into());
        let duplicate = fixture::manifest_fixture(
            Rc::new(im::vector![repeated.clone(), repeated]),
            "m.dag".into(),
        );
        let row = fixture::row_module_count(duplicate, fixture::cmp_eq(), 0);
        match evaluate_row("duplicate", &row) {
            ClaimOutcome::FixtureCheckRefused {
                cause: FixtureCheckRefusal::CompileRefused { cause },
            } => {
                assert!(cause.contains("supplied twice"), "{cause}")
            }
            other => panic!("expected a manifest refusal, got {other:?}"),
        }
    }

    #[test]
    fn an_empty_or_incomplete_emission_does_not_pass_a_positive_control() {
        let result = |module_count, emitted_file_contents| {
            MultiModuleCompileFixtureOutcome::CompileCompleted {
                module_count,
                emitted_file_contents,
                resolved_rust_functions: Rc::new(im::Vector::new()),
            }
        };
        for outcome in [
            result(0, vec![("m.rs".into(), "fn keep() {}".into())]),
            result(1, vec![]),
        ] {
            assert!(matches!(
                check_manifest_result(&CompileExpectation::CompletedEmissionExpected, &outcome),
                CheckVerdict::DidNotHold { .. }
            ));
        }
        assert!(matches!(
            evaluate_row("broken", &fixture::row_completed_emission(manifest(BAD))),
            ClaimOutcome::Fail
        ));
        assert!(matches!(
            evaluate_row("clean", &fixture::row_completed_emission(manifest(CLEAN))),
            ClaimOutcome::Pass
        ));
    }

    #[test]
    fn hermetic_text_reads_the_rendered_bytes_from_the_same_outcome() {
        let mut cache = ManifestCompiles::new();
        let compile = fixture::row_completed_emission(manifest(CLEAN));
        assert!(matches!(
            run_check(&compile.checks[0], &mut cache),
            CheckVerdict::Held { .. }
        ));
        let MultiModuleCompileFixtureOutcome::CompileCompleted {
            emitted_file_contents,
            ..
        } = &cache[0].1
        else {
            panic!("no files")
        };
        let path = emitted_file_contents
            .iter()
            .find(|(_, text)| text.contains("fn keep("))
            .expect("emitted function")
            .0
            .clone();
        for (needle, holds) in [("fn keep(", true), ("absent_fn", false)] {
            let row = fixture::row_with_emitted_text(
                manifest(CLEAN),
                path.clone(),
                Rc::new(im::vector![needle.into()]),
                Rc::new(im::Vector::new()),
            );
            let actual = run_check(&row.checks[0], &mut cache);
            assert!(
                matches!(
                    (&actual, holds),
                    (CheckVerdict::Held { .. }, true) | (CheckVerdict::DidNotHold { .. }, false)
                ),
                "{actual:?}"
            );
        }
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn a_refused_hermetic_compile_reports_compile_refused_with_the_blocking_diagnostics() {
        let mut cache = ManifestCompiles::new();
        for row in [
            fixture::row_with_emitted_text(
                manifest(BAD),
                "m.rs".into(),
                Rc::new(im::Vector::new()),
                Rc::new(im::Vector::new()),
            ),
            fixture::row_resolved_rust_fn_containing(
                manifest(BAD),
                "m".into(),
                "keep".into(),
                "x".into(),
            ),
        ] {
            match run_check(&row.checks[0], &mut cache) {
                CheckVerdict::Refused(FixtureCheckRefusal::CompileRefused { cause }) => {
                    assert!(cause.contains("missing_value"), "{cause}");
                }
                other => panic!("missing compile refusal: {other:?}"),
            }
        }
        assert_eq!(cache.len(), 1);
    }

    #[test]
    fn a_completed_hermetic_compile_still_reports_its_own_harness_error() {
        let row = fixture::row_with_emitted_text(
            manifest(CLEAN),
            "absent.rs".into(),
            Rc::new(im::Vector::new()),
            Rc::new(im::Vector::new()),
        );
        assert!(matches!(
            evaluate_row("missing", &row),
            ClaimOutcome::FixtureCheckRefused {
                cause: FixtureCheckRefusal::ReadPathNotEmitted { .. },
            }
        ));
        let row = fixture::row_resolved_rust_fn_lacking(
            manifest(CLEAN),
            "m".into(),
            "absent".into(),
            "x".into(),
        );
        assert!(matches!(
            evaluate_row("missing", &row),
            ClaimOutcome::FixtureCheckRefused {
                cause: FixtureCheckRefusal::ProjectionDeclarationAbsent { .. },
            }
        ));
    }

    #[test]
    fn a_dropped_module_fails_an_exact_module_count_pin() {
        let mut cache = ManifestCompiles::new();
        for (cmp, n, holds) in [
            (fixture::cmp_eq(), 1, true),
            (fixture::cmp_eq(), 2, false),
            (fixture::cmp_at_least(), 0, true),
            (fixture::cmp_at_least(), 2, false),
        ] {
            let row = fixture::row_module_count(manifest(CLEAN), cmp, n);
            let actual = run_check(&row.checks[0], &mut cache);
            assert!(
                matches!(
                    (&actual, holds),
                    (CheckVerdict::Held { .. }, true) | (CheckVerdict::DidNotHold { .. }, false)
                ),
                "{actual:?}"
            );
        }
    }

    #[test]
    fn acquisition_not_module_count_decides_the_positive_control_fold() {
        let single = fixture::single_module_fixture(fixture::inline_fixture_module(CLEAN.into()));
        for row in [
            fixture::row_completed_emission(single.clone()),
            fixture::row_module_count(single.clone(), fixture::cmp_eq(), 1),
            fixture::row_resolved_rust_fn_containing(single, "m".into(), "keep".into(), "x".into()),
        ] {
            assert!(matches!(
                evaluate_row("single", &row),
                ClaimOutcome::FixtureCheckRefused {
                    cause: FixtureCheckRefusal::PositiveControlNotHermetic,
                }
            ));
        }
    }
}
