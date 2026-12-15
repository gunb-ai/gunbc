// THE BUILD SLICE AND ITS IDENTITY: one spelling, compiled twice.
//
// The build script includes this file through `#[path]`, and so does the crate. The build script
// derives the identity of the sources the executable links and stamps it into the binary as
// `GUNBC_BUILD_SLICE_IDENTITY`. `gunbc test` derives the same identity over the checkout it is
// about to read (`target_invocation_host` `observe_binary_provenance_of`). Freshness is then
// equality between the identity the binary carries and the identity of this checkout's slice. No
// dep-info, fingerprint unit or mtime is read, so a binary copied out of its target directory
// (a store blob, a scratch copy, a guest's staged seed) is judged exactly as an in-place one.
//
// MEMBERSHIP is `gunbc.seed_build_inputs` `seed_build_input_members`, the declared inputs that
// build the seed, with ONE narrowing. The workspace manifest, lockfile, both toolchain-pin
// spellings and the `.cargo` configuration are members as declared there. Its `src/v1` directory
// member is narrowed to the crates the executable links: the stage0 package's `Cargo.toml`,
// `build.rs`, projection and `src`, and each linked partition crate's whole directory, read from
// the projection `linked_partition_crates.generated.txt`
// (`v2.compiler.self_host.stage0_executable_assembly`). The narrowing is forced, not chosen: the
// identity must be a set the build script can watch, and `src/v1` holds the v1 compiler's `.dag`
// sources, tests and testdata, which no compile of this executable reads. Watching them would
// rebuild the crate on every such edit; hashing them unwatched would refuse a binary that a
// rebuild cannot restamp. The `dag` root is not a member either, so a dag-only edit cannot move
// the identity. That is calm-boar-904's objection to HEAD keying on #13007.
//
// A seed-input FILE absent at build is simply not a member, and the path is in the preimage, so the
// file appearing later moves the checkout's identity and the binary refuses as stale. A
// seed-input DIRECTORY must exist, as `gunbc.seed_build_inputs` declares it.
//
// WHY THIS IS A RUST SPELLING AND NOT THE .dag FOLD. A build script cannot evaluate .dag, and the
// guest or store unit that runs `gunbc test` may have no toolchain to observe. The work subject's
// manifest (`gunbc.fabric.fabric_source_snapshot`) is a Fnv1a64 structural digest over interpreter
// values, which neither context can reproduce. The member files' bytes are a declared input of
// both relations. This one is keyed `std.content_hash` `Sha256Family` with the
// `sha256_digest_wire_form` spelling, over length-prefixed (path, bytes) entries in byte order of
// the path. The length prefix follows `std.judgment_contract` `length_prefixed_encode`, counted in
// bytes because the content is bytes.
//
// THE TOOLCHAIN AXIS is the declared requirement, the toolchain pin, which is a member. A
// checkout determines its toolchain only by declaration, and the host that runs `gunbc test` may
// have none to observe.

use std::path::{Path, PathBuf};

/// `gunbc.seed_build_inputs` `seed_build_input_members`, the file members. Each is a member when
/// present; anything at the path that is not a file refuses.
pub const SEED_BUILD_INPUT_FILES: &[&str] = &[
    "Cargo.toml",
    "Cargo.lock",
    "rust-toolchain",
    "rust-toolchain.toml",
];

/// `gunbc.seed_build_inputs` `seed_build_input_members`, the directory members other than
/// `src/v1`, which the linked crates narrow. Each must exist.
pub const SEED_BUILD_INPUT_DIRS: &[&str] = &[".cargo"];

/// The package that builds the executable, relative to the workspace root.
pub const EXECUTABLE_PACKAGE_DIR: &str = "src/v1/stage0";

/// The projection of the linked partition crates, relative to the executable's package.
pub const LINKED_PARTITION_CRATES_PROJECTION: &str = "linked_partition_crates.generated.txt";

/// The env name the build script stamps and the crate reads with `env!`.
pub const BUILD_SLICE_IDENTITY_ENV: &str = "GUNBC_BUILD_SLICE_IDENTITY";

/// The env name the build script stamps for the TOOLCHAIN that produced the executable, and the
/// crate reads with `env!`. Separate from the slice identity because it is an OBSERVATION of the
/// compiler that built this image, not a hash of the sources it read: the two travel together into
/// `closure_identity::transform_content_digest`, which folds them under a tag of its own. The fold
/// lives THERE and only there, so no consumer re-derives it.
pub const BUILD_TOOLCHAIN_IDENTITY_ENV: &str = "GUNBC_BUILD_TOOLCHAIN_IDENTITY";

/// THE TOOLCHAIN THAT BUILT THIS IMAGE, observed at build time: `$RUSTC` (which cargo always sets
/// for a build script) answering `--version --verbose`. It is the second causal input of the
/// native compiler's identity — the same sources compiled by a different rustc are a different
/// compiler, and an identity that missed that difference would serve a cached answer from a
/// compiler that does not correspond to the tree it claims.
///
/// WHY THIS IS NOT THE SLICE'S TOOLCHAIN AXIS. The slice above declares its toolchain as the PIN
/// (`rust-toolchain.toml`, a member), because a CHECKOUT determines its toolchain only by
/// declaration and the host running `gunbc test` may have no toolchain to observe. This is the
/// other side of that: the BUILD always has one, because cargo is running it. A checkout's declared
/// pin and the compiler that actually built the image are two facts and are carried separately;
/// neither is derived from the other, and the pin being a slice member is what makes a pin change
/// restamp the build.
///
/// An empty answer refuses rather than stamping nothing: an identity missing its toolchain axis is
/// the under-approximation every key here is built to avoid, so the build stops instead.
pub fn observed_build_toolchain_identity() -> Result<String, String> {
    let rustc = std::env::var("RUSTC").unwrap_or_else(|_| "rustc".to_string());
    let output = std::process::Command::new(&rustc)
        .arg("--version")
        .arg("--verbose")
        .output()
        .map_err(|e| format!("{rustc} --version --verbose could not be run: {e}"))?;
    if !output.status.success() {
        return Err(format!(
            "{rustc} --version --verbose exited {}",
            output.status
        ));
    }
    // ONE LINE, BECAUSE CARGO READS BUILD-SCRIPT OUTPUT LINE BY LINE. Measured on this head: the
    // raw `--version --verbose` answer is seven lines, and stamping it through `cargo:rustc-env`
    // reached the crate as only its FIRST line — `rustc 1.93.0 (254b59607 2026-01-19)` — so the
    // toolchain axis silently lost `commit-hash`, `host`, `release` and the LLVM version. Two
    // toolchains that differ only in those fields would then have shared one compiler identity,
    // which is the under-approximation this axis exists to prevent. The lines are joined with the
    // separator `; ` so every field survives the stamp, and this function is the single spelling of
    // the answer for both the build and any reader that re-observes it, so the two cannot drift.
    toolchain_identity_of_answer(&String::from_utf8_lossy(&output.stdout))
        .map_err(|cause| format!("{rustc} --version --verbose {cause}"))
}

/// THE TOOLCHAIN AXIS OF AN ANSWER ALREADY IN HAND: a `rustc --version --verbose` answer, each line
/// trimmed, empty lines dropped, the rest joined with `; ` (why one line: `observed_build_toolchain_identity`).
/// The build observes its own `$RUSTC` and passes the answer here; a reader that was handed an
/// answer -- the remote compile route reading its approved bundle's toolchain (`std.content_hash`
/// `compiler_identity_of_build_slice`) -- passes it here too, so the two spell the axis one way.
/// The normalisation is idempotent: a stamped axis, read back, is its own axis. An answer with no
/// line refuses.
pub fn toolchain_identity_of_answer(answer: &str) -> Result<String, String> {
    let lines: Vec<&str> = answer
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty())
        .collect();
    if lines.is_empty() {
        return Err("answered nothing".to_string());
    }
    Ok(lines.join("; "))
}

/// One member root, relative to the workspace root: a file, or a directory read recursively.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum SliceRoot {
    File(String),
    Dir(String),
}

impl SliceRoot {
    pub fn relative(&self) -> &str {
        match self {
            SliceRoot::File(p) | SliceRoot::Dir(p) => p,
        }
    }
}

/// The crates the executable links, read from the projection. Every discovery failure refuses:
/// an unreadable projection, an empty one, or a line naming a crate with no `Cargo.toml` or `src`
/// is a population nobody could complete. Minting an identity over it is the silent wrongness the
/// identity exists to rule out.
pub fn linked_partition_crates(workspace: &Path) -> Result<Vec<String>, String> {
    let projection = workspace
        .join(EXECUTABLE_PACKAGE_DIR)
        .join(LINKED_PARTITION_CRATES_PROJECTION);
    let listing = std::fs::read_to_string(&projection).map_err(|e| {
        format!(
            "cannot read the linked-partition-crates projection at {}: {e}",
            projection.display()
        )
    })?;
    let crates: Vec<String> = listing
        .lines()
        .map(str::trim)
        .filter(|l| !l.is_empty() && !l.starts_with('#'))
        .map(str::to_string)
        .collect();
    if crates.is_empty() {
        return Err(format!(
            "the linked-partition-crates projection at {} names no crate",
            projection.display()
        ));
    }
    for line in &crates {
        for required in ["Cargo.toml", "src"] {
            if !workspace.join(line).join(required).exists() {
                return Err(format!(
                    "linked partition crate {line} (from {}) has no {required}",
                    projection.display()
                ));
            }
        }
    }
    Ok(crates)
}

/// THE MEMBER ROOTS. The build script watches exactly these (`rerun-if-changed`) and hashes
/// exactly these, and `gunbc test` hashes exactly these over its checkout. A watched set narrower
/// than the hashed set would let cargo recompile without restamping. An absent seed-input file is
/// not a root: Cargo treats a watched path that does not exist as perpetually stale.
pub fn build_slice_roots(workspace: &Path) -> Result<Vec<SliceRoot>, String> {
    let mut roots: Vec<SliceRoot> = Vec::new();
    for name in SEED_BUILD_INPUT_FILES {
        let path = workspace.join(name);
        match path.symlink_metadata() {
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => {
                return Err(format!(
                    "cannot stat the seed build input {}: {e}",
                    path.display()
                ))
            }
            Ok(_) if path.is_file() => roots.push(SliceRoot::File(name.to_string())),
            Ok(_) => {
                return Err(format!(
                    "the seed build input {} is not a file; gunbc.seed_build_inputs declares a file there",
                    path.display()
                ))
            }
        }
    }
    for name in SEED_BUILD_INPUT_DIRS {
        roots.push(SliceRoot::Dir(name.to_string()));
    }
    let package = EXECUTABLE_PACKAGE_DIR;
    roots.push(SliceRoot::File(format!("{package}/Cargo.toml")));
    roots.push(SliceRoot::File(format!("{package}/build.rs")));
    roots.push(SliceRoot::File(format!(
        "{package}/{LINKED_PARTITION_CRATES_PROJECTION}"
    )));
    roots.push(SliceRoot::Dir(format!("{package}/src")));
    for crate_dir in linked_partition_crates(workspace)? {
        roots.push(SliceRoot::Dir(crate_dir));
    }
    for root in &roots {
        let path = workspace.join(root.relative());
        let present = match root {
            SliceRoot::File(_) => path.is_file(),
            SliceRoot::Dir(_) => path.is_dir(),
        };
        if !present {
            return Err(format!(
                "build-slice member {} is absent from {}",
                root.relative(),
                workspace.display()
            ));
        }
    }
    Ok(roots)
}

fn collect_dir(
    workspace: &Path,
    dir: &Path,
    out: &mut Vec<(String, PathBuf)>,
) -> Result<(), String> {
    let entries =
        std::fs::read_dir(dir).map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
    for entry in entries {
        let entry = entry.map_err(|e| format!("cannot list {}: {e}", dir.display()))?;
        let path = entry.path();
        let meta =
            std::fs::metadata(&path).map_err(|e| format!("cannot stat {}: {e}", path.display()))?;
        if meta.is_dir() {
            collect_dir(workspace, &path, out)?;
        } else {
            out.push((relative_text(workspace, &path)?, path));
        }
    }
    Ok(())
}

fn relative_text(workspace: &Path, path: &Path) -> Result<String, String> {
    let rel = path
        .strip_prefix(workspace)
        .map_err(|_| format!("{} is not under {}", path.display(), workspace.display()))?;
    let parts: Option<Vec<&str>> = rel.components().map(|c| c.as_os_str().to_str()).collect();
    parts
        .map(|p| p.join("/"))
        .ok_or_else(|| format!("{} is not a UTF-8 path", path.display()))
}

/// Every member file as (workspace-relative path, absolute path), in byte order of the relative
/// path, so the identity does not depend on directory-listing order or on where the checkout sits.
pub fn build_slice_files(workspace: &Path) -> Result<Vec<(String, PathBuf)>, String> {
    let mut files = Vec::new();
    for root in build_slice_roots(workspace)? {
        let path = workspace.join(root.relative());
        match root {
            SliceRoot::File(rel) => files.push((rel, path)),
            SliceRoot::Dir(_) => collect_dir(workspace, &path, &mut files)?,
        }
    }
    files.sort_by(|a, b| a.0.as_bytes().cmp(b.0.as_bytes()));
    files.dedup_by(|a, b| a.0 == b.0);
    Ok(files)
}

fn length_prefixed(bytes: &[u8], into: &mut sha2::Sha256) {
    use sha2::Digest;
    into.update(bytes.len().to_string().as_bytes());
    into.update(b"#");
    into.update(bytes);
}

/// THE SLICE IDENTITY'S ONE HASHER: length-prefixed (path, bytes) members, each path strictly after
/// the one before it in byte order. Every producer of a slice identity folds through this, whether
/// it walks a checkout (`build_slice_identity`) or was handed the members (`slice_identity_of_entries`),
/// so the two cannot frame or order the preimage differently. A member out of order, or a path
/// twice, refuses: the order is part of what makes the encoding injective over a SET of members.
pub struct SliceIdentityFold {
    hasher: sha2::Sha256,
    last: Option<String>,
}

impl Default for SliceIdentityFold {
    fn default() -> Self {
        use sha2::Digest;
        SliceIdentityFold {
            hasher: sha2::Sha256::new(),
            last: None,
        }
    }
}

impl SliceIdentityFold {
    pub fn member(&mut self, path: &str, bytes: &[u8]) -> Result<(), String> {
        if let Some(last) = &self.last {
            if path.as_bytes() <= last.as_bytes() {
                return Err(format!(
                    "slice member {path} is not strictly after {last} in byte order (a path twice, or out of order)"
                ));
            }
        }
        length_prefixed(path.as_bytes(), &mut self.hasher);
        length_prefixed(bytes, &mut self.hasher);
        self.last = Some(path.to_string());
        Ok(())
    }

    /// The identity in the `sha256:<hex>` wire form. A fold with no member refuses: an empty slice
    /// names no compiler.
    pub fn finish(self) -> Result<String, String> {
        use sha2::Digest;
        if self.last.is_none() {
            return Err("the build slice has no member".to_string());
        }
        let digest = self.hasher.finalize();
        let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
        Ok(format!("sha256:{hex}"))
    }
}

/// THE IDENTITY of this checkout's build slice, in the `sha256:<hex>` wire form.
pub fn build_slice_identity(workspace: &Path) -> Result<String, String> {
    let mut fold = SliceIdentityFold::default();
    for (rel, path) in build_slice_files(workspace)? {
        let bytes =
            std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        fold.member(&rel, &bytes)?;
    }
    fold.finish()
}

/// THE IDENTITY of a build slice whose members were HANDED IN as (path, bytes) entries rather than
/// walked: sorted into byte order of the path and folded by the one hasher, so a set of members
/// equal to a checkout's slice has that checkout's identity whatever order it arrived in. A path
/// twice refuses (the fold sees it), as does an empty set.
pub fn slice_identity_of_entries(entries: &[(&str, &[u8])]) -> Result<String, String> {
    let mut order: Vec<usize> = (0..entries.len()).collect();
    order.sort_by(|a, b| entries[*a].0.as_bytes().cmp(entries[*b].0.as_bytes()));
    let mut fold = SliceIdentityFold::default();
    for index in order {
        let (path, bytes) = entries[index];
        fold.member(path, bytes)?;
    }
    fold.finish()
}
