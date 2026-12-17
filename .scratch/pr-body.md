## stage0-partition-owner-has-one-relation

Piece: `dag/gunbc/planning/piece/stage0_partition_owner_has_one_relation.dag` (plan piece id: stage0-partition-owner-has-one-relation).
Intention: `gunbc.plans.interpreter_back_doors`. Ad hoc piece under keen-otter-775, node://adhoc-8f245692-671.
Solo branch off main (fb62849ba28); no PR-1 dependency for this piece.

### One relation

`stage0_partition_module_owner_package_name(module_basename, rows)` in `dag/gunbc/stage0/stage0_emitted_edge_admission.dag` (module `gunbc.stage0.stage0_emitted_edge_admission`) is now the ONLY decider of which package owns a stage0 partition module. Defined once over the fields it actually reads - package name, a CLOSED ENUM kind, module basenames - via `Stage0PartitionOwnerRow {package_name, kind, modules}` and `Stage0PartitionKind {PartitionModuleBearingFoundation, PartitionModuleBearingLayeredCore, PartitionEmitCore, PartitionFacade}`. The module-bearing decision lives INSIDE the relation (`stage0_partition_kind_is_module_bearing`, exhaustive match; a new kind without an arm fails exhaustiveness). It answers `Stage0PartitionModuleOwner` = Owned | Missing | Ambiguous (a module claimed by several module-bearing packages can no longer silently resolve to the first row).

Per-site projections (shape (1), approved): `stage0_generated_partition_row(s)_to_owner_input(s)` projects `GeneratedPartitionCrateRow`; `stage0_v2_partition_row_to_owner_input` projects the v2 authority row `Stage0PartitionCrateRow` (kind mapped Stage0FoundationCrate/Stage0LayeredCoreCrate/Stage0EmitCoreCrate -> the closed enum; exhaustiveness forces the arm).

### Deciders deleted / rerouted

INSPECTED: `git grep` over the whole repo for the decider names, `partition_rows`, `generated_partition_crate_rows`, `GeneratedPartitionCrateRow`, `Stage0PartitionCrateRow`, `module_owner`, `owner_package`, `partition_packages`, `is_partition_owned`, `module_is_in_partition`, `stage0_partition_row_is_module_bearing_package`, plus full source reading of every hit's function; the v1 emit checker (`src/v1/05_emit_rust.dag`) found by following `pub mod <m> { pub use <p>::<m>::* }` emission sites.

Deleted:
- `partition_module_owner_packages_over` (dag, fold-collecting duplicate): gone; consumer `stage0_emitted_edge_partition_packages` now projects generated rows into the relation.
- `stage0_lookup_module_owner_package_name` (src/v1/stage0_crates.dag, fold-first): gone; its sole consumer (the executable host-shell reexport fold) matches the relation directly. `Stage0ModuleOwnerLookup` gone.
- `lib_rs_module_is_partition_owned` (src/v1/05_emit_rust.dag, bool clone): gone; `emit_lib_rs_from_paths` filters through the relation.
- `stage0_partition_owner_packages` (src/v2, fold-collecting duplicate): gone.

Rerouted through the relation (single projection at their own sites, no adapter):
- `stage0_emitted_module_owner` (dag host-shell fallback)
- `stage0_emitted_edge_partition_ambiguous` (new: edge admission refuses `Stage0EmittedEdgesPartitionAmbiguous` when the relation says Ambiguous; checked BEFORE coverage/refusal, so a partition-integrity violation outranks a coverage gap)
- `stage0_resolve_executable_module_owner` (v2: was fold-first with a two-claimant refusal built from a duplicate fold-collecting pass; now one relation call drives both the owner path and the two-claimant refusal list)
- `stage0_module_is_partition_owned` (v2 host-shell declared-modules gate)

Not owner deciders (kept): `stage0_partition_row_is_module_bearing_package` (kind predicate for closure rules; different question), `stage0_partition_owned_module_basenames` (which modules the partition owns - the declared-module authority for the executable host shell; not who owns a module), `stage0_lookup_package_crate_dir` (package -> crate dir), `stage0_generated_partition_crate_rows` (emits the generated table from the v2 authority rows).

No second owner decider remains on this head. Reintroducing a fold-first decider flips the witness's ambiguity claim (red control below).

### Witness (executed, no existence checks)

`test.claim.stage0_partition_owner_relation_witness` (dag/test/claim/stage0_partition_owner_relation_witness.dag): 12 Bool claims that EXECUTE the lookup - unique owner; missing; AMBIGUOUS (two module-bearing packages; fails if a fold-first decider is reintroduced, the first would silently own it); non-bearing kinds own nothing; production pin (generated_partition_crate_rows: v1_rt -> v1-stage0-runtime, std_types -> v1-stage0-std-core, v1_compiler_infer -> v1-stage0-v1-infer); edge admission refuses the two-claimant table; admits a singly-owned table; owner-path == relation parity; host-shell fallback; shell reexports embed the relation's owner; shell reexports refuse the ambiguous table; boundary refusal message names module and both packages.

### Red/green control (executed --local per ruling msg_44ec92b6, binary from this checkout)

- Command (all legs): `gunbc test --local --source-root dag --source-root src/v1 --source-root src/v2 //test/claim/stage0_partition_owner_relation_witness:all` with GITHUB_SHA set to the leg's checkout commit, run through heavy-fifo.sh with the binary built from THIS checkout (private target dir). The witness imports v1.compiler.stage0_crates, so the corpus spans all three roots (the default pair dag+src/v2 cannot resolve it; the default-route refusal is kept as a diagnostic receipt). Verdict lines show per-claim HELD / did-not-hold with counts; rc is never used as green (per ruling).
- green_at: PR head (exact sha + binary sha256 in receipts comment). Expectation: 12 held, 0 did-not-hold, 0 unobserved.
- red leg 1 (on_main): same command at origin/main (fb62849ba28, detached checkout) - the route answers OperandSelectedNothing for every operand: the witness module does not exist on main, so the behaviour is unwitnessed there. Verdict line in receipts.
- red leg 2 (probe): one commit off head, probe/spor-12170126 (7b5c5d09aa9), which reintroduces fold-first inside the relation (multi-claimant resolves to the first package as Owned instead of Ambiguous - exactly the second-decider behaviour class this piece deletes). Same command; the ambiguity, edge-refusal, shell-refusal and boundary-message claims flip to not-hold while owner/missing/pin claims stay held: the control discriminates the behaviour, not mere existence. probe_ref: red-control/nullary-inhabitants-is-compiler-generated-spor-12170126 (pushed at that commit).
- serve_binary: not applicable (controls are --local, own binary; sha256 prefix in receipts).

### Run-time change

Before: ambiguous module ownership resolved to the first matching row in several paths (fold-first), silently emitting reexports/lib.rs against the wrong package; only the v2 assembly fold noticed two claimants, and its message came from a duplicate pass. After: one relation answers Owned/Missing/Ambiguous; ambiguity refuses at the three boundaries (edge admission, host-shell reexport emission, executable assembly owner resolution) with the claiming packages named.

### Notes

- Dropped capability: the fold-first "first package wins" behaviour is dropped deliberately (it is the bug class this piece removes); none of the deleted fns is reachable by name from any other module after this PR.
- Generated artifacts: src/v1 changed, so heal_repair regenerates the stage0 mirrors; they are committed as generated (never hand-edited), the binary was rebuilt from the regenerated tree, and heal was rerun to FixedPoint. heal_repair spawns the tree's own target/release/gunbc; in this private-target-dir worktree that path was a symlink to the checkout-built binary.
- One remote `gunbc remote test/compile` dispatch hung at ssh exec with no receipt (named to manager with times); never used as evidence.
- One remote `gunbc remote test` dispatch hung with no receipt (named in receipts); treated UNOBSERVED.
- No `//` comments added (parser ban); content lives here instead.
- Clippy: not claimed (CI does not run clippy). No .rs line was written or hand-edited in this PR: the hand diff is 5 .dag files, and the only .rs movement, if any, is heal_repair's regenerated stage0 mirrors (generated, never hand-edited). No lint can sit on a line authored here.
