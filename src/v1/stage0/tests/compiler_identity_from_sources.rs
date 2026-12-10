//! The three controls on the native compiler's identity, and the consumer that keys on it.
//!
//! The ticket's `red_control` states three properties of the identity producer
//! (`v1_compiler.closure_identity::transform_content_digest`):
//!
//!   1. two builds from identical causal sources produce the same identity;
//!   2. changing one causal source changes it;
//!   3. changing a file outside the read set does not.
//!
//! The identity is folded from exactly two causal inputs, both observed by the build and carried in
//! the image: the identity of the READ SET (the declared seed build inputs,
//! `gunbc.seed_build_inputs` `seed_build_input_members`, narrowed to the crates the executable links
//! — the authority `cli_run::build_slice_identity`) and the TOOLCHAIN INPUT (the compiler that
//! compiled the image, observed by `build.rs`). Controls (2) and (3) are therefore driven over a
//! SYNTHETIC workspace through that same read-set authority — the function the build itself calls —
//! so membership is exercised rather than asserted, and no test mutates this checkout.
//!
//! Control (1) has a build-level half that no single process can observe (two builds). It is
//! discharged two ways: here, by requiring that the identity the running image carries is exactly
//! the fold of the inputs this checkout presents for them (so the image holds no identity the
//! checkout cannot reproduce), and outside, by the two-build measurement recorded in the PR (a
//! corpus-only commit between two builds leaves the identity unchanged while the binary's bytes and
//! `--version` commit do move).
//!
//! The consumer is `symbol_census_key`, the census-reuse key: one existing consumer that consumes
//! the compiler identity as its compiler term. Its preimage is recomputed here from the documented
//! field order, so a rename of a field or a substitution of a different compiler term reds.

use sha2::{Digest, Sha256};
use std::path::{Path, PathBuf};
use std::process::Command;
use v1_compiler::cli_run::build_slice_identity::{
    build_slice_files, build_slice_roots, compiler_identity_from_sources,
    observed_build_toolchain_identity, SliceRoot, COMPILER_IDENTITY_TAG,
};
use v1_compiler::cli_run::target_invocation_host::{
    CARRIED_BUILD_SLICE_IDENTITY, CARRIED_BUILD_TOOLCHAIN_IDENTITY,
};
use v1_compiler::closure_identity::{
    symbol_census_key, transform_content_digest, CARRIED_COMPILER_IDENTITY,
};

const PREFIX: &str = "[compiler-identity] ";
const WORKER_ENV: &str = "GBC_CI_WORKER";
const WORKER_OUT_ENV: &str = "GBC_CI_WORKER_OUT";

fn workspace() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../..")
        .canonicalize()
        .expect("the workspace root above src/v1/stage0 resolves")
}

fn report(line: &str) {
    println!("{PREFIX}{line}");
}

/// The identity the running compiler keys on, as a parseable line a fresh process prints.
fn worker_identity_line() -> String {
    format!(
        "identity={} causal={} read_set={} toolchain={}",
        transform_content_digest(),
        compiler_identity_from_sources(
            CARRIED_BUILD_SLICE_IDENTITY,
            CARRIED_BUILD_TOOLCHAIN_IDENTITY
        ),
        CARRIED_BUILD_SLICE_IDENTITY,
        CARRIED_BUILD_TOOLCHAIN_IDENTITY,
    )
}

/// The FNV-1a 64 content digest the seed's `Hash` wire form uses, mirrored HERE on purpose. This is
/// the digest the producer used to return: it hashed the running image's bytes with it. Reproducing
/// it in the test is what lets the RED be discriminating rather than absent — the assertion below
/// fails on main because the two are equal there by construction.
fn fnv1a64(bytes: &[u8]) -> String {
    let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
    for byte in bytes {
        hash ^= u64::from(*byte);
        hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
    }
    format!("{hash:016x}")
}

fn running_image_digest() -> String {
    let exe = if cfg!(target_os = "linux") {
        PathBuf::from("/proc/self/exe")
    } else {
        std::env::current_exe().expect("the running image is locatable")
    };
    let bytes = std::fs::read(&exe).expect("the running image is readable");
    fnv1a64(&bytes)
}

// ---------------------------------------------------------------------------
// A synthetic read set: the declared members only, in a directory of its own.
// ---------------------------------------------------------------------------

/// The members `build_slice_roots` requires, written into a scratch tree. Everything here is a
/// member; everything written later by the controls is deliberately not one.
fn synthetic_workspace(tag: &str) -> PathBuf {
    let root = std::env::temp_dir().join(format!("gunbc-compiler-identity-{tag}"));
    if root.exists() {
        std::fs::remove_dir_all(&root).expect("a stale scratch tree can be removed");
    }
    let stage0 = root.join("src/v1/stage0");
    let partition = root.join("src/v1/stage0_partition");
    for dir in [
        root.join(".cargo"),
        root.join("src/v1"),
        stage0.join("src"),
        partition.join("src"),
    ] {
        std::fs::create_dir_all(dir).expect("a scratch directory is creatable");
    }
    let members: [(&str, &str); 8] = [
        ("Cargo.toml", "[workspace]\nmembers = []\n"),
        ("Cargo.lock", "version = 3\n"),
        ("rust-toolchain.toml", "[toolchain]\nchannel = \"1.93.0\"\n"),
        (".cargo/config.toml", "[build]\n"),
        (
            "src/v1/stage0/Cargo.toml",
            "[package]\nname = \"v1-compiler\"\n",
        ),
        ("src/v1/stage0/build.rs", "fn main() {}\n"),
        (
            "src/v1/stage0/build_slice_members.generated.txt",
            "file Cargo.toml\nfile Cargo.lock\nfile rust-toolchain.toml\ndir .cargo\n\
             file src/v1/stage0/Cargo.toml\nfile src/v1/stage0/build.rs\n\
             file src/v1/stage0/build_slice_members.generated.txt\ndir src/v1/stage0/src\n\
             dir src/v1/stage0_partition\n",
        ),
        (
            "src/v1/stage0_partition/Cargo.toml",
            "[package]\nname = \"partition\"\n",
        ),
    ];
    for (rel, content) in members {
        let path = root.join(rel);
        std::fs::create_dir_all(path.parent().expect("a member has a parent"))
            .expect("a member directory is creatable");
        std::fs::write(&path, content).expect("a member is writable");
    }
    std::fs::write(stage0.join("src/lib.rs"), "pub fn seeded() -> u32 { 1 }\n").unwrap();
    std::fs::write(
        partition.join("src/lib.rs"),
        "pub fn partitioned() -> u32 { 2 }\n",
    )
    .unwrap();
    root
}

// ---------------------------------------------------------------------------
// Control 1 — identical causal sources give one identity.
// ---------------------------------------------------------------------------

/// The identity the image carries is the fold of the two causal inputs and nothing else: no commit,
/// no path, no image bytes. On main this fails, because there the producer returns the running
/// image's content digest — which is why it is the discriminating red.
#[test]
fn the_identity_is_the_fold_of_its_causal_inputs_and_not_the_running_image() {
    let expected = compiler_identity_from_sources(
        CARRIED_BUILD_SLICE_IDENTITY,
        CARRIED_BUILD_TOOLCHAIN_IDENTITY,
    );
    let observed = transform_content_digest();
    // The producer is this fold, projected into the 16-hex `Hash` wire form. Recomputed
    // independently of the memo: any second quantity folded in (the commit, the path, the image)
    // makes the two disagree.
    let projected = {
        let mut hash: u64 = 0xcbf2_9ce4_8422_2325;
        for byte in expected.as_bytes() {
            hash ^= u64::from(*byte);
            hash = hash.wrapping_mul(0x0000_0100_0000_01b3);
        }
        format!("{hash:016x}")
    };
    assert_eq!(
        observed, projected,
        "the compiler identity is not the fold of the read set and the \
        toolchain input alone; something else entered the producer"
    );
    // THE DISCRIMINATOR. On main `transform_content_digest` IS this digest: it read `/proc/self/exe`
    // and hashed the bytes. A compiler whose identity is its image cannot tell two builds of one
    // cause set apart, and moves when the commit the image embeds moves.
    let image = running_image_digest();
    assert_ne!(
        observed, image,
        "the compiler identity is the running image's content digest, so it \
        moves with the commit the image embeds and two builds of identical causes cannot share it"
    );
    // And it is its own quantity: neither causal axis, nor a fold of one of them alone, is it.
    assert_ne!(observed, fnv1a64(CARRIED_BUILD_SLICE_IDENTITY.as_bytes()));
    assert_ne!(
        observed,
        fnv1a64(CARRIED_BUILD_TOOLCHAIN_IDENTITY.as_bytes())
    );
    assert!(expected.starts_with("sha256:"));
    // ONE PRODUCER. The identity the build stamped (what `--version` prints) is exactly this fold,
    // and the reuse key is its projection: the version and the key are one fact.
    assert_eq!(
        CARRIED_COMPILER_IDENTITY, expected,
        "the stamped compiler identity is not the fold of the carried axes"
    );
    assert_ne!(expected, CARRIED_BUILD_SLICE_IDENTITY);
    assert_ne!(expected, CARRIED_BUILD_TOOLCHAIN_IDENTITY);
    report(&format!(
        "identity_kept tag={} {line}",
        COMPILER_IDENTITY_TAG,
        line = worker_identity_line()
    ));
}

/// Both carried axes are the checkout's own facts, not constants: the read set is the one this
/// checkout presents to the build's authority, and the toolchain is the one a build here observes.
/// If either drifted, controls 2 and 3 over the checkout's files would be vacuous.
#[test]
fn both_carried_axes_are_the_observations_of_this_checkout_and_this_build() {
    let ws = workspace();
    let derived = build_slice_files(&ws).expect("this checkout's read set is enumerable");
    assert!(!derived.is_empty(), "the read set enumerated nothing");
    let recomputed = v1_compiler::cli_run::build_slice_identity::build_slice_identity(&ws)
        .expect("this checkout's read-set identity is derivable");
    assert_eq!(
        recomputed, CARRIED_BUILD_SLICE_IDENTITY,
        "the image carries a read-set identity this checkout cannot reproduce: the binary is stale \
         against the sources, which is exactly what the carried identity exists to refuse"
    );
    let toolchain =
        observed_build_toolchain_identity().expect("this host's build toolchain is observable");
    assert_eq!(
        toolchain, CARRIED_BUILD_TOOLCHAIN_IDENTITY,
        "the image carries a toolchain identity this host does not observe: the binary was built by \
         a different compiler than the one running this test"
    );
    report(&format!(
        "carried_axes_are_observations members={} read_set={recomputed} toolchain_sha256={}",
        derived.len(),
        {
            let mut h = Sha256::new();
            h.update(toolchain.as_bytes());
            h.finalize()
                .iter()
                .map(|b| format!("{b:02x}"))
                .collect::<String>()
        }
    ));
}

/// Control 1 across processes: two fresh OS processes over one cause set report one identity. Each
/// worker re-derives from its own carried axes and writes them to a file of the parent's choosing,
/// so the comparison does not depend on a test harness's stdout capture. Agreement is the property
/// reuse needs: a key minted in one process must be findable in the next.
#[test]
fn two_fresh_processes_over_one_cause_set_print_one_identity() {
    let exe = std::env::current_exe().expect("this test binary is locatable");
    let dir = std::env::temp_dir().join(format!(
        "gunbc-compiler-identity-cross-{}",
        std::process::id()
    ));
    std::fs::create_dir_all(&dir).expect("the scratch directory is creatable");
    let mut identities = Vec::new();
    for run in 0..2 {
        let out_path = dir.join(format!("identity-{run}"));
        let _ = std::fs::remove_file(&out_path);
        let out = Command::new(&exe)
            .arg("worker_prints_the_identity")
            .arg("--exact")
            .arg("--test-threads=1")
            .env(WORKER_ENV, "1")
            .env(WORKER_OUT_ENV, &out_path)
            .output()
            .expect("the worker process starts");
        assert!(
            out.status.success(),
            "worker {run} exited {}: {}",
            out.status,
            String::from_utf8_lossy(&out.stderr)
        );
        let line = std::fs::read_to_string(&out_path)
            .unwrap_or_else(|e| panic!("worker {run} wrote no identity file: {e}"));
        let identity = line
            .lines()
            .find(|l| l.starts_with("identity="))
            .and_then(|l| l.split_once('='))
            .map(|(_, v)| v.trim().to_string())
            .unwrap_or_else(|| panic!("worker {run} wrote no identity field: {line}"));
        assert_eq!(
            identity.len(),
            16,
            "a compiler identity is a 16-hex Hash: {identity}"
        );
        identities.push(identity);
    }
    assert_eq!(
        identities[0], identities[1],
        "two fresh processes over one cause set reported different compiler identities"
    );
    report(&format!(
        "identical_causes_one_identity across_processes={}",
        identities.join(",")
    ));
    std::fs::remove_dir_all(&dir).expect("the scratch directory is removable");
}

/// Writes the identity for the cross-process control. Asserts rather than merely prints: an empty
/// or malformed identity is a refusal in the child, visible to the parent as a failed status.
#[test]
fn worker_prints_the_identity() {
    let Some(out_path) = std::env::var_os(WORKER_ENV)
        .filter(|v| v == "1")
        .map(|_| std::env::var_os(WORKER_OUT_ENV).expect("the parent named an identity file"))
    else {
        // Running directly under cargo is not the control; the parent re-execs with the marker.
        return;
    };
    let identity = transform_content_digest();
    assert!(
        identity.len() == 16
            && identity
                .bytes()
                .all(|b| b.is_ascii_digit() || (b'a'..=b'f').contains(&b)),
        "the compiler identity is not a 16-hex Hash: {identity}"
    );
    let line = worker_identity_line();
    report(&line);
    std::fs::write(&out_path, format!("identity={identity}\n{line}\n"))
        .expect("the identity file is writable");
}

// ---------------------------------------------------------------------------
// Control 2 — a changed causal source changes the identity.
// ---------------------------------------------------------------------------

/// Editing one member of the read set — a source the executable links — moves the read-set identity
/// and so the compiler identity. This drives the same authority the build calls, over a tree the
/// control owns.
#[test]
fn changing_one_causal_source_changes_the_identity() {
    let ws = synthetic_workspace("control-two");
    let before_read_set = v1_compiler::cli_run::build_slice_identity::build_slice_identity(&ws)
        .expect("the scratch read set is enumerable");
    let before = compiler_identity_from_sources(&before_read_set, "rustc-pinned");

    let edited = ws.join("src/v1/stage0/src/lib.rs");
    std::fs::write(&edited, "pub fn seeded() -> u32 { 2 }\n").expect("a member is writable");

    let after_read_set = v1_compiler::cli_run::build_slice_identity::build_slice_identity(&ws)
        .expect("the scratch read set is still enumerable");
    let after = compiler_identity_from_sources(&after_read_set, "rustc-pinned");
    assert_ne!(
        before_read_set, after_read_set,
        "a byte edit to a linked source did not move the \
        read-set identity, so the read set does not read the sources it claims"
    );
    assert_ne!(
        before, after,
        "a changed causal source did not change the compiler identity"
    );

    // The other axis, on its own: the same sources under a different compiler are a different
    // compiler. Missing this is how a stale hit serves an answer from a compiler that never built
    // the tree it is credited with.
    let other_toolchain = compiler_identity_from_sources(&after_read_set, "rustc-other");
    assert_ne!(
        after, other_toolchain,
        "a different toolchain over identical sources produced the \
        same compiler identity"
    );
    report(&format!(
        "changed_causal_source read_set_moves={} identity_moves={} toolchain_axis_moves={}",
        before_read_set != after_read_set,
        before != after,
        after != other_toolchain
    ));
    std::fs::remove_dir_all(&ws).expect("the scratch tree is removable");
}

/// A newly added member of the read set moves it too: a source the executable now links where it
/// linked none before is a causal change, not a stray file.
#[test]
fn adding_a_causal_member_changes_the_identity() {
    let ws = synthetic_workspace("control-two-added");
    let before = v1_compiler::cli_run::build_slice_identity::build_slice_identity(&ws)
        .expect("the scratch read set is enumerable");
    std::fs::write(
        ws.join("src/v1/stage0/src/added.rs"),
        "pub fn added() -> u32 { 7 }\n",
    )
    .expect("a new member is writable");
    let after = v1_compiler::cli_run::build_slice_identity::build_slice_identity(&ws)
        .expect("the scratch read set is still enumerable");
    assert_ne!(
        before, after,
        "a source added to the read set did not move the identity"
    );
    report(&format!(
        "added_causal_member moved={}..={}",
        &before[7..19],
        &after[7..19]
    ));
    std::fs::remove_dir_all(&ws).expect("the scratch tree is removable");
}

// ---------------------------------------------------------------------------
// Control 3 — a file outside the read set does not change the identity.
// ---------------------------------------------------------------------------

/// Files outside the read set — the corpus, the docs, and the parts of `src/v1` the executable does
/// not link — move nothing. This is the control that fails on main: there the identity is the image
/// digest, and the image embeds the checkout's commit, which any such change arrives with.
#[test]
fn changing_a_file_outside_the_read_set_leaves_the_identity_alone() {
    let ws = synthetic_workspace("control-three");
    let read_set_before = v1_compiler::cli_run::build_slice_identity::build_slice_identity(&ws)
        .expect("the scratch read set is enumerable");
    let identity_before = compiler_identity_from_sources(&read_set_before, "rustc-pinned");

    for (rel, content) in [
        // The corpus, and a nested path inside it.
        (
            "dag/gunbc/plans/a_plan.dag",
            "module a.plan\nfn x() -> Int { 1 }\n",
        ),
        ("dag/test/claim/a_witness.dag", "module a.witness\n"),
        // A measurement document beside the corpus.
        ("docs/measurements/a_note.md", "# a note\n"),
        // The part of the compiler tree the executable does NOT link: the narrowing in
        // `build_slice_roots` excludes `src/v1`'s tests, testdata and dag sources.
        ("src/v1/tests/a_test.rs", "// not linked\n"),
        ("src/v1/a_dag_source.dag", "module unlinked\n"),
        ("src/v1/testdata/a_fixture.dag", "module fixture\n"),
        // The tools a harness lives in, and the lockfile-adjacent scratch of a build.
        ("tools/a_harness.sh", "#!/bin/sh\n"),
    ] {
        let path = ws.join(rel);
        std::fs::create_dir_all(path.parent().expect("an outsider has a parent")).unwrap();
        std::fs::write(&path, content).expect("an outsider is writable");
    }

    let read_set_after = v1_compiler::cli_run::build_slice_identity::build_slice_identity(&ws)
        .expect("the scratch read set is still enumerable");
    let identity_after = compiler_identity_from_sources(&read_set_after, "rustc-pinned");
    assert_eq!(
        read_set_before, read_set_after,
        "a file outside the read set entered the read set: {read_set_before} -> {read_set_after}"
    );
    assert_eq!(
        identity_before, identity_after,
        "a file outside the read set changed the compiler identity: {identity_before} -> \
         {identity_after}"
    );

    // Editing one of those outsiders after it exists must still not move it — the exclusion is of
    // the PATH SET, not of a snapshot.
    std::fs::write(
        ws.join("dag/gunbc/plans/a_plan.dag"),
        "module a.plan\nfn x() -> Int { 999 }\n",
    )
    .unwrap();
    let identity_later = compiler_identity_from_sources(
        &v1_compiler::cli_run::build_slice_identity::build_slice_identity(&ws).unwrap(),
        "rustc-pinned",
    );
    assert_eq!(
        identity_before, identity_later,
        "editing a file outside the read set changed the \
        compiler identity"
    );
    report(&format!(
        "outside_the_read_set unchanged={} members={} outsiders=7",
        identity_before == identity_later,
        build_slice_files(&ws).expect("enumerable").len()
    ));
    std::fs::remove_dir_all(&ws).expect("the scratch tree is removable");
}

/// Membership is one declared enumeration, and the outsiders above are outside it by that
/// enumeration and not by luck: no member root and no member file is under the corpus, the docs or
/// the tools, and `src/v1` is reached only through the linked crates.
#[test]
fn the_read_set_is_the_declared_members_and_no_corpus_root() {
    let ws = workspace();
    let roots = build_slice_roots(&ws).expect("this checkout's member roots are enumerable");
    let outsiders = [
        "dag/",
        "docs/",
        "tools/",
        "src/v1/tests/",
        "src/v1/testdata/",
    ];
    // THE WORKSPACE LOAD SET is the one admitted entry under an outsider: cargo loads every
    // workspace member's manifest and infers its targets before building any package, so
    // `src/v1/tests` enters at its manifest and library root and never as a directory
    // (`gunbc.seed_build_inputs` `seed_build_workspace_load_members`).
    let load_set = ["src/v1/tests/Cargo.toml", "src/v1/tests/src/lib.rs"];
    for root in &roots {
        if load_set.contains(&root.relative()) {
            assert!(matches!(root, SliceRoot::File(_)));
            continue;
        }
        for outside in outsiders {
            assert!(
                !root.relative().starts_with(outside),
                "the read set names {} as a member root, which is outside the seed build inputs",
                root.relative()
            );
        }
        match root {
            SliceRoot::File(_) => assert!(ws.join(root.relative()).is_file()),
            SliceRoot::Dir(_) => assert!(ws.join(root.relative()).is_dir()),
        }
    }
    let files = build_slice_files(&ws).expect("this checkout's members are enumerable");
    for (rel, _) in files
        .iter()
        .filter(|(rel, _)| !load_set.contains(&rel.as_str()))
    {
        for outside in outsiders {
            assert!(
                !rel.starts_with(outside),
                "the read set enumerates {rel}, which is outside the seed build inputs"
            );
        }
    }
    // The corpus is excluded while the manifest, lockfile, toolchain pin and cargo configuration are
    // included: the toolchain axis is a declared input, and a pin change must restamp.
    let declared: Vec<&str> = files.iter().map(|(rel, _)| rel.as_str()).collect();
    for required in [
        "Cargo.toml",
        "Cargo.lock",
        "rust-toolchain.toml",
        ".cargo/config.toml",
    ] {
        assert!(
            declared.contains(&required),
            "the read set omits the declared seed input {required}"
        );
    }
    report(&format!(
        "declared_membership roots={} members={} corpus_excluded=true",
        roots.len(),
        files.len()
    ));
}

/// THE SLICE IS SUFFICIENT FOR CARGO'S WORKSPACE LOAD. A tree holding ONLY this checkout's slice
/// members -- what the remote build route ships (`gunbc.compute.work_request`
/// `work_build_slice_source`) -- must load as the workspace, because cargo loads every member's
/// manifest and infers its targets before it builds any one package. The control copies exactly
/// `build_slice_files` into a scratch tree and asks cargo to load it; the discriminating red removes
/// one load-set member (`src/v1/tests/src/lib.rs`, a member the executable does not link) and the
/// load refuses. Before the load set entered the slice the first half refused at
/// `failed to load manifest for workspace member ... src/v1/stage0_emit_core`. The full build of such
/// a tree is the acceptance measurement recorded with the change, not this control: a release build
/// does not belong in a unit lane.
#[test]
fn a_tree_of_only_the_slice_members_loads_as_the_workspace() {
    let ws = workspace();
    let files = build_slice_files(&ws).expect("this checkout's members are enumerable");
    let tree = std::env::temp_dir().join(format!("gunbc-slice-only-load-{}", std::process::id()));
    if tree.exists() {
        std::fs::remove_dir_all(&tree).expect("a stale scratch tree can be removed");
    }
    for (rel, path) in &files {
        let to = tree.join(rel);
        std::fs::create_dir_all(to.parent().expect("a member has a parent"))
            .expect("a member directory is creatable");
        std::fs::copy(path, &to).expect("a member is copyable");
    }
    let cargo = std::env::var("CARGO").unwrap_or_else(|_| "cargo".to_string());
    let load = |label: &str| {
        Command::new(&cargo)
            .args([
                "metadata",
                "--offline",
                "--no-deps",
                "--format-version",
                "1",
            ])
            .current_dir(&tree)
            .output()
            .unwrap_or_else(|e| panic!("cargo metadata ({label}) could not run: {e}"))
    };
    let loaded = load("slice-only");
    assert!(
        loaded.status.success(),
        "a tree of only the slice members does not load as the workspace: {}",
        String::from_utf8_lossy(&loaded.stderr)
    );
    let removed = "src/v1/tests/src/lib.rs";
    assert!(
        files.iter().any(|(rel, _)| rel == removed),
        "the load set member {removed} is not in the slice"
    );
    std::fs::remove_file(tree.join(removed)).expect("the load set member is removable");
    let refused = load("load set member removed");
    assert!(
        !refused.status.success(),
        "a slice-only tree missing {removed} still loaded, so the control cannot see the load set"
    );
    report(&format!(
        "slice_only_tree_loads members={} red_without_load_set_member={}",
        files.len(),
        !refused.status.success()
    ));
    std::fs::remove_dir_all(&tree).expect("the scratch tree is removable");
}

// ---------------------------------------------------------------------------
// The consumer: the census-reuse key keys on the derived identity.
// ---------------------------------------------------------------------------

const QUESTION: &str = "v1.symbol.index::build_symbol_index_census";
const SCHEMA: &[u8] = b"symbol-census-key-v2";

fn field(hash: &mut Sha256, bytes: &[u8]) {
    hash.update((bytes.len() as u64).to_le_bytes());
    hash.update(bytes);
}

/// `symbol_census_key` — the existing consumer — keys on the derived compiler identity, and on that
/// identity alone as its compiler term. Its documented preimage is recomputed here field by field
/// from the authority's own digest: a consumer that quietly went back to the image bytes, dropped
/// the compiler term, or folded a second compiler quantity would red.
#[test]
fn the_census_reuse_key_is_keyed_on_the_derived_compiler_identity() {
    let pool = vec![
        (
            "census/helper.dag".to_string(),
            "census.helper".to_string(),
            "module census.helper\nfn answer() -> Int { 1 }\ntype Banner { rank: Int }\n"
                .to_string(),
        ),
        (
            "census/other.dag".to_string(),
            "census.other".to_string(),
            "module census.other\ntype Banner { rank: Int }\n".to_string(),
        ),
    ];
    let roster = vec!["census.helper".to_string(), "census.other".to_string()];
    let observed = symbol_census_key(&pool, &roster);

    let compiler = transform_content_digest();
    let mut hash = Sha256::new();
    field(&mut hash, SCHEMA);
    field(&mut hash, QUESTION.as_bytes());
    field(&mut hash, compiler.as_bytes());
    field(&mut hash, &(pool.len() as u64).to_le_bytes());
    field(&mut hash, &(roster.len() as u64).to_le_bytes());
    for module in &roster {
        field(&mut hash, module.as_bytes());
    }
    for (file, module, content) in &pool {
        field(&mut hash, file.as_bytes());
        field(&mut hash, module.as_bytes());
        field(&mut hash, content.as_bytes());
    }
    let expected: String = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_eq!(
        observed, expected,
        "the census-reuse key no longer consumes the derived compiler identity as its compiler term"
    );

    // The compiler term is load-bearing: the same subject keyed by a different compiler identity is
    // a different key, which is what makes an answer from a different compiler unreachable rather
    // than merely unlikely.
    let mut hash = Sha256::new();
    field(&mut hash, SCHEMA);
    field(&mut hash, QUESTION.as_bytes());
    field(&mut hash, b"0000000000000000");
    field(&mut hash, &(pool.len() as u64).to_le_bytes());
    field(&mut hash, &(roster.len() as u64).to_le_bytes());
    for module in &roster {
        field(&mut hash, module.as_bytes());
    }
    for (file, module, content) in &pool {
        field(&mut hash, file.as_bytes());
        field(&mut hash, module.as_bytes());
        field(&mut hash, content.as_bytes());
    }
    let other_compiler: String = hash
        .finalize()
        .iter()
        .map(|byte| format!("{byte:02x}"))
        .collect();
    assert_ne!(
        observed, other_compiler,
        "the census key does not bind the compiler identity"
    );
    assert_eq!(observed.len(), 64, "the census key is a 64-hex SHA-256");
    // And the consumer takes it from the single authority: the same subject keyed twice in this
    // process is one key, and the key the fixture's own fresh processes carry is this one.
    assert_eq!(observed, symbol_census_key(&pool, &roster));
    report(&format!(
        "consumer_keys_on_identity census_key={} compiler_term={}",
        &observed[..16],
        compiler
    ));
}
