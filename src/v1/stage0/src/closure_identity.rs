// Seed-retained keying (gunbc.design_argument::self_hosting seed-retained HAND-RUST). These derivations name WHAT a resolve or a
// witness is about -- a closure's content, the compiler that judges it, and a witness function
// over that closure -- and are consumed by the in-process resolved-graph memo, the typed-module
// key (std.interface_summary typed_module_key), the floor's per-row work key and the emitted
// compiler's identity. They are keying, not caching: they moved here unchanged from the deleted
// cross-process resolved-graph disk tier, whose store never served a hit after its JSON
// representation was disarmed. The seed strings below are preserved byte-for-byte so every key a
// receipt already carries stays the same key.
//
// Compiler identity is DERIVED FROM WHAT CAUSES THE COMPILER: its read set (the declared inputs
// that build the seed, `gunbc.seed_build_inputs`, narrowed to the crates the executable links) and
// the toolchain that compiled it, folded under a tag of its own — see `transform_content_digest`.
// It is deliberately not the running image's content hash and not the checkout's commit: the binary
// embeds the commit, so a corpus-only commit used to re-key every module. Both axes are observed by
// the build and carried in the image, which is also what keeps the guest or store unit that runs
// `gunbc test` free of any toolchain to observe.

use std::rc::Rc;
use std::sync::OnceLock;

use sha2::{Digest, Sha256};

use crate::v1_compiler_compile::SourceFile;
use crate::v1_rt::{self, Hash};

pub fn closure_content_digest(sources: &[Rc<SourceFile>]) -> Hash {
    let mut pairs: Vec<(String, &str)> = sources
        .iter()
        .map(|s| {
            let module = crate::cli_run::extract_module_path_public(&s.content)
                .unwrap_or_else(|| s.path.clone());
            (module, s.content.as_str())
        })
        .collect();
    pairs.sort_by(|a, b| a.0.cmp(&b.0));
    let mut acc = v1_rt::atom_identity_hash("resolved-graph-closure-v1".to_string());
    for (module, content) in pairs {
        acc = v1_rt::hash_combine(acc, v1_rt::atom_identity_hash(module));
        acc = v1_rt::hash_combine(acc, v1_rt::atom_identity_hash(content.to_string()));
    }
    acc
}

/// The tag that makes the native compiler's identity its OWN quantity, and the axis tags that name
/// which input is which inside the fold. The build slice identity is a hash over the very sources
/// this identity is keyed on; with no tag of its own the two quantities could be brought into
/// agreement, and `native_route_reading`
/// `witness_the_seed_binary_and_the_build_slice_are_not_one_quantity` is the precedent that carried
/// quantities of a seed stay distinguishable. The version suffix is the preimage contract: a field
/// added to the fold bumps it, so an identity derived under one contract is never read as one
/// derived under another.
pub const COMPILER_IDENTITY_TAG: &str = "gunbc.native-compiler.identity.v1";
const READ_SET_AXIS: &[u8] = b"read-set";
const TOOLCHAIN_AXIS: &[u8] = b"toolchain";
const SOURCE_SUBJECT_AXIS: &[u8] = b"source-subject";

/// The closed set of causes a native compiler identity may be derived from. Exactly two arms, each
/// folded under its OWN length-framed axis tag inside the one fold below. A caller names the CAUSE;
/// the fold never accepts a raw axis tag, so a caller can never choose the identity's shape.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CompilerIdentityCause {
    /// The compiler's READ SET (the declared seed build inputs narrowed to the crates the executable
    /// links, `cli_run::build_slice_identity`). This is the arm every existing key term reads: the
    /// resolved-program store, the typed-module key, `carried_compiler_identity`.
    ReadSet { read_set_identity: String },
    /// The WHOLE SOURCE SUBJECT the compiler builds from — a superset of any read set. The remote
    /// restricted-compile route observes the entire source subject plus the toolchain, so it derives
    /// its compiler identity from this arm. Conservative by construction: a whole-subject key rebuilds
    /// on ANY source change and never serves a stale compiler. Narrowing it to a read set is later
    /// work, not L1. Consumed in production by L2 (the restricted-compile build unit); L1 introduces
    /// the arm and its controls only, so it is a declared frontier, not dangling.
    WholeSourceSubject { source_subject_identity: String },
}

/// THE ONE FOLD of the native compiler's identity, over the two causal inputs named by the ticket:
/// the identity of the compiler's READ SET and the TOOLCHAIN INPUT that compiled it.
///
/// Preimage, length-framed (each field is its `u64` byte length then its bytes) in this order:
/// `COMPILER_IDENTITY_TAG`, the cause's axis tag (`READ_SET_AXIS` or `SOURCE_SUBJECT_AXIS`), the
/// cause's identity, the toolchain axis tag, the toolchain identity. The READ-SET arm emits the
/// byte-for-byte field sequence it emitted before the source-subject arm existed, so its preimage and
/// output are unchanged for the same observed inputs and `COMPILER_IDENTITY_TAG` is NOT bumped: no
/// existing preimage moved. The output is the `sha256_digest_wire_form` spelling
/// (`std.content_hash` `Sha256Family`), which is what a receipt carries and what a control compares.
///
/// NOTHING ELSE ENTERS. The checkout's commit, its absolute path, the working-tree dirtiness,
/// mtimes and the image's own bytes are all excluded, deliberately:
///   * the commit is `GUNBC_BUILD_IDENTITY`, a REPORTING quantity (`gunbc --version`, the bootstrap
///     receipt) — the binary embeds it, so an identity that folded the image moved with every
///     corpus-only commit, which is the defect this replaced;
///   * the absolute path is excluded for the reason
///     `build_cache_key_includes_the_absolute_checkout_path` records for the build cache key;
///   * the image bytes are excluded because they are an EFFECT of the causes, and they carry both of
///     the above. Two builds of one cause set therefore share one identity although their images
///     differ, which is the first control.
pub fn compiler_identity_from_causes(
    cause: &CompilerIdentityCause,
    toolchain_identity: &str,
) -> String {
    let mut hash = Sha256::new();
    hash_field(&mut hash, COMPILER_IDENTITY_TAG.as_bytes());
    match cause {
        CompilerIdentityCause::ReadSet { read_set_identity } => {
            hash_field(&mut hash, READ_SET_AXIS);
            hash_field(&mut hash, read_set_identity.as_bytes());
        }
        CompilerIdentityCause::WholeSourceSubject {
            source_subject_identity,
        } => {
            hash_field(&mut hash, SOURCE_SUBJECT_AXIS);
            hash_field(&mut hash, source_subject_identity.as_bytes());
        }
    }
    hash_field(&mut hash, TOOLCHAIN_AXIS);
    hash_field(&mut hash, toolchain_identity.as_bytes());
    let digest = hash.finalize();
    let hex: String = digest.iter().map(|byte| format!("{byte:02x}")).collect();
    format!("sha256:{hex}")
}

/// The READ-SET arm of the one fold, kept under its historical two-string signature: every existing
/// key term and the L0 witness read the compiler identity through here. This is NOT a second
/// derivation — it hands the read-set arm to `compiler_identity_from_causes` and hashes nothing
/// itself, so the read-set preimage stays the byte sequence documented above and
/// `COMPILER_IDENTITY_TAG` stays unchanged.
pub fn compiler_identity_from_sources(read_set_identity: &str, toolchain_identity: &str) -> String {
    compiler_identity_from_causes(
        &CompilerIdentityCause::ReadSet {
            read_set_identity: read_set_identity.to_string(),
        },
        toolchain_identity,
    )
}

/// THE NATIVE COMPILER'S IDENTITY — the compiler-identity key term, derived from what causes the
/// compiler rather than from the bytes it happened to be written into.
///
/// This is `compiler_identity_from_sources` applied to what THIS image was caused by. Both axes are
/// observed by the build and carried in the image, so they travel with every copy (a store blob, a
/// scratch path, a guest's staged seed) and no file beside the binary is read:
///
///   * the READ SET — the declared inputs that build the seed (`gunbc.seed_build_inputs`
///     `seed_build_input_members`, narrowed to the crates the executable links), as
///     `cli_run::build_slice_identity` `build_slice_identity`, carried in
///     `CARRIED_BUILD_SLICE_IDENTITY`;
///   * the TOOLCHAIN INPUT — the compiler that compiled it, observed by `build.rs` and carried in
///     `CARRIED_BUILD_TOOLCHAIN_IDENTITY`.
///
/// One authority for every key that must invalidate across a seed rebuild: the resolved-graph
/// subject digest (below), the typed-module content key (`std.interface_summary typed_module_key`),
/// and the multi-module fixture's compiler digest all consume this digest.
///
/// It is a 16-hex `Hash`, the wire form every consumer's `hash_combine` and the typed-module key's
/// `structural_from_wire` require; the causal identity's `sha256:` form is projected into it here, at
/// the one point where the causal quantity meets that wire form.
pub fn transform_content_digest() -> Hash {
    static DIGEST: OnceLock<Hash> = OnceLock::new();
    DIGEST
        .get_or_init(|| v1_rt::bytes_identity_hash(carried_compiler_identity().as_bytes()))
        .clone()
}

/// THE SAME IDENTITY UNPROJECTED: `compiler_identity_from_sources` over the two axes this image
/// carries, in its `sha256:` wire form. `transform_content_digest` projects exactly this value into the
/// 16-hex `Hash`; a consumer whose key is itself SHA-256 -- the resolved-program store
/// (`cli_run::resolved_program_store`), where a collision serves a wrong program -- reads it here
/// rather than through the narrower projection, and never re-folds either axis.
pub fn carried_compiler_identity() -> &'static str {
    static IDENTITY: OnceLock<String> = OnceLock::new();
    IDENTITY.get_or_init(|| {
        compiler_identity_from_sources(
            crate::cli_run::target_invocation_host::CARRIED_BUILD_SLICE_IDENTITY,
            crate::cli_run::target_invocation_host::CARRIED_BUILD_TOOLCHAIN_IDENTITY,
        )
    })
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyInputAxis {
    ClosureSubject,
    TransformContent,
}

impl KeyInputAxis {
    pub const ALL: &'static [KeyInputAxis] =
        &[KeyInputAxis::ClosureSubject, KeyInputAxis::TransformContent];
}

#[derive(Debug, Clone)]
pub struct KeyInputMaterials {
    closure_subject: Hash,
    transform_content: Hash,
}

impl KeyInputMaterials {
    pub fn new(closure_subject: Hash, transform_content: Hash) -> Self {
        Self {
            closure_subject,
            transform_content,
        }
    }

    fn materialize(&self, axis: KeyInputAxis) -> Hash {
        match axis {
            KeyInputAxis::ClosureSubject => self.closure_subject.clone(),
            KeyInputAxis::TransformContent => self.transform_content.clone(),
        }
    }
}

pub fn derive_subject_digest(materials: &KeyInputMaterials) -> Hash {
    KeyInputAxis::ALL.iter().fold(
        v1_rt::atom_identity_hash("resolved-graph-subject-v1".to_string()),
        |acc, axis| v1_rt::hash_combine(acc, materials.materialize(*axis)),
    )
}

pub fn subject_digest_for_closure(sources: &[Rc<SourceFile>]) -> Hash {
    let materials =
        KeyInputMaterials::new(closure_content_digest(sources), transform_content_digest());
    derive_subject_digest(&materials)
}

/// Feed one field of a key, including its little-endian byte length.
pub(crate) fn hash_field(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_le_bytes());
    hash.update(bytes);
}
