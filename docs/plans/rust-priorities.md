# Which Rust can go first?

[Filter the inventory](rust-priorities.tsv) by priority or source file. At `6d9b92d1fb9` the 264 rows cover **159,199 lines in 152 files**. This includes the divergent stage0 entry and excludes 208 generated files. Of the lines in scope, 88,775 are outside test and witness spans.

**Start with the memory envelope decision.** It has a live caller, a small input surface and executable DAG rules. In parallel, check whether the import migration still needs its one-shot example. That is the largest potential deletion without a replacement.

## Recommended order

The line counts below measure what to inspect. They include types, comments and wiring that may survive. The P numbers describe the kind of work, so a P2 migration can outrank a P0 deletion.

| Rank | Rust under review | Who needs it and what to do |
| --- | ---: | --- |
| 1 | [Memory envelope](../../src/v1/stage0/src/target_invocation_host.rs#L4856) · 122 | Test invocation checks whether a slot is required and whether memory use violated it. Generate the decision and verdict from [memory_envelope.dag](../../dag/gunbc/host/memory_envelope.dag). Keep kernel reads and receipt capture in Rust. Compare missing and unreadable settings, absent swap gauges, OOM kills and zero swap limits with the [witness](../../dag/test/claim/host/memory_envelope_witness.dag). |
| 2 | [Cgroup binding](../../src/v1/stage0/src/memory_governor.rs#L796) · 189 | Stage0 decides whether to attempt binding and what to report. The range check already uses generated policy. Move the remaining decision, refusal text and note to [memory_cgroup_binding.dag](../../dag/gunbc/host/memory_cgroup_binding.dag). Preserve the early return before a filesystem probe and keep all kernel writes local. Check existing bindings, missing controllers and unknown usage. |
| 3 | [Import qualification example](../../src/v1/stage0/examples/qualify_imports.rs) · 698 | A maintainer runs this Cargo example to rewrite a separate source tree for the import cutover. No named invocation was found in the tracked gunbc or ctrl trees. Confirm the last rehearsal with the migration owner. If complete, delete the example without a DAG port. Move this to first place as soon as that is confirmed. |
| 4 | [Whole-corpus admission](../../src/v1/stage0/src/memory_governor.rs#L41) · 324 | [Emission preparation](../../src/v1/stage0/src/cli_run/emission.rs#L96) must decide before resolving the corpus. Start with the 199 lines covering verdicts and diagnostics. [The DAG rule](../../dag/gunbc/whole_corpus_compile_admission.dag) needs a seed projection to run that early. Check ordered roots, wrong repository, missing measurements and budget equality. Review the other 125 lines of identity and demand parsing separately. |
| 5 | [Revision helpers](../../src/v1/stage0/src/namespace_baseline.rs) · 571 in the largest P1 group across two files | The old joint-claim binary is gone. Four integration tests still import the baseline module. Check public callers and shrink duplicate revision setup while retaining revision-only files, missing live paths, historical parser decoding and unread-string checks. Gating code alone saves no source lines. |
| 6 | [Fixture comparisons](../../src/v1/stage0/src/cli_run/fixture_row_route.rs#L2183) · 837 in the enclosing group | The fixture runner compares compiler findings. [The DAG fixture model](../../dag/gunbc/instruments/multi_module_compile_fixture.dag) describes expectations. Start with the count comparator and histogram relations. Prove mismatches, duplicate counts and unavailable observations before removing Rust. Keep message and span assertions that the census cannot express. |

For the first two changes, follow the [test admission migration](https://github.com/gunb-ai/gunbc/pull/18466). Expose pure functions through the [seed policy](../../src/v1/seed_host_policy.dag), compare generated and interpreted results, then remove the handwritten decision. Report generated growth separately. Avoid pulling a runtime interpreter into startup.

## What remains by priority

| Priority | Lines | Interpretation |
| --- | ---: | --- |
| P0 | 3 | One public setter has no external Rust identifier hit. [The wet wall-budget issue](../../dag/gunbc/guarantee_stall/local_repo_wet_lane_per_row_wall_budget_unarmed_stall.dag) names it as a missing call. Resolve that before deletion. |
| P1 | 755 | Fourteen connected groups have only test or witness references in the scan. The largest accounts for 571 lines. |
| P2 | 13,889 | Compare live Rust with a related DAG implementation or model. The 2,132-line emitted-closure host also invokes Cargo and reads diagnostics. A crate graph cannot replace those effects. |
| P3 | 35,542 | Establish the consumer or add missing behavior. Interpreter evaluation and witness binaries need adverse-case coverage. Check release builds before deleting binaries. |
| P4 | 38,586 | Early loading, filesystem access, process control and enforcement. Extract decisions only where the seed can call them in time. |
| P5 | 70,424 | Tests, fixtures and explicit test-feature code. Keep independent checks of generated code and interpreter behavior. |

## How to read the inventory

The prior snapshot at `88f6d60eabf` covered 167,565 lines. The repository-wide decrease is 8,366 lines across all contributors. Category changes also reflect corrected test attribution. This refresh labels test evidence P5 and counts external test modules and explicit `test_hooks` and `interp_test_witness` paths there. Some feature-enabled binaries use that code. P5 does not imply dispensability.

Each source line counts once. P0 and P1 list exact function spans. P5 uses file names and counts test spans within them. P2–P4 ranges are navigation aids and exclude those previously counted lines. A sample reference identifies a place to start tracing a consumer. A DAG lead can be a plan, a record or a partial model.

The static scan uses Rust syntax trees. It starts with unique non-test shell function names of at least seven characters absent from generated Rust. It repeatedly removes functions with production identifier references from outside the candidate set, then groups connected survivors. A test reference anywhere in a group puts it in P1. Check public users, macros, generated strings, platform gates and implicit trait calls before deleting anything.
