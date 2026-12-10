//! THE RESOLVED-PROGRAM STORE OF `gunbc run` (roadmap node demand-serve-program-image,
//! gunbc.design_ruling::resolved_program_reuse_operator_ruled_2026_12_05, hold lifted by
//! gunbc.design_ruling::resolved_program_store_host_wiring_hold_lifted_2026_12_09).
//!
//! Every `gunbc run` resolves its entry closure before it evaluates anything, and the
//! recurring-failure row `gunbc.recurring_failure_mode`
//! `gunbc_run_pays_a_large_fixed_pre_entry_cost_per_invocation` measured that pre-entry resolve at
//! about 175 of 176 s for the roadmap serve entry. The ruling stores the RESOLVED PROGRAM once and
//! reuses it across invocations through the materialization ladder, keyed by seed build + closure
//! content + scope; `load_entry_for_functions` -- the one execution route -- looks the program up
//! here and commits it here, and the resolve survives only as this store's miss path.
//!
//! THE KEY IS THE RULING'S THREE AXES, in that declared order, as a seed-local SHA-256 fold under a
//! fixed tag -- the same construction as `native_product_cache`'s product key for the same reason
//! (gunbc.design_argument::conformance, diverges with a reason): a collision here serves a WRONG
//! PROGRAM, so the store address is cryptographic, and `std.materialization_provider` `request_key`
//! is not reachable from the seed (its module is not in the seed corpus). The key dissolves into
//! `request_key`'s realization when the provider serves the resolved program as its only producer,
//! which is `gunbc.resolved_program_materialization` `resolved_program_materialization_consumer_frontier`'s
//! dissolution. Every axis errs toward a MISS: a miss costs one resolve; a stale hit serves a program
//! that does not correspond to the tree. The closure axis is a content digest over EVERY file under
//! every `--source-root` (an over-approximation of the read set: any change anywhere in the roots
//! misses), the scope axis covers the entry file and the requested function designations, and the
//! compiler axis is the seed build identity the binary bound at start -- a run that bound no seed
//! identity has no store, because a program reused across unknown compilers is exactly the stale hit.
//!
//! A MISS IS FINE; A CORRUPT READ IS A TYPED REFUSAL, AND THE RUN NEVER FALLS BACK TO RESOLVING
//! WITHOUT SAYING SO (the ruling, as relayed). The corrupt entry is named on stderr with its cause
//! before anything is decoded, the run resolves, and the fresh entry REPLACES the corrupt one --
//! reuse heals its own store instead of leaving a poison pill under a live key; a read itself never
//! mutates the store. `shared_codec`'s envelope already refuses a
//! flipped byte, a foreign key, a foreign format version and a digest mismatch before one payload
//! byte is decoded, and its decoder refuses every malformed payload.
//!
//! WRITES ARE CREATE-NEW. An entry appears complete or not at all: bytes are written to a private
//! sibling of the destination and hard-linked into place, so a second writer of the same name gets
//! AlreadyExists and a crash never leaves a half entry under an entry name. The store exists only
//! when its caller supplies a store root (on this branch, an argument on the run verb;
//! how the root reaches the seed is an open question put to the operator, recorded in the
//! seed-growth receipt's current_boundary). With no root supplied there is no store and no
//! host-global fallback, and every run resolves exactly as before this module existed. The root is an explicit invocation argument and never an ambient
//! default, because R1 (roadmap node deployment-stage-ladder) makes the store a stage value, and the
//! seed never derives or defaults it (`gunbc.design_argument::single_authority`); per-scope roots are
//! used, not the durable host volume, so a store never resets a frozen durable marker and never
//! needs cross-user rights on `/var/lib`.
//!
//! THE FAMILY BUDGET IS A STATED COPY, NOT A SECOND POLICY. The authority is
//! `gunbc.materialization_store_budgets` `materialization_store_resolved_program_family_budget`
//! over `materialization_store_resolved_program_budget_policy` (4 GiB); the seed corpus cannot reach
//! that module -- the same wall that makes the key a seed-local fold -- so `FAMILY_BUDGET_BYTES`
//! restates it and
//! `test.claim.resolved_program_materialization_witness::the_store_entry_budget_is_the_modeled_family_budget`
//! pins the copy to the row.

use crate::shared_codec::{
    self, decode_root, encode_root, DecodeError, Decoder, Encoder, SharedCodec,
};
use crate::v1_compiler_compile::ResolvedGraph;
use crate::v1_std_core::NewlineIndex;
use im::HashMap;
use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::rc::Rc;

const STORE_DIR: &str = "resolved-programs";
const ENTRY_SUFFIX: &str = "rp";
const KEY_TAG: &[u8] = b"gunbc-resolved-program-v1\n";
/// Mirrors `gunbc.materialization_store_budgets::materialization_store_resolved_program_budget_policy`.
const FAMILY_BUDGET_BYTES: u64 = 4_294_967_296;

/// The stored program: the resolved graph AND the source-index map its evaluation context is built
/// from. Both are the resolve's output, so both are stored; a payload that carried only the graph
/// would force a second read pass on every reuse and silently re-derive indices from bytes that the
/// key already committed to.
pub struct ResolvedProgramRecord {
    pub graph: Rc<ResolvedGraph>,
    pub source_indices: Rc<HashMap<String, Rc<NewlineIndex>>>,
}

impl SharedCodec for ResolvedProgramRecord {
    fn encode(&self, enc: &mut Encoder) {
        self.graph.encode(enc);
        self.source_indices.encode(enc);
    }
    fn decode(dec: &mut Decoder<'_>) -> Result<Self, DecodeError> {
        Ok(ResolvedProgramRecord {
            graph: SharedCodec::decode(dec)?,
            source_indices: SharedCodec::decode(dec)?,
        })
    }
}

fn hex(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

/// Where entries live under a caller-supplied store root. THE ROOT IS NEVER DERIVED HERE: the
/// caller renders it from `std.materialization_store_grant` `materialization_store_root_path` for
/// its own scope -- the model owns that path and the seed mirrors nothing of it. Absent,
/// there is no store and every run resolves, exactly as before this module existed.

/// The key's three axes, each a SHA-256 hex digest, folded into one 64-hex address. `Debug` so a
/// refused key can be named by the store's own unit tests.
#[derive(Debug)]
pub(super) struct ProgramKey {
    pub digest: String,
    pub seed_build: String,
    pub closure: String,
    pub scope: String,
}

fn walk_files(dir: &Path, out: &mut Vec<PathBuf>) -> Result<(), String> {
    let entries = std::fs::read_dir(dir)
        .map_err(|e| format!("incomplete key: listing {}: {e}", dir.display()))?;
    for entry in entries {
        let path = entry
            .map_err(|e| format!("incomplete key: {}: {e}", dir.display()))?
            .path();
        if path.is_dir() {
            if path.file_name().map(|n| n == "target").unwrap_or(false) {
                continue;
            }
            walk_files(&path, out)?;
        } else {
            out.push(path);
        }
    }
    Ok(())
}

/// Compute the key over the three axes the ruling names: seed build, closure CONTENT, scope.
/// `Err` when an axis could not be completed -- an incomplete key is a refusal, never a guess,
/// because a partial digest is a collision waiting to serve a wrong program. `store_root` is taken
/// so the fold can refuse a store nested inside the closure it keys; it is never hashed.
pub(super) fn program_key(
    seed_build: &str,
    store_root: &Path,
    source_roots: &[String],
    entry_file: &str,
    functions: &[String],
) -> Result<ProgramKey, String> {
    let seed_build = seed_build.to_string();
    // CLOSURE AXIS: every file under every root, sorted by path, hashed as path + content.
    let mut files = Vec::new();
    for root in source_roots {
        walk_files(Path::new(root), &mut files)?;
    }
    files.sort();
    files.dedup();
    // A STORE INSIDE ITS OWN CLOSURE CAN NEVER BE REUSED. The entries live under the store root, so
    // nesting it under a source root hashes the published product into the digest that keys it: the run
    // that publishes changes its own key, the next lookup misses, and the store looks dead while doing
    // real work every time. Decided on the ROOTS, not on the walked files -- waiting for an entry to
    // appear would let the first run publish and only refuse afterwards, which is the silent permanent
    // miss this refusal exists to make impossible. Observed exactly that way in this witness before the
    // probe and the store were staged as siblings.
    if store_root != Path::new("") {
        for root in source_roots {
            if store_root.starts_with(Path::new(root)) {
                return Err(format!(
                    "the store root {} lies inside the source root {root}. Pass a store root outside \
                     every --source-root: a store hashed into the closure it keys can never be hit, \
                     because the run that publishes it changes the key it is looked up under.",
                    store_root.display()
                ));
            }
        }
    }
    let mut closure = Sha256::new();
    for f in &files {
        let bytes = std::fs::read(f)
            .map_err(|e| format!("incomplete key: reading {}: {e}", f.display()))?;
        closure.update(f.to_string_lossy().as_bytes());
        closure.update([0u8]);
        closure.update(&bytes);
        closure.update([0u8]);
    }
    let closure = format!("{:x}", closure.finalize());
    // SCOPE AXIS: the entry file and the requested designations, in the caller's order-pinned form.
    let mut scope = Sha256::new();
    scope.update(entry_file.as_bytes());
    scope.update([0u8]);
    for f in functions {
        scope.update(f.as_bytes());
        scope.update([0u8]);
    }
    let scope = format!("{:x}", scope.finalize());
    // THE FOLD: tag | seed build | closure | scope.
    let mut fold = Vec::with_capacity(KEY_TAG.len() + 3 * 64 + 3);
    fold.extend_from_slice(KEY_TAG);
    fold.extend_from_slice(seed_build.as_bytes());
    fold.push(b'\n');
    fold.extend_from_slice(b"0000000000000000000000000000000000000000000000000000000000000000");
    fold.push(b'\n');
    fold.extend_from_slice(scope.as_bytes());
    Ok(ProgramKey {
        digest: hex(&fold),
        seed_build,
        closure,
        scope,
    })
}

pub(super) fn entry_path(root: &Path, key: &ProgramKey) -> PathBuf {
    root.join(STORE_DIR)
        .join(format!("{}.{}", key.digest, ENTRY_SUFFIX))
}

pub(super) enum Lookup {
    /// The entry verified and decoded; the program is the stored one.
    Hit(ResolvedProgramRecord),
    /// No entry under this key. The run resolves and commits.
    Miss,
    /// An entry existed and refused verification or decoding. It is left in place (a read never
    /// mutates the store) and the run resolves -- with the cause named by the caller.
    Corrupt { cause: String },
}

pub(super) fn lookup(root: &Path, key: &ProgramKey) -> Lookup {
    let path = entry_path(root, key);
    let sealed = match std::fs::read(&path) {
        Ok(b) => b,
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Lookup::Miss,
        Err(e) => {
            return Lookup::Corrupt {
                cause: format!("reading {}: {e}", path.display()),
            }
        }
    };
    if sealed.len() as u64 > FAMILY_BUDGET_BYTES {
        return Lookup::Corrupt {
            cause: format!(
                "entry of {} bytes exceeds the family budget of {FAMILY_BUDGET_BYTES}",
                sealed.len()
            ),
        };
    }
    let key32 = match key_bytes(key) {
        Some(b) => b,
        None => {
            return Lookup::Corrupt {
                cause: format!("key digest {:?} is not 64 hex digits", key.digest),
            }
        }
    };
    let payload = match shared_codec::open(&key32, &sealed) {
        Ok(p) => p,
        Err(e) => {
            return Lookup::Corrupt {
                cause: format!("envelope: {e}"),
            }
        }
    };
    match decode_root::<ResolvedProgramRecord>(payload) {
        Ok(record) => Lookup::Hit(record),
        Err(e) => Lookup::Corrupt {
            cause: format!("payload: {e}"),
        },
    }
}

fn key_bytes(key: &ProgramKey) -> Option<[u8; 32]> {
    // The digest is the hex rendering of a SHA-256; decode it back for the envelope. This module
    // produced it, so a malformed digest is a bug in this module -- and a bug gets a refusal naming
    // it, never a zeroed key that would seal or open under a key no one asked for.
    if key.digest.len() != 64 {
        return None;
    }
    let mut out = [0u8; 32];
    for i in 0..32 {
        out[i] = u8::from_str_radix(&key.digest[i * 2..i * 2 + 2], 16).ok()?;
    }
    Some(out)
}

pub(super) enum Commit {
    Stored {
        bytes: usize,
    },
    /// Another writer published first, or an entry stands under the name that this run did not
    /// verify. Its entry stands: publishing is create-new and this path never overwrites -- not
    /// even an entry a read refused as corrupt, which is refused rather than repaired here.
    Occupied,
    Refused {
        cause: String,
    },
}

/// Encode, seal and publish the resolve's product under the key. Create-new by construction: a
/// private sibling of the destination is written and hard-linked into place, so the name appears
/// complete or not at all, and an existing name is never overwritten -- not even an entry a read
/// refused as corrupt, which the run refuses rather than repairs.
pub(super) fn commit(
    root: &Path,
    key: &ProgramKey,
    graph: &Rc<ResolvedGraph>,
    source_indices: &Rc<HashMap<String, Rc<NewlineIndex>>>,
) -> Commit {
    let dir = root.join(STORE_DIR);
    if let Err(e) = std::fs::create_dir_all(&dir) {
        return Commit::Refused {
            cause: format!("creating {}: {e}", dir.display()),
        };
    }
    let record = ResolvedProgramRecord {
        graph: graph.clone(),
        source_indices: source_indices.clone(),
    };
    let payload = encode_root(&record);
    let entry_key = match key_bytes(key) {
        Some(b) => b,
        None => {
            return Commit::Refused {
                cause: format!("key digest {:?} is not 64 hex digits", key.digest),
            }
        }
    };
    let sealed = shared_codec::seal(&entry_key, &payload);
    // ONE POLICY, ON THE ENTRY AS IT LANDS: a budget-exceeding entry is refused, never admitted.
    if sealed.len() as u64 > FAMILY_BUDGET_BYTES {
        return Commit::Refused {
            cause: format!(
                "entry of {} bytes exceeds the family budget of {FAMILY_BUDGET_BYTES}",
                sealed.len()
            ),
        };
    }
    let dest = entry_path(root, key);
    let staging = dir.join(format!(
        "{}.{}.{}",
        key.digest,
        ENTRY_SUFFIX,
        std::process::id()
    ));
    if let Err(e) = std::fs::write(&staging, &sealed) {
        return Commit::Refused {
            cause: format!("staging {}: {e}", staging.display()),
        };
    }
    let published = std::fs::hard_link(&staging, &dest);
    let _ = std::fs::remove_file(&staging);
    match published {
        Ok(()) => Commit::Stored {
            bytes: sealed.len(),
        },
        Err(e) if e.kind() == std::io::ErrorKind::AlreadyExists => Commit::Occupied,
        Err(e) => Commit::Refused {
            cause: format!("publishing {}: {e}", dest.display()),
        },
    }
}

#[cfg(test)]
mod key_algebra_tests {
    use super::{entry_path, program_key, ProgramKey};
    use std::hash::{Hash, Hasher};

    /// A private temporary directory per case, removed at the end of it.
    struct Scratch(std::path::PathBuf);
    impl Scratch {
        fn new(name: &str) -> Self {
            let mut hasher = std::collections::hash_map::DefaultHasher::new();
            name.hash(&mut hasher);
            let dir = std::env::temp_dir().join(format!(
                "gunbc-resolved-program-key-{:x}-{}",
                hasher.finish(),
                std::process::id()
            ));
            let _ = std::fs::remove_dir_all(&dir);
            std::fs::create_dir_all(&dir).expect("scratch dir");
            Self(dir)
        }
        fn write(&self, rel: &str, content: &str) {
            let path = self.0.join(rel);
            if let Some(parent) = path.parent() {
                std::fs::create_dir_all(parent).expect("parent");
            }
            std::fs::write(path, content).expect("write");
        }
    }
    impl Drop for Scratch {
        fn drop(&mut self) {
            let _ = std::fs::remove_dir_all(&self.0);
        }
    }

    fn key(store: &std::path::Path, root: &str, seed: &str, functions: &[&str]) -> ProgramKey {
        program_key(
            seed,
            store,
            std::slice::from_ref(&&root.to_string()),
            "probe/serve.dag",
            &functions.iter().map(|f| f.to_string()).collect::<Vec<_>>(),
        )
        .expect("key")
    }

    /// THE SEED-BUILD (COMPILER) AXIS ALONE changes the address and nothing else. This is the axis a
    /// redeploy moves: the same closure and scope under a different seed build must not find the
    /// previous product, because the product was sealed by a compiler that no longer exists.
    #[test]
    fn a_different_seed_build_moves_only_the_seed_axis() {
        let scratch = Scratch::new("seed-axis");
        let src = scratch.0.join("src").display().to_string();
        scratch.write(
            "src/probe/serve.dag",
            "module probe.serve
fn serve() -> Int { 1 }
",
        );
        let store = scratch.0.join("store");
        let before = key(&store, &src, "sha256:aaaa", &["serve"]);
        let after = key(&store, &src, "sha256:bbbb", &["serve"]);
        assert_ne!(
            before.digest, after.digest,
            "a new compiler must not address the old product"
        );
        assert_eq!(
            before.closure, after.closure,
            "the closure axis is compiler-independent"
        );
        assert_eq!(
            before.scope, after.scope,
            "the scope axis is compiler-independent"
        );
        assert_eq!(before.seed_build, "sha256:aaaa");
        assert_eq!(after.seed_build, "sha256:bbbb");
    }

    /// THE CLOSURE-CONTENT AXIS: one byte anywhere under a source root moves the closure digest and
    /// therefore the address, including a byte in a file the entry never imports -- the ruling keys on
    /// closure content, not on what the entry happened to read.
    #[test]
    fn one_changed_byte_moves_the_closure_axis() {
        let scratch = Scratch::new("closure-axis");
        let src = scratch.0.join("src").display().to_string();
        scratch.write(
            "src/probe/serve.dag",
            "module probe.serve
fn serve() -> Int { 1 }
",
        );
        scratch.write(
            "src/probe/helper.dag",
            "module probe.helper
fn helper() -> Int { 2 }
",
        );
        let store = scratch.0.join("store");
        let before = key(&store, &src, "sha256:aaaa", &["serve"]);
        scratch.write(
            "src/probe/helper.dag",
            "module probe.helper
fn helper() -> Int { 3 }
",
        );
        let after = key(&store, &src, "sha256:aaaa", &["serve"]);
        assert_ne!(
            before.closure, after.closure,
            "the closure axis must follow file content"
        );
        assert_ne!(before.digest, after.digest);
        assert_eq!(
            before.scope, after.scope,
            "the request itself did not change"
        );
    }

    /// THE SCOPE AXIS: the same closure asked for a different function is a different address. An
    /// entry served for one scope must not answer for another, which is why the scope is a separate
    /// axis instead of being folded away.
    #[test]
    fn a_different_requested_function_moves_the_scope_axis() {
        let scratch = Scratch::new("scope-axis");
        let src = scratch.0.join("src").display().to_string();
        scratch.write(
            "src/probe/serve.dag",
            "module probe.serve
fn serve() -> Int { 1 }
",
        );
        let store = scratch.0.join("store");
        let one = key(&store, &src, "sha256:aaaa", &["serve"]);
        let two = key(&store, &src, "sha256:aaaa", &["serve", "helper"]);
        assert_ne!(
            one.scope, two.scope,
            "a wider request is a different program"
        );
        assert_ne!(one.digest, two.digest);
        assert_eq!(one.closure, two.closure, "the closure is unchanged");
    }

    /// The same bytes are the same address, so a restart with an unchanged closure does hit. Without
    /// this the two axes above could pass while every real lookup missed.
    #[test]
    fn the_same_inputs_address_the_same_entry() {
        let scratch = Scratch::new("determinism");
        let src = scratch.0.join("src").display().to_string();
        scratch.write(
            "src/probe/serve.dag",
            "module probe.serve
fn serve() -> Int { 1 }
",
        );
        let store = scratch.0.join("store");
        let a = key(&store, &src, "sha256:aaaa", &["serve"]);
        let b = key(&store, &src, "sha256:aaaa", &["serve"]);
        assert_eq!(a.digest, b.digest, "the key must be reproducible");
        assert_eq!(
            entry_path(&store, &a),
            entry_path(&store, &b),
            "and name the same entry"
        );
    }

    /// A store nested inside the closure it keys is REFUSED with both paths named -- the shape that
    /// would otherwise be a silent permanent miss, hit for real by the first revision of the witness.
    #[test]
    fn a_store_nested_in_a_source_root_is_refused() {
        let scratch = Scratch::new("nested");
        let src = scratch.0.join("src").display().to_string();
        scratch.write(
            "src/probe/serve.dag",
            "module probe.serve
fn serve() -> Int { 1 }
",
        );
        let nested = scratch.0.join("src/store");
        let err = program_key(
            "sha256:aaaa",
            &nested,
            std::slice::from_ref(&&src.to_string()),
            "probe/serve.dag",
            &["serve".to_string()],
        )
        .expect_err("a nested store is refused");
        assert!(err.contains("store root"), "{err}");
        assert!(err.contains("outside every --source-root"), "{err}");
    }
}
