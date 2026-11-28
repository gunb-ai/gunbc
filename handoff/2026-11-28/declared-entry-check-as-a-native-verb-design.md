# The declared-entry check as a verb of the native CLI — design before code

Written for clever-raven-401's decision (A) on #17210: hold the step, and make the check a verb of the
emitted CLI. This note exists before any code, because the change touches the v2 route's surface. It is the
design gate, not an implementation report; nothing here is built.

## 1. The defect, stated as the rule it breaks

`gunbc.design_document::ci_contract_blocks` (DESIGN.md:847) says:

> A new verdict joins the gate as a row judged by a binary built from the seed's emission, never as a lane
> handing the corpus to the v1 interpreter.

`#17210`'s step violates it. It runs

```
'target/release/gunbc' 'run' '--source-root' 'dag' '--source-root' 'src/v2' '--entry' \
  'dag/gunbc/instruments/declared_entry_call_shape.dag' ...
```

and `target/release/gunbc` is made by the job's own `Build the compiler` step with
`cargo build --release -p v1-compiler` (`.github/workflows/witnesses.yml:603`). That is the seed interpreting
the corpus, on the required path, producing a verdict that turns a PR red.

The compliant shape is already in the same job, two screens later:

```
${{ steps.fast_lane.outputs.skip == 'true' && './gunbc-fast-lane-native-cli'
    || format('{0}/v2-native-cli-gen-one', runner.temp) }} check-layout --source-root dag --source-root src/v2
```
(`:745`, and `:751` for `check-references`). Verdicts there are answered by the binary built from the seed's
emission, on both lanes, and the compiler identity rides in the receipt.

## 2. What that CLI is, so the verb is proposed to the right thing

From `src/v2/cli/compile_cli.dag`'s own header: it is "the compiler's own front door, written in the
compiler's own language". `gunbc` (the seed) is `RetainedHostCliKernel`, a clap surface into hand-authored host
Rust, and "a self-emitted compiler does not contain that module", so the seed's verbs are unreachable from a v2
binary **by construction, not by omission**. The emitter admits exactly one `compiler_pipeline_entry` per
closure, and this module's import closure deliberately does not reach `v2.compiler.compile` — which is what
keeps the two entries out of one closure. Any verb added here must preserve that: an import that reaches the
compile entry is refused by name at emission.

## 3. How a fourth verb squares with "THE VERB SET IS CLOSED AND STARTS AT ONE"

This is the question the manager asked, so it is answered first and literally. The rule is the closed-set
comment in `v2.cli.compile_cli`, sitting between `data compiler_pipeline_entry` and `type CliEmitTarget`
(cited by the declarations it stands between, not by line):

> THE VERB SET IS CLOSED AND STARTS AT ONE. `emit` is the verb the self-host frontier needs and the only one
> whose realization exists today; a second verb is an arm here, which is a refusal that stops compiling if a
> consumer forgets it. Opening this with a catch-all would make an unknown verb indistinguishable from an
> unimplemented one.

What it forbids is an **open** verb set: no catch-all arm, so a verb that a consumer asks for and the door does
not implement is a compile-time refusal (exhaustive `match`) rather than a runtime "unknown verb" or — worse — a
silent pass. What "starts at one" describes is the state of the *compile-pipeline family* when the file was
written: `emit` was the only verb whose realization existed. It is not a cap.

The file's own history is the precedent. Three verbs are admitted under exactly that discipline, and each
lives where its subject lives: one arm of `v2.cli.compile_cli::cli_roots_verbs`
(`CliRootsDifferential`, `CliRootsCheckLayout`, `CliRootsCheckReferences`, `CliRootsParsePopulation`), one
spelling row (spellings owned by `v2.cli.population_verb_names`, so this door is not the spelling authority),
one per-verb usage string (`cli_roots_verb_usage`), and the work in a leaf — check-layout and parse-population
in `v2.cli.population_verbs` (`check_layout`, `parse_population`), check-references in its own module
`v2.cli.reference_check::check_references`, and the differential in `v2.cli.if_arm_reader_differential`, whose
comment in this door reads "Named for exactly what it measures so it does not read as the general census" and
which is deleted with its module. Meanwhile "this module owns only the argv that selects one and the status it
maps to". Adding a verb is the **practice the rule governs**; the rule's force is that each addition must be
visible to the compiler as an arm, not that the set stays small.

The header also names the test a candidate verb must pass to belong here at all:

> Compiling reads the closure an entry requests and nothing else; a job whose subject is the whole population
> … is an explicit enumeration of the layout and never a side effect of compiling an entry. They take source
> roots and no entry, they acquire no closure …

**`check-entries` passes that test in the same way `check-layout` does.** Its subject is an explicit list of
files (the changed `.dag` set plus the reverse importers, enumerated by the step from the event's own base), it
takes source roots, and it acquires no entry closure: for each named file it reads the module header, finds the
declaration a route attributes, and compares labels. It never asks "what does this entry pull in". Were the
check ever to need a closure — to resolve a whole entry graph, as the serving route does — it would belong to
the other family and this note would be wrong; that is the falsifiable claim in it, and the instrument's import
policy makes it checkable (next section).

## 4. One implementation, not two (`gunbc.design_argument::single_authority`)

The judgement stays where it already lives. `gunbc.instruments.declared_entry_call_shape` owns the module-path
rule, the import reader, the candidate filter (`must not resolve` / declared-control skips, both counted), the
scope-shape judgements and the label matcher. The verb imports those and adds argv and a status mapping — the
population verbs' own division of labour, quoted above. The CLI does not get its own copy of a rule; that is
the whole test.

Legality of the import is not assumed: the instrument is pinned by claim
(`the_instrument_names_only_std_and_the_filesystem`) to `std` + `extdeps.filesystem.filesystem_io` and nothing
else, and none of those reach `v2.compiler.compile`. If a future edit makes the instrument reach the compile
entry, the emitter refuses the closure by name -- it admits exactly one `compiler_pipeline_entry` per
closure, `v1.compiler.emit_rust::compiler_pipeline_entry_decl` answers `none` for both zero and two, and
`compiler_pipeline_entry_is_ambiguous` refuses the emission — the guard is the compiler, not a review
habit. The matcher's one declared divergence (the label rule carried as text, with its four tie-claims against
`src/v1/stage0/src/v1_compiler_infer.rs`) is unaffected: the verb reuses the same instrument, so it cannot
create a second copy of that rule.

## 5. What the step becomes, and the hole that closes with it

The step asks for the CLI the way `:745`/`:751` do — the restored fast-lane copy when the lane was reused, the
freshly built `v2-native-cli-gen-one` otherwise — and calls the verb:

```
<the job's native CLI> check-entries --source-root dag --source-root src/v2 --files-from <path>
```

Three consequences, each a fact about the emitted document rather than a hope:

1. **DESIGN:847 satisfied on both lanes**, because the same binary answers on both, and it is built from the
   seed's emission.
2. **The reused lane stops being a blind spot, without a new cache file.** `#17210`'s deferral arm keyed on
   `steps.fast_lane.outputs.skip == 'true'` — a *proxy* for "I have no tool". The proxy is wrong in both
   directions: a reused lane may hold a CLI that has the verb, and a full run may lack it. The arm therefore
   keys on the fact: **the CLI in hand does not implement `check-entries`**. On a reused run whose unit
   predates the verb, the restored binary answers "unknown verb" (this repo has a named recurring failure for
   reading a verb a host does not have:
   `a_stale_serving_host_re_reads_a_verb_it_does_not_know_as_another_operations_operand`), and the step turns
   that into the same typed, counted deferral it prints today (notice + `judged=0 reason=…` tally, exit 0),
   naming the verb and the row. It self-heals when the cache turns over, with no new file in the unit. That is
   why `remote-build-fast-lane-seed-cli` folds into this row rather than standing beside it: its first slice was
   "publish a fourth file, a run-capable CLI, in the unit", and what the unit needs instead is simply a
   **newer generation of the file it already restores**. One row, one carrier, one red control.
3. **The judgement is cheaper to trust.** A reused run's verdict is the ancestor-generation native compiler's,
   which is already what `check-layout` and `check-references` do there, with the compiler identity carried in
   the receipt ("the whole-tree checks run with the native CLI main built at that commit (REUSED, not fresh)",
   the job's own words). No new trust is introduced; the check joins a practice, and its receipts name the
   identity that judged.

## 6. What this advances, and what it does not claim

`gunbc.rung_drop::v1_required_lanes_withdrawn`'s restoration trigger is the native compiler judging the
population that the withdrawn floor lane used to judge. Putting this verdict on the native route moves in that
direction and **does not meet that trigger** — the drop's population is the floor lane's claim set, not this
check. The row will say so in its boundary field rather than letting a future reader read "a new native verb" as
a rung advanced.

## 7. Witnesses, red controls, and the executed-script rule

What must be executed, not asserted:

- **`walk_cli_door`** (the built CLI's own walker, which "executes the built CLI with accepting,
  parse-refusal, missing-root and unreadable-source controls, in the `gunbc test //gunbc/instruments:v2-native-cli`
  step of the required `witnesses` job") gains the fourth verb's accepting control and its refusals: unknown
  option, file list naming a file that is not in the tree, unreadable file, and a candidate whose declaration is
  missing — the same arm pairs the instrument's claims already use, executed against the built binary.
- **The executed-step harness** (`run_step_arms.py`, built for #17210 and worth keeping whatever shape that PR
  takes) runs the *step body* under bash over throwaway repositories. It is the reason #17210's unbound-variable
  defect was found at all: six scenarios, and a red control that runs the reviewer's own head and reproduces
  `unbound variable` exit 1 while the fixed body defers with its tally. Its rule generalises and is recorded in
  §16 of the design note: **an arm nobody executed is not real**, and a claim that reads a script as text cannot
  see a shell binding order. It gains one scenario here: a reused lane whose CLI *has* the verb answers with the
  verdict, and the deferral tally is absent from that run.
- **The closed-set claims** (the family that holds the verb roster, its spellings and its usage strings) gain
  the new arm; the exhaustive match is itself the compile-time witness if a spelling is forgotten, and a claim
  refuses a roster row without a usage row.

## 8. Cost, which is why the operator's budget question stays paused

The budget figure quoted for #17210 (~3.5 min per PR at typical scope, the step's own measured line-count and
instrument runs) was taken against the seed binary. A native verb changes the carrier, so the cost is
re-measured on the new one before any budget number is put to the operator again: per PR, cold and warm, with
the fast lane reused and not, and with the engine's own `[pre-entry] process_cpu … max_rss_kib=` line as the
residency bound (the authority crisp-pike-295 established). Nothing in this note raises a CI time or memory
budget, and `gunbc.design_ruling::ci_job_budgets_closed_to_growth` stays untouched; if the re-measurement shows
the required job needs more than it has, that is the operator's question, asked on its own terms.

## 9. The row this becomes

One row, replacing both `remote-build-fast-lane-seed-cli` and the fast-lane half of the check's row, under
`gunbc.plans.remote_build_bandwidth`:

- **id** `declared-entry-check-as-a-native-verb`
- **carriers** `src/v2/cli/compile_cli.dag` (the arm, the spelling, the usage) and
  `dag/gunbc/witness/declared_entry_call_shape_step.dag` (the step asks the job's own native CLI)
- **first_slice** the verb: one arm in `cli_roots_verbs`, one spelling and usage row, the realization in
  `v2.cli` importing the instrument's own judgements, `walk_cli_door` extended, and the step pointed at the
  job's native CLI on both lanes.
- **red_control** a reused fast-lane run whose diff carries a planted call-shape break answers with the check's
  verdict and identity rather than the deferral tally; and the negative half — the deferral arm keys on the CLI
  refusing the verb, so a unit predating it still cannot produce a fabricated green.
- **out_of_scope** any CI budget raise (`ci_job_budgets_closed_to_growth`); the read set's coverage rules;
  meeting `v1_required_lanes_withdrawn`'s trigger; a second judgement module.

## 10. As built — the four deltas from this note, and why

Built on `session/loyal-badger-240-entries-check-verb`. Each delta is a place where the code, after writing,
said something the sketch above did not.

1. **§5's invocation carries no source roots.** The sketch wrote `check-entries --source-root dag --source-root
   src/v2 --files-from <path>`. The built arm carries the four scope FILES argv named and no roots: the verb
   walks nothing, so `v2_cli_plan_source_roots` answers `Empty` for it and the door refuses a `--source-root`
   handed to it as usage. A roots list that means "none" would be a second representation of "the caller named
   nothing", which the instrument already decides once. Executed control:
   `walk_entries_controls`'s `NativeEntriesSourceRootNotRefusedAsUsage` (the built CLI must answer exit 2).
2. **The option spellings live where the door can be checked against them.** `--files-from`,
   `--candidates-from`, `--expect-refusal` and `--stems` are declared in `v2.cli.parse_verdict_invocation` — the
   module that exists so the emitter and the parser of these tokens cannot drift — and both the step and the
   claims import them rather than spelling them. `--expect-refusal` is the instrument's control-naming list, so
   a fixture that declares a refusal is judged when named and skipped when not, exactly as the instrument's own
   entries do.
3. **The deferral keys on a scopeless probe read as an exit code, not on `--help`.** The step runs the verb with
   NO options and reads only its status: exit 2 (the door's usage refusal) means the carrier lacks the verb and
   the step defers with its notice and `judged=0 reason=native_cli_lacks_check_entries deferred=…` tally and
   exit 0; exit 1 (the instrument's own "the step passed no changed .dag paths") means the verb IS there and the
   real check runs; anything above 2 is a carrier that is broken rather than reused, and is refused. `--help` is
   not used because its text is the door's own wording, and a step that parsed it would fork the door's usage
   message; the probe carries no scope file so a PR's content cannot decide whether the check ran.
4. **The carrier is passed, not held.** `compiler_gate_fast_lane_check_bound_steps` passes the job's own
   `native_cli_bin()` — the same expression the two whole-tree walks run (`check-layout`, `check-references`) —
   and the step module takes one `bin` parameter, so it names no binary and imports no `gunbc.*` hub. This is
   the fix for the second wrong carrier: the step had begun to name `target/release/gunbc`, a binary the reused
   run never builds, which reddens the required job on the majority of the population this check judges
   (review 99644's reused-fast-lane class). Both carriers are now one authority, and the claims refuse a step
   that writes a path of its own.

Two additions the note's §7 anticipated and delivered: the stems pass is the SAME verb with `--stems` and no
`--candidates-from` (a scan and a verdict differ by which options were named, not by a second entry function),
and the judgement module is `v2.cli.entries_check`, which imports the instrument and nothing else — the door
arm stays argv and status, so `check-entries` acquires no closure of its own. **Falsifier kept:** if
`check-entries` ever acquires a closure, the row dies; the claim that pins the leaf's imports to two modules is
where that turns red.
