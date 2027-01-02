# Remaining Rust after #19153

At [the merge of #19153](https://github.com/gunb-ai/gunbc/commit/028a3a0e5ecaebc1293856fbd14af8e955b455da), **367 tracked Rust files contain 436,409 lines**. Current generators account for 285,336 lines. The remaining **151,073 retained lines** include 70,924 lines of tests and fixtures and 785 lines of feature-gated hooks. That leaves **79,364 lines outside those spans**. Of these, 69,951 belong to the compiler, 9,034 to other release binaries and 379 to the build script.

- Filter [all 367 files](rust-inventory.tsv) by size, test and feature counts, build target, retirement plan or generated source.
- Explore [277 work items](rust-priorities.tsv) by responsibility, source range, reference and next check.
- Compare [33 unused-code findings](rust-unused.tsv) in ordinary builds with the same targets compiled as tests.
- Trace [36 examples of Rust in DAG strings](rust-embedded.tsv) across 29 files. These are selected bodies, drivers, generators and fixtures.

**Start with the witness binaries.** The [plan](../../dag/gunbc/planning/piece/seed_witness_binaries_deleted.dag) has no prerequisite on interpreter retirement. Nine executables and a shared helper account for 8,655 lines outside tests and hooks. Start with the [inference witness](../../src/v1/stage0/src/bin/infer_semantics_witness.rs) and [parser witness](../../src/v1/stage0/src/bin/parse_witness.rs), together 3,647 lines. The [inference claim](../../src/v2/test/claim/infer_semantics_witness.dag#L6) and [both parser suites](../../dag/test/claim/parse.dag#L6-L11) invoke these binaries through [inference](../../dag/gunbc/instruments/infer_semantics_witness_transport.dag) and [parser](../../dag/gunbc/instruments/parse_witness_transport.dag) transports. Identify checks that already run independently, retire obsolete cases and preserve the remaining checks before changing the [release list](../../dag/gunbc/ci/ci_release_bins.dag#L10-L23).

## What changed

With all three snapshots counted the same way, retained Rust fell by **8,167 lines**. Generated Rust grew by 6,976 lines, leaving a net decrease of 1,191 lines across the repository.

| Snapshot | Files | Retained source | Tests and hooks | Retained total | Generated | All lines |
| --- | ---: | ---: | ---: | ---: | ---: | ---: |
| [Previous inventory](https://github.com/gunb-ai/gunbc/commit/6d9b92d1fb9472803246c66aa0133fc83e9693a8) | 360 | 87,828 | 71,412 | 159,240 | 278,360 | 437,600 |
| [Before #19153](https://github.com/gunb-ai/gunbc/commit/1ba7af03f2c3460845ac7190ec498540ac1dfb7c) | 370 | 81,176 | 73,929 | 155,105 | 285,402 | 440,507 |
| After #19153 | 367 | 79,364 | 71,709 | 151,073 | 285,336 | 436,409 |
| Change in #19153 | −3 | −1,812 | −2,220 | −4,032 | −66 | −4,098 |
| Change since previous inventory | +7 | −8,464 | +297 | −8,167 | +6,976 | −1,191 |

The previous report counted 159,199 retained lines. This table includes the 41 lines in [std_logic.rs](https://github.com/gunb-ai/gunbc/blob/028a3a0e5ecaebc1293856fbd14af8e955b455da/src/v1/stage0/src/std_logic.rs), a generated file the [seed retained at that revision](https://github.com/gunb-ai/gunbc/blob/028a3a0e5ecaebc1293856fbd14af8e955b455da/src/v2/compiler/self_host/seed_retention_frontier.dag#L115). Counting nested items and statements in the old snapshot assigns 988 more lines to tests and hooks. Both adjustments are applied before computing the changes.

## Which work retires the files?

Each retained file has one `ended_by` entry in the [seed list](../../src/v2/compiler/self_host/seed_retention_frontier.dag) or the [list outside stage0](../../dag/gunbc/stage0/hand_rust_outside_the_seed_crate.dag). The counts below group whole files by that entry. A retirement condition names the work that can end a file's use. It does not establish that the condition holds today.

| Retirement work | Files | Source | Tests | Hooks | Total |
| --- | ---: | ---: | ---: | ---: | ---: |
| [Interpreter, reflection and recorded fixtures](../../dag/gunbc/planning/piece/v1_interpreter_delete.dag) | 4 | 24,025 | 12,131 | 353 | 36,509 |
| [Native, test, run and serve routes](../../dag/gunbc/planning/piece/seed_host_routes_deleted.dag) | 28 | 16,817 | 12,743 | 61 | 29,621 |
| [CLI and target invocation](../../dag/gunbc/planning/piece/seed_host_rust_replaced.dag) | 2 | 13,103 | 14,007 | 132 | 27,242 |
| [Loader, indexes and caches](../../dag/gunbc/planning/piece/seed_loader_and_caches_deleted.dag) | 22 | 12,721 | 10,554 | 239 | 23,514 |
| [Cargo test subjects](../../dag/gunbc/planning/piece/seed_cargo_tests_end_with_their_subject.dag) | 69 | 0 | 19,594 | 0 | 19,594 |
| [Witness binaries and shared helper](../../dag/gunbc/planning/piece/seed_witness_binaries_deleted.dag) | 10 | 8,655 | 100 | 0 | 8,755 |
| [Emitter and regeneration](../../dag/gunbc/planning/piece/v1_emitter_delete.dag) | 9 | 3,391 | 1,157 | 0 | 4,548 |
| [Divergent compiler entry](../../dag/gunbc/planning/piece/seed_main_carries_no_hand_body.dag) | 1 | 273 | 194 | 0 | 467 |
| [Standalone controls and fixtures](../../dag/gunbc/planning/piece/v1_zero_hand_maintained_rust.dag) | 4 | 0 | 444 | 0 | 444 |
| [Build script](../../dag/gunbc/planning/piece/v1_products_v1_free.dag) | 1 | 379 | 0 | 0 | 379 |
| **Retained** | **150** | **79,364** | **70,924** | **785** | **151,073** |

## Where compiler work is concentrated

Five files account for **43,961 lines**, or **63%** of the compiler's 69,951 retained source lines. The source column includes comments and blank lines outside tests and hooks. The next column counts just the lines with Rust tokens.

| Compiler file | Source | With tokens | Tests and hooks | What to trace |
| --- | ---: | ---: | ---: | --- |
| [v1_interpreter.rs](../../src/v1/stage0/src/v1_interpreter.rs) | 22,911 | 17,627 | 11,780 | Native claim and serve paths, builtin dispatch, value conversion, memoization and host effects |
| [cli_run.rs](../../src/v1/stage0/src/cli_run.rs) | 9,205 | 6,508 | 10,506 | Entry resolution, claim execution, argument binding, references and wire conversion |
| [native_lane_runner.rs](../../src/v1/stage0/src/cli_run/native_lane_runner.rs) | 5,339 | 3,863 | 2,501 | Native builds, command output, self-host checks and process lifetime |
| [target_invocation_host.rs](../../src/v1/stage0/src/target_invocation_host.rs) | 3,898 | 3,107 | 3,633 | Producer selection, serving, claim outcomes and resource observations |
| [emitted_closure_compile_host.rs](../../src/v1/stage0/src/emitted_closure_compile_host.rs) | 2,608 | 1,669 | 2,885 | Cargo probes, failures, workspace isolation and build configuration |

In the native lane runner, review the [CLI emission checks](../../src/v1/stage0/src/cli_run/native_lane_runner.rs#L2389-L3159) and [ingest, population and reference controls](../../src/v1/stage0/src/cli_run/native_lane_runner.rs#L3160-L3972). These adjacent sections span 1,584 lines. The [native CLI still calls the checks](../../src/v1/stage0/src/cli_run/native_lane_runner.rs#L4236). Establish which independent claims catch the same bad output before deleting controls.

The former memory targets already call [generated policy](../../dag/gunbc/host/memory_policy.dag#L191-L330). See [envelope decisions](../../src/v1/stage0/src/target_invocation_host.rs#L3137-L3169), [binding](../../src/v1/stage0/src/memory_governor.rs#L514-L562) and [whole-corpus admission](../../src/v1/stage0/src/memory_governor.rs#L157-L196). Kernel reads and writes still have real effects. The [fixture runner](../../src/v1/stage0/src/cli_run/fixture_row_route.rs) has lost the diagnostic census. The [parser head comparison](../../src/v1/stage0/src/cli_run/census_heads.rs#L64) and [Class B exceptions](https://github.com/gunb-ai/gunbc/blob/028a3a0e5ecaebc1293856fbd14af8e955b455da/src/v1/stage0/src/cli_run/class_b_census.rs) served other purposes in that snapshot.

## What looks unused?

Running the compiler with `--force-warn dead-code` surfaced 31 locations in the default compiler build and two more in other release binaries. Of those 33, **eight** also triggered the lint when building their respective test targets. Of the eight, keep [the Unix listener's file handle](../../src/v1/stage0/src/cli_run/http_ingress_host.rs#L145). It holds the [socket lock](../../src/v1/stage0/src/cli_run/http_ingress_host.rs#L195-L251) for the lifetime of the listener. The [seven other sites](rust-unused.tsv) merit review. A warning can disappear in a test build because a test uses the item or because compilation conditions change. One straightforward candidate is the six-line [floor_verbose helper](../../src/v1/stage0/src/cli_run/claim_inputs.rs#L310-L315).

The work table also scans Rust identifiers, including public functions that the lint can miss. The two views overlap. Adding their totals would count some sites twice.

| Class | Lines | How to interpret it |
| --- | ---: | --- |
| P0 | 9 | Two functions lack another Rust identifier hit. The [wall-budget setter](../../src/v1/stage0/src/v1_interpreter.rs#L7736-L7738) has a [recorded missing caller](../../dag/gunbc/guarantee_stall/local_repo_wet_lane_per_row_wall_budget_unarmed_stall.dag#L10). |
| P1 | 431 | Seventeen connected groups have only test or feature references outside the group. The largest is six [declaration helpers](../../src/v1/stage0/src/coproduct_reflection.rs#L439-L705) totaling 128 lines. |
| P2 | 9,330 | Compare decisions and adapters with the linked DAG behavior. A related model can cover only part of a section. |
| P3 | 30,623 | Trace the consumer and check behavior that would disappear, including interpreter and witness behavior. |
| P4 | 38,971 | Establish which startup, process, storage and enforcement paths still own live effects. |
| P5 | 71,709 | Explicit tests, fixtures and feature instrumentation. Some of the instrumentation ships in CI binaries. |

## Generated Rust and embedded source

| Output | Files | Lines | Source of the count |
| --- | ---: | ---: | --- |
| Emitted mirrors | 201 | 282,122 | [Emitted population](../../src/v1/stage0/src/emitted_population.rs) excluding [main.rs](../../src/v1/stage0/src/main.rs), which diverges from standalone output |
| Generated projections | 9 | 2,619 | [Seed list](../../src/v2/compiler/self_host/seed_retention_frontier.dag) entries marked `WetActuatorGeneratedSource` |
| Generated partition roots | 7 | 595 | [Crate generator](../../src/v1/stage0_crates.dag) and the generated library headers |
| **Generated** | **217** | **285,336** | Includes generated test code |

The [goal for embedded Rust](../../dag/gunbc/planning/piece/embedded_rust_is_modeled.dag) also covers programs written in DAG strings. Examples include the [compiler test source](../../src/v1/compiler_tests_rust.dag) behind [9,140 Rust lines](../../src/v1/stage0/src/compiler_tests.rs), the [runtime source](../../src/v1/runtime_rust.dag) behind [3,138 lines](../../src/v1/stage0/src/v1_rt.rs), and [filesystem primitives](../../dag/extdeps/filesystem/rust_realization.dag) behind [491 lines](../../src/v1/stage0/src/gunbc_file_transport_generated.rs). Also check [native drivers](../../src/v1/05_emit_rust.dag#L19060), the [seed-linked harness](../../dag/gunbc/instruments/self_host_curated_seed_linked_harness.dag#L142) and [logic probes](../../dag/gunbc/instruments/self_host_logic_behavioral_transport.dag#L9). Only tracked `.rs` output contributes to the line counts. There is no reliable conversion from mixed strings, templates and fixture fragments to additional unique Rust lines.

## Counting and checks

- **Coverage.** Count physical lines in each case-insensitive `.rs` path in the merge tree, including a final unterminated line. Build output, registry dependencies and text in other file formats are outside this count. The [file table](rust-inventory.tsv) counts each file in two ways. The four columns from `retained_source` through `generated` sum to `lines`, as do token, comment and blank lines. Across retained source, 61,012 lines contain Rust tokens. Lines containing both code and comments count as code. Contents of multiline literals belong to the literal.
- **Tests.** Count dedicated test and fixture files, gated external modules and the union of syntax spans found with `syn` 2.0.117 for `#[test]` and positive test conditions, including nested statements, fields and methods. Record optional `test_hooks`, `interp_test_witness` and `text_lookup_work_counter` spans separately, with test-only spans taking precedence. Of the 150 retained files, 81 consist entirely of tests or hooks, 46 mix them with source and 23 contain neither. Release witness binaries count as source outside their own gated spans.
- **Build evidence.** Using Rust 1.93.0, a locked release build of `gunbc` and all-feature release checks of `v1-compiler` and `v1-compiler-tests` supplied Cargo and rustc dependency files on Linux ARM64. The [CI feature list](../../dag/gunbc/ci/ci_release_build.dag#L4) adds two files to the compiler's 268 Rust inputs. The build script is counted separately. The other 12 binaries add 14 files, and test targets add 76. The file table assigns each shared source to the first group that uses it and lists direct targets separately. The remaining six are the emitted file list, the [unlinked partition root](../../src/v1/stage0_emit_core/src/lib.rs) and four standalone fixtures or controls. A dependency establishes file inclusion. Feature gates, other platforms and runtime reachability still matter.
- **Work ranges.** Scan unique retained function and method names of at least seven characters absent from generated identifiers. Exclude trait callbacks and the legacy logic output. Repeatedly remove names referenced by ordinary source outside the candidate set, then group connected survivors. Check macros, strings, outside callers and implicit dispatch before deletion. P0 and P1 list exact syntax spans. P5 records each file's test and hook count. P2 through P4 use navigation ranges with those prior spans subtracted. Each retained line counts once.
