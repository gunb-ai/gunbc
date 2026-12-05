# Whole-tree resolver callers

A selected claim already acquires its selection, discovery closure, entry closure and generated providers by demand. The same resolver now serves the fixed policies and named base standings. Source populations still have owners of their own. [Claim measurements](../measurements/claim_demand_resolution/README.md) · [Demand graph design](../../dag/gunbc/plans/demand_graph_minimization.dag)

## Entry-scoped operations

| Caller | What it acquires |
| --- | --- |
| Checker dependency, reach event, the two hygiene projections, docs projection, generated artifacts and the floor comparison window | Successful graphs and source indices are shared for the same entry and ordered roots on one thread. Each caller still evaluates its own arguments. The required lane records judged sources. |
| Named base standings | A Rust API caller supplies the requested modules. Each one resolves once. Entries share source and parse snapshots within the operation. The subject digest uses the initial authored closure, even when inference brings in providers. |
| Gate entries, virtual sources, four Cargo witness binaries and reference emission | Supplied snapshots take precedence for their named modules. Acquisition follows imports, references and ancestor providers. The reference emitter starts with all sources under the seed root and closes over their dependencies. Its package reader resolves the declared partition authority. Fixtures retain the virtual entry bytes and their generated-provider rounds. |
| Namespace environment and kernel evaluation | The live environment caches its resolved path set. A historical evaluation uses the materialized revision's roots and bytes. |
| Native parse-compiler sidecar | Tokenize, parse and schema contribute their deduplicated declared-import paths in order, with their bytes and corresponding emitted Rust. The key also includes the runtime crate and rustc identity. |
| Dependency-resolution facts | Named imports use primary-precedence keyed membership. Reference rows still use the existing module and declarer inventory. An unimported bare name contributes an edge when exactly one ancestor-chain module declares it. |

The unused Rust functions `install_output_policy`, `install_output_policy_in`, `install_group_syntax`, `project_witness_cost_receipt`, `load_sources_for_entry` and its internal pool-policy wrapper were removed. The DAG witness-row projection still has callers. The API audit found no uses of the retired Rust functions in this tree or in the ten other accessible organization repositories' default branches. External clients and other branches were outside that search.

The candidate call-edge census lost both public producers in [#16280](https://github.com/gunb-ai/gunbc/pull/16280). Its private directory traversal, tokenizer and resolver were removed. The public Rust result types remain available.

The authored heal check now judges the results of reference emission. Its predecessor’s scoped worktree, affected-set bound, selection, reverse relation and names-only roster were retired in #17405. The unused V1 attribution pool and the Rust adapters for unified and name-status diffs were removed with their last consumers. The freeze check still reads the comparison window. Its test checks the baseline projection, and the DAG authority also supplies the unified and name-status projections. [Stage0 regeneration](../runbooks/stage0-regeneration.md) · [Heal migration](https://github.com/gunb-ai/gunbc/pull/17405)

## Whole populations

| Remaining caller family | Why it enumerates |
| --- | --- |
| Primary-root emission, explicit directories, parse/layout/compile-clean sweeps and required bare-reference admission | The selected directory or population supplies the denominator. Primary-root closure also follows references to providers. Explicit-entry emission uses demand acquisition. |
| Nominal floor subjects, prepared repository closure, typed graph byte attribution and witness/union emission | The receipt measures the specified prepared subject, including its omissions, coverage and deterministic source ordering. |
| Reference forms and strict bare-name facts | The existing inventory supplies qualified module prefixes and candidate declarers. The bare-name rule counts only declarers on the importer’s ancestor chain. Off-chain homonyms leave its answer unchanged. |
| Historical revision inventories | Revision admission checks for duplicate modules across the selected roots, including duplicate declarations outside the requested closure. |
| Custom roots, build manifests, runtime inputs, artifact directories and raw Git trees | Root layouts or the requested inventory require enumeration. Ordered roots and the selected revision determine the result. |
| Resolver, parser, cache and fixture controls | The full resolver and the independent declared-import oracle provide comparisons. Scratch overlays for the old fixture path are test-only. Cache peeks and counters record existing state. |

## Source inventory

The tab-separated inventory records 823 syntax sites for 159 symbols in 58 files in this PR, based on [#17408](https://github.com/gunb-ai/gunbc/pull/17408). The scan covered all 332 tracked Rust files. Of 568 call expressions, including calls inside macros, 284 appear in ordinary builds. Definitions, imports, re-exports and other references have separate rows. Columns identify the file, one-based line and byte column, enclosing caller, build context and disposition. The four ordinary Cargo witness binaries are included. [Complete caller inventory](whole-tree-resolver-sites.tsv)

To list the ordinary-build calls that still enumerate a population or use an independent oracle, run

```sh
awk -F '\t' '$7 == "normal" && ($6 == "call" || $6 == "macro-call") && $9 ~ /population|oracle/' \
  docs/plans/whole-tree-resolver-sites.tsv
```
