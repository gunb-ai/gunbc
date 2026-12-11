# L1 root-delete recipe (for hand-off; from session/royal-lynx-524-l1-wip @ eaf7cc5383c, base cb6c39cabcd)

DONE in eaf7cc5383c (multi-module delete + probe lib rm):
- dag/std/primitives.dag: removed compile_dag_multi_module_fixture, claim_scope_dag_multi_module_fixture, multi_module_fixture, compile_fixture entries.
- src/v1/04_method.dag: removed the 4 registry entries.
- dag/gunbc/v1/v1_interpreter_primitive_surface.dag: removed the 2 multi-module dispatch arms.
- dag/gunbc/instruments/multi_module_compile_fixture.dag: removed compile_dag_multi_module_fixture + claim_scope_dag_multi_module_fixture wrapper fns.
- src/v1/stage0/src/v1_interpreter.rs: removed the 2 multi-module free_call arms + helpers claim_scope_fixture_value + multi_module_compile_fixture_value.
- git rm dag/gunbc/compile_census_probe.dag (whole probe lib).

TODO (census door + shell door + rung_drop + proof):
- dag/std/primitives.dag ~:714: remove compile_dag_diagnostic_census entry. (Shell entry compile_diagnostic_shell_transport_operation_rows ~:704 is NOT this node: msg_f13c4baf — LEAVE it.)
- src/v1/04_method.dag ~:392: remove compile_dag_diagnostic_census registry entry.
- dag/gunbc/v1/v1_interpreter_primitive_surface.dag: remove the compile_diagnostic_census dispatch arm (authored_spelling "compile_dag_diagnostic_census").
- src/v1/stage0/src/v1_interpreter.rs ~:28404 free_call arm (=="compile_dag_diagnostic_census") + ~:19666 fn compile_diagnostic_census_value. Also the stale doc comment ~:19666-19778. (The opaque-host-call strings ~:33231-33330 are fine as strings.)
- dag/gunbc/compile_diagnostic_census.dag: delete the fold `compile_dag_diagnostic_census` (~:137, ends before parse_blocking_rows ~:153). KEEP the accessors (census_blocking_rows/advisory/rows_of_class/total_count/blocking_rows_of_class/at_subject/count_at_key/key_of/histogram*/blocking_histograms_equal/differ_by_exactly_the_target_key) — L4 retires. Delete shell wrapper shell_transport_operation_rows (~:295) is NOT this node — LEAVE. Delete stale doc comment ~:1966-19778 (in stage0) that names the deleted wrapper.
- Two non-witness callers reference the census fold by name (roster-import sweep + std/operation_declaration) — update/remove those rows by name if the fold's registry removal breaks them.
- Add ONE bounded rung_drop module under dag/gunbc/rung_drop/: TypedDeclaration, previous=OnLadderAt, temporary=OutsideTheLadder, reason=ReplacementStaged{replacement="port to the runner route L2-L4"}, population = all 217 files by name (see /tmp list; = 216 test/claim witnesses + dag/gunbc/recurring_failure_mode/bare_name_resolved_by_proximity_standing_in_for_resolution.dag), restoration trigger "every listed claim back on the runner route".
- Retire dag/gunbc/v1/compile_dag_diagnostic_census_two_route_standing.dag:55 reference.
- L1 one-witness proof (in this file's git history or /tmp/l1_proof_after.dag): //test/claim/artifact_store_replay_witness:artifact_compiles_clean_with_no_rows asserts CompileFixtureRow(single_module_fixture(inline_fixture_module(...)), AllBlocking, Eq, 0) HELD.

BUILD dance (stage0 is hand-mirrored; must emit from the RESTORED tree then re-delete):
1. Restore the multi-module arms+helpers + probe lib: `git checkout cb6c39cabcd -- dag/gunbc/compile_census_probe.dag` and revert ONLY the stage0 v1_interpreter.rs helper+arm deletions (keep the .dag deletions? NO — restore stage0 arms/helpers so the interpreter dispatch compiles while generated files emit). Simpler: build bin from cb6c39cabcd tree, then:
   - bin = build of cb6c39cabcd (has all free_calls). Use it to run heal_repair on the DELETED tree.
2. `gunbc run --source-root . //gunbc.runtime.heal_repair:heal_repair` (via /tmp/heavy.sh flock lock, since src/v2 coupling forces full rebuild). Loop until FixedPoint + empty diff.
3. cargo build --release --bin gunbc ; clippy --all-targets -D warnings ; run L1 proof + probe refs ; open PR.
NOTE: launch heal ONLY via `setsid bash -c '/tmp/heavy.sh /tmp/l1_heal.sh' >/tmp/l1_heal_wrap.log 2>&1 </dev/null & disown`. NEVER two at once. Bin for l1 worktree: symlink /tmp/l1/target/release/gunbc -> /tmp/l1-target/release/gunbc.

## Clarification (verified by reading 33250-33335): the opaque_host_call_reach census strings
Lines ~33260/33320/33323/33330 in src/v1/stage0/src/v1_interpreter.rs call note_opaque_host_call_reach("compile_dag_diagnostic_census") / ("compile_dag_multi_module_fixture") INSIDE #[test] fns (multiple_reached_operations_are_all_carried_and_deduplicated, reset_clears_the_reach_but_leaves_the_surface_armed, an_unarmed_surface_is_unknown_and_never_the_benign_population, ..._moves_a_claim_out_of_the_benign_population). They are SAMPLE STRINGS exercising the OpaqueHostCallReach enum, NOT reachability assertions on the primitives. Removing the census/multi-module free_call arms does NOT trip these. Optional: retarget the sample strings to a surviving op (e.g. emit_host_run_transport_cached) for cleanliness; not required for green.
Production sites that MUST go with the census door: primitives.dag:714 (string in the primitives list), 04_method.dag:392 (BuiltinSignature registry entry), v1_interpreter_primitive_surface.dag:1039-1043 (InterpreterPrimitiveDispatchArm, identity free_call.compile_dag_diagnostic_census, authored_spelling compile_dag_diagnostic_census), stage0 v1_interpreter.rs:28404-28408 (free_call arm) + fn compile_diagnostic_census_value at :19881 (and its doc-comment block above), and the fold in dag/gunbc/compile_diagnostic_census.dag. Multi-module sites already removed in eaf7cc5383c.
