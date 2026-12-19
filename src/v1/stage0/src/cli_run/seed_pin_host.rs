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
    // INTEGRITY -- the first of the three checks, kept separate from generation (the candidate
    // fixed point, judged by seed verify / seed advance) and from promotion (the behaviour
    // claims). The pin's bytes are re-hashed against the identity manifest advance wrote beside
    // them. No git revision is named anywhere in this check: the pin is judged by its own
    // identity, never against the head.
    verify_pin_identity(&pin)?;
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
    // THE HANDOFF PASSES THE OUTPUT ROOT ONCE. The producer writes sources under <root>/src
    // and declares them in <root>/generated.txt; THE ROSTER IS THE CONSUMPTION CONTRACT: an
    // absent roster, an empty roster, a declared file that is not on disk, or an on-disk
    // source the roster does not declare all refuse here. A directory scan alone can select
    // zero files from a handoff that half-wrote; that shape is now impossible.
    run_inherited(
        &pinned_bin.display().to_string(),
        &["stage0", "emit-generated", &raw.display().to_string()],
        Some(checkout),
    )?;
    let emitted_dir = raw.join("src");
    let roster_path = raw.join("generated.txt");
    let roster_raw = fs::read_to_string(&roster_path)
        .map_err(|e| format!("read emitted roster {}: {e}", roster_path.display()))?;
    let roster: Vec<String> = roster_raw
        .lines()
        .map(|line| line.trim().to_string())
        .filter(|line| !line.is_empty())
        .collect();
    if roster.is_empty() {
        return Err(format!(
            "the emission produced an empty roster {}",
            roster_path.display()
        ));
    }
    let mut names = Vec::new();
    for name in &roster {
        let path = emitted_dir.join(name);
        if !path.is_file() {
            return Err(format!(
                "roster {} declares {name} but {} is absent",
                roster_path.display(),
                path.display()
            ));
        }
        names.push(path);
    }
    let declared: std::collections::BTreeSet<&str> = roster.iter().map(String::as_str).collect();
    for entry in fs::read_dir(&emitted_dir)
        .map_err(|e| format!("read emitted dir {}: {e}", emitted_dir.display()))?
    {
        let entry = entry.map_err(|e| format!("read emitted dir: {e}"))?;
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) == Some("rs") {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if !declared.contains(name) {
                return Err(format!(
                    "{} holds {name}, which the emitted roster {} does not declare",
                    emitted_dir.display(),
                    roster_path.display()
                ));
            }
        }
    }
    fs::create_dir_all(&normalized).map_err(|e| format!("create {}: {e}", normalized.display()))?;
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
    // THE PIN IS NOT JUDGED AGAINST THE HEAD HERE. Integrity (the pin's bytes against its own
    // identity manifest) was established by pin_preflight; whether the head's emission AGREES
    // with the pin is the ADVANCE question, asked only when a bootstrap requirement changes
    // (gunbc.plans.seed_bootstrap_pin). An ordinary PR never repins: it emits with the pinned
    // stage, materializes its own mirrors, and builds its own head.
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
    // THE CANDIDATE IS STAGED AND VERIFIED BEFORE THE LIVE PIN IS EVER TOUCHED. Everything
    // lands in a scratch candidate first: the tracked host and scaffolding, the pin-root
    // members, the emitted mirrors, the pinned driver, and the pin's own identity manifest.
    // The candidate must BUILD, RE-EMIT, and AGREE with itself before publication; every
    // refusal below leaves the live pin byte-identical to the previous one, so a failed copy,
    // a bad roster, a build that does not start, or an interrupted publication can never leave
    // the repository without a usable pin.
    let candidate = scratch.join("advance-candidate");
    if candidate.exists() {
        if let Err(e) = fs::remove_dir_all(&candidate) {
            return refused(format!(
                "clear stale candidate {}: {e}",
                candidate.display()
            ));
        }
    }
    if let Err(e) = fs::create_dir_all(&candidate) {
        return refused(format!("create candidate {}: {e}", candidate.display()));
    }
    const PINNED_BUILD_PREFIXES: [&str; 8] = [
        "src/v1/stage0/",
        "src/v1/stage0_runtime/",
        "src/v1/stage0_std_core/",
        "src/v1/stage0_std_surface/",
        "src/v1/stage0_extdeps_languages/",
        "src/v1/stage0_emit_core/",
        "src/v1/stage0_v1_artifact/",
        "src/v1/stage0_v1_infer/",
    ];
    // THE PIN CARRIES NO HAND-MAINTAINED main.rs ANY MORE. The pinned binary is the driver
    // staged below; it implements no dispatch trait, so a generated-dispatch trait change in
    // the head can no longer strand a frozen copy of the host main. The head's main.rs stays
    // with the head.
    const PIN_EXCLUDED_TRACKED: [&str; 1] = ["src/v1/stage0/src/main.rs"];
    let mut copied = 0usize;
    for prefix in PINNED_BUILD_PREFIXES {
        for file in match git_tracked_set(checkout, prefix) {
            Ok(files) => files,
            Err(reason) => return refused(reason),
        } {
            if PIN_EXCLUDED_TRACKED
                .iter()
                .any(|excluded| *excluded == file.as_str())
            {
                continue;
            }
            let source = join(checkout, &file);
            let destination = candidate.join(&file);
            if let Some(parent) = destination.parent() {
                if let Err(e) = fs::create_dir_all(parent) {
                    return refused(format!("create {}: {e}", parent.display()));
                }
            }
            if !source.is_file() {
                return refused(format!(
                    "tracked file {} is absent from the working tree",
                    source.display()
                ));
            }
            match fs::copy(&source, &destination) {
                Ok(_) => copied += 1,
                Err(e) => {
                    return refused(format!("stage tracked {}: {e}", destination.display()));
                }
            }
        }
    }
    // BUILD-SLICE MEMBERS at the pinned workspace root: build.rs demands .cargo by name and the
    // rust-toolchain rows are present-if-tracked members (src/cli_run/build_slice_identity.rs).
    // Cargo.lock travels from the revision so the pinned stage locks exactly what was reviewed.
    // A copy that fails is a refusal, never a skipped file.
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
        let destination = candidate.join(file);
        if let Some(parent) = destination.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                return refused(format!("create {}: {e}", parent.display()));
            }
        }
        match fs::copy(&source, &destination) {
            Ok(_) => copied += 1,
            Err(e) => return refused(format!("stage member {}: {e}", destination.display())),
        }
    }
    // THE TRACKED PIN-ROOT SCAFFOLDING (workspace manifest, lock, toolchain rows) travels
    // verbatim, minus anything build-generated, the identity manifest slot, and the excluded
    // head main. advance derives the emitted population; it does not derive this scaffolding,
    // so the candidate carries the tracked bytes.
    for file in match git_tracked_set(checkout, "src/v1/seed-pin/") {
        Ok(files) => files,
        Err(reason) => return refused(reason),
    } {
        let relative = match file.strip_prefix("src/v1/seed-pin/") {
            Some(rest) => rest,
            None => continue,
        };
        // The pin's own stage0 SOURCE POPULATION never travels into the candidate: host
        // files come from the revision (step one) and mirrors come from THIS run's
        // normalized emission (installed below). Anything of the pin's left under
        // stage0/src would silently overwrite a fresh file with a stale frozen copy.
        if relative.starts_with("target/")
            || relative == "PIN_IDENTITY.txt"
            || relative.starts_with("src/v1/stage0/src/")
        {
            continue;
        }
        let source = join(checkout, &file);
        if !source.is_file() {
            continue;
        }
        let destination = candidate.join(relative);
        if let Some(parent) = destination.parent() {
            if let Err(e) = fs::create_dir_all(parent) {
                return refused(format!("create {}: {e}", parent.display()));
            }
        }
        match fs::copy(&source, &destination) {
            Ok(_) => copied += 1,
            Err(e) => {
                return refused(format!("stage scaffold {}: {e}", destination.display()));
            }
        }
    }
    // THE CANDIDATE MANIFEST LOSES THE HEAD-ONLY BIN (its main.rs is excluded) AND GAINS THE
    // PINNED DRIVER as the bin the pinned build produces. The driver text is this file's
    // constant: one authority, and no hand-maintained frozen host to drift.
    let candidate_manifest = candidate.join("src/v1/stage0/Cargo.toml");
    let manifest = match fs::read_to_string(&candidate_manifest) {
        Ok(text) => text,
        Err(e) => {
            return refused(format!(
                "read candidate manifest {}: {e}",
                candidate_manifest.display()
            ))
        }
    };
    let manifest = match rewrite_pinned_bin_section(&manifest) {
        Ok(text) => text,
        Err(reason) => return refused(format!("candidate manifest: {reason}")),
    };
    if let Err(e) = fs::write(&candidate_manifest, manifest) {
        return refused(format!(
            "write candidate manifest {}: {e}",
            candidate_manifest.display()
        ));
    }
    let candidate_driver = candidate.join("src/v1/stage0/src/seed_driver.rs");
    if let Err(e) = fs::write(&candidate_driver, SEED_DRIVER_SOURCE) {
        return refused(format!(
            "write pinned driver {}: {e}",
            candidate_driver.display()
        ));
    }
    let candidate_src = candidate.join("src/v1/stage0/src");
    if let Err(e) = fs::create_dir_all(&candidate_src) {
        return refused(format!("create {}: {e}", candidate_src.display()));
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
        // in git (a registered divergence) keeps its tracked host bytes in the pin; installing
        // emitted bytes over it would silently delete authored code. Mirrors (emitted,
        // untracked) are what the pin carries as emitted output.
        if tracked.iter().any(|t| t == &relative) {
            continue;
        }
        let destination = candidate_src.join(name);
        match fs::copy(&path, &destination) {
            Ok(_) => {
                installed += 1;
            }
            Err(e) => {
                return refused(format!("stage mirror {}: {e}", destination.display()));
            }
        }
    }
    // THE PIN'S OWN IDENTITY MANIFEST, written into the candidate (never into a live pin by
    // hand): every candidate file hashed, beside the candidate. Integrity checks re-hash
    // against THIS, with no reference to any git revision.
    if let Err(reason) = write_pin_identity(&candidate) {
        return refused(format!("stage identity manifest: {reason}"));
    }
    // SELF-VERIFY THE CANDIDATE: build it, re-emit with it, and every staged mirror must
    // agree byte-for-byte. The live pin is still untouched at this point.
    let new_pinned_bin = match build_pinned_stage(&candidate) {
        Ok(bin) => bin,
        Err(reason) => {
            return refused(format!(
                "the advanced pin does not build (the live pin is untouched; the candidate at {} is discarded): {reason}",
                candidate.display()
            ))
        }
    };
    let recheck = match emit_head_with_pinned(
        &new_pinned_bin,
        checkout,
        &scratch,
        "advance-recheck",
    ) {
        Ok(dir) => dir,
        Err(reason) => {
            let diagnosis = if reason.contains("Stage0EmittedEdgesNotCovered") {
                " | diagnosis: the compiled emitter generations disagree on the emitted population (the pinned or staged emit predates edge declarations the candidate compiles; #18134-class drift). The designed route for this situation is the seeded advance: revision as an explicit full commit sha plus --emitted <normalized directory> from the revision-generation emit (producer: heal_repair's emit step); the candidate's self-verify judges it exactly as here."
                        .to_string()
            } else {
                String::new()
            };
            return refused(format!(
                    "re-emit with the advanced pin failed (the live pin is untouched): {reason}{diagnosis}"
                ));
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
        let pin_file = candidate_src.join(name);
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
            Err(_) => differences.push(format!(
                "{} (absent from the candidate)",
                name.to_string_lossy()
            )),
        }
    }
    if !differences.is_empty() {
        return refused(format!(
            "the advanced pin is not a fixed point: {} mirror(s) moved under it: {} (the live pin is untouched)",
            differences.len(),
            differences.join(", ")
        ));
    }
    // PROMOTION, the third check, executed HERE (CI executes no claims; byte agreement alone
    // would otherwise be the only gate). Two behaviour checks on the CANDIDATE, each refused
    // means the live pin is untouched; see promotion_gate.
    if let Err(reason) = promotion_gate(&candidate, checkout, &scratch, &head) {
        return refused(format!(
            "promotion refused (the live pin is untouched): {reason}"
        ));
    }
    // PUBLISH: two renames on one filesystem, with the previous pin kept under a backup name
    // until the new one is in place, and a recovery step that restores a backup left behind by
    // an interrupted publication. The previous pin stays usable through every failure shape.
    if let Err(reason) = publish_candidate(&candidate, &pin) {
        return refused(reason);
    }
    SeedOutcome::Done {
        stdout_line: String::new(),
        summary: format!("seed advance: pinned {wanted}; {copied} tracked file(s), {installed} mirrors, fixed point confirmed, previous pin never rewritten before verification"),
    }
}

/// THE PINNED DRIVER, THE ONE SOURCE THE PINNED BINARY COMPILES BESIDE THE LIBRARY. It is
/// written by advance from THIS constant -- there is no hand-maintained frozen host, and the
/// driver implements no dispatch trait, so generated-dispatch trait changes cannot strand it.
const SEED_DRIVER_SOURCE: &str = r#"// Generated by the seed advance from seed_pin_host::SEED_DRIVER_SOURCE -- do not hand-edit.
// The pinned stage's only binary: it reaches the seed pipeline through the crate's public
// host entry and refuses everything else. It implements no dispatch trait on purpose.
fn main() -> std::process::ExitCode {
    let argv: Vec<String> = std::env::args().skip(1).collect();
    v1_compiler::cli_run::seed_pin_host::seed_driver_main(&argv)
}
"#;

/// THE DRIVER'S DISPATCH, INSIDE THE LIBRARY (so the driver stays three lines and the pinned
/// binary carries no CLI surface of its own). Only the seed pipeline is admitted.
pub fn seed_driver_main(argv: &[String]) -> std::process::ExitCode {
    let refused_line = |what: &str| {
        eprintln!(
            "pinned stage driver refuses {}: only stage0 emit-generated / normalize-rust / seed-build / seed-verify / seed-advance",
            what
        );
    };
    let outcome: SeedOutcome = match argv.first().map(String::as_str) {
        Some("stage0") => match argv.get(1).map(String::as_str) {
            Some("emit-generated") => match argv.get(2) {
                Some(dir) => match crate::cli_run::run_emit_generated(Path::new(dir)) {
                    Ok(count) => SeedOutcome::Done {
                        stdout_line: String::new(),
                        summary: format!("emit-generated wrote {count} file(s)"),
                    },
                    Err(reason) => SeedOutcome::Refused(reason),
                },
                None => {
                    refused_line("emit-generated without an output root");
                    return std::process::ExitCode::FAILURE;
                }
            },
            Some("normalize-rust") => match (argv.get(2), argv.get(3)) {
                (Some(input), Some(output)) => {
                    match crate::cli_run::run_normalize_rust(Path::new(input), Path::new(output)) {
                        Ok(()) => SeedOutcome::Done {
                            stdout_line: String::new(),
                            summary: String::new(),
                        },
                        Err(reason) => SeedOutcome::Refused(reason),
                    }
                }
                _ => {
                    refused_line("normalize-rust without input and output");
                    return std::process::ExitCode::FAILURE;
                }
            },
            Some("seed-build") => match parse_seed_flags(&argv[2..], Path::new(".")) {
                Ok(flags) => seed_build(&flags.checkout, &flags.target_dir),
                Err(reason) => SeedOutcome::Refused(reason),
            },
            Some("seed-verify") => match parse_seed_flags(&argv[2..], Path::new(".")) {
                Ok(flags) => seed_verify(&flags.checkout, &flags.target_dir),
                Err(reason) => SeedOutcome::Refused(reason),
            },
            Some("seed-advance") => match parse_seed_flags(&argv[2..], Path::new(".")) {
                Ok(flags) => match flags.revision {
                    Some(revision) => seed_advance(
                        &flags.checkout,
                        &revision,
                        flags.emitted.as_ref().map(|p| p.to_path_buf()),
                        &flags.target_dir,
                    ),
                    None => {
                        refused_line("seed-advance without revision");
                        return std::process::ExitCode::FAILURE;
                    }
                },
                Err(reason) => SeedOutcome::Refused(reason),
            },
            other => {
                refused_line(other.unwrap_or("(no verb)"));
                return std::process::ExitCode::FAILURE;
            }
        },
        _ => {
            refused_line(argv.first().map(String::as_str).unwrap_or("(no arguments)"));
            return std::process::ExitCode::FAILURE;
        }
    };
    match outcome.report() {
        Ok(code) => code,
        Err(code) => code,
    }
}

/// THE CANDIDATE MANIFEST REWRITE: drop every `[[bin]]` named `gunbc` (the head-only bin whose
/// main.rs is excluded from the pin) OR `gunbc-pinned` (a stale pinned-driver block can arrive
/// with the pin's own manifest -- the old design built it from a carried main.rs), then append
/// the canonical pinned driver bin exactly once, gated on `pinned_stage`. One authority: the
/// driver path `src/seed_driver.rs` and its source text are this file's constants, so no
/// manifest -- head or pin -- can decide what the pinned binary is.
fn rewrite_pinned_bin_section(manifest: &str) -> Result<String, String> {
    let lines: Vec<&str> = manifest.lines().collect();
    // Block boundaries: a table opens at a line starting with "[[" and runs to the next one.
    let mut starts: Vec<usize> = Vec::new();
    for (index, line) in lines.iter().enumerate() {
        if line.trim_start().starts_with("[[") || line.trim_start().starts_with('[') {
            starts.push(index);
        }
    }
    let mut drop: Vec<(usize, usize)> = Vec::new();
    for window in starts.windows(2) {
        let (from, to) = (window[0], window[1]);
        let body: String = lines[from..to].join("\n");
        if body.starts_with("[[bin]]") {
            let name_is = |wanted: &str| -> bool {
                lines[from..to].iter().any(|line| {
                    let trimmed = line.trim();
                    trimmed == format!("name = \"{wanted}\"")
                        || trimmed == format!("name = '{wanted}'")
                })
            };
            if name_is("gunbc") || name_is("gunbc-pinned") {
                drop.push((from, to));
            }
        }
    }
    // Trailing table (no following start).
    if let Some(&last) = starts.last() {
        let body: String = lines[last..].join("\n");
        if body.starts_with("[[bin]]")
            && lines[last..].iter().any(|line| {
                let trimmed = line.trim();
                trimmed == "name = \"gunbc\""
                    || trimmed == "name = 'gunbc'"
                    || trimmed == "name = \"gunbc-pinned\""
                    || trimmed == "name = 'gunbc-pinned'"
            })
        {
            drop.push((last, lines.len()));
        }
    }
    // Rebuild without the dropped tables.
    let mut kept: Vec<&str> = Vec::new();
    let dropped: std::collections::BTreeSet<usize> =
        drop.iter().flat_map(|(from, to)| *from..*to).collect();
    for (i, line) in lines.iter().enumerate() {
        if !dropped.contains(&i) {
            kept.push(line);
        }
    }
    let mut text = kept.join("\n");
    if manifest.ends_with('\n') && !text.ends_with('\n') {
        text.push('\n');
    }
    text.push_str("\n[[bin]]\nname = \"gunbc-pinned\"\npath = \"src/seed_driver.rs\"\nrequired-features = [\"pinned_stage\"]\n");
    Ok(text)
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

/// PIN IDENTITY: a manifest of `sha256:<hex>\t<relative path>` rows beside the pin, written by
/// advance over the complete candidate (excluding the build target dir and the manifest
/// itself). INTEGRITY IS JUDGED BY THIS, not by any git revision and not by the head.
fn pin_identity_file_name() -> &'static str {
    "PIN_IDENTITY.txt"
}

fn walk_pin_files(dir: &Path) -> Result<Vec<(String, Vec<u8>)>, String> {
    let mut out = Vec::new();
    let mut stack = vec![(dir.to_path_buf(), String::new())];
    while let Some((path, prefix)) = stack.pop() {
        for entry in fs::read_dir(&path).map_err(|e| format!("read {}: {e}", path.display()))? {
            let entry = entry.map_err(|e| format!("read {}: {e}", path.display()))?;
            let file = entry.path();
            let name = entry.file_name().to_string_lossy().into_owned();
            let relative = if prefix.is_empty() {
                name.clone()
            } else {
                format!("{prefix}/{name}")
            };
            if file.is_dir() {
                if prefix.is_empty() && name == "target" {
                    continue;
                }
                stack.push((file, relative));
            } else if !(prefix.is_empty() && name == pin_identity_file_name()) {
                let bytes = fs::read(&file).map_err(|e| format!("read {}: {e}", file.display()))?;
                out.push((relative, bytes));
            }
        }
    }
    out.sort_by(|left, right| left.0.cmp(&right.0));
    Ok(out)
}

fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::Digest;
    let mut digest = sha2::Sha256::new();
    digest.update(bytes);
    format!("{:x}", digest.finalize())
}

fn write_pin_identity(dir: &Path) -> Result<(), String> {
    let rows = walk_pin_files(dir)?;
    if rows.is_empty() {
        return Err(format!(
            "candidate {} holds no files to hash",
            dir.display()
        ));
    }
    let mut body = String::new();
    for (relative, bytes) in &rows {
        body.push_str(&format!("sha256:{}\t{relative}\n", sha256_hex(bytes)));
    }
    fs::write(dir.join(pin_identity_file_name()), body).map_err(|e| {
        format!(
            "write {}: {e}",
            dir.join(pin_identity_file_name()).display()
        )
    })
}

/// The ONLY pin admitted without an identity manifest: the single pre-manifest generation of
/// `src/v1/seed-pin`, named by its committed git tree hash (read with
/// `git rev-parse HEAD:src/v1/seed-pin`). Admitted iff the committed tree equals this constant
/// AND the pin is git-clean in this checkout. This is the bounded legacy arm of
/// `verify_pin_identity`: it admits one known generation, not a fallback path. It retires --
/// becomes unreachable and should be deleted -- once the first manifest-writing `seed advance`
/// output is merged; after that every live pin carries PIN_IDENTITY.txt.
// Named generation refreshed 2026-12-19: the branch's own earlier seeded advances (e.g.
// 991f84bfb83, 2026-12-16) moved the pin past cde5b8067129 before this manifest mechanism
// existed, so the constant names the live pre-manifest generation at this head. Retires when
// the first manifest-writing `seed advance` output merges (then every live pin carries
// PIN_IDENTITY.txt and this branch is unreachable).
const LEGACY_PREMANIFEST_PIN_TREE: &str = "ccbe3d7cb9c37c2d62801011d477ee3b5027b16b";

fn legacy_premanifest_pin_admitted(pin: &Path) -> bool {
    let toplevel = match run_captured("git", &["rev-parse", "--show-toplevel"], Some(pin)) {
        Ok(text) => Path::new(text.trim()).to_path_buf(),
        Err(_) => return false,
    };
    let relative = match pin.strip_prefix(&toplevel) {
        Ok(relative) => relative.display().to_string(),
        Err(_) => return false,
    };
    let committed = match run_captured(
        "git",
        &["rev-parse", &format!("HEAD:{relative}")],
        Some(&toplevel),
    ) {
        Ok(text) => text.trim().to_string(),
        Err(_) => return false,
    };
    if committed != LEGACY_PREMANIFEST_PIN_TREE {
        return false;
    }
    match run_captured(
        "git",
        &["status", "--porcelain", "--", &relative],
        Some(&toplevel),
    ) {
        Ok(text) => text.trim().is_empty(),
        Err(_) => false,
    }
}

fn verify_pin_identity(pin: &Path) -> Result<(), String> {
    let manifest = pin.join(pin_identity_file_name());
    let text = match fs::read_to_string(&manifest) {
        Ok(text) => text,
        Err(e) => {
            // ONE BOUNDED LEGACY ADMIT (operator review round 2, gunbc.plans.seed_bootstrap_pin).
            // The manifest is the only permanent admission path. The single pre-manifest
            // generation of this pin predates it, so exactly that one pin may be admitted
            // without a manifest, and only by the fact that IS its identity: its COMMITTED git
            // tree hash must equal LEGACY_PREMANIFEST_PIN_TREE and the pin must be git-clean in
            // this checkout. Any other manifest-less pin refuses with the message below.
            // DELETE THIS ARM once the first manifest-writing 'seed advance' output is merged:
            // after that every live pin carries a manifest and this branch is unreachable.
            if legacy_premanifest_pin_admitted(pin) {
                return Ok(());
            }
            return Err(format!(
                "pin {} carries no readable identity manifest {}: {e}; only 'seed advance' writes it (never reconstruct it by hand)",
                pin.display(),
                manifest.display()
            ));
        }
    };
    let mut listed: std::collections::BTreeMap<String, String> = std::collections::BTreeMap::new();
    for line in text.lines() {
        let line = line.trim_end();
        if line.is_empty() {
            continue;
        }
        let mut parts = line.splitn(2, '\t');
        let (hash, name) = match (parts.next(), parts.next()) {
            (Some(hash), Some(name)) => (hash, name),
            _ => {
                return Err(format!(
                "pin identity manifest {}: malformed row {line:?} (want sha256:<hex> TAB <path>)",
                manifest.display()
            ))
            }
        };
        if !hash.starts_with("sha256:") {
            return Err(format!(
                "pin identity manifest {}: row for {name} is not sha256-family",
                manifest.display()
            ));
        }
        listed.insert(name.to_string(), hash.to_string());
    }
    for (name, want) in &listed {
        let path = pin.join(name);
        let bytes = fs::read(&path).map_err(|e| {
            format!(
                "pin file {} is listed in the identity manifest but unreadable: {e}",
                path.display()
            )
        })?;
        let have = format!("sha256:{}", sha256_hex(&bytes));
        if have != *want {
            return Err(format!(
                "pin integrity: {} is {have}, the identity manifest says {want}",
                path.display()
            ));
        }
    }
    for (name, bytes) in walk_pin_files(pin)? {
        if !listed.contains_key(&name) {
            let _ = bytes;
            return Err(format!(
                "pin integrity: {} is on disk but absent from the identity manifest {}",
                pin.join(&name).display(),
                manifest.display()
            ));
        }
    }
    Ok(())
}

/// PROMOTION -- the candidate's BEHAVIOUR gate, run at advance time before publication.
/// Generation (the fixed point) judges bytes; promotion asks whether the candidate pin can
/// actually do its job. Two checks, both against a fresh clone of the revision being pinned,
/// with the clone's pin directory replaced by the candidate (exactly the published state):
///  1. BOOTSTRAP SMOKE: `sh -e scripts/seed-bootstrap.sh . target` runs end to end on the
///     clean clone -- integrity of the candidate manifest, pinned build from the candidate
///     (driver, not a frozen main), head emission through the driver, materialization, head
///     build. Any step failing refuses the advance.
///  2. HEAD BEHAVIOUR ON THE REAL v1 PATH: the head binary that bootstrap just built runs a
///     full-corpus `stage0 emit-generated` and its roster must be populated.
/// The clone is kept in scratch on failure (named by the refusal) and removed on success.
fn promotion_gate(
    candidate: &Path,
    checkout: &Path,
    scratch: &Path,
    head: &str,
) -> Result<(), String> {
    let clone = scratch.join("promotion-clone");
    if clone.exists() {
        fs::remove_dir_all(&clone)
            .map_err(|e| format!("clear stale promotion clone {}: {e}", clone.display()))?;
    }
    run_inherited(
        "git",
        &[
            "clone",
            "--no-hardlinks",
            &checkout.display().to_string(),
            &clone.display().to_string(),
        ],
        None,
    )
    .map_err(|e| format!("promotion clone of {}: {e}", checkout.display()))?;
    run_inherited("git", &["checkout", head], Some(&clone))
        .map_err(|e| format!("promotion clone checkout {head}: {e}"))?;
    let clone_pin = clone.join("src/v1/seed-pin");
    if clone_pin.exists() {
        fs::remove_dir_all(&clone_pin)
            .map_err(|e| format!("clear clone pin {}: {e}", clone_pin.display()))?;
    }
    copy_candidate_into(candidate, &clone_pin)?;
    // CHECK 1, bootstrap smoke. The one seed entry, exactly as CI's floor wrapper invokes it.
    run_inherited(
        "sh",
        &["-e", "scripts/seed-bootstrap.sh", ".", "target"],
        Some(&clone),
    )
    .map_err(|e| {
        format!(
            "bootstrap smoke failed in the promotion clone {} (kept for inspection): {e}",
            clone.display()
        )
    })?;
    // CHECK 2, head behaviour on the real v1 path, with the head binary that smoke just built.
    let head_bin = clone.join("target/release/gunbc");
    if !head_bin.is_file() {
        return Err(format!(
            "bootstrap smoke reported success but {} is absent (clone kept at {})",
            head_bin.display(),
            clone.display()
        ));
    }
    let promotion_emit = clone.join("target/promotion-emit");
    run_inherited(
        &head_bin.display().to_string(),
        &["stage0", "emit-generated", &promotion_emit.display().to_string()],
        Some(&clone),
    )
    .map_err(|e| {
        format!(
            "promotion emit-generated failed with the bootstrapped head binary (clone kept at {}): {e}",
            clone.display()
        )
    })?;
    let roster = fs::read_to_string(promotion_emit.join("generated.txt"))
        .map_err(|e| format!("read promotion roster: {e}"))?;
    if roster.lines().next().is_none() {
        return Err("promotion emit produced an empty roster".to_string());
    }
    let _ = fs::remove_dir_all(&clone);
    Ok(())
}

/// Copy a staged candidate into a destination directory, excluding its build target dir (the
/// candidate's own target dir holds the pinned stage the candidate just built; build outputs
/// are never published into a checkout's tree).
fn copy_candidate_into(candidate: &Path, destination: &Path) -> Result<(), String> {
    let mut stack = vec![(candidate.to_path_buf(), destination.to_path_buf())];
    while let Some((from_dir, to_dir)) = stack.pop() {
        for entry in
            fs::read_dir(&from_dir).map_err(|e| format!("read {}: {e}", from_dir.display()))?
        {
            let entry = entry.map_err(|e| format!("read {}: {e}", from_dir.display()))?;
            let name = entry.file_name();
            let from = entry.path();
            let to = to_dir.join(&name);
            if from.is_dir() {
                if from_dir == candidate && name == "target" {
                    continue;
                }
                fs::create_dir_all(&to).map_err(|e| format!("create {}: {e}", to.display()))?;
                stack.push((from, to));
            } else {
                if let Err(e) = fs::copy(&from, &to) {
                    return Err(format!("copy {} -> {}: {e}", from.display(), to.display()));
                }
            }
        }
    }
    Ok(())
}

/// PUBLISH THE VERIFIED CANDIDATE: recovery first (a backup from an interrupted publication is
/// restored before anything else), then two renames with the previous pin kept under a backup
/// name until the new one is in place. A failed rename restores the backup before returning.
fn publish_candidate(candidate: &Path, pin: &Path) -> Result<(), String> {
    let backup = pin.with_file_name("seed-pin.publish-old");
    if backup.exists() {
        if pin.exists() {
            fs::remove_dir_all(&pin).map_err(|e| {
                format!(
                    "recovery: a publication backup {} exists and the pin {} is partial; removing the partial pin so the backup can be restored: {e}",
                    backup.display(),
                    pin.display()
                )
            })?;
        }
        fs::rename(&backup, &pin).map_err(|e| {
            format!(
                "recovery: restore backup {} to {}: {e}",
                backup.display(),
                pin.display()
            )
        })?;
        eprintln!("seed advance: recovered the pin from the backup of an interrupted publication");
    }
    fs::rename(pin, &backup).map_err(|e| {
        format!(
            "backup rename {} -> {}: {e}",
            pin.display(),
            backup.display()
        )
    })?;
    match fs::rename(candidate, pin) {
        Ok(()) => {
            if let Err(e) = fs::remove_dir_all(&backup) {
                eprintln!(
                    "seed advance: the new pin is published; removing the backup {} failed ({e}); it is inert, remove it with git's help",
                    backup.display()
                );
            }
            Ok(())
        }
        Err(e) => {
            let restore = fs::rename(&backup, pin);
            match restore {
                Ok(()) => Err(format!(
                    "publish rename {} -> {} failed: {e}; the previous pin has been restored",
                    candidate.display(),
                    pin.display()
                )),
                Err(restore_err) => Err(format!(
                    "publish rename {} -> {} failed: {e}; RESTORING the backup {} also failed: {restore_err}; the previous pin is at {} -- rename it back before any other seed work",
                    candidate.display(),
                    pin.display(),
                    backup.display(),
                    backup.display()
                )),
            }
        }
    }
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
