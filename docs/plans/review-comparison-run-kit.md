# Review comparison run kit — `derived-reviewers-skip-only-on-established-reach`

**Who runs this.** The lab host: it needs the reviewer seats, the dashboard instance, and a live attempt with an
admitted step and a review round. A worker container has no router credential, so real reviewers cannot be spawned
there — which is why this half of the node's first slice is run here and not in CI. `gunbc` CI executes no claims.

**What it answers.** The node's first slice asks to *"compare one review against the full roster's findings"*. The
mechanism is witnessed locally in `test.claim.roadmap.roadmap_review_round_wet_witness` (verdict bytes put on disk
by a spawned process, the production join, the omitted reviewer's defect brought back with the reason that reviewer
gave, and the refusal to reuse a review whose window moved). What a local claim cannot honestly supply is the
**findings of real reviewers**: a claim that wrote its own verdict texts and fed them to both arms would compare
nothing. This kit runs both arms for real, over one candidate, and writes the two joins side by side.

**The entry.** `gunbc.roadmap.roadmap_review_compare_cli::roadmap_review_compare_cli`
(`dag/gunbc/roadmap/roadmap_review_compare_cli.dag`). Both plans come from the production plan builder — the
derived arm from the window's own dependency closure (the same call the tick makes), the full-roster arm from the
fixed closure over every criterion's declared home. Both arms are launched by the round's own cohort admission
(`belt_review_round_cohort_for_plan`), and every standing is decoded from the verdict file the reviewer left, read
through `belt_review_receipt_source` at the path the attempt-state store mints. The entry writes no verdict and
publishes nothing.

## The candidate

| | |
|---|---|
| base | `944c0788c0c51dc8e0babbdc426888cfbeba0bcb` |
| head | `82803cf759c5bd0b9a4a6398947b3bd8110ac3ec` |
| change | gunb-ai/gunbc#17811 — `v2(namespace_graft): the conservation refusal names the item it dropped` |
| files | `src/v2/compiler/namespace_graft.dag`, `src/v2/test/claim/namespace_graft/graft_shape.dag`, `src/v2/test/claim/namespace_graft/uncarried_item_attribution.dag` |
| reach | 122 modules, **closed** by the walk (every module any read source names was opened) |

Why this candidate and not the biggest one: a window whose imports close over more modules than the walk's read
budget (`gunbc.roadmap.roadmap_belt_actuate::closure_walk_read_budget`) can open comes back `Undecided`, and by the
node's own law an undecided closure **keeps every reviewer** — the comparison is then a no-op, correctly. A hub
change (e.g. this repository's own `roadmap_belt_actuate.dag`) is in that position; `test.claim.roadmap
.roadmap_review_closure_producer_wet_witness` witnesses it as such on the real window. To *see the derivation
derive*, the compared review needs a window whose reach closes.

## Command

Run from a checkout of the head that carries the node's code (after #17797 lands, `main`):

```sh
gunbc run --source-root dag --source-root src/v1 --source-root src/v2 \
  --entry dag/gunbc/roadmap/roadmap_review_compare_cli.dag \
  --function roadmap_review_compare_cli \
  --arg repo_root=<the instance's repo_root, as the dashboard records it> \
  --arg node_id=node://derived-reviewers-skip-only-on-established-reach \
  --arg attempt_key=<the attempt key beside that node> \
  --arg base_sha=944c0788c0c51dc8e0babbdc426888cfbeba0bcb \
  --arg head_sha=82803cf759c5bd0b9a4a6398947b3bd8110ac3ec \
  --arg report_path=/tmp/review-comparison-82803cf759c.txt
```

`repo_root`, `node_id` and `attempt_key` are read from the live dashboard, not invented: the entry refuses (nonzero
exit, located reason) when no instance is rooted at `repo_root`, when the work gate withholds the step, when the
review round for the head cannot be read, or when either plan cannot be built. A comparison over a candidate that
was never reviewable is not a comparison.

## Expected rosters (expected, not asserted — the report is the authority)

* **Full roster (20).** The nine defect criteria, always kept: `minimize-redundancy`, `single-authority`,
  `closed-grounded-substrate`, `fail-closed`, `witness-one-interface`, `selection-precedes-convergence`,
  `consumption`, `how-to-work`, `root-generalization`. The eleven conformance criteria: `conformance-realization`,
  `conformance-leasing`, `conformance-compute`, `conformance-decision`, `conformance-observability`,
  `conformance-invocation`, `conformance-convergence`, `conformance-extdeps`, `conformance-identity`,
  `conformance-cardinality-absence`, `conformance-phase-admission`.
* **Derived roster (13).** The nine defect criteria plus `conformance-extdeps`, `conformance-identity`,
  `conformance-cardinality-absence`, `conformance-phase-admission` — the domains this window's imports reach.
* **Dropped by the derivation (7).** `conformance-realization`, `conformance-leasing`, `conformance-compute`,
  `conformance-decision`, `conformance-observability`, `conformance-invocation`, `conformance-convergence`. No
  changed file sits in any of those domains, and none is reachable from the window's imports: leasing's homes
  (`std.temporal_effect`, `std.durable_compare_and_set`, `std.durable_exclusive_hold`, `std.scoped_authorization`,
  `std.effect_grant`, `std.resources`, `gunbc.auth.*`, `gunbc.durable_cas_file_store`) are all outside it.

## The report, and what to look at

`report_path` holds (format `roadmap-review-comparison/v1`):

```
roadmap-review-comparison/v1
candidate: <node> @ <head> (base <base>) round=<n>
candidate inputs identical across arms: yes | NO -- the comparison is void
plan revisions: full=<rev> derived=<rev>
roster (full):    <every criterion key>
roster (derived): <the keys the derivation kept>
dropped by the derivation: <the keys it omitted>
closure (derived): <the closure text the derivation read>
decided: yes | no -- an undecided closure keeps every reviewer, so the comparison is a no-op
launches: full=<n> derived=<m>
standings (full run):      <key>: <standing, findings spelled out>, ...
standings (derived run):   <key>: <standing, findings spelled out>, ...
comparison loses nothing: yes | NO
<the roster-findings report: kept arm's findings, omitted arm's findings with the reviewer's own reasons,
 and the criteria neither arm reviewed>
```

Five things to check, in this order:

1. `candidate inputs identical across arms: yes`. Anything else voids the run: the two arms would not be reviewing
   one candidate.
2. `decided: yes` and `dropped by the derivation` non-empty and matching the list above. If it says `no`, the walk
   could not close this window and the run proves nothing about narrowing — pick another candidate and say so.
3. `plan revisions: full=… derived=…` differ **and** each arm's revision is stable across a re-run of the same
   window. Two arms with the same revision planned different rosters; that is the defect this node exists to close.
4. `comparison loses nothing: yes`. If it says `NO`, stop and send the report as-is: a comparison that can lose a
   finding is the thing the node must not ship.
5. Every reviewer in `dropped by the derivation` that **filed a finding on the full arm** appears in the
   roster-findings report with that reviewer's own reason, and every criterion neither arm reviewed is listed as
   unreviewed. A dropped reviewer's changes-requested verdict that appears only in the full arm's standings, and
   not in the report, is a dismissed finding — that is a defect in the entry, not in the reviewer.

## Send back

The report file itself, the command you ran with its arguments, and where you ran it (host + checkout sha). A short
run link is enough: the report is the evidence, and the node's acceptance names it.

## Refusals you may see, and what each means

| refusal | meaning |
|---|---|
| `no dashboard instance is rooted at <root>` | wrong `repo_root`: the instance record, not the checkout, decides |
| `work gate withheld …` | the attempt's step is not admitted; the gate is refusing the launch, and the entry obeys it |
| `the review round … cannot be read` | no review round exists for that head; the candidate has not entered review |
| `the plan … refused` (either arm) | the authority projection for the node cannot be read, or the window names no head the belt can resolve |

A refusal is an answer. Send it rather than working around it: every one of these is the entry refusing to compare
nothing.
