//! THE EMITTED CLOSURE, BUILT AS A MULTI-CRATE CARGO WORKSPACE (Pkg7e), with its discriminating red.
//!
//! Two callers share one realization. `write_emitted_workspace` is the writer every emitted-Rust
//! route uses: `v1.compiler.emitted_workspace` `emitted_workspace_realization` -- compiled into the
//! seed, not interpreted -- turns an emission into the complete file population of its workspace
//! (layout from `gunbc.emitted_crate_workspace` `emitted_workspace_build`, manifests and crate
//! roots from `v1.compiler.stage0_crates`, every emitted file placed or refused), and this file
//! writes those files. `//gunbc/instruments:emitted-crate-workspace` emits `v2.compiler.source_root_eval`,
//! writes it through the same realization, builds it, then lays the RED over it
//! (`emitted_workspace_red_realization`) and builds again.
//!
//! WHAT THIS FILE DECIDES: nothing about the workspace. Every path and byte comes from the `.dag`
//! realization; what is here is the effect boundary -- the emission, the file writes, the cargo runs.
//!
//! THE RED IS A DROPPED DERIVED DEPENDENCY THE GLOB FACADE CANNOT RE-EXPORT BY ANOTHER ROAD. The
//! plan picks a unit dep edge in the transitive reduction that the emitter also wrote as a use-line;
//! the red rows remove that package from its source crate's manifest and facade. A green there would
//! mean the facade re-exports the target through some other dependency, which the reduction
//! excludes, or that cargo never read the tree. Both runs are in one invocation.

use std::path::Path;
use std::rc::Rc;

use crate::v1_compiler_emitted_workspace::{
    emitted_workspace_realization, emitted_workspace_realization_refusal_message,
    emitted_workspace_red_realization, EmittedWorkspaceRealization, EmittedWorkspaceRealized,
    EmittedWorkspaceRedRealization,
};

const WORKSPACE_ENTRY: &str = "src/v2/compiler/source_root_eval.dag";

pub struct EmittedCrateWorkspaceHeld {
    pub head: String,
    pub closure_modules: i64,
    pub crate_count: i64,
    pub facade_is_whole_closure: bool,
    pub rustc_identity: String,
    pub green_exit_status: i64,
    pub green_warning_count: i64,
    pub red_package: String,
    pub red_dropped_package: String,
    pub red_from_module: String,
    pub red_to_module: String,
    pub red_diagnostic: String,
}

fn refusal(cause: &str, detail: impl std::fmt::Display) -> String {
    format!("EMITTED-WORKSPACE REFUSAL cause={cause} — {detail}")
}

/// Write realized files under `root`, each at its workspace-relative path.
fn write_files(
    root: &Path,
    files: &im::Vector<Rc<crate::v1_std_core::TextFile>>,
) -> Result<(), String> {
    for file in files.iter() {
        let path = root.join(&*file.path);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| {
                refusal("WorkspaceNotWritten", format!("{}: {e}", parent.display()))
            })?;
        }
        std::fs::write(&path, &*file.content)
            .map_err(|e| refusal("WorkspaceNotWritten", format!("{}: {e}", path.display())))?;
    }
    Ok(())
}

/// The receipt names the revision it measured; an unreadable head refuses rather than printing a
/// receipt that cannot be joined to a tree.
fn git_head(workspace: &Path) -> Result<String, String> {
    let out = std::process::Command::new("git")
        .args(["rev-parse", "HEAD"])
        .current_dir(workspace)
        .output()
        .map_err(|e| refusal("HeadUnreadable", e))?;
    if !out.status.success() {
        return Err(refusal(
            "HeadUnreadable",
            String::from_utf8_lossy(&out.stderr),
        ));
    }
    Ok(String::from_utf8_lossy(&out.stdout).trim().to_string())
}

pub fn run_emitted_crate_workspace(
    source_roots: &[String],
) -> Result<EmittedCrateWorkspaceHeld, String> {
    let workspace = super::process_workspace_root();
    let head = git_head(&workspace)?;
    let probe_root =
        super::lane_emit_compile_probe_root().map_err(|c| refusal("ProbeRootNotCreated", c))?;
    eprintln!(
        "emitted-crate-workspace: head={head} probe root {}",
        probe_root.display()
    );

    eprintln!("emitted-crate-workspace: emitting {WORKSPACE_ENTRY} (seed, in-process)");
    let run = super::compile_entry_emission(
        source_roots,
        WORKSPACE_ENTRY,
        true,
        crate::v1_compiler_artifact::RenderTarget::Rust,
        // The route realizes the emission as a partitioned workspace, so the two standalone bodies
        // would be superseded and discarded; state the workspace form so each final file renders once.
        crate::v1_compiler_artifact::RustEmitOutputForm::WorkspaceFinalFiles,
    );
    match &run.disposition {
        super::CompileDisposition::Completed { .. } => {}
        super::CompileDisposition::Refused { phase, cause } => {
            return Err(refusal("EmissionRefused", format!("stage={phase} {cause}")))
        }
        super::CompileDisposition::NotExecuted {
            earlier_phase,
            cause,
        } => {
            return Err(refusal(
                "EmissionRefused",
                format!("stage={earlier_phase} {cause}"),
            ))
        }
    }
    let emission = run
        .emissions
        .iter()
        .find(|e| e.target_name == "rust")
        .ok_or_else(|| refusal("EmissionRefused", "no rust target"))?;
    let bin_name = emission
        .result
        .rust_crates
        .front()
        .map(|c| c.crate_name.to_string())
        .ok_or_else(|| refusal("EmissionRefused", "the emission names no Rust crate"))?;

    let root = probe_root.target_dir().join("emitted_crate_workspace");
    let _ = std::fs::remove_dir_all(&root);
    let realized = realize(
        &emission.result.files,
        &emission.result.emitted_edges,
        &emission.result.rust_crates,
        &bin_name,
    )?;
    drop(run);
    let _ = super::trim_retained_heap();
    let layout = &realized.build.layout;
    let red_realized = match &*emitted_workspace_red_realization(realized.clone()) {
        EmittedWorkspaceRedRealization::EmittedWorkspaceRedRealized { red, files } => {
            (red.clone(), files.clone())
        }
        EmittedWorkspaceRedRealization::EmittedWorkspaceRedRealizationRefused { message } => {
            return Err(refusal("RedRefused", message))
        }
    };
    let (red, red_files) = red_realized;
    eprintln!(
        "emitted-crate-workspace: plan modules={} crates={} facade_is_whole_closure={} red={} drops {} ({} -> {})",
        layout.module_count, layout.crate_count, layout.facade_is_whole_closure, red.package, red.dropped_package,
        red.from_module, red.to_module
    );

    let target_dir = probe_root
        .target_dir()
        .join("emitted_crate_workspace_target");
    // POSITIVE CONTROL: the production layout builds. The files land first: the compiler
    // identity is asked from the crate's own directory, which must exist to spawn in.
    write_files(&root, &realized.files)?;
    let invocation =
        super::emitted_closure_compile_host::probe_cargo_invocation(&root, &target_dir)
            .map_err(|c| refusal("CargoNotResolved", c))?;
    let green = super::emitted_closure_compile_host::run_cargo(&root, &target_dir, &red.to_module);
    let (green_exit_status, green_warning_count) = match &green {
        super::emitted_closure_compile_host::CargoVerdict::Completed {
            status,
            warning_count,
            ..
        } => (i64::from(*status), *warning_count as i64),
        other => {
            return Err(refusal(
                "GreenBuildNotCompleted",
                super::emitted_closure_compile_host::cargo_verdict_summary(other),
            ))
        }
    };
    eprintln!(
        "emitted-crate-workspace: GREEN {} rustc={}",
        super::emitted_closure_compile_host::cargo_verdict_summary(&green),
        invocation.rustc_identity
    );

    let held = |red_diagnostic: String| EmittedCrateWorkspaceHeld {
        head: head.clone(),
        closure_modules: layout.module_count,
        crate_count: layout.crate_count,
        facade_is_whole_closure: layout.facade_is_whole_closure,
        rustc_identity: invocation.rustc_identity.clone(),
        green_exit_status,
        green_warning_count,
        red_package: red.package.to_string(),
        red_dropped_package: red.dropped_package.to_string(),
        red_from_module: red.from_module.to_string(),
        red_to_module: red.to_module.to_string(),
        red_diagnostic,
    };

    if green_exit_status != 0 {
        // The positive control did not build, so there is no clean baseline for a red to be read
        // against. That is the observation not holding, reported with cargo's own tail; the red is
        // not attempted rather than reported as refused.
        return Ok(held(format!(
            "not attempted: the positive control did not build — {}",
            super::emitted_closure_compile_host::cargo_verdict_summary(&green)
        )));
    }

    // RED: the same tree with one derived dependency dropped from one crate.
    write_files(&root, &red_files)?;
    let red_build =
        super::emitted_closure_compile_host::run_cargo(&root, &target_dir, &red.to_module);
    let red_diagnostic = match &red_build {
        super::emitted_closure_compile_host::CargoVerdict::Completed { status, .. } if *status != 0 => {
            match (
                super::emitted_closure_compile_host::cargo_verdict_probe_diagnostic(&red_build),
                super::emitted_closure_compile_host::cargo_verdict_probe_line(&red_build),
            ) {
                (Some(diag), Some(line)) => format!("{diag} @ {line}"),
                _ => {
                    return Err(refusal(
                        "RedNotAttributed",
                        format!(
                            "the red build failed but no error names {} — {}",
                            red.to_module,
                            super::emitted_closure_compile_host::cargo_verdict_summary(&red_build)
                        ),
                    ))
                }
            }
        }
        super::emitted_closure_compile_host::CargoVerdict::Completed { .. } => {
            return Err(refusal(
                "RedBuiltGreen",
                format!(
                    "dropping {} from {} still built — the facade re-exports it by another road, or cargo never read the tree",
                    red.dropped_package, red.package
                ),
            ))
        }
        other => return Err(refusal("RedBuildNotCompleted", super::emitted_closure_compile_host::cargo_verdict_summary(other))),
    };
    eprintln!("emitted-crate-workspace: RED refused as required — {red_diagnostic}");
    // Leave the tree as the green realization wrote it, so the directory describes the positive control.
    write_files(&root, &realized.files)?;
    Ok(held(red_diagnostic))
}

/// AN EMITTED CLOSURE, WRITTEN AS THE CARGO WORKSPACE ITS REALIZATION DERIVES. The one writer every
/// emitted-Rust build route uses. Every path and byte is `v1.compiler.emitted_workspace`
/// `emitted_workspace_realization`'s; what is here is the file writes.
pub struct EmittedWorkspace {
    /// The workspace root: the directory whose Cargo.toml `run_cargo` builds.
    pub root: std::path::PathBuf,
    /// Where the emitted module files are, by basename.
    pub module_dir: std::path::PathBuf,
    /// The modules the top package re-exports -- the closure the binary links.
    pub modules: Vec<String>,
    pub crate_count: usize,
    /// Every file the workspace holds, by path relative to `root`, in the realization's order --
    /// the one population a completeness check or an identity over the workspace reads.
    pub files: Vec<String>,
}

fn realize(
    files: &Rc<im::Vector<Rc<crate::v1_std_core::TextFile>>>,
    edges: &Rc<im::Vector<Rc<crate::gunbc_rust_emitted_edge::EmittedEdge>>>,
    rust_crates: &Rc<im::Vector<Rc<crate::gunbc_rust_emitted_crate::EmittedRustCrate>>>,
    bin_name: &str,
) -> Result<Rc<EmittedWorkspaceRealized>, String> {
    match &*emitted_workspace_realization(
        files.clone(),
        edges.clone(),
        rust_crates.clone(),
        bin_name.to_string(),
    ) {
        EmittedWorkspaceRealization::EmittedWorkspaceRealizedOk { workspace } => {
            Ok(workspace.clone())
        }
        EmittedWorkspaceRealization::EmittedWorkspaceRealizationRefused { cause } => Err(refusal(
            "WorkspaceNotRealized",
            emitted_workspace_realization_refusal_message(cause.clone()),
        )),
    }
}

pub fn write_emitted_workspace(
    files: &Rc<im::Vector<Rc<crate::v1_std_core::TextFile>>>,
    edges: &Rc<im::Vector<Rc<crate::gunbc_rust_emitted_edge::EmittedEdge>>>,
    rust_crates: &Rc<im::Vector<Rc<crate::gunbc_rust_emitted_crate::EmittedRustCrate>>>,
    root: &Path,
    bin_name: &str,
) -> Result<EmittedWorkspace, String> {
    let realized = realize(files, edges, rust_crates, bin_name)?;
    write_files(root, &realized.files)?;
    write_projected_emitted_lock(root, &realized.files)?;
    let top_package = realized.build.top_package.to_string();
    let modules = realized
        .build
        .rows
        .iter()
        .find(|r| *r.package_name == *top_package)
        .map(|r| r.modules.iter().map(|m| m.to_string()).collect())
        .ok_or_else(|| refusal("TopPackageAbsent", format!("no row names {top_package}")))?;
    Ok(EmittedWorkspace {
        root: root.to_path_buf(),
        module_dir: root.join(&*realized.module_dir),
        modules,
        crate_count: realized.build.rows.len(),
        files: realized
            .files
            .iter()
            .map(|f| f.path.to_string())
            .chain(std::iter::once("Cargo.lock".to_string()))
            .collect(),
    })
}

struct EmittedManifest {
    package: String,
    version: String,
    path_deps: Vec<String>,
    registry_deps: Vec<String>,
    registry_reqs: std::collections::BTreeMap<String, String>,
}

/// A package carried by one of the committed lock authorities. The repository `Cargo.lock` is the
/// primary authority; the committed `emitted_async_service.Cargo.lock` carries the async-service set.
/// A block is a registry authority only when it carries a `source` — path/workspace members are
/// rendered from the emitted manifests, never copied from a lock. `origin_repo` records which
/// authority carried the package, so a name-only dependency edge resolves to the version that
/// authority itself resolved it to.
#[derive(Clone)]
struct CommittedPackage {
    name: String,
    version: String,
    body: String,
    deps: Vec<(String, String)>,
    origin_repo: bool,
}

fn toml_unquote(value: &str) -> String {
    value.trim().trim_matches('"').to_string()
}

fn dep_key_and_kind(line: &str) -> Option<(String, bool, String)> {
    let eq = line.find('=')?;
    let key = line[..eq].trim().trim_matches('"').to_string();
    let value = line[eq + 1..].to_string();
    Some((key, value.contains("path ="), value))
}

/// The first dotted version token in a dependency requirement string, so a bare `"1"`, a table's
/// `version = "0.2"`, or `version = "=1.2.3"` all yield a comparable version prefix.
fn req_version(value: &str) -> String {
    let chars: Vec<char> = value.chars().collect();
    let mut i = 0usize;
    while i < chars.len() && !chars[i].is_ascii_digit() {
        i += 1;
    }
    let mut out = String::new();
    while i < chars.len() && (chars[i].is_ascii_digit() || chars[i] == '.') {
        out.push(chars[i]);
        i += 1;
    }
    out.trim_matches('.').to_string()
}

/// CARGO'S SEMVER COMPATIBILITY CLASS — the rule Cargo itself uses to decide whether two versions of
/// one package may coexist in a lock. A release `M.m.p` has class `M` when `M > 0`, class `(0, m)`
/// when `M == 0 && m > 0`, and class `(0, 0, p)` when `M == 0 && m == 0`. Two versions in one class
/// may not disagree; versions in different classes coexist. Keying the committed authorities on this
/// class — not the major alone — lets `base64 0.22` and `0.23`, or `syn 2` and `syn 3`, live together
/// while `libc 0.2.186` and `0.2.190` are recognised as the same single authority disagreeing.
fn compat_class(name: &str, version: &str) -> (String, Vec<u64>) {
    let part = |s: &str| -> u64 {
        s.chars()
            .skip_while(|c| !c.is_ascii_digit())
            .take_while(|c| c.is_ascii_digit())
            .collect::<String>()
            .parse::<u64>()
            .unwrap_or(0)
    };
    let mut seg = version.split('.');
    let major = part(seg.next().unwrap_or("0"));
    let minor = part(seg.next().unwrap_or("0"));
    let patch = part(seg.next().unwrap_or("0"));
    let class = if major > 0 {
        vec![major]
    } else if minor > 0 {
        vec![0, minor]
    } else {
        vec![0, 0, patch]
    };
    (name.to_string(), class)
}

fn parse_emitted_manifest(path: &str, text: &str) -> Option<EmittedManifest> {
    if path != "Cargo.toml" && !path.ends_with("/Cargo.toml") {
        return None;
    }
    let mut package = String::new();
    let mut version = String::new();
    let mut path_deps = Vec::new();
    let mut registry_deps = Vec::new();
    let mut registry_reqs = std::collections::BTreeMap::new();
    let mut section = String::new();
    for raw in text.lines() {
        let line = raw.trim();
        if line.starts_with('[') {
            section = line.to_string();
            continue;
        }
        match section.as_str() {
            "[package]" => {
                if let Some(v) = line.strip_prefix("name = ") {
                    package = toml_unquote(v);
                } else if let Some(v) = line.strip_prefix("version = ") {
                    version = toml_unquote(v);
                }
            }
            "[dependencies]" => {
                if let Some((key, is_path, value)) = dep_key_and_kind(line) {
                    if is_path {
                        path_deps.push(key);
                    } else {
                        registry_reqs.insert(key.clone(), req_version(&value));
                        registry_deps.push(key);
                    }
                }
            }
            _ => {}
        }
    }
    if package.is_empty() {
        return None;
    }
    Some(EmittedManifest {
        package,
        version,
        path_deps,
        registry_deps,
        registry_reqs,
    })
}

fn parse_committed_lock(text: &str, origin_repo: bool) -> Vec<CommittedPackage> {
    let mut blocks: Vec<Vec<String>> = Vec::new();
    let mut current: Option<Vec<String>> = None;
    for line in text.lines() {
        if line.trim() == "[[package]]" {
            if let Some(b) = current.take() {
                blocks.push(b);
            }
            current = Some(Vec::new());
        } else if let Some(b) = current.as_mut() {
            b.push(line.to_string());
        }
    }
    if let Some(b) = current.take() {
        blocks.push(b);
    }
    let mut out = Vec::new();
    for body_lines in blocks {
        let mut name = String::new();
        let mut version = String::new();
        let mut has_source = false;
        let mut deps = Vec::new();
        let mut in_deps = false;
        for l in &body_lines {
            let t = l.trim();
            if t == "dependencies = [" {
                in_deps = true;
                continue;
            }
            if in_deps {
                if t == "]" {
                    in_deps = false;
                } else {
                    let token = t.trim_end_matches(',').trim_matches('"');
                    let mut it = token.split(' ');
                    let dname = it.next().unwrap_or("").to_string();
                    let dver = it.next().unwrap_or("").to_string();
                    if !dname.is_empty() {
                        deps.push((dname, dver));
                    }
                }
                continue;
            }
            if let Some(v) = t.strip_prefix("name = ") {
                name = toml_unquote(v);
            } else if let Some(v) = t.strip_prefix("version = ") {
                version = toml_unquote(v);
            } else if t.starts_with("source = ") {
                has_source = true;
            }
        }
        // A committed block governs the emitted build only if it is a registry package: a block with
        // no `source` is a workspace/path member of the lock that emitted it, never an authority.
        if !name.is_empty() && has_source {
            out.push(CommittedPackage {
                body: body_lines.join("\n"),
                deps,
                name,
                version,
                origin_repo,
            });
        }
    }
    out
}

fn render_lock_package(name: &str, version: &str, deps: &[String]) -> String {
    let mut s = format!("[[package]]\nname = \"{name}\"\nversion = \"{version}\"\n");
    if !deps.is_empty() {
        s.push_str("dependencies = [\n");
        for d in deps {
            s.push_str(&format!(" \"{d}\",\n"));
        }
        s.push_str("]\n");
    }
    s
}

/// THE RE-MINT RECIPE, named in the refusal so the author whose repository Cargo.lock bump trips a
/// drifted shared entry knows exactly what to run. It is run once, off emission, and its result is
/// committed. It never runs at emission — the emitted lock is a projection of the committed
/// authorities, never a fresh resolve.
const ASYNC_AUTHORITY_REMINT_RECIPE: &str =
    "to re-mint the committed async authority: seed the emitted async workspace's Cargo.lock with \
     the repository Cargo.lock, run `cargo metadata --offline` (adds the async closure while keeping \
     every shared pin at the repository version), then hold the packages whose libc floor exceeds the \
     repository pin with `cargo update --offline --precise` on cached versions whose requirement that \
     pin satisfies (mio 1.2.3, socket2 0.6.5, getrandom@0.4.3 0.4.3) and finally `cargo update \
     --offline --precise` libc to the repository's version; commit the result as \
     src/v1/stage0/src/emitted_async_service.Cargo.lock.";

/// THE EMITTED CRATE'S DEPENDENCY LOCK, PROJECTED FROM THE COMMITTED LOCK AUTHORITIES — never a
/// fresh `cargo` resolve (the un-pinned resolve is what made two builds of one emitted source give
/// different executable identities). The repository `Cargo.lock` is the primary authority and
/// governs the sync dependency set; the committed `emitted_async_service.Cargo.lock` is read
/// alongside it and carries the async-service dependency set, which the repository lock does not.
/// Together they form one package pool in which every package has exactly one authority, decided by
/// Cargo's semver compatibility class: a package the repository lock pins may appear in the async
/// authority only at the same version within its compatibility class, or the projection refuses
/// rather than choosing between two authorities; versions in a different compatibility class coexist.
/// Every selected package is copied from its authority verbatim at the pinned version and checksum,
/// restricted to the emitted workspace's dependency closure, and a package is selected only along the
/// version-qualified edges its own authority recorded — so a name the two authorities hold at two
/// classes contributes only the version an edge actually names, and the projected lock is the closure
/// cargo would resolve, which a `--locked` build accepts without a re-resolve. A demanded dependency
/// neither authority carries is a located refusal at emission, not a resolve.
fn project_emitted_cargo_lock(
    files: &im::Vector<Rc<crate::v1_std_core::TextFile>>,
    committed_repo: &str,
    committed_async: &str,
) -> Result<String, String> {
    let mut manifests: Vec<EmittedManifest> = Vec::new();
    for f in files.iter() {
        if let Some(m) = parse_emitted_manifest(&f.path, &f.content) {
            manifests.push(m);
        }
    }
    if manifests.is_empty() {
        return Err(refusal(
            "LockNoManifests",
            "the emitted workspace holds no Cargo.toml to project a lock from",
        ));
    }
    let member_names: Vec<String> = manifests.iter().map(|m| m.package.clone()).collect();

    // SELECT one authority per emitted build; never merge the two committed locks into one. A merged
    // lock would put a single name at two compatibility classes (the repository's `syn 2` beside the
    // async authority's `syn 3`) and force cargo to re-qualify edges it never wrote, so `--locked`
    // refuses a lock that is otherwise byte-for-byte the authorities'. The committed repository
    // `Cargo.lock` is the sole authority for a build that demands nothing beyond it. A build that
    // demands a package the repository lock does not carry takes the committed emitted async-service
    // lock as its whole lock: that authority was minted by cargo from the repository lock as its seed,
    // so it already carries every shared package at the repository version with cargo-correct edges,
    // plus the async-only set. The two authorities are then guarded by a drift check, never joined, and
    // cargo stays the only writer of its lockfile format.
    let repo_packages = parse_committed_lock(committed_repo, true);
    let async_packages = parse_committed_lock(committed_async, false);
    // A build is an async-service build when it demands a compatibility class the repository lock does
    // not carry. A bare requirement is carried if the repository names the package at all; a versioned
    // requirement is carried only if the repository names it at that compatibility class — so
    // `base64 = "0.23"` against a repository pinning only `base64 0.22` selects the async authority
    // rather than mis-serving the repository's incompatible pin.
    let repo_carries = |name: &str, req: &str| -> bool {
        if req.is_empty() {
            repo_packages.iter().any(|r| r.name == name)
        } else {
            let want = compat_class(name, req).1;
            repo_packages
                .iter()
                .any(|r| r.name == name && compat_class(&r.name, &r.version).1 == want)
        }
    };
    let needs_async = manifests.iter().any(|m| {
        m.registry_deps.iter().any(|d| {
            !member_names.iter().any(|n| n == d)
                && !repo_carries(d, &m.registry_reqs.get(d).cloned().unwrap_or_default())
        })
    });

    // The repository lock is the single source of truth for every shared pin: an async package in a
    // compatibility class the repository already carries must hold the repository's version, or the
    // committed authorities disagree on what we build against — a located refusal naming its remedy,
    // never a silent choice. Checked on every emission, so a repository bump the async authority has
    // not followed is caught at the next build rather than quietly served from a stale async lock.
    for p in &async_packages {
        let pclass = compat_class(&p.name, &p.version);
        if let Some(carrier) = repo_packages
            .iter()
            .find(|r| r.name == p.name && compat_class(&r.name, &r.version) == pclass)
        {
            if carrier.version != p.version {
                return Err(refusal(
                    "EmittedLockAuthorityConflict",
                    format!(
                        "package `{}` is pinned `{}` by the committed repository Cargo.lock but `{}` \
                         by the committed emitted async-service lock — the same Cargo compatibility \
                         class `{:?}` at two versions, so the two committed authorities disagree on \
                         what we build against and the projection refuses rather than choosing between \
                         them. {ASYNC_AUTHORITY_REMINT_RECIPE}",
                        p.name,
                        carrier.version,
                        p.version,
                        pclass.1,
                    ),
                ));
            }
        }
    }

    // The chosen authority is the whole lock; its blocks are copied verbatim, so cargo's own edge
    // format is never re-implemented here.
    let mut pool: Vec<CommittedPackage> = Vec::new();
    let mut by_name: std::collections::BTreeMap<String, Vec<usize>> =
        std::collections::BTreeMap::new();
    for p in if needs_async {
        async_packages
    } else {
        repo_packages
    } {
        let i = pool.len();
        let name = p.name.clone();
        pool.push(p);
        by_name.entry(name).or_default().push(i);
    }

    // Select the closure by walking the version-qualified edges the authorities themselves recorded,
    // so a name held at two compatibility classes contributes only the version an edge names. A
    // name-only edge (unambiguous inside its own authority) resolves against that origin authority.
    let resolve =
        |name: &str, ver: &str, class_sel: &Option<Vec<u64>>, prefer_repo: bool| -> Vec<usize> {
            let cand = by_name.get(name).cloned().unwrap_or_default();
            if !ver.is_empty() {
                return cand
                    .into_iter()
                    .filter(|j| pool[*j].version == ver)
                    .collect();
            }
            if cand.len() <= 1 {
                return cand;
            }
            if let Some(cls) = class_sel {
                let hit: Vec<usize> = cand
                    .iter()
                    .copied()
                    .filter(|j| compat_class(&pool[*j].name, &pool[*j].version).1 == *cls)
                    .collect();
                if !hit.is_empty() {
                    return hit;
                }
            }
            let pref: Vec<usize> = cand
                .iter()
                .copied()
                .filter(|j| pool[*j].origin_repo == prefer_repo)
                .collect();
            if !pref.is_empty() {
                return pref;
            }
            cand
        };

    let mut selected: std::collections::BTreeSet<usize> = std::collections::BTreeSet::new();
    let mut queue: std::collections::VecDeque<(String, String, Option<Vec<u64>>, bool)> =
        std::collections::VecDeque::new();
    for m in &manifests {
        for d in &m.registry_deps {
            if member_names.iter().any(|n| n == d) {
                continue;
            }
            let req = m.registry_reqs.get(d).cloned().unwrap_or_default();
            let class_sel = if req.is_empty() {
                None
            } else {
                Some(compat_class(d, &req).1)
            };
            queue.push_back((d.clone(), String::new(), class_sel, true));
        }
    }
    while let Some((name, ver, class_sel, prefer_repo)) = queue.pop_front() {
        let chosen = resolve(&name, &ver, &class_sel, prefer_repo);
        if chosen.is_empty() {
            return Err(refusal(
                "EmittedDependencyUnlocked",
                format!(
                    "the emitted crate demands `{name}`, but neither the committed repository \
                     Cargo.lock nor the committed emitted async-service lock carries such a \
                     package; the emitted lock projects the committed locks rather than resolving \
                     a new one",
                ),
            ));
        }
        for j in chosen {
            if selected.insert(j) {
                let next_prefer = pool[j].origin_repo;
                for (dn, dv) in pool[j].deps.clone() {
                    if member_names.iter().any(|n| n == &dn) {
                        continue;
                    }
                    queue.push_back((dn, dv, None, next_prefer));
                }
            }
        }
    }

    let mut entries: Vec<(String, String, String)> = Vec::new();
    for m in &manifests {
        let mut deps: Vec<String> = m
            .path_deps
            .iter()
            .chain(m.registry_deps.iter())
            .cloned()
            .collect();
        deps.sort();
        entries.push((
            m.package.clone(),
            m.version.clone(),
            render_lock_package(&m.package, &m.version, &deps),
        ));
    }
    for i in &selected {
        let p = &pool[*i];
        entries.push((
            p.name.clone(),
            p.version.clone(),
            format!("[[package]]\n{}\n", p.body.trim_end()),
        ));
    }
    entries.sort_by(|a, b| a.0.cmp(&b.0).then_with(|| a.1.cmp(&b.1)));

    let mut out = String::from(
        "# This file is automatically @generated by Cargo.\n\
         # It is not intended for manual editing.\n\
         version = 4\n",
    );
    for (_, _, rendered) in &entries {
        out.push('\n');
        out.push_str(rendered.trim_end());
        out.push('\n');
    }
    Ok(out)
}

/// Read the two committed lock authorities — the repository `Cargo.lock` (primary, the sync set)
/// and the committed `emitted_async_service.Cargo.lock` (the async-service set) — project them over
/// the emitted workspace's dependency closure, and write the result beside the emitted Cargo.toml
/// so the `--locked` build and fetch resolve from it instead of a fresh resolve.
fn write_projected_emitted_lock(
    root: &Path,
    files: &im::Vector<Rc<crate::v1_std_core::TextFile>>,
) -> Result<(), String> {
    let repo_root = super::process_workspace_root();
    let committed = std::fs::read_to_string(repo_root.join("Cargo.lock"))
        .map_err(|e| refusal("CommittedLockUnreadable", e))?;
    let committed_async = std::fs::read_to_string(
        repo_root.join("src/v1/stage0/src/emitted_async_service.Cargo.lock"),
    )
    .map_err(|e| refusal("EmittedAsyncServiceLockUnreadable", e))?;
    let lock = project_emitted_cargo_lock(files, &committed, &committed_async)?;
    let path = root.join("Cargo.lock");
    std::fs::write(&path, lock).map_err(|e| {
        refusal(
            "WorkspaceLockNotWritten",
            format!("{}: {e}", path.display()),
        )
    })?;
    Ok(())
}

#[cfg(test)]
mod tests {
    //! The seed's workspace functions are v1 `.dag` compiled into this crate, so their claims run
    //! here, against the compiled functions, rather than in a `.dag` witness whose source roots
    //! cannot import a v1 module. Inputs are supplied; the real emission reaching them is the
    //! v2-native-cli and self-host instruments' build.
    use std::rc::Rc;

    use super::project_emitted_cargo_lock;
    use crate::gunbc_rust_emitted_crate::{EmittedCrateDependencyDemand, EmittedRustCrate};
    use crate::gunbc_rust_emitted_edge::{
        declared_import_edge, rust_module_emit_filename, rust_prelude_emitted_edges, EmittedEdge,
        EmittedEdgeProvenance, EmittedEdgeTarget,
    };
    use crate::v1_compiler_emitted_workspace::{
        emitted_workspace_realization, EmittedWorkspaceRealization,
        EmittedWorkspaceRealizationRefusal,
    };
    use crate::v1_std_core::TextFile;

    fn text(path: &str, content: &str) -> Rc<TextFile> {
        Rc::new(TextFile {
            path: path.to_string(),
            content: content.to_string(),
        })
    }

    fn demand(services: bool) -> EmittedCrateDependencyDemand {
        EmittedCrateDependencyDemand {
            renders_clap_cli: false,
            renders_async_services: services,
        }
    }

    fn edges(modules: &[&str], extra: Vec<Rc<EmittedEdge>>) -> Vec<Rc<EmittedEdge>> {
        let mut all: Vec<Rc<EmittedEdge>> = std::iter::once("v1_rt")
            .chain(modules.iter().copied())
            .flat_map(|m| {
                rust_prelude_emitted_edges(m.to_string())
                    .iter()
                    .cloned()
                    .collect::<Vec<_>>()
            })
            .collect();
        all.extend(extra);
        all
    }

    fn base_files(extra: Vec<Rc<TextFile>>) -> Vec<Rc<TextFile>> {
        let mut files = vec![
            text("src/lib.rs", "pub mod fx_a;\n"),
            text("src/main.rs", "fn main() {}\n"),
            text("src/emitted_population.rs", "// src/lib.rs\n"),
            text("src/v1_rt.rs", "// runtime\n"),
            text("src/fx_a.rs", "pub fn a() {}\n"),
        ];
        files.extend(extra);
        files
    }

    fn realize(
        files: Vec<Rc<TextFile>>,
        edges: Vec<Rc<EmittedEdge>>,
        services: bool,
    ) -> Rc<EmittedWorkspaceRealization> {
        emitted_workspace_realization(
            Rc::new(files.into_iter().collect()),
            Rc::new(edges.into_iter().collect()),
            Rc::new(
                std::iter::once(Rc::new(EmittedRustCrate {
                    crate_name: "fx_app".to_string(),
                    demand: demand(services),
                }))
                .collect(),
            ),
            "fx_app".to_string(),
        )
    }

    fn realized_files(outcome: &EmittedWorkspaceRealization) -> Vec<(String, String)> {
        match outcome {
            EmittedWorkspaceRealization::EmittedWorkspaceRealizedOk { workspace } => workspace
                .files
                .iter()
                .map(|f| (f.path.to_string(), f.content.to_string()))
                .collect(),
            EmittedWorkspaceRealization::EmittedWorkspaceRealizationRefused { cause } => {
                panic!("realization refused: {cause:?}")
            }
        }
    }

    fn content_of<'a>(files: &'a [(String, String)], path: &str) -> &'a str {
        files
            .iter()
            .find(|(p, _)| p == path)
            .map(|(_, c)| c.as_str())
            .unwrap_or_else(|| {
                panic!(
                    "{path} not realized; have {:?}",
                    files.iter().map(|f| &f.0).collect::<Vec<_>>()
                )
            })
    }

    /// Every emitted file has a place: modules where the partition crates include them from, the
    /// entry at Cargo's binary path, generated tests in the top package's `tests/`, and a population
    /// manifest over the realized paths. The single-package crate root is superseded by the
    /// facade's, so `src/lib.rs` appears once.
    #[test]
    fn every_emitted_file_lands_at_its_workspace_path_and_tests_are_kept() {
        let outcome = realize(
            base_files(vec![text("tests/fx_a_test.rs", "#[test] fn t() {}\n")]),
            edges(&["fx_a"], vec![]),
            false,
        );
        let files = realized_files(&outcome);
        for path in [
            "src/v1/stage0/src/fx_a.rs",
            "src/v1/stage0/src/v1_rt.rs",
            "src/main.rs",
            "tests/fx_a_test.rs",
            "Cargo.toml",
            "src/emitted_population.rs",
        ] {
            content_of(&files, path);
        }
        assert_eq!(files.iter().filter(|(p, _)| p == "src/lib.rs").count(), 1);
        let population = content_of(&files, "src/emitted_population.rs");
        assert!(
            population.contains("tests/fx_a_test.rs")
                && population.contains("src/v1/stage0/src/fx_a.rs")
        );
        assert!(content_of(&files, "Cargo.toml").contains("[workspace]"));
    }

    #[test]
    fn an_emitted_file_with_no_workspace_place_refuses_by_path() {
        let outcome = realize(
            base_files(vec![text("assets/logo.svg", "<svg/>")]),
            edges(&["fx_a"], vec![]),
            false,
        );
        match &*outcome {
            EmittedWorkspaceRealization::EmittedWorkspaceRealizationRefused { cause } => {
                match &**cause {
                    EmittedWorkspaceRealizationRefusal::EmittedWorkspaceFileUnplaced { path } => {
                        assert_eq!(path.as_str(), "assets/logo.svg")
                    }
                    other => panic!("refused for the wrong reason: {other:?}"),
                }
            }
            EmittedWorkspaceRealization::EmittedWorkspaceRealizedOk { .. } => {
                panic!("an unplaceable file was dropped from a successful realization")
            }
        }
    }

    /// A source module named `main` is written as `main_mod.rs` beside the binary's `main.rs`, and
    /// its edges name it by that basename, so the plan finds every endpoint among the modules.
    #[test]
    fn a_module_named_main_realizes_under_its_emitted_basename() {
        let main_mod = rust_module_emit_filename("main".to_string());
        assert_eq!(main_mod, "main_mod");
        let outcome = realize(
            base_files(vec![text("src/main_mod.rs", "pub fn run() {}\n")]),
            edges(
                &["fx_a", "main_mod"],
                vec![declared_import_edge(main_mod.clone(), "fx_a".to_string())],
            ),
            false,
        );
        content_of(&realized_files(&outcome), "src/v1/stage0/src/main_mod.rs");
    }

    /// v1_rt gates on `text_lookup_work_counter`; the crate that owns it must declare the feature
    /// or `-D warnings` refuses every cfg site as unexpected (paired with test.claim
    /// .emitted_manifest_runtime_features emitted_runtime_gates_on_the_declared_feature).
    #[test]
    fn the_runtime_crate_manifest_declares_the_runtime_gated_feature() {
        let files = realized_files(&realize(
            base_files(vec![]),
            edges(&["fx_a"], vec![]),
            false,
        ));
        let manifest = content_of(&files, "src/v1/v2-emitted-runtime/Cargo.toml");
        assert!(manifest.contains("[features]"), "{manifest}");
        assert!(
            manifest.contains("text_lookup_work_counter = []"),
            "{manifest}"
        );
    }

    /// An emission that renders async services links reqwest over Rustls with the native-tls
    /// default switched off; one that renders none does not link reqwest at all.
    #[test]
    fn a_service_emission_links_reqwest_over_rustls_without_default_features() {
        let with = realized_files(&realize(base_files(vec![]), edges(&["fx_a"], vec![]), true));
        let top = content_of(&with, "Cargo.toml");
        assert!(
            top.contains("reqwest")
                && top.contains("rustls-tls")
                && top.contains("default-features = false"),
            "{top}"
        );
        let without = realized_files(&realize(
            base_files(vec![]),
            edges(&["fx_a"], vec![]),
            false,
        ));
        assert!(!content_of(&without, "Cargo.toml").contains("reqwest"));
    }

    fn inline_targets(content: &str) -> Vec<String> {
        let modules: im::HashMap<String, bool> = ["fx_a", "fx_b", "fx_c", "fx_d", "fx_e"]
            .iter()
            .map(|m| (m.to_string(), true))
            .collect();
        crate::v1_compiler_emit_rust::emitted_inline_path_edges(
            text("src/fx_a.rs", content),
            Rc::new(modules),
        )
        .iter()
        .filter(|e| matches!(e.provenance, EmittedEdgeProvenance::InlinePathReference))
        .filter_map(|e| match &*e.to {
            EmittedEdgeTarget::EmittedModuleTarget { module } => Some(module.to_string()),
            EmittedEdgeTarget::EmittedCrateRootTarget => None,
        })
        .collect()
    }

    /// A call by path is an edge; a comment, a string literal, a `use` line (returned with its own
    /// provenance) and the module's own path are not.
    #[test]
    fn a_call_by_path_is_an_edge_and_prose_strings_and_use_lines_are_not() {
        let targets = inline_targets(concat!(
            "use crate::fx_e::Thing;\n",
            "// calls crate::fx_c::nothing\n",
            "pub fn a() -> i64 { let s = \"crate::fx_d::f\"; crate::fx_b::b() + crate::fx_a::own() }\n"
        ));
        assert_eq!(targets, vec!["fx_b".to_string()]);
    }

    #[test]
    fn a_path_into_a_name_that_is_no_module_of_the_emission_is_not_an_edge() {
        assert!(
            inline_targets("pub fn a() { crate::NonEmptyVec::new(); crate::fx_zz::f(); }\n")
                .is_empty()
        );
    }

    fn text_file(path: &str, content: &str) -> Rc<crate::v1_std_core::TextFile> {
        Rc::new(crate::v1_std_core::TextFile {
            path: path.to_string(),
            content: content.to_string(),
        })
    }

    fn two_manifest_workspace() -> im::Vector<Rc<crate::v1_std_core::TextFile>> {
        vec![
            text_file(
                "Cargo.toml",
                "[package]\nname = \"emitted_top\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
                 [workspace]\nmembers = [\"src/v1/v2-emitted-runtime\"]\n\n\
                 [dependencies]\nlibc = \"0.2\"\nserde_json = \"1\"\n\
                 v2-emitted-runtime = { path = \"src/v1/v2-emitted-runtime\" }\n",
            ),
            text_file(
                "src/v1/v2-emitted-runtime/Cargo.toml",
                "[package]\nname = \"v2-emitted-runtime\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
                 [dependencies]\n",
            ),
        ]
        .into_iter()
        .collect()
    }

    fn fixture_committed_lock() -> String {
        "# This file is automatically @generated by Cargo.\n\
         # It is not intended for manual editing.\n\
         version = 4\n\n\
         [[package]]\nname = \"libc\"\nversion = \"0.2.186\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"LIBCCHECKSUM\"\n\n\
         [[package]]\nname = \"serde_core\"\nversion = \"1.0.219\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"CORECHECKSUM\"\n\n\
         [[package]]\nname = \"serde_json\"\nversion = \"1.0.140\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"JSONCHECKSUM\"\ndependencies = [\n \"serde_core\",\n]\n\n\
         [[package]]\nname = \"base64\"\nversion = \"0.22.1\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"B6422CHECKSUM\"\n\n\
         [[package]]\nname = \"zz-unreachable-extra\"\nversion = \"9.9.9\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"EXTRACHECKSUM\"\n"
            .to_string()
    }

    fn fixture_async_lock() -> String {
        "# This file is automatically @generated by Cargo.\n\
         # It is not intended for manual editing.\n\
         version = 4\n\n\
         [[package]]\nname = \"libc\"\nversion = \"0.2.186\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"LIBCCHECKSUM\"\n\n\
         [[package]]\nname = \"tokio\"\nversion = \"1.40.0\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"TOKIOCHECKSUM\"\ndependencies = [\n \"libc\",\n]\n\n\
         [[package]]\nname = \"base64\"\nversion = \"0.23.1\"\n\
         source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
         checksum = \"B6423CHECKSUM\"\n"
            .to_string()
    }

    #[test]
    fn the_emitted_lock_projects_the_committed_closure_at_the_pinned_checksums() {
        let lock = project_emitted_cargo_lock(
            &two_manifest_workspace(),
            &fixture_committed_lock(),
            &fixture_async_lock(),
        )
        .expect("the base demand is covered by the committed lock");
        assert!(lock.contains("version = 4"), "{lock}");
        assert!(
            lock.contains("name = \"serde_json\"") && lock.contains("checksum = \"JSONCHECKSUM\""),
            "{lock}"
        );
        assert!(
            lock.contains("name = \"libc\"") && lock.contains("checksum = \"LIBCCHECKSUM\""),
            "{lock}"
        );
        assert!(
            lock.contains("name = \"serde_core\"") && lock.contains("checksum = \"CORECHECKSUM\""),
            "{lock}"
        );
        assert!(!lock.contains("zz-unreachable-extra"), "{lock}");
        assert!(!lock.contains("name = \"tokio\""), "{lock}");
        assert!(lock.contains("name = \"emitted_top\""), "{lock}");
        assert!(lock.contains("name = \"v2-emitted-runtime\""), "{lock}");
    }

    /// An async-service dependency the repository lock does not carry is resolved from the committed
    /// async-service authority — not refused, and not freshly resolved.
    #[test]
    fn an_async_service_demand_resolves_from_the_committed_async_authority() {
        let files: im::Vector<Rc<crate::v1_std_core::TextFile>> = vec![text_file(
            "Cargo.toml",
            "[package]\nname = \"emitted_service\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\ntokio = { version = \"1\", features = [\"full\"] }\n",
        )]
        .into_iter()
        .collect();
        let lock =
            project_emitted_cargo_lock(&files, &fixture_committed_lock(), &fixture_async_lock())
                .expect("tokio is carried by the committed async-service authority");
        assert!(
            lock.contains("name = \"tokio\"") && lock.contains("checksum = \"TOKIOCHECKSUM\""),
            "{lock}"
        );
        assert!(
            lock.contains("name = \"libc\"") && lock.contains("checksum = \"LIBCCHECKSUM\""),
            "{lock}"
        );
    }

    /// The two committed authorities must agree within a Cargo compatibility class: a package both
    /// locks pin at two versions of the SAME class (`libc 0.2.186` and `0.2.190`, both class `(0,2)`)
    /// is a located refusal naming its re-mint remedy, never a silent choice between them.
    #[test]
    fn two_committed_locks_disagreeing_within_a_class_refuse_at_the_disagreement() {
        let disagreeing_async = fixture_async_lock().replace(
            "name = \"libc\"\nversion = \"0.2.186\"",
            "name = \"libc\"\nversion = \"0.2.190\"",
        );
        let refusal = project_emitted_cargo_lock(
            &two_manifest_workspace(),
            &fixture_committed_lock(),
            &disagreeing_async,
        )
        .expect_err("the two authorities disagree on libc within class (0,2)");
        assert!(
            refusal.contains("EmittedLockAuthorityConflict"),
            "{refusal}"
        );
        assert!(refusal.contains("libc"), "{refusal}");
        assert!(refusal.contains("0.2.190"), "{refusal}");
        // The refusal names its remedy so the author tripping it knows what to run.
        assert!(
            refusal.contains("re-mint the committed async authority"),
            "{refusal}"
        );
    }

    /// Cargo lets two versions of one package COEXIST when they fall in different compatibility
    /// classes: the repository lock's `base64 0.22.1` (class `(0,22)`) and the async authority's
    /// `base64 0.23.1` (class `(0,23)`) are not a disagreement, so the projection accepts them. A
    /// demand naming one class pulls exactly that version, not the other.
    #[test]
    fn coexisting_compatibility_classes_are_not_a_disagreement() {
        let lock = project_emitted_cargo_lock(
            &two_manifest_workspace(),
            &fixture_committed_lock(),
            &fixture_async_lock(),
        )
        .expect("two base64 compatibility classes coexist, not a conflict");
        assert!(!lock.contains("EmittedLockAuthorityConflict"), "{lock}");

        let files: im::Vector<Rc<crate::v1_std_core::TextFile>> = vec![text_file(
            "Cargo.toml",
            "[package]\nname = \"emitted_top\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\nbase64 = \"0.23\"\n",
        )]
        .into_iter()
        .collect();
        let picked =
            project_emitted_cargo_lock(&files, &fixture_committed_lock(), &fixture_async_lock())
                .expect("base64 0.23 is carried by the async authority class");
        assert!(
            picked.contains("name = \"base64\"") && picked.contains("checksum = \"B6423CHECKSUM\""),
            "{picked}"
        );
        assert!(!picked.contains("B6422CHECKSUM"), "{picked}");
    }

    #[test]
    fn a_demand_the_committed_lock_does_not_carry_refuses_rather_than_resolving() {
        let files: im::Vector<Rc<crate::v1_std_core::TextFile>> = vec![text_file(
            "Cargo.toml",
            "[package]\nname = \"emitted_top\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\nzz-async-only = \"1\"\n",
        )]
        .into_iter()
        .collect();
        let refusal =
            project_emitted_cargo_lock(&files, &fixture_committed_lock(), &fixture_async_lock())
                .expect_err("a demand neither committed authority carries is not resolved");
        assert!(refusal.contains("zz-async-only"), "{refusal}");
        assert!(
            refusal.contains("rather than resolving a new one"),
            "{refusal}"
        );
    }
}
