//! NATIVE PRODUCT REUSE (CI programme row R3, `docs/plans/ci-end-to-end-accounting.md`).
//!
//! `prepare_emitted_compiler_for_entry` pays reconcile + emit + cargo build + the discriminating
//! red to turn one closure into one executable, and it pays them again on every run even when no
//! input changed. This module keys the PRODUCT -- the emitted executable plus the observation of
//! the build that made it -- by the effective inputs of that production, so a run whose inputs are
//! identical reuses it and spends its time on the instrument's controls instead.
//!
//! THE KEY IS A SEED-LOCAL PRODUCT KEY OVER THE SAME SIX CAUSAL AXES as `v2.compiler.self_host.generation`
//! `PreMaterializationIdentity` (producer compiler, source closure, target model, toolchain, build
//! configuration, required lens contract), in that declared order. It is NOT `std.materialization_provider`
//! `request_key`: that is a structural Fnv fold which wraps the identity in an evaluation bucket
//! with demand kind and declared inputs (a 16-hex `ContentHash`), while the persistent store's own
//! address folds the demand subject through `canonical_preimage_sha256` (the shape the generation
//! axes themselves adopted in native-artifact-reuse-through-request-key slice 1). This one left-folds six SHA-256 digests under a
//! fixed tag into a 64-hex key. STATED REASON FOR THE DIVERGENCE (gunbc.design_argument::conformance, diverges with a reason):
//! a collision here serves a wrong compiler rather than missing, so the store address must be
//! cryptographic, and the provider does not yet serve the native artifact so there is no `request_key`
//! to inhabit. Axis identity and order are the shared fact; the fold and the wrapper are this seed's.
//! The relation keyed is `ArtifactRequest::NativeCompilerArtifactRequest`; this is its first consumer, and
//! the key is dissolved into `request_key`'s cryptographic realization when the native ancestry lane
//! makes `provider_serve` the only producer (`native_product_cache_seed_growth`), which is what
//! discharges the divergence.
//!
//! EVERY AXIS ERRS TOWARD A MISS. A miss costs one build; a stale hit serves a compiler that does
//! not correspond to the tree. So the axes are over-approximations of relevance, never under:
//! the producer is the seed's own source tree, the source closure is hashed at content grain.
//!
//! WRITES ARE ATOMIC AND READS ARE VERIFIED. An entry is committed only after the discriminating
//! red held on the artifact, by writing a private sibling directory and renaming it into place; a
//! read re-hashes the executable against the manifest and the manifest against the key, and any
//! disagreement REFUSES the entry (typed, counted, left in place) and falls back to a rebuild -- it never
//! serves the entry and never widens. With `GUNBC_NATIVE_CACHE_ROOT` unset there is no store and no
//! host-global fallback: the preparation builds exactly as before.

use sha2::Digest;
use std::path::{Path, PathBuf};

const STORE_DIR: &str = "native-products";
const MANIFEST: &str = "manifest.json";
const LOCAL_EMISSION: &str = "emission.json";
const EXECUTABLE: &str = "executable";
const RECEIPT: &str = "receipt.jsonl";
/// Marker written inside an entry this run committed from its own verified build. `save` packs only
/// marked entries, so a restored or refused entry is never republished. Named in
/// `gunbc.native_product_shared_transfer` (`native_product_committed_marker_name`).
pub(super) const COMMITTED_MARKER: &str = "committed-this-run";

/// The axes in declared order, each already a SHA-256 hex digest of its own preimage.
#[derive(Debug, Clone)]
pub(super) struct ProductKey {
    pub digest: String,
    pub axes: Vec<(&'static str, String)>,
}

fn hex(bytes: &[u8]) -> String {
    format!("{:x}", sha2::Sha256::digest(bytes))
}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir).map_err(|e| {
        format!(
            "NativeProductKeyUnreadable — listing {}: {e}",
            dir.display()
        )
    })?;
    for entry in entries {
        let path = entry
            .map_err(|e| format!("NativeProductKeyUnreadable — {}: {e}", dir.display()))?
            .path();
        let name = path.file_name().map(|n| n.to_string_lossy().into_owned());
        if path.is_dir() {
            if name.as_deref() == Some("target") {
                continue;
            }
            walk_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// THE ONE whole-source-subject observation (remote-compile-reuses-the-compiler-build L2, ruling A').
/// A sorted SHA-256 over the whole `src/v1` tree plus `Cargo.toml`/`Cargo.lock` under `subject_root`.
/// Both lanes observe the SAME KIND of cause with THIS one function: the fast lane applies it to the
/// workspace, the restricted remote-compile route applies it to the submitted tree. It is NOT folded
/// with a toolchain here -- that happens once, in `compiler_identity_from_causes`, on both lanes.
/// Its binary is not stable across runner slots (build paths differ), but what it is built FROM is.
pub(super) fn observe_whole_source_subject(subject_root: &Path) -> Result<String, String> {
    let workspace = subject_root;
    let mut files = Vec::new();
    walk_files(&workspace.join("src").join("v1"), &mut files)?;
    // PROVEN ABSENCE vs UNREADABLE vs INADMISSIBLE (side-chat P2-2): `is_file()` conflated a genuinely
    // absent optional manifest with a metadata-access error or a non-regular file (a directory, socket,
    // ...), silently dropping all three from the subject and still minting a "successful" identity.
    // Classify each optional manifest explicitly: proven absence (NotFound) is optional and skipped --
    // as the pinned fixture relies -- a regular file is observed, and anything else REFUSES rather than
    // being silently omitted. `metadata()` follows symlinks, matching the `std::fs::read` below.
    for name in ["Cargo.toml", "Cargo.lock"] {
        let path = workspace.join(name);
        let md = match std::fs::metadata(&path) {
            Ok(md) => md,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue, // proven absence: optional
            Err(e) => {
                return Err(format!(
                    "NativeProductKeyUnreadable — metadata {}: {e}",
                    path.display()
                ));
            }
        };
        if !md.is_file() {
            return Err(format!(
                "NativeProductKeyInadmissible — {}: expected a regular file or proven absence, found {:?}",
                path.display(),
                md.file_type()
            ));
        }
        files.push(path);
    }
    files.sort();
    let mut h = sha2::Sha256::new();
    for path in &files {
        let rel = path.strip_prefix(workspace).unwrap_or(path);
        let bytes = std::fs::read(path)
            .map_err(|e| format!("NativeProductKeyUnreadable — {}: {e}", path.display()))?;
        h.update((rel.to_string_lossy().len() as u64).to_le_bytes());
        h.update(rel.to_string_lossy().as_bytes());
        h.update((bytes.len() as u64).to_le_bytes());
        h.update(&bytes);
    }
    Ok(format!("{:x}", h.finalize()))
}

fn sources_axis(sources: &[std::rc::Rc<crate::v1_compiler_compile::SourceFile>]) -> String {
    let mut sorted: Vec<_> = sources.iter().collect();
    sorted.sort_by(|a, b| a.path.cmp(&b.path));
    let mut h = sha2::Sha256::new();
    for s in sorted {
        h.update((s.path.len() as u64).to_le_bytes());
        h.update(s.path.as_bytes());
        h.update((s.content.len() as u64).to_le_bytes());
        h.update(s.content.as_bytes());
    }
    format!("{:x}", h.finalize())
}

/// The measured inputs of one key, before folding.
pub(super) struct AxisInputs {
    pub producer_compiler: String,
    pub source_closure: String,
    pub toolchain: String,
    pub build_configuration: String,
    pub entry: String,
}

/// THE ONE FOLD, in `PreMaterializationIdentity` declared order. `derive_key` measures and hands
/// the inputs here, so a control over this function is a control over the key the run uses.
pub(super) fn assemble_key(i: AxisInputs) -> ProductKey {
    let axes: Vec<(&'static str, String)> = vec![
        ("producer_compiler", hex(i.producer_compiler.as_bytes())),
        ("source_closure", hex(i.source_closure.as_bytes())),
        (
            "target_model",
            hex(format!("rust;{}-{}", std::env::consts::ARCH, std::env::consts::OS).as_bytes()),
        ),
        ("toolchain", hex(i.toolchain.as_bytes())),
        ("build_configuration", hex(i.build_configuration.as_bytes())),
        (
            "required_lens_contract",
            hex(format!("entry={}", i.entry).as_bytes()),
        ),
    ];
    let mut digest = hex(b"gunbc.native_product.pre_materialization_identity");
    for (_, axis) in &axes {
        digest = hex(format!("{digest}\u{0}{axis}").as_bytes());
    }
    ProductKey { digest, axes }
}

/// Hash the same immutable source snapshots the prepared emission consumes.
pub(super) fn derive_key(
    sources: &[std::rc::Rc<crate::v1_compiler_compile::SourceFile>],
    entry: &str,
    workspace: &Path,
) -> Result<ProductKey, String> {
    derive_key_for_closure(sources_axis(sources), entry, workspace)
}

fn derive_key_for_closure(
    source_closure: String,
    entry: &str,
    workspace: &Path,
) -> Result<ProductKey, String> {
    let toolchain = super::emitted_closure_compile_host::probe_toolchain_identity_for_key()?;
    let build_configuration =
        hex(super::emitted_closure_compile_host::probe_build_configuration_for_key().as_bytes());
    // THE ONE FOLD (remote-compile-reuses-the-compiler-build L2, ruling A'; side-chat P1-1): the fast
    // lane CONSUMES the shared derivation directly -- it does not recompose the observation and the
    // compiler-identity fold itself. One composition, one home (`derive_producer_identity_for_subject`),
    // which is what makes the cross-lane control a real control: a mutation to only the fast lane's
    // producer derivation now moves `derive_key`'s producer axis and flips that control. The fast-lane
    // key moves (a one-time cold miss per committed artifact, authorized); it stays the same KEY LAW.
    let producer_compiler = derive_producer_identity_for_subject(workspace, &toolchain)?;
    Ok(assemble_key(AxisInputs {
        producer_compiler,
        source_closure,
        toolchain,
        build_configuration,
        entry: entry.to_string(),
    }))
}

/// Derive the producer-compiler identity for a SUBMITTED tree on the restricted remote-compile route
/// (remote-compile-reuses-the-compiler-build L2). It uses the SAME whole-source-subject observation
/// and the SAME `compiler_identity_from_causes` fold as the fast lane's `derive_key`, so both lanes
/// agree on the producer identity for the same tree and toolchain (the cross-lane control). The
/// identity is DERIVED from the observed tree and the observed toolchain and never passed in: this
/// function takes no producer identity -- only the tree to observe and the toolchain that built it.
pub(super) fn derive_producer_identity_for_subject(
    subject_root: &Path,
    toolchain: &str,
) -> Result<String, String> {
    let source_subject = observe_whole_source_subject(subject_root)?;
    Ok(crate::closure_identity::compiler_identity_from_causes(
        &crate::closure_identity::CompilerIdentityCause::WholeSourceSubject {
            source_subject_identity: source_subject,
        },
        toolchain,
    ))
}

/// Optional evidence from a successful, publishable native build. Only an
/// already present manifest can avoid discovery. A fresh lane or an older
/// product without this evidence continues through normal acquisition.
#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct EntryInputs {
    scope: String,
    read_set: String,
    source_closure: String,
    checksum: String,
    #[serde(default)]
    emission_digest: String,
    // Local to this writer. The shared transfer stays executable + manifest.
    #[serde(skip)]
    emission: Vec<u8>,
}

/// Only the three Rust emission products consumed by the ordinary crate writer.
/// Paths and file bytes are realized anew by that writer, including the lockfile.
#[derive(serde::Serialize, serde::Deserialize)]
pub(super) struct NativeEmission {
    pub files: std::rc::Rc<im::Vector<std::rc::Rc<crate::v1_std_core::TextFile>>>,
    pub edges: std::rc::Rc<im::Vector<std::rc::Rc<crate::gunbc_rust_emitted_edge::EmittedEdge>>>,
    pub crates:
        std::rc::Rc<im::Vector<std::rc::Rc<crate::gunbc_rust_emitted_crate::EmittedRustCrate>>>,
}

pub(super) fn capture_entry_emission(
    mut inputs: EntryInputs,
    run: &super::CompileRun,
) -> Option<EntryInputs> {
    let rust = &run
        .emissions
        .iter()
        .find(|e| e.target_name == "rust")?
        .result;
    let snapshot = NativeEmission {
        files: rust.files.clone(),
        edges: rust.emitted_edges.clone(),
        crates: rust.rust_crates.clone(),
    };
    inputs.emission = serde_json::to_vec(&snapshot).ok()?;
    inputs.emission_digest = hex(&inputs.emission);
    Some(inputs)
}

pub(super) struct EntryProbe {
    pub emission: NativeEmission,
    pub key: ProductKey,
    pub reads: super::demand_acquire::AcquiredReads,
}

fn entry_scope(
    root: &Path,
    workspace: &Path,
    roots: &[String],
    entry: &str,
) -> Option<super::resolved_program_store::ProgramScope> {
    // Admission still applies before a hit, even when a previously available
    // search root has disappeared without supplying any source files.
    let file = workspace.join(entry);
    if !file.is_file()
        || super::repo_relative_path(&file).is_err()
        || roots.iter().any(|r| super::admit_source_root(r).is_err())
    {
        return None;
    }
    super::resolved_program_store::program_scope(
        crate::closure_identity::carried_compiler_identity(),
        root,
        workspace,
        roots,
        "native-entry-first-root-wins-v1",
        entry,
        &[],
    )
    .ok()
}

fn input_checksum(key: &str, scope: &str, source_closure: &str, read_set: &str) -> String {
    hex(format!("native-inputs-v1\n{key}\n{scope}\n{source_closure}\n{read_set}").as_bytes())
}

/// Derived rosters have a source path but no file. Reproduce the exact
/// source through the same authority and require every directory and row
/// observation used to construct it to be covered by this build's read set.
fn derived_entry_source_held(
    workspace: &Path,
    roots: &[String],
    source: &crate::v1_compiler_compile::SourceFile,
    facts: &[super::resolved_program_store::ObservedFact],
) -> bool {
    use super::demand_acquire::{
        read_derived_roster_module_under, under_source_roots, with_read_facts,
    };
    if !super::derived_row_roster::is_derived_roster_path(&source.path) {
        return false;
    }
    let Some(module) = super::extract_module_path(&source.content) else {
        return false;
    };
    let (derived, reads) = with_read_facts(|| {
        read_derived_roster_module_under(workspace, &module, |dir| under_source_roots(roots, dir))
    });
    let Ok(Some(derived)) = derived else {
        return false;
    };
    if *derived != *source {
        return false;
    }
    let Ok(required) =
        super::resolved_program_store::observe_read_set(workspace, &reads, &im::HashMap::new())
    else {
        return false;
    };
    required.iter().any(|f| f.kind == "dir")
        && required.iter().any(|f| f.kind == "file")
        && required.iter().all(|f| facts.binary_search(f).is_ok())
}

pub(super) fn capture_entry_inputs(
    root: &Path,
    workspace: &Path,
    roots: &[String],
    entry: &str,
    key: &ProductKey,
    prepared: &super::emission::PreparedEmission<'_>,
    reads: &super::demand_acquire::AcquiredReads,
) -> Option<EntryInputs> {
    use super::resolved_program_store::{manifest_text, observe_read_set};
    let scope = entry_scope(root, workspace, roots, entry).or_else(|| {
        eprintln!("v2-native-route: entry reuse unavailable for {entry}: scope not admitted");
        None
    })?;
    let facts = observe_read_set(workspace, reads, &prepared.resolved.source_indices)
        .inspect_err(|cause| {
            eprintln!("v2-native-route: entry reuse unavailable for {entry}: {cause}")
        })
        .ok()?;
    // Require direct file evidence or a fully observed derived roster.
    // Never estimate a closure from imports alone.
    let files: std::collections::HashMap<_, _> = facts
        .iter()
        .filter(|f| f.kind == "file")
        .map(|f| (f.path.as_str(), f.observation.as_str()))
        .collect();
    if !files.contains_key(entry) || prepared.sources.is_empty() {
        eprintln!(
            "v2-native-route: no acquired entry for {entry} among {} observations",
            files.len()
        );
        return None;
    }
    for source in &prepared.sources {
        let expected = format!("sha256:{}", hex(source.content.as_bytes()));
        let observed = files.get(source.path.as_str()).copied();
        if observed != Some(expected.as_str())
            && !(observed.is_none() && derived_entry_source_held(workspace, roots, source, &facts))
        {
            eprintln!("v2-native-route: entry reuse unavailable for {entry}: snapshot for {} differs, observed={observed:?}", source.path);
            return None;
        }
    }
    let source_closure = sources_axis(&prepared.sources);
    let read_set = manifest_text(&scope, &facts);
    Some(EntryInputs {
        checksum: input_checksum(&key.digest, &scope.slot, &source_closure, &read_set),
        scope: scope.slot,
        read_set,
        emission_digest: String::new(),
        emission: Vec::new(),
        source_closure,
    })
}

fn validate_entry_inputs(
    workspace: &Path,
    scope: &super::resolved_program_store::ProgramScope,
    entry: &str,
    manifest: &Manifest,
) -> Option<(ProductKey, super::demand_acquire::AcquiredReads)> {
    use super::resolved_program_store::{manifest_holds, parse_manifest};
    let inputs = manifest.inputs.as_ref()?;
    if !manifest.discriminating_red_held
        || inputs.scope != scope.slot
        || inputs.checksum
            != input_checksum(
                &manifest.key,
                &scope.slot,
                &inputs.source_closure,
                &inputs.read_set,
            )
    {
        return None;
    }
    let facts = parse_manifest(&inputs.read_set, scope).ok()?;
    if !facts.iter().any(|f| f.kind == "file" && f.path == entry)
        || facts.iter().any(|f| {
            Path::new(&f.path)
                .components()
                .any(|c| !matches!(c, std::path::Component::Normal(_)))
        })
        || !manifest_holds(workspace, &facts).ok()?
    {
        return None;
    }
    // Recompute every other axis, including the producer and current toolchain.
    // The ordinary lookup still verifies the executable and host compatibility.
    let key = derive_key_for_closure(inputs.source_closure.clone(), entry, workspace).ok()?;
    if key.digest != manifest.key {
        return None;
    }
    Some((key, super::resolved_program_store::acquired_reads(facts)))
}

pub(super) fn probe_entry(
    root: &Path,
    workspace: &Path,
    roots: &[String],
    entry: &str,
) -> Option<EntryProbe> {
    let scope = entry_scope(root, workspace, roots, entry)?;
    // Only a local writer leaves the inputs of the crate writer. A transferred
    // product still requires this run to acquire and emit its own subject.
    for candidate in std::fs::read_dir(root).ok()?.flatten() {
        let name = candidate.file_name();
        let Some(key) = name.to_str() else { continue };
        if key.len() != 64
            || !key.bytes().all(|b| b.is_ascii_hexdigit())
            || !candidate.file_type().is_ok_and(|t| t.is_dir())
        {
            continue;
        }
        let emission_path = candidate.path().join(LOCAL_EMISSION);
        if !emission_path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            continue;
        }
        let path = candidate.path().join(MANIFEST);
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            continue;
        }
        let Ok(bytes) = std::fs::read(path) else {
            continue;
        };
        let Ok(manifest) = serde_json::from_slice::<Manifest>(&bytes) else {
            continue;
        };
        if manifest.key != key {
            continue;
        }
        let Some((key, reads)) = validate_entry_inputs(workspace, &scope, entry, &manifest) else {
            continue;
        };
        let Ok(payload) = std::fs::read(emission_path) else {
            continue;
        };
        if !manifest
            .inputs
            .is_some_and(|inputs| inputs.emission_digest == hex(&payload))
        {
            continue;
        }
        let Ok(emission) = serde_json::from_slice::<NativeEmission>(&payload) else {
            continue;
        };
        if emission.files.is_empty()
            || emission.files.iter().any(|f| {
                let path = Path::new(&*f.path);
                path.as_os_str().is_empty()
                    || path
                        .components()
                        .any(|c| !matches!(c, std::path::Component::Normal(_)))
            })
        {
            continue;
        }
        return Some(EntryProbe {
            key,
            reads,
            emission,
        });
    }
    None
}

#[derive(Debug, serde::Serialize, serde::Deserialize)]
pub(super) struct Manifest {
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub inputs: Option<EntryInputs>,
    pub key: String,
    pub binary_sha256: String,
    pub closure_identity: String,
    pub cargo_argv: Vec<String>,
    pub rustflags: String,
    pub compiler_path: String,
    pub rustc_identity: String,
    /// The bytes of the seed that built this product: sha256 of the writer's `current_exe` at commit
    /// time. A serving run compares its own seed bytes against it before admitting the product.
    pub seed_sha256: String,
    pub exit_status: i64,
    pub warning_count: i64,
    pub warning_headers: Vec<String>,
    /// Committed only after the discriminating red held on this artifact; recorded so a reader of
    /// the entry can see which evidence admitted it.
    pub discriminating_red_held: bool,
}

#[derive(Debug)]
pub(super) enum Lookup {
    Hit {
        /// Where the verified executable lives in the store (kept for provenance / to read its mode).
        executable: PathBuf,
        /// The executable's bytes as verified against `manifest.binary_sha256`, read and hashed ONCE in
        /// `lookup`. The restore writes these bytes and never re-reads the store, so the executed bytes
        /// are the verified bytes with a single hash over the whole path.
        verified_bytes: Vec<u8>,
        manifest: Box<Manifest>,
    },
    Miss,
    /// The entry existed and failed verification; it is left in place (a read never mutates the store) and the caller rebuilds.
    Refused {
        cause: String,
    },
}

/// The store root, only when the host declared one. No fallback.
pub(super) fn store_root() -> Option<PathBuf> {
    std::env::var("GUNBC_NATIVE_CACHE_ROOT")
        .ok()
        .filter(|r| !r.trim().is_empty())
        .map(|r| PathBuf::from(r).join(STORE_DIR))
}

fn entry_dir(root: &Path, key: &ProductKey) -> PathBuf {
    root.join(&key.digest)
}

pub(super) fn lookup(root: &Path, key: &ProductKey) -> Lookup {
    let dir = entry_dir(root, key);
    if !dir.is_dir() {
        return Lookup::Miss;
    }
    let verdict = (|| -> Result<(PathBuf, Vec<u8>, Manifest), String> {
        let path = dir.join(MANIFEST);
        if !path.symlink_metadata().is_ok_and(|m| m.is_file()) {
            return Err("manifest is missing or not a regular file".into());
        }
        let text =
            std::fs::read_to_string(path).map_err(|e| format!("manifest unreadable: {e}"))?;
        let manifest: Manifest =
            serde_json::from_str(&text).map_err(|e| format!("manifest malformed: {e}"))?;
        if manifest.key != key.digest {
            return Err(format!(
                "manifest names key {} but the entry is stored under {}",
                manifest.key, key.digest
            ));
        }
        if !manifest.discriminating_red_held {
            return Err("entry was committed without the discriminating red".to_string());
        }
        let executable = dir.join(EXECUTABLE);
        // THE SINGLE HASH. The store's executable is read and hashed ONCE, here, and the verified BYTES
        // travel with the hit: the restore writes THOSE bytes into its private probe root and never
        // re-reads or re-hashes the store file. So the bytes a restored run goes on to execute are exactly
        // the bytes verified against `manifest.binary_sha256` (no second hash, and no re-open of the store
        // after verification — no TOCTOU window between hashing and writing).
        let bytes = std::fs::read(&executable)
            .map_err(|e| format!("reading {}: {e}", executable.display()))?;
        let digest = hex(&bytes);
        if digest != manifest.binary_sha256 {
            return Err(format!(
                "executable hashes to {digest}, manifest records {}",
                manifest.binary_sha256
            ));
        }
        Ok((executable, bytes, manifest))
    })();
    match verdict {
        Ok((executable, bytes, manifest)) => Lookup::Hit {
            executable,
            verified_bytes: bytes,
            manifest: Box::new(manifest),
        },
        // A read never mutates the store: a refused entry is reported and rebuilt around, and
        // only a protected writer (`writer_standing`) may remove or replace shared entries.
        Err(cause) => Lookup::Refused { cause },
    }
}

const SHARED_RESTORE_ENTRY: &str = "dag/gunbc/native_product_shared_transfer.dag";
const SHARED_RESTORE_FUNCTION: &str = "native_product_restore_wet";

/// What a restore attempt established. Every non-`Restored` arm is a counted MISS with the cause that
/// made it one; the caller records it once (`record_outcome`) and builds cold.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum RestoreOutcome {
    Restored,
    Unavailable { cause: &'static str, detail: String },
}

impl RestoreOutcome {
    fn unavailable(cause: &'static str, detail: impl Into<String>) -> Self {
        RestoreOutcome::Unavailable {
            cause,
            detail: detail.into(),
        }
    }
}

/// SHARED-STORE RESTORE on an L1 miss. The key is derived here and nowhere else, so the restore is
/// asked for exactly this key (`GUNBC_NATIVE_PRODUCT_KEY`); the `.dag` entry only moves bytes into
/// the job-private store, and the caller's `lookup` then re-verifies them like any local entry. Every
/// failure is returned as a cause-bearing outcome and the caller builds cold; nothing here fails a lane.
/// The store directory is created BEFORE the spawn: the entry installs with `mv -T <scratch>/<key>
/// <store>/<key>`, which is ENOENT when `<store>` does not exist, and a fresh job-private root holds
/// only the directory the workflow made.
pub(super) fn restore_from_shared_store(
    source_roots: &[String],
    store: &Path,
    key: &ProductKey,
    workspace: &Path,
) -> RestoreOutcome {
    // Only the cost gate lives here: no credential means no point loading the closure for the entry,
    // whose `native_product_run_standing` and `select_access_token_source` own the event and
    // credential decisions (a fork, an unattributed run and a missing token each refuse there).
    if std::env::var("WIF_ACCESS_TOKEN")
        .map(|t| t.trim().is_empty())
        .unwrap_or(true)
    {
        return RestoreOutcome::unavailable(
            "auth",
            "no workload identity in this run (fork pull request, failed auth step or federation not provisioned)",
        );
    }
    if let Err(e) = std::fs::create_dir_all(store) {
        return RestoreOutcome::unavailable(
            "store_dir",
            format!("creating {}: {e}", store.display()),
        );
    }
    let exe = match std::env::current_exe() {
        Ok(e) => e,
        Err(e) => return RestoreOutcome::unavailable("current_exe", e.to_string()),
    };
    let mut cmd = std::process::Command::new(exe);
    cmd.current_dir(workspace).arg("run");
    for root in source_roots {
        cmd.arg("--source-root").arg(root);
    }
    cmd.arg("--entry")
        .arg(SHARED_RESTORE_ENTRY)
        .arg("--function")
        .arg(SHARED_RESTORE_FUNCTION)
        .env("GUNBC_NATIVE_PRODUCT_KEY", &key.digest)
        .stdout(std::process::Stdio::null());
    match cmd.output() {
        Ok(out) if out.status.success() => RestoreOutcome::Restored,
        Ok(out) => {
            let err = String::from_utf8_lossy(&out.stderr);
            let reason = err
                .lines()
                .rev()
                .find(|l| !l.starts_with("[pre-entry]") && !l.trim().is_empty())
                .unwrap_or("no reason reported");
            RestoreOutcome::unavailable("transfer", reason)
        }
        Err(e) => RestoreOutcome::unavailable("spawn", e.to_string()),
    }
}

/// The structured counter: ONE JSON line per entry preparation, appended to `receipt.jsonl` in the
/// job-private root's parent-of-store (the root itself), carrying the final outcome and, for a miss,
/// the cause. It is the record a later reader counts; the eprintln beside it is only the live log.
/// `seed_sha256` rides on a HIT as builder PROVENANCE (the recorded identity of the binary that
/// built the product, per the serve contract); the reader is the hit-rate audit that reads
/// `receipt.jsonl`, and it never gates admission. Other outcomes carry no seed.
pub(super) fn record_outcome(
    store: &Path,
    entry: &str,
    key: &ProductKey,
    outcome: &str,
    cause: Option<&str>,
    seed_sha256: Option<&str>,
) {
    let line = serde_json::json!({
        "entry": entry,
        "key": key.digest,
        "outcome": outcome,
        "cause": cause,
        "seed_sha256": seed_sha256,
    })
    .to_string();
    eprintln!("v2-native-route: native product RECEIPT {line}");
    let Some(root) = store.parent() else { return };
    use std::io::Write;
    if let Ok(mut f) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(root.join(RECEIPT))
    {
        let _ = writeln!(f, "{line}");
    }
}

/// Publication standing: only the merge queue's composed-revision run may publish. Pull-request
/// code can set any variable inside its own job, so this names the protected event and does not
/// claim to stop hostile PR code on a shared filesystem; that boundary is the credential
/// asymmetry of the shared R2 store (`gunbc.native_product_shared_store`).
pub(super) fn writer_standing() -> bool {
    event_may_publish(std::env::var("GITHUB_EVENT_NAME").ok().as_deref())
}

fn event_may_publish(event: Option<&str>) -> bool {
    event == Some("merge_group")
}

/// Publication is admitted only for a protected writer whose red+restore COMPLETED.
pub(super) fn publication_admitted(red_completed: bool, event: Option<&str>) -> bool {
    red_completed && event_may_publish(event)
}

/// Commit atomically: write a private sibling, rename into place. An existing entry is left as it
/// is ONLY when it verifies under the key (a peer won the race: both are the product of one key);
/// an existing entry that fails verification is a known-refused destination, so it is removed and
/// replaced by this run's verified build, never treated as committed. The committed marker is written
/// after the rename, so `save` publishes only what this run built and verified.
pub(super) fn commit(
    root: &Path,
    key: &ProductKey,
    executable: &Path,
    manifest: &Manifest,
) -> Result<(), String> {
    std::fs::create_dir_all(root).map_err(|e| format!("creating {}: {e}", root.display()))?;
    let dest = entry_dir(root, key);
    if dest.is_dir() {
        match lookup(root, key) {
            Lookup::Hit { .. } => return Ok(()),
            _ => std::fs::remove_dir_all(&dest)
                .map_err(|e| format!("removing refused entry {}: {e}", dest.display()))?,
        }
    }
    let nanos = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map(|d| d.as_nanos())
        .unwrap_or(0);
    let staging = root.join(format!(".staging-{}-{nanos}", std::process::id()));
    std::fs::create_dir_all(&staging).map_err(|e| format!("creating staging: {e}"))?;
    let result = (|| -> Result<(), String> {
        std::fs::copy(executable, staging.join(EXECUTABLE))
            .map_err(|e| format!("copying executable: {e}"))?;
        if let Some(inputs) = &manifest.inputs {
            std::fs::write(staging.join(LOCAL_EMISSION), &inputs.emission)
                .map_err(|e| format!("writing local emission: {e}"))?;
        }
        let text = serde_json::to_string_pretty(manifest)
            .map_err(|e| format!("serializing manifest: {e}"))?;
        std::fs::write(staging.join(MANIFEST), text)
            .map_err(|e| format!("writing manifest: {e}"))?;
        std::fs::write(staging.join(COMMITTED_MARKER), b"")
            .map_err(|e| format!("writing marker: {e}"))?;
        match std::fs::rename(&staging, &dest) {
            Ok(()) => Ok(()),
            // A peer committed between the check and the rename: its entry must verify to stand.
            Err(_) if matches!(lookup(root, key), Lookup::Hit { .. }) => Ok(()),
            Err(e) => Err(format!("renaming into place: {e}")),
        }
    })();
    let _ = std::fs::remove_dir_all(&staging);
    result
}

/// What a serving run must observe before it admits a stored product: this host's rustc must be the
/// identity the manifest records. A mismatch is a refusal naming the axis; a product is never served
/// under an identity the serving run cannot verify. The builder seed is NOT an admission axis
/// (gunbc.design_ruling::required_check_may_serve_trusted_products_2026_12_01): the key axes bind
/// compatibility, and the recorded seed rides on the hit receipt as provenance.
pub(super) fn serve_identity_verification(
    manifest: &Manifest,
    local_compiler: &str,
    local_rustc_identity: &str,
) -> Result<(), String> {
    if local_rustc_identity != manifest.rustc_identity {
        return Err(format!(
            "cause=NativeProductToolchainDiffers — this host's compiler {local_compiler} is \
             `{local_rustc_identity}`, the product was built by `{}`",
            manifest.rustc_identity
        ));
    }
    Ok(())
}

/// The served workspace must be the producer's: the closure identity re-derived from the workspace
/// this run writes must equal the one the manifest records beside the verified binary hash. A serve
/// whose closure differs is a refusal, never an admission with a foreign workspace.
pub(super) fn serve_workspace_verification(
    manifest: &Manifest,
    served_closure_identity: &str,
) -> Result<(), String> {
    if served_closure_identity != manifest.closure_identity {
        return Err(format!(
            "cause=ClosureIdentityDiffers — the served workspace is `{served_closure_identity}`, \
             the product was built from `{}`",
            manifest.closure_identity
        ));
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn serve_manifest(closure: &str) -> Manifest {
        Manifest {
            inputs: None,
            key: "k".to_string(),
            binary_sha256: "b".to_string(),
            closure_identity: closure.to_string(),
            cargo_argv: vec![],
            rustflags: String::new(),
            compiler_path: "rustc".to_string(),
            rustc_identity: "rustc".to_string(),
            seed_sha256: "s".to_string(),
            exit_status: 0,
            warning_count: 0,
            warning_headers: vec![],
            discriminating_red_held: true,
        }
    }

    #[test]
    fn the_serve_verification_refuses_a_workspace_closure_that_is_not_the_recorded_one() {
        let manifest = serve_manifest("closure-recorded");
        let refusal = serve_workspace_verification(&manifest, "closure-forged")
            .expect_err("a served workspace whose closure differs from the manifest is refused");
        assert!(
            refusal.contains("cause=ClosureIdentityDiffers"),
            "{refusal}"
        );
    }

    #[test]
    fn the_serve_verification_admits_the_recorded_workspace_closure() {
        let manifest = serve_manifest("closure-recorded");
        serve_workspace_verification(&manifest, "closure-recorded")
            .expect("matching closure admits");
    }

    fn key(digest: &str) -> ProductKey {
        ProductKey {
            digest: digest.to_string(),
            axes: vec![],
        }
    }

    fn manifest_for(key: &ProductKey, bytes: &[u8]) -> Manifest {
        Manifest {
            inputs: None,
            key: key.digest.clone(),
            binary_sha256: hex(bytes),
            closure_identity: "c".into(),
            cargo_argv: vec![],
            rustflags: "-D warnings".into(),
            compiler_path: "rustc".into(),
            rustc_identity: "rustc 1".into(),
            seed_sha256: "seed-one".into(),
            exit_status: 0,
            warning_count: 0,
            warning_headers: vec![],
            discriminating_red_held: true,
        }
    }

    fn scratch(name: &str) -> PathBuf {
        let p = std::env::temp_dir().join(format!("gunbc-npc-{name}-{}", std::process::id()));
        let _ = std::fs::remove_dir_all(&p);
        std::fs::create_dir_all(&p).unwrap();
        p
    }

    #[test]
    fn the_serve_verification_refuses_a_differing_rustc_identity() {
        let key = key("sv-rustc");
        let manifest = manifest_for(&key, b"bin");
        super::serve_identity_verification(&manifest, "rustc", "rustc 1")
            .unwrap_or_else(|cause| panic!("the recorded identity must be admitted: {cause}"));
        let mismatch = super::serve_identity_verification(&manifest, "rustc", "rustc 9")
            .expect_err("a differing rustc identity must be refused");
        assert_eq!(
            mismatch,
            "cause=NativeProductToolchainDiffers — this host's compiler rustc is `rustc 9`, the \
             product was built by `rustc 1`",
            "the byte-identical rustc refusal text is the contract the restore path prints"
        );
    }

    #[test]
    fn the_serve_verification_treats_the_seed_as_provenance() {
        let key = key("sv-seed");
        let manifest = manifest_for(&key, b"bin");
        // The recorded seed never gates admission: the key axes bind compatibility, and the
        // seed rides on the hit receipt as builder provenance. A product whose recorded seed
        // differs from any other builder image's bytes must still be admitted.
        super::serve_identity_verification(&manifest, "rustc", "rustc 1")
            .unwrap_or_else(|cause| panic!("a serve with recorded seed provenance: {cause}"));
    }

    #[test]
    fn native_product_keys_the_generated_provider_that_emission_uses() {
        use crate::cli_run::{emission, process_workspace_root, CompileRequest, IndexResidency};
        use crate::v1_compiler_artifact::RenderTarget;
        use std::fs;

        let workspace = process_workspace_root();
        let fixture = workspace
            .join("target")
            .join(format!("native-product-inputs-{}", std::process::id()));
        fs::create_dir_all(&fixture).unwrap();
        let override_file = fixture.join("coercion.dag");
        let original = fs::read_to_string(workspace.join("dag/std/coercion.dag")).unwrap();
        fs::write(&override_file, &original).unwrap();
        let roots = [
            fixture.to_string_lossy().into_owned(),
            workspace.join("dag").to_string_lossy().into_owned(),
            workspace.join("src/v2").to_string_lossy().into_owned(),
        ];
        // Keep the authored closure free of the compiler lens, which has its
        // own v2.std.coercion module with the same basename as the provider.
        let entry = "dag/test/fixture/host_text_crossing_only.dag";
        let request = CompileRequest::entry(
            &roots,
            entry,
            true,
            RenderTarget::Rust,
            crate::v1_compiler_artifact::RustEmitOutputForm::WorkspaceFinalFiles,
        );
        let prepare = || {
            emission::prepare(&request, IndexResidency::SharedProcessPool)
                .unwrap_or_else(|failure| panic!("{}: {}", failure.phase, failure.cause))
        };
        let (first, reads) = super::super::demand_acquire::with_read_facts(prepare);
        let provider = first
            .sources
            .iter()
            .find(|s| s.content.lines().next() == Some("module std.coercion"))
            .expect("the conversion requires std.coercion");
        assert!(
            override_file.ends_with(&provider.path),
            "first root should own std.coercion: {}",
            provider.path
        );
        let key = |sources: &[_]| derive_key(sources, entry, &workspace).unwrap();
        let before = key(&first.sources);
        let store = scratch("provider-reads");
        let scope = entry_scope(&store, &workspace, &roots, entry).unwrap();
        let mut manifest = manifest_for(&before, b"product");
        manifest.inputs = Some(
            capture_entry_inputs(&store, &workspace, &roots, entry, &before, &first, &reads)
                .expect("the generated provider is part of discovery"),
        );
        assert!(validate_entry_inputs(&workspace, &scope, entry, &manifest).is_some());

        fs::write(
            fixture.join("elsewhere.dag"),
            "module unrelated.native_key\nfn elsewhere() -> Int { 7 }\n",
        )
        .unwrap();
        assert_eq!(before.digest, key(&prepare().sources).digest);
        fs::remove_file(fixture.join("elsewhere.dag")).unwrap();
        assert!(validate_entry_inputs(&workspace, &scope, entry, &manifest).is_some());
        fs::write(&override_file, format!("{original}\n")).unwrap();
        assert!(validate_entry_inputs(&workspace, &scope, entry, &manifest).is_none());
        fs::remove_dir_all(store).unwrap();
        let after = key(&prepare().sources);
        assert_eq!(before.digest, key(&first.sources).digest);
        let emission = first.emit();
        fs::remove_dir_all(&fixture).unwrap();
        assert!(
            emission.disposition.is_completed(),
            "{:?}",
            emission.disposition
        );
        let changed: Vec<_> = before
            .axes
            .iter()
            .zip(&after.axes)
            .filter_map(|((name, a), (_, b))| (a != b).then_some(*name))
            .collect();
        assert_eq!(changed, ["source_closure"]);
        assert_ne!(before.digest, after.digest);
    }

    // A committed product is a hit under the same key and a miss under any other key: a changed
    // axis changes the digest, so the entry is not found.
    #[test]
    fn committed_product_hits_under_its_key_and_misses_under_a_changed_one() {
        let root = scratch("hit");
        let bin = root.join("bin");
        std::fs::write(&bin, b"emitted-compiler").unwrap();
        let k = key("aaaa");
        commit(
            &root.join("store"),
            &k,
            &bin,
            &manifest_for(&k, b"emitted-compiler"),
        )
        .unwrap();
        assert!(matches!(
            lookup(&root.join("store"), &k),
            Lookup::Hit { .. }
        ));
        assert!(matches!(
            lookup(&root.join("store"), &key("aaab")),
            Lookup::Miss
        ));
    }

    // A corrupted cached executable is refused and left in place, so the next lookup refuses it again.
    #[test]
    fn corrupted_executable_is_refused_and_left_for_the_writer() {
        let root = scratch("corrupt");
        let store = root.join("store");
        let bin = root.join("bin");
        std::fs::write(&bin, b"emitted-compiler").unwrap();
        let k = key("bbbb");
        commit(&store, &k, &bin, &manifest_for(&k, b"emitted-compiler")).unwrap();
        std::fs::write(store.join("bbbb").join(EXECUTABLE), b"tampered").unwrap();
        assert!(matches!(lookup(&store, &k), Lookup::Refused { .. }));
        // A read never deletes: the entry is still there and still refused.
        assert!(matches!(lookup(&store, &k), Lookup::Refused { .. }));
    }

    // THE FIRST LINK OF THE INDEPENDENT-ROOT CHAIN. An entry whose manifest names a DIFFERENT key than the
    // directory it is stored under is refused, before its executable is ever copied out — so a manifest (for
    // another product key) swapped under another key is refused, not trusted, and only THIS run's requested
    // key can admit an entry.
    #[test]
    fn a_manifest_naming_another_key_is_refused_and_is_left() {
        let root = scratch("keymismatch");
        let store = root.join("store");
        let bin = root.join("bin");
        std::fs::write(&bin, b"emitted-compiler").unwrap();
        let k = key("cccc");
        commit(&store, &k, &bin, &manifest_for(&k, b"emitted-compiler")).unwrap();
        // Swap in a manifest naming another key over the same bytes.
        let foreign = manifest_for(&key("dddd"), b"emitted-compiler");
        std::fs::write(
            store.join("cccc").join(MANIFEST),
            serde_json::to_string(&foreign).unwrap(),
        )
        .unwrap();
        assert!(matches!(lookup(&store, &k), Lookup::Refused { .. }));
        // A read never deletes: still there, still refused.
        assert!(matches!(lookup(&store, &k), Lookup::Refused { .. }));
    }

    // Deleting the publish rule makes this red: a skipped red or a pull-request run never publishes.
    #[test]
    fn only_a_completed_red_on_the_merge_queue_publishes() {
        assert!(publication_admitted(true, Some("merge_group")));
        assert!(!publication_admitted(false, Some("merge_group")));
        assert!(!publication_admitted(true, Some("pull_request")));
        assert!(!publication_admitted(true, Some("workflow_dispatch")));
        assert!(!publication_admitted(true, None));
    }

    // An entry whose manifest does not record the red is refused rather than served.
    #[test]
    fn entry_without_the_red_is_refused() {
        let root = scratch("nored");
        let store = root.join("store");
        let bin = root.join("bin");
        std::fs::write(&bin, b"x").unwrap();
        let k = key("cccc");
        let mut m = manifest_for(&k, b"x");
        m.discriminating_red_held = false;
        commit(&store, &k, &bin, &m).unwrap();
        assert!(matches!(lookup(&store, &k), Lookup::Refused { .. }));
    }

    // Each measured input, changed alone, changes the key `derive_key` returns: it folds through
    // `assemble_key`, so dropping an axis there turns this red.
    #[test]
    fn every_axis_reaches_the_key() {
        let base = || AxisInputs {
            producer_compiler: "p".into(),
            source_closure: "s".into(),
            toolchain: "t".into(),
            build_configuration: "b".into(),
            entry: "e".into(),
        };
        let k0 = assemble_key(base()).digest;
        let variants: Vec<AxisInputs> = vec![
            AxisInputs {
                producer_compiler: "X".into(),
                ..base()
            },
            AxisInputs {
                source_closure: "X".into(),
                ..base()
            },
            AxisInputs {
                toolchain: "X".into(),
                ..base()
            },
            AxisInputs {
                build_configuration: "X".into(),
                ..base()
            },
            AxisInputs {
                entry: "X".into(),
                ..base()
            },
        ];
        for v in variants {
            assert_ne!(k0, assemble_key(v).digest);
        }
        assert_eq!(assemble_key(base()).axes.len(), 6);
    }

    // A subject tree on disk, for the whole-source-subject observation controls.
    fn write_subject_tree(name: &str, files: &[(&str, &str)]) -> PathBuf {
        let root = scratch(name);
        for (rel, body) in files {
            let p = root.join(rel);
            std::fs::create_dir_all(p.parent().unwrap()).unwrap();
            std::fs::write(&p, body).unwrap();
        }
        root
    }

    // CROSS-LANE CONTROL (ruling A'): both lanes observe the same KIND of whole-source-subject cause
    // with the ONE observation function and the ONE fold, so given the same tree and toolchain they
    // derive the SAME producer_compiler. A changed tree rekeys it (the whole subject is observed, never
    // stale). This is the identity the restricted route keys NativeCompilerArtifactRequest on.
    #[test]
    fn both_lanes_derive_the_same_producer_identity_for_one_tree_and_toolchain() {
        let tree = write_subject_tree("lanes", &[("src/v1/a.rs", "fn a(){}"), ("Cargo.toml", "x")]);
        // Fast lane: drive the REAL production `derive_key` over the workspace (= tree). Its producer
        // axis is produced only by the shared `derive_producer_identity_for_subject` (side-chat P1-1),
        // so this control fails if the fast lane ever diverges from the one composition.
        let toolchain =
            crate::cli_run::emitted_closure_compile_host::probe_toolchain_identity_for_key()
                .expect("probe the observed toolchain the fast lane folds on");
        let fast_key = derive_key(&[], "dag/e", &tree).expect("derive the fast-lane key");
        let fast_producer = &fast_key.axes[0];
        assert_eq!(
            fast_producer.0, "producer_compiler",
            "axis 0 is the producer compiler"
        );
        // Restricted route: the SAME shared derivation, given the tree and the toolchain derive_key
        // observed. The fast lane's axis must BE this value (hex-folded), not an independent recompose.
        let restricted = derive_producer_identity_for_subject(&tree, &toolchain).unwrap();
        assert_eq!(
            fast_producer.1,
            hex(restricted.as_bytes()),
            "the fast lane's producer axis must be the one shared derivation (one composition, not two)"
        );
        // A changed whole source subject must rekey the FAST lane too, through the real derive_key.
        std::fs::write(tree.join("src/v1/a.rs"), "fn a(){/*changed*/}").unwrap();
        let changed_key = derive_key(&[], "dag/e", &tree).expect("rederive after change");
        assert_ne!(
            fast_key.axes[0].1, changed_key.axes[0].1,
            "a changed whole source subject must rekey the fast lane"
        );
    }

    // PINNED-OUTPUT CONTROL (L2a): the `gunbc compiler-identity` subcommand's body is
    // `cli_run::compiler_identity_for_subject` = `derive_producer_identity_for_subject`. On a FIXED tree
    // (src/v1/a.rs = "fn a(){}", Cargo.toml = "x") and a FIXED observed toolchain it must print exactly the
    // fold's pinned output -- so the subcommand the route reaches via compute_exec is pinned to the one
    // derivation, not to an independently recomputed value. PROVENANCE: sha256:9e22b7d0b51439f39ac6ff8197d850b928ac27dd9416eaf1944b2ae9fab71441
    // is observe_whole_source_subject over those two fixed files (sorted rel/len/bytes SHA-256), folded by
    // compiler_identity_from_causes(WholeSourceSubject{that digest}, "rustc 1.93.0; host: x86_64-unknown-linux-gnu").
    #[test]
    fn the_subcommand_body_prints_the_pinned_fold_output_for_a_fixed_tree() {
        let tree = write_subject_tree("pin", &[("src/v1/a.rs", "fn a(){}"), ("Cargo.toml", "x")]);
        let identity = derive_producer_identity_for_subject(
            &tree,
            "rustc 1.93.0; host: x86_64-unknown-linux-gnu",
        )
        .unwrap();
        assert_eq!(
            identity, "sha256:9e22b7d0b51439f39ac6ff8197d850b928ac27dd9416eaf1944b2ae9fab71441",
            "the subcommand body must print the pinned fold output for the fixed tree and toolchain"
        );
    }

    // NEGATIVE CONTROL (side-chat P2-2): a manifest that exists but is NOT a regular file must REFUSE,
    // never be silently omitted into a "successful" identity. Here Cargo.lock is a DIRECTORY. This is the
    // red's target: restoring `path.is_file()` makes the directory fall through as absent and mint an
    // identity, so this control goes green-when-it-must-not.
    #[test]
    fn a_manifest_that_is_not_a_regular_file_is_refused_not_silently_omitted() {
        let tree = write_subject_tree(
            "badmanifest",
            &[("src/v1/a.rs", "fn a(){}"), ("Cargo.toml", "x")],
        );
        std::fs::create_dir(tree.join("Cargo.lock")).unwrap();
        match derive_producer_identity_for_subject(
            &tree,
            "rustc 1.93.0; host: x86_64-unknown-linux-gnu",
        ) {
            Err(msg) => assert!(
                msg.starts_with("NativeProductKeyInadmissible"),
                "a directory where a manifest must be must refuse as Inadmissible, got {msg}"
            ),
            Ok(identity) => panic!(
                "a directory manifest must not yield an identity; silently omitting it produced {identity}"
            ),
        }
    }

    // POSITIVE complement: PROVEN absence of the optional Cargo.lock stays optional (the pinned fixture
    // relies on it), so a tree with no Cargo.lock still folds -- the refusal is only for inadmissible or
    // unreadable inputs, never for a genuinely absent optional manifest.
    #[test]
    fn a_genuinely_absent_optional_manifest_still_folds() {
        let tree = write_subject_tree(
            "absentlock",
            &[("src/v1/a.rs", "fn a(){}"), ("Cargo.toml", "x")],
        );
        assert!(
            derive_producer_identity_for_subject(&tree, "tc").is_ok(),
            "a genuinely absent optional manifest must not refuse"
        );
    }

    // C4 DERIVE, NEVER PASS IN: the entry point takes only the tree to observe and the observed
    // toolchain and returns their derived identity -- there is no parameter through which a caller
    // could hand a chosen producer identity to the key. The result is a deterministic function of the
    // observed inputs alone.
    #[test]
    fn the_producer_identity_is_derived_from_observation_not_passed_in() {
        let tree = write_subject_tree("derive", &[("src/v1/a.rs", "1")]);
        assert_eq!(
            derive_producer_identity_for_subject(&tree, "tc").unwrap(),
            derive_producer_identity_for_subject(&tree, "tc").unwrap(),
            "the same observed inputs must give the same identity"
        );
        assert_ne!(
            derive_producer_identity_for_subject(&tree, "tc").unwrap(),
            derive_producer_identity_for_subject(&tree, "other").unwrap(),
            "a different observed toolchain rekeys -- it is never a caller-spelled producer axis"
        );
    }

    // C5 SIX AXES AND THE OBSERVED CAUSE: the folded key keeps all six PreMaterializationIdentity
    // axes, and its producer_compiler axis is the whole-source-subject fold of the OBSERVED tree, not
    // a value the caller supplied.
    #[test]
    fn the_producer_axis_is_the_whole_subject_fold_and_the_key_carries_six_axes() {
        let tree = write_subject_tree("axes", &[("src/v1/a.rs", "x"), ("Cargo.toml", "y")]);
        let toolchain = "tc";
        let derived = derive_producer_identity_for_subject(&tree, toolchain).unwrap();
        let k = assemble_key(AxisInputs {
            producer_compiler: derived.clone(),
            source_closure: "sc".into(),
            toolchain: toolchain.into(),
            build_configuration: "bc".into(),
            entry: "dag/e".into(),
        });
        assert_eq!(
            k.axes.len(),
            6,
            "all six PreMaterializationIdentity axes are preserved"
        );
        assert_eq!(k.axes[0].0, "producer_compiler");
        assert_eq!(
            k.axes[0].1,
            hex(derived.as_bytes()),
            "the axis is the whole-subject fold"
        );
    }

    #[test]
    fn native_reuse_needs_the_derived_roster_and_every_row_observation() {
        use crate::cli_run::{demand_acquire, process_workspace_root, resolved_program_store};
        let workspace = process_workspace_root();
        let roots = vec!["dag".to_string()];
        let (roster, reads) = demand_acquire::with_read_facts(|| {
            demand_acquire::read_derived_roster_module_under(
                &workspace,
                "gunbc.layout_namespace_row.roster",
                |_| true,
            )
            .unwrap()
            .expect("the CLI imports the derived layout roster")
        });
        let facts =
            resolved_program_store::observe_read_set(&workspace, &reads, &im::HashMap::new())
                .unwrap();
        let held =
            |source, facts: &[_]| derived_entry_source_held(&workspace, &roots, source, facts);
        assert!(held(&roster, &facts));
        for kind in ["file", "dir"] {
            let mut partial = facts.clone();
            let index = partial.iter().position(|f| f.kind == kind).unwrap();
            partial.remove(index);
            assert!(!held(&roster, &partial));
        }
        let mut altered = (*roster).clone();
        altered.content.push_str("\n");
        assert!(!held(&altered, &facts));
        assert!(!derived_entry_source_held(
            &workspace,
            &["src/v2".into()],
            &roster,
            &facts
        ));
    }

    #[test]
    fn native_entry_reuse_checks_the_complete_read_set_before_resolution() {
        use crate::cli_run::{
            demand_acquire, emission, process_workspace_root, CompileRequest, IndexResidency,
        };
        use crate::v1_compiler_artifact::{RenderTarget, RustEmitOutputForm};
        let workspace = process_workspace_root();
        let fixture = workspace
            .join("target")
            .join(format!("native-preresolve-{}", std::process::id()));
        let store = scratch("preresolve");
        let sources = fixture.join("src");
        std::fs::create_dir_all(&sources).unwrap();
        let entry_file = sources.join("entry.dag");
        let provider = sources.join("dependency.dag");
        std::fs::write(&entry_file, "module fixture.entry\nimport fixture.dependency { answer }\nfn get() -> Int { answer() }\n").unwrap();
        let definition = "module fixture.dependency\nfn answer() -> Int { 42 }\n";
        std::fs::write(&provider, definition).unwrap();
        let entry = entry_file
            .strip_prefix(&workspace)
            .unwrap()
            .to_str()
            .unwrap();
        let roots = [sources.to_str().unwrap().to_string()];
        let request = CompileRequest::entry(
            &roots,
            entry,
            true,
            RenderTarget::Rust,
            RustEmitOutputForm::WorkspaceFinalFiles,
        );
        let (prepared, reads) = demand_acquire::with_read_facts(|| {
            emission::prepare(&request, IndexResidency::SharedProcessPool)
                .unwrap_or_else(|failure| panic!("{}: {}", failure.phase, failure.cause))
        });
        let k = derive_key(&prepared.sources, entry, &workspace).unwrap();
        let mut manifest = manifest_for(&k, b"exe");
        manifest.inputs = Some(
            capture_entry_inputs(&store, &workspace, &roots, entry, &k, &prepared, &reads)
                .expect("the entry and its dependency must be observed"),
        );
        let run = prepared.emit();
        manifest.inputs = capture_entry_emission(manifest.inputs.take().unwrap(), &run);
        let product = entry_dir(&store, &k);
        let exe = store.join("product");
        std::fs::write(&exe, b"exe").unwrap();
        commit(&store, &k, &exe, &manifest).unwrap();
        let write = |m: &Manifest| {
            std::fs::write(product.join(MANIFEST), serde_json::to_vec(m).unwrap()).unwrap()
        };
        let probe = || probe_entry(&store, &workspace, &roots, entry);
        let hit = probe().expect("unchanged entry");
        assert_eq!(hit.key.digest, k.digest);
        assert_eq!(hit.reads.facts, reads.facts);
        assert_eq!(hit.emission.files, run.emissions[0].result.files);
        assert_eq!(hit.emission.edges, run.emissions[0].result.emitted_edges);
        assert_eq!(hit.emission.crates, run.emissions[0].result.rust_crates);
        // Compare the actual files realized by the two routes, including the
        // local Cargo.lock projection. Neither gets the other writer's root.
        use crate::cli_run::emitted_closure_compile_host as host;
        let original = host::local_emit_compile_probe_root().unwrap();
        let served = host::local_emit_compile_probe_root().unwrap();
        let emitted = host::write_probe_crate(&run, &original, entry).unwrap();
        let replayed = host::write_probe_crate_files(
            &hit.emission.files,
            &hit.emission.edges,
            &hit.emission.crates,
            &served,
            entry,
        )
        .unwrap();
        assert_eq!(emitted.files, replayed.files);
        assert_ne!(emitted.root, replayed.root);
        for path in &emitted.files {
            assert_eq!(
                std::fs::read(emitted.root.join(path)).unwrap(),
                std::fs::read(replayed.root.join(path)).unwrap(),
                "different workspace bytes in {path}"
            );
        }
        let saved = std::fs::read(product.join(LOCAL_EMISSION)).unwrap();
        std::fs::remove_file(product.join(LOCAL_EMISSION)).unwrap();
        assert!(probe().is_none());
        std::fs::write(product.join(LOCAL_EMISSION), b"{}").unwrap();
        assert!(probe().is_none());
        std::fs::write(product.join(LOCAL_EMISSION), saved).unwrap();
        assert!(probe_entry(&store, &workspace, &roots, "another.dag").is_none());
        assert!(probe_entry(&store, &workspace, &[], entry).is_none());
        std::fs::write(fixture.join("unrelated.txt"), "still current").unwrap();
        assert!(probe().is_some());
        std::fs::write(&provider, definition.replace("42", "43")).unwrap();
        assert!(probe().is_none());
        std::fs::write(&provider, definition).unwrap();
        let new_member = sources.join("new.dag");
        std::fs::write(
            &new_member,
            "module fixture.new\nfn member() -> Int { 2 }\n",
        )
        .unwrap();
        assert!(probe().is_none());
        std::fs::remove_file(new_member).unwrap();
        assert!(probe().is_some());
        manifest.discriminating_red_held = false;
        write(&manifest);
        assert!(probe().is_none());
        manifest.discriminating_red_held = true;
        manifest.inputs.as_mut().unwrap().read_set.clear();
        write(&manifest);
        assert!(probe().is_none());
        manifest.inputs = None;
        write(&manifest);
        assert!(probe().is_none());
        std::fs::remove_file(product.join(MANIFEST)).unwrap();
        std::fs::create_dir(product.join(MANIFEST)).unwrap();
        assert!(probe().is_none());
        assert!(matches!(lookup(&store, &k), Lookup::Refused { .. }));

        // A followed directory can acquire a new provider outside the root.
        // An in-memory acquisition must record this even without a CI receipt.
        #[cfg(unix)]
        {
            use crate::cli_run::resolved_program_store::{manifest_holds, observe_read_set};
            let more = fixture.join("more");
            std::fs::create_dir(&more).unwrap();
            std::os::unix::fs::symlink(&more, sources.join("linked")).unwrap();
            let (result, held) = demand_acquire::with_read_facts(|| {
                crate::cli_run::collect_dag_files_typed(&sources, &mut Vec::new())
            });
            assert!(result.is_ok());
            let facts = observe_read_set(&workspace, &held, &Default::default()).unwrap();
            assert!(manifest_holds(&workspace, &facts).unwrap());
            std::fs::write(more.join("added.dag"), "module fixture.added\n").unwrap();
            assert!(!manifest_holds(&workspace, &facts).unwrap());
        }
        std::fs::remove_dir_all(fixture).unwrap();
        std::fs::remove_dir_all(store).unwrap();
    }

    // C6 PERSISTED ARTIFACT: a committed compiler artifact carries the executable AND its build
    // diagnostics together; a verified Hit returns both, so a stored compiler is never reduced to a
    // bare binary that has lost the build that made it.
    #[test]
    fn a_committed_artifact_persists_the_executable_and_its_build_diagnostics() {
        let root = scratch("persist");
        let store = root.join("store");
        let bin = root.join("bin");
        std::fs::write(&bin, b"the-compiler-binary").unwrap();
        let k = key("abcd");
        let mut m = manifest_for(&k, b"the-compiler-binary");
        m.warning_count = 2;
        m.warning_headers = vec!["warning: unused".into(), "warning: dead".into()];
        m.exit_status = 0;
        commit(&store, &k, &bin, &m).unwrap();
        match lookup(&store, &k) {
            Lookup::Hit {
                executable,
                verified_bytes,
                manifest,
            } => {
                assert_eq!(std::fs::read(&executable).unwrap(), b"the-compiler-binary");
                // The verified bytes travel with the hit, so the restore writes them without re-reading
                // or re-hashing the store — the same bytes, hashed once in `lookup`.
                assert_eq!(verified_bytes, b"the-compiler-binary");
                assert_eq!(manifest.warning_count, 2);
                assert_eq!(manifest.warning_headers.len(), 2);
                assert_eq!(manifest.binary_sha256, hex(b"the-compiler-binary"));
            }
            other => panic!("expected a Hit, got {other:?}"),
        }
    }

    // Defect: a restored entry that fails verification stayed in place and the cold commit treated the
    // existing directory as success, dropping the fresh build. Commit must replace a refused entry.
    #[test]
    fn a_refused_entry_is_replaced_by_the_verified_build_and_marked() {
        let root = scratch("replace");
        let store = root.join("store");
        let bin = root.join("bin");
        std::fs::write(&bin, b"fresh-build").unwrap();
        let k = key("dddd");
        std::fs::create_dir_all(store.join("dddd")).unwrap();
        std::fs::write(store.join("dddd").join(EXECUTABLE), b"planted").unwrap();
        std::fs::write(store.join("dddd").join(MANIFEST), b"{}").unwrap();
        assert!(matches!(lookup(&store, &k), Lookup::Refused { .. }));
        commit(&store, &k, &bin, &manifest_for(&k, b"fresh-build")).unwrap();
        assert!(matches!(lookup(&store, &k), Lookup::Hit { .. }));
        assert!(store.join("dddd").join(COMMITTED_MARKER).exists());
    }

    // A verified existing entry (a peer won, or a verified restore) is left as it is and is NOT
    // marked, so save does not republish what this run did not build.
    #[test]
    fn a_verified_existing_entry_is_kept_and_not_marked() {
        let root = scratch("keep");
        let store = root.join("store");
        let bin = root.join("bin");
        std::fs::write(&bin, b"peer").unwrap();
        let k = key("eeee");
        let mut m = manifest_for(&k, b"peer");
        m.discriminating_red_held = true;
        std::fs::create_dir_all(store.join("eeee")).unwrap();
        std::fs::write(store.join("eeee").join(EXECUTABLE), b"peer").unwrap();
        std::fs::write(
            store.join("eeee").join(MANIFEST),
            serde_json::to_string(&m).unwrap(),
        )
        .unwrap();
        commit(&store, &k, &bin, &m).unwrap();
        assert!(matches!(lookup(&store, &k), Lookup::Hit { .. }));
        assert!(!store.join("eeee").join(COMMITTED_MARKER).exists());
    }

    // Defect: the workflow makes only the job-private root; the restore installs into
    // `<root>/native-products/<key>`, ENOENT when that directory is missing. The restore prepares the
    // store directory first, and a no-credential attempt returns a cause-bearing outcome.
    #[test]
    fn restore_into_a_fresh_root_has_a_store_directory_to_install_into() {
        let root = scratch("fresh");
        let store = root.join(STORE_DIR);
        assert!(!store.exists());
        std::env::set_var("WIF_ACCESS_TOKEN", "x");
        let k = key("ffff");
        // No spawnable closure here: the attempt fails at transfer, after the directory exists.
        let out = restore_from_shared_store(&[], &store, &k, &root);
        std::env::remove_var("WIF_ACCESS_TOKEN");
        assert!(store.is_dir(), "outcome {out:?}");
        assert!(matches!(out, RestoreOutcome::Unavailable { .. }));
        // The install the .dag entry performs, on that store: mv -T of an extracted key directory.
        let extracted = root.join("scratch").join("ffff");
        std::fs::create_dir_all(&extracted).unwrap();
        let status = std::process::Command::new("mv")
            .arg("-T")
            .arg(&extracted)
            .arg(store.join("ffff"))
            .status()
            .unwrap();
        assert!(status.success());
        // Control: the same mv into a root whose store directory was never made is the ENOENT.
        let bare = scratch("fresh-bare");
        std::fs::create_dir_all(root.join("scratch2")).unwrap();
        let status = std::process::Command::new("mv")
            .arg("-T")
            .arg(root.join("scratch2"))
            .arg(bare.join(STORE_DIR).join("ffff"))
            .status()
            .unwrap();
        assert!(!status.success());
    }

    #[test]
    fn a_missing_credential_is_a_cause_bearing_miss_and_the_receipt_counts_it_once() {
        let root = scratch("receipt");
        let store = root.join(STORE_DIR);
        std::env::remove_var("WIF_ACCESS_TOKEN");
        let k = key("1111");
        let out = restore_from_shared_store(&[], &store, &k, &root);
        let RestoreOutcome::Unavailable { cause, .. } = out else {
            panic!("expected a miss")
        };
        assert_eq!(cause, "auth");
        record_outcome(&store, "e", &k, "miss", Some(cause), None);
        let text = std::fs::read_to_string(root.join(RECEIPT)).unwrap();
        assert_eq!(text.lines().count(), 1);
        assert!(text.contains("\"cause\":\"auth\"") && text.contains("\"outcome\":\"miss\""));
    }
}
