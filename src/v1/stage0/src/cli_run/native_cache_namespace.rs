use std::path::PathBuf;

pub(crate) use super::CacheNamespaceRefusal;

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

pub(crate) struct RunnerCacheNamespace {
    path: PathBuf,
    previous_binding: Option<Option<std::ffi::OsString>>,
}

#[cfg(test)]
impl RunnerCacheNamespace {
    pub(crate) fn path(&self) -> &std::path::Path {
        &self.path
    }
}

impl Drop for RunnerCacheNamespace {
    fn drop(&mut self) {
        match self.previous_binding.take() {
            Some(Some(previous)) => std::env::set_var("GUNBC_NATIVE_CACHE_ROOT", previous),
            Some(None) => std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT"),
            None => {}
        }
        let _ = std::fs::remove_dir_all(&self.path);
    }
}

fn base_root() -> Option<PathBuf> {
    crate::v1_interpreter::native_cache_base_root().map(PathBuf::from)
}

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
    let attempted = base.join(format!(
        "attempt_{}_{}_{}",
        claim_function,
        std::process::id(),
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .map(|d| d.as_nanos())
            .unwrap_or(0)
    ));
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
    let previous_binding = std::env::var_os("GUNBC_NATIVE_CACHE_ROOT");
    std::env::set_var("GUNBC_NATIVE_CACHE_ROOT", &attempted);
    Ok(RunnerCacheNamespace {
        path: attempted,
        previous_binding: Some(previous_binding),
    })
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
    fn provisioned_namespace_binds_scoped_and_leaves_foreign_entries_alone() {
        let base = std::env::temp_dir().join(format!(
            "gunbc_runner_ns_test_{}_{}",
            std::process::id(),
            std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .unwrap()
                .as_nanos()
        ));
        std::env::set_var("GUNBC_NATIVE_CACHE_ROOT", &base);
        let planted = base.join("planted");
        std::fs::create_dir_all(&planted).unwrap();
        std::fs::write(planted.join("artifact"), b"foreign").unwrap();

        let ns = provision_cache_namespace("a_probe_claim")
            .expect("provisioning under a fresh base succeeds");
        assert!(ns.path().is_dir());
        assert!(std::fs::read_dir(ns.path()).unwrap().next().is_none());
        assert_eq!(
            std::env::var("GUNBC_NATIVE_CACHE_ROOT").unwrap(),
            ns.path().display().to_string()
        );
        let first_path = ns.path().to_path_buf();
        drop(ns);
        assert!(!first_path.exists());
        assert_eq!(
            std::env::var("GUNBC_NATIVE_CACHE_ROOT").unwrap(),
            base.to_string_lossy()
        );

        let ns2 = provision_cache_namespace("a_probe_claim")
            .expect("a second sequential attempt provisions under the same configured root");
        assert!(ns2.path().is_dir());
        assert_ne!(ns2.path(), first_path.as_path());
        let second_path = ns2.path().to_path_buf();
        drop(ns2);
        assert!(!second_path.exists());
        assert_eq!(
            std::env::var("GUNBC_NATIVE_CACHE_ROOT").unwrap(),
            base.to_string_lossy()
        );
        assert!(planted.join("artifact").exists());

        assert!(std::fs::read_dir(&planted).unwrap().next().is_some());

        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
        let ns3 =
            provision_cache_namespace("a_probe_claim").expect("provision without a prior binding");
        assert_eq!(
            std::env::var("GUNBC_NATIVE_CACHE_ROOT").unwrap(),
            ns3.path().display().to_string()
        );
        drop(ns3);
        assert!(std::env::var_os("GUNBC_NATIVE_CACHE_ROOT").is_none());

        let _ = std::fs::remove_dir_all(&base);
        std::env::remove_var("GUNBC_NATIVE_CACHE_ROOT");
    }
}
