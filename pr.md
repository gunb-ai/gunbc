Adds one cause-neutral `gunbc.integration_concern` row:
`gunbc.integration_concern::a_cross_module_fixture_record_type_in_a_formal_annotation_grounds_nothing`.

**What it records.** While looking for a discriminating leg for `gunbc.recurring_failure_mode::application_result_type_not_derived_in_v2_infer` (PR #18539), every two-module specimen was refused at prepare as a whole module, with `cause=infer_grounding_not_derived` at the `TypeNode` of a formal annotation naming a record that lives in another module. The same record declared in the annotating module resolves. The row states the observation, names no cause, and leaves `standing: RequirementUnestablished`.

**Why not a defect report.** The import cutover (#18428/#18431, and #18562's native enforcement of "no new authored imports") may make this refusal the intended direction rather than a gap. That alternative reading is in the row's `question`, and the row is explicitly `SuspectedCapabilityGap` so the owning lane can close it as `Distinct` if so.

**Witnesses.** Parses + required lane: `parses` is *not* asserted here — the native route does not compile at current main (`3d0ce4f54a3`: main's own `witnesses` run 51127581338, job `v2-bootstrap` 157889362749, `V2-NATIVE REFUSAL cause=EmissionRefused stage=emit … 65 hard diagnostic(s)`), so no claim or single-entry compile leg is run against this head. Nothing in this PR is presented as executed. The row's two sightings carry their own evidence: `CitesHistorical` to the pushed scratch revision `d7cfa95e7a3fadca74488b326d9cab8b41d29fde` (`red/18539-gate2`) and one `CitesArtifact` with the surviving leg log's digest (`9c916c42…c88f`).

**Owed, named and unspent.** Two discriminator modules on `probe/18539-fixture-int-vs-qn` at `1566287b1a7deef8d7bf89b5fd6a95ebfd1ea5ad`, one per module because a prepare refusal takes the whole module, to be judged by the two exact labels `//v2/test/claim/compiler/fp_gate_probe/fp_gate_probe_int_field:all` and `//v2/test/claim/compiler/fp_gate_probe/fp_gate_probe_qualified_field:all`. A directory-label attempt matched nothing (`rc=2`, zero verdict rows, no summary line), so the row warns against that selector. Both legs are held until the corpus compiles and until the owning lane says whether it wants them.

Row written after `stern-ant-257`'s answer that its lane owns no row for this symptom and closes nothing in flight; the four neighbouring rows it named are cited there rather than duplicated.

Claude Code (Opus 5.5) authored this row.
