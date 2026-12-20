# Which Rust still needs to exist?

Snapshot of [1b7dfcf10e7](https://github.com/gunb-ai/gunbc/tree/1b7dfcf10e7784f78acc48c862f6ac5d68bbcf66) after #18400, #18401, #18403 and #18404. This is an investigation of the [existing retirement plan](../../dag/gunbc/planning/piece/seed_host_rust_replaced.dag). The [seed retention frontier](../../src/v2/compiler/self_host/seed_retention_frontier.dag) should own ongoing tracking. The two tables here are frozen observations, with no obligation to update them in every PR.

**Start by removing a reader whose last consumer has gone.** The whole-tree mock scan is the first candidate. Next, trace the old cost report backwards into the resolver. Do this before translating either calculation into DAG. For the first live migration, use a small decision with known callers and a discriminating failure, such as typed cache capacity.

- [File map](rust-retirement-files.tsv) covers all tracked Rust. Filter by `review` for proposed treatment, `frontier` for missing or stale rows and `DAG_relation` for the strength of the connection.
- [Function leads](rust-retirement-leads.tsv) gives definition lines, reference counts, other files to inspect and potential DAG implementations. All paths are relative to the repository root at this revision.

## Count the right thing

| Population | Files | Physical lines | What to do |
|---|---:|---:|---|
| Seed manifest except divergent main | 188 | 272,212 | Inspect the producer if the emitted bytes grow |
| Other generated markers including partition roots | 15 | 2,549 | Verify the producer separately |
| Divergent stage0 main | 1 | 1,707 | Compare retained bodies with the emitter |
| Handwritten shell and library modules | 61 | 131,264 | Investigate by consumer and decision |
| Cargo build script | 1 | 379 | Resolve before the executable exists |
| Standalone binaries | 13 | 9,465 | Identify release, instrument and external users |
| Tests, helpers, controls and fixtures | 77 | 24,752 | Preserve each obligation at the surviving entry |
| Total | 356 | 442,328 | |

The handwritten buckets total **165,860 lines**. Of the 131,264 shell lines, 41,110 fall in syntactically test-gated spans. That leaves **90,154 lines to investigate**, including comments and scaffolding. There is no evidence that all of this runs in production. The interpreter (24,981), CLI (16,120), invocation host (6,176) and native runner (5,557) account for 52,834 of those lines.

A generated banner does not settle authorship. [The layout registration](../../src/v2/compiler/self_host/stage0_crate_layout.dag) explicitly identifies main as divergent. Inspect `retained_host_kernel`, `test_route` and `run_test_remotely` against [CLI dispatch](../../dag/gunbc/cli_dispatch_surface.dag). Also inspect [runtime Rust templates](../../src/v1/runtime_rust.dag) when measuring human maintenance. Hand-authored Rust embedded in strings is outside this file count.

## First repair the denominator

A static join of the 105 literal paths in the seed retention roster against the 129 tracked stage0 paths outside the 188 ordinary manifest entries gives 102 matches, **27 missing and three stale**. The missing paths include shared codec, fixture handling, the resolved program store and 15 integration tests. The stale entries are `src/bin/claim_batch.rs`, `src/cli_run/fallback_arm_census.rs` and `src/cli_run/languages_census.rs`. These are crate-relative. Filter the map for the exact delta. This comparison includes generated files that the seed retains separately. It is independent of any particular invocation's compared closure.

Use [seed-rust-frontier-matches-the-live-files](../../dag/gunbc/planning/piece/seed_rust_frontier_matches_the_live_files.dag) to reconcile paths and exercise both an omitted live file and a stale registration. Keep the frontier's reason and dissolution fields. For paths without a reason, record the earliest reader, the dependency it cannot yet load, the declaration taking over, and the test that would catch its absence. A [growth justification](../../dag/gunbc/seed_growth_admission.dag) explains why a change entered the tree. It cannot establish that a consumer remains.

## Deletion investigations in order

Each lead needs a consumer check. The 40 candidates with no ordinary non-test identifier use or generated reference cover 1,675 function-span lines. Thirty have test references. Ten have no test references. Never add helper, test or file sizes to that figure as independent savings.

| Order | Root and evidence | Next decision and failure to preserve |
|---|---|---|
| 1 | [precompute_whole_tree_published_mock_keys](../../src/v1/stage0/src/cli_run.rs#L12664) spans 104 lines. Its remaining non-Rust hit is an older resolver inventory. The adjacent recursive type search is 16 lines. | Check public callers and the adjacent live resolution path. Remove the precompute root first and only helpers made unreachable by it. Prove a declared mock still resolves and an undeclared host operation still refuses. |
| 2 | [Exclusive-cost report](../../src/v1/stage0/src/cli_run.rs#L9824) names deleted consumers. The 217-line JSON renderer and 53-line partition entry have test references. The [timing wrapper](../../src/v1/stage0/src/cli_run/entry_resolve.rs#L1838) still runs. | Trace the receipt consumers and individual counters before removing instrumentation. Preserve current measurement, nested-span and failure classification wherever another reader survives. |
| 3 | [Cross-claim demand collection](../../src/v1/stage0/src/v1_interpreter.rs#L15800) has test references to the accumulator and row reader. [Its original rationale](../../dag/gunbc/floor/cross_claim_demand_census_seed_growth.dag) outlived changes to the floor. | Verify the last disclosure reader. Separate historic census bookkeeping from evaluator memoization. Preserve claim isolation and repeat-evaluation correctness. |
| 4 | [Witness verdict conversion](../../src/v1/stage0/src/cli_run.rs#L25209) and [two output functions](../../src/v1/stage0/src/cli_run.rs#L12115) have test references. The latter include code simplified in #18401. | Trace the shipped output path before any further formatting work. If the old path has gone, move the nonzero-exit and raised-location tests onto the surviving renderer and remove the duplicate. |
| 5 | [Rostered row join](../../src/v1/stage0/src/cli_run/rostered_row_join.rs#L3) explicitly records its missing caller. [#18295](https://github.com/gunb-ai/gunbc/pull/18295) already proposes removal. | Coordinate that PR. Preserve the separate live derivation and the recorded gap for misplaced or omitted rows. A DAG roster alone does not execute the check. |

Search package exports, generated dispatch, macros, pinned releases and downstream users before cutting a public API. A targeted text search of the sibling ctrl checkout at `a2f3ed48` found no mentions of the precompute, JSON renderer, verdict converter, roster join or demand accumulator names. That leaves external consumers unverified. The tests exercising the legacy routine may be the only record of a required behavior.

## Live decisions and the bootstrap question

A real bootstrap dependency has an order. Identify the first operation that needs the answer. Ask whether the previous seed can emit a small implementation or a data projection before that operation. A declaration loaded only after that operation creates a cycle. Separately, the need to perform an effect says little about where its admission decision belongs.

| Consumer | Existing DAG evidence | What must survive | Exit test |
|---|---|---|---|
| Typed module cache during resolution | [typed_module_cache_entry_cap](../../dag/gunbc/typed_module_cache_capacity.dag) and override rule | A cap before the corpus resolves. Use a pre-emitted leaf or constants, avoid pulling in the whole budget graph. | Zero, malformed and positive overrides, clamps, external executor, declared-only budget and unreadable budget |
| Compilation and memory guard | [Demand admission](../../dag/gunbc/whole_corpus_compile_admission.dag), [binding](../../dag/gunbc/host/memory_cgroup_binding.dag), [stall](../../dag/gunbc/host/memory_stall_refusal.dag), [already shared predicates](../../dag/gunbc/host/memory_policy.dag) | Kernel reads, process placement and limit writes. Preserve unsigned arithmetic and saturation. | Wrong repository, wrong root, missing row, equality at limit, unavailable counters and already bounded process |
| Test invocation | [Batch, mode, root, freshness and verdict rules](../../dag/gunbc/target_invocation.dag) | Filesystem and registry observations and producer launch. Pure policy can be prepared before dispatch. | Conflicting flags, blank values, foreign binary, duplicate and unmatched claims, explicit failure dominance |
| Fixture and native lanes | [Fixture model](../../dag/gunbc/instruments/multi_module_compile_fixture.dag), [native_route_admission](../../src/v2/workflow/v2_native_route.dag) | Actual compiler invocation and artifact observation. A decoder is distinct from the comparison it feeds. | Missing output must refuse, wrong output must fail. Compare cold, warm and invalidated products. |
| Acquisition and regeneration | [Layout](../../dag/gunbc/source_layout.dag), [providers](../../dag/std/generated_provider.dag), [heal](../../dag/gunbc/heal_check.dag) | Discovery precedes resolution. A previous compiler builds its successor. Keep independent input and output trees. | Missing provider, duplicate root, stale output, omitted output and regeneration to a fixed point |
| Interpreter | [Kernel model](../../dag/gunbc/interpreter_kernel_model.dag), [replacement survey](../../dag/gunbc/interpreter_replacement_cut.dag), [evaluator](../../src/v2/compiler/eval.dag) | Execution until each surviving consumer has a usable successor. Keep effect permission, fixture isolation, process cleanup and error propagation. | Run the same consumer with the legacy path unavailable. Include effect denial, replay mismatch and budget exhaustion. |

The interpreter has 122 source lines introducing named dispatch arms (70 free calls, 38 methods, eight bridges, four grounding arms and two native intercepts). This measures dispatch spellings. Runtime reachability requires a separate check. Trace one pure family such as list operations through the generated dispatcher and both evaluator paths. The kernel model calls the interpreter hybrid and singles out recorded fixtures and closure identity. The survey leaves the CLI undecided. Recheck its recorded-fixture and auth witnesses before treating any cut on a measured branch as current coverage.

The 13 binaries are a separate consumer problem. Twelve stems occur in the release-bin module. A transport declaration that starts a Rust executable is evidence of a dependency. Start with the parse and inference witnesses, then the recorded-fixture witness. Require equivalent adverse cases through the successor and remove the invocation, Cargo target, distribution entry and implementation together. Check the private corpus consumer separately for `joint_claim_join`.

## How to accept the next PR

1. Name one consumer, its current Rust decision, the candidate DAG declaration and its earliest available stage. If no consumer remains, prefer deletion. If a DAG rule exists, prove that the live path invokes it. If it only documents the behavior, identify the missing implementation.
2. Show a control that fails when the behavior is broken at the surviving entry. Observe the replacement before removing a safety-critical fallback. For noncritical retired functionality, follow the [root-first migration procedure](replacement-migration-doctrine.md).
3. Report hand implementation, tests, generated Rust and templates separately. Include the number of decisions removed, closure changes and measured build or run costs where material. In #18407 the hand delta was −239 and the generated delta +643, or +404 Rust overall. Review its dependency and build cost before treating that trade as a win. #18399 removes two net lines and needs performance evidence on its own merits.
4. Close only when the old reader, policy, registration and now-private helpers are gone, the replacement control still discriminates, and the applicable frontier row is reconciled. Keep evidence repairs such as #18376 and #18402 separate from the deletion total.

## Reading and reproducing the snapshot

Use `git ls-files '*.rs'` at the revision above. Count physical lines including comments and blanks. Read the paths in `src/v1/stage0/src/emitted_population.rs` relative to its crate, separate main, then inspect generation markers in the first 400 bytes of remaining files. Marker-based classification is descriptive, without a regeneration guarantee. Compare the retained paths with literal `path` and `crate_relative_path` fields in the two frontier lists. The three absent entries in the TSV contribute zero lines. For the other files, classify test trees, fixtures, modules gated by their parents, bin targets and build script before counting the shell.

For the shell estimate, parse with tree-sitter 0.27.0 and tree-sitter-rust 0.24.2. Count the line union of items explicitly gated by `#[cfg(test)]` or `#[test]` from the first attribute through the item end. Count all lines of test files. Complex conditional compilation, macros and preceding comments limit precision.

The function scan considers 2,423 free functions and methods outside those spans in the 61 shell files. Skip nested functions inside bodies. For names of at least seven characters, collect identifier uses outside their definitions in hand Rust and divergent main, separating test uses and excluding comments and string literals. Scan generated files and other tracked text for whole tokens. The non-Rust column lists up to four paths with an overflow count. Record candidates of at least 20 lines with zero non-test uses and no generated hit. Also include same-name DAG functions (including a stripped `_mirror` suffix) from modules mentioned anywhere in the Rust file. Forty such leads overlap the 40 deletion candidates by one. This is a lexical cross-reference. Common names, trait dispatch, function pointers, generated strings, macros and dynamically selected routes require manual verification.

In the file table, `model` points to a relevant rule or data definition, `partial` to a related or shared subset, `producer` to emitted provenance, and `transport`, `record`, `plan` and `evidence` to weaker relationships. `unknown` leaves the question open. Review classes express the first question to ask about a file. They do not grant blanket retirement or permanent bootstrap status.
