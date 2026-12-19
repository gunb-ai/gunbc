# Site 5 RED (diagnostic census, measurement on)
Pre-fix binary: sha256 87f48632acfb (built from commit 23bf5577e9a; generated mirror
v1_compiler_infer_resolve.rs:2112 passes n (authored node) to resolved_node_is_kernel_identity_for_name).
Command: cargo test -p v1-compiler --release --test site5_kernel_home_measure_twin -- --test-threads=1
- one_qualified_kernel_home_path... FAILED: std.types.Bool -> TypeRefMeasureBindingDisagreement count 2 (RED)
- five_kernel_home_string_is_exempt FAILED: std.host_text.HostText -> disagreement count 2 (RED)
- two_bare_kernel_twin_reports_no_disagreement ok (bare Bool exempt)
- three_foreign_leaf_bool_is_not_exempted ok (foreign leaf Bool still refuses)
- four_qualified_non_kernel_string_lookalike_is_not_exempted ok (v2.std.text.String still refuses)
