//! Emit one entry's closure, write it as a crate, and run cargo over it — the probe machinery
//! the native route's emitted-build leg and the fixture-closure route share.
//!
//! WHY THIS MODULE EXISTS. DESIGN's Building-&-checks section carries a declared rung drop headed
//! "A BLOCKING EMIT-STAGE DIAGNOSTIC CAN SIT ON MAIN INDEFINITELY WITH NO REQUIRED PHASE THAT
//! FAILS", whose restoration trigger names a phase that emits over a closure and
//! compiles it. The `v2-emission` phase emits and stops — its header says it does not catch "a
//! rustc error in the emitted tree (nothing here compiles the emission)". This module is that
//! missing conjunct, deliberately the SAME PRODUCER (`compile_entry_emission`), so a green there
//! and here cannot be two facts about two emissions. It is no longer a required phase of its own:
//! the `gunbc stage0 required-emit-compile` operation that invoked it had no invoker in the tree
//! and the operator confirmed on 2026-12-20 they never ran it, so the operation and its host
//! driver are deleted and what remains is what the native route's emitted-build leg calls.
//!
//! THE SUBJECT IS A CLOSURE, NOT A FILE. DESIGN's row measures its specimen as reachable from an
//! entry whose closure INCLUDES the offending call site, unreachable from the file HOLDING it,
//! and the holding module compiling clean in isolation. So the subject is the emitted closure of
//! a declared entry, compiled whole.
//!
//! THE DISCRIMINATION IS EXECUTED, NOT ASSERTED. A cargo phase that cannot go red is worse than
//! absent (gunbc.design_argument::guarantee_ladder): it gets cited as coverage. So every run establishes its own red BY
//! MUTATION: baseline green, then ONE injected fault in ONE emitted file which must fail ALONE,
//! then a byte-exact restore which must return green. A mutated tree that still compiles FAILS
//! THE PHASE — the cargo verdict is insensitive to its bytes and the green above carries no
//! information. The restore is evidence too: without it a red could be emission residue. A
//! FAILED RESTORE IS TERMINAL FOR THE RUN and not recoverable by re-running — see
//! `build_with_discriminating_red`, which answers `RestoreFailed` with no green build at all,
//! because the tree it would compile is not the emitted one.
//!
//! TWO ROUTES REACH RUSTC FROM HERE, AND THE SECOND IS WHY THE HEADER ABOVE IS NOT THE WHOLE
//! FILE. The lane's subject is the self-host entry's own `.dag` FILE, so nothing a fixture can
//! author is a subject for it. `fixture_closure_rustc_verdict` is the second route: the same
//! in-memory `.dag` source shape a witness hands the fixture-row compile (#gunbc.instruments.multi_module_compile_fixture::compile_fixture_row), emitted
//! through the same `compile_sources`, written by the same crate writer, handed to the same cargo
//! invocation. It exists because a substring oracle over emitted TEXT cannot see a meaning-level
//! emitter defect, and rustc can. The two routes share `write_probe_crate_files`
//! and `run_cargo` deliberately: a separately authored fixture harness would make a green here and
//! a green there two facts about two crates.
//!
//! THE FIXTURE ROUTE IS `#[cfg(test)]` AND HAS EXACTLY ONE CONSUMER: the generated
//! `fixture_closure_rustc_discrimination` (authored in `v1.compiler.compiler_tests_rust`), which
//! is `#[ignore]`d and therefore available on demand rather than executing on push. It reaches no
//! CLI flag and no required phase, and it is not on the emitted seed's public surface.
//!
//! WHAT THIS PHASE IS NOT. No baseline, no diagnostic count, no ratchet. Cargo's exit status is
//! the whole verdict. Pinning a diagnostic population measured on the current tree would be the
//! tree-copied oracle gunbc.design_argument::fail_closed rejects; an identity-grain debt contract over the emitted
//! population is a separate construction with a separate argument.
//!
//! A WARNING IS AN ERROR HERE, AND THE INVOCATION SAYS SO ITSELF. `run_cargo` sets RUSTFLAGS to
//! the repository's own denial row (`gunbc.repo.repo_self_build` `repo_self_warning_denial_rustflags`)
//! on every spawn, so the verdict is the same on a workstation and on a runner. It used to
//! inherit: CI's toolchain step defaults RUSTFLAGS to `-D warnings` and a workstation exports
//! none, so the emitted compiler crate compiled clean locally and refused with status 101 in
//! CI — and the required v2-native lane's receipt could not say which environment its
//! "compiled" was true of. The lane now records the flags, the argv and rustc's identity on its
//! receipt (`v2.workflow.v2_native_route` `NativeRouteEmittedBuild`) and admission compares
//! the flags against that same row.

// CLIPPY ROSTER -- 7 finding(s) this module trips today, listed one lint per line with
// its count. Until this commit the generated crate root allowed `clippy::all` plus six
// rustc groups on behalf of every module under it, so `cargo clippy --all-targets -- -D
// warnings` decided nothing here; the root now excuses only the generated modules it
// speaks for (v1.compiler.emit_rust generated_rust_lint_relaxations), and this is what
// that leaves visible. The list is MONOTONE NON-INCREASING: a name leaves when its last
// site is repaired, and a lint not named below reds the build, which is the whole point.
#![allow(
    clippy::disallowed_macros,  // 6
    unused_imports,  // 1
)]

use std::path::{Path, PathBuf};

use sha2::Digest;

use super::{
    ci_layer_roots_authority_content, compile_entry_emission, process_workspace_root,
    string_list_data_from_ci_layer_roots_source, CompileDisposition, CompileRun,
};
use crate::extdeps_rust_cargo::{cargo_environment_variable_name, CargoEnvironmentVariable};
use crate::gunbc_rust_emitted_edge::rust_module_emit_filename;

const PROBE_ROOT_DIR_NAME: &str = "gunbc-emit-compile";

/// The crate name the emitted closure is compiled under — DERIVED PER ENTRY, not shared.
///
/// WHY IT IS NOT ONE NAME FOR EVERY ENTRY, WHICH IS WHAT IT WAS. Entries share one
/// `CARGO_TARGET_DIR` deliberately — rebuilding `im`, `serde` and the seed crate per entry would
/// multiply cost by roster size. But a shared target dir plus one package name and version leaves
/// only cargo's use of the manifest path separating two entries' fingerprints: a tool
/// implementation detail, load-bearing for a merge gate, stated nowhere.
///
/// THE FAILURE IT WOULD PRODUCE IS FAIL-OPEN, WHICH IS WHY IT IS WORTH A NAME RATHER THAN A
/// COMMENT SAYING CARGO HANDLES IT. A build judged fresh against another entry's artifacts
/// replays its cached diagnostics, and a replayed clean compile is byte-identical to a real one:
/// `Completed status=0` for an entry never compiled, and the gate greens over it.
///
/// Deriving the name per entry makes each probe crate its own package, so fingerprints cannot
/// alias; dependencies are separate packages and stay warm.
/// `pub(crate)` so the v2-native lane's harness names the built binary by the same package name
/// the manifest writer gave the crate — one derivation, never a second slug beside it.
pub(crate) fn probe_package_name(entry: &str) -> String {
    let slug: String = entry
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '-' })
        .collect();
    format!("gunbc-emitted-closure-{slug}")
}

/// THE INJECTED FAULT. A type error, not a syntax error: a syntax error is caught by anything
/// that merely parses, so cannot discriminate a cargo verdict from a cheaper reader. `E0308`
/// requires rustc to have type-checked the module — the reach being claimed. The name cannot
/// collide with emitted output, and the item is `pub` so no dead-code lint elides it.
/// The symbol the injected item declares. The faulted arm's diagnostics must NAME it — that is
/// what attributes the red to this phase's fault rather than anything else wrong in the tree.
pub(crate) const MUTATION_PROBE_SYMBOL: &str = "EMIT_COMPILE_MUTATION_PROBE";

const MUTATION_ITEM: &str =
    "\npub const EMIT_COMPILE_MUTATION_PROBE: u8 = \"the phase's own discriminating red\";\n";

/// What cargo did, at the grain the phase can act on.
///
/// The three arms separate a toolchain never invoked, one launched and killed without an exit
/// status, and one that reported its own: a process killed without an exit status reports an
/// empty diagnostic population, which reads as a clean build unless the disposition says
/// otherwise.
#[derive(Debug, Clone)]
pub enum CargoVerdict {
    /// The toolchain was never invoked.
    NotAttempted { reason: String },
    /// Launched, and reached no exit status of its own -- killed, or the spawn failed.
    DidNotComplete { detail: String },
    /// Ran to completion and reported its own exit status.
    ///
    /// `probe_line` is the first ERROR-diagnostic line naming the CALLER'S ATTRIBUTION SYMBOL, scanned
    /// from the WHOLE stderr, not `stderr_tail`: the tail is the last 20 lines kept for a human
    /// reader, and a genuine diagnostic for the attributed item can sit above it when other
    /// diagnostics follow. Attributing from the tail would fail a run whose fault WAS refused
    /// because the receipt was short.
    ///
    /// THE SYMBOL IS THE CALLER'S BECAUSE THE TWO ROUTES ATTRIBUTE DIFFERENT THINGS AND MUST NOT
    /// SHARE ONE ANSWER: the fault-injection route attributes its own injected fault
    /// (`MUTATION_PROBE_SYMBOL`), while the fixture route attributes a red to the FIXTURE'S OWN
    /// emitted module. A red naming neither is a red about something else in the closure, and
    /// both callers need to be able to say so.
    /// `probe_diagnostic` is the rustc DIAGNOSTIC HEADER governing `probe_line` -- the
    /// `error[E0308]: mismatched types` line the attributed location sits under. A location line
    /// alone says only WHERE a fault was reported and never WHAT rustc refused, so a caller
    /// holding only `probe_line` passes on ANY refusal reported in the attributed file. The
    /// header is what lets a caller name the error class it expects.
    /// `warning_count` is the number of warning-level `compiler-message` records cargo's JSON
    /// stream attributes to a package whose manifest lies INSIDE the emitted crate directory --
    /// the compiler's warnings on the EMITTED code, and nothing else. It used to be every stderr
    /// line starting with `warning`, which counted cargo's own transport chatter: gunbc#12514's
    /// emit-build (run 36799651259) refused `warning_count=190` over 188 `spurious network error`
    /// and 2 `Transferred a partial file` lines from the dependency fetch, beside a clean build.
    /// The fetch is now its own spawn (`DependencyFetchFailed`) and the build runs `--offline`, so
    /// transport text cannot reach this count by construction, not by a list of phrases.
    Completed {
        status: i32,
        stderr_tail: String,
        probe_line: Option<String>,
        probe_diagnostic: Option<String>,
        warning_count: usize,
        /// The `warning` header lines themselves, in stderr order, so a non-zero `warning_count`
        /// can be NAMED where it refuses. A bare count was all the self-host and v2-native-cli
        /// instruments had, and a count that made the step exit 1 printed no cause (gunbc.design_argument::fail_closed).
        warning_headers: Vec<String>,
        /// Cargo's own `spurious network error` retry warnings during the dependency fetch,
        /// counted HERE and excluded from `warning_count`/`warning_headers`: they are not
        /// diagnostics of the crate being built, and counting them refused a clean build on a
        /// flaky download (calm-pike-525 on #13116: 40 retries, exit 0, refused as warnings).
        /// Carried, not dropped, so a receipt still says the fetch was flaky.
        cargo_network_retries: usize,
        /// The FIRST `error` diagnostic on the whole stderr and the ` --> file:line:col` locus
        /// under it, independent of any attribution symbol. `probe_line` answers "did the fault
        /// I planted refuse"; this answers "what refused at all", which is the question a
        /// build that was meant to be green poses. Without it the self-host instrument printed
        /// `diagnostic=unattributed` and a 20-line tail that began after the cause.
        /// Boxed so the variant stays the size it was (clippy `large_enum_variant`).
        first_error: Option<Box<RustcErrorLocus>>,
    },
    /// THE DEPENDENCY FETCH FAILED, so no compiler ever judged the emitted crate. This is an INFRA
    /// outcome -- the registry or the network, not the emission -- and it is its own arm so no
    /// caller can read it as a structural refusal of the emitted code, nor as a green. It is
    /// decided by WHICH SPAWN failed (`cargo fetch`, before the `--offline` build), never by
    /// matching the text cargo printed.
    DependencyFetchFailed {
        status: Option<i32>,
        stderr_tail: String,
    },
}

/// One rustc error header and the source position rustc placed under it. `file`/`line`/`col`
/// are rustc's own ` --> ` span, typed so a reader can open the retained probe root at it;
/// a header with no span (a cargo-level `error: could not compile`) keeps `locus: None`
/// rather than borrowing a later diagnostic's position.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustcErrorLocus {
    pub header: String,
    pub locus: Option<RustcSpan>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RustcSpan {
    pub file: String,
    pub line: u32,
    pub col: u32,
}

/// The first `error` header on stderr, skipping cargo's trailing summary headers (`error: could
/// not compile`, `error: aborting due to`), with the span rustc printed under THAT header. The
/// span is read only until the next header line, so it cannot be another diagnostic's.
pub fn first_rustc_error(stderr: &str) -> Option<RustcErrorLocus> {
    let is_summary = |h: &str| {
        h.starts_with("error: could not compile") || h.starts_with("error: aborting due to")
    };
    let mut lines = stderr.lines().map(str::trim).peekable();
    let mut fallback: Option<RustcErrorLocus> = None;
    while let Some(line) = lines.next() {
        if !line.starts_with("error") {
            continue;
        }
        let header = line.to_string();
        let mut locus = None;
        while let Some(next) = lines.peek() {
            if next.starts_with("error") || next.starts_with("warning") {
                break;
            }
            let next = lines.next().unwrap_or_default();
            if let Some(span) = next.strip_prefix("--> ") {
                locus = parse_rustc_span(span);
                break;
            }
        }
        let found = RustcErrorLocus { header, locus };
        if is_summary(&found.header) {
            fallback.get_or_insert(found);
            continue;
        }
        return Some(found);
    }
    fallback
}

fn parse_rustc_span(span: &str) -> Option<RustcSpan> {
    let mut parts = span.trim().rsplitn(3, ':');
    let col = parts.next()?.parse().ok()?;
    let line = parts.next()?.parse().ok()?;
    let file = parts.next()?.to_string();
    Some(RustcSpan { file, line, col })
}

/// `header @ file:line:col`, or `header @ no-span`, or `none` when stderr carried no error.
pub fn rustc_error_locus_render(first: Option<&RustcErrorLocus>) -> String {
    match first {
        None => "none".to_string(),
        Some(RustcErrorLocus {
            header,
            locus: Some(s),
        }) => {
            format!("{header} @ {}:{}:{}", s.file, s.line, s.col)
        }
        Some(RustcErrorLocus {
            header,
            locus: None,
        }) => format!("{header} @ no-span"),
    }
}

pub fn cargo_verdict_first_error(verdict: &CargoVerdict) -> Option<&RustcErrorLocus> {
    match verdict {
        CargoVerdict::Completed { first_error, .. } => first_error.as_deref(),
        _ => None,
    }
}

/// Only a completed, zero-status run compiled; every other arm, including never launched, is a
/// refusal.
///
/// FREE FUNCTIONS RATHER THAN `impl` METHODS, throughout this module: an `impl` method has no
/// `DeclarationRef` spelling (`std.decl_ref` offers `WholeDeclaration` or `NamedField`), so every
/// method would grow the uncitable-item class `gunbc.seed_growth_admission` reports in
/// `seed_growth_uncitable_item_keys`. `v1_compiler.declaration_index` took the same route.
pub fn cargo_verdict_compiled(verdict: &CargoVerdict) -> bool {
    matches!(verdict, CargoVerdict::Completed { status: 0, .. })
}

/// THE SUMMARY IS THE REFUSAL'S DIAGNOSTIC SURFACE. Callers that cannot compile print this string
/// and stop (`EmittedCompilerBuildFailed`, restore-failed mutation, a red baseline). Rendering
/// only `status` swallows the rustc header and stderr the verdict already holds — a completed
/// non-zero cargo then looks like a bare exit code, which is how a native-lane build refusal
/// reached the log with no error class. A zero-status run stays compact: there is nothing to
/// attribute. A non-zero run names the attributed diagnostic and line when the scan found them,
/// and always carries `stderr_tail` so an unattributed refusal (the native lane's dummy
/// attribution symbol, a kill-adjacent cargo, a fault in another module) still prints WHAT rustc
/// said.
pub fn cargo_verdict_summary(verdict: &CargoVerdict) -> String {
    match verdict {
        CargoVerdict::NotAttempted { reason } => format!("NotAttempted reason={reason}"),
        CargoVerdict::DidNotComplete { detail } => format!("DidNotComplete detail={detail}"),
        CargoVerdict::DependencyFetchFailed {
            status,
            stderr_tail,
        } => format!(
            "DependencyFetchFailed class=Infra status={} stderr_tail={stderr_tail}",
            status.map_or("signal".to_string(), |s| s.to_string())
        ),
        CargoVerdict::Completed { status, .. } if *status == 0 => {
            format!("Completed status={status}")
        }
        CargoVerdict::Completed {
            status,
            stderr_tail,
            probe_line,
            probe_diagnostic,
            warning_count: _,
            warning_headers: _,
            cargo_network_retries: _,
            first_error,
        } => format!(
            "Completed status={status} first_error={} diagnostic={} line={} stderr_tail={stderr_tail}",
            rustc_error_locus_render(first_error.as_deref()),
            probe_diagnostic.as_deref().unwrap_or("unattributed"),
            probe_line.as_deref().unwrap_or("unattributed"),
        ),
    }
}

/// The diagnostic line naming the caller's attribution symbol, if the run produced one.
pub fn cargo_verdict_probe_line(verdict: &CargoVerdict) -> Option<&str> {
    match verdict {
        CargoVerdict::Completed { probe_line, .. } => probe_line.as_deref(),
        _ => None,
    }
}

/// The rustc diagnostic header governing the attributed line -- WHAT was refused, beside
/// `cargo_verdict_probe_line`'s WHERE.
pub fn cargo_verdict_probe_diagnostic(verdict: &CargoVerdict) -> Option<&str> {
    match verdict {
        CargoVerdict::Completed {
            probe_diagnostic, ..
        } => probe_diagnostic.as_deref(),
        _ => None,
    }
}

pub fn cargo_verdict_stderr_tail(verdict: &CargoVerdict) -> &str {
    match verdict {
        CargoVerdict::Completed { stderr_tail, .. } => stderr_tail.as_str(),
        _ => "",
    }
}

/// WHICH FILE THE FAULT WENT INTO -- AND IT IS THE ENTRY'S OWN EMITTED MODULE, BY CONSTRUCTION.
///
/// THIS TYPE USED TO OFFER A CHOICE, AND THE CHOICE WAS THE DEFECT. The selector took the first
/// declared non-entry module — a SHARED-CORE member in every closure that has one. Measured over
/// the roster at landing, 8 of 8 entries mutated a shared member: 7 x `std_error_primitives`, 1 x
/// `v1_rt`, the emitted runtime in every closure. Every arm was honestly `Discriminated`; the
/// verdict established `cargo refused when the shared core was broken`, never `THIS entry's own
/// closure was compiled` — total at the level examined, blind one level down.
///
/// WHY THE ENTRY'S OWN MODULE IS THE ONLY SUBJECT WORTH THE FAULT. It is the one member NOTHING
/// ELSE REFERENCES (a dependency does not import the root), so it is exactly the file a faulty
/// emission could DROP while the crate still compiled. A drop that breaks a reference is caught
/// by the baseline; the uncaught case is a REFERENCE-CLOSED drop, and the entry's own leaf is the
/// canonical one. A shared member is reached whether or not the entry's bytes are in the tree.
///
/// SO THE CARRIER HOLDS ONE THING AND HAS NO SPELLING FOR THE OTHER. `mutation_subject` is the
/// only constructor and derives the module from the ENTRY, so `a shared member carried the fault`
/// is unwritable, not merely unselected — construction over validation, no fallback arm
/// (gunbc.design_argument::fail_closed). Absence is a typed refusal naming the entry (`MutationSubjectRefusal`).
///
/// THE PRIVACY BOUNDARY IS NAMED, BECAUSE RUST'S IS MODULE-SCOPED AND NOT FUNCTION-SCOPED. A
/// private field beside its constructor walls OTHER modules and is convention within this one —
/// the sole-constructor finding this repository records: such a wall governs WHO constructs and
/// says nothing inside the declaring module. So carrier and constructor live in the submodule
/// below and everything else is OUTSIDE it: `MutationSubject { rust_module: ... }` elsewhere in
/// this file does not compile. Structurally impossible rather than review diligence, in one `mod`
/// block.
pub use entry_own_subject::{mutation_subject, subject_rust_module, MutationSubject};

mod entry_own_subject {
    use super::MutationSubjectRefusal;
    use std::path::Path;

    #[derive(Debug, Clone)]
    pub struct MutationSubject {
        /// PRIVATE, made meaningful by the wrapping module: the only route to a value from
        /// anywhere in the file is `mutation_subject`, which derives the name from the ENTRY.
        rust_module: String,
    }

    /// A FREE FUNCTION AND NOT AN `impl` METHOD, for a receipt rather than taste. `std.decl_ref`
    /// offers `WholeDeclaration` or `NamedField`, neither naming an impl method, so a method is
    /// UNCITABLE in this file's seed-growth roster and the census silently short.
    /// `gunbc.emitted_closure_compile_seed_growth` states this file adds ZERO uncitable items; an
    /// `impl` would falsify that while the census still reported clean. Inside the privacy
    /// boundary it reads the private field as the constructor does.
    pub fn subject_rust_module(subject: &MutationSubject) -> &str {
        subject.rust_module.as_str()
    }

    /// THE FAULT GOES INTO THE ENTRY'S OWN EMITTED MODULE, OR NOWHERE.
    ///
    /// No member-preferring arm and no fallback: the module name is DERIVED from the entry, so
    /// only presence is decided, and absence is a typed refusal naming the entry. Substitution is
    /// what this function used to do, making every roster verdict a statement about the shared
    /// core (see `MutationSubject`).
    pub fn mutation_subject(
        module_dir: &Path,
        declared: &[String],
        entry_module: &str,
    ) -> Result<MutationSubject, MutationSubjectRefusal> {
        let declared = declared.to_vec();
        // DECLARED AND WRITTEN ARE TWO FACTS AND BOTH ARE REQUIRED. A `pub mod` with no file does
        // not compile; a file no `pub mod` reaches is not in the closure. Checking one would admit
        // a subject cargo did not compile, and the fault would prove nothing.
        if !declared.iter().any(|m| m == entry_module) {
            return Err(MutationSubjectRefusal::EntryModuleNotDeclared {
                entry_module: entry_module.to_string(),
                declared,
            });
        }
        let path = module_dir.join(format!("{entry_module}.rs"));
        if !path.is_file() {
            return Err(MutationSubjectRefusal::EntryModuleFileMissing {
                entry_module: entry_module.to_string(),
                path: path.display().to_string(),
            });
        }
        Ok(MutationSubject {
            rust_module: entry_module.to_string(),
        })
    }
}

pub fn mutation_subject_rust_module(subject: &MutationSubject) -> &str {
    entry_own_subject::subject_rust_module(subject)
}

/// The SUBJECT KIND, printed rather than inferred. One kind, still logged, so a receipt reader
/// need not know this file — and a second kind would find every receipt already carrying the
/// field.
pub fn mutation_subject_name(_subject: &MutationSubject) -> &'static str {
    "EntryOwnModule"
}

/// WHY THE ENTRY'S OWN MODULE WAS NOT AVAILABLE TO CARRY THE FAULT.
///
/// Three causes with three owners, kept apart: an unreadable manifest is a probe-crate defect, a
/// module the manifest never declares is an EMISSION defect (the closure lost its own root), a
/// declared module with no file is a WRITE defect. Collapsing them is the state-space conflation
/// DESIGN names.
///
/// MEASURED AS REACHABLE-BUT-EMPTY, WHICH IS A HEALTHY QUIET GUARD AND NOT A DECORATION: all 8
/// rostered entries emit their own module as its own `.rs`, so no arm fires today. The mechanism
/// exists — a dropped or renamed root is what this phase is for — and a fixture authors every arm
/// directly, so its RED is authorable (gunbc.design_argument::guarantee_ladder).
#[derive(Debug, Clone)]
pub enum MutationSubjectRefusal {
    EntryModuleNotDeclared {
        entry_module: String,
        declared: Vec<String>,
    },
    EntryModuleFileMissing {
        entry_module: String,
        path: String,
    },
}

pub fn mutation_subject_refusal_summary(refusal: &MutationSubjectRefusal) -> String {
    match refusal {
        MutationSubjectRefusal::EntryModuleNotDeclared {
            entry_module,
            declared,
        } => format!(
            "EntryModuleAbsent/EntryModuleNotDeclared entry_module={entry_module} \
             declared=[{}] — the emitted closure does not declare the entry's OWN module. That \
             is the reference-closed drop this phase exists to catch: the crate compiles because \
             every remaining member is a dependency of the missing root. Mutating a member \
             instead would report Discriminated over exactly the tree that is broken",
            declared.join(",")
        ),
        MutationSubjectRefusal::EntryModuleFileMissing { entry_module, path } => format!(
            "EntryModuleAbsent/EntryModuleFileMissing entry_module={entry_module} path={path} — \
             the closure declares the entry's own module and no file was written for it"
        ),
    }
}

/// WHETHER THIS RUN'S CARGO VERDICT IS SENSITIVE TO THE BYTES IT WAS HANDED.
///
/// Only `Discriminated` is a pass. Every other arm says the baseline green carries no
/// information — a phase failure, not a note: a decoration must not report coverage.
#[derive(Debug, Clone)]
pub enum MutationVerdict {
    /// No fault was injected. Carries why: a red baseline has nothing to discriminate against; a
    /// tree with no writable module has nowhere to put the fault.
    NotAttempted { reason: String },
    /// The fault went in and cargo still compiled the tree. THE INSTRUMENT IS NOT MEASURING
    /// WHAT IT CLAIMS TO.
    NotDiscriminating { detail: String },
    /// THE ENTRY'S OWN EMITTED MODULE WAS NOT THERE TO CARRY THE FAULT, and nothing stood in for
    /// it. Its own arm, not a `NotAttempted` reason string: a POSITIVE FINDING ABOUT THE EMISSION
    /// with its own owner and repair — the case a silent fallback to a shared member would have
    /// reported as `Discriminated`.
    SubjectRefused { refusal: MutationSubjectRefusal },
    /// The fault produced a red and the restore did not return the starting state -- bytes
    /// differ, or the restored tree does not compile. The red is unattributable: possibly residue.
    RestoreFailed { detail: String },
    /// Red under the fault, green again after a byte-exact restore.
    Discriminated {
        subject: MutationSubject,
        red_line: String,
    },
}

pub fn mutation_verdict_discriminated(verdict: &MutationVerdict) -> bool {
    matches!(verdict, MutationVerdict::Discriminated { .. })
}

pub fn mutation_verdict_summary(verdict: &MutationVerdict) -> String {
    match verdict {
        MutationVerdict::NotAttempted { reason } => format!("NotAttempted reason={reason}"),
        MutationVerdict::NotDiscriminating { detail } => {
            format!("NotDiscriminating detail={detail}")
        }
        MutationVerdict::RestoreFailed { detail } => format!("RestoreFailed detail={detail}"),
        MutationVerdict::SubjectRefused { refusal } => {
            format!(
                "SubjectRefused {}",
                mutation_subject_refusal_summary(refusal)
            )
        }
        MutationVerdict::Discriminated { subject, red_line } => format!(
            "Discriminated subject={} module={} red={red_line}",
            mutation_subject_name(subject),
            mutation_subject_rust_module(subject)
        ),
    }
}

/// Where one entry's probe crate is written. Outside the repository: a crate under the workspace
/// root is inferred into the workspace and would need its own `[workspace]` to escape — a manifest
/// fact invented to work around its location.
///
/// The per-job temp a CI executor declares, when it declares one — the ONE read of that
/// declaration, so a refusal and a selection cannot drift into two
/// spellings of the same fact.
fn declared_runner_temp() -> Option<std::ffi::OsString> {
    std::env::var_os("RUNNER_TEMP").filter(|value| !value.is_empty())
}

/// A PROBE ROOT THIS RUN CREATED, WHICH NO OTHER RUN CAN NAME.
///
/// The root used to be SELECTED: `<temp>/gunbc-emit-compile-<euid>` locally, a fixed name under
/// `RUNNER_TEMP` in CI. A selected name is shared by every run that computes it, so two runs of one
/// euid on one host wrote and read one crate directory. MEASURED 2026-09-23 on srv2: a
/// self-host run at 6d9d9a4c30e (emit ~00:41) read another run's emitted `std_integer.rs`,
/// overwritten at 01:30:41, and reported a false E0573 on main after #12089 had fixed it; the
/// same directory had destroyed an operator's preserved binary earlier that day. Neither run
/// could tell: each reported a verdict about files it did not write.
///
/// So the root is CONSTRUCTED, not selected: `create_private_probe_root` makes a fresh directory
/// with an exclusive `mkdir` and this is the only value that carries it. Its field is private, so
/// no caller can hold a `PrivateProbeRoot` for a directory it did not create, and every writer in
/// this module takes one rather than a `&Path`. Exclusivity is the kernel's `mkdir`, not the
/// name: the pid, time and sequence in the name only make a clash improbable, and a clash
/// REFUSES rather than sharing. There is no lock and no "is someone else running" probe, because
/// there is nothing shared to guard.
///
/// NOTHING IS WARM ACROSS RUNS, AND THAT IS PRICED RATHER THAN HIDDEN. The root holds the emitted
/// crate sources, the retention file, and the cargo target directory (`target_dir`), so the
/// executable a run builds and spawns is one no other run can write. The cost is the probe
/// dependency graph (`stage0_foundation_runtime_dependencies`, three small crates) compiled once
/// per run; the arms within one run are incremental against it. Reuse ACROSS runs, if it is ever
/// wanted, is a keyed materialization (`std.materialization_ladder`) with its own complete key,
/// not a directory two runs happen to agree on.
///
/// THE DIRECTORY IS REMOVED WHEN THE VALUE DROPS, because a per-run directory nobody removes
/// grows the host temp by one emitted crate per local run (review 70325; the shared root it
/// replaced was overwritten in place and stayed flat). A caller that prints the root for a reader
/// to open after the run says so with `retain`, which is the one arm that keeps it.
#[derive(Debug)]
pub struct PrivateProbeRoot {
    path: PathBuf,
    retained: bool,
}

impl PrivateProbeRoot {
    pub fn path(&self) -> &Path {
        &self.path
    }

    /// The cargo target directory for every probe build of this run: inside the root, so the
    /// executable a run builds, hashes and spawns is at a path no other run can write.
    pub fn target_dir(&self) -> PathBuf {
        self.path.join("target")
    }

    /// Keep the directory past the run, for a reader who opens what the run printed. The returned
    /// path is no longer owned by any value; its lifetime is the declared base's (`RUNNER_TEMP`,
    /// torn down per job in CI; the system temp locally).
    pub fn retain(mut self) -> PathBuf {
        self.retained = true;
        self.path.clone()
    }
}

impl Drop for PrivateProbeRoot {
    fn drop(&mut self) {
        if !self.retained {
            let _ = std::fs::remove_dir_all(&self.path);
        }
    }
}

impl std::ops::Deref for PrivateProbeRoot {
    type Target = Path;
    fn deref(&self) -> &Path {
        &self.path
    }
}

/// Distinguishes two roots created by one process within one clock tick.
static PROBE_ROOT_SEQUENCE: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

pub(crate) fn create_private_probe_root(base: &Path) -> Result<PrivateProbeRoot, String> {
    std::fs::create_dir_all(base).map_err(|e| {
        format!(
            "could not create the probe root's base {} ({e})",
            base.display()
        )
    })?;
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or_default();
    let sequence = PROBE_ROOT_SEQUENCE.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
    let path = base.join(format!(
        "{PROBE_ROOT_DIR_NAME}-{}-{nanos}-{sequence}",
        std::process::id()
    ));
    create_exclusive_probe_root(path)
}

/// The kernel's exclusive `mkdir` is the whole ownership claim: a directory that already exists
/// was created by someone else and is refused, never adopted.
fn create_exclusive_probe_root(path: PathBuf) -> Result<PrivateProbeRoot, String> {
    match std::fs::create_dir(&path) {
        Ok(()) => Ok(PrivateProbeRoot {
            path,
            retained: false,
        }),
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Err(format!(
            "the private probe root {} already exists — another run created it, and a root this \
             run did not create is not one it may write or read",
            path.display()
        )),
        Err(e) => Err(format!(
            "could not create the private probe root {} ({e})",
            path.display()
        )),
    }
}

/// The standalone mode's root: private, under the system temp.
pub fn local_emit_compile_probe_root() -> Result<PrivateProbeRoot, String> {
    create_private_probe_root(&std::env::temp_dir())
}

/// THE V2-NATIVE LANE'S BASE FOLLOWS THE DECLARED EXECUTION ENVIRONMENT, SELECTED ONCE: the
/// per-job runner temp in CI, the system temp locally. This is base SELECTION, not a failure arm;
/// the root under either base is private to the run.
fn lane_probe_root_from_runner_temp(runner_temp: Option<&std::ffi::OsStr>) -> PathBuf {
    match runner_temp.filter(|value| !value.is_empty()) {
        Some(base) => PathBuf::from(base),
        None => std::env::temp_dir(),
    }
}

pub fn lane_emit_compile_probe_root() -> Result<PrivateProbeRoot, String> {
    create_private_probe_root(&lane_probe_root_from_runner_temp(
        declared_runner_temp().as_deref(),
    ))
}

pub(crate) fn probe_crate_dir(probe_root: &PrivateProbeRoot, entry: &str) -> PathBuf {
    let slug: String = entry
        .chars()
        .map(|c| if c.is_ascii_alphanumeric() { c } else { '_' })
        .collect();
    probe_root.join(slug)
}

/// Write the emission as its partitioned Cargo workspace (`cli_run::emitted_crate_workspace_host`
/// `write_emitted_workspace`, the one writer every emitted-Rust route uses), named for the entry.
///
/// `pub(crate)` for the required-v2-native lane's harness (cli_run::native_lane_runner), which
/// prepares the emitted-native compiler through this same writer rather than growing a second
/// one beside it (gunbc.design_argument::minimize_redundancy).
pub(crate) fn write_probe_crate(
    run: &CompileRun,
    probe_root: &PrivateProbeRoot,
    entry: &str,
) -> Result<crate::cli_run::EmittedWorkspace, String> {
    let emission = run
        .emissions
        .iter()
        .find(|emission| emission.target_name == "rust")
        .ok_or_else(|| "the emission carries no rust target".to_string())?;
    write_probe_crate_files(
        &emission.result.files,
        &emission.result.emitted_edges,
        &emission.result.rust_crates,
        probe_root,
        entry,
    )
}

/// The writer both routes share: an emission in, a written workspace out.
///
/// ONE WRITER, TWO CALLERS, AND THE SHARING IS THE POINT (gunbc.design_argument::minimize_redundancy). The lane's emitted-build leg reaches
/// it through a `CompileRun`'s rust emission; the fixture route reaches it with what a virtual
/// source's `compile_sources` produced. The workspace directory is per entry and the binary is
/// named `probe_package_name(entry)`, so entries sharing one target directory never share a binary
/// path.
pub(crate) fn write_probe_crate_files(
    files: &std::rc::Rc<im::Vector<std::rc::Rc<crate::v1_std_core::TextFile>>>,
    edges: &std::rc::Rc<im::Vector<std::rc::Rc<crate::gunbc_rust_emitted_edge::EmittedEdge>>>,
    rust_crates: &std::rc::Rc<
        im::Vector<std::rc::Rc<crate::gunbc_rust_emitted_crate::EmittedRustCrate>>,
    >,
    probe_root: &PrivateProbeRoot,
    entry: &str,
) -> Result<crate::cli_run::EmittedWorkspace, String> {
    let dir = probe_crate_dir(probe_root, entry);
    // A STALE TREE IS NOT A SUBJECT. A previous run's bytes under the same slug would let a module
    // deleted from the closure keep compiling, so the directory is removed, not written over.
    let _ = std::fs::remove_dir_all(&dir);
    crate::cli_run::write_emitted_workspace(
        files,
        edges,
        rust_crates,
        &dir,
        &probe_package_name(entry),
    )
}

/// Run cargo over the probe crate.
///
/// THE ATTRIBUTED LOCATION AND THE DIAGNOSTIC IT SITS UNDER, READ FROM ONE PASS OVER STDERR.
///
/// WHY BOTH, AND WHY THE SECOND IS NOT A NICETY. A caller holding only the location line knows a
/// fault was reported IN a file and nothing about WHAT was reported: a syntax error, an
/// unresolved name, a wrong arity and the type mismatch a caller is actually adjudicating are one
/// answer to it. That is the difference between "rustc refused something here" and "rustc refused
/// THIS CLASS here", and only the second can carry a claim about an emitter behaviour.
///
/// THE GOVERNING HEADER IS THE MOST RECENT ONE ABOVE THE LOCATION, which is rustc's own layout:
/// `error[E0308]: mismatched types` followed by its ` --> file:line:col`. Scanning forward and
/// keeping the last header seen therefore attributes the location to its OWN diagnostic and not
/// to a neighbouring one -- the property the unit test beside this function pins, because both
/// directions typecheck and only one is right.
///
/// ONLY AN `error` DIAGNOSTIC ATTRIBUTES, AND A `warning` CLEARS THE HEADER RATHER THAN
/// STANDING AS ONE. Both callers are asking WHY A RUN WAS REFUSED, and a warning naming the file
/// is not a refusal: attributing a red to a warning's location would name a line that did not
/// stop the build, and letting an intervening warning keep an earlier error's header would
/// attribute a warning's span to an error it does not belong to. A file named only by warnings is
/// therefore unattributed -- `None`, never the nearest error elsewhere in the run, because an
/// answer invented from a diagnostic that does not govern the line is a fabricated attribution,
/// which is worse for a caller than admitting that stderr did not say.
///
/// PURE, AND SEPARATE FROM `run_cargo`, so the parse this route's verdict depends on is testable
/// without spawning a toolchain: the scan executes on every push through the unit test, while the
/// cargo route around it does not.
fn attributed_diagnostic(
    stderr: &str,
    attribution_symbol: &str,
) -> (Option<String>, Option<String>) {
    let mut header: Option<&str> = None;
    for line in stderr.lines() {
        let trimmed = line.trim();
        if trimmed.starts_with("error") {
            header = Some(trimmed);
        } else if trimmed.starts_with("warning") {
            header = None;
        }
        if let Some(error_header) = header {
            if line.contains(attribution_symbol) {
                return (Some(trimmed.to_string()), Some(error_header.to_string()));
            }
        }
    }
    (None, None)
}

/// What one `cargo build --message-format=json` run said, read from its structured stream.
#[derive(Debug, Clone, PartialEq, Eq)]
struct CargoJsonReading {
    /// Every `compiler-message`'s `rendered` text, in stream order, then cargo's own stderr: the
    /// human surface attribution and the tail read, which `--message-format=json` moved off stderr.
    diagnostic_text: String,
    /// The first line of each warning-level `compiler-message` on an EMITTED package.
    emitted_warning_headers: Vec<String>,
}

/// THE COUNT IS A JOIN ON THE PACKAGE, NOT A SCAN OF TEXT. A `compiler-message` counts when its
/// level is `warning` and its `manifest_path` lies under `crate_dir` -- the emitted crate, or a
/// member of the emitted workspace. A registry dependency's manifest lies in cargo's cache, and
/// cargo's own transport lines are not `compiler-message` records at all, so neither can be
/// counted. A record that does not parse, or a compiler-message carrying no manifest path, is
/// COUNTED (its first line names it): an unreadable record refuses the build rather than
/// vanishing from the population. Pure, so the join is testable without a toolchain.
fn read_cargo_json(stdout: &str, stderr: &str, crate_dir: &Path) -> CargoJsonReading {
    let mut rendered: Vec<String> = Vec::new();
    let mut emitted_warning_headers: Vec<String> = Vec::new();
    for line in stdout.lines().filter(|l| !l.trim().is_empty()) {
        let record: serde_json::Value = match serde_json::from_str(line) {
            Ok(v) => v,
            Err(_) => {
                emitted_warning_headers.push(format!("unparseable cargo JSON record: {line}"));
                continue;
            }
        };
        if record.get("reason").and_then(|r| r.as_str()) != Some("compiler-message") {
            continue;
        }
        let message = record.get("message");
        let text = message
            .and_then(|m| m.get("rendered"))
            .and_then(|r| r.as_str())
            .unwrap_or("")
            .to_string();
        let level = message
            .and_then(|m| m.get("level"))
            .and_then(|l| l.as_str());
        let emitted = match record.get("manifest_path").and_then(|m| m.as_str()) {
            // Either spelling joins: the literal one, or both sides canonicalized, so a crate
            // directory reached through a symlink cannot make the emitted crate's warnings miss
            // the join and go uncounted (review 73526).
            Some(manifest) => {
                Path::new(manifest).starts_with(crate_dir)
                    || match (
                        std::fs::canonicalize(manifest),
                        std::fs::canonicalize(crate_dir),
                    ) {
                        (Ok(m), Ok(c)) => m.starts_with(c),
                        _ => false,
                    }
            }
            None => true,
        };
        if level == Some("warning") && emitted {
            let header = text
                .lines()
                .next()
                .map(str::trim)
                .filter(|h| !h.is_empty())
                .unwrap_or("warning: (no rendered text)");
            emitted_warning_headers.push(header.to_string());
        }
        rendered.push(text);
    }
    rendered.push(stderr.to_string());
    CargoJsonReading {
        diagnostic_text: rendered.join("\n"),
        emitted_warning_headers,
    }
}

/// The text cargo prints when it RETRIES a failed fetch: `warning: spurious network error (N tries
/// remaining): <error>`, reported through cargo's shell warn channel (cargo
/// src/cargo/util/network/retry.rs, `Retry::r#try`). A cargo status message on stderr, not a rustc
/// diagnostic, so it says nothing about whether the compiled crate is warning-clean.
///
/// THIS CONST IS THE ONE DECLARED SEED FACT, not a mirror of a `.dag` row: a row with no consumer
/// beside a hand-copied literal was two authorities that could drift (review 75283), so the row was
/// deleted and the fact lives here, rostered in `gunbc.emitted_closure_compile_seed_growth`.
///
/// ONLY this header is excluded from the warning count, so any other warning, including a cargo
/// warning this does not recognise, still counts and still refuses: the exclusion narrows by one
/// recognised upstream fact and never widens by default.
const CARGO_SPURIOUS_NETWORK_ERROR_FRAGMENT: &str = "spurious network error";

fn is_cargo_network_retry(header: &str) -> bool {
    header
        .strip_prefix("warning:")
        .map(|rest| {
            rest.trim_start()
                .starts_with(CARGO_SPURIOUS_NETWORK_ERROR_FRAGMENT)
        })
        .unwrap_or(false)
}

fn cargo_network_retry_count(stderr: &str) -> usize {
    stderr
        .lines()
        .map(str::trim)
        .filter(|line| is_cargo_network_retry(line))
        .count()
}

/// The exact cargo invocation `run_cargo` spawns for a probe crate, as receipt content: the
/// argv (program first), the RUSTFLAGS value the spawn SETS, the one compiler executable cargo
/// is bound to, and that executable's self-reported identity. Built by the one function that
/// also builds the `Command`, so the receipt cannot describe a different spawn than the one
/// that ran.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct ProbeCargoInvocation {
    pub argv: Vec<String>,
    pub rustflags: String,
    pub compiler_path: String,
    pub rustc_identity: String,
}

/// Mirror of `gunbc.repo.repo_self_build` `repo_self_warning_denial_rustflags`: the lint arguments
/// `["-D", "warnings"]` joined by a space, the form cargo tokenises RUSTFLAGS in. A seed mirror
/// like every other literal this host carries — the `.dag` row is the authority the v2-native
/// lane's admission compares the receipt against, so a drift here reds that lane by
/// `emitted_build_warnings_not_denied` rather than passing silently.
pub(crate) const WARNING_DENIAL_RUSTFLAGS: &str = "-D warnings";

/// The same denial in cargo's ENCODED form: `CARGO_ENCODED_RUSTFLAGS` is read BEFORE
/// `RUSTFLAGS` and separates arguments with 0x1f. Setting only the plain form would let an
/// ambient encoded value win the build while the receipt still said `-D warnings`.
pub(crate) const WARNING_DENIAL_ENCODED_RUSTFLAGS: &str = "-D\x1fwarnings";

/// THE ENVIRONMENT CHANNELS CARGO READS TO CHOOSE FLAGS AND A COMPILER, all of which this
/// construction OWNS (cargo's environment-variables reference, cited by `extdeps.rust.cargo`
/// `cargo_environment_variables_authority`): the two flag channels above; `RUSTC`, which wins
/// over `build.rustc` config; and the two wrapper channels `RUSTC_WRAPPER` /
/// `RUSTC_WORKSPACE_WRAPPER`, which when PRESENT (even empty) short-circuit their
/// `build.rustc-wrapper` / `build.rustc-workspace-wrapper` config — so setting them empty is
/// the one spelling that disables a wrapper from every source. A receipt that recorded
/// `-D warnings` and compiler X while cargo compiled under an ambient encoded flag, a config
/// compiler or a wrapper fronting X would be admission evidence about a build that did not
/// happen (side-chat landing ruling on #11011, 2026-09-11).
const CARGO_ENCODED_RUSTFLAGS_ENV: &str = "CARGO_ENCODED_RUSTFLAGS";
const RUSTC_ENV: &str = "RUSTC";
const RUSTC_WRAPPER_ENV: &str = "RUSTC_WRAPPER";
const RUSTC_WORKSPACE_WRAPPER_ENV: &str = "RUSTC_WORKSPACE_WRAPPER";

/// The ONE compiler executable the probe build is bound to: `RUSTC` when the caller's
/// environment names one (cargo's own precedence), else the first `rustc` on PATH — resolved
/// to an absolute path HERE so the identity probe and the build cannot resolve differently.
/// No executable is a typed refusal, never a bare `"rustc"` handed to cargo to resolve again.
fn resolve_probe_compiler() -> Result<PathBuf, String> {
    if let Some(named) = std::env::var_os(RUSTC_ENV) {
        let path = PathBuf::from(&named);
        if path.is_file() {
            return Ok(path);
        }
        return Err(format!(
            "ProbeCompilerUnresolved: RUSTC names {} which is not a file",
            path.display()
        ));
    }
    let path_var = std::env::var_os("PATH").unwrap_or_default();
    for dir in std::env::split_paths(&path_var) {
        let candidate = dir.join("rustc");
        if candidate.is_file() {
            return Ok(candidate);
        }
    }
    Err("ProbeCompilerUnresolved: no RUSTC in the environment and no rustc on PATH".to_string())
}

/// rustc's self-reported identity in its keyed `--version --verbose` form
/// (`extdeps.rust.rustc` `rustc_version_verbose`): the release line plus every `key: value`
/// line, joined by `; `. Asked of THE BOUND EXECUTABLE, from THE CRATE'S OWN DIRECTORY — a
/// rustup proxy selects its toolchain per working directory, and cargo runs the compiler from
/// the package dir, so a probe from elsewhere could name a different toolchain than the build
/// used. Unreadable is a refusal, not an empty identity.
fn probe_compiler_identity(compiler: &Path, crate_dir: &Path) -> Result<String, String> {
    let output = std::process::Command::new(compiler)
        .arg("--version")
        .arg("--verbose")
        .current_dir(crate_dir)
        .output()
        .map_err(|e| {
            format!(
                "RustcIdentityUnreadable: spawning {}: {e}",
                compiler.display()
            )
        })?;
    if !output.status.success() {
        return Err(format!(
            "RustcIdentityUnreadable: {} --version --verbose exited {}",
            compiler.display(),
            output.status
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let identity = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("; ");
    if identity.is_empty() {
        return Err(format!(
            "RustcIdentityUnreadable: {} --version --verbose printed nothing",
            compiler.display()
        ));
    }
    Ok(identity)
}

/// The variables the `cc` crate builds a dependency's C code with. It reads each of them bare, as
/// `HOST_<name>`, as `TARGET_<name>` and as `<name>_<target>`. `cc` doesn't read `LDFLAGS`; it goes
/// with them because C toolchains do.
const C_BUILD_VARIABLES: [&str; 12] = [
    "CC",
    "CXX",
    "AR",
    "ARFLAGS",
    "RANLIB",
    "RANLIBFLAGS",
    "CFLAGS",
    "CXXFLAGS",
    "LDFLAGS",
    "CXXSTDLIB",
    "CROSS_COMPILE",
    "CRATE_CC_NO_DEFAULTS",
];

fn is_c_build_variable(name: &str) -> bool {
    let bare = name
        .strip_prefix("HOST_")
        .or_else(|| name.strip_prefix("TARGET_"))
        .unwrap_or(name);
    C_BUILD_VARIABLES.iter().any(|variable| {
        bare.strip_prefix(variable)
            .is_some_and(|rest| rest.is_empty() || rest.starts_with('_'))
    })
}

/// The `Command` and its receipt description, from one construction, with `compiler` and its
/// `identity` supplied by the caller that resolved them (so the pure env shape is testable
/// without a toolchain, and the resolving arm is testable separately). Every channel named
/// above is SET on the spawn — never inherited, never left to config: an ambient value would
/// make the verdict a fact about the runner rather than the crate.
/// THE ONE REMOVAL LOOP, injectable so the control exercises the SAME code the production
/// spawn runs: `ambient` names the variables the spawn would inherit (production passes the
/// process's own keys; the control passes a planted list) and every `CARGO_*` name outside the
/// three the lane itself binds or folds, and every C build variable, is removed from the command.
/// A control that mutated the harness process instead would leak its planted variables into
/// sibling tests.
fn bind_probe_cargo_removals(
    command: &mut std::process::Command,
    ambient: impl IntoIterator<Item = std::ffi::OsString>,
) {
    for key in ambient {
        let name = key.to_string_lossy().into_owned();
        if is_c_build_variable(&name)
            || name.starts_with("CARGO_")
                && !matches!(
                    name.as_str(),
                    "CARGO_HOME" | "CARGO_TARGET_DIR" | "CARGO_ENCODED_RUSTFLAGS"
                )
        {
            command.env_remove(name);
        }
    }
}

pub(crate) fn probe_cargo_command_bound(
    crate_dir: &Path,
    target_dir: &Path,
    compiler: &Path,
    identity: &str,
) -> (std::process::Command, ProbeCargoInvocation) {
    let cargo = probe_resolved_cargo_binary();
    let manifest = crate_dir.join("Cargo.toml");
    // `--color never` BECAUSE THE ATTRIBUTION READS PLAIN TEXT. attributed_diagnostic keys on a
    // trimmed line that STARTS WITH `error`; a colored header is `ESC[1mESC[91merror[E0308]`, so
    // under the CI job's `CARGO_TERM_COLOR: always` no header ever matched and every faulted arm
    // answered NotDiscriminating ("no diagnostic names EMIT_COMPILE_MUTATION_PROBE") -- first
    // observed on gunbc#12091, the first run whose baseline got past main's E0573. The flag on the
    // argv outranks the ambient variable, and the argv is the receipt, so the receipt says it.
    let mut argv: Vec<String> = vec![cargo.clone()];
    argv.extend(probe_cargo_build_flags());
    argv.push("--manifest-path".to_string());
    argv.push(manifest.display().to_string());
    let mut command = std::process::Command::new(&cargo);
    command
        .args(&argv[1..])
        .env(
            cargo_environment_variable_name(CargoEnvironmentVariable::CargoTargetDirEnv),
            target_dir,
        )
        .env(
            cargo_environment_variable_name(CargoEnvironmentVariable::RustflagsEnv),
            WARNING_DENIAL_RUSTFLAGS,
        )
        .env(
            CARGO_ENCODED_RUSTFLAGS_ENV,
            WARNING_DENIAL_ENCODED_RUSTFLAGS,
        )
        .env(RUSTC_ENV, compiler)
        .env(RUSTC_WRAPPER_ENV, "")
        .env(RUSTC_WORKSPACE_WRAPPER_ENV, "")
        .current_dir(crate_dir);
    // AMBIENT CARGO CONFIG OVERRIDERS DO NOT ENTER THIS BUILD: cargo reads every `CARGO_*`
    // variable as a config override (`CARGO_PROFILE_RELEASE_OPT_LEVEL` is
    // `profile.release.opt-level`), so an inherited one would move the product bytes without
    // moving the key. The spawn strips the whole `CARGO_` namespace except the variables this
    // lane itself binds or folds: `CARGO_HOME` (its config the digest folds), `CARGO_TARGET_DIR`
    // and `CARGO_ENCODED_RUSTFLAGS` (both set explicitly above). The completeness claim of the
    // build-configuration axis is bounded by this removal: the probe build never sees an
    // ambient `CARGO_*` override, so none needs an axis. The C build variables are removed for the
    // same reason.
    bind_probe_cargo_removals(&mut command, std::env::vars_os().map(|(key, _)| key));
    (
        command,
        ProbeCargoInvocation {
            argv,
            rustflags: WARNING_DENIAL_RUSTFLAGS.to_string(),
            compiler_path: compiler.display().to_string(),
            rustc_identity: identity.to_string(),
        },
    )
}

/// THE DEPENDENCY FETCH, AS ITS OWN SPAWN, under the same bound environment as the build. Its
/// failure is `DependencyFetchFailed` -- infra -- by WHICH spawn failed.
fn probe_cargo_fetch_command(
    build: &std::process::Command,
    crate_dir: &Path,
) -> std::process::Command {
    let mut fetch = std::process::Command::new(build.get_program());
    fetch
        .args(["fetch", "--color", "never", "--locked", "--manifest-path"])
        .arg(crate_dir.join("Cargo.toml"))
        .current_dir(crate_dir);
    for (key, value) in build.get_envs() {
        match value {
            Some(v) => fetch.env(key, v),
            None => fetch.env_remove(key),
        };
    }
    fetch
}

/// Resolve the compiler, take its identity from the crate's directory, and build the bound
/// spawn. The receipt's compiler is the executable cargo is bound to, by construction.
fn probe_cargo_command(
    crate_dir: &Path,
    target_dir: &Path,
) -> Result<(std::process::Command, ProbeCargoInvocation), String> {
    let compiler = resolve_probe_compiler()?;
    let identity = probe_compiler_identity(&compiler, crate_dir)?;
    Ok(probe_cargo_command_bound(
        crate_dir, target_dir, &compiler, &identity,
    ))
}

/// THE CONSUMING HOST'S COMPILER, for a restored native product. A product's manifest records the
/// compiler path of the host that BUILT it; that path is a fact about the producer, and spawning it
/// on another host fails (`could not spawn /opt/actions-runner/<other-slot>/.../rustc`). The oracle
/// that judges emitted text must be this host's compiler, resolved the same way a build resolves
/// it, with its identity taken from `crate_dir` so a toolchain override there still binds.
pub(crate) fn resolve_local_compiler(crate_dir: &Path) -> Result<(String, String), String> {
    let compiler = resolve_probe_compiler()?;
    let identity = probe_compiler_identity(&compiler, crate_dir)?;
    Ok((compiler.display().to_string(), identity))
}

/// The receipt description of the spawn `run_cargo` would make for `crate_dir` — the same
/// construction, without spawning cargo (the compiler identity probe does run).
pub(crate) fn probe_cargo_invocation(
    crate_dir: &Path,
    target_dir: &Path,
) -> Result<ProbeCargoInvocation, String> {
    probe_cargo_command(crate_dir, target_dir).map(|(_, invocation)| invocation)
}

/// `build --release` INTO THE RUN'S OWN TARGET DIRECTORY, `PrivateProbeRoot` `target_dir`.
///
/// It used to be `<workspace>/target`, shared by every run in one worktree, on the argument that a
/// private target dir rebuilds the dependency graph. But the executable cargo uplifts is named by
/// the package alone (`<target>/release/<probe_package_name>`), so two runs of one entry wrote ONE
/// path: a peer could replace the binary between our build, our identity read and our spawns
/// (review 70338; review 69715 measured the window when a lock still guarded it). Under the run's
/// root no peer can name that path. The price is the probe dependency graph --
/// `stage0_foundation_runtime_dependencies`, three small crates -- compiled once per run; every arm
/// within the run (baseline, fault, restore) is incremental against it, and the whole directory
/// goes when the root drops.
/// `pub(crate)` for the same consumer as `write_probe_crate`: the v2-native lane builds the
/// emitted compiler crate through this same cargo invocation.
pub(crate) fn run_cargo(
    crate_dir: &Path,
    target_dir: &Path,
    attribution_symbol: &str,
) -> CargoVerdict {
    let (mut command, invocation) = match probe_cargo_command(crate_dir, target_dir) {
        Ok(bound) => bound,
        Err(reason) => return CargoVerdict::NotAttempted { reason },
    };
    let cargo = &invocation.argv[0];
    match probe_cargo_fetch_command(&command, crate_dir).output() {
        Err(e) => {
            return CargoVerdict::DidNotComplete {
                detail: format!("spawning {cargo} fetch failed: {e}"),
            }
        }
        Ok(fetched) if !fetched.status.success() => {
            let stderr = String::from_utf8_lossy(&fetched.stderr);
            let tail: Vec<&str> = stderr.lines().rev().take(20).collect();
            return CargoVerdict::DependencyFetchFailed {
                status: fetched.status.code(),
                stderr_tail: tail.into_iter().rev().collect::<Vec<_>>().join("\n"),
            };
        }
        Ok(_) => {}
    }
    match command.output() {
        Err(e) => CargoVerdict::DidNotComplete {
            detail: format!("spawning {cargo} failed: {e}"),
        },
        Ok(output) => match output.status.code() {
            None => CargoVerdict::DidNotComplete {
                detail: format!("{cargo} terminated by signal without an exit status"),
            },
            Some(status) => {
                let reading = read_cargo_json(
                    &String::from_utf8_lossy(&output.stdout),
                    &String::from_utf8_lossy(&output.stderr),
                    crate_dir,
                );
                let text = &reading.diagnostic_text;
                let tail: Vec<&str> = text.lines().rev().take(20).collect();
                let (probe_line, probe_diagnostic) =
                    attributed_diagnostic(text, attribution_symbol);
                CargoVerdict::Completed {
                    status,
                    stderr_tail: tail.into_iter().rev().collect::<Vec<_>>().join("\n"),
                    probe_line,
                    probe_diagnostic,
                    warning_count: reading.emitted_warning_headers.len(),
                    warning_headers: reading.emitted_warning_headers,
                    cargo_network_retries: cargo_network_retry_count(&String::from_utf8_lossy(
                        &output.stderr,
                    )),
                    first_error: first_rustc_error(text).map(Box::new),
                }
            }
        },
    }
}

/// THE EMITTED RUNTIME'S CALIBRATION SUITE: `counting_allocator_tests`, a `#[cfg(test)]` module of
/// the `v2-emitted-runtime` crate the emitted workspace carries (generated from
/// `src/v1/runtime_rust.dag` `counting_allocator_tests`). Nothing else compiles that cfg, so the
/// suite the allocation meter's calibration rests on (per-method GlobalAlloc counts, the absent
/// provider reading Unobservable) would be green only where somebody ran it.
///
/// THE IDENTITIES THE SUITE MUST HAVE EXECUTED AND PASSED. A filtered `cargo test` exits 0 with zero
/// tests, so the exit status alone establishes nothing; each name below must appear as `ok`. The
/// pairing test `runtime_calibration_expected_tests_exist_in_the_runtime_source` holds this list
/// against the committed runtime source, so a renamed test cannot leave the list claiming it.
pub(crate) const RUNTIME_CALIBRATION_FILTER: &str = "counting_allocator_tests";
pub(crate) const RUNTIME_CALIBRATION_EXPECTED: [&str; 5] = [
    "v1_rt::counting_allocator_tests::a_process_without_the_provider_reads_unobservable_not_zero",
    "v1_rt::counting_allocator_tests::alloc_counts_one_operation_and_its_requested_bytes",
    "v1_rt::counting_allocator_tests::alloc_zeroed_counts_one_operation_and_its_requested_bytes",
    "v1_rt::counting_allocator_tests::realloc_counts_one_operation_and_its_new_size",
    "v1_rt::counting_allocator_tests::dealloc_counts_nothing",
];

/// What the suite's own stdout says: the `test <name> ... <outcome>` lines, unjudged.
fn runtime_suite_outcomes(stdout: &str) -> Vec<(String, String)> {
    stdout
        .lines()
        .filter_map(|line| {
            let rest = line.trim().strip_prefix("test ")?;
            let (name, outcome) = rest.split_once(" ... ")?;
            Some((name.trim().to_string(), outcome.trim().to_string()))
        })
        .collect()
}

/// Every expected identity executed with outcome `ok`; the refusal names each one that did not.
fn runtime_suite_verdict(stdout: &str, expected: &[&str]) -> Result<(), String> {
    let outcomes = runtime_suite_outcomes(stdout);
    let missing: Vec<String> = expected
        .iter()
        .filter_map(
            |want| match outcomes.iter().find(|(name, _)| name == want) {
                Some((_, outcome)) if outcome == "ok" => None,
                Some((_, outcome)) => Some(format!("{want} -> {outcome}")),
                None => Some(format!("{want} -> did not execute")),
            },
        )
        .collect();
    if missing.is_empty() {
        Ok(())
    } else {
        Err(missing.join("; "))
    }
}

/// Runs the suite against THE EMITTED WORKSPACE THE SUBJECT WAS BUILT FROM, in the build's own
/// target directory and under its own bound compiler and `-D warnings`, so the dependency graph the
/// build compiled is reused and the suite is judged by the compiler that judged the subject.
/// `v2-emitted-runtime` is a member of the emitted workspace and not of the root one, so the
/// emitted manifest is selected explicitly. Returns the executed identities, in the run's order.
pub(crate) fn run_runtime_calibration_suite(
    crate_dir: &Path,
    target_dir: &Path,
) -> Result<Vec<String>, String> {
    let (build, _) = probe_cargo_command(crate_dir, target_dir)?;
    let mut command = std::process::Command::new(build.get_program());
    command
        .args([
            "test",
            "--release",
            "--offline",
            "--color",
            "never",
            "--manifest-path",
        ])
        .arg(crate_dir.join("Cargo.toml"))
        .args([
            "-p",
            "v2-emitted-runtime",
            "--lib",
            RUNTIME_CALIBRATION_FILTER,
        ])
        .current_dir(crate_dir);
    for (key, value) in build.get_envs() {
        match value {
            Some(v) => command.env(key, v),
            None => command.env_remove(key),
        };
    }
    let output = command
        .output()
        .map_err(|e| format!("spawning the runtime calibration suite failed: {e}"))?;
    let stdout = String::from_utf8_lossy(&output.stdout).to_string();
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let tail: Vec<&str> = stderr.lines().rev().take(20).collect();
        return Err(format!(
            "cargo test exited {:?}; stdout: {}; stderr tail: {}",
            output.status.code(),
            stdout
                .lines()
                .filter(|l| l.starts_with("test "))
                .collect::<Vec<_>>()
                .join(" | "),
            tail.into_iter().rev().collect::<Vec<_>>().join(" | ")
        ));
    }
    runtime_suite_verdict(&stdout, &RUNTIME_CALIBRATION_EXPECTED)?;
    Ok(runtime_suite_outcomes(&stdout)
        .into_iter()
        .map(|(name, _)| name)
        .collect())
}

#[cfg(test)]
mod runtime_calibration_suite_tests {
    use super::{runtime_suite_verdict, RUNTIME_CALIBRATION_EXPECTED};

    fn all_ok() -> String {
        RUNTIME_CALIBRATION_EXPECTED
            .iter()
            .map(|n| format!("test {n} ... ok\n"))
            .collect::<String>()
            + "test result: ok. 5 passed; 0 failed\n"
    }

    #[test]
    fn every_expected_test_executed_and_passed_is_accepted() {
        assert_eq!(
            runtime_suite_verdict(&all_ok(), &RUNTIME_CALIBRATION_EXPECTED),
            Ok(())
        );
    }

    // A filtered cargo test that matched nothing exits 0 and prints only a result line.
    #[test]
    fn a_run_that_executed_nothing_is_refused_by_name() {
        let zero = "running 0 tests\ntest result: ok. 0 passed; 0 failed; 0 ignored\n";
        let refusal = runtime_suite_verdict(zero, &RUNTIME_CALIBRATION_EXPECTED).unwrap_err();
        assert_eq!(refusal.matches("did not execute").count(), 5);
    }

    #[test]
    fn one_missing_and_one_failing_test_are_each_named() {
        let text = all_ok()
            .replace(
                &format!("{} ... ok", RUNTIME_CALIBRATION_EXPECTED[0]),
                &format!("{} ... FAILED", RUNTIME_CALIBRATION_EXPECTED[0]),
            )
            .replace(
                &format!("test {} ... ok\n", RUNTIME_CALIBRATION_EXPECTED[4]),
                "",
            );
        let refusal = runtime_suite_verdict(&text, &RUNTIME_CALIBRATION_EXPECTED).unwrap_err();
        assert!(refusal.contains(&format!("{} -> FAILED", RUNTIME_CALIBRATION_EXPECTED[0])));
        assert!(refusal.contains(&format!(
            "{} -> did not execute",
            RUNTIME_CALIBRATION_EXPECTED[4]
        )));
        assert!(!refusal.contains(RUNTIME_CALIBRATION_EXPECTED[2]));
    }

    // The pairing: every expected identity is a test the runtime source declares.
    #[test]
    fn runtime_calibration_expected_tests_exist_in_the_runtime_source() {
        let source = include_str!("v1_rt.rs");
        for id in RUNTIME_CALIBRATION_EXPECTED {
            let function = id.rsplit("::").next().unwrap();
            assert!(
                source.contains(&format!("fn {function}()")),
                "{id} is not declared in the runtime source"
            );
        }
        assert!(source.contains("mod counting_allocator_tests"));
    }
}

/// THE UNATTRIBUTED REFUSAL CARRIES THE FAULTED RUN'S OWN OUTPUT. It names the class, and without
/// cargo's stderr it cannot say WHY no diagnostic named the probe: an unrelated error, a lock, a
/// full disk and an unreadable rendering all print the same sentence. `run_cargo` already captured
/// the tail, and dropping it left the cause unreachable from every CI log. That is how the
/// coloured-header defect #12091 repaired stayed unlocated until the tail was read.
fn unattributed_fault_refusal(red: &CargoVerdict) -> MutationVerdict {
    MutationVerdict::NotDiscriminating {
        detail: format!(
            "the faulted arm refused, but no diagnostic names {MUTATION_PROBE_SYMBOL} — the red \
             is not attributable to the injected fault, so it establishes nothing about \
             sensitivity to the emitted bytes; the faulted run's own output: {}",
            cargo_verdict_stderr_tail(red)
        ),
    }
}

/// WHETHER A BUILD RUNS THE FAULT EXPERIMENT BEFORE ITS GREEN BUILD. Every build runs it unless the
/// workflow declares the lane may skip it (`GUNBC_NATIVE_FAULT_EXPERIMENT`,
/// the declared drop `gunbc.rung_drop` `native_fault_experiment_off_pull_requests`), and the reason
/// is carried into the verdict rather than dropped.
#[derive(Debug, Clone)]
pub(crate) enum FaultExperiment {
    Run,
    Skipped { reason: String },
}

/// ONE BUILD OF AN EMITTED CLOSURE AND THE DISCRIMINATION PAIRED WITH IT.
#[derive(Debug, Clone)]
pub(crate) struct RedThenGreen {
    /// The build of the emitted bytes as written: the baseline every verdict is read against, and
    /// the build whose artifacts are handed on. `NotAttempted` only when a failed restore ended the
    /// producer before it, because then the tree it would build is not the emitted one.
    pub green: CargoVerdict,
    pub mutation: MutationVerdict,
}

/// Writes the emitted bytes back and reads them again: `Err` names how the tree failed to return.
fn restore_emitted_bytes(path: &Path, original: &str) -> Result<(), String> {
    std::fs::write(path, original).map_err(|e| format!("restoring {}: {e}", path.display()))?;
    match std::fs::read_to_string(path) {
        Ok(restored) if restored == original => Ok(()),
        Ok(_) => Err(format!(
            "{} did not return to its emitted bytes after the fault was removed",
            path.display()
        )),
        Err(e) => Err(format!(
            "reading {} back after the restore: {e}",
            path.display()
        )),
    }
}

/// THE DISCRIMINATING RED FIRST, THEN THE ONE GREEN BUILD THAT IS HANDED ON.
///
/// One fault, in one file, failing alone; then the bytes restored byte-exactly; then one build of
/// the original bytes. That green build is both controls the pair needs -- the tree compiles
/// without the fault, and the restore returned it -- and its artifacts are the ones a caller hands
/// on. The red used to run between two green builds of the same bytes (a baseline before the fault
/// and a restore build after it), and the second re-proved what the first had proved: one full
/// cargo build of the entry's crate per run. Several things changing at once would show cargo
/// responds to damage, not that this instrument reads this closure, so the fault stays single.
///
/// WHAT THE GREEN BUILD DECIDES. A green build that fails means the emitted tree does not compile:
/// the red beside it is over a failing tree and discriminates nothing, whatever it said, and the
/// caller refuses the build (`EmittedCompilerBuildFailed`, or a red baseline). A green build that
/// passes leaves the red to be judged on its own terms below. Before, a restored tree that failed
/// after a green baseline was a `RestoreFailed`; with no build before the fault, that tree and the
/// emitted one are the same bytes (checked byte-exactly), so it is the build failure it looks like.
pub(crate) fn build_with_discriminating_red(
    workspace: &crate::cli_run::EmittedWorkspace,
    target_dir: &Path,
    entry_module: &str,
    experiment: FaultExperiment,
) -> RedThenGreen {
    let crate_dir = workspace.root.as_path();
    let green_build = || run_cargo(crate_dir, target_dir, MUTATION_PROBE_SYMBOL);
    if let FaultExperiment::Skipped { reason } = experiment {
        return RedThenGreen {
            green: green_build(),
            mutation: MutationVerdict::NotAttempted { reason },
        };
    }
    // NO FALLBACK ARM. A closure missing its own entry module is the finding -- substituting
    // another member would yield `Discriminated` over precisely the broken tree.
    let subject = match mutation_subject(&workspace.module_dir, &workspace.modules, entry_module) {
        Ok(subject) => subject,
        Err(refusal) => {
            return RedThenGreen {
                green: green_build(),
                mutation: MutationVerdict::SubjectRefused { refusal },
            }
        }
    };
    let path = workspace
        .module_dir
        .join(format!("{}.rs", mutation_subject_rust_module(&subject)));
    let original = match std::fs::read_to_string(&path) {
        Ok(bytes) => bytes,
        Err(e) => {
            return RedThenGreen {
                green: green_build(),
                mutation: MutationVerdict::NotAttempted {
                    reason: format!("reading {}: {e}", path.display()),
                },
            }
        }
    };
    let no_green_after_a_failed_restore = |detail: String| RedThenGreen {
        green: CargoVerdict::NotAttempted {
            reason: "no green build: the restore failed, so the tree it would build is not the \
                     emitted one"
                .to_string(),
        },
        mutation: MutationVerdict::RestoreFailed { detail },
    };
    let mutated = format!("{original}{MUTATION_ITEM}");
    // A FAILED WRITE CAN LEAVE A PARTIAL FILE, and the green build that follows would compile it
    // and hand it on as the emitted closure. So the write's failure takes the same restore as the
    // red's: the bytes come back, byte-exactly, or nothing is built.
    if let Err(e) = std::fs::write(&path, &mutated) {
        if let Err(detail) = restore_emitted_bytes(&path, &original) {
            return no_green_after_a_failed_restore(detail);
        }
        return RedThenGreen {
            green: green_build(),
            mutation: MutationVerdict::NotAttempted {
                reason: format!("writing the fault into {}: {e}", path.display()),
            },
        };
    }

    let red = run_cargo(crate_dir, target_dir, MUTATION_PROBE_SYMBOL);

    // THE RESTORE RUNS WHATEVER THE FAULTED ARM ANSWERED, and is adjudicated before any fault
    // verdict: `RestoreFailed` alone ends a run, every `NotDiscriminating` arm lets siblings
    // continue, and the two co-occur -- deciding the fault first would report the non-terminal
    // verdict and swallow the terminal one. A failed restore also means no green build: the tree
    // it would compile is not the emitted one.
    if let Err(detail) = restore_emitted_bytes(&path, &original) {
        return no_green_after_a_failed_restore(detail);
    }

    let green = green_build();
    if !cargo_verdict_compiled(&green) {
        let reason = format!(
            "the emitted tree did not compile ({}) — a fault injected into a failing tree \
             discriminates nothing",
            cargo_verdict_summary(&green)
        );
        return RedThenGreen {
            green,
            mutation: MutationVerdict::NotAttempted { reason },
        };
    }
    let judged = |mutation: MutationVerdict| RedThenGreen {
        green: green.clone(),
        mutation,
    };

    // THE FAULTED ARM MUST HAVE COMPLETED, AND ITS RED MUST BE ATTRIBUTABLE TO THE FAULT.
    //
    // A NONZERO EXIT IS NOT EVIDENCE ON ITS OWN. Cargo can be killed, fail to spawn, run out of
    // disk, or die for reasons unrelated to the injected item — `!cargo_verdict_compiled(&red)`
    // is true in every case. Accepting them reports `Discriminated` while establishing nothing
    // about sensitivity, and greens a merge gate on a fabricated red.
    //
    // THIS IS NOT HYPOTHETICAL. Verifying the blunted-mutation arm, a concurrent run produced a
    // `Discriminated` verdict whose red line quoted a `#[cfg]` WARNING over a cargo run that said
    // `Finished`. The private probe root (`PrivateProbeRoot`) closes the cause; this closes the
    // arm that accepted the result — different defects.
    //
    // So the arm demands three things of the faulted run, in order of what they rule out:
    //   1. `Completed` — cargo reached a verdict, so `NotAttempted`/`DidNotComplete` fail rather
    //      than passing as a red;
    //   2. a nonzero status — it refused;
    //   3. a diagnostic naming THE INJECTED SYMBOL — it refused for OUR reason. The symbol rather
    //      than the code distinguishes the injected fault from an unrelated `E0308` already in the
    //      emitted tree.
    match &red {
        CargoVerdict::Completed { status: 0, .. } => {
            return judged(MutationVerdict::NotDiscriminating {
                detail: format!(
                    "cargo compiled {} with a deliberate type error appended to src/{}.rs — \
                     the verdict is not a function of the emitted bytes, so the green baseline \
                     beside it carries no information",
                    crate_dir.display(),
                    mutation_subject_rust_module(&subject)
                ),
            });
        }
        CargoVerdict::NotAttempted { reason } => {
            return judged(MutationVerdict::NotDiscriminating {
                detail: format!(
                    "the faulted arm never ran cargo ({reason}) — a run that did not happen is \
                     not a red, and treating its absence as one would fabricate the evidence \
                     this phase exists to establish"
                ),
            });
        }
        CargoVerdict::DidNotComplete { detail } => {
            return judged(MutationVerdict::NotDiscriminating {
                detail: format!(
                    "the faulted arm did not reach a cargo verdict ({detail}) — a killed or \
                     unspawnable cargo is not evidence that the injected fault was refused"
                ),
            });
        }
        CargoVerdict::DependencyFetchFailed { .. } => {
            return judged(MutationVerdict::NotDiscriminating {
                detail: format!(
                    "the faulted arm's dependency fetch failed before any compiler ran ({}) — an \
                     infra outcome is not evidence that the injected fault was refused",
                    cargo_verdict_summary(&red)
                ),
            });
        }
        CargoVerdict::Completed { .. } => {}
    }
    let Some(attributed) = cargo_verdict_probe_line(&red) else {
        return judged(unattributed_fault_refusal(&red));
    };
    let attributed = attributed.to_string();

    // The reported line is the diagnostic NAMING THE FAULT, the same line the attribution check
    // accepted -- the receipt is the evidence the arm decided on, not a separately chosen line.
    RedThenGreen {
        green,
        mutation: MutationVerdict::Discriminated {
            subject,
            red_line: attributed,
        },
    }
}

fn module_line_emit_filename(text: &str) -> Option<String> {
    crate::cli_run::extract_module_path_public(text).map(|module| rust_module_emit_filename(module))
}

/// The rust module basename an entry `.dag` file emits under, from its own `module` line.
pub(crate) fn entry_rust_module(entry: &str, workspace: &Path) -> Result<String, String> {
    let path = workspace.join(entry);
    let content = std::fs::read_to_string(&path)
        .map_err(|e| format!("reading the entry {}: {e}", path.display()))?;
    module_line_emit_filename(&content)
        .ok_or_else(|| format!("the entry {entry} declares no module line"))
}

/// WHAT A FIXTURE CAN ASK RUSTC, AND WHY NOTHING COULD ASK IT BEFORE.
///
/// The fixture-row compile (#gunbc.instruments.multi_module_compile_fixture::compile_fixture_row) compiles an in-memory `.dag` source and lets a fixture assert on
/// the emitted TEXT — substring includes and excludes. That is a SPELLING oracle: it answers
/// "does this byte sequence occur", never "does the emitted program MEAN what the source said".
/// The lane's emitted-build leg does reach rustc, but only over the self-host entry's own emitted
/// closure, so a fixture cannot pose a subject to it at all.
///
/// So the two capabilities sat on opposite sides of a gap: fixture-authorable subjects with no
/// compiler behind them, and a real compiler with no fixture-authorable subjects. This function
/// closes it — the SAME in-memory source shape the fixture-row compile (#gunbc.instruments.multi_module_compile_fixture::compile_fixture_row) takes, emitted
/// through the same `compile_sources`, written by the same crate writer the lane's emitted-build
/// leg uses,
/// and handed to the same cargo invocation.
///
/// WHY THAT MATTERS FOR SAFETY RATHER THAN CONVENIENCE. A meaning-level emitter defect —— a host
/// representation emitted where a structural carrier was declared, a dropped type argument, a
/// reference emitted past its resolved binding —— is invisible to a substring oracle whenever the
/// wrong bytes happen to contain the right substring, and it is exactly what rustc's type checker
/// refuses. `gunbc.rung_drop` `text_boundary_identity_wall` already CLAIMS that rung ("on the
/// emitted-Rust self-host path the class is mechanically preventable — ... renders as a Rust type
/// mismatch and the mandatory emitted-crate cargo check refuses it") for a fixture the emitted-build leg's subject cannot reach. gunbc.design_argument::guarantee_ladder (rung honesty) says a rung is established by evidence executing on
/// the acceptance path; this is the route that lets such a claim execute over its own fixture
/// instead of being asserted about one.
///
/// GUNBC'S OWN REFUSAL IS A DISTINCT ARM AND NEVER A RUSTC VERDICT. If the fixture does not reach
/// emission compile-clean, the answer is `SourceRefused` carrying the count and the first hard
/// diagnostic — not a red. Collapsing the two would let a fixture that gunbc rejected be reported
/// as "rustc refused the emitted bytes", which is a claim about bytes that were never emitted.
#[derive(Debug, Clone)]
#[cfg(test)]
pub(crate) enum FixtureClosureOutcome {
    /// The v1 compiler refused the fixture itself: emission never happened, so rustc has no
    /// subject. `first` names one hard diagnostic so the caller can say WHICH refusal.
    SourceRefused {
        hard_diagnostics: usize,
        first: String,
    },
    /// Emission completed and the crate could not be written — a filesystem or closure-shape
    /// fact, again not a rustc verdict.
    CrateNotWritten { cause: String },
    /// The emitted closure was written and cargo answered over it.
    Measured {
        crate_dir: String,
        emitted_files: usize,
        cargo: CargoVerdict,
    },
}

/// True only when cargo COMPLETED with status zero over the written closure. Every other arm —
/// a gunbc refusal, an unwritten crate, a killed toolchain — answers false, because none of them
/// is evidence the emitted program type-checks.
#[cfg(test)]
pub(crate) fn fixture_closure_compiled(outcome: &FixtureClosureOutcome) -> bool {
    match outcome {
        FixtureClosureOutcome::Measured { cargo, .. } => cargo_verdict_compiled(cargo),
        _ => false,
    }
}

/// DID THIS ARM REACH A RUSTC VERDICT AT ALL -- which is a different question from whether it
/// compiled, and the one a caller must ask before reading a red as evidence.
///
/// TRUE only for a cargo run that COMPLETED and reported its own exit status. A red (`status`
/// non-zero) is reached: rustc ran and refused, which is half of what a discriminator is for.
/// Everything else answered nothing about the emitted bytes and must not be counted as if it had:
///
/// - `SourceRefused` -- gunbc refused the fixture, so nothing was emitted and rustc had no subject;
/// - `CrateNotWritten` -- the closure never reached disk;
/// - `NotAttempted` -- the toolchain was never invoked;
/// - `DidNotComplete` -- cargo was killed or failed to spawn, reporting no status of its own.
///
/// THIS EXISTS BECAUSE A CALL SITE GOT IT WRONG (review 58120). A caller counted only
/// `CrateNotWritten` as unanswered and therefore treated a fixture gunbc REJECTED, and a cargo run
/// that never FINISHED, as successfully measured -- reporting success without reaching rustc,
/// which is the fail-open §5 forbids and which contradicted this module's own outcome separation.
/// That caller was a CLI mode since withdrawn, so the specimen no longer exists in the tree; the
/// predicate stays because the defect was a caller enumerating a SUBSET of the arms that cannot
/// answer, and the next caller would enumerate a different subset. A predicate beside the carrier
/// is what makes that unavailable, rather than a `matches!` repeated at each call site.
#[cfg(test)]
pub(crate) fn fixture_closure_reached_rustc(outcome: &FixtureClosureOutcome) -> bool {
    match outcome {
        FixtureClosureOutcome::Measured { cargo, .. } => {
            matches!(cargo, CargoVerdict::Completed { .. })
        }
        FixtureClosureOutcome::SourceRefused { .. }
        | FixtureClosureOutcome::CrateNotWritten { .. } => false,
    }
}

/// The diagnostic line attributing a red to the fixture's OWN emitted module, if there is one.
///
/// A CALLER MUST BE ABLE TO SEPARATE "RUSTC REFUSED THIS FIXTURE" FROM "THE CLOSURE WAS ALREADY
/// RED". The subject is one module inside a closure of hundreds; a bare non-zero status says the
/// crate did not build and says nothing about which member broke. So the red direction is only
/// claimable when a diagnostic line names the fixture's emitted file, which is what this returns.
#[cfg(test)]
pub(crate) fn fixture_closure_attributed_line(outcome: &FixtureClosureOutcome) -> Option<&str> {
    match outcome {
        FixtureClosureOutcome::Measured { cargo, .. } => cargo_verdict_probe_line(cargo),
        _ => None,
    }
}

/// The rustc diagnostic HEADER governing the attributed line -- WHAT rustc refused in the
/// fixture's own emitted module, as against `fixture_closure_attributed_line`'s WHERE.
#[cfg(test)]
pub(crate) fn fixture_closure_attributed_diagnostic(
    outcome: &FixtureClosureOutcome,
) -> Option<&str> {
    match outcome {
        FixtureClosureOutcome::Measured { cargo, .. } => cargo_verdict_probe_diagnostic(cargo),
        _ => None,
    }
}

#[cfg(test)]
pub(crate) fn fixture_closure_summary(outcome: &FixtureClosureOutcome) -> String {
    match outcome {
        FixtureClosureOutcome::SourceRefused {
            hard_diagnostics,
            first,
        } => format!("SourceRefused hard={hard_diagnostics} first={first}"),
        FixtureClosureOutcome::CrateNotWritten { cause } => {
            format!("CrateNotWritten cause={cause}")
        }
        FixtureClosureOutcome::Measured {
            crate_dir,
            emitted_files,
            cargo,
        } => format!(
            "Measured files={emitted_files} dir={crate_dir} cargo={}",
            cargo_verdict_summary(cargo)
        ),
    }
}

/// The emitted Rust module basename for a `.dag` module path — `a.b.c` emits `src/a_b_c.rs`.
///
/// It is the ATTRIBUTION SYMBOL for the fixture route, and it is derived from the fixture's own
/// module line rather than passed in beside it: a caller-supplied symbol could name a module the
/// fixture does not declare, and every red would then be reported as unattributed while the
/// fixture's real diagnostics sat in the same stderr.
#[cfg(test)]
fn fixture_rust_module(source: &str) -> Result<String, String> {
    module_line_emit_filename(source)
        .ok_or_else(|| "the fixture source declares no module line".to_string())
}

/// Emit one in-memory `.dag` fixture's closure and hand it to rustc.
///
/// The fixture settles through `settle_single_source_fixture_over` — the same declaration-grain
/// route the fixture-row compile uses, so a fixture that compiles under one reaches the same
/// closure under the other.
#[cfg(test)]
pub(crate) fn fixture_closure_rustc_verdict(
    source: &str,
    probe_root: &PrivateProbeRoot,
) -> FixtureClosureOutcome {
    let rust_module = match fixture_rust_module(source) {
        Ok(module) => module,
        Err(cause) => return FixtureClosureOutcome::CrateNotWritten { cause },
    };
    eprintln!("fixture-closure: {rust_module} emitting");
    // The rustc fixture providers live under `fixtures/fixture_closure_rustc/`, outside the witness
    // layer roots, so that directory is named as one more source root of the settle.
    let mut roots = crate::cli_run::default_source_roots();
    roots.push(
        crate::cli_run::process_workspace_root()
            .join("fixtures/fixture_closure_rustc")
            .to_string_lossy()
            .into_owned(),
    );
    let resolved =
        match crate::cli_run::settle_single_source_fixture_over(&roots, "fixture.dag", source) {
            Ok((_, resolved)) => resolved,
            Err(refusal) => {
                return FixtureClosureOutcome::CrateNotWritten {
                    cause: refusal.to_string(),
                }
            }
        };
    // The fixture's emission is written as a partitioned workspace by `write_probe_crate_files`, so
    // the request states `WorkspaceFinalFiles` -- a workspace-writing consumer must not receive the
    // two bodies it discards (a_producer_renders_an_output_its_consumer_discards). This mirrors the
    // lane's route, which reaches `write_probe_crate_files` through a `WorkspaceFinalFiles` run.
    let result = crate::v1_compiler_compile::emit_resolved_for_target_in_output_form(
        resolved,
        crate::v1_compiler_artifact::RenderTarget::Rust,
        crate::v1_compiler_artifact::RustEmitOutputForm::WorkspaceFinalFiles,
    );
    let hard: Vec<String> = result
        .diagnostics
        .iter()
        .filter(|d| crate::cli_run::compile_clean_diagnostic_is_hard(d))
        .map(|d| format!("{d:?}"))
        .collect();
    if !hard.is_empty() {
        return FixtureClosureOutcome::SourceRefused {
            hard_diagnostics: hard.len(),
            first: hard[0].chars().take(400).collect(),
        };
    }
    // The crate slug is the fixture's own emitted module, so two fixtures never share a package
    // name in the shared target directory — the fingerprint-aliasing fail-open `probe_package_name`
    // records for the entry route applies identically here.
    let emitted = match write_probe_crate_files(
        &result.files,
        &result.emitted_edges,
        &result.rust_crates,
        probe_root,
        &rust_module,
    ) {
        Ok(emitted) => emitted,
        Err(cause) => return FixtureClosureOutcome::CrateNotWritten { cause },
    };
    let crate_dir = emitted.root.clone();
    let emitted_files = emitted.files.len();
    eprintln!(
        "fixture-closure: {rust_module} emitted {emitted_files} file(s) into {} — cargo",
        crate_dir.display()
    );
    let cargo = run_cargo(
        &crate_dir,
        &probe_root.target_dir(),
        &format!("{rust_module}.rs"),
    );
    eprintln!(
        "fixture-closure: {rust_module} {}",
        cargo_verdict_summary(&cargo)
    );
    FixtureClosureOutcome::Measured {
        crate_dir: crate_dir.display().to_string(),
        emitted_files,
        cargo,
    }
}

/// THE FIXTURE ROUTE'S OWN DISCRIMINATING PAIR, EXECUTED RATHER THAN DESCRIBED.
///
/// A route that reaches rustc proves nothing on its own: a green says only that SOME crate
/// compiled, and gunbc.design_argument::guarantee_ladder calls a check that cannot go red worse than absent because it is
/// cited as coverage. So the route ships with the two arms that make its answer information —
/// run together, in one report, because either alone is satisfiable by an instrument that ignores
/// its input.
///
/// THE POSITIVE CONTROL is a self-contained fixture whose emitted closure must compile. It fails
/// if the crate writer, the manifest or the emitter regresses, and it is what stops the red arm
/// below from passing for an unrelated reason.
///
/// THE RED IS MEANING-LEVEL, WHICH IS THE WHOLE POINT OF REACHING RUSTC. Its fixture is the one
/// `gunbc.rung_drop` `text_boundary_identity_wall` names: a NON-LITERAL kernel-String value at an
/// exact `v2.std.text.String` boundary, which the corpus-wide compatibility relation admits by
/// leaf-name spelling and which therefore emits a host representation where the structural
/// carrier was declared. A substring oracle over the emitted text cannot see it — the emitted
/// bytes contain every substring a spelling assertion would look for. rustc's type checker does,
/// and that row's temporary rung ("on the emitted-Rust self-host path the class is mechanically
/// preventable — ... renders as a Rust type mismatch and the mandatory emitted-crate cargo check
/// refuses it") is a claim about exactly this, made about a fixture the emitted-build leg's
/// subject cannot reach. This arm is where that claim executes.
///
/// ATTRIBUTION IS PART OF THE RED AND NOT A NICETY. The red fixture's closure is hundreds of
/// modules; a bare non-zero status could come from any of them. So the arm passes only when a
/// diagnostic line NAMES the fixture's own emitted module — otherwise the report says
/// `unattributed` and the pair fails, rather than crediting a red the fixture did not cause.
#[derive(Debug, Clone)]
#[cfg(test)]
pub(crate) struct FixtureDiscrimination {
    pub(crate) green: FixtureClosureOutcome,
    pub(crate) red: FixtureClosureOutcome,
}

/// THE TWO ARMS ARE FIXTURE FILES, NOT STRING CONSTANTS IN THIS FILE, and the difference is
/// gunbc.design_argument::single_authority rather than taste. The same arms are files any caller can hand this route by path; carrying
/// a second copy of their source here would be one fixture with two authorities
/// that drift the first time either is edited, and the arm this pair adjudicates would stop being
/// the arm anyone else runs.
///
/// The positive control has no imports, so its closure is its own emitted module plus the runtime.
#[cfg(test)]
const FIXTURE_GREEN_PATH: &str = "fixtures/fixture_closure_rustc/green_probe.dag";

/// The meaning-level red: `concat` answers the kernel string, the boundary declares the
/// structural `v2.std.text.String`, and no homomorphism row stands between them.
#[cfg(test)]
const FIXTURE_RED_PATH: &str = "fixtures/fixture_closure_rustc/text_nonliteral_probe.dag";

/// THE ERROR CLASS THE RED ARM CLAIMS, NAMED IN RUSTC'S OWN VOCABULARY: `E0308`, the mismatched
/// types code of the rustc error index. It is cited rather than coined because the arm's whole
/// claim is about what THAT compiler does, and `gunbc.rung_drop` `text_boundary_identity_wall`
/// states the class in the same words — a host representation emitted where the structural
/// carrier was declared "renders as a Rust type mismatch".
///
/// WHAT IT DISCRIMINATES AND WHAT IT DOES NOT, so nobody reads it as more: it separates a TYPE
/// MISMATCH in the fixture's emitted module from every other way that module could be refused. It
/// does not pin WHICH two types were mismatched — that pair sits in rustc's `expected`/`found`
/// notes, whose wording is not part of the error index and would bind this arm to a rustc
/// release. Every arm's diagnostic lines are reported in full beside the verdict, so a reader who
/// needs the pair reads it there.
#[cfg(test)]
const FIXTURE_RED_EXPECTED_RUSTC_CODE: &str = "E0308";

/// AN UNREADABLE ARM IS `CrateNotWritten`, NAMING THE PATH -- never an empty source quietly
/// compiled. An empty `.dag` text emits a crate that builds, so substituting one would turn a
/// missing fixture into a GREEN control and a red arm that stopped discriminating.
#[cfg(test)]
fn fixture_arm_verdict(rel_path: &str, probe_root: &PrivateProbeRoot) -> FixtureClosureOutcome {
    let path = process_workspace_root().join(rel_path);
    match std::fs::read_to_string(&path) {
        Ok(source) => fixture_closure_rustc_verdict(&source, probe_root),
        Err(e) => FixtureClosureOutcome::CrateNotWritten {
            cause: format!("reading the fixture arm {}: {e}", path.display()),
        },
    }
}

#[cfg(test)]
pub(crate) fn run_fixture_closure_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_RED_PATH, probe_root),
    }
}

/// THE FUNCTION-VALUE ADAPTER'S OWN PAIR, POSED THROUGH THE ROUTE ABOVE.
///
/// THE SUBJECT IS ONE EMITTER TRANSFORM: `v1.compiler.emit_rust`
/// `rust_call_arg_function_value_adapt`. An arrow type has TWO Rust renderings in this emitter,
/// and both are correct for what they carry -- a function VALUE is `Rc<dyn Fn(..) -> ..>`
/// (`callable_type_template`), a function-typed PARAMETER is an opaque
/// `impl Fn(..) -> .. + Clone` bound (`emit_rust_param_type`, chosen so a literal closure argument
/// costs no allocation). The gap is at the SEAM between them: `Rc<F>` has no blanket `impl Fn` in
/// std the way `Box<F>` does, so a value carried in the first rendering does not satisfy the
/// second bound. The adapter closes that seam at the call position by wrapping the argument in a
/// forwarding closure.
///
/// WHY THIS SUBJECT NEEDS RUSTC AND NOT A SUBSTRING. The adapter's whole claim is about a TRAIT
/// OBLIGATION, and a trait obligation is not a spelling. A text oracle can assert that
/// `__adapt_f` appears in the emitted bytes; it cannot assert that the wrapper it appears in
/// actually satisfies `impl Fn(..) -> .. + Clone`, which is the only thing the transform exists to
/// do. Both directions of this pair are E0277-shaped facts about the emitted crate's type
/// checking, so rustc is the oracle and the fixture-closure route above is how a fixture reaches
/// it.
///
/// THE PAIR IS DELIBERATELY MINIMAL-DIFFERENCE, and that is what makes it discriminate. The two
/// arms declare the same producer, the same consumer and the same call. They differ in ONE
/// authored spelling: the green arm passes the producer's result AS A CALL EXPRESSION
/// (`adapter_apply(f: adapter_add(k: 1), x: 41)`), which is the shape the adapter keys on; the red
/// arm binds that identical result to a `let` first and passes the BINDING, which the adapter
/// deliberately does not touch. So a green here is not "some crate compiled" and a red there is
/// not "something in the tree is broken": the only variable between them is whether the adapter
/// fired.
#[cfg(test)]
const FIXTURE_ADAPTER_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/function_value_adapter_probe.dag";

/// THE RED ARM IS A KNOWN HOLE, NOT A DESIRED BEHAVIOUR, and it is named as one so nobody reads
/// its red as the wall working.
///
/// What it measures is `gunbc.recurring_failure_mode` `accepted_source_emits_uncompilable_target`
/// at a construction that row has not recorded: gunbc accepts this fixture with zero blocking
/// diagnostics and emits a crate rustc refuses. That row's own instances are coproduct
/// variant-in-type-position; this one is the function-value seam, and it is committed HERE as a
/// runnable file, which is the thing that row records it never had.
///
/// SO WHEN THE ADAPTER'S COVERAGE CLIMBS -- either the emitter adapts a let-bound arrow value too,
/// or the front end refuses the construction -- THIS ARM FLIPS AND MUST BE KEPT, per
/// gunbc.design_argument::guarantee_ladder (dissolution on climb): the probe becomes a permanent regression control on the direction it established, and
/// what changes is this pair's expectation, not the fixture's existence.
#[cfg(test)]
const FIXTURE_ADAPTER_RED_PATH: &str =
    "fixtures/fixture_closure_rustc/function_value_let_probe.dag";

/// The adapter pair, assembled from the SAME arm runner and adjudicated by the SAME predicate the
/// route's own pair uses -- a second discrimination, not a second harness.
#[cfg(test)]
pub(crate) fn run_function_value_adapter_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_ADAPTER_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_ADAPTER_RED_PATH, probe_root),
    }
}

/// THE REPRESENTATION-IDENTICAL CAST CONTROL, POSED TO RUSTC (gunbc#10266).
///
/// THE SUBJECT IS `v1.compiler.emit` `cast_representation_identical`: a cast whose source and
/// target are one host carrier reached through transparent refinement, alias and brand edges has
/// NO target operation to perform, so the emission must be the operand unchanged. Before that
/// decision existed the emitter fabricated `panic!("unsupported cast from ..")` into the generated
/// Rust for every such cast but the flattest one.
///
/// WHY A SUBSTRING ORACLE IS NOT ENOUGH FOR THIS SUBJECT, which is why the fixture is here as well
/// as in `test.claim.emitter_nested_refinement_cast_witness`. That witness can assert the
/// ABSENCE of the unsupported-cast text, and absence is all it can assert: asserting the presence
/// of some particular replacement would pin one rendering of "the operand unchanged" and redden on
/// any faithful change to it. Whether what replaced the panic actually TYPE-CHECKS as the declared
/// return -- six casts, both directions, across three aliases -- is a question only rustc answers,
/// and the never type is precisely what let the defective form pass a type check before.
///
/// THE RED ARM IS THE ROUTE'S OWN, NOT A SECOND ONE, and that is deliberate. This pair's claim is
/// about its GREEN arm; the red exists to prove the route can still fail, so reusing
/// `FIXTURE_RED_PATH` -- adjudicated by the same predicate, with the same expected rustc code --
/// makes that proof the route's established one rather than a fresh unadjudicated arm. A green
/// here with that red passing means the closure compiled because these bytes type-check.
#[cfg(test)]
const FIXTURE_NESTED_REFINEMENT_CAST_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/nested_refinement_cast_probe.dag";

/// The representation-identical cast pair, assembled from the SAME arm runner and adjudicated by
/// the SAME predicate the route's own pair uses -- a third discrimination, not a third harness.
#[cfg(test)]
pub(crate) fn run_nested_refinement_cast_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_NESTED_REFINEMENT_CAST_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_RED_PATH, probe_root),
    }
}

/// THE ARMS OF A NATIVELY REALIZED COPRODUCT, POSED TO RUSTC. `std.types` `Bool = True | False`
/// realizes as Rust `bool`, so `True`/`False` in value, pattern and nested-pattern position must be
/// spelled as that carrier's values, from `gunbc.rust_source_type_bindings`
/// `rust_source_variant_value_rows` keyed on the declaration. Before those rows the emitter wrote
/// `Bool::True` against a `bool`: accepted source, rustc E0308
/// (`gunbc.recurring_failure_mode` `accepted_source_emits_uncompilable_target`).
#[cfg(test)]
const FIXTURE_NATIVE_BOOL_VARIANT_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/native_bool_variant_probe.dag";

/// THE IDENTITY CONTROL for the pair above: a module-local coproduct (`Verdict`) whose arms are
/// spelled `True`/`False` has no row and must keep its own enum. A lowering keyed on the arm
/// spelling would rewrite them to `true`/`false` against an enum, which rustc refuses.
#[cfg(test)]
const FIXTURE_LOCAL_TRUE_FALSE_COPRODUCT_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/local_true_false_coproduct_probe.dag";

/// Both native-variant controls, each against the route's own adjudicated red -- the same arm
/// runner and predicate as every pair beside them, not a second harness.
#[cfg(test)]
pub(crate) fn run_native_bool_variant_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_NATIVE_BOOL_VARIANT_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_RED_PATH, probe_root),
    }
}

#[cfg(test)]
pub(crate) fn run_local_true_false_coproduct_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_LOCAL_TRUE_FALSE_COPRODUCT_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_RED_PATH, probe_root),
    }
}

/// THE PHANTOM-MARKER POSITION PAIR, POSED THROUGH THE ROUTE ABOVE (node adhoc-f044ad97-222).
///
/// IT IS NOT THE BROAD-VERSUS-POSITIONAL CLASSIFIER DISCRIMINATOR, AND SAYING SO IS THE POINT.
/// `test.claim` `phantom_marker_type_argument_identity_witness` carries a ceiling row whose two
/// arms are two COMPILER behaviours over ONE source. No pair of fixture FILES can be those arms:
/// files vary the source and hold the compiler fixed, which is the opposite axis. This pair
/// therefore does not discharge that row, and the row stays at
/// `MeaningDiscriminatorExecutedNotEnrolled`. What follows is separate coverage of the POSITION
/// question, cited as that and nothing wider (codex review 60742).
///
/// THE SUBJECT IS ONE EMITTER DECISION: `v1.compiler.emit_rust` `rust_type_arg_identity_spelling`,
/// which decides a type argument's Rust identity from the declaration visible in the module rather
/// than from the syntactic position that happened to render it. `test.claim`
/// `phantom_marker_type_argument_identity_witness` already adjudicates the SPELLING half of that
/// decision, across every outer renderer, and stays enrolled — this pair is the half that witness
/// declares it cannot reach, because the fixture-row compile stops at emitted TEXT and never
/// invokes rustc.
///
/// WHAT THE TWO ARMS ARE, AND WHAT THEY DO NOT ISOLATE. Both declare the same
/// coproduct `Marker = Alpha | Beta`. The green arm puts `Alpha` and `Beta` in the RULED
/// POSITION — arguments of an applied type node — where they become distinct zero-sized markers
/// and the emitted crate compiles. The red arm puts `Alpha` in a NON-APPLIED position, a record
/// field, and its emitted crate is refused. (The refusal is at the RETURN, not at the annotation:
/// the emitted module holds an `Alpha` type AND a `Marker::Alpha` variant, the field binds the
/// type, and returning it where `Marker` is declared is what rustc rejects. The measured
/// diagnostic below is the authority for that; an earlier revision of this comment described the
/// annotation as naming a variant with nothing to bind, which the measurement contradicts.) So a
/// green here is not "some crate compiled" and the red is not "something in the tree is broken".
///
/// THE PAIR DOES NOT ISOLATE POSITION AS THE SOLE CAUSE, and an earlier revision of this docblock
/// claimed it did (native comment review 5120541804). The arms also differ in their RETURN
/// CONTRACT: the control returns an `Int` read through a wrapper, the red returns its `Alpha`-typed
/// field from a function declared to return `Marker`, and the measured `E0308` lands AT that
/// return. So the return contract is load-bearing for the refusal, not incidental to it. What this
/// pair characterizes is two CONCRETE CONSTRUCTIONS -- one whose emitted crate compiles, one whose
/// emitted crate rustc refuses -- and reading it as a single-variable experiment over position
/// would credit it with an isolation it does not perform.
///
/// WHY THE RED IS A KNOWN HOLE AND NOT A WALL WORKING. It is
/// `gunbc.recurring_failure_mode` `accepted_source_emits_uncompilable_target` at its own filed
/// first instance: gunbc accepts the source with zero blocking diagnostics and emits a crate rustc
/// refuses. That row records that its specimen's fixture was never committed to this repository;
/// this arm commits it as a runnable file. Per gunbc.design_argument::guarantee_ladder (dissolution on climb), when that class climbs the arm flips
/// to `SourceRefused` and is KEPT as the regression control on the direction it established.
#[cfg(test)]
const FIXTURE_PHANTOM_MARKER_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/phantom_marker_applied_probe.dag";

/// The non-applied arm. See `FIXTURE_PHANTOM_MARKER_GREEN_PATH` for what the pair discriminates.
#[cfg(test)]
const FIXTURE_PHANTOM_MARKER_RED_PATH: &str =
    "fixtures/fixture_closure_rustc/phantom_marker_non_applied_probe.dag";

/// THE ERROR CLASS THIS PAIR'S RED CARRIES, MEASURED RATHER THAN PREDICTED, AND THE PREDICTION
/// THAT MISSED IS RECORDED BESIDE IT BECAUSE IT IS A FINDING.
///
/// The witness's ceiling row describes a BROAD classifier that substitutes a marker struct and
/// earns `E0308` at the parent boundary, against a POSITIONAL classifier that "exposes the
/// unsupported non-applied projection" and earns `E0573`. This pair was authored expecting
/// `E0573` on that reading and RAN. What rustc actually said about the shipped emitter's output,
/// in the red arm's own emitted module, was:
///
/// ```text
/// error[E0308]: mismatched types
///   --> src/fixture_closure_rustc_phantom_marker_non_applied_probe.rs:25:5
/// 24 | pub fn non_applied_field_as_marker(subject: Rc<NonApplied>) -> Marker {
///    |                                                                ------ expected `Marker` because of return type
/// 25 |     subject.value.clone()
///    |     ^^^^^^^^^^^^^^^^^^^^^ expected `Marker`, found `Alpha`
/// ```
///
/// So the emitted module carries BOTH an `Alpha` TYPE and a `Marker::Alpha` VARIANT: the field
/// annotation binds the former, the declared return wants the latter, and the refusal lands at the
/// parent boundary as `E0308`. `E0573` — the code you get when the spelling names nothing that is
/// a type at all — was NOT reproduced. That is why the expectation here is the route's own
/// `FIXTURE_RED_EXPECTED_RUSTC_CODE` rather than a second constant: the class this arm carries is
/// the one that constant already names, and inventing a parallel spelling of it to match a
/// prediction the run falsified would be authoring the answer instead of reading it.
///
/// WHY IT WAS NEVER GOING TO REPRODUCE, WHICH IS A FACT ABOUT THE FIXTURE AND NOT ABOUT THE
/// EMITTER. The `E0573` arm belongs to a classifier this source cannot select. Both arms here
/// declare their markers LOCALLY, so neither exercises the imported-marker construction
/// `emit_specific_import_block` decides — which is where those two classifiers diverge. The
/// prediction was mis-scoped from the start; the run is what exposed it.
///
/// WHAT IS NOT CLAIMED. This measures ONE construction — a single-module coproduct whose unit
/// variant stands in a record field, with no import in the path. It does not establish that no
/// construction in this class earns `E0573`, does not adjudicate the witness's `E0573` sentence,
/// and — although the `E0308`-with-a-substituted-marker shape it measured resembles the signature
/// that row attributes to the BROAD arm — is NOT evidence about which classifier ships, because it
/// is not that row's construction.
/// The phantom-marker pair, assembled from the SAME arm runner the route's own pair uses — a
/// fourth discrimination, not a fourth harness.
#[cfg(test)]
pub(crate) fn run_phantom_marker_identity_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_PHANTOM_MARKER_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_PHANTOM_MARKER_RED_PATH, probe_root),
    }
}

/// THE THREE EMITTER ARMS THE WIDENED 00_compile CLOSURE EXPOSED, EACH POSED TO RUSTC (node
/// adhoc-7f877994-e3a).
///
/// All three were found the same way and none of them is a spelling question, which is why they are
/// here and not in a substring witness. #11011 widened the emitted closure to carry
/// `extdeps.rust.cargo_build` and `extdeps.exec.command`, the first execution of that route emitted
/// a crate rustc refused with 28 errors, and every one of the 28 fell into one of three classes:
/// an empty-map turbofish naming type formals that do not exist at the point it was written (E0425),
/// a `List<String>` handed to `Command::arg` as one argument (E0277), and the concat form of `append`
/// spelled as the snoc bridge (E0308).
///
/// EACH ARM IS ITS OWN GREEN SO A REGRESSION IS ATTRIBUTED. One fixture carrying all three shapes
/// would redden as a single fact and say nothing about which emitter decision broke; three fixtures
/// name three decisions. Each pair's red is the route's own `FIXTURE_RED_PATH`, adjudicated by the
/// same predicate with the same expected rustc code -- the established proof that the route can
/// still fail -- so what each pair adds is its green arm, exactly as the nested-refinement-cast pair
/// does.
///
/// EVERY ONE OF THESE GREENS WAS MEASURED RED FIRST, on the seed as it stood before the repair:
/// `rc_empty_map::<K, V>()` at the data initializer and the fn body (the fold position was already
/// correct and is in the fixture as the arm that must not regress), `.arg(extra_args)` at four argv
/// positions, and `v1_rt::append` at all six append declarations. The fixtures are the REDs, not
/// descriptions of them.
#[cfg(test)]
const FIXTURE_EMPTY_MAP_TURBOFISH_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/empty_map_data_turbofish_probe.dag";

/// See `FIXTURE_EMPTY_MAP_TURBOFISH_GREEN_PATH`.
#[cfg(test)]
const FIXTURE_ARGV_WORD_LIST_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/argv_word_list_splice_probe.dag";

/// THE RED FOR THE LOCATED ARGV-TYPE REFUSAL: an Int in a shell argv must emit compile_error!,
/// never emit_simple_expr leftover. rustc refusing this fixture's emitted module with that
/// sentence is the class; E0308 is a different subject (the route's text-boundary red).
///
/// SEED DELTA (ctrl hand-Rust receipt): test-only items in this existing host
/// (`FIXTURE_ARGV_NON_STRING_RED_PATH`, `FIXTURE_ARGV_NON_STRING_EXPECTED`,
/// `fixture_argv_non_string_discrimination_passed`). No new production route; no deleted
/// scaffold. WHY RUST: the discriminator is rustc-on-emitted-crate; a `.dag` claim cannot be
/// that verdict. PURPOSE: `gunbc.v1.v1_maintenance_standing` `v1_seed_standing` — the argv
/// splice has to stay an executed RED for native emit. Lane `v1-hand-queue-drain`. Deferral:
/// delete these three with the rest of this file's fixture pairs when the native compiler
/// owns `v1.compiler.emit_rust` `emit_shell_call` argv classification and this pair is a v2
/// claim on the emitted crate.
#[cfg(test)]
const FIXTURE_ARGV_NON_STRING_RED_PATH: &str =
    "fixtures/fixture_closure_rustc/argv_non_string_element_probe.dag";

#[cfg(test)]
const FIXTURE_ARGV_NON_STRING_EXPECTED: &str = "argv element is not String or List<String>";

/// See `FIXTURE_EMPTY_MAP_TURBOFISH_GREEN_PATH`.
#[cfg(test)]
const FIXTURE_APPEND_CONCAT_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/append_concat_form_probe.dag";

/// The empty-map turbofish pair -- subject `v1.compiler.emit_rust` `rust_empty_map_init_expr`.
#[cfg(test)]
pub(crate) fn run_empty_map_turbofish_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_EMPTY_MAP_TURBOFISH_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_RED_PATH, probe_root),
    }
}

/// The argv word-list splice pair -- subject `v1.compiler.emit_rust` `emit_shell_call`.
/// Green: List<String> splices compile. Red: a non-string argv element is a located compile_error!
/// in the fixture's own emitted module (not the route's E0308 text-boundary red).
#[cfg(test)]
pub(crate) fn run_argv_word_list_splice_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_ARGV_WORD_LIST_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_ARGV_NON_STRING_RED_PATH, probe_root),
    }
}

#[cfg(test)]
fn fixture_dir_rs_contains(dir: &std::path::Path, needle: &str) -> bool {
    let Ok(walker) = std::fs::read_dir(dir) else {
        return false;
    };
    walker.filter_map(|e| e.ok()).any(|e| {
        let path = e.path();
        if path.is_dir() {
            fixture_dir_rs_contains(&path, needle)
        } else {
            path.extension().is_some_and(|x| x == "rs")
                && std::fs::read_to_string(&path).is_ok_and(|s| s.contains(needle))
        }
    })
}

#[cfg(test)]
fn fixture_emitted_rs_contains(outcome: &FixtureClosureOutcome, needle: &str) -> bool {
    match outcome {
        FixtureClosureOutcome::Measured { crate_dir, .. } => {
            fixture_dir_rs_contains(std::path::Path::new(crate_dir), needle)
        }
        _ => false,
    }
}

#[cfg(test)]
pub(crate) fn fixture_argv_non_string_discrimination_passed(pair: &FixtureDiscrimination) -> bool {
    fixture_closure_compiled(&pair.green)
        && !fixture_emitted_rs_contains(&pair.green, "unsupported simple expr")
        && fixture_emitted_rs_contains(&pair.green, "range_words_named")
        && fixture_closure_reached_rustc(&pair.red)
        && !fixture_closure_compiled(&pair.red)
        && fixture_closure_attributed_line(&pair.red).is_some()
        && fixture_closure_attributed_diagnostic(&pair.red)
            .is_some_and(|diagnostic| diagnostic.contains(FIXTURE_ARGV_NON_STRING_EXPECTED))
}

/// The append concat-form pair -- subject `v1.compiler.emit_rust`
/// `rust_append_call_is_concat_form`.
#[cfg(test)]
pub(crate) fn run_append_concat_form_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_APPEND_CONCAT_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_RED_PATH, probe_root),
    }
}

/// THE SHELL PROJECTION'S RETURN CONVENTION, A PERMANENT REGRESSION CONTROL
/// (`gunbc.recurring_failure_mode` `shell_projection_return_convention_selected_by_arity`).
///
/// THE SUBJECT IS ONE EMITTER DECISION: `v1.compiler.emit_rust` `emit_shell_return` used to wrap a
/// shell operation's value in `Ok(..)` only when the declared output carried MORE THAN ONE field,
/// while the same declaration signs the method `Result<.., Box<dyn Error>>`, so a single-field
/// output was refused by rustc `E0308`. The convention is now unconditional and arity decides only
/// the value's shape. Per gunbc.design_argument::guarantee_ladder (dissolution on climb) the one-field arm FLIPPED to compiling and is KEPT: both
/// arms must now compile, and a refused one-field arm means the arity fork returned.
///
/// THE TWO ARMS DIFFER IN ONE AUTHORED THING — how many fields the output block declares — so the
/// pair still isolates the arity. (The constant keeps its historical `RED` name: it names the arm
/// that was the known hole, not an expectation.)
#[cfg(test)]
const FIXTURE_SHELL_SINGLE_FIELD_PROJECTION_RED_PATH: &str =
    "fixtures/fixture_closure_rustc/shell_single_field_projection_probe.dag";

/// The control. See `FIXTURE_SHELL_SINGLE_FIELD_PROJECTION_RED_PATH`.
#[cfg(test)]
const FIXTURE_SHELL_MULTI_FIELD_PROJECTION_GREEN_PATH: &str =
    "fixtures/fixture_closure_rustc/shell_multi_field_projection_probe.dag";

/// The projection-arity pair, assembled from the SAME arm runner and adjudicated by the SAME
/// predicate the route's own pair uses. Unlike the three emitter-arm pairs above, BOTH arms here are
/// this pair's own: the claim is about the difference between them, so borrowing the route's red
/// would measure nothing about the arity.
#[cfg(test)]
pub(crate) fn run_shell_projection_arity_discrimination(
    probe_root: &PrivateProbeRoot,
) -> FixtureDiscrimination {
    FixtureDiscrimination {
        green: fixture_arm_verdict(FIXTURE_SHELL_MULTI_FIELD_PROJECTION_GREEN_PATH, probe_root),
        red: fixture_arm_verdict(FIXTURE_SHELL_SINGLE_FIELD_PROJECTION_RED_PATH, probe_root),
    }
}

/// The pair passes only when BOTH directions hold: the control compiled, and the meaning-level
/// fixture was refused BY RUSTC, in its own emitted module, WITH THE ERROR CLASS THE ARM CLAIMS.
///
/// A `SourceRefused` red does NOT pass. gunbc refusing the fixture is a different and better
/// outcome — it means the wall climbed — but it is not this pair's subject, and reporting it as
/// a pass here would let the route's evidence green while nothing reached rustc at all.
///
/// THE ERROR CODE IS PART OF THE RED, AND WITHOUT IT THE ARM CLAIMED MORE THAN IT CHECKED. An
/// earlier revision required only that SOME diagnostic line name the fixture's emitted module, so
/// any refusal reported in that file passed: a fixture edited into a syntax error, an emitter
/// regression producing an unresolved path, an arity fault — every one of them reds the arm in
/// the right file and none of them is the class this pair adjudicates. The arm would have gone on
/// reporting PASSED while the text-boundary subject it names had stopped being the subject.
#[cfg(test)]
pub(crate) fn fixture_discrimination_passed(pair: &FixtureDiscrimination) -> bool {
    fixture_closure_compiled(&pair.green)
        && fixture_closure_reached_rustc(&pair.red)
        && !fixture_closure_compiled(&pair.red)
        && fixture_closure_attributed_line(&pair.red).is_some()
        && fixture_closure_attributed_diagnostic(&pair.red)
            .is_some_and(|diagnostic| diagnostic.contains(FIXTURE_RED_EXPECTED_RUSTC_CODE))
}

/// EACH ARM REPORTS ITS OWN DIAGNOSTIC, NOT A VERDICT ABOUT ITSELF.
///
/// A pass/fail per arm is not enough for the thing this route exists to carry. A two-arm emitter
/// discriminator separates its arms BY WHAT RUSTC SAID -- one arm `E0308 expected Quantity found
/// Time`, the other `E0573 expected type found variant` -- and a route reporting only that both
/// arms were red cannot tell those two apart, so it cannot discriminate the emitter behaviours
/// that produced them. So every arm's diagnostic lines are reported, red or green, and the
/// summary sits beside them rather than replacing them.
#[cfg(test)]
pub(crate) fn fixture_discrimination_report(pair: &FixtureDiscrimination) -> Vec<String> {
    let mut lines = vec![format!(
        "fixture-closure: control {}",
        fixture_closure_summary(&pair.green)
    )];
    lines.extend(
        fixture_arm_diagnostic_lines("control", &pair.green)
            .into_iter()
            .map(|line| format!("fixture-closure: {line}")),
    );
    lines.push(format!(
        "fixture-closure: red     {}",
        fixture_closure_summary(&pair.red)
    ));
    lines.extend(
        fixture_arm_diagnostic_lines("red", &pair.red)
            .into_iter()
            .map(|line| format!("fixture-closure: {line}")),
    );
    lines.push(format!(
        "fixture-closure: red attribution {}",
        fixture_closure_attributed_line(&pair.red).unwrap_or("unattributed")
    ));
    lines.push(format!(
        "fixture-closure: red diagnostic {} (expected {})",
        fixture_closure_attributed_diagnostic(&pair.red).unwrap_or("none"),
        FIXTURE_RED_EXPECTED_RUSTC_CODE
    ));
    lines.push(format!(
        "fixture-closure: pair {}",
        if fixture_discrimination_passed(pair) {
            "PASSED"
        } else {
            "FAILED"
        }
    ));
    lines
}

/// One arm's diagnostics, whatever arm the outcome took.
///
/// A gunbc refusal reports the diagnostic gunbc produced; a cargo run reports what cargo said.
/// Neither is silently rendered as the other, because the reader's next move differs: one names
/// a fixture the compiler rejected, the other names emitted bytes rustc rejected.
#[cfg(test)]
pub(crate) fn fixture_arm_diagnostic_lines(
    label: &str,
    outcome: &FixtureClosureOutcome,
) -> Vec<String> {
    match outcome {
        FixtureClosureOutcome::SourceRefused { first, .. } => {
            vec![format!("{label}| gunbc {first}")]
        }
        FixtureClosureOutcome::CrateNotWritten { cause } => {
            vec![format!("{label}| not-written {cause}")]
        }
        FixtureClosureOutcome::Measured { cargo, .. } => cargo_verdict_stderr_tail(cargo)
            .lines()
            .map(|line| format!("{label}| cargo {line}"))
            .collect(),
    }
}

/// THE BUILD'S FLAGS, ONCE: the argv after the cargo binary and before the crate-specific
/// `--manifest-path`, spelled here and nowhere else so the build that runs them and the native
/// product key that names them cannot disagree (`probe_build_configuration_for_key`).
fn probe_cargo_build_flags() -> Vec<String> {
    vec![
        "build".to_string(),
        "--release".to_string(),
        // The fetch is its own spawn (`probe_cargo_fetch_command`); the build may not touch the
        // network, so no transport outcome can reach the build's verdict.
        "--offline".to_string(),
        "--locked".to_string(),
        // The structured stream is what `read_cargo_json` joins on: warnings are counted per
        // package from `compiler-message` records, never by scanning text.
        "--message-format".to_string(),
        "json".to_string(),
        "--color".to_string(),
        "never".to_string(),
    ]
}

/// The build-configuration axis of a native product's key: the flags the build runs
/// (`probe_cargo_build_flags`), both rustflags channels it sets, read from the same values the
/// command is built from, and the cargo configuration the build's cargo discovers from the probe
/// root and the cargo home -- a discovered config changes the product bytes, so an axis that
/// missed it could serve a product built under a configuration this run never observed.
pub(crate) fn probe_build_configuration_for_key(probe_root: &Path) -> Result<String, String> {
    probe_build_configuration_for_key_with(probe_root, None)
}

/// The same axis with its two discovery roots injectable: `probe_root` is the directory the build
/// runs from (its ancestors are cargo's config discovery chain) and `cargo_home_override` replaces
/// the environment's `CARGO_HOME` for controls only -- production passes `None` and cargo's own
/// resolution (``CARGO_HOME``, else `$HOME/.cargo`) applies.
pub(crate) fn probe_build_configuration_for_key_with(
    probe_root: &Path,
    cargo_home_override: Option<&Path>,
) -> Result<String, String> {
    let config_digest = discovered_cargo_config_digest(probe_root, cargo_home_override)?;
    Ok(format!(
        "{};RUSTFLAGS={};ENCODED_RUSTFLAGS={};DISCOVERED_CARGO_CONFIG={config_digest}",
        probe_cargo_build_flags().join(" "),
        WARNING_DENIAL_RUSTFLAGS,
        WARNING_DENIAL_ENCODED_RUSTFLAGS
    ))
}

/// THE CARGO CONFIG THE BUILD'S CARGO DISCOVERS, folded into one digest. Cargo reads its home
/// config (`$CARGO_HOME/config[.toml]`, the home being the override, else `$CARGO_HOME`, else
/// `$HOME/.cargo`) and then every `.cargo/config[.toml]` along the ancestor chain of the build's
/// working directory; each admitted file changes the product bytes it can reach (`[profile.*]`,
/// `[source]`, `[registries]`, ...), so all of them enter one digest. Labels are machine-
/// independent (kind and ancestor depth, never absolute paths), and entries sort, so equal
/// discovery on different hosts mints the same digest. A config that exists but cannot be read
/// is a typed refusal: it still changes the product while its contents are unknown, so the key
/// may not be minted over it. The probe crate's own directory chain under the target tree is
/// created by this lane alone and carries no config; an attacker who can write there can write
/// anywhere the key cannot defend, so it is out of the digest's admitted roots by intent.
fn discovered_cargo_config_digest(
    probe_root: &Path,
    cargo_home_override: Option<&Path>,
) -> Result<String, String> {
    let cargo_home: Option<PathBuf> = match cargo_home_override {
        Some(home) => {
            reject_unnormalized_cargo_home(home, "CARGO_HOME")?;
            Some(home.to_path_buf())
        }
        // Both reads mirror how cargo reads them at the pinned commit: cargo resolves its home
        // through the `home` crate, whose `cargo_home()` reads CARGO_HOME and whose `home_dir()`
        // reads HOME - both via `env::var_os`, OsString all the way. var_os here is the SAME
        // way cargo reads, so a non-UTF-8 value is treated identically on both sides.
        None => account_home_fallback(
            std::env::var_os("CARGO_HOME").as_deref(),
            std::env::var_os("HOME").as_deref(),
            probe_root,
            &effective_account_home(),
        )?,
    };
    discovered_cargo_config_digest_at(probe_root, cargo_home.as_deref())
}

/// Cargo lexically normalizes an absolute `CARGO_HOME` (`cargo-util` `paths::normalize_path` at
/// cargo 3acc79c0c), so `…/missing/../home` names `…/home` to the build's cargo while a plain
/// fold would name the unnormalized path. This lane refuses rather than reimplement that walk:
/// a `.` or `..` component means the home the digest folds may not be the home cargo reads, and
/// the key may not be minted over that disagreement.
fn reject_unnormalized_cargo_home(home: &Path, kind: &str) -> Result<(), String> {
    if home.components().any(|c| {
        matches!(
            c,
            std::path::Component::CurDir | std::path::Component::ParentDir
        )
    }) {
        return Err(format!(
            "CargoHomePathUnnormalized: {kind} {} carries a . or .. component; cargo normalizes \
             that path lexically and this lane will not mint a key over a home it has not \
             normalized",
            home.display()
        ));
    }
    Ok(())
}

/// The same digest over an ALREADY-RESOLVED cargo home (`None` admits no home config at all),
/// so a control observes the discovery fold with no environment at all: the account-home control
/// passes the pair `(None, None)` for the env vars and the account directory for the effective
/// home, exactly what production's `account_home_fallback` yields when both vars are absent.
pub(crate) fn probe_build_configuration_for_key_with_roots(
    probe_root: &Path,
    cargo_home: Option<&Path>,
) -> Result<String, String> {
    let config_digest = discovered_cargo_config_digest_at(probe_root, cargo_home)?;
    Ok(format!(
        "{};RUSTFLAGS={};ENCODED_RUSTFLAGS={};DISCOVERED_CARGO_CONFIG={config_digest}",
        probe_cargo_build_flags().join(" "),
        WARNING_DENIAL_RUSTFLAGS,
        WARNING_DENIAL_ENCODED_RUSTFLAGS
    ))
}

fn discovered_cargo_config_digest_at(
    probe_root: &Path,
    cargo_home: Option<&Path>,
) -> Result<String, String> {
    // PASS 1 folds every discovered file's bytes and parsed-table facts; PASS 2 (below, after
    // every occurrence has folded) decides root binding, because the merged [env] rule needs
    // EVERY file's relative declarations before any file is bound: cargo merges nearer configs
    // first and the winning entry keeps the definition of the table it merged into
    // (cargo@083ac5135f96 mod.rs L1328, config_value.rs L177, schema.rs L475-L502), so a
    // relative declaration in any one file makes every file declaring that variable an input
    // of the effective config. Cross-file ACCUMULATED values (arrays) keep their own defining
    // directories and are covered by the per-file walk alone.
    let mut folds: Vec<DiscoveredConfigFold> = Vec::new();
    // CARGO'S ANCESTOR CHAIN IS LEXICAL FROM A PHYSICAL ANCHOR: its walk starts at the process
    // working directory (`GlobalContext::cwd` via `std::env::current_dir`, which is the `getcwd`
    // syscall - the KERNEL-RESOLVED path), and `paths::ancestors(pwd, search_stop_path)` is then
    // pure `path.parent()` iteration (rust-lang/cargo@083ac5135f96
    // crates/cargo-util/src/paths.rs L433-470), canonicalizing nothing further. So the anchor is
    // canonicalized here (a build handed to us through a symlinked path walks the ancestors the
    // build's cargo really sees - control `the_config_discovery_follows_the_physical_build_directory`),
    // while the HOME below stays the RAW string as cargo takes it from `CARGO_HOME` (only
    // `paths::normalize_path`ed), because cargo's `seen_dir.contains(home)` compares that raw
    // string against the physical-derived chain. The only production setter of a walk stop is
    // `cargo install` (src/bin/cargo/commands/install.rs), never a plain `cargo build`, so a
    // build's walk reaches the filesystem root; `__CARGO_TEST_ROOT`, when set, replaces the stop
    // (paths.rs L445) and is honoured here because it then changes what the build's cargo reads.
    let build_root = if probe_root.is_absolute() {
        std::fs::canonicalize(probe_root).map_err(|e| {
            format!(
                "CargoConfigDiscoveryUnrootable: {} cannot be resolved to its physical path: {e}",
                probe_root.display()
            )
        })?
    } else {
        let cwd = std::env::current_dir().map_err(|e| {
            format!(
                "CargoConfigDiscoveryUnrootable: relative probe root {} cannot be joined to a \
                 working directory: {e}",
                probe_root.display()
            )
        })?;
        std::fs::canonicalize(cwd.join(probe_root)).map_err(|e| {
            format!(
                "CargoConfigDiscoveryUnrootable: {} cannot be resolved to its physical path: {e}",
                probe_root.display()
            )
        })?
    };
    // Cargo reads this variable as a UTF-8 String (cargo@083ac5135f96
    // crates/cargo-util/src/paths.rs, PathAncestors::new: `env::var("__CARGO_TEST_ROOT").ok()`),
    // so a value that is not valid UTF-8 is UNSET for cargo and its ancestor walk reads on
    // above the named ancestor. A `var_os` read here would STOP this walk where cargo walks
    // on, folding two different parent configurations into ONE key - a collision, not a miss,
    // and the same incompleteness this file exists to remove.
    let stop_at = std::env::var("__CARGO_TEST_ROOT").ok().map(PathBuf::from);
    let mut ancestor_cargo_dirs: Vec<PathBuf> = Vec::new();
    let mut depth = 0usize;
    let mut cursor = build_root;
    loop {
        let candidate = cursor.join(".cargo");
        ancestor_cargo_dirs.push(candidate.clone());
        for path in cargo_config_files_at(&candidate, &format!("ancestor-{depth}"))? {
            let name = path
                .file_name()
                .and_then(|n| n.to_str())
                .unwrap_or("config");
            collect_discovered_cargo_config(
                &path,
                &format!("ancestor-{depth}/.cargo/{name}"),
                &mut std::collections::BTreeSet::new(),
                &mut folds,
            )?;
        }
        if stop_at.as_ref().is_some_and(|stop| stop == &cursor) {
            break;
        }
        match cursor.parent() {
            Some(parent) => {
                cursor = parent.to_path_buf();
                depth += 1;
            }
            None => break,
        }
    }
    // CARGO SKIPS THE HOME WHEN THE ANCESTOR WALK ALREADY MET THAT DIRECTORY, COMPARING THE
    // RAW STRINGS: `walk_tree` inserts every ancestor's `.cargo` into `seen_dir: HashSet<PathBuf>`
    // (whether or not that directory holds a config file) and folds the home config only
    // `if !seen_dir.contains(home)` (rust-lang/cargo@083ac5135f96
    // src/cargo/util/context/mod.rs L1674-1691). The comparison is raw `PathBuf` equality, and
    // there is NO physical-file or (fd,ino) deduplication anywhere in the walk:
    // `same_file::Handle` appears only in `get_file_path`'s both-spellings warning (L1620-1665),
    // and the `seen` sets in `load_file`/`_load_file` (L1277, L1347) are per-call include-cycle
    // guards. So a home spelled differently from - or symlinked to - a met ancestor `.cargo` is
    // NOT skipped: cargo loads that file a second time, arrays ACCUMULATE across the two
    // discoveries, and each relative value keeps its own defining directory - cargo joins
    // relative values to `Definition::root`, the directory ABOVE the defining file's `.cargo`
    // (src/cargo/util/context/value.rs L105-112; util/context/path.rs L32-33,
    // util/context/schema.rs L492-509). A home that merely resolves to a met ancestor's
    // directory therefore folds here too, named by its own spelling, exactly as cargo reads it.
    // Each occurrence keeps its own per-occurrence repeat set: a repeated physical file inside
    // ONE occurrence's include graph still refuses.
    if let Some(home) = cargo_home {
        if !ancestor_cargo_dirs.iter().any(|met| met == home) {
            for path in cargo_config_files_at(home, "cargo-home")? {
                let name = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("config");
                collect_discovered_cargo_config(
                    &path,
                    &format!("cargo-home/{name}"),
                    &mut std::collections::BTreeSet::new(),
                    &mut folds,
                )?;
            }
        }
    }
    // PASS 2: root binding. REL is the cross-file union of relative variable declarations over
    // this probe's whole discovered set; a file binds when the per-file walk fired OR it
    // declares a variable some file declared relative. The bound root is the file's definition
    // root - the grandparent of its `.cargo` directory, RAW spelling as discovery named it
    // (cargo takes Definition::root from the path it read, only normalize_path'd), folded as
    // the ROOT BYTES IN HEX: lossless by construction (std::os::unix::ffi::OsStrExt::as_bytes),
    // no Display or Debug round-trip whose escaping rules could shift with the toolchain.
    let mut rel: std::collections::BTreeSet<&str> = std::collections::BTreeSet::new();
    for fold in &folds {
        rel.extend(fold.env_relative.iter().map(String::as_str));
    }
    let mut entries: Vec<String> = Vec::new();
    for fold in &folds {
        let bind = fold.other_fires || fold.env_decls.iter().any(|var| rel.contains(var.as_str()));
        if bind {
            let root = fold
                .path
                .parent()
                .and_then(|parent| parent.parent())
                .ok_or_else(|| {
                    format!(
                        "CargoConfigUnrootable: {} has no grandparent directory to name cargo's \
                     definition root for its relative values",
                        fold.path.display()
                    )
                })?;
            let hex: String = std::os::unix::ffi::OsStrExt::as_bytes(root.as_os_str())
                .iter()
                .map(|byte| format!("{byte:02x}"))
                .collect();
            entries.push(format!(
                "{}\u{1c}root={hex}\u{1c}={}",
                fold.label, fold.body
            ));
        } else {
            entries.push(format!("{}={}", fold.label, fold.body));
        }
    }
    entries.sort();
    let preimage = entries.join("\u{1f}");
    Ok(format!("{:x}", sha2::Sha256::digest(preimage.as_bytes())))
}

/// The config key SEGMENTS whose values cargo 1.93 can resolve RELATIVE TO a definition root -
/// the directory above the defining file's `.cargo` (rust-lang/cargo@083ac5135f96
/// src/cargo/util/context/value.rs L105-112) - enumerated conservatively from the pinned
/// source, unstable and non-build consumers included:
/// - `paths` entries: tests/testsuite/path.rs L1214 and L1573 (`b/.cargo/config.toml` with
///   `paths = ["../a"]` resolves `../a` against that config's root);
/// - `target-dir`, `build-dir`, `rustc-wrapper`, `rustc-workspace-wrapper`, `rustc`,
///   `rustdoc`, `out-dir`, `artifact-dir`, `dep-info-basedir` (`build.*`,
///   src/cargo/util/context/schema.rs L195-L214; `build.target-dir` also mod.rs L682;
///   `build.rustc`/`build.rustdoc` tools, mod.rs L1794-1812, `ConfigRelativePath`);
/// - `target` for custom JSON target files (schema.rs L275-L297);
/// - `relative` (`[env] <k>.relative`, src/cargo/util/context/schema.rs L492-L502);
/// - `linker`, `runner` (src/cargo/util/context/target.rs L97-L127, `OptValue<
///   ConfigRelativePath>` / `OptValue<PathAndArgs>`; util/context/path.rs L32-33, L75);
/// - `directory`, `local-registry` (src/cargo/sources/config.rs L277-L283);
/// - `cainfo`, `proxy-cainfo` (src/cargo/util/network/http.rs L60-L67);
/// - `index` for relative file URLs (`registries.*.index`, mod.rs L1725-L1734);
/// - `credential-provider`, `global-credential-providers`, `credential-alias`
///   (src/cargo/util/auth/mod.rs L30-L54, L105-L126, L346-L367);
/// - `browser` (`doc.browser`, src/cargo/ops/cargo_doc.rs L79-L80) and `root`
///   (`install.root`, src/cargo/ops/common_for_install_and_uninstall.rs L550-L558);
/// - `path` and `patch`, `path-bases` (`patch.*.*.path`, `path-bases.*`;
///   src/cargo/core/workspace.rs L484-L518, src/cargo/util/toml/mod.rs L2439-L2447).
/// This is ONE segment more than the conservative 26-count reading: `patch` is kept because
/// `patch.*.*.path` values resolve under the `patch` table. The walk that consults this list
/// (`cargo_segments_hit_semantic_key`) is deliberately over-approximate in three stated ways,
/// every one of which separates digests for distinct homes - a cache MISS, never a collision,
/// the safe direction; the collision side is MISSING a key cargo really resolves:
/// - VALUE-BLIND: the name fires whatever its value, including `relative = false`, which cargo
///   does not resolve;
/// - CASE-INSENSITIVE: the match lowercases, where cargo's table lookups are case-sensitive;
/// - GENERIC NAMES: `target` fires on unrelated `[target.<triple>]` tables, and `index`,
///   `root`, `path`, `patch` are common words that fire where cargo reads no path at all.
/// A folded file that binds (per the rule in `discovered_cargo_config_digest_at`: this list,
/// or a merged-`[env]` participation) contributes its definition root - the directory above
/// the file's `.cargo`, cargo's `Definition::root` - to the digest, so two byte-identical
/// configs whose relative values cargo resolves against different directories cannot share a
/// key. A file that binds nothing folds as bare bytes, so two worktree roots carrying
/// identical non-relative config keep ONE key. The product key's pinned `toolchain` axis
/// (rustc -vV, with the resolved cargo's identity) bounds this enumeration against a future
/// cargo's relative-key set.
const CARGO_RELATIVE_SEMANTIC_KEYS: [&str; 27] = [
    "paths",
    "target-dir",
    "path",
    "linker",
    "runner",
    "local-registry",
    "directory",
    "relative",
    "rustc",
    "rustdoc",
    "build-dir",
    "rustc-wrapper",
    "rustc-workspace-wrapper",
    "out-dir",
    "artifact-dir",
    "dep-info-basedir",
    "target",
    "cainfo",
    "proxy-cainfo",
    "index",
    "credential-provider",
    "global-credential-providers",
    "credential-alias",
    "browser",
    "root",
    "patch",
    "path-bases",
];

/// One folded config file before root binding: its fold label, the path discovery named it by
/// (its grandparent directory is cargo's `Definition::root`), the raw bytes, and the parsed-
/// table facts the binding rule needs. Root binding is DEFERRED to the rule in
/// `discovered_cargo_config_digest_at` because the merged `[env]` case needs every folded
/// file's facts before any file is bound.
struct DiscoveredConfigFold {
    label: String,
    path: PathBuf,
    body: String,
    other_fires: bool,
    env_decls: Vec<String>,
    env_relative: Vec<String>,
}

/// Key-name walk over the ONE parsed TOML table every admitted config file receives: fires iff
/// a DECODED key segment at any depth (tables, inline tables, arrays of tables; dotted keys
/// split on `.`) equals a member of `CARGO_RELATIVE_SEMANTIC_KEYS`, regardless of the key's
/// value. The three stated over-approximations (value-blind, case-insensitive, generic names)
/// and the per-segment cargo sources are on the const. The walk fires wherever the retired
/// line-scan fired (same trim, quote-trim and lowercase), plus every position the line-scan
/// could not see: rhs inline tables (`[env] ASSET = { relative = true }`), decoded quoted and
/// escaped keys, and any nesting depth. Unparseable TOML never reaches this walk:
/// `collect_discovered_cargo_config` parses first and refuses with `CargoConfigUnparseable`.
fn cargo_segments_hit_semantic_key(table: &toml::Table) -> bool {
    fn segment_hits(key: &str) -> bool {
        key.split('.')
            .map(|segment| {
                segment
                    .trim()
                    .trim_matches('"')
                    .trim_matches('\'')
                    .to_ascii_lowercase()
            })
            .any(|segment| CARGO_RELATIVE_SEMANTIC_KEYS.contains(&segment.as_str()))
    }
    fn value_hits(value: &toml::Value) -> bool {
        match value {
            toml::Value::Table(nested) => table_hits(nested),
            toml::Value::Array(items) => items.iter().any(value_hits),
            _ => false,
        }
    }
    fn table_hits(table: &toml::Table) -> bool {
        table
            .iter()
            .any(|(key, value)| segment_hits(key) || value_hits(value))
    }
    // The table/array walk recurses on INPUT-shaped values, so it runs under the value-depth
    // guard like every other Value walker in this crate (gunbc.recurring_failure_mode
    // recursion_over_value_depth_uncounted_by_the_call_limit; enforced by build.rs).
    crate::v1_interpreter::value_depth_guarded(|| table_hits(table))
}

/// The key by which a config file replaces a dependency's source with a local folder: `paths`,
/// `patch.*.*.path`, `source.*.directory` or `source.*.local-registry`. The lock's checksums cover
/// a local registry's archives, but not the index cargo resolves features from.
fn cargo_local_source_override(table: &toml::Table) -> Option<String> {
    let nested = |key: &str| {
        table
            .get(key)
            .and_then(toml::Value::as_table)
            .into_iter()
            .flatten()
            .filter_map(|(name, value)| Some((name, value.as_table()?)))
    };
    if table.contains_key("paths") {
        return Some("paths".to_string());
    }
    for (source, entries) in nested("source") {
        for key in ["directory", "local-registry"] {
            if entries.contains_key(key) {
                return Some(format!("source.{source}.{key}"));
            }
        }
    }
    for (source, packages) in nested("patch") {
        for (package, entry) in packages {
            if entry.as_table().is_some_and(|e| e.contains_key("path")) {
                return Some(format!("patch.{source}.{package}.path"));
            }
        }
    }
    None
}

/// Decoded variable names declared by the file's TOP-LEVEL `[env]` table (exact `env`,
/// case-sensitive - cargo looks the table up by exact key). A non-table `[env]` declares none.
fn cargo_env_declarations(table: &toml::Table) -> Vec<String> {
    match table.get("env") {
        Some(toml::Value::Table(entries)) => entries.keys().cloned().collect(),
        _ => Vec::new(),
    }
}

/// Variables of the file's TOP-LEVEL `[env]` whose entry contains a decoded `relative` segment
/// at any depth - VALUE-BLIND (`relative = false` counts; the chosen over-approximation and its
/// safe direction are on `CARGO_RELATIVE_SEMANTIC_KEYS`). Cargo merges `[env]` across the
/// discovered files, nearest first, and the winning entry KEEPS THE DEFINITION OF THE TABLE IT
/// MERGED INTO (cargo@083ac5135f96 src/cargo/util/context/mod.rs L1328, config_value.rs L177,
/// schema.rs L475-L502): a `relative` declared by a FARTHER file resolves a NEARER file's value
/// against the NEARER file's root, so the declaration alone cannot bind the file that needs
/// binding - the rule in `discovered_cargo_config_digest_at` unions these declarations across
/// every folded file and binds every file that declares a variable any file made relative.
fn cargo_env_relative_declarations(table: &toml::Table) -> Vec<String> {
    let entries = match table.get("env") {
        Some(toml::Value::Table(entries)) => entries,
        _ => return Vec::new(),
    };
    fn relative_in(value: &toml::Value) -> bool {
        match value {
            toml::Value::Table(nested) => nested.iter().any(|(key, value)| {
                key.split('.')
                    .map(|segment| {
                        segment
                            .trim()
                            .trim_matches('"')
                            .trim_matches('\'')
                            .to_ascii_lowercase()
                    })
                    .any(|segment| segment == "relative")
                    || crate::v1_interpreter::value_depth_guarded(|| relative_in(value))
            }),
            toml::Value::Array(items) => items
                .iter()
                .any(|item| crate::v1_interpreter::value_depth_guarded(|| relative_in(item))),
            _ => false,
        }
    }
    entries
        .iter()
        .filter(|(_, value)| relative_in(value))
        .map(|(key, _)| key.clone())
        .collect()
}

/// One admitted config file: `Ok(None)` when cargo would find nothing there (absent), `Err` with
/// a typed cause when it exists but cannot be named (unreadable, or not a file).
/// Cargo's own home rules: an empty `CARGO_HOME` behaves as unset (the home is `$HOME/.cargo`), a
/// relative `CARGO_HOME` resolves against the working directory the build runs from, an absolute
/// one is used as given, and with NEITHER variable carrying a value the effective account's home
/// (the passwd entry `getpwuid_r` returns for this process's euid) is cargo's home -- the same
/// fallback cargo and std take. The failed-observation answers are NOT absence: cargo's own
/// resolution fails there (its `home_dir` returns `None` and config load refuses the build), so
/// the fallback REFUSES the key with a typed cause instead of minting an absence-equivalent
/// identity that a drifted host could later disagree with.
pub(crate) fn account_home_fallback(
    cargo_home: Option<&std::ffi::OsStr>,
    home: Option<&std::ffi::OsStr>,
    build_location: &Path,
    account: &AccountHome,
) -> Result<Option<PathBuf>, String> {
    // THE ONE GUARD IS ON THE RESOLVED HOME, WHATEVER NAMED IT. Cargo runs
    // `paths::normalize_path` on the home AFTER resolution (`home` crate plus cwd-join for
    // relative values), so `..` from ANY source — `CARGO_HOME`, `HOME`, or the passwd entry —
    // names a different directory to the build's cargo than an unnormalized fold would name.
    // The guard therefore runs once per branch, after the join, on the path actually returned.
    let resolved = |home_dir: PathBuf, kind: &str| -> Result<PathBuf, String> {
        let joined = if home_dir.is_relative() {
            build_location.join(home_dir)
        } else {
            home_dir
        };
        reject_unnormalized_cargo_home(&joined, kind)?;
        Ok(joined)
    };
    // `CARGO_HOME` names the home directory itself; `HOME` needs its `.cargo` child.
    if let Some(value) = cargo_home.filter(|h| !h.is_empty()) {
        return Ok(Some(resolved(PathBuf::from(value), "CARGO_HOME")?));
    }
    if let Some(value) = home.filter(|h| !h.is_empty()) {
        return Ok(Some(resolved(PathBuf::from(value).join(".cargo"), "HOME")?));
    }
    match account {
        AccountHome::Observed(home) => {
            Ok(Some(resolved(home.join(".cargo"), "account passwd entry")?))
        }
        AccountHome::NoPasswdEntry => Err(
            "CargoAccountHomeAbsent — neither CARGO_HOME nor HOME is set and the passwd              database has no entry for the effective uid; cargo's own home resolution fails              there, so no build configuration may be assumed"
                .to_string(),
        ),
        AccountHome::Unobservable { errno, detail } => Err(format!(
            "CargoAccountHomeUnobservable — neither CARGO_HOME nor HOME is set and the account              home could not be observed (errno {errno}: {detail}); a failed lookup is not              evidence of absence"
        )),
    }
}

/// The three possible answers of the effective-account-home observation are NOT
/// interchangeable: only `Observed` makes the account-home config a real observation; a
/// failed lookup is ignorance and must refuse the key, never mint over a guess.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum AccountHome {
    /// The passwd entry named a home directory.
    Observed(PathBuf),
    /// The lookup succeeded and the database has no entry for the euid — cargo's `home_dir`
    /// returns `None` there and its config load refuses the build; no product is buildable
    /// under an assumed home, so no key may be minted.
    NoPasswdEntry,
    /// The lookup itself failed (errno kept): no answer about the account home exists.
    Unobservable { errno: i32, detail: String },
}

/// THE EFFECTIVE ACCOUNT'S HOME, via the passwd database -- the `getpwuid_r` route cargo and
/// std fall back to when `HOME` is absent or empty, including the `ERANGE` grow-and-retry loop.
/// Cargo's fallback keys on the REAL uid, so this observes the uid's entry; a process whose
/// euid differs from its uid answers for a different account than cargo would, which is
/// ignorance about cargo's home and refuses the key rather than minting over it.
pub(crate) fn effective_account_home() -> AccountHome {
    // SAFETY: getuid and geteuid take no arguments, cannot fail and touch no memory.
    account_home_observation(unsafe { libc::getuid() }, unsafe { libc::geteuid() })
}

/// The observation split so the uid/euid agreement rule is testable without changing the
/// process's ids: disagreement returns `Unobservable` before any passwd lookup, and only an
/// agreeing pair consults the database for `uid`.
pub(crate) fn account_home_observation(uid: u32, euid: u32) -> AccountHome {
    if uid != euid {
        return AccountHome::Unobservable {
            errno: 0,
            detail: format!(
                "euid {euid} differs from uid {uid}; cargo's home resolution answers for the \
                 uid's passwd entry while an effective-uid observation would answer for {euid}"
            ),
        };
    }
    // SAFETY: `getpwuid_r` writes only into the caller-provided buffer and result pointer and
    // is reentrant; the CStr read is from the filled `passwd` entry the call set.
    unsafe {
        let mut size: usize = 4096;
        loop {
            let mut buf = vec![0u8; size];
            let mut pwd: libc::passwd = std::mem::zeroed();
            let mut result: *mut libc::passwd = std::ptr::null_mut();
            let rc = libc::getpwuid_r(
                uid,
                &mut pwd,
                buf.as_mut_ptr().cast::<libc::c_char>(),
                buf.len(),
                &mut result,
            );
            if rc == libc::ERANGE {
                if size >= 1 << 20 {
                    return AccountHome::Unobservable {
                        errno: rc,
                        detail: "passwd entry did not fit in 1 MiB".to_string(),
                    };
                }
                size *= 2;
                continue;
            }
            if rc != 0 {
                return AccountHome::Unobservable {
                    errno: rc,
                    detail: format!("getpwuid_r(uid {uid}) failed"),
                };
            }
            if result.is_null() {
                return AccountHome::NoPasswdEntry;
            }
            return match std::ffi::CStr::from_ptr(pwd.pw_dir).to_str() {
                Ok(dir) if !dir.is_empty() => AccountHome::Observed(PathBuf::from(dir)),
                _ => AccountHome::Unobservable {
                    errno: 0,
                    detail: format!("passwd entry for uid {uid} names an unusable home"),
                },
            };
        }
    }
}

/// ONE admitted config file, folded with the includes it resolves. The DIGESTED VALUE IS THE
/// FILE'S EXACT BYTES: the lane never interprets ordinary keys (`[net]`, `[registries]`,
/// `[http]`, ...), so no semantic model can go stale and no ordinary config is refused. TOML is
/// parsed for ONE purpose — finding the top-level `include` key, which makes cargo merge another
/// file whose bytes the digest would otherwise never see. Every resolved include is then folded
/// with its own exact bytes, recursively, in discovery order. Anything the lane cannot resolve to
/// bytes is a typed refusal — an unparseable file, a glob it does not expand, a non-`.toml`
/// include (cargo's own extension rule), a missing required include, an include cycle — never a
/// silent mint over bytes this run has not seen.
/// Cargo reads AT MOST ONE config file per directory, preferring the extensionless `config`
/// when both spellings exist; a `config.toml` shadowed by an existing `config` is never
/// opened, so its bytes - even malformed ones - are not an input of the product. Cargo 1.93
/// asks `same_file::Handle::from_path` whether the extensionless candidate exists
/// (rust-lang/cargo@083ac5135f96 src/cargo/util/context/mod.rs L1631); this probe conservatively
/// substitutes `std::fs::metadata`, which follows symlinks, so a dangling extensionless
/// `config` symlink is NOT a selection - the TOML is selected and read like any other file,
/// and a broken target shadowed by a real `config` is never opened. A metadata error other
/// than NotFound (e.g. EACCES on the directory) is not an observation of absence: it refuses
/// the key as CargoConfigUnreadable.
fn cargo_config_files_at(dir: &Path, label: &str) -> Result<Vec<PathBuf>, String> {
    for name in ["config", "config.toml"] {
        let candidate = dir.join(name);
        match std::fs::metadata(&candidate) {
            Ok(_) => return Ok(vec![candidate]),
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
            Err(e) => {
                return Err(format!(
                    "CargoConfigUnreadable: {label} cannot inspect config candidate {} for \
                     selection: {e}",
                    candidate.display()
                ))
            }
        }
    }
    Ok(Vec::new())
}

fn collect_discovered_cargo_config(
    path: &Path,
    label: &str,
    seen: &mut std::collections::BTreeSet<PathBuf>,
    folds: &mut Vec<DiscoveredConfigFold>,
) -> Result<(), String> {
    match std::fs::metadata(path) {
        // Absent is what cargo sees when nothing is there: nothing folded, nothing refused.
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(()),
        Err(e) => Err(format!(
            "CargoConfigUnreadable: {label} at {}: {e}",
            path.display()
        )),
        Ok(meta) if !meta.is_file() => Err(format!(
            "CargoConfigInadmissible: {label} at {}: not a regular file",
            path.display()
        )),
        Ok(_) => match std::fs::read_to_string(path) {
            Err(e) => Err(format!(
                "CargoConfigUnreadable: {label} at {}: {e}",
                path.display()
            )),
            Ok(body) => {
                // A REPEATED PHYSICAL FILE ANYWHERE IN ONE OCCURRENCE'S INCLUDE GRAPH REFUSES
                // THE KEY: cargo 1.94 applies later includes with higher precedence and 1.93
                // gives no stable repeat spec this lane can model, so a silent skip would hide
                // a precedence change (side-chat P1: root includes a.toml then b.toml then an
                // optional last.toml symlinked to a.toml moves the effective opt-level 3 -> 0
                // with an unchanged digest). Two separate discovery OCCURRENCES each keep their
                // own set: cargo merges each discovered level separately, so the same physical
                // file folded by the home and by an ancestor is two reads with two labels.
                let physical = std::fs::canonicalize(path).map_err(|e| {
                    format!(
                        "CargoConfigUnrootable: {label} at {} cannot be resolved to its physical \
                         path: {e}",
                        path.display()
                    )
                })?;
                if !seen.insert(physical.clone()) {
                    return Err(format!(
                        "CargoConfigIncludeRepeatUnsupported: {label} at {} repeats a config \
                         file already read in this occurrence's include graph; cargo 1.93 gives \
                         no stable repeat semantics, so the key refuses",
                        path.display()
                    ));
                }

                // THE ONE PARSE, upstream of every use of the bytes: the walk below and the
                // include scan both consume THIS table, no second model of the file. A file
                // that does not parse is a typed refusal (the verbatim refusal the include scan
                // carried before it moved here): cargo fails the build on it, so no key may be
                // minted over it either.
                let table = body.parse::<toml::Table>().map_err(|e| {
                    format!(
                        "CargoConfigUnparseable: {label}: the TOML parser reports {e}; cargo fails                  the build on this file, so this lane refuses the key"
                    )
                })?;
                if let Some(key) = cargo_local_source_override(&table) {
                    return Err(format!(
                        "CargoConfigLocalSourceUnsupported: {label} at {} takes a dependency's \
                         source from a local folder through `{key}`; that folder's content is in \
                         no key",
                        path.display()
                    ));
                }
                folds.push(DiscoveredConfigFold {
                    label: label.to_string(),
                    path: path.to_path_buf(),
                    body,
                    other_fires: cargo_segments_hit_semantic_key(&table),
                    env_decls: cargo_env_declarations(&table),
                    env_relative: cargo_env_relative_declarations(&table),
                });
                let base = physical.parent().ok_or_else(|| {
                    format!(
                        "CargoConfigUnrootable: {label} at {} has no parent to name its include \
                         directory",
                        path.display()
                    )
                })?;
                for include in cargo_config_top_level_includes(&table, label)? {
                    if include.path.chars().any(|c| matches!(c, '*' | '?' | '[')) {
                        return Err(format!(
                            "CargoConfigIncludeGlobUnsupported: {label} includes {} with glob                              metacharacters; this lane refuses rather than half-support cargo's                              glob matcher",
                            include.path
                        ));
                    }
                    if Path::new(&include.path)
                        .extension()
                        .and_then(|e| e.to_str())
                        != Some("toml")
                    {
                        return Err(format!(
                            "CargoConfigIncludeExtUnsupported: {label} includes {}; cargo's                              include rule admits only .toml files and this lane follows it",
                            include.path
                        ));
                    }
                    if !Path::new(&include.path).is_absolute()
                        && std::fs::symlink_metadata(path)
                            .map(|m| m.file_type().is_symlink())
                            .unwrap_or(false)
                    {
                        return Err(format!(
                            "CargoConfigIncludeSymlinkUnsupported: {label} at {} is read                              through a symlink and includes {}; a relative                              include under a symlinked config resolves against the                              destination, and cargo 1.93 gives no stable spec to                              follow, so the key refuses",
                            path.display(),
                            include.path
                        ));
                    }
                    let candidate = base.join(&include.path);
                    let include_label = format!("{label}/include/{}", include.path);
                    match std::fs::metadata(&candidate) {
                        // An OPTIONAL include that is absent is what cargo skips; folding
                        // nothing is the faithful answer, and no refusal applies.
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound && include.optional => {}
                        // A REQUIRED include that is absent is not an observation of nothing:
                        // cargo refuses the build, so the lane refuses the key. The check runs
                        // HERE, at the parent that named the include, because collect's own
                        // absent-arm means "no config file was discovered" - a different fact.
                        Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                            let _ = e;
                            return Err(format!(
                                "CargoConfigUnreadable: {label} requires include {} at {}                              and it is absent; only optional includes may be missing",
                                include.path,
                                candidate.display()
                            ));
                        }
                        _ => {
                            collect_discovered_cargo_config(
                                &candidate,
                                &include_label,
                                seen,
                                folds,
                            )?;
                        }
                    }
                }
                Ok(())
            }
        },
    }
}

/// One top-level `include` entry as cargo's schema models it: a path plus `optional` (default
/// false). Shapes outside this model — a non-string scalar, an unknown key in the detailed
/// table, a table-valued `include` — are typed refusals, never a silent pass.
struct CargoConfigInclude {
    path: String,
    optional: bool,
}

/// The top-level `include` entries of ONE ALREADY-PARSED config, as cargo's schema models them:
/// a path plus `optional` (default false). Shapes outside this model — a non-string scalar, an
/// unknown key in the detailed table, a table-valued `include` — are typed refusals, never a
/// silent pass. The parse itself is upstream and singular: `collect_discovered_cargo_config`
/// parses each admitted file exactly once (refusing `CargoConfigUnparseable` there), and this
/// scan and the root-binding walk both consume that one table - a quoted `"include"` key equals
/// the bare one, and the value may be a scalar string, an array of strings, or an array of
/// detailed tables, none of which a text scan sees reliably.
fn cargo_config_top_level_includes(
    table: &toml::Table,
    label: &str,
) -> Result<Vec<CargoConfigInclude>, String> {
    let Some(value) = table.get("include") else {
        return Ok(Vec::new());
    };
    let mut includes = Vec::new();
    let mut push_include = |path: String, optional: bool| {
        includes.push(CargoConfigInclude { path, optional });
    };
    match value {
        toml::Value::String(raw) => push_include(raw.clone(), false),
        toml::Value::Array(items) => {
            for item in items {
                match item {
                    toml::Value::String(raw) => push_include(raw.clone(), false),
                    toml::Value::Table(fields) => {
                        let mut path: Option<&String> = None;
                        let mut optional = false;
                        for (key, field) in fields {
                            match (key.as_str(), field) {
                                ("path", toml::Value::String(raw)) => path = Some(raw),
                                ("optional", toml::Value::Boolean(flag)) => optional = *flag,
                                (other, _) => {
                                    return Err(format!(
                                        "CargoConfigIncludeUnmodelled: {label} carries include                                          table key {other}; this lane models only path and                                          optional and refuses anything else"
                                    ))
                                }
                            }
                        }
                        let Some(path) = path else {
                            return Err(format!(
                                "CargoConfigIncludeUnmodelled: {label} carries an include table                                  without a string path"
                            ));
                        };
                        push_include(path.clone(), optional);
                    }
                    other => {
                        return Err(format!(
                            "CargoConfigIncludeUnmodelled: {label} carries an include array                              entry of shape {other:?}"
                        ))
                    }
                }
            }
        }
        other => {
            return Err(format!(
                "CargoConfigIncludeUnmodelled: {label} carries an include of shape {other:?}"
            ))
        }
    }
    Ok(includes)
}

pub(crate) fn probe_toolchain_identity_at(build_location: &Path) -> Result<String, String> {
    let compiler = resolve_probe_compiler()?;
    probe_compiler_identity(&compiler, build_location)
}

/// The toolchain identity observed where the native lane's build runs: the caller names the
/// directory the build will run from, so a toolchain routed per working directory (a rustup shim's
/// directory pin) is described exactly as the build sees it. The directory must exist; the lane
/// creates it before minting the key.
pub(crate) fn probe_toolchain_identity_for_key(build_location: &Path) -> Result<String, String> {
    probe_toolchain_identity_at(build_location)
}

/// THE TOOLCHAIN AXIS of a native product's key: the compiler that judges the emitted text AND the
/// cargo that drives it. The build spawns the resolved `cargo` (`probe_cargo_command_bound`), so an
/// axis naming only rustc could serve a product built by a cargo that judged no part of this run.
/// The producer axis stays the rustc identity alone (`probe_toolchain_identity_for_key`), which is
/// what the restricted route and the cross-lane control fold on.
pub(crate) fn toolchain_axis_for_key(build_location: &Path) -> Result<String, String> {
    let rustc_identity = probe_toolchain_identity_at(build_location)?;
    toolchain_axis_from_cargo(
        &probe_resolved_cargo_binary(),
        build_location,
        &rustc_identity,
    )
}

/// The same axis from an ALREADY-OBSERVED rustc identity: `derive_key_for_closure` observes rustc
/// ONCE and feeds that single observation to both the producer axis and this one, so one
/// derivation spawns the compiler probe exactly once.
pub(crate) fn toolchain_axis_for_key_observed(
    build_location: &Path,
    rustc_identity: &str,
) -> Result<String, String> {
    toolchain_axis_from_cargo(
        &probe_resolved_cargo_binary(),
        build_location,
        rustc_identity,
    )
}

pub(crate) fn toolchain_axis_from_cargo(
    cargo: &str,
    build_location: &Path,
    rustc_identity: &str,
) -> Result<String, String> {
    let cargo_identity = probe_cargo_identity(cargo, build_location)?;
    Ok(format!("{rustc_identity}; cargo {cargo_identity}"))
}

/// The same axis with the cargo binary named by the caller: production reaches it only through
/// `toolchain_axis_for_key`, which resolves the cargo exactly as `probe_cargo_command_bound` does;
/// controls pass a stub path to measure the fold without mutating the environment.
pub(crate) fn toolchain_axis_for_key_with_cargo(
    cargo: &str,
    build_location: &Path,
) -> Result<String, String> {
    let rustc_identity = probe_toolchain_identity_at(build_location)?;
    toolchain_axis_from_cargo(cargo, build_location, &rustc_identity)
}

/// THE RESOLVED CARGO'S OWN IDENTITY: its `--version --verbose`, read from the same binary
/// `probe_cargo_command_bound` spawns. A different cargo can resolve, lay out and codegen the
/// same crate differently, so an identity naming only rustc is incomplete. Its failure is a
/// typed refusal -- the key may not be minted over a cargo this run could not name.
fn probe_cargo_identity(cargo: &str, build_location: &Path) -> Result<String, String> {
    let output = std::process::Command::new(cargo)
        .arg("--version")
        .arg("--verbose")
        .current_dir(build_location)
        .output()
        .map_err(|e| format!("CargoIdentityUnreadable: {cargo} --version --verbose: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "CargoIdentityUnreadable: {cargo} --version --verbose exited {}",
            output.status
        ));
    }
    let text = String::from_utf8_lossy(&output.stdout);
    let identity = text
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect::<Vec<_>>()
        .join("; ");
    if identity.is_empty() {
        return Err(format!(
            "CargoIdentityUnreadable: {cargo} --version --verbose printed nothing"
        ));
    }
    Ok(identity)
}

/// THE CARGO THE BUILD RUNS, ONCE: the binary `probe_cargo_command_bound` spawns -- `$CARGO` when
/// set, else `cargo` on `PATH`. The toolchain axis names this same resolution, so the key and the
/// spawn cannot name different cargos.
pub(crate) fn probe_resolved_cargo_binary() -> String {
    std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string())
}

/// THESE ARE LOCAL-ONLY EVIDENCE AND ARE LABELLED AS SUCH. The Rust suite was removed from CI on
/// 2026-07-11 (gunbc.design_document::ci_contract_blocks), so nothing here runs on the merge path or may be cited
/// as coverage. THE EXECUTED EVIDENCE IS THE LANE'S OWN EMITTED-BUILD LEG:
/// `build_with_discriminating_red` runs on every native-route build, and a mutation that fails to
/// go red stops the line. These add what the in-run arm cannot check on itself: a non-`Discriminated`
/// mutation is a FAILURE, not a note, and the fault targets the ENTRY'S OWN emitted module, its
/// absence refused rather than substituted for.
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "spawns cargo over an emitted closure (minutes); run with --ignored, as the sibling fixture-closure arms are"]
    fn a_qualified_parameter_default_fills_the_call_from_its_declaration_through_rustc() {
        let probe_root = local_emit_compile_probe_root().expect("probe root");
        let outcome = fixture_arm_verdict(
            "fixtures/fixture_closure_rustc/qualified_default_probe.dag",
            &probe_root,
        );
        let emitted = match &outcome {
            FixtureClosureOutcome::Measured { crate_dir, .. } => {
                let mut pending = vec![std::path::PathBuf::from(crate_dir)];
                let mut found = None;
                while let Some(dir) = pending.pop() {
                    for entry in std::fs::read_dir(&dir).into_iter().flatten().flatten() {
                        let path = entry.path();
                        if path.is_dir() && !path.ends_with("target") {
                            pending.push(path);
                        } else if path.file_name().and_then(|n| n.to_str())
                            == Some("fixture_closure_rustc_qualified_default_probe.rs")
                        {
                            found = std::fs::read_to_string(&path).ok();
                        }
                    }
                }
                found.unwrap_or_default()
            }
            _ => String::new(),
        };
        assert!(
            emitted.contains("read(crate::fixture_closure_rustc_qualified_default_base::base())")
                && !emitted.contains("compile_error!"),
            "the omitted argument reads its declaration: {}\n{emitted}",
            fixture_closure_summary(&outcome)
        );
        assert!(
            fixture_closure_compiled(&outcome),
            "{}",
            fixture_closure_summary(&outcome)
        );
    }

    /// A NON-ZERO COMPLETED VERDICT MUST NAME WHAT RUSTC SAID. The native lane's refusal
    /// interpolates only this summary; a status-only render is how a cargo failure reached CI
    /// as `Completed status=101` with the diagnostic sitting unread in the same verdict.
    fn env_of(command: &std::process::Command, name: &str) -> Option<Option<String>> {
        command
            .get_envs()
            .find(|(n, _)| *n == std::ffi::OsStr::new(name))
            .map(|(_, v)| v.map(|v| v.to_string_lossy().to_string()))
    }

    /// A faulted run whose red names no probe must surface its own stderr in the refusal, so the
    /// cause is located and not only classed. The marker stands for whatever cargo said instead.
    #[test]
    fn an_unattributed_fault_refusal_carries_the_faulted_runs_stderr() {
        let marker = "error: failed to write target/release/deps: No space left on device";
        let red = CargoVerdict::Completed {
            status: 101,
            stderr_tail: marker.to_string(),
            probe_line: None,
            probe_diagnostic: None,
            warning_count: 0,
            warning_headers: Vec::new(),
            cargo_network_retries: 0,
            first_error: None,
        };
        match unattributed_fault_refusal(&red) {
            MutationVerdict::NotDiscriminating { detail } => assert!(
                detail.contains(marker),
                "the refusal must carry the faulted run's stderr; got: {detail}"
            ),
            other => panic!("expected NotDiscriminating, got {other:?}"),
        }
    }

    /// THE SPAWN OWNS EVERY CHANNEL CARGO READS, AND THE RECEIPT DESCRIBES THE SPAWN. The
    /// `Command`'s own environment table is read back rather than the receipt trusted: a
    /// receipt that said `-D warnings` and compiler X beside a spawn that let cargo read an
    /// ambient encoded flag, a config compiler or a wrapper would be the fabricated provenance
    /// this construction exists to make unwritable.
    #[test]
    fn the_probe_cargo_spawn_binds_flags_compiler_and_wrappers_and_the_receipt_names_that_spawn() {
        let crate_dir = Path::new("/tmp/probe-crate");
        let workspace = Path::new("/tmp/workspace");
        let compiler = Path::new("/toolchain/bin/rustc");
        let (command, invocation) =
            probe_cargo_command_bound(crate_dir, workspace, compiler, "rustc 1.93.0; host: x");
        assert!(
            invocation
                .argv
                .windows(2)
                .any(|w| w[0] == "--color" && w[1] == "never"),
            "the spawn disables color on its own argv: attribution reads plain `error` headers"
        );
        assert_eq!(
            env_of(&command, "RUSTFLAGS"),
            Some(Some(WARNING_DENIAL_RUSTFLAGS.to_string())),
            "RUSTFLAGS is SET on the spawn, not inherited"
        );
        assert_eq!(
            env_of(&command, CARGO_ENCODED_RUSTFLAGS_ENV),
            Some(Some(WARNING_DENIAL_ENCODED_RUSTFLAGS.to_string())),
            "the encoded channel cargo reads FIRST carries the same denial"
        );
        assert_eq!(
            WARNING_DENIAL_ENCODED_RUSTFLAGS
                .split('\x1f')
                .collect::<Vec<_>>()
                .join(" "),
            WARNING_DENIAL_RUSTFLAGS,
            "the two channels spell one denial"
        );
        assert_eq!(
            env_of(&command, RUSTC_ENV),
            Some(Some(compiler.display().to_string())),
            "cargo is bound to the exact executable whose identity the receipt records"
        );
        assert_eq!(
            env_of(&command, RUSTC_WRAPPER_ENV),
            Some(Some(String::new()))
        );
        assert_eq!(
            env_of(&command, RUSTC_WORKSPACE_WRAPPER_ENV),
            Some(Some(String::new())),
            "both wrapper channels are present-and-empty, which disables config wrappers too"
        );
        assert_eq!(
            cargo_environment_variable_name(CargoEnvironmentVariable::RustflagsEnv),
            "RUSTFLAGS",
            "the spawn's env name is the authority's row, and that row spells cargo's name"
        );
        let spawned: Vec<String> =
            std::iter::once(command.get_program().to_string_lossy().to_string())
                .chain(command.get_args().map(|a| a.to_string_lossy().to_string()))
                .collect();
        assert_eq!(
            spawned, invocation.argv,
            "the receipt argv is the spawned argv"
        );
        assert_eq!(invocation.compiler_path, compiler.display().to_string());
        assert_eq!(invocation.rustc_identity, "rustc 1.93.0; host: x");
    }

    /// THE RUN-36799651259 SHAPE: cargo's transport lines are not `compiler-message` records, and
    /// a registry dependency's warning is not the emitted crate's, so neither counts; a rustc
    /// warning on the emitted crate does, and an unreadable record refuses rather than vanishing.
    #[test]
    fn only_compiler_warnings_on_the_emitted_crate_are_counted() {
        let crate_dir = Path::new("/run/probe/crate");
        let network: String = (0..188)
            .map(|_| "warning: spurious network error (3 tries remaining): [16] Error in the HTTP2 framing layer\n")
            .chain(["warning: Transferred a partial file\n"; 2])
            .collect();
        let clean = concat!(
            r#"{"reason":"compiler-artifact","manifest_path":"/run/probe/crate/Cargo.toml"}"#,
            "\n",
            r#"{"reason":"build-finished","success":true}"#,
            "\n",
        );
        let reading = read_cargo_json(clean, &network, crate_dir);
        assert_eq!(
            reading.emitted_warning_headers.len(),
            0,
            "network noise is not counted"
        );

        let dependency = r#"{"reason":"compiler-message","manifest_path":"/home/u/.cargo/registry/src/x/dep-1.0/Cargo.toml","message":{"level":"warning","rendered":"warning: dep lint\n"}}"#;
        let emitted = r#"{"reason":"compiler-message","manifest_path":"/run/probe/crate/Cargo.toml","message":{"level":"warning","rendered":"warning: unused variable: `x`\n --> src/a.rs:1:5\n"}}"#;
        let error = r#"{"reason":"compiler-message","manifest_path":"/run/probe/crate/Cargo.toml","message":{"level":"error","rendered":"error[E0308]: mismatched types\n --> src/b.rs:2:1\n"}}"#;
        let reading = read_cargo_json(
            &format!("{dependency}\n{emitted}\n{error}\n"),
            &network,
            crate_dir,
        );
        assert_eq!(
            reading.emitted_warning_headers,
            vec!["warning: unused variable: `x`".to_string()],
            "a rustc warning on emitted code still counts; a dependency's does not"
        );
        assert_eq!(
            attributed_diagnostic(&reading.diagnostic_text, "src/b.rs"),
            (
                Some("--> src/b.rs:2:1".to_string()),
                Some("error[E0308]: mismatched types".to_string())
            ),
            "attribution reads the rendered diagnostics the JSON stream carries"
        );
        // An EMITTED build script is emitted code: rustc's warning compiling it (target kind
        // custom-build, the emitted manifest) counts. A running script's `cargo:warning=` reaches
        // cargo's stderr as text, not a compiler-message, so it does not.
        let build_rs = r#"{"reason":"compiler-message","manifest_path":"/run/probe/crate/Cargo.toml","target":{"kind":["custom-build"]},"message":{"level":"warning","rendered":"warning: unused variable: `y`\n --> build.rs:1:5\n"}}"#;
        let reading = read_cargo_json(
            &format!("{build_rs}\n"),
            "warning: probe@0.1.0: printed by cargo:warning=\n",
            crate_dir,
        );
        assert_eq!(
            reading.emitted_warning_headers,
            vec!["warning: unused variable: `y`".to_string()],
            "an emitted build.rs's rustc warning counts; its cargo:warning= output does not"
        );
        let reading = read_cargo_json("not json\n", "", crate_dir);
        assert_eq!(
            reading.emitted_warning_headers.len(),
            1,
            "unreadable refuses"
        );
        #[cfg(unix)]
        {
            let root = std::env::temp_dir().join(format!("gunbc-json-join-{}", std::process::id()));
            let real = root.join("real");
            std::fs::create_dir_all(&real).unwrap();
            std::fs::write(real.join("Cargo.toml"), "").unwrap();
            let link = root.join("link");
            let _ = std::fs::remove_file(&link);
            std::os::unix::fs::symlink(&real, &link).unwrap();
            let record = format!(
                r#"{{"reason":"compiler-message","manifest_path":"{}","message":{{"level":"warning","rendered":"warning: via symlink\n"}}}}"#,
                real.join("Cargo.toml").display()
            );
            let reading = read_cargo_json(&format!("{record}\n"), "", &link);
            let _ = std::fs::remove_dir_all(&root);
            assert_eq!(
                reading.emitted_warning_headers.len(),
                1,
                "a symlinked crate dir still joins its own manifest"
            );
        }
        assert_eq!(
            reading.emitted_warning_headers.len(),
            1,
            "unreadable refuses"
        );
    }

    #[test]
    fn a_failed_fetch_is_infra_and_never_compiled() {
        let fetch = CargoVerdict::DependencyFetchFailed {
            status: Some(101),
            stderr_tail: "error: failed to download from `https://index.crates.io`".to_string(),
        };
        assert!(!cargo_verdict_compiled(&fetch));
        assert!(cargo_verdict_summary(&fetch).starts_with("DependencyFetchFailed class=Infra"));
    }

    // The native product key's build-configuration axis reads the SAME flags and rustflags the
    // build command is made from: every flag the spawn runs appears in the axis, so changing the
    // argv changes the key and a hit cannot serve a build made under other flags. The probe root
    // is a PRIVATE EXISTING directory: the axis canonicalizes it (cargo discovers config from
    // the build directory's physical ancestors), so it must be a location that exists.
    #[test]
    fn the_native_product_key_names_exactly_the_flags_the_build_runs() {
        let probe_root = std::env::temp_dir().join(format!(
            "probe_flags_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&probe_root).expect("private probe root");
        let (_, invocation) = probe_cargo_command_bound(
            &probe_root,
            &probe_root.join("t"),
            Path::new("/toolchain/bin/rustc"),
            "rustc",
        );
        let axis = probe_build_configuration_for_key(&probe_root)
            .expect("probe the build-configuration axis");
        let flags: Vec<String> = invocation
            .argv
            .iter()
            .skip(1)
            .take_while(|a| a.as_str() != "--manifest-path")
            .cloned()
            .collect();
        assert_eq!(flags, probe_cargo_build_flags());
        assert!(axis.starts_with(&flags.join(" ")));
        assert!(axis.contains(&invocation.rustflags));
        assert!(axis.contains(WARNING_DENIAL_ENCODED_RUSTFLAGS));
        let _ = std::fs::remove_dir_all(&probe_root);
    }

    // ROUND-3 CONTROL (review P2 scope): cargo reads every CARGO_* variable as a config
    // override, so an inherited one would move the product bytes without moving the key. The
    // bound spawn removes the whole namespace except the variables the lane itself binds or
    // folds; the fetch copies the spawn's environment, so it carries the same removals.
    #[test]
    fn the_probe_spawn_carries_no_ambient_c_build_variable() {
        let forms = |name: &str| {
            [
                name.to_string(),
                format!("HOST_{name}"),
                format!("TARGET_{name}"),
                format!("{name}_aarch64_unknown_linux_gnu"),
                format!("{name}_aarch64-unknown-linux-gnu"),
            ]
        };
        let planted: Vec<String> = [
            "CC",
            "CXX",
            "AR",
            "ARFLAGS",
            "RANLIB",
            "RANLIBFLAGS",
            "CFLAGS",
            "CXXFLAGS",
            "LDFLAGS",
            "CXXSTDLIB",
            "CROSS_COMPILE",
        ]
        .iter()
        .flat_map(|name| forms(name))
        .chain(
            [
                "CRATE_CC_NO_DEFAULTS",
                "CC_FORCE_DISABLE",
                "CC_SHELL_ESCAPED_FLAGS",
                "CC_KNOWN_WRAPPER_CUSTOM",
            ]
            .map(String::from),
        )
        .collect();
        for name in planted {
            let mut command = std::process::Command::new("true");
            bind_probe_cargo_removals(&mut command, [std::ffi::OsString::from(&name)]);
            let removed: Vec<_> = command.get_envs().collect();
            assert_eq!(removed, [(std::ffi::OsStr::new(&name), None)], "{name}");
        }
        let mut command = std::process::Command::new("true");
        bind_probe_cargo_removals(
            &mut command,
            ["PATH", "HOME", "CCACHE_DIR", "ARCH"].map(std::ffi::OsString::from),
        );
        assert_eq!(command.get_envs().count(), 0);
    }

    #[test]
    fn the_probe_spawn_carries_no_ambient_cargo_config_overrides() {
        // THE CONTROL DRIVES THE PRODUCTION REMOVAL LOOP DIRECTLY: the planted names are
        // passed in, not written into the harness process, so nothing leaks to sibling tests
        // and the loop under test is the one the spawn runs.
        let mut command = std::process::Command::new("true");
        bind_probe_cargo_removals(
            &mut command,
            [
                std::ffi::OsString::from("CARGO_PROFILE_RELEASE_OPT_LEVEL"),
                std::ffi::OsString::from("CARGO_BUILD_RUSTFLAGS"),
                std::ffi::OsString::from("CARGO_HOME"),
                std::ffi::OsString::from("PATH"),
            ],
        );
        let mut removals: Vec<String> = Vec::new();
        for (key, value) in command.get_envs() {
            if value.is_none() {
                removals.push(key.to_string_lossy().into_owned());
            }
        }
        assert!(
            removals
                .iter()
                .any(|k| k == "CARGO_PROFILE_RELEASE_OPT_LEVEL"),
            "an ambient config override must be removed, not inherited: {removals:?}"
        );
        assert!(
            removals.iter().any(|k| k == "CARGO_BUILD_RUSTFLAGS"),
            "an ambient rustflags override must be removed: {removals:?}"
        );
        assert!(
            !removals.iter().any(|k| k == "CARGO_HOME"),
            "the home whose config the digest folds stays bound: {removals:?}"
        );
        assert!(
            !removals.iter().any(|k| k == "PATH"),
            "the loop touches no non-CARGO variable: {removals:?}"
        );
        let (spawn, _) = probe_cargo_command_bound(
            Path::new("/tmp/probe-crate"),
            Path::new("/tmp/t"),
            Path::new("/toolchain/bin/rustc"),
            "rustc",
        );
        let sets: Vec<String> = spawn
            .get_envs()
            .filter_map(|(key, value)| value.as_ref().map(|_| key.to_string_lossy().into_owned()))
            .collect();
        assert!(
            sets.iter().any(|k| k == "CARGO_TARGET_DIR")
                && sets.iter().any(|k| k == CARGO_ENCODED_RUSTFLAGS_ENV),
            "the lane's own bindings are set, not merely kept: {sets:?}"
        );
    }

    fn build_probe_scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "gunbc-ehc-scratch-{name}-{}-{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .expect("clock")
                .as_nanos()
        ));
        std::fs::create_dir_all(&dir).expect("create probe scratch");
        dir
    }

    // ROUND-3 CONTROL (review P1-2, fail-closed): cargo normalizes CARGO_HOME lexically; a
    // `..` component means the home cargo reads is not the path the digest would fold, so the
    // key refuses with a typed cause instead of minting over that disagreement.
    #[test]
    fn a_cargo_home_with_parent_components_refuses_the_key() {
        let probe_root = build_probe_scratch("p32-cargohome");
        let cause = probe_build_configuration_for_key_with(
            &probe_root,
            Some(Path::new("/base/missing/../home")),
        )
        .expect_err("a CARGO_HOME with a .. component must refuse the key");
        assert!(
            cause.contains("CargoHomePathUnnormalized"),
            "the refusal must name the classification: {cause}"
        );
    }

    // ROUND-4 CONTROLS (review P1, include detection): cargo's TOML accepts a QUOTED key and
    // array values; the old text scan saw only the bare spelling and scalar shape, so a config
    // with `"include" = ["profile.toml"]` was folded WITHOUT the included file's bytes - the
    // one silent-mint shape this lane must not survive. These controls plant a real tree and
    // demand that the folded digest MOVE when the included bytes move.
    fn plant_cargo_config_scratch(name: &str, config: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = build_probe_scratch(name);
        let cargo_dir = root.join(".cargo");
        std::fs::create_dir_all(&cargo_dir).expect("create .cargo");
        std::fs::write(cargo_dir.join("config.toml"), config).expect("write config");
        for (path, body) in files {
            // CARGO RESOLVES AN INCLUDE RELATIVE TO THE CONFIG FILE THAT NAMES IT, so the
            // planted include sits beside the config, in .cargo/ - the same base the
            // collector uses (the physical config's parent).
            let target = cargo_dir.join(path);
            std::fs::create_dir_all(target.parent().expect("parent")).expect("dirs");
            std::fs::write(&target, body).expect("write include");
        }
        root
    }

    #[test]
    fn a_quoted_key_array_include_changes_the_folded_digest() {
        let root = plant_cargo_config_scratch(
            "r4i-quoted",
            "\"include\" = [\"prof.toml\"]",
            &[("prof.toml", "opt-level = 1")],
        );
        let first = probe_build_configuration_for_key_with_roots(&root, None)
            .expect("a resolvable include must mint, not refuse");
        std::fs::write(root.join(".cargo").join("prof.toml"), "opt-level = 9")
            .expect("move include bytes");
        let second = probe_build_configuration_for_key_with_roots(&root, None)
            .expect("the moved include must still mint");
        assert_ne!(
            first, second,
            "a quoted-key array include's bytes must be folded: the digest moved never"
        );
    }

    #[test]
    fn a_scalar_include_changes_the_folded_digest() {
        let root = plant_cargo_config_scratch(
            "r4i-scalar",
            "include = \"prof.toml\"",
            &[("prof.toml", "[net]\nretry = 2")],
        );
        let first = probe_build_configuration_for_key_with_roots(&root, None)
            .expect("a scalar include must mint");
        std::fs::write(root.join(".cargo").join("prof.toml"), "[net]\nretry = 7")
            .expect("move bytes");
        let second = probe_build_configuration_for_key_with_roots(&root, None)
            .expect("the moved scalar include must still mint");
        assert_ne!(first, second, "the scalar include's bytes must be folded");
    }

    #[test]
    fn a_glob_include_refuses_the_key() {
        let root = plant_cargo_config_scratch("r4-glob", "include = [\"*.toml\"]", &[]);
        let cause = probe_build_configuration_for_key_with_roots(&root, None)
            .expect_err("a glob include must refuse");
        assert!(
            cause.contains("CargoConfigIncludeGlobUnsupported"),
            "the refusal must name the glob decision: {cause}"
        );
    }

    #[test]
    fn a_non_toml_include_refuses_the_key() {
        let root = plant_cargo_config_scratch(
            "r4-ext",
            "include = [\"profiles.conf\"]",
            &[("profiles.conf", "opt-level = 3")],
        );
        let cause = probe_build_configuration_for_key_with_roots(&root, None)
            .expect_err("a non-.toml include must refuse as unresolvable");
        assert!(
            cause.contains("CargoConfigIncludeExtUnsupported"),
            "the refusal must name the extension rule: {cause}"
        );
    }

    #[test]
    fn a_local_source_override_refuses_the_key() {
        for (at, (config, key)) in [
            ("paths = [\"vendor/im\"]\n", "`paths`"),
            (
                "[patch.crates-io]\nim = { path = \"vendor/im\" }\n",
                "`patch.crates-io.im.path`",
            ),
            (
                "[source.vendored]\ndirectory = \"vendor\"\n",
                "`source.vendored.directory`",
            ),
            (
                "[source.local]\nlocal-registry = \"vendor\"\n",
                "`source.local.local-registry`",
            ),
        ]
        .into_iter()
        .enumerate()
        {
            let direct = plant_cargo_config_scratch(&format!("local-source-{at}"), config, &[]);
            let included = plant_cargo_config_scratch(
                &format!("local-source-{at}-included"),
                "include = [\"b.toml\"]",
                &[("b.toml", config)],
            );
            for root in [direct, included] {
                let cause = probe_build_configuration_for_key_with_roots(&root, None)
                    .expect_err("a local source override must refuse");
                assert!(
                    cause.contains("CargoConfigLocalSourceUnsupported") && cause.contains(key),
                    "{key}: {cause}"
                );
            }
        }
        let root = plant_cargo_config_scratch(
            "local-source-admitted",
            "[patch.crates-io]\nim = { git = \"https://example.com/im\" }\n",
            &[],
        );
        probe_build_configuration_for_key_with_roots(&root, None)
            .expect("a source the lock names is admitted");
    }

    #[test]
    fn an_unparseable_cargo_config_refuses_the_key() {
        let root = plant_cargo_config_scratch("r4-parse", "this is not toml [[", &[]);
        let cause = probe_build_configuration_for_key_with_roots(&root, None)
            .expect_err("cargo fails the build on an unparseable config; so must the key");
        assert!(
            cause.contains("CargoConfigUnparseable"),
            "the refusal must name the parse failure: {cause}"
        );
    }

    #[test]
    fn a_missing_required_include_refuses_the_key() {
        let root = plant_cargo_config_scratch("r4-missing", "include = [\"gone.toml\"]", &[]);
        let cause = probe_build_configuration_for_key_with_roots(&root, None)
            .expect_err("a required include that is absent must refuse");
        assert!(
            cause.contains("CargoConfigUnreadable"),
            "the refusal must name the unreadable include: {cause}"
        );
    }

    #[test]
    fn an_absent_optional_include_mints_and_a_chain_repeat_refuses_the_key() {
        let root = plant_cargo_config_scratch(
            "r4-opt",
            "include = [{ path = \"gone.toml\", optional = true }]",
            &[],
        );
        probe_build_configuration_for_key_with_roots(&root, None)
            .expect("an absent optional include is what cargo skips; the key must mint");
        let cyc = plant_cargo_config_scratch(
            "r4-cycle",
            "include = [\"b.toml\"]",
            &[("b.toml", "include = [\"config.toml\"]")],
        );
        let cause = probe_build_configuration_for_key_with_roots(&cyc, None)
            .expect_err("a chain that re-enters a config file it already read must refuse the key");
        assert!(
            cause.contains("CargoConfigIncludeRepeatUnsupported")
                && cause.contains("occurrence's include graph"),
            "the refusal must name the chain repeat: {cause}"
        );
    }

    // ROUND-7 CONTROLS (side-chat P1, unmodelled 1.93 include shapes REFUSE, not half-emulate;
    // cargo stabilised config include in 1.94, beyond the pinned 1.93 - decision stated in the
    // PR body). C1: a DFS chain re-enters a.toml's bytes through a symlink; pre-change code
    // silently SKIPPED the repeat and minted one digest for two different effective configs.
    #[test]
    fn a_chain_that_repeats_a_file_through_a_symlink_refuses_the_key() {
        let root = plant_cargo_config_scratch(
            "r7-r1",
            "include = [\"a.toml\"]",
            &[
                ("a.toml", "include = [\"b.toml\"]"),
                ("b.toml", "include = [\"last.toml\"]"),
            ],
        );
        std::os::unix::fs::symlink(
            root.join(".cargo").join("a.toml"),
            root.join(".cargo").join("last.toml"),
        )
        .expect("last.toml links back to a.toml");
        let cause = probe_build_configuration_for_key_with_roots(&root, None)
            .expect_err("a chain that re-enters a.toml's bytes through last.toml must refuse");
        assert!(
            cause.contains("CargoConfigIncludeRepeatUnsupported")
                && cause.contains("occurrence's include graph"),
            "the refusal must name the chain repeat: {cause}"
        );
    }

    // C2: a relative include under a symlinked config - cargo 1.93 gives no stable answer to
    // whether it resolves at the discovered path or the destination, so the key refuses instead
    // of betting on one. Both candidate targets are planted, so the pre-change code resolved
    // cleanly and MINTED.
    #[test]
    fn a_relative_include_through_a_symlinked_config_refuses_the_key() {
        let root = build_probe_scratch("r7-r2");
        std::fs::create_dir_all(root.join(".cargo")).expect("cargo dir");
        std::fs::create_dir_all(root.join("dest")).expect("dest");
        std::fs::write(root.join("dest/real.toml"), "include = [\"rel.toml\"]").expect("real");
        std::os::unix::fs::symlink(root.join("dest/real.toml"), root.join(".cargo/config.toml"))
            .expect("config.toml links to dest/real.toml");
        std::fs::write(root.join("dest/rel.toml"), "opt-level = 2").expect("dest rel");
        std::fs::write(root.join(".cargo/rel.toml"), "opt-level = 5").expect("discovered rel");
        let cause = probe_build_configuration_for_key_with_roots(&root, None)
            .expect_err("a relative include through a symlinked config must refuse");
        assert!(
            cause.contains("CargoConfigIncludeSymlinkUnsupported") && cause.contains("symlink"),
            "the refusal must name the symlinked include: {cause}"
        );
    }

    // C3: cargo selects ONE spelling per directory, the extensionless `config` winning; a
    // malformed config.toml shadowed beside it is never opened, so it cannot refuse a valid
    // build. Pre-change both spellings were folded, so the malformed twin refused the key.
    #[test]
    fn an_extensionless_config_shadows_a_malformed_config_toml() {
        let root = plant_cargo_config_scratch("r7-sel", "[[ malformed", &[]);
        std::fs::write(
            root.join(".cargo/config"),
            "[profile.release]\nopt-level = 3\n",
        )
        .expect("config");
        let shadowed = probe_build_configuration_for_key_with_roots(&root, None)
            .expect("cargo reads only the extensionless config; the shadowed file is not an input");
        let twin = plant_cargo_config_scratch("r7-sel-twin", "", &[]);
        std::fs::write(
            twin.join(".cargo/config"),
            "[profile.release]\nopt-level = 3\n",
        )
        .expect("twin config");
        std::fs::remove_file(twin.join(".cargo/config.toml")).expect("drop twin config.toml");
        let alone = probe_build_configuration_for_key_with_roots(&twin, None)
            .expect("the extensionless config alone mints");
        assert_eq!(
            shadowed, alone,
            "a file cargo never opens must not move the folded digest"
        );
    }

    // ROUND-8 CONTROLS (side-chat P1). R8-1, the manager's counterexample: root sibling
    // includes a.toml, b.toml, then an optional last.toml that is a symlink back to a.toml.
    // cargo 1.94 re-applies a.toml at HIGHER precedence (the effective opt-level moves 3 -> 0)
    // while the round-7 code - chain popped a.toml, the occurrence set skipped the reappearance
    // - minted one digest for both trees. An occurrence-wide set refuses the reappearance; the
    // absent optional include still mints, because an absent optional is what cargo skips.
    #[test]
    fn a_sibling_include_reached_again_through_an_optional_include_refuses_the_key() {
        let root = plant_cargo_config_scratch(
            "r8-sib",
            "include = [\"a.toml\", \"b.toml\", { path = \"last.toml\", optional = true }]",
            &[
                ("a.toml", "[profile.release]\nopt-level = 0\n"),
                ("b.toml", "[profile.release]\nopt-level = 3\n"),
            ],
        );
        probe_build_configuration_for_key_with_roots(&root, None)
            .expect("the optional last.toml absent is what cargo skips; the key must mint");
        std::os::unix::fs::symlink(
            root.join(".cargo").join("a.toml"),
            root.join(".cargo").join("last.toml"),
        )
        .expect("last.toml links back to a.toml");
        let cause = probe_build_configuration_for_key_with_roots(&root, None)
            .expect_err("a.toml reappearing later in the same include graph must not be skipped");
        assert!(
            cause.contains("CargoConfigIncludeRepeatUnsupported")
                && cause.contains("occurrence's include graph"),
            "the refusal must name the whole-graph repeat: {cause}"
        );
    }

    // R8-2: cargo 1.93 selects by fs::metadata, which follows symlinks, so a dangling
    // extensionless `config` symlink selects NOTHING - the config.toml beside it is read like
    // any other file. Round-7 selected on symlink_metadata existence, took the dangling link,
    // and the reader then folded nothing for its NotFound: a silently EMPTY fold over a config
    // cargo really reads. The TOML's digest is pinned: selection equals the toml-alone mint.
    #[test]
    fn a_dangling_extensionless_config_does_not_shadow_the_toml() {
        let scratch = build_probe_scratch("r8-dangle");
        let home = scratch.join("home");
        std::fs::create_dir_all(&home).expect("home");
        std::fs::write(
            home.join("config.toml"),
            "[profile.release]\nopt-level = 1\n",
        )
        .expect("home config.toml");
        std::os::unix::fs::symlink(home.join("gone"), home.join("config"))
            .expect("dangling extensionless symlink");
        let with_dangle = probe_build_configuration_for_key_with_roots(&scratch, Some(&home))
            .expect("cargo reads the toml despite the dangling link; the key must mint");
        std::fs::remove_file(home.join("config")).expect("drop the dangling link");
        let toml_alone = probe_build_configuration_for_key_with_roots(&scratch, Some(&home))
            .expect("the toml alone mints");
        assert_eq!(
            with_dangle, toml_alone,
            "a dangling config that cargo never selects must not move the folded digest"
        );
    }

    // R8-3: a metadata failure that is not NotFound is NOT an observation of absence; the
    // round-7 `.is_ok()` treatment folded EACCES into "no config here" and minted a key over a
    // config tree this run could not read. The test process is non-root (uid 1000, verified),
    // so a mode-000 directory yields EACCES, and selection must refuse.
    #[test]
    fn an_unreadable_config_directory_refuses_selection() {
        use std::os::unix::fs::PermissionsExt;
        let scratch = build_probe_scratch("r8-eacces");
        let home = scratch.join("home");
        std::fs::create_dir_all(&home).expect("home");
        std::fs::write(home.join("config.toml"), "opt-level = 1").expect("config");
        std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o000)).expect("chmod");
        let outcome = probe_build_configuration_for_key_with_roots(&scratch, Some(&home));
        std::fs::set_permissions(&home, std::fs::Permissions::from_mode(0o755)).expect("restore");
        let cause = outcome.expect_err("an unreadable config directory must refuse the key");
        assert!(
            cause.contains("CargoConfigUnreadable") && cause.contains("selection"),
            "the refusal must name the unreadable selection candidate: {cause}"
        );
    }

    // ROUND-9 CONTROL (side-chat P1, cargo's home skip): cargo's ancestor walk records every
    // ancestor's `.cargo` directory and does not read the home config when that walk already
    // met the home directory itself (rust-lang/cargo@083ac5135f96
    // src/cargo/util/context/mod.rs L1670-1693). Identical configs in the met `.cargo`
    // directory (base/.cargo, met from base/build) and in a separate CARGO_HOME directory
    // give the build's cargo TWO target files - a relative `build.target` entry resolves against its
    // defining config's directory - while with the met home skipped there is ONE. Pre-change both scenarios folded two entries and minted one digest.
    #[test]
    fn a_home_equal_to_a_met_ancestor_cargo_dir_mints_once() {
        let scratch = build_probe_scratch("r9-home");
        let build = scratch.join("build");
        std::fs::create_dir_all(&build).expect("build dir");
        let ancestor_cargo = scratch.join(".cargo");
        std::fs::create_dir_all(&ancestor_cargo).expect("ancestor .cargo");
        std::fs::write(
            ancestor_cargo.join("config"),
            "[build]\ntarget = [\"vendor/custom.json\"]\n",
        )
        .expect("ancestor config");
        let met = probe_build_configuration_for_key_with_roots(&build, Some(&ancestor_cargo))
            .expect("a home the ancestor walk met must mint");
        let other_home = scratch.join("home");
        std::fs::create_dir_all(&other_home).expect("home dir");
        std::fs::write(
            other_home.join("config"),
            "[build]\ntarget = [\"vendor/custom.json\"]\n",
        )
        .expect("home config");
        let separate = probe_build_configuration_for_key_with_roots(&build, Some(&other_home))
            .expect("a separate home must mint");
        assert_ne!(
            met, separate,
            "one target file and two target files must not share a folded digest"
        );
        let _ = std::fs::remove_dir_all(scratch);
    }

    // ROUND-10 CONTROL (side-chat P1, the raw-string home comparison): cargo's `seen_dir`
    // comparison is raw `PathBuf` equality (rust-lang/cargo@083ac5135f96
    // src/cargo/util/context/mod.rs L1674-1691), so a home spelled as a SYMLINK to a met
    // ancestor `.cargo` is not met and cargo loads its config a second time - arrays
    // ACCUMULATE (the target list gains a second entry) and cargo's target files become
    // {one from the ancestor spelling, one from the link spelling},
    // two entries even though both name the same directory, because each relative value keeps
    // its own defining directory (src/cargo/util/context/value.rs L105-112). With the plain
    // met spelling the home is skipped and there is ONE discovery. The key must differ.
    // The round-9 physical-directory skip minted one key for both spellings; this control
    // kills that, and the pre-change fold (no skip at all) too.
    #[test]
    fn a_symlinked_home_of_a_met_ancestor_cargo_dir_mints_a_different_key() {
        let scratch = build_probe_scratch("r10-hlink");
        let build = scratch.join("build");
        std::fs::create_dir_all(&build).expect("build dir");
        let ancestor_cargo = scratch.join(".cargo");
        std::fs::create_dir_all(&ancestor_cargo).expect("ancestor .cargo");
        std::fs::write(
            ancestor_cargo.join("config"),
            "[build]\ntarget = [\"vendor/custom.json\"]\n",
        )
        .expect("ancestor config");
        let met = probe_build_configuration_for_key_with_roots(&build, Some(&ancestor_cargo))
            .expect("the plain-equal met home must mint");
        let link_home = scratch.join("home-link");
        std::os::unix::fs::symlink(&ancestor_cargo, &link_home).expect("home link");
        let linked = probe_build_configuration_for_key_with_roots(&build, Some(&link_home))
            .expect("the symlinked met home must mint");
        assert_ne!(
            met, linked,
            "a symlinked home is a second discovery for cargo (two accumulating target \
             files), so it must not share the skipped-home key"
        );
        let _ = std::fs::remove_dir_all(scratch);
    }

    // ROUND-10 CONTROL (side-chat P1, the defining-root binding): two homes in DIFFERENT
    // parent directories carrying byte-identical relative `build.target` give the build's
    // cargo two DIFFERENT target files - each relative entry resolves against its own
    // defining config's root, the directory above `.cargo` (rust-lang/cargo@083ac5135f96
    // src/cargo/util/context/value.rs L105-112; tests/testsuite/path.rs L1573) - so a digest
    // that folded bare bytes at a fixed label could never tell the runs apart. It must.
    #[test]
    fn a_relative_paths_fold_under_distinct_homes_mint_different_keys() {
        let scratch = build_probe_scratch("r10-bind");
        let build = scratch.join("build");
        std::fs::create_dir_all(&build).expect("build dir");
        let home1 = scratch.join("home1/.cargo");
        let home2 = scratch.join("home2/.cargo");
        std::fs::create_dir_all(&home1).expect("home1 .cargo");
        std::fs::create_dir_all(&home2).expect("home2 .cargo");
        std::fs::write(
            home1.join("config"),
            "[build]\ntarget = [\"vendor/custom.json\"]\n",
        )
        .expect("home1 config");
        std::fs::write(
            home2.join("config"),
            "[build]\ntarget = [\"vendor/custom.json\"]\n",
        )
        .expect("home2 config");
        let first = probe_build_configuration_for_key_with_roots(&build, Some(&home1))
            .expect("home1 mints");
        let second = probe_build_configuration_for_key_with_roots(&build, Some(&home2))
            .expect("home2 mints");
        assert_ne!(
            first, second,
            "byte-identical relative `build.target` under distinct defining roots must not share a \
             digest"
        );
        let _ = std::fs::remove_dir_all(scratch);
    }

    // ROUND-10 CONTROL (manager over-keying guard): the repo tracks a root `.cargo/config.toml`
    // with `[build] jobs`, `rustflags` and `[env]` entries on EVERY build's ancestor chain, so
    // binding defining directories unconditionally would key byte-identical non-relative
    // config apart per worktree and the shared store would never hit. Two worktree-shaped
    // roots carrying identical config that defines NO relative-resolving key must mint ONE
    // key: bytes plus position in the merge order, with no defining directory named.
    #[test]
    fn two_build_roots_under_distinct_parents_with_identical_non_relative_config_mint_the_same_key()
    {
        let scratch = build_probe_scratch("r10-parity");
        let mut roots = Vec::new();
        for name in ["worktree-a", "worktree-b"] {
            let root = scratch.join(name);
            let build = root.join("build");
            std::fs::create_dir_all(build.join(".cargo")).expect("worktree .cargo");
            std::fs::write(
                build.join(".cargo/config.toml"),
                "[build]\njobs = 4\n[env]\nRUST_TEST_THREADS = \"1\"\n",
            )
            .expect("worktree config");
            std::fs::create_dir_all(&build).ok();
            roots.push(build);
        }
        let a = probe_build_configuration_for_key_with_roots(&roots[0], None).expect("root a");
        let b = probe_build_configuration_for_key_with_roots(&roots[1], None).expect("root b");
        assert_eq!(
            a, b,
            "identical non-relative config under distinct parents must keep one digest"
        );
        let _ = std::fs::remove_dir_all(scratch);
    }

    // ROUND-5 CONTROL (side-chat P1, precedence): cargo merges every DISCOVERED file at its own
    // precedence level and never deduplicates discoveries by physical file. Home says
    // opt-level=0, an ancestor says opt-level=3, and the nearer config is a symlink to the home
    // file - cargo's effective level moves 3 -> 0, so the folded digest must move too. A fold
    // that shares its physical-file set across occurrences drops the nearer occurrence and
    // mints one digest for both trees.
    #[test]
    fn a_symlinked_nearer_config_keeps_its_precedence_in_the_fold() {
        let scratch = build_probe_scratch("r5-prec");
        let home = scratch.join("home");
        std::fs::create_dir_all(&home).expect("home");
        std::fs::write(
            home.join("config.toml"),
            "[profile.release]\nopt-level = 0\n",
        )
        .expect("home config");
        std::fs::create_dir_all(scratch.join(".cargo")).expect("ancestor .cargo");
        std::fs::write(
            scratch.join(".cargo/config.toml"),
            "[profile.release]\nopt-level = 3\n",
        )
        .expect("ancestor config");
        let build = scratch.join("build");
        std::fs::create_dir_all(build.join(".cargo")).expect("build .cargo");
        std::os::unix::fs::symlink(home.join("config.toml"), build.join(".cargo/config.toml"))
            .expect("nearer config symlinks to the home file");
        let with_nearer = probe_build_configuration_for_key_with_roots(&build, Some(&home))
            .expect("the nearer symlink is a discovered config; the key must mint");
        std::fs::remove_file(build.join(".cargo/config.toml")).expect("remove nearer");
        let without_nearer = probe_build_configuration_for_key_with_roots(&build, Some(&home))
            .expect("the same tree without the nearer occurrence must mint");
        assert_ne!(
            with_nearer, without_nearer,
            "the nearer occurrence changes cargo's effective config, so the fold must move"
        );
    }

    // ROUND-14 CONTROLS (side-chat P1-1: the retired line-scan missed every position the TOML
    // parser sees: rhs inline tables, decoded quoted/escaped keys, nesting depth; and cargo
    // merges [env] nearest-first, so a relative declared by a farther file resolves a nearer
    // file's value against the NEARER root). Each home sits at scratch/<name>/cargo-home so its
    // bound definition root (the config's grandparent, cargo Definition::root) is
    // scratch/<name> - distinct per home, as a real $CARGO_HOME layout is.
    fn two_homes_same_bytes(tag: &str, config: &str) -> (String, String) {
        let scratch = build_probe_scratch(tag);
        let build = scratch.join("build");
        std::fs::create_dir_all(&build).expect("build root");
        let mut digests = Vec::new();
        for name in ["home-a", "home-b"] {
            let home = scratch.join(name).join("cargo-home");
            std::fs::create_dir_all(&home).expect("home");
            std::fs::write(home.join("config.toml"), config).expect("home config");
            digests.push(
                probe_build_configuration_for_key_with_roots(&build, Some(&home))
                    .expect("identical bytes must mint a digest, not refuse"),
            );
        }
        (digests.remove(0), digests.remove(0))
    }

    fn two_projects_shared_home(
        tag: &str,
        home_config: &str,
        nearer_config: &str,
    ) -> (String, String) {
        let scratch = build_probe_scratch(tag);
        let home = scratch.join("shared-home").join("cargo-home");
        std::fs::create_dir_all(&home).expect("shared home");
        std::fs::write(home.join("config.toml"), home_config).expect("home config");
        let mut digests = Vec::new();
        for name in ["proj-a", "proj-b"] {
            let build = scratch.join(name).join("build");
            std::fs::create_dir_all(build.join(".cargo")).expect("project .cargo");
            std::fs::write(build.join(".cargo/config.toml"), nearer_config).expect("nearer config");
            digests.push(
                probe_build_configuration_for_key_with_roots(&build, Some(&home))
                    .expect("byte-identical pair must mint, not refuse"),
            );
        }
        (digests.remove(0), digests.remove(0))
    }

    #[test]
    fn an_inline_env_relative_true_config_moves_the_fold_between_distinct_homes() {
        // Cargo 1.93 resolves { value = "assets", relative = true } against the DEFINITION ROOT
        // (cargo@083ac5135f96 src/cargo/util/context/schema.rs L492-L502), so byte-identical
        // configs under two roots are different effective inputs; the retired line-scan minted
        // them EQUAL (its view never saw `relative`, which sits in the rhs inline table).
        let (a, b) = two_homes_same_bytes(
            "r14-envrel",
            "[env]\nASSET = { value = \"assets\", relative = true }\n",
        );
        assert_ne!(
            a, b,
            "a relative-resolving inline-table key must bind its file's definition root"
        );
    }

    #[test]
    fn an_inline_env_value_only_config_mints_once() {
        let (a, b) =
            two_homes_same_bytes("r14-envplain", "[env]\nASSET = { value = \"assets\" }\n");
        assert_eq!(
            a, b,
            "no semantic key at any depth and no relative declaration: parity holds"
        );
    }

    #[test]
    fn a_second_home_with_inline_env_relative_false_moves_the_fold() {
        // Pinned rule (stated over-approximation): the NAME fires whatever the value, so this
        // separates - a cache miss, never a collision. Tightening to value-aware firing must
        // flip this control deliberately, in the open.
        let (a, b) = two_homes_same_bytes(
            "r14-envfalse",
            "[env]\nASSET = { value = \"assets\", relative = false }\n",
        );
        assert_ne!(
            a, b,
            "the pinned rule fires on the key name; see the note on CARGO_RELATIVE_SEMANTIC_KEYS"
        );
    }

    #[test]
    fn an_escaped_quoted_paths_key_refuses_the_key() {
        let root = plant_cargo_config_scratch("r14-escape", "\"pat\\u0068s\" = [\"x\"]\n", &[]);
        let cause = probe_build_configuration_for_key_with_roots(&root, None)
            .expect_err("a decoded key segment equal to `paths` must refuse");
        assert!(
            cause.contains("CargoConfigLocalSourceUnsupported")
                && cause.contains("`paths`")
                && cause.contains("ancestor-0/.cargo/config.toml"),
            "{cause}"
        );
    }

    #[test]
    fn a_nested_array_of_tables_paths_key_moves_the_fold_between_distinct_homes() {
        // The only semantic segment sits in an [[array-of-tables]] header. The retired scanner
        // happened to see these too (strip_prefix('[') + trim_start_matches('[') + split(']')),
        // so this PINS scanner-parity while covering the depth the scan read positionally.
        let (a, b) = two_homes_same_bytes("r14-aot", "[[build.paths]]\nfoo = 1\n");
        assert_ne!(
            a, b,
            "depth is no refuge: the walk sees every decoded segment"
        );
    }

    #[test]
    fn a_relative_declaration_in_a_farther_config_binds_the_nearer_definition_root() {
        // Cargo merges nearer configs first and the winning entry KEEPS THE DEFINITION OF THE
        // TABLE IT MERGED INTO (cargo@083ac5135f96 util/context/mod.rs L1328, config_value.rs
        // L177, schema.rs L475-L502): the nearer value "assets" resolves against the NEARER
        // file's root once the shared home declares relative for ASSET. Two projects with
        // byte-identical nearer configs sharing that home are different effective inputs;
        // per-file-only binding (and the retired line-scan) bind only the shared home root and
        // collide.
        let (a, b) = two_projects_shared_home(
            "r14-merge",
            "[env]\nASSET = { value = \"base\", relative = true }\n",
            "[env]\nASSET = { value = \"assets\" }\n",
        );
        assert_ne!(
            a, b,
            "a farther relative declaration must bind every occurrence defining the variable"
        );
    }

    #[test]
    fn an_env_merge_without_relative_keeps_two_projects_on_one_key() {
        let (a, b) = two_projects_shared_home(
            "r14-mergeparity",
            "[env]\nASSET = { value = \"base\" }\n",
            "[env]\nASSET = { value = \"assets\" }\n",
        );
        assert_eq!(
            a, b,
            "no relative declaration anywhere: ordinary env configs stay bare bytes"
        );
    }

    #[test]
    fn a_build_target_json_config_moves_the_fold_between_distinct_homes() {
        // build.target names a custom JSON target FILE, resolved against the definition root
        // (cargo@083ac5135f96 schema.rs L275-L297); the retired ten-segment list had no
        // `target`, so it minted one digest for every root.
        let (a, b) = two_homes_same_bytes("r14-targetjson", "[build]\ntarget = \"custom.json\"\n");
        assert_ne!(
            a, b,
            "a custom JSON target path must bind its file's definition root"
        );
    }

    #[test]
    fn a_non_utf8_test_root_value_does_not_stop_the_walk() {
        // Cargo reads __CARGO_TEST_ROOT as a UTF-8 String (cargo@083ac5135f96
        // crates/cargo-util/src/paths.rs, PathAncestors::new: `env::var(..).ok()`), so a value
        // that is not valid UTF-8 is UNSET for cargo and its ancestor walk reads configs ABOVE
        // the named ancestor. A var_os read would stop there and fold two different parent
        // configurations into one digest: a collision, not a miss.
        //
        // The stop value must reach the digester's environment WITHOUT mutating the whole test
        // process (set_var in a multithreaded Unix program destroys an inherited value, and
        // `__CARGO_TEST_ROOT` may be inherited legitimately). So the assertion runs in a CHILD
        // of this test process - the same shape as
        // `cli_run::peak_resident_inheritance_control_tests::peak_rss_vhwm_bytes_is_not_the_spawning_parents`
        // - with the stop value passed by Command::env and the child re-spawned under
        // --exact. The CHILD marker is read only by this test's two branches; the scratch path
        // travels in SCRATCH_ENV, read only by the child branch; the child's reading line is
        // read only by the parent's parser below, which fails if the child ran no assertion.
        use std::os::unix::ffi::OsStringExt;
        const CHILD: &str = "GUNBC_NONUTF8_TEST_ROOT_CHILD";
        const SCRATCH_ENV: &str = "GUNBC_NONUTF8_TEST_ROOT_SCRATCH";
        if std::env::var_os(CHILD).is_some() {
            let scratch = std::path::PathBuf::from(
                std::env::var_os(SCRATCH_ENV).expect("parent passes the scratch path"),
            );
            let anc = scratch.join(std::ffi::OsString::from_vec(b"anc-\xff".to_vec()));
            let build = anc.join("proj").join("build");
            let upper = scratch.join(".cargo").join("config.toml");
            let home = scratch.join("home");
            let mut digests = Vec::new();
            for content in ["[build]\njobs = 3\n", "[build]\njobs = 7\n"] {
                std::fs::write(&upper, content).expect("upper config");
                digests.push(
                    probe_build_configuration_for_key_with_roots(&build, Some(&home)).expect(
                        "a non-UTF-8 stop value is cargo-unset: the walk must mint, not refuse",
                    ),
                );
            }
            // One value per whole line: a fold digest embeds build flags joined with spaces,
            // so token-splitting would truncate both readings to the same first word.
            println!("NONUTF8_ROOT_CONTROL d1 {}", digests[0]);
            println!("NONUTF8_ROOT_CONTROL d2 {}", digests[1]);
            return;
        }
        let scratch = build_probe_scratch("r15-testroot");
        let anc = scratch.join(std::ffi::OsString::from_vec(b"anc-\xff".to_vec()));
        let build = anc.join("proj").join("build");
        std::fs::create_dir_all(&build).expect("build under bytes-named ancestor");
        std::fs::create_dir_all(anc.join(".cargo")).expect("ancestor .cargo");
        std::fs::write(anc.join(".cargo/config.toml"), "[build]\njobs = 2\n").expect("anc config");
        let home = scratch.join("home");
        std::fs::create_dir_all(&home).expect("home");
        std::fs::write(home.join("config.toml"), "[build]\njobs = 1\n").expect("home config");
        let upper = scratch.join(".cargo");
        std::fs::create_dir_all(&upper).expect("upper .cargo");
        std::fs::write(upper.join("config.toml"), "[build]\njobs = 3\n")
            .expect("upper config seed");
        let stop = std::fs::canonicalize(&anc).expect("canonical ancestor keeps the 0xff byte");
        let out = std::process::Command::new(std::env::current_exe().expect("test exe"))
            .args([
                "--exact",
                "cli_run::emitted_closure_compile_host::tests::a_non_utf8_test_root_value_does_not_stop_the_walk",
                "--nocapture",
                "--test-threads=1",
            ])
            .env(CHILD, "1")
            .env(SCRATCH_ENV, scratch.as_os_str())
            .env("__CARGO_TEST_ROOT", stop.as_os_str())
            .output()
            .expect("child process");
        let text = String::from_utf8_lossy(&out.stdout).to_string();
        assert!(
            out.status.success(),
            "the assertion child did not succeed: {}stderr={}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        let reading = |tag: &str| -> String {
            // The child's harness prints `test <name> ... ` without a newline, so the reading
            // can start mid-line: locate the marker anywhere in the line and take its rest.
            let prefix = format!("NONUTF8_ROOT_CONTROL {tag} ");
            text.lines()
                .find_map(|l| l.find(&prefix).map(|at| &l[at + prefix.len()..]))
                .filter(|v| !v.trim().is_empty())
                .map(str::trim)
                .map(str::to_string)
                .unwrap_or_else(|| {
                    panic!("child printed no {tag} reading, so it ran no assertion: {text}")
                })
        };
        // THE SETUP MUST BE ABLE TO FAIL: both digests must exist as readings, and they must
        // differ - equal digests are exactly the var_os collision this control discriminates.
        let first = reading("d1");
        let second = reading("d2");
        assert_ne!(
            first, second,
            "two contents above the named ancestor are two effective inputs; var_os folds them to one key"
        );
    }

    #[test]
    fn a_root_with_a_non_utf8_byte_mints_a_distinct_digest_from_its_lossy_rendering() {
        // The bound root is folded as its RAW BYTES IN HEX (OsStrExt::as_bytes), so no lossy
        // Display rendering can collide two different roots: `home-<invalid>-x` and the
        // replacement-character spelling it would render to are distinct effective inputs.
        use std::os::unix::ffi::OsStringExt;
        let scratch = build_probe_scratch("r14-lossless");
        let build = scratch.join("build");
        std::fs::create_dir_all(&build).expect("build root");
        let odd_parent = scratch.join(std::ffi::OsString::from_vec(b"home-\xf0\x9f-x".to_vec()));
        let lookalike_parent = scratch.join("home-\u{FFFD}-x");
        let mut digests = Vec::new();
        for parent in [&odd_parent, &lookalike_parent] {
            let home = parent.join("cargo-home");
            std::fs::create_dir_all(&home).expect("home under a bytes-named parent");
            std::fs::write(home.join("config.toml"), "[build]\ntarget-dir = \"out\"\n")
                .expect("home config");
            digests.push(
                probe_build_configuration_for_key_with_roots(&build, Some(&home))
                    .expect("a non-UTF-8 root is still an observable input; it must mint"),
            );
        }
        assert_ne!(
            digests[0], digests[1],
            "roots are bound by their raw bytes; a lossy rendering would collide them"
        );
    }

    // ROUND-4 CONTROL (review P1, home normalization): cargo normalizes the home AFTER
    // resolution, so the guard runs on the RESOLVED home whatever named it - here `HOME`,
    // which the old fallback skipped entirely.
    #[test]
    fn a_home_with_parent_component_from_home_refuses_the_key() {
        let loc = build_probe_scratch("r4h-home");
        let cause = account_home_fallback(
            None,
            Some(std::ffi::OsStr::new("/base/missing/../home")),
            &loc,
            &AccountHome::Observed(PathBuf::from("/acct")),
        )
        .expect_err("HOME with a .. component must refuse the key");
        assert!(
            cause.contains("CargoHomePathUnnormalized") && cause.contains("HOME"),
            "the refusal must name the source: {cause}"
        );
    }

    #[test]
    fn an_account_home_with_parent_component_refuses_the_key() {
        let loc = build_probe_scratch("r4h-acct");
        let cause = account_home_fallback(
            None,
            None,
            &loc,
            &AccountHome::Observed(PathBuf::from("/acct/x/../y")),
        )
        .expect_err("the passwd home with a .. component must refuse the key");
        assert!(
            cause.contains("CargoHomePathUnnormalized") && cause.contains("account passwd entry"),
            "the refusal must name the source: {cause}"
        );
    }

    // ROUND-3 CONTROL (review P1-2, uid agreement): cargo's home fallback keys on the real uid;
    // a process whose euid differs answers for a different account, which is ignorance.
    #[test]
    fn the_account_home_observation_refuses_a_diverging_euid() {
        match account_home_observation(1000, 1001) {
            AccountHome::Unobservable { detail, .. } => assert!(
                detail.contains("differs from uid"),
                "the refusal must name the divergence: {detail}"
            ),
            other => panic!("a diverging euid must refuse as ignorance, got {other:?}"),
        }
    }

    // `probe_cargo_build_flags` is a declared mirror of `gunbc.repo.repo_self_emitted_build`
    // `repo_self_emitted_cargo_build_flags`, the row the release job packs an emitted entry under.
    // The packed binary and the binary the probe's controls ran are one artifact only while these
    // two agree, so the mirror is compared with the row's own source text.
    // SCAFFOLD (operator-approved on gunbc#14570): dissolves when the v2-native build probe takes its flags
    // from the row, which deletes the mirror and this test.
    #[test]
    fn the_probe_build_flags_are_the_row_the_release_job_packs_under() {
        let row = include_str!("../../../../dag/gunbc/repo/repo_self_emitted_build.dag");
        let declared = format!(
            "data repo_self_emitted_cargo_build_flags: String = \"{}\"",
            probe_cargo_build_flags().join(" ")
        );
        assert!(
            row.contains(&declared),
            "row and mirror disagree: {declared}"
        );
    }

    #[test]
    fn the_build_spawn_is_offline_and_structured_and_the_fetch_shares_its_environment() {
        let crate_dir = Path::new("/tmp/probe-crate");
        let (command, invocation) = probe_cargo_command_bound(
            crate_dir,
            Path::new("/tmp/t"),
            Path::new("/toolchain/bin/rustc"),
            "rustc",
        );
        assert!(invocation.argv.iter().any(|a| a == "--offline"));
        assert!(invocation.argv.iter().any(|a| a == "--locked"));
        assert!(invocation
            .argv
            .windows(2)
            .any(|w| w[0] == "--message-format" && w[1] == "json"));
        let fetch = probe_cargo_fetch_command(&command, crate_dir);
        assert_eq!(
            fetch
                .get_args()
                .next()
                .map(|a| a.to_string_lossy().to_string()),
            Some("fetch".to_string())
        );
        let fetch_args: Vec<String> = fetch
            .get_args()
            .map(|a| a.to_string_lossy().to_string())
            .collect();
        assert!(
            fetch_args.iter().any(|a| a == "--locked"),
            "the fetch must pull exactly the projected pins, not re-resolve: {fetch_args:?}"
        );
        assert!(
            !fetch_args.iter().any(|a| a == "--offline"),
            "the fetch may use the network to reach exactly the pinned versions; it is not --offline: {fetch_args:?}"
        );
        assert_eq!(
            env_of(&fetch, RUSTC_ENV),
            Some(Some("/toolchain/bin/rustc".to_string()))
        );
    }

    /// THE SELF-HOST CASE: an E0308 in an emitted module that names no probe symbol, followed by
    /// more than 20 lines of other output, so the old summary printed `diagnostic=unattributed`
    /// with a tail that began after the cause. The first error and its span must survive both.
    #[test]
    fn the_first_rustc_error_is_located_even_when_unattributed_and_off_the_tail() {
        let mut stderr = String::from(
            "   Compiling v2_compile v0.1.0\n\
             warning: unused variable: `x`\n --> src/a.rs:1:5\n\
             error[E0308]: mismatched types\n   --> src/v2_compiler_resolve.rs:4120:17\n\
             |\n4120 |     foo(bar)\n",
        );
        for i in 0..40 {
            stderr.push_str(&format!("note: filler {i}\n"));
        }
        stderr.push_str("error[E0425]: cannot find value `y`\n --> src/b.rs:9:1\n");
        stderr.push_str("error: could not compile `v2_compile` due to 2 previous errors\n");
        let first = first_rustc_error(&stderr).expect("an error was on stderr");
        assert_eq!(first.header, "error[E0308]: mismatched types");
        assert_eq!(
            first.locus,
            Some(RustcSpan {
                file: "src/v2_compiler_resolve.rs".to_string(),
                line: 4120,
                col: 17
            })
        );
        assert_eq!(
            attributed_diagnostic(&stderr, MUTATION_PROBE_SYMBOL),
            (None, None),
            "the control's premise: the attribution scan alone says nothing here"
        );
        let verdict = CargoVerdict::Completed {
            status: 101,
            stderr_tail: String::new(),
            probe_line: None,
            probe_diagnostic: None,
            warning_count: 1,
            warning_headers: Vec::new(),
            cargo_network_retries: 0,
            first_error: Some(Box::new(first)),
        };
        assert!(cargo_verdict_summary(&verdict).contains(
            "first_error=error[E0308]: mismatched types @ src/v2_compiler_resolve.rs:4120:17"
        ));
        // Only cargo's summary header: kept, but with no span invented for it.
        let only_summary = first_rustc_error("error: could not compile `p`\n").unwrap();
        assert_eq!(only_summary.locus, None);
        assert_eq!(first_rustc_error("warning: x\n --> src/a.rs:1:1\n"), None);
    }

    /// A FLAKY FETCH IS NOT A COMPILER WARNING. calm-pike-525's specimen on #13116: 40 cargo
    /// `spurious network error` retries, exit 0, refused as EmittedBuildWarnings. Retries alone
    /// count zero warnings (and are carried as retries); a real rustc warning still counts; both
    /// together count only the real one. An unrecognised cargo warning still counts, because the
    /// exclusion is one recognised fact, not a default.
    #[test]
    fn cargo_network_retries_are_not_counted_as_warnings() {
        let crate_dir = Path::new("/run/probe/crate");
        let retries = "warning: spurious network error (3 tries remaining): [35] SSL connect error (OpenSSL SSL_read: unexpected eof while reading)\n\
                       warning: spurious network error (2 tries remaining): [35] SSL connect error\n";
        let real = r#"{"reason":"compiler-message","manifest_path":"/run/probe/crate/Cargo.toml","message":{"level":"warning","rendered":"warning: unused variable: `x`\n --> src/a.rs:1:5\n"}}"#;
        assert_eq!(
            read_cargo_json("", retries, crate_dir)
                .emitted_warning_headers
                .len(),
            0
        );
        assert_eq!(cargo_network_retry_count(retries), 2);
        let both = read_cargo_json(&format!("{real}\n"), retries, crate_dir);
        assert_eq!(
            both.emitted_warning_headers,
            vec!["warning: unused variable: `x`".to_string()]
        );
        assert_eq!(cargo_network_retry_count(retries), 2);
        assert_eq!(cargo_network_retry_count(real), 0);
        // A warning that merely MENTIONS the phrase later is not a cargo retry header.
        assert_eq!(
            cargo_network_retry_count("warning: unused import: `spurious network error`\n"),
            0
        );
    }

    #[test]
    fn cargo_verdict_summary_renders_the_diagnostic_a_non_zero_run_already_holds() {
        let attributed = CargoVerdict::Completed {
            status: 101,
            stderr_tail: "error: could not compile `probe`".to_string(),
            probe_line: Some("--> src/fixture.rs:1:1".to_string()),
            probe_diagnostic: Some("error[E0308]: mismatched types".to_string()),
            warning_count: 0,
            warning_headers: Vec::new(),
            cargo_network_retries: 0,
            first_error: None,
        };
        let summary = cargo_verdict_summary(&attributed);
        assert!(
            summary.contains("error[E0308]: mismatched types"),
            "attributed header is the class the caller is adjudicating: {summary}"
        );
        assert!(
            summary.contains("--> src/fixture.rs:1:1"),
            "attributed location rides with the header: {summary}"
        );
        let unattributed = CargoVerdict::Completed {
            status: 101,
            stderr_tail: "error[E0433]: failed to resolve".to_string(),
            probe_line: None,
            probe_diagnostic: None,
            warning_count: 0,
            warning_headers: Vec::new(),
            cargo_network_retries: 0,
            first_error: None,
        };
        let summary = cargo_verdict_summary(&unattributed);
        assert!(
            summary.contains("error[E0433]: failed to resolve"),
            "an unattributed refusal still prints stderr_tail, which is the native lane's case: \
             {summary}"
        );
        let green = CargoVerdict::Completed {
            status: 0,
            stderr_tail: String::new(),
            probe_line: None,
            probe_diagnostic: None,
            warning_count: 0,
            warning_headers: Vec::new(),
            cargo_network_retries: 0,
            first_error: None,
        };
        assert_eq!(cargo_verdict_summary(&green), "Completed status=0");
    }

    /// One emitted module directory on disk, authored by the caller, so each test states the
    /// shape it means: the modules the workspace's top package declares, and the files written.
    fn probe_tree(tag: &str, files: &[&str]) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "emit_compile_{tag}_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).expect("module dir");
        for file in files {
            std::fs::write(dir.join(format!("{file}.rs")), "// emitted\n").expect("member");
        }
        dir
    }

    fn declared(modules: &[&str]) -> Vec<String> {
        modules.iter().map(|m| m.to_string()).collect()
    }

    /// THE SUBJECT IS THE ENTRY'S OWN MODULE EVEN WHEN A SHARED MEMBER IS DECLARED FIRST.
    ///
    /// The measured shape of 7 of the 8 rostered entries: shared-core member first, entry
    /// second-to-last, emitted runtime last. The old selector mutated `std_error_primitives` here
    /// -- a verdict about the shared core wearing this entry's name.
    #[test]
    fn the_subject_is_the_entry_own_module_past_a_leading_shared_member() {
        let decl = declared(&["std_error_primitives", "v2_std_node", "v1_rt"]);
        let dir = probe_tree(
            "shared_first",
            &["std_error_primitives", "v2_std_node", "v1_rt"],
        );
        let subject = mutation_subject(&dir, &decl, "v2_std_node").expect("the entry's own module");
        assert_eq!(mutation_subject_rust_module(&subject), "v2_std_node");
        assert_eq!(mutation_subject_name(&subject), "EntryOwnModule");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// AND WHEN IT IS DECLARED FIRST, the other measured shape (2 of 8: `std_abi`, `std_logic`).
    /// Its own case because ORDER IS NOT THE MECHANISM: the tempting repair -- mutate the LAST
    /// module -- picks `v1_rt`, the emitted runtime, in all 8, strictly more shared.
    #[test]
    fn the_subject_is_the_entry_own_module_when_it_is_declared_first() {
        let decl = declared(&["std_logic", "v1_rt"]);
        let dir = probe_tree("entry_first", &["std_logic", "v1_rt"]);
        let subject = mutation_subject(&dir, &decl, "std_logic").expect("the entry's own module");
        assert_eq!(mutation_subject_rust_module(&subject), "std_logic");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// THE ABSENT ENTRY MODULE REFUSES AND NAMES THE ENTRY -- IT DOES NOT FALL BACK.
    ///
    /// The whole point of the change, and the case a fallback would report as `Discriminated`:
    /// the closure lost its own root and still compiles, since every remaining member is a
    /// dependency of the missing root and nothing references it back.
    #[test]
    fn an_entry_module_missing_from_the_closure_refuses_rather_than_substituting() {
        let decl = declared(&["std_error_primitives", "v1_rt"]);
        let dir = probe_tree("entry_dropped", &["std_error_primitives", "v1_rt"]);
        let refusal = mutation_subject(&dir, &decl, "v2_std_node").expect_err("no substitution");
        match &refusal {
            MutationSubjectRefusal::EntryModuleNotDeclared {
                entry_module,
                declared,
            } => {
                assert_eq!(entry_module, "v2_std_node");
                assert_eq!(declared, &["std_error_primitives", "v1_rt"]);
            }
            other => panic!("wrong refusal: {other:?}"),
        }
        let summary = mutation_subject_refusal_summary(&refusal);
        assert!(summary.contains("v2_std_node"), "{summary}");
        // The members that WERE available are named: what a fallback would have chosen, and that
        // nothing chose it.
        assert!(summary.contains("std_error_primitives"), "{summary}");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// DECLARED AND WRITTEN ARE TWO FACTS. A `pub mod` line with no file behind it is a write
    /// defect, not an emission one, and it gets its own refusal for that reason.
    #[test]
    fn an_entry_module_declared_without_a_file_refuses_as_a_write_defect() {
        let decl = declared(&["v2_std_node", "v1_rt"]);
        let dir = probe_tree("entry_unwritten", &["v1_rt"]);
        let refusal = mutation_subject(&dir, &decl, "v2_std_node").expect_err("no substitution");
        assert!(matches!(
            refusal,
            MutationSubjectRefusal::EntryModuleFileMissing { .. }
        ));
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// EVERY NON-`Discriminated` MUTATION ARM FAILS THE PHASE. A test because the tempting
    /// weakening -- mutation advisory beside a green baseline -- would make this phase the
    /// decoration it exists not to be.
    /// THE PROBE ROOT HAS EXACTLY ONE SPELLING.
    ///
    /// It had two. When the root moved to `RUNNER_TEMP`, `probe_root()` was repaired and a
    /// hand-composed copy in the report was not: crate dirs under the per-job temp, retention
    /// file in the host-shared `/tmp`, hitting the very `EACCES` the reroot escaped. Not a missed
    /// callsite -- a fact with two homes.
    ///
    /// So this pins the SPELLING, not the behaviour: a behavioural test cannot catch a second
    /// composition, because both spellings are correct until the authority moves.
    #[test]
    fn the_probe_root_name_is_composed_in_exactly_one_place() {
        let src = include_str!("emitted_closure_compile_host.rs");
        // The needle is ASSEMBLED, not written: a literal would appear in this file and the test
        // would count itself as a second spelling. Caught by the test failing on its own text.
        let dir_name = format!("{}{}", "gunbc-emit-", "compile");
        let needle = format!("{dir_name:?}");
        let compositions = src.matches(needle.as_str()).count();
        assert_eq!(
            compositions, 1,
            "the probe root directory name must have one authority; a second spelling silently \
             keeps the old name when the authority moves"
        );
    }

    /// THE LANE'S BASE IS THE DECLARED PER-JOB TEMP WHEN ONE EXISTS, the system temp otherwise.
    ///
    /// Both arms are load-bearing: the first keeps a required-CI lane off the self-hosted fleet's
    /// host-shared temp (the EACCES of run 34471447387), the second keeps the local route runnable
    /// where no executor declares a temp.
    #[test]
    fn the_lane_probe_root_follows_the_declared_environment() {
        assert_eq!(
            lane_probe_root_from_runner_temp(Some(std::ffi::OsStr::new("/runner/job"))),
            PathBuf::from("/runner/job"),
            "a declared per-job runner temp is the lane's base, not a path composed beside it"
        );
        for absent in [None, Some(std::ffi::OsStr::new(""))] {
            assert_eq!(
                lane_probe_root_from_runner_temp(absent),
                std::env::temp_dir(),
                "with no declared runner temp the lane's base is the system temp"
            );
        }
    }

    /// TWO RUNS OVER DIFFERENT TREES GET DISTINCT ROOTS AND DO NOT READ EACH OTHER'S OUTPUT.
    ///
    /// The discriminating control for `PrivateProbeRoot`, run on the real constructor and the real
    /// writer. Both "runs" start from the SAME base, exactly as two concurrent runs of one euid on
    /// one host did on 2026-09-23. Each writes its own tree for the SAME entry, and the first then
    /// reads back its own emitted file. RED ON THE OLD DERIVATION: a root derived from the base
    /// and the euid (`<temp>/gunbc-emit-compile-<euid>`) names one directory for both, so the
    /// second write replaces the first tree and the first run reads the second run's bytes — the
    /// false E0573 at 6d9d9a4c30e. The last arm pins that a directory the run did not create is
    /// refused, never adopted.
    #[test]
    fn two_runs_over_different_trees_do_not_share_a_probe_root() {
        let base = std::env::temp_dir().join(format!(
            "gunbc-probe-root-control-{}-{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let first = create_private_probe_root(&base).expect("the first run creates its root");
        let second = create_private_probe_root(&base).expect("the second run creates its root");
        assert_ne!(
            first.path(),
            second.path(),
            "two runs from one base must not name one probe root"
        );
        assert_ne!(
            first.target_dir(),
            second.target_dir(),
            "two runs must not build, hash or spawn one executable path"
        );

        // Each run writes its tree where the writer names an entry's workspace in its own root.
        let write = |root: &PrivateProbeRoot, marker: &str| -> PathBuf {
            let dir = probe_crate_dir(root, "v2.compiler.compile");
            std::fs::create_dir_all(&dir).expect("the run creates its workspace");
            std::fs::write(dir.join("marker"), format!("// emitted by run {marker}\n"))
                .expect("the run writes its tree");
            dir
        };
        let first_crate = write(&first, "A");
        write(&second, "B");
        assert_eq!(
            std::fs::read_to_string(first_crate.join("marker")).expect("read back"),
            "// emitted by run A\n",
            "the first run must read the tree it wrote, not the second run's"
        );

        let adopted = create_exclusive_probe_root(first.path().to_path_buf());
        assert!(
            adopted.is_err(),
            "a root another run created must be refused, not adopted"
        );

        let dropped = second.path().to_path_buf();
        drop(second);
        assert!(
            !dropped.exists(),
            "a dropped root is removed, not left in the base"
        );
        let kept = first.retain();
        assert!(kept.is_dir(), "a retained root survives its value");
        let _ = std::fs::remove_dir_all(&base);
    }

    /// A FAILED RESTORE MUST WIN OVER EVERY NON-TERMINAL FAULT VERDICT.
    ///
    /// The two conditions are independent and co-occur: the fault arm can be green, incomplete
    /// or unattributed while the restore fails. Only `RestoreFailed` ends the run; every
    /// `NotDiscriminating` arm lets siblings continue against an unestablished tree. This pins
    /// the ORDER, because both orders typecheck and only one is safe -- how it was wrong before.
    #[test]
    fn a_failed_restore_is_not_masked_by_a_non_terminal_fault_verdict() {
        // Source order is the guarantee: both restore adjudications must precede the first
        // fault-verdict return, or a masked terminal failure is reachable again.
        let src = include_str!("emitted_closure_compile_host.rs");
        let body = &src[src
            .find("fn build_with_discriminating_red")
            .expect("the function this test pins must exist")..];
        let first_restore = body
            .find("MutationVerdict::RestoreFailed")
            .expect("the restore adjudication must be present");
        let first_fault = body
            .find("MutationVerdict::NotDiscriminating")
            .expect("the fault verdicts must be present");
        assert!(
            first_restore < first_fault,
            "a RestoreFailed adjudication must precede every NotDiscriminating return: a \
             terminal failure returned after a non-terminal one is swallowed, and the run \
             continues against an unrestored tree"
        );
    }

    /// THE ATTRIBUTED LOCATION MUST CARRY ITS OWN DIAGNOSTIC, NOT A NEIGHBOUR'S.
    ///
    /// This is the parse the fixture route's red arm rests on, and it runs on every push while
    /// the cargo route around it does not. The stderr below is the shape rustc emits for a
    /// multi-module failure: an unrelated diagnostic in another module of the closure, then the
    /// one in the attributed file. Reading the header from the WRONG direction — nearest below,
    /// or first in the run — returns `E0433` for a location governed by `E0308`, and the pair
    /// would then adjudicate an error class the fixture did not produce.
    #[test]
    fn the_attributed_diagnostic_is_the_header_governing_the_attributed_line() {
        // A COLORED HEADER IS NOT ATTRIBUTABLE, which is why the probe spawn passes
        // `--color never`: the shape CI printed under CARGO_TERM_COLOR=always.
        let colored = "\x1b[1m\x1b[91merror[E0308]\x1b[0m\x1b[1m: mismatched types\x1b[0m\n   --> src/m.rs:9:40\n9 | pub const EMIT_COMPILE_MUTATION_PROBE: u8 = \"x\";\n";
        assert_eq!(
            attributed_diagnostic(colored, MUTATION_PROBE_SYMBOL),
            (None, None)
        );
        let plain = "error[E0308]: mismatched types\n   --> src/m.rs:9:40\n9 | pub const EMIT_COMPILE_MUTATION_PROBE: u8 = \"x\";\n";
        assert_eq!(
            attributed_diagnostic(plain, MUTATION_PROBE_SYMBOL)
                .1
                .as_deref(),
            Some("error[E0308]: mismatched types")
        );
        let stderr = "\
error[E0433]: failed to resolve: use of undeclared crate or module `nope`
  --> src/some_other_module.rs:4:5
   |
4  |     nope::thing()
   |     ^^^^ use of undeclared crate or module
error[E0308]: mismatched types
  --> src/fixture_probe.rs:3:52
   |
3  | pub fn p() -> String { concat() }
   |               ------   ^^^^^^^^ expected `String`, found `&str`
error: aborting due to 2 previous errors
";
        let (line, diagnostic) = attributed_diagnostic(stderr, "fixture_probe.rs");
        assert_eq!(
            line.as_deref(),
            Some("--> src/fixture_probe.rs:3:52"),
            "the attributed line is the location naming the symbol"
        );
        assert_eq!(
            diagnostic.as_deref(),
            Some("error[E0308]: mismatched types"),
            "the governing header is the last one ABOVE the attributed line, not the first in \
             the run and not the nearest below it"
        );
    }

    /// A SYMBOL STDERR NEVER NAMES IS `None` IN BOTH FIELDS -- never the run's first diagnostic
    /// standing in for an attribution that was not made. Answering a header for an unattributed
    /// run is the fabricated attribution the fixture pair exists to refuse.
    #[test]
    fn an_unnamed_symbol_attributes_nothing_rather_than_the_first_diagnostic() {
        let stderr = "error[E0308]: mismatched types\n  --> src/elsewhere.rs:1:1\n";
        let (line, diagnostic) = attributed_diagnostic(stderr, "fixture_probe.rs");
        assert_eq!(line, None);
        assert_eq!(diagnostic, None);
    }

    /// A WARNING NAMING THE FILE IS NOT AN ATTRIBUTION OF A REFUSAL.
    ///
    /// Both callers of this scan ask why a run was REFUSED. An emitted module routinely collects
    /// warnings — an unused import, a dead item — and they are printed above the error that
    /// actually stopped the build. Attributing from one would report a line that refused nothing,
    /// and would then carry a diagnostic header that is not an error at all.
    #[test]
    fn a_warning_naming_the_file_does_not_attribute_the_refusal() {
        let stderr = "\
warning: unused import: `std::rc::Rc`
  --> src/fixture_probe.rs:1:5
error[E0433]: failed to resolve: use of undeclared crate or module `nope`
  --> src/some_other_module.rs:4:5
error: could not compile `probe` (lib) due to 1 previous error
";
        let (line, diagnostic) = attributed_diagnostic(stderr, "fixture_probe.rs");
        assert_eq!(
            line, None,
            "a file named only by a warning is unattributed: the warning refused nothing"
        );
        assert_eq!(
            diagnostic, None,
            "and no error header elsewhere in the run stands in for one"
        );
    }

    /// THE DISCRIMINATING RED FOR THE ERROR-CLASS CONJUNCT ITSELF.
    ///
    /// The conjunct is only worth its line if a red of the WRONG CLASS fails the pair, so this
    /// builds the exact shape the route reports -- both arms `Measured`, the control compiled,
    /// the red refused and attributed to the fixture's own module -- and varies ONLY the rustc
    /// code. `E0308` passes; `E0433` (an unresolved path, the shape an emitter regression or an
    /// edited fixture produces) fails, which is precisely the case the arm used to report PASSED.
    #[test]
    fn a_red_of_the_wrong_error_class_does_not_pass_the_pair() {
        let measured = |status: i32, diagnostic: Option<&str>| FixtureClosureOutcome::Measured {
            crate_dir: "/tmp/x".to_string(),
            emitted_files: 1,
            cargo: CargoVerdict::Completed {
                status,
                stderr_tail: String::new(),
                probe_line: Some("--> src/fixture_probe.rs:13:5".to_string()),
                probe_diagnostic: diagnostic.map(|value| value.to_string()),
                warning_count: 0,
                warning_headers: Vec::new(),
                cargo_network_retries: 0,
                first_error: None,
            },
        };
        let pair_with = |diagnostic: Option<&str>| FixtureDiscrimination {
            green: measured(0, None),
            red: measured(101, diagnostic),
        };
        assert!(
            fixture_discrimination_passed(&pair_with(Some("error[E0308]: mismatched types"))),
            "the class the arm claims passes"
        );
        assert!(
            !fixture_discrimination_passed(&pair_with(Some(
                "error[E0433]: failed to resolve: use of undeclared crate or module `nope`"
            ))),
            "a refusal of another class in the same file is not this arm's subject, and passing \
             it is the defect this conjunct closes"
        );
        assert!(
            !fixture_discrimination_passed(&pair_with(None)),
            "an unattributed red establishes nothing at all"
        );
    }

    /// A ONE-MODULE CRATE TO PLANT EACH ARM OF THE PRODUCER IN. `lib_rs` decides whether `m` is
    /// compiled at all; `m_rs` is the entry module's emitted text.
    fn planted_red_crate(
        tag: &str,
        lib_rs: &str,
        m_rs: &str,
    ) -> (crate::cli_run::EmittedWorkspace, PathBuf) {
        let root = std::env::temp_dir().join(format!(
            "planted_red_{tag}_{}_{:?}",
            std::process::id(),
            std::thread::current().id()
        ));
        let _ = std::fs::remove_dir_all(&root);
        let src = root.join("src");
        std::fs::create_dir_all(&src).expect("src");
        std::fs::write(
            root.join("Cargo.toml"),
            "[package]\nname = \"planted_red\"\nversion = \"0.1.0\"\nedition = \"2021\"\n\n[workspace]\n",
        )
        .expect("manifest");
        std::fs::write(src.join("lib.rs"), lib_rs).expect("lib.rs");
        std::fs::write(src.join("m.rs"), m_rs).expect("m.rs");
        let workspace = crate::cli_run::EmittedWorkspace {
            root: root.clone(),
            module_dir: src,
            modules: vec!["m".to_string()],
            crate_count: 1,
            members: Vec::new(),
            files: vec!["src/lib.rs".to_string(), "src/m.rs".to_string()],
        };
        (workspace, root.join("target"))
    }

    const PLANTED_M: &str = "pub const M: u8 = 1;\n";

    /// THE ORDINARY CASE: the fault goes red naming the probe, the bytes come back, and the one
    /// green build that follows compiles the emitted bytes.
    #[test]
    #[ignore = "spawns cargo over a planted crate; run with --ignored"]
    fn a_compiling_tree_is_discriminated_by_one_faulted_and_one_green_build() {
        let (workspace, target) = planted_red_crate("ordinary", "pub mod m;\n", PLANTED_M);
        let built = build_with_discriminating_red(&workspace, &target, "m", FaultExperiment::Run);
        assert!(
            cargo_verdict_compiled(&built.green),
            "{}",
            cargo_verdict_summary(&built.green)
        );
        assert!(
            mutation_verdict_discriminated(&built.mutation),
            "{}",
            mutation_verdict_summary(&built.mutation)
        );
        assert_eq!(
            std::fs::read_to_string(workspace.module_dir.join("m.rs")).expect("m.rs"),
            PLANTED_M
        );
        let _ = std::fs::remove_dir_all(&workspace.root);
    }

    /// A TREE THAT DOES NOT COMPILE IS DECIDED BY THE GREEN BUILD: its red names the probe too, and
    /// is still not credited.
    #[test]
    #[ignore = "spawns cargo over a planted crate; run with --ignored"]
    fn a_failing_tree_is_classified_by_its_green_build_not_its_red() {
        let broken = "pub const M: u8 = \"not a byte\";\n";
        let (workspace, target) = planted_red_crate("failing", "pub mod m;\n", broken);
        let built = build_with_discriminating_red(&workspace, &target, "m", FaultExperiment::Run);
        assert!(!cargo_verdict_compiled(&built.green));
        assert!(
            matches!(built.mutation, MutationVerdict::NotAttempted { .. }),
            "{}",
            mutation_verdict_summary(&built.mutation)
        );
        assert_eq!(
            std::fs::read_to_string(workspace.module_dir.join("m.rs")).expect("m.rs"),
            broken
        );
        let _ = std::fs::remove_dir_all(&workspace.root);
    }

    /// A FAULT THAT COMPILES -- here the subject file is not part of the crate -- is not a red.
    #[test]
    #[ignore = "spawns cargo over a planted crate; run with --ignored"]
    fn a_fault_that_compiles_is_not_discriminating() {
        let (workspace, target) =
            planted_red_crate("compiles", "pub const L: u8 = 1;\n", PLANTED_M);
        let built = build_with_discriminating_red(&workspace, &target, "m", FaultExperiment::Run);
        assert!(cargo_verdict_compiled(&built.green));
        assert!(
            matches!(built.mutation, MutationVerdict::NotDiscriminating { .. }),
            "{}",
            mutation_verdict_summary(&built.mutation)
        );
        let _ = std::fs::remove_dir_all(&workspace.root);
    }

    /// A FAILED RESTORE ENDS THE RUN, AND NO GREEN BUILD FOLLOWS IT. The planted crate's own build
    /// script makes the restore fail for real: when it sees the probe in `src/m.rs` it replaces the
    /// file with a directory, so the producer's write-back of the emitted bytes fails. No fault hook
    /// is added to the producer; the test drives the same code path a broken tree would.
    #[test]
    #[ignore = "spawns cargo over a planted crate; run with --ignored"]
    fn a_failed_restore_is_terminal_and_runs_no_green_build() {
        let (workspace, target) = planted_red_crate("restore_fails", "pub mod m;\n", PLANTED_M);
        std::fs::write(
            workspace.root.join("build.rs"),
            format!(
                "fn main() {{\n    \
                 let m = std::path::Path::new(&std::env::var(\"CARGO_MANIFEST_DIR\").unwrap()).join(\"src/m.rs\");\n    \
                 println!(\"cargo:rerun-if-changed=src/m.rs\");\n    \
                 if std::fs::read_to_string(&m).map(|t| t.contains(\"{MUTATION_PROBE_SYMBOL}\")).unwrap_or(false) {{\n        \
                 std::fs::remove_file(&m).unwrap();\n        \
                 std::fs::create_dir(&m).unwrap();\n    \
                 }}\n}}\n"
            ),
        )
        .expect("build.rs");
        let built = build_with_discriminating_red(&workspace, &target, "m", FaultExperiment::Run);
        assert!(
            matches!(built.mutation, MutationVerdict::RestoreFailed { .. }),
            "{}",
            mutation_verdict_summary(&built.mutation)
        );
        assert!(
            matches!(built.green, CargoVerdict::NotAttempted { .. }),
            "{}",
            cargo_verdict_summary(&built.green)
        );
        assert!(
            workspace.module_dir.join("m.rs").is_dir(),
            "the fixture's build script must have run and replaced the file"
        );
        let _ = std::fs::remove_dir_all(&workspace.root);
    }

    /// A SKIPPED EXPERIMENT RUNS THE GREEN BUILD ONLY, and carries why.
    #[test]
    #[ignore = "spawns cargo over a planted crate; run with --ignored"]
    fn a_skipped_experiment_runs_the_green_build_only() {
        let (workspace, target) = planted_red_crate("skipped", "pub mod m;\n", PLANTED_M);
        let built = build_with_discriminating_red(
            &workspace,
            &target,
            "m",
            FaultExperiment::Skipped {
                reason: "planted skip".to_string(),
            },
        );
        assert!(cargo_verdict_compiled(&built.green));
        assert!(
            matches!(&built.mutation, MutationVerdict::NotAttempted { reason } if reason == "planted skip")
        );
        let _ = std::fs::remove_dir_all(&workspace.root);
    }

    /// THE GREEN BUILD FOLLOWS THE RESTORE IN THE PRODUCER, so the artifacts it leaves are those of
    /// the emitted bytes, and no cargo run follows it.
    #[test]
    fn the_green_build_is_the_last_build_and_follows_the_restore() {
        let src = include_str!("emitted_closure_compile_host.rs");
        let start = src
            .find("fn build_with_discriminating_red")
            .expect("the producer");
        let body = &src[start..];
        let body = &body[..body.find("\n}\n").expect("the producer's end")];
        let red = body
            .find("let red = run_cargo(")
            .expect("the faulted build");
        let restore = body[red..]
            .find("restore_emitted_bytes(")
            .map(|i| red + i)
            .expect("the restore after the red");
        let green = body
            .find("let green = green_build();")
            .expect("the green build");
        assert!(
            red < restore && restore < green,
            "fault, restore, then green"
        );
        assert!(
            !body[green..].contains("run_cargo("),
            "no cargo run after the green build"
        );
    }
}
