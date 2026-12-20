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
}

/// A package carried by a committed lock authority. A block is a registry authority only when it
/// carries a `source` — path/workspace members are rendered from the emitted manifests, never copied
/// from a lock. `deps` holds the dependency edges the authority itself recorded, used to check the
/// authority is internally whole (no edge names a package the authority omits).
#[derive(Clone)]
struct CommittedPackage {
    name: String,
    version: String,
    body: String,
    deps: Vec<String>,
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

fn parse_emitted_manifest(path: &str, text: &str) -> Option<EmittedManifest> {
    if path != "Cargo.toml" && !path.ends_with("/Cargo.toml") {
        return None;
    }
    let mut package = String::new();
    let mut version = String::new();
    let mut path_deps = Vec::new();
    let mut registry_deps = Vec::new();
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
                if let Some((key, is_path, _)) = dep_key_and_kind(line) {
                    if is_path {
                        path_deps.push(key);
                    } else {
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
    })
}

fn parse_committed_lock(text: &str) -> Vec<CommittedPackage> {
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
                    let dname = token.split(' ').next().unwrap_or("").to_string();
                    if !dname.is_empty() {
                        deps.push(dname);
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
        if !name.is_empty() && has_source {
            out.push(CommittedPackage {
                body: body_lines.join("\n"),
                deps,
                name,
                version,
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

/// THE COMMITTED LOCK AUTHORITIES are per-configuration locks, each minted by `cargo` itself from an
/// emitted crate's exact manifest for one dependency configuration, seeded from the repository
/// `Cargo.lock` so every shared pin is held at the repository version and the result is a lock cargo
/// accepts unchanged under `--offline --locked`. An emitted build copies its configuration's authority
/// VERBATIM — `cargo` stays the only writer of resolution; the projection only renders the emitted
/// workspace's own path-member blocks beside it. A configuration the demand model can name but whose
/// authority was never committed is a located refusal, never a fresh resolve or a fallback.
const AUTHORITY_DIR: &str = "emitted-lock-authorities";

/// THE RE-MINT RECIPE, named in the refusal so the author whose repository `Cargo.lock` bump trips a
/// drifted authority knows exactly what to run. It runs once, off emission, and its result is committed.
/// It never runs at emission — the emitted lock is a copy of the committed authority, never a resolve.
const AUTHORITY_REMINT_RECIPE: &str =
    "to (re-)mint a committed emitted-crate lock authority for one dependency configuration: create a \
     scratch crate whose [dependencies] are exactly that configuration's registry demands with their \
     fixed features (base = im 15.1 [serde], unicode-ident 1, unicode-properties 0.1 [emoji], serde 1 \
     [derive,rc], serde_json 1, libc 0.2, stacker 0.1, lazy_static 1, ureq 2 [json], sha2 0.10; the clap \
     configuration adds clap 4 [derive]; the async configuration adds tokio 1 [full] and async-trait 0.1; \
     the clap-async configuration adds all three), seed it with the repository Cargo.lock, run `cargo \
     build --release --offline` so cargo finalises the closure in place with no re-resolve, then commit \
     the registry-package blocks of the resulting Cargo.lock as the configuration's authority file at \
     src/v1/stage0/src/cli_run/emitted_crate_workspace_host.rs:AUTHORITY_DIR.";

/// The dependency configuration of an emitted crate. It is read from the SAME demand the manifests
/// carry: the `[dependencies]` every workspace member declares are emitted from
/// `emitted_crate_dependencies(demand)`, so the presence of `clap` names `renders_clap_cli` and the
/// presence of `tokio`/`async-trait` names `renders_async_services`. Deriving the configuration from the
/// manifests — not a second hand list — keeps the committed authority keyed on the toggles that produced
/// the demands, so a model that grew a new demand would surface as a missing-authority refusal.
struct EmittedCrateLockConfig {
    renders_clap: bool,
    renders_async: bool,
}

impl EmittedCrateLockConfig {
    fn name(&self) -> &'static str {
        match (self.renders_clap, self.renders_async) {
            (false, false) => "base",
            (true, false) => "clap",
            (false, true) => "async",
            (true, true) => "clap-async",
        }
    }
}

fn emitted_crate_lock_config(manifests: &[EmittedManifest]) -> EmittedCrateLockConfig {
    let has = |needle: &str| {
        manifests
            .iter()
            .any(|m| m.registry_deps.iter().any(|d| d == needle))
    };
    EmittedCrateLockConfig {
        renders_clap: has("clap"),
        renders_async: has("tokio") || has("async-trait"),
    }
}

/// THE EMITTED CRATE'S DEPENDENCY LOCK — copied VERBATIM from the committed authority for its
/// configuration, never a fresh `cargo` resolve (the un-pinned resolve is what made two builds of one
/// emitted source give different executable identities). The committed authority is the exact closure
/// cargo finalises for that configuration's fixed demand set, so copying it whole — beside the emitted
/// workspace's own path-member blocks rendered from its manifests — is the lock cargo accepts unchanged
/// under `--offline --locked`. Two guards run before cargo ever does: every dependency a manifest names
/// directly must be carried by the authority, and every dependency edge the authority itself recorded
/// must resolve to a package the authority carries — so a demanded package removed from the authority is
/// a located `EmittedDependencyUnlocked`, never a silent resolve. `cargo` stays the only writer of
/// resolution; nothing here re-solves versions or chooses between two authorities.
fn project_emitted_cargo_lock(
    files: &im::Vector<Rc<crate::v1_std_core::TextFile>>,
    authority: &str,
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
    let config = emitted_crate_lock_config(&manifests);
    let packages = parse_committed_lock(authority);
    let carried: std::collections::BTreeSet<&str> =
        packages.iter().map(|p| p.name.as_str()).collect();

    for m in &manifests {
        for d in &m.registry_deps {
            if member_names.iter().any(|n| n == d) {
                continue;
            }
            if !carried.contains(d.as_str()) {
                return Err(refusal(
                    "EmittedDependencyUnlocked",
                    format!(
                        "the emitted crate demands `{d}`, but the committed `{}` lock authority \
                         carries no such package; the emitted lock copies the committed authority \
                         rather than resolving a new one. {AUTHORITY_REMINT_RECIPE}",
                        config.name()
                    ),
                ));
            }
        }
    }

    for p in &packages {
        for e in &p.deps {
            if !carried.contains(e.as_str()) && !member_names.iter().any(|n| n == e) {
                return Err(refusal(
                    "EmittedDependencyUnlocked",
                    format!(
                        "the committed `{}` lock authority records `{}` depending on `{e}`, but \
                         carries no such package, so the authority is incomplete. \
                         {AUTHORITY_REMINT_RECIPE}",
                        config.name(),
                        p.name
                    ),
                ));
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
        deps.dedup();
        entries.push((
            m.package.clone(),
            m.version.clone(),
            render_lock_package(&m.package, &m.version, &deps),
        ));
    }
    for p in &packages {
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

/// Read the committed lock authority for the emitted crate's dependency configuration — the one file
/// `cargo` minted for that configuration's fixed demand set — and write it beside the emitted Cargo.toml,
/// so the `--locked` build and fetch read the committed authority instead of a fresh resolve. A
/// configuration the demand model names whose authority was never committed is a located refusal, never a
/// fallback or a resolve.
fn write_projected_emitted_lock(
    root: &Path,
    files: &im::Vector<Rc<crate::v1_std_core::TextFile>>,
) -> Result<(), String> {
    let repo_root = super::process_workspace_root();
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
    let config = emitted_crate_lock_config(&manifests);
    let authority_path = repo_root
        .join(AUTHORITY_DIR)
        .join(format!("{}.Cargo.lock", config.name()));
    let authority = std::fs::read_to_string(&authority_path).map_err(|_| {
        refusal(
            "EmittedLockAuthorityMissing",
            format!(
                "the emitted crate is a `{}` configuration but no committed lock authority exists at \
                 {}; the emitted lock copies a committed authority rather than resolving a new one. \
                 {AUTHORITY_REMINT_RECIPE}",
                config.name(),
                authority_path.display()
            ),
        )
    })?;
    let lock = project_emitted_cargo_lock(files, &authority)?;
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

    fn lock_with(blocks: &str) -> String {
        format!(
            "# This file is automatically @generated by Cargo.\n\
             # It is not intended for manual editing.\n\
             version = 4\n\n{blocks}"
        )
    }

    fn authority_libc_serde() -> String {
        lock_with(
            "[[package]]\nname = \"libc\"\nversion = \"0.2.186\"\n\
             source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
             checksum = \"LIBCCHECKSUM\"\n\n\
             [[package]]\nname = \"serde_core\"\nversion = \"1.0.219\"\n\
             source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
             checksum = \"CORECHECKSUM\"\n\n\
             [[package]]\nname = \"serde_json\"\nversion = \"1.0.140\"\n\
             source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
             checksum = \"JSONCHECKSUM\"\ndependencies = [\n \"serde_core\",\n]\n",
        )
    }

    /// The projection copies its configuration's authority whole, not the closure a resolver would
    /// derive: a registry package the authority carries but no manifest names is still emitted verbatim
    /// at its pinned checksum. This is what keeps `cargo` the only writer of resolution — the projection
    /// never decides which packages belong.
    #[test]
    fn the_emitted_lock_copies_the_committed_authority_verbatim() {
        let authority = format!(
            "{}\n[[package]]\nname = \"undemanded-extra\"\nversion = \"9.9.9\"\n\
             source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
             checksum = \"EXTRACHECKSUM\"\n",
            authority_libc_serde()
        );
        let lock = project_emitted_cargo_lock(&two_manifest_workspace(), &authority)
            .expect("the base demands libc and serde_json, both carried");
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
            lock.contains("name = \"undemanded-extra\"")
                && lock.contains("checksum = \"EXTRACHECKSUM\""),
            "an authority-carried package must be copied even though no manifest demands it: {lock}"
        );
        assert!(lock.contains("name = \"emitted_top\""), "{lock}");
        assert!(lock.contains("name = \"v2-emitted-runtime\""), "{lock}");
    }

    /// A dependency named directly by an emitted manifest but carried by no authority is a located
    /// refusal naming the demand, never a fresh resolve.
    #[test]
    fn a_direct_demand_the_authority_does_not_carry_refuses_rather_than_resolving() {
        let files: im::Vector<Rc<crate::v1_std_core::TextFile>> = vec![text_file(
            "Cargo.toml",
            "[package]\nname = \"emitted_top\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\ntokio = { version = \"1\", features = [\"full\"] }\n",
        )]
        .into_iter()
        .collect();
        let refusal = project_emitted_cargo_lock(&files, &authority_libc_serde())
            .expect_err("tokio is demanded but no committed authority carries it");
        assert!(refusal.contains("EmittedDependencyUnlocked"), "{refusal}");
        assert!(refusal.contains("tokio"), "{refusal}");
        assert!(
            refusal.contains("rather than resolving a new one"),
            "{refusal}"
        );
    }

    /// A demanded package removed from the authority is caught before cargo resolves: the package that
    /// recorded the edge to it (here `stacker` -> `psm`) still names a package the authority omits, so
    /// the authority is internally incomplete and the projection refuses, located, at the missing name.
    #[test]
    fn a_removed_transitive_package_is_refused_before_cargo_resolves() {
        let authority = lock_with(
            "[[package]]\nname = \"stacker\"\nversion = \"0.1.25\"\n\
             source = \"registry+https://github.com/rust-lang/crates.io-index\"\n\
             checksum = \"STACKERCHECKSUM\"\ndependencies = [\n \"psm\",\n]\n",
        );
        let files: im::Vector<Rc<crate::v1_std_core::TextFile>> = vec![text_file(
            "Cargo.toml",
            "[package]\nname = \"emitted_top\"\nversion = \"0.0.0\"\nedition = \"2021\"\n\n\
             [dependencies]\nstacker = \"0.1\"\n",
        )]
        .into_iter()
        .collect();
        let refusal = project_emitted_cargo_lock(&files, &authority)
            .expect_err("stacker names psm but the authority carries no psm package");
        assert!(refusal.contains("EmittedDependencyUnlocked"), "{refusal}");
        assert!(refusal.contains("psm"), "{refusal}");
    }
}
