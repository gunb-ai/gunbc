# Remaining whole-tree resolver callers

This inventory follows cold calls after claim discovery and selected functions moved to demand acquisition. A warm shared index can hide the underlying walk. The strict and primary-precedence pools have different duplicate policies, and explicitly supplied worktree roots can require an owned index.

| Caller | Question it answers | Disposition |
| --- | --- | --- |
| `emission::prepare`, whole-root and population subjects | What does the chosen primary population emit? | Retain primary enumeration. Include dependency-root sources as the primary subject reaches them. The explicit-entry arm already uses demand acquisition. |
| `run_required_bare_reference_admission` | Does every source in the pool have a bare-reference admission verdict? | Retain complete enumeration for floor coverage. Parse sweeps and layout conformance also require their declared populations. |
| `heads_reading_differential` | Do the full parser and the declaration-head reader agree on every indexed module? | Retain enumeration. A smaller sample changes the meaning of the differential. |
| `bare_reference_channel_readings` | For the named entries, which providers did the legacy bare-reference channel pull? | Keep the legacy index while this instrument measures that channel. Retire this measurement with the channel or compare both producers during migration. |
| `regen_module_edges`, `regen_module_names` | Which modules and reverse dependency edges exist across the regeneration universe? | Retain enumeration for reverse impact, including the owned-worktree case. Share the population when both consumers use the same roots and duplicate policy. |
| `regen_input_sources_over_roots` | What feeds the seed's self-compile? | Enumerate the seed entry root. Acquire its dependencies on their admitted roots, preserving qualified and bare references and sorted repo-relative paths. |
| `build_v1_attribution_multi_entry_index` | Which v1 modules belong to the affected set? | Retain the primary-precedence population, including the extra `src/v1` root. |
| `render_affected_set_bound`, `render_scope_selection`, `regen_scope_worktree_admitted` | Which affected set, scope or admission does a named function derive from its supplied data? | Demand each function's authority entry. Its inputs can still include the corpus-wide edges collected above. |
| `reach_base_standings`, `ci_floor_commit_witness_claim_pairs`, `witness_gates::{commit_witness_claim_pair_resolvable, commit_witness_claim_roster_defects}` | Which named claims does the schedule require and what standing or resolvability does each have? | Demand the schedule, then each named entry on the supplied worktree roots. Preserve file-level test markers and located refusals. |
| `scratch_index_for_fixture_closure_extension`, `import_closure_dag_files`, `resolve_seeded_compile_closure` | What enters this fixture or seeded entry closure? | Demand the seed closure. Preserve virtual source overrides, root-specific duplicate policy and fixture cache isolation. A fixture can have imports as well as qualified and bare references. |
| `load_sources_for_entry`, `load_sources_for_entry_with_pool_index`, `resolve_entry_graph` | Which sources or graph belong to one entry? | Move entry-scoped production uses to the shared demand resolver. Account for public callers, strict and primary-precedence semantics, and differential tests before retiring these wrappers. |
| `install_output_policy`, `install_group_syntax`, `project_witness_cost_receipt` | What does one named authority say about output or observations? | These public Rust functions have no in-tree production callers. Check external consumers before retirement. Any retained output-policy reader must preserve failure handling and dependencies reached by bare and qualified references. |
| `floor_git_diff_range`, `floor_diff_comparison_readout`, `floor_diff_baseline_readout`, `floor_git_diff_name_status_range`, `checker_dependency::evaluate_application`, `reach_planned_for_event`, `resolve_hygiene_ctx` | What does one floor, checker, reach or hygiene function report? | Demand each authority. The check itself can inspect the complete tree when its contract calls for that. |
| `emit_host::compile_dag_candidate_resolved_call_edges_uncached` | Which resolved call edges occur in the chosen candidate entries? | Preserve candidate enumeration when the population is tree-wide. Resolve individual candidates on their supplied roots. |
| `generated_artifact_boundary_host::{run_docs_projection_agreement, generated_artifact_ctx}` | What does the generated-artifact authority say about its roster or documentation projection? | Demand its entry. Preserve the separate walk over the roster being checked. |
| `namespace_baseline::evaluate_owned_item_in`, `LiveDagIndex::get` via `closure_paths_of` | What value does the revision's named item declare, and which live files make up the comparison closure? | Demand the named entry from the appropriate revision or live tree. Preserve hermetic evaluation, exact declaration ownership and revision-specific source bytes. |
| `run_typed_graph_exclusive_bytes_floor_subject` | How many bytes does each class own in the floor's strictly prepared subject? | Retain preparation of the floor's actual subject. The measurement must use the same gate seeds, exclusions and observation point as the floor. |

The shared pool enters through `try_process_shared_index_for_pool`. The strict wrapper `try_process_shared_index`, the fatal wrapper `process_shared_index_or_refuse`, and `resolve_entry_graph_shared` feed it. `try_index_for_run_or_owned_pool` selects the live shared pool or an owned one. The primary-precedence and owned constructors are included above because callers can take those routes on different inputs.

The per-root `tree_census_nodes` seeds the files beneath that root and follows import adjacency. `primary_root_subject_closure` also follows qualified and bare references to a fixed point. The comment on `tree_bare_census_for_root` claims the two have gate parity by construction. Import adjacency alone does not establish that parity. Revisit `closure_name_census` and `tree_symbol_index_memo` with the last consumer of each population.

Test-only uses include cache-residency and fixture-extension controls, primary-precedence membership and declared-import oracles, `ctx_for_decoding`, `minted_keys`, `dag_host_sink_callee_symbols`, and the interpreter’s cast-index and file-effect-renderer oracles. The public `compile_declared_import_closure_only_with_pool` is called by those import controls. Keep independent comparison routes while they are the reference for production changes.

To repeat the caller search from the repository root, run

```sh
git grep -nE '(try_process_shared_index(_for_pool)?|process_shared_index_or_refuse|resolve_entry_graph_shared|try_index_for_run_or_owned_pool|build_multi_entry_index(_primary_precedence)?)\(' -- ':(glob)src/v1/stage0/**/*.rs'
git grep -nE 'tree_census_nodes|closure_name_census|tree_symbol_index_memo|primary_root_subject_closure' -- ':(glob)src/v1/stage0/src/**/*.rs'
```

Compile-clean reads its diagnostic policy through the whole-entry demand resolver and evaluates the row hermetically.

Regeneration enumerates the module roster once for generation roles, then demand-resolves the role policy on its supplied roots. The policy receives that roster as data. The obsolete compile-clean path predicates, batch-summary renderer and scoped-run observer lost their Rust callers and have been removed.

The claim command resolves unknown exact labels by module layout, resolves discovery on its own closure, and resolves each selected entry on its settled closure. For a native entry, `native_product_cache::derive_key` hashes the source snapshots held by the prepared emission, including generated providers.

When a generated provider enlarges a closure, the resolver rebuilds its index from the retained source snapshots. Previously visited modules reuse their parses and validate the names their reference walks consulted. The enlarged name set can change the reading of an earlier dotted expression.
