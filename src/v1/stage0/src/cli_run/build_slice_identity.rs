// THE BUILD SLICE AND ITS IDENTITY: one spelling, compiled twice.
//
// The build script includes this file through `#[path]`, and so does the crate. The build script
// derives the identity of the sources the executable is built from and stamps it into the binary
// as `GUNBC_BUILD_IDENTITY`, which is also what `--version` prints. `gunbc test` derives the same
// identity over the checkout it is about to read (`target_invocation_host`
// `observe_binary_provenance_of`). Freshness is then equality between the identity the binary
// carries and the identity of this checkout's slice. No git state, dep-info, fingerprint unit or
// mtime is read, so a binary copied out of its target directory (a store blob, a scratch copy, a
// guest's staged seed) is judged exactly as an in-place one, and two checkouts whose slices hold
// the same bytes stamp the same identity whatever else differs between them.
//
// MEMBERSHIP is `gunbc.seed_build_inputs` `seed_build_input_members`, read from its projection
// `src/v1/stage0/build_slice_members.generated.txt` (`gunbc.stage0.stage0_executable_assembly_emit`
// renders it; heal keeps it equal to the authority). This file holds no list: a build script cannot
// evaluate .dag, so the projection is the one place the members cross into Rust, and the remote
// route's build key (`gunbc.compute.work_request` `work_build_slice_source`) derives from the same
// authority. The slice is narrowed to the crates the executable links, so a .dag-only commit, a
// test, or a crate the executable does not link cannot move the identity or rerun this script.
//
// THE LINE FORMAT is the read-set recording format (`v2.std.read_set`): `file <path>` is a member
// when present -- absent, it is not a member, and the file appearing later moves the identity
// because its path enters the preimage -- and anything at the path that is not a file refuses;
// `dir <path>` must exist and is read recursively. Comment and blank lines are skipped. Any other
// line refuses, as does a path that is not relative and normal, an empty member list, and a
// projection that does not name itself: the build script watches exactly these roots, and a
// projection it did not watch could change without restamping.
//
// THE DIGEST is keyed `std.content_hash` `Sha256Family` with the `sha256_digest_wire_form`
// spelling, over length-prefixed (path, bytes) entries in byte order of the path. The length prefix
// follows `std.judgment_contract` `length_prefixed_encode`, counted in bytes because the content is
// bytes. The toolchain axis is the declared requirement, the toolchain pin, which is a member.

use std::path::{Path, PathBuf};

/// The projection of `gunbc.seed_build_inputs` `seed_build_input_members`, relative to the
/// workspace root. The one path this file must know before it can read anything else.
pub const BUILD_SLICE_PROJECTION: &str = "src/v1/stage0/build_slice_members.generated.txt";

/// The env name the build script stamps and the crate reads with `env!`.
pub const BUILD_SLICE_IDENTITY_ENV: &str = "GUNBC_BUILD_IDENTITY";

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

/// A member path is normal when it is relative and every segment is a name
/// (`v2.std.read_set` `read_set_path_is_normal`).
fn path_is_normal(path: &str) -> bool {
    !path.is_empty()
        && path
            .split('/')
            .all(|seg| !seg.is_empty() && seg != "." && seg != "..")
}

/// The members the projection declares, in its order. Every reading failure refuses: an
/// unreadable or empty projection, a line of no recorded kind, a path that is not normal, or a
/// projection that does not name itself is a population nobody could complete, and minting an
/// identity over it is the silent wrongness the identity exists to rule out.
pub fn build_slice_members(workspace: &Path) -> Result<Vec<SliceRoot>, String> {
    let projection = workspace.join(BUILD_SLICE_PROJECTION);
    let listing = std::fs::read_to_string(&projection).map_err(|e| {
        format!(
            "cannot read the build-slice projection at {}: {e}",
            projection.display()
        )
    })?;
    let mut members = Vec::new();
    for line in listing.lines() {
        let line = line.trim_end();
        if line.is_empty() || line.starts_with('#') {
            continue;
        }
        let member = if let Some(path) = line.strip_prefix("file ") {
            SliceRoot::File(path.to_string())
        } else if let Some(path) = line.strip_prefix("dir ") {
            SliceRoot::Dir(path.to_string())
        } else {
            return Err(format!(
                "the build-slice projection at {} has a line of no member kind: {line:?}",
                projection.display()
            ));
        };
        if !path_is_normal(member.relative()) {
            return Err(format!(
                "the build-slice projection at {} names a path that is not relative and normal: {line:?}",
                projection.display()
            ));
        }
        members.push(member);
    }
    if members.is_empty() {
        return Err(format!(
            "the build-slice projection at {} names no member",
            projection.display()
        ));
    }
    if !members.contains(&SliceRoot::File(BUILD_SLICE_PROJECTION.to_string())) {
        return Err(format!(
            "the build-slice projection at {} does not name itself as a file member, so the build \
             script would not watch the file it reads",
            projection.display()
        ));
    }
    Ok(members)
}

/// THE MEMBER ROOTS PRESENT IN THIS CHECKOUT. The build script watches exactly these
/// (`rerun-if-changed`) and hashes exactly these, and `gunbc test` hashes exactly these over its
/// checkout. A watched set narrower than the hashed set would let cargo recompile without
/// restamping. An absent file member is not a root: Cargo treats a watched path that does not
/// exist as perpetually stale.
pub fn build_slice_roots(workspace: &Path) -> Result<Vec<SliceRoot>, String> {
    let mut roots: Vec<SliceRoot> = Vec::new();
    for member in build_slice_members(workspace)? {
        let path = workspace.join(member.relative());
        match &member {
            SliceRoot::File(rel) => match path.symlink_metadata() {
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => {
                    return Err(format!(
                        "cannot stat the build-slice file member {}: {e}",
                        path.display()
                    ))
                }
                Ok(_) if path.is_file() => roots.push(member.clone()),
                Ok(_) => {
                    return Err(format!(
                        "the build-slice member {rel} is not a file at {}; gunbc.seed_build_inputs declares a file there",
                        path.display()
                    ))
                }
            },
            SliceRoot::Dir(rel) => {
                if !path.is_dir() {
                    return Err(format!(
                        "build-slice directory member {rel} is absent from {}",
                        workspace.display()
                    ));
                }
                roots.push(member.clone());
            }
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

/// THE IDENTITY of this checkout's build slice, in the `sha256:<hex>` wire form.
pub fn build_slice_identity(workspace: &Path) -> Result<String, String> {
    use sha2::Digest;
    let mut hasher = sha2::Sha256::new();
    for (rel, path) in build_slice_files(workspace)? {
        let bytes =
            std::fs::read(&path).map_err(|e| format!("cannot read {}: {e}", path.display()))?;
        length_prefixed(rel.as_bytes(), &mut hasher);
        length_prefixed(&bytes, &mut hasher);
    }
    let digest = hasher.finalize();
    let hex: String = digest.iter().map(|b| format!("{b:02x}")).collect();
    Ok(format!("sha256:{hex}"))
}
