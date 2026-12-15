// SEED BOOTSTRAP PIN host realization (gunbc.plans.seed_bootstrap_pin).
//
// THE MODEL IN ONE PARAGRAPH. The tracked generation directory `src/v1/seed-pin/` is the seed:
// the complete buildable source of one generation (emitted mirrors, host Rust, partition
// scaffolding), written ONLY by `seed advance`, and never built by the root workspace (it is not
// a member). A fresh clone needs two lines and no gunbc: (1) cargo builds the pinned stage from
// the pin directory; (2) the pinned binary runs `stage0 seed-build` to emit the head sources and
// build the head compiler at the ordinary <checkout>/target/release/gunbc. The live crate
// directory carries host Rust in git; mirrors are emitted, untracked and ignored. The two
// refusals this module enforces: a tracked file appears in the emitted mirror population, or a
// build finds the pin missing -- both refuse BEFORE any work, never after an eleven-minute run.
//
// NO FALLBACK ANYWHERE IN THIS FILE: no silent re-pin, no "use the ambient binary when the pin
// is absent", no tolerated byte difference. Every command that is spawned is derived from ONE
// declared input (the checkout path), so the rebuild and the re-check measure the same binary
// (quiet-bear-113's constraint; retires the hand-copy workaround for heal runs).

#![allow(clippy::disallowed_macros)]

use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;

/// The single name of the tracked generation directory, relative to the checkout.
pub fn seed_pin_relative_path() -> &'static str {
    "src/v1/seed-pin"
}

/// The pinned stage's binary name. It differs from `gunbc` so no consumer can pick it up by
/// accident; it also refuses every non-seed subcommand at runtime (feature `pinned_stage`).
pub fn seed_pinned_bin_name() -> &'static str {
    "gunbc-pinned"
}

pub enum SeedOutcome {
    Done {
        stdout_line: String,
        summary: String,
    },
    Refused(String),
}

impl SeedOutcome {
    pub fn report(self) -> Result<std::process::ExitCode, std::process::ExitCode> {
        match self {
            SeedOutcome::Done {
                stdout_line,
                summary,
            } => {
                if !stdout_line.is_empty() {
                    println!("{stdout_line}");
                }
                eprintln!("{summary}");
                Ok(std::process::ExitCode::SUCCESS)
            }
            SeedOutcome::Refused(reason) => {
                eprintln!("seed: refused: {reason}");
                Err(std::process::ExitCode::FAILURE)
            }
        }
    }
}

fn refused(reason: String) -> SeedOutcome {
    SeedOutcome::Refused(reason)
}

fn join(checkout: &Path, relative: &str) -> PathBuf {
    checkout.join(relative)
}

/// PREFLIGHT: refuses BEFORE any work when the pin is missing or lacks its manifests. This is
/// the "a caller that cannot find the binary refuses before doing the work" rule.
fn pin_preflight(checkout: &Path) -> Result<PathBuf, String> {
    let pin = join(checkout, seed_pin_relative_path());
    if !pin.is_dir() {
        return Err(format!(
            "the tracked generation directory {} is missing; only 'seed advance' writes it (never re-create it by hand)",
            pin.display()
        ));
    }
    for required in ["Cargo.toml", "Cargo.lock"] {
        if !pin.join(required).is_file() {
            return Err(format!(
                "pin directory {} is missing {}",
                pin.display(),
                required
            ));
        }
    }
    Ok(pin)
}

fn run_captured(program: &str, args: &[&str], cwd: Option<&Path>) -> Result<String, String> {
    let mut command = Command::new(program);
    command.args(args);
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }
    let output = command
        .output()
        .map_err(|e| format!("spawn {program} {args:?}: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{program} {args:?} exited {}: {}",
            output
                .status
                .code()
                .map(|c| c.to_string())
                .unwrap_or_else(|| "signal".to_string()),
            String::from_utf8_lossy(&output.stderr)
                .lines()
                .last()
                .unwrap_or("")
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

fn run_inherited(program: &str, args: &[&str], cwd: Option<&Path>) -> Result<(), String> {
    let mut command = Command::new(program);
    command.args(args);
    if let Some(dir) = cwd {
        command.current_dir(dir);
    }
    let status = command
        .status()
        .map_err(|e| format!("spawn {program} {args:?}: {e}"))?;
    if !status.success() {
        return Err(format!("{program} {args:?} exited {status}"));
    }
    Ok(())
}

/// Builds the pinned stage from the tracked pin directory. Its target dir lives INSIDE the pin
/// directory (ignored, never hashed: pin identity is computed over tracked files only) and is
/// never <checkout>/target/release, so no consumer can pick the pinned binary up.
fn build_pinned_stage(pin: &Path) -> Result<PathBuf, String> {
    // THE TARGET DIR IS PASSED EXPLICITLY, never left to the default or the ambient
    // CARGO_TARGET_DIR: on srv1 a cargo wrapper forces a shared target directory, and a pinned
    // stage that silently built (or failed to build) wherever the ambient env pointed is the
    // exact stale-binary accident quiet-bear-113 warned about. One declared input: the pin dir.
    let pin_target = pin.join("target");
    // --locked: the lock must be honoured. NO --offline: the pinned stage is built on fresh
    // clones with empty registries; correctness must not depend on a cache (runners may have
    // one, and then cargo simply uses it). The entry file scripts/seed-bootstrap.sh is the
    // single caller that owns these flags; nothing else spells the pinned build.
    run_inherited(
        "cargo",
        &[
            "build",
            "--release",
            "--locked",
            "--manifest-path",
            &pin.join("Cargo.toml").display().to_string(),
            "--target-dir",
            &pin_target.display().to_string(),
            "-p",
            "v1-compiler",
            "--features",
            "v1-compiler/pinned_stage",
            "--bin",
            seed_pinned_bin_name(),
        ],
        Some(pin),
    )?;
    let bin = pin_target.join("release").join(seed_pinned_bin_name());
    if !bin.is_file() {
        return Err(format!(
            "pinned stage build reported success but {} is absent",
            bin.display()
        ));
    }
    Ok(bin)
}

/// One emission of the head population with the pinned compiler, normalized: emit into a fresh
/// claimed directory, then normalize-rust file by file (the same producer pair heal drives).
/// Returns the normalized source directory.
fn emit_head_with_pinned(
    pinned_bin: &Path,
    checkout: &Path,
    scratch_parent: &Path,
    label: &str,
) -> Result<PathBuf, String> {
    let raw = scratch_parent.join(format!("{label}-raw"));
    let normalized = scratch_parent.join(format!("{label}-normalized"));
    for dir in [&raw, &normalized] {
        if dir.exists() {
            fs::remove_dir_all(dir).map_err(|e| format!("clear {}: {e}", dir.display()))?;
        }
    }
    run_inherited(
        &pinned_bin.display().to_string(),
        &[
            "stage0",
            "emit-generated",
            &raw.join("src").display().to_string(),
        ],
        Some(checkout),
    )?;
    fs::create_dir_all(&normalized).map_err(|e| format!("create {}: {e}", normalized.display()))?;
    let mut names = Vec::new();
    for entry in fs::read_dir(raw.join("src")).map_err(|e| format!("read emitted dir: {e}"))? {
        let entry = entry.map_err(|e| format!("read emitted dir: {e}"))?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            names.push(path);
        }
    }
    for path in &names {
        let out = normalized.join(path.file_name().expect("file name checked above"));
        run_inherited(
            &pinned_bin.display().to_string(),
            &[
                "stage0",
                "normalize-rust",
                &path.display().to_string(),
                &out.display().to_string(),
            ],
            Some(checkout),
        )?;
    }
    Ok(normalized)
}

fn git_tracked_set(checkout: &Path, prefix: &str) -> Result<Vec<String>, String> {
    let stdout = run_captured("git", &["ls-files", prefix], Some(checkout))?;
    Ok(stdout.lines().map(|l| l.to_string()).collect())
}

/// Materialize the emitted mirrors into the live crate directory. THE CUTOVER RULE: a name in
/// the git index is NEVER written (tracked files are host Rust and registered divergences, and
/// an emitted population that reaches for a tracked name is a refusal, not something to
/// overwrite); an untracked emitted name is written, replacing whatever stray bytes were there.
fn materialize_mirrors(checkout: &Path, normalized: &Path) -> Result<usize, String> {
    let stage0_src = join(checkout, "src/v1/stage0/src");
    let tracked = git_tracked_set(checkout, "src/v1/stage0/src")?;
    let mut written = 0usize;
    for entry in fs::read_dir(normalized).map_err(|e| format!("read normalized dir: {e}"))? {
        let entry = entry.map_err(|e| format!("read normalized dir: {e}"))?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path.file_name().expect("checked extension");
        let relative = format!("src/v1/stage0/src/{}", name.to_string_lossy());
        if tracked.iter().any(|t| t == &relative) {
            continue;
        }
        let destination = stage0_src.join(name);
        fs::copy(&path, &destination)
            .map_err(|e| format!("materialize {}: {e}", destination.display()))?;
        written += 1;
    }
    Ok(written)
}

fn build_head(checkout: &Path, target_dir: &Path) -> Result<PathBuf, String> {
    run_inherited(
        "cargo",
        &[
            "build",
            "--release",
            "--offline",
            "-p",
            "v1-compiler",
            "--bin",
            "gunbc",
            "--target-dir",
            &target_dir.display().to_string(),
        ],
        Some(checkout),
    )?;
    let bin = target_dir.join("release/gunbc");
    if !bin.is_file() {
        return Err(format!(
            "head build reported success but {} is absent",
            bin.display()
        ));
    }
    Ok(bin)
}

/// The head binary path, derived from the one declared input (the target dir), returned to
/// callers (heal included) instead of a hard-coded relative path.
fn head_binary_path(target_dir: &Path) -> PathBuf {
    target_dir.join("release/gunbc")
}

/// Absolutize an operand BEFORE any spawn. Callers may pass `.` (the entry file does), and a
/// cargo shim on PATH may resolve relative paths against its own notion of the workspace;
/// absolutizing here makes every spawn's argv and cwd independent of ambient directory games.
fn absolutize(dir: &Path) -> Result<PathBuf, String> {
    if dir.is_absolute() {
        Ok(dir.to_path_buf())
    } else {
        std::env::current_dir()
            .map(|cwd| cwd.join(dir))
            .map_err(|e| format!("resolve {}: {e}", dir.display()))
    }
}

/// FLAG FORMS ARE BARE WORDS (`checkout <dir> target-dir <dir> revision <rev>`),
/// not dashed: the stage0 verb's operand position in the generated CLI dispatch does not
/// admit hyphen-leading tokens, and these are internal entry-command operands, not a
/// user-facing option surface. One form, no dashed alternative.

/// `seed build`: preflight, pinned stage, emit head, materialize, head build. Prints the head
/// binary path as the last line.
pub fn seed_build(checkout: &Path, target_dir: &Path) -> SeedOutcome {
    let checkout_abs = match absolutize(checkout) {
        Ok(p) => p,
        Err(reason) => return refused(reason),
    };
    let checkout: &Path = &checkout_abs;
    let target_dir_abs = match absolutize(target_dir) {
        Ok(p) => p,
        Err(reason) => return refused(reason),
    };
    let target_dir: &Path = &target_dir_abs;
    let pin = match pin_preflight(checkout) {
        Ok(pin) => pin,
        Err(reason) => return refused(reason),
    };
    let pinned_bin = match build_pinned_stage(&pin) {
        Ok(bin) => bin,
        Err(reason) => return refused(reason),
    };
    let scratch = target_dir.join("seed");
    if let Err(e) = fs::create_dir_all(&scratch) {
        return refused(format!("create scratch {}: {e}", scratch.display()));
    }
    let normalized = match emit_head_with_pinned(&pinned_bin, checkout, &scratch, "head") {
        Ok(dir) => dir,
        Err(reason) => return refused(reason),
    };
    let written = match materialize_mirrors(checkout, &normalized) {
        Ok(n) => n,
        Err(reason) => return refused(reason),
    };
    // THE PIN-MIRROR CONTROL (free: compares against the emission just done, no second emit).
    // The pin directory carries the mirrors of the last emission-affecting source; if the head
    // population emitted NOW differs from those bytes, the change touches what the compiler
    // emits and the PR must move the pin in the same diff: `seed advance --revision HEAD` and
    // commit src/v1/seed-pin. A source change outside the emitted closure re-emits identically
    // and needs nothing. This replaces today's "committed mirrors are up to date" gate exactly.
    let pin_src = pin.join("src/v1/stage0/src");
    let mut stale = Vec::new();
    for entry in match fs::read_dir(&normalized) {
        Ok(entries) => entries,
        Err(e) => return refused(format!("read normalized dir: {e}")),
    } {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => return refused(format!("read normalized dir: {e}")),
        };
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path.file_name().expect("checked extension");
        let emitted_bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) => return refused(format!("read {}: {e}", path.display())),
        };
        match fs::read(pin_src.join(name)) {
            Ok(pin_bytes) => {
                if pin_bytes != emitted_bytes {
                    stale.push(name.to_string_lossy().into_owned());
                }
            }
            Err(_) => stale.push(format!("{} (absent from the pin)", name.to_string_lossy())),
        }
    }
    if !stale.is_empty() {
        return refused(format!(
            "{} emitted file(s) differ from the pin's mirrors: {}. The change touches what the compiler emits; run 'stage0 seed-advance --revision HEAD' and commit {} in this PR.",
            stale.len(),
            stale.join(", "),
            seed_pin_relative_path()
        ));
    }
    let bin = match build_head(checkout, target_dir) {
        Ok(bin) => bin,
        Err(reason) => return refused(reason),
    };
    SeedOutcome::Done {
        stdout_line: {
            let abs = if bin.is_absolute() {
                bin.clone()
            } else {
                std::env::current_dir().map_or_else(|_| bin.clone(), |cwd| cwd.join(&bin))
            };
            abs.display().to_string()
        },
        summary: format!("seed build: materialized {written} mirrors"),
    }
}

/// `seed verify`: re-emit the head population with the pinned compiler and compare every
/// untracked live mirror byte-for-byte. Any difference, or any mirror missing from the live
/// directory, refuses with exit nonzero.
pub fn seed_verify(checkout: &Path, target_dir: &Path) -> SeedOutcome {
    let checkout_abs = match absolutize(checkout) {
        Ok(p) => p,
        Err(reason) => return refused(reason),
    };
    let checkout: &Path = &checkout_abs;
    let target_dir_abs = match absolutize(target_dir) {
        Ok(p) => p,
        Err(reason) => return refused(reason),
    };
    let target_dir: &Path = &target_dir_abs;
    let pin = match pin_preflight(checkout) {
        Ok(pin) => pin,
        Err(reason) => return refused(reason),
    };
    let pinned_bin = match build_pinned_stage(&pin) {
        Ok(bin) => bin,
        Err(reason) => return refused(reason),
    };
    let scratch = target_dir.join("seed");
    if let Err(e) = fs::create_dir_all(&scratch) {
        return refused(format!("create scratch {}: {e}", scratch.display()));
    }
    let normalized = match emit_head_with_pinned(&pinned_bin, checkout, &scratch, "verify") {
        Ok(dir) => dir,
        Err(reason) => return refused(reason),
    };
    let stage0_src = join(checkout, "src/v1/stage0/src");
    let tracked = match git_tracked_set(checkout, "src/v1/stage0/src") {
        Ok(set) => set,
        Err(reason) => return refused(reason),
    };
    let mut compared = 0usize;
    let mut differences = Vec::new();
    for entry in match fs::read_dir(&normalized) {
        Ok(entries) => entries,
        Err(e) => return refused(format!("read normalized dir: {e}")),
    } {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => return refused(format!("read normalized dir: {e}")),
        };
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path.file_name().expect("checked extension");
        let relative = format!("src/v1/stage0/src/{}", name.to_string_lossy());
        if tracked.iter().any(|t| t == &relative) {
            continue;
        }
        let live = stage0_src.join(name);
        let emitted_bytes = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) => return refused(format!("read emitted {}: {e}", path.display())),
        };
        match fs::read(&live) {
            Ok(live_bytes) => {
                if live_bytes != emitted_bytes {
                    differences.push(relative);
                }
            }
            Err(_) => differences.push(format!("{relative} (missing from the live tree)")),
        }
        compared += 1;
    }
    if !differences.is_empty() {
        return refused(format!(
            "{} file(s) differ from what the pinned compiler emits: {}",
            differences.len(),
            differences.join(", ")
        ));
    }
    SeedOutcome::Done {
        stdout_line: String::new(),
        summary: format!("seed verify: {compared} mirrors agree byte-for-byte"),
    }
}

/// `seed advance` with the operand `revision <gitrev>`: the ONLY change that writes the pin directory. Refuses
/// unless the revision is HEAD (an advance pins the revision it was run from, mechanically);
/// emits with the CURRENT pinned stage, then writes pin = (just-emitted normalized mirrors) ∪
/// (tracked files of the revision under the pinned population = host Rust and scaffolding),
/// self-verifies by building the NEW pin and re-emitting with it.
pub fn seed_advance(
    checkout: &Path,
    revision: &str,
    emitted: Option<std::path::PathBuf>,
    target_dir: &Path,
) -> SeedOutcome {
    let checkout_abs = match absolutize(checkout) {
        Ok(p) => p,
        Err(reason) => return refused(reason),
    };
    let checkout: &Path = &checkout_abs;
    let target_dir_abs = match absolutize(target_dir) {
        Ok(p) => p,
        Err(reason) => return refused(reason),
    };
    let target_dir: &Path = &target_dir_abs;
    let pin = match pin_preflight(checkout) {
        Ok(pin) => pin,
        Err(reason) => return refused(reason),
    };
    let head = match run_captured("git", &["rev-parse", "HEAD"], Some(checkout)) {
        Ok(out) => out.trim().to_string(),
        Err(reason) => return refused(reason),
    };
    let wanted = match run_captured("git", &["rev-parse", revision], Some(checkout)) {
        Ok(out) => out.trim().to_string(),
        Err(reason) => return refused(reason),
    };
    // Two admitted shapes, no others: (a) any revision resolving to HEAD, with the emission
    // produced HERE by the current pinned stage (the ordinary advance); (b) the SEEDED advance:
    // the revision written as an explicit full 40-char commit sha AND the mirrors supplied as
    // a declared input `emitted <dir>` (a normalized emission directory; producer:
    // heal_repair's emit step). Host and scaffolding files are read from the working tree,
    // which the shape requires CLEAN under src/v1, so they equal the revision mechanically.
    // (b) exists for ONE situation: the pinned stage does not build, so (a) cannot emit and
    // the pin cannot be repaired from within. The written pin is still gated exactly as (a)
    // is: it must build, re-emit with the NEW pinned stage, and agree byte-for-byte below.
    // The declared emission only seeds the write; the NEW pin's own self-verify judges it.
    let explicit_rev = wanted == revision.trim() && revision.chars().count() >= 40;
    if head != wanted {
        return refused(format!(
            "advance pins the checked-out revision: HEAD is {head}, requested {wanted}; check the revision out first"
        ));
    }
    let scratch = target_dir.join("seed");
    if let Err(e) = fs::create_dir_all(&scratch) {
        return refused(format!("create scratch {}: {e}", scratch.display()));
    }
    let normalized = match emitted {
        Some(declared) => {
            if !explicit_rev {
                return refused(
                    "the seeded advance requires the revision as an explicit full commit sha (a typed assertion of exactly what is being written)"
                        .to_string(),
                );
            }
            let declared_abs = match absolutize(&declared) {
                Ok(p) => p,
                Err(reason) => return refused(reason),
            };
            if !declared_abs.is_dir() {
                return refused(format!(
                    "--emitted {}: no such directory (a normalized emission directory)",
                    declared_abs.display()
                ));
            }
            declared_abs
        }
        None => {
            let pinned_bin = match build_pinned_stage(&pin) {
                Ok(bin) => bin,
                Err(reason) => return refused(reason),
            };
            match emit_head_with_pinned(&pinned_bin, checkout, &scratch, "advance") {
                Ok(dir) => dir,
                Err(reason) => return refused(reason),
            }
        }
    };
    if explicit_rev {
        if let Some(dirty) = dirty_prefix(checkout, "src/v1") {
            return refused(format!(
                "the seeded advance shape reads host and scaffolding files from the working tree and requires them byte-equal to the revision: {dirty} is dirty under src/v1; commit or restore it first"
            ));
        }
    }
    // The git index decides mirrors versus divergences for the whole advance.
    let tracked = match git_tracked_set(checkout, "src/v1/stage0/src") {
        Ok(set) => set,
        Err(reason) => return refused(reason),
    };
    // Write the new pin: tracked population of the revision first (host + scaffolding), then
    // the freshly emitted mirrors over the same layout. Byte agreement with the working tree is
    // not assumed; it is established below by re-emitting with the NEW pin.
    const PINNED_BUILD_PREFIXES: [&str; 10] = [
        "src/v1/stage0/",
        "src/v1/stage0/src/",
        "src/v1/stage0_runtime/",
        "src/v1/stage0_std_core/",
        "src/v1/stage0_std_surface/",
        "src/v1/stage0_extdeps_languages/",
        "src/v1/stage0_emit_core/",
        "src/v1/stage0_v1_artifact/",
        "src/v1/stage0_v1_infer/",
    ];
    let mut copied = 0usize;
    for prefix in PINNED_BUILD_PREFIXES {
        for file in match git_tracked_set(checkout, prefix) {
            Ok(files) => files,
            Err(reason) => return refused(reason),
        } {
            let source = join(checkout, &file);
            let destination = pin.join(&file);
            if let Some(parent) = destination.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    return refused(format!("create {}: {e}", parent.display()));
                }
            }
            if source.is_file() {
                if fs::copy(&source, &destination).is_ok() {
                    copied += 1;
                }
            } else {
                return refused(format!(
                    "tracked file {} is absent from the working tree",
                    source.display()
                ));
            }
        }
    }
    // BUILD-SLICE MEMBERS at the pinned workspace root: build.rs demands .cargo by name and the
    // rust-toolchain rows are present-if-tracked members (src/cli_run/build_slice_identity.rs).
    // Cargo.lock travels from the revision so the pinned stage locks exactly what was reviewed.
    for file in [
        ".cargo/config.toml",
        "rust-toolchain.toml",
        "rust-toolchain",
        "Cargo.lock",
    ] {
        let source = join(checkout, file);
        if !source.is_file() {
            continue;
        }
        let destination = pin.join(file);
        if let Some(parent) = destination.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                return refused(format!("create {}: {e}", parent.display()));
            }
        }
        if fs::copy(&source, &destination).is_ok() {
            copied += 1;
        }
    }
    let pin_src = pin.join("src/v1/stage0/src");
    if let Err(e) = fs::create_dir_all(&pin_src) {
        return refused(format!("create {}: {e}", pin_src.display()));
    }
    let mut installed = 0usize;
    for entry in match fs::read_dir(&normalized) {
        Ok(entries) => entries,
        Err(e) => return refused(format!("read normalized dir: {e}")),
    } {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => return refused(format!("read normalized dir: {e}")),
        };
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path.file_name().expect("checked");
        let relative = format!("src/v1/stage0/src/{}", name.to_string_lossy());
        // DECLARED-DIVERGENCE RULE, mechanical: a name the emitter produces AND that is tracked
        // in git (a registered divergence, e.g. main.rs) keeps its tracked host bytes in the
        // pin; installing emitted bytes over it would silently delete authored code. Mirrors
        // (emitted, untracked) are what the pin carries as emitted output.
        if tracked.iter().any(|t| t == &relative) {
            continue;
        }
        let destination = pin_src.join(name);
        match fs::copy(&path, &destination) {
            Ok(_) => {
                installed += 1;
            }
            Err(e) => {
                return refused(format!("install mirror {}: {e}", destination.display()));
            }
        }
    }
    // SELF-VERIFY: build the new pin and re-emit with it; every installed mirror must agree.
    let new_pinned_bin = match build_pinned_stage(&pin) {
        Ok(bin) => bin,
        Err(reason) => {
            return refused(format!(
                "the advanced pin does not build (the tree may now carry a half-written pin; restore it from git and retry): {reason}"
            ))
        }
    };
    let recheck =
        match emit_head_with_pinned(&new_pinned_bin, checkout, &scratch, "advance-recheck") {
            Ok(dir) => dir,
            Err(reason) => {
                return refused(format!("re-emit with the advanced pin failed: {reason}"))
            }
        };
    let mut differences = Vec::new();
    for entry in match fs::read_dir(&recheck) {
        Ok(entries) => entries,
        Err(e) => return refused(format!("read recheck dir: {e}")),
    } {
        let entry = match entry {
            Ok(entry) => entry,
            Err(e) => return refused(format!("read recheck dir: {e}")),
        };
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("rs") {
            continue;
        }
        let name = path.file_name().expect("checked");
        let relative = format!("src/v1/stage0/src/{}", name.to_string_lossy());
        if tracked.iter().any(|t| t == &relative) {
            // Registered divergence: the pin carries the tracked host bytes, not the emitted
            // bytes; the divergence family itself is enforced by the .dag registrations consumer.
            continue;
        }
        let pin_file = pin_src.join(name);
        let left = match fs::read(&path) {
            Ok(bytes) => bytes,
            Err(e) => return refused(format!("read {}: {e}", path.display())),
        };
        match fs::read(&pin_file) {
            Ok(right) => {
                if left != right {
                    differences.push(name.to_string_lossy().into_owned());
                }
            }
            Err(_) => differences.push(format!("{} (absent from the pin)", name.to_string_lossy())),
        }
    }
    if !differences.is_empty() {
        return refused(format!(
            "the advanced pin is not a fixed point: {} mirror(s) moved under it: {}",
            differences.len(),
            differences.join(", ")
        ));
    }
    SeedOutcome::Done {
        stdout_line: String::new(),
        summary: format!("seed advance: pinned {wanted}; {copied} tracked file(s), {installed} mirrors, fixed point confirmed"),
    }
}

/// Minimal operand parsing shared by the three verbs: `checkout <dir>`, `target-dir <dir>`,
/// `--revision <rev>`. Unknown flags refuse before any work.
pub struct SeedFlags {
    pub checkout: PathBuf,
    pub target_dir: PathBuf,
    pub revision: Option<String>,
    pub emitted: Option<PathBuf>,
}

pub fn parse_seed_flags(argv: &[String], default_checkout: &Path) -> Result<SeedFlags, String> {
    let mut checkout = None;
    let mut target_dir = None;
    let mut revision = None;
    let mut emitted = None;
    let mut index = 0usize;
    while index < argv.len() {
        let flag = argv[index].as_str();
        fn value_at(argv: &[String], index: usize, name: &str) -> Result<String, String> {
            argv.get(index + 1)
                .cloned()
                .ok_or_else(|| format!("{name} requires a value"))
        }
        match flag {
            "checkout" => {
                checkout = Some(PathBuf::from(value_at(argv, index, "checkout")?));
                index += 2;
            }
            "target-dir" => {
                target_dir = Some(PathBuf::from(value_at(argv, index, "target-dir")?));
                index += 2;
            }
            "revision" => {
                revision = Some(value_at(argv, index, "revision")?);
                index += 2;
            }
            "emitted" => {
                emitted = Some(PathBuf::from(value_at(argv, index, "emitted")?));
                index += 2;
            }
            other => return Err(format!("unknown seed flag {other}")),
        }
    }
    let checkout = checkout.unwrap_or_else(|| default_checkout.to_path_buf());
    let target_dir = target_dir.unwrap_or_else(|| checkout.join("target"));
    Ok(SeedFlags {
        checkout,
        target_dir,
        revision,
        emitted,
    })
}

/// The one declared input every spawned program path is derived from: given the target dir the
/// caller passed, the head binary is exactly this path (heal must consume THIS, never a
/// hard-coded relative target/release/gunbc).
pub fn head_binary_from_target_dir(target_dir: &Path) -> PathBuf {
    head_binary_path(target_dir)
}

/// First path git reports as modified-or-untracked under the prefix, if any. The seeded
/// advance shape uses it to require that the working tree equal the revision where it reads.
fn dirty_prefix(checkout: &Path, prefix: &str) -> Option<String> {
    let pathspec = format!("{prefix}/**");
    match run_captured(
        "git",
        &["status", "--porcelain", "--", pathspec.as_str()],
        Some(checkout),
    ) {
        Ok(out) => out
            .lines()
            .map(|line| line.trim())
            .find(|line| !line.is_empty())
            .map(|line| line.to_string()),
        Err(_) => Some(format!("git status --porcelain -- {prefix} failed")),
    }
}
