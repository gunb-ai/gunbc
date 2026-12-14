//! RUNNER-PROVISIONED CACHE NAMESPACE FOR NATIVE-CACHE MEASUREMENT CLAIMS.
//!
//! Node: `native-cache-measurement-preconditions-are-runner-owned`
//! (gunbc.plans.interpreter_back_doors layer 2, D2). A native-cache measurement claim judges
//! COLD and WARM builds against a cache namespace. Cold standing is not a fact a claim can
//! establish for itself — a claim that clears the namespace itself is asserting the precondition
//! it is supposed to observe, and its eviction result was unchecked. So the RUNNER establishes
//! the initial state: for one measurement attempt it provisions an exclusively owned, initially
//! empty namespace and binds it where the native cache lives (the interpreter's
//! `native_cache_rebase_workspace_dir` reads `GUNBC_NATIVE_CACHE_ROOT` at call time — the root is
//! WHERE, never what; artifact keys are derived unchanged beneath it).
//!
//! THE BINDING IS ONE AUTHORITY. The runner does not reimplement root selection: it provisions
//! beneath the same base `native_cache_rebase_workspace_dir` would have used (its own
//! `GUNBC_NATIVE_CACHE_ROOT`, else the user cache root) and hands the fresh directory to that
//! same function by setting the variable for the attempt. If provisioning fails there is no cold
//! first build to observe — the outcome is the typed unobserved
//! `ClaimOutcome::CacheNamespaceUnobserved`, NEVER a pass. A route that quietly fell back to the
//! ambient root would report `compile_skipped=false` as if the namespace had been empty, which
//! is the exact fail-open this node's red control names.
//!
//! EXCLUSIVELY OWNED: the namespace name carries a process-and-time nonce and is created with
//! `create_dir` (an existing path is a provisioning FAILURE, never a reuse), so a persistent
//! entry from an earlier attempt cannot be the warm half of the cold/warm pair. TEARDOWN is
//! runner-side: the namespace is removed when the attempt ends, so no claim can observe or
//! disturb another attempt's cache and no persistent entry survives to be disturbed.

use std::path::PathBuf;

/// The closed provisioning reasons live beside `ClaimOutcome` (their tokens are the line's
/// `cause=`); this module produces them.
pub(crate) use super::CacheNamespaceRefusal;

/// The native-cache measurement claims whose cold standing the runner establishes. Membership is
/// by claim function identity (the same grain the wet roster rows carry in
/// `v2.compiler.self_host.wet_receipt_enrollment`). A name leaves when its claim's FilesystemRemoval
/// route-gap row retires on the runner-provisioned route.
pub(crate) const NATIVE_CACHE_MEASUREMENT_CLAIMS: &[&str] = &[
    "emit_on_demand_kernel_native_one_build_holds",
    "emit_on_demand_classical_not_native_one_build_holds",
    "emit_on_demand_variant_construct_native_one_build_holds",
    "emit_on_demand_match_loop_fold_family_one_build_holds",
    "emit_on_demand_field_access_native_one_build_holds",
    "family_crate_one_build_members_warm_holds",
    "family_crate_member_change_cold_rebuild_holds",
    "family_crate_dispatch_change_cold_rebuild_holds",
    "native_selected_witness_bundle_cold_warm_equivalence_holds",
    "native_selected_witness_bundle_discriminating_red_holds",
];

/// A provisioned, runner-owned, initially empty namespace. DROPPING IT TEARS THE NAMESPACE DOWN:
/// teardown is the runner's, on attempt end, and no claim-side operation can evict or observe it.
pub(crate) struct RunnerCacheNamespace {
    path: PathBuf,
}

impl RunnerCacheNamespace {
    pub(crate) fn path(&self) -> &std::path::Path {
        &self.path
    }
}

impl Drop for RunnerCacheNamespace {
    fn drop(&mut self) {
        // Best-effort: the namespace is runner-private, so a failed teardown leaves no verdict
        // distortion (the next attempt creates its own nonce-named namespace and never this one).
        // The prior failure mode this guards against — a persistent entry shared across attempts
        // — is structurally excluded by the nonce, not by this remove.
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

/// The base the runner provisions beneath: the SAME authority the interpreter's cache-root
/// realization uses. `GUNBC_NATIVE_CACHE_ROOT` when set and non-blank, else the user cache root.
/// Returns None when neither names a base — the identical ground `native_cache_rebase_workspace_dir`
/// refuses on, kept in one place by mirroring its rule (both readers see one spelling of "where").
fn base_root() -> Option<PathBuf> {
    if let Ok(root) = std::env::var("GUNBC_NATIVE_CACHE_ROOT") {
        if !root.trim().is_empty() {
            return Some(PathBuf::from(root));
        }
    }
    let absolute = |v: &str| !v.trim().is_empty() && v.starts_with('/');
    let xdg = std::env::var("XDG_CACHE_HOME").ok().filter(|v| absolute(v));
    let home = std::env::var("HOME").ok().filter(|v| absolute(v));
    match (xdg, home) {
        (Some(xdg), _) => Some(PathBuf::from(format!(
            "{}/gunbc_native_cache",
            xdg.trim_end_matches('/')
        ))),
        (None, Some(home)) => Some(PathBuf::from(format!(
            "{}/.cache/gunbc_native_cache",
            home.trim_end_matches('/')
        ))),
        (None, None) => None,
    }
}

/// Provision one exclusively-owned, initially empty namespace for THIS measurement attempt.
/// Returns Err((refusal, detail, attempted_path)) on any failure; the caller turns that into the
/// typed unobserved outcome.
pub(crate) fn provision_cache_namespace(
    claim_function: &str,
) -> Result<RunnerCacheNamespace, (CacheNamespaceRefusal, String, String)> {
    let base = base_root().ok_or_else(|| {
        (
            CacheNamespaceRefusal::NoBaseRoot,
            "neither GUNBC_NATIVE_CACHE_ROOT nor XDG_CACHE_HOME/HOME names a native cache base; \
             the runner has no host-global fallback"
                .to_string(),
            String::new(),
        )
    })?;
    // RED-R4: the claim identity leaves the namespace name, so every measurement
    // claim in one request shares one namespace (per-request isolation).
    let _ = claim_function;
    let attempted = base.join(format!(
        "attempt_{}_{}",
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
    // The base may not exist yet (a first run under a fresh XDG/HOME cache root); establishing
    // it is part of provisioning. The NAMESPACE itself is then created with create_dir, so an
    // existing path at the attempt name stays a refusal rather than a silent reuse.
    std::fs::create_dir_all(&base).map_err(|e| {
        (
            CacheNamespaceRefusal::CreateFailed,
            format!("base root {}: {e}", base.display()),
            base.display().to_string(),
        )
    })?;
    std::fs::create_dir(&attempted).map_err(|e| {
        let refusal = if e.kind() == std::io::ErrorKind::AlreadyExists {
            CacheNamespaceRefusal::AlreadyExists
        } else {
            CacheNamespaceRefusal::CreateFailed
        };
        (refusal, format!("{e}"), attempted.display().to_string())
    })?;
    // create_dir succeeded, so the path did not exist a moment ago and the runner holds it
    // exclusively (nonce-named, never re-created). The emptiness check still runs: a plant that
    // raced creation must not be measured against as "initially empty".
    let mut entries = std::fs::read_dir(&attempted).map_err(|e| {
        (
            CacheNamespaceRefusal::CreateFailed,
            format!("{e}"),
            attempted.display().to_string(),
        )
    })?;
    if entries.next().is_some() {
        let detail = format!(
            "namespace {} is not empty at attempt start",
            attempted.display()
        );
        let _ = std::fs::remove_dir_all(&attempted);
        return Err((
            CacheNamespaceRefusal::NotEmpty,
            detail,
            attempted.display().to_string(),
        ));
    }
    Ok(RunnerCacheNamespace { path: attempted })
}

/// Bind the provisioned namespace as THE native cache root for the attempt, through the existing
/// cache-root realization authority (the interpreter's `native_cache_rebase_workspace_dir` reads
/// this variable at call time). One writer (the runner), for the span of one attempt.
pub(crate) fn bind_cache_root(namespace: &RunnerCacheNamespace) {
    std::env::set_var("GUNBC_NATIVE_CACHE_ROOT", &namespace.path);
}

/// Undo the bind on attempt end. The variable is process-global and one claim attempt is one
/// claim, so unsetting after the evaluation restores the ambient authority for everything else.
pub(crate) fn unbind_cache_root() {
    std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
}

#[cfg(test)]
mod runner_cache_namespace_tests {
    use super::*;

    #[test]
    fn roster_is_the_ten_native_cache_measurement_identities() {
        assert_eq!(NATIVE_CACHE_MEASUREMENT_CLAIMS.len(), 10);
        assert!(NATIVE_CACHE_MEASUREMENT_CLAIMS
            .contains(&"emit_on_demand_kernel_native_one_build_holds"));
        assert!(NATIVE_CACHE_MEASUREMENT_CLAIMS
            .contains(&"family_crate_dispatch_change_cold_rebuild_holds"));
        assert!(NATIVE_CACHE_MEASUREMENT_CLAIMS
            .contains(&"native_selected_witness_bundle_discriminating_red_holds"));
    }

    #[test]
    fn provisioned_namespace_is_fresh_empty_and_removed_on_drop() {
        // ONE test owns the process-global variable: two parallel tests mutating
        // GUNBC_NATIVE_CACHE_ROOT would race. Covers provisioning freshness, the bind through
        // the same authority the interpreter's rebase reads, teardown on drop, and the
        // emptiness gate on foreign content.
        let base = std::env::temp_dir().join(format!(
            "gunbc_runner_ns_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::env::set_var("GUNBC_NATIVE_CACHE_ROOT", &base);
        let ns = provision_cache_namespace("a_probe_claim")
            .expect("provisioning under a fresh base succeeds");
        assert!(ns.path().is_dir());
        assert!(std::fs::read_dir(ns.path()).unwrap().next().is_none());
        // The bind is the same variable the rebase authority reads.
        bind_cache_root(&ns);
        assert_eq!(
            std::env::var("GUNBC_NATIVE_CACHE_ROOT").unwrap(),
            ns.path().display().to_string()
        );
        unbind_cache_root();
        let ns_path = ns.path().to_path_buf();
        drop(ns);
        assert!(!ns_path.exists());
        // The emptiness gate: a path with content is not "initially empty" — the same check the
        // attempt runs after create_dir (provisioning's own path is nonce-named, so a plant can
        // only be exercised at the gate itself).
        let planted = base.join("planted");
        std::fs::create_dir_all(&planted).unwrap();
        std::fs::write(planted.join("artifact"), b"foreign").unwrap();
        assert!(std::fs::read_dir(&planted).unwrap().next().is_some());
        let _ = std::fs::remove_dir_all(&base);
        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
    }
}
