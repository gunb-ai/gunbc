# Worker brief — node://roadmap-schedule-leaf-expansion
LANE: roadmap planning (lane manager sleek-fox-889; escalate to me, not to the operator).
Repo: gunbc. Base: origin/main at MY briefing was 1d8a1d397675 — BEFORE anything else, re-check current origin/main (git fetch; git log -1) and restate what changed since 1d8a1d397675 for the files you touch.
DESIGN anchors (DESIGN.md at repo root): gunbc.design_argument::single_authority (one expansion authority), gunbc.design_argument::planning_has_one_home
Node headline (as of my briefing): a decomposition expands to leaf occurrences with their edges; no second expansion path

## THE ROW, VERBATIM from origin/main 1d8a1d397675 dag/gunbc/roadmap/roadmap_authority.dag
```
    roadmap_node(
      identity: "rn_01M7NPVR8MY69FQRA0RE37AHAB",
      id: "roadmap-schedule-leaf-expansion",
      owner: "planning",
      carriers: carrier(path: "dag/gunbc/roadmap/roadmap_decomposition.dag"),
      line: ticket(t: updated(t: fields(
        headline: "A decomposition reads as leaf occurrences with the edges between them",
        boundary: "roadmap_decompositions expands into leaf OCCURRENCES: one per leaf, a FindingsOf family at its declared assumed count carried as a simulation input, and dependency edges between occurrences -- stage k on stage k-1, and each waits_on row aimed into the child's stage. The expansion writes nothing; every schedule and every readiness below reads it.",
        displaced_cost: "Without it a schedule can only count items, so an item with three parallel leaves holds the critical path for one leaf's days and the offer keeps naming work that cannot start. Every unit below reads this expansion.",
        first_slice: "Run roadmap_schedule_leaf_expansion_witness against the current decomposition, including the real factory row and controlled decision barrier; submit the existing expander evidence for acceptance.",
        red_control: "A planted waits_on naming a stage the parent's decomposition does not have refuses by CONSUMING THE CARRIER'S EXISTING CLAIM: gunbc.roadmap.roadmap_decomposition's own well-formedness witness is what refuses, and the expansion calls it rather than re-checking a row the carrier has already admitted.",
        out_of_scope: "No scheduling, no calendar, no in-flight set, no dispatch. No leaf is minted as a node in gunbc.roadmap.roadmap_authority: a leaf has no identity until it is claimed.",
        handback: "The occurrence list for one decomposition at a declared count, the refusal output for the planted stage, and the diff."
      ), on: "2026-11-19", note: "Source review at 398136026b345e087968a9db4ba42ec551c5ca4c (2026-11-19); source presence is not acceptance. Leaf expansion and its dedicated witnesses already exist, including FindingsOf nonclaimability, invalid waits, decision barriers and the real factory decomposition. Residual starts with executing the current witnesses and acceptance evidence; no fresh expander implementation is justified.")),
      dispatch: dispatchable(),
      parent: in_project(project: "factory", contribution: "The expansion is what makes a leaf legible at all: a dependency, an estimate and a dispatch all have something to name. What to work on stays the operator's choice (gunbc.design_ruling::planning_scheduling_is_cut)."),
    ),
```


## Rules you carry (lane: roadmap planning; lane manager = sleek-fox-889)
- Work only in your dispatched gunbc worktree off current origin/main; commit and push a PR branch. Do NOT merge anything; report PR number to me when at the bar.
- BOUNDARY (Manager A owns until gunbc#16964 and #16965 land — both STILL OPEN as of 2026-11-24): dag/gunbc/roadmap/roadmap_event_cli.dag, roadmap_event_carrier.dag, roadmap_operator_acceptance.dag, the roadmap-events branch, and node roadmap-criteria-digest-validated-at-write. If your row turns out to need any of those files, STOP that work and message me.
- Planning rule (gunbc.design_argument::planning_has_one_home, DESIGN.md at repo root): plan content may not become a dependency of any compiler build or generated output.
- EVIDENCE: CI only parses/typechecks; a claim counts only if EXECUTED on srv1: HEAVY_OWNER=<your-session-id> /home/briansrls/bin/heavy-slot <cmd>, one stage per slot; this lane's ENTITLEMENT IS 2 CONCURRENT srv1 heavy slots per B's install announcement, of which YOU hold at most 1 (tree share of srv1's 12) — serialize your runs, and if you need a second slot for a bounded run ask me with need+duration. heavy-slot is strict FIFO (head-of-line): if acquisition fails while slots look free, capture `cat ~/.heavy-slots/queue; ls ~/.heavy-slots` and report that verbatim, not as saturation. Every run prints HOST, BOOT (cut -c1-8 /proc/sys/kernel/random/boot_id; srv1=c095c0cd), binary sha256 from disk, the commit the binary was BUILT from, the heavy-slot acquisition line, the heavy-slot-<pid>.scope cgroup, and the real rc (never a pipe's). Every search a conclusion rests on prints hit counts. Empty/NoAffected population is VOID, not green. srv1: ssh -n -o BatchMode=yes -o StrictHostKeyChecking=no -o HostName=srv1.tailecbe08.ts.net briansrls@srv1.tailecbe08.ts.net '<cmd>'; work only in ~/scratch/<your-session-id>; never pattern-kill; never list process args.
- MEASURE ON MAIN FIRST (my read-only precheck below). If the work already landed, do NOT re-implement: verify and go through the historical pair — run the row's control at the closing commit's PARENT (must FAIL / RED) and at the closing commit (must PASS / GREEN), capturing raw output and real rc for both. Acceptance then proceeds normally: dashboard-ops work-item request-acceptance <node> --evidence "..."; the row's red_control text must name the pair before any recording. Recording is CLOSED until the operator announces (see UPDATE) — report such nodes to me as "requirements met, recording blocked".
- If the row's premise or criteria changed on main since it was written, send me: the node, what changed, the evidence, and affected dependents. Hold, don't improvise.
- Acceptance bar per row = its red_control and handback fields, verbatim below, executed.

## Files this row touches (my map; verify before editing) + collision notes
Touches: dag/gunbc/roadmap/roadmap_decomposition.dag (expansion, well-formedness), dag/gunbc/roadmap/roadmap_schedule.dag (consumers), dag/test/claim/roadmap/roadmap_schedule_leaf_expansion_witness.dag. Collides with roadmap-claim-names-leaf (roadmap_decomposition.dag) and roadmap-unprobed-findings-are-unsized (stages_leaf_days in roadmap_decomposition.dag) — stagger; coordinate with me before editing that file.

## My read-only gap precheck on main (verify, do not trust)
Main precheck (sleek-fox-889, 2026-11-24, origin/main 1d8a1d397675): the gap LIKELY ALREADY CLOSED on main. Evidence: dag/test/claim/roadmap/roadmap_schedule_leaf_expansion_witness.dag exists and asserts occurrence/edge facts plus the well-formedness claim (decomposition_dependencies_well_formed, dag/gunbc/roadmap/roadmap_decomposition.dag:544-555) which the expansion CALLS rather than re-checks (:251,:282 "admitted_by_gate"); refusal naming the decomposition is asserted at :115-116. Candidate closing commit: 91022499e977 ("roadmap: leaf-expansion reads a decomposition as leaf occurrences with their edges (roadmap-schedule-leaf-expansion)" #16678). Later commits (e.g. barrier-through-empty-stages work) touched the area — locate the true closing commit(s) for each red_control arm.
SMALLEST CHECK: run roadmap_schedule_leaf_expansion_witness at the closing commit's parent (RED) and at the closing commit (GREEN), plus grep hit counts proving NO second path from decomposition to occurrences outside the expansion (print hits and inspect each).
Dependents (do not touch): roadmap-schedule-list-scheduling, roadmap-schedule-barrier-through-empty-stages. NOTE: roadmap-schedule-barrier-through-empty-stages may itself already be advanced on main — re-verify before assuming prerequisites; report to me, do not act on dependents.

## What to send me
One of: (a) "gap still open" + your plan against the row's files; (b) "already closed on main" + the historical-pair evidence (RED at parent, GREEN at commit, raw PASS/FAIL lines, real rc, HOST/BOOT/binary-sha/built-from-commit/heavy-slot lines for both runs); (c) a STOP: what changed, evidence, affected dependents. Then, if requirements met: dashboard-ops work-item request-acceptance roadmap-schedule-leaf-expansion --evidence "...", and report to me; if recording is blocked by #16964/#16965, say "requirements met, recording blocked".

## Pair feasibility (sleek-fox-889 second pass, 2026-11-24, read-only)
- roadmap_schedule_leaf_expansion_witness.dag does NOT exist at 91022499e977^ (added at the commit). Historical pair = RED-FIRST backport into 91022499e977^ tree (compile-check at parent first); split per-arm pairs if a witness arm needs post-fix shapes.
- Confirm 91022499e977 is the true closing commit for every red_control arm with git log -S per arm; later barrier-work commits touched decomposition — do not attribute their additions to this row.
- CORRECTION (supersedes my earlier fourth-pass line, which mis-read an ambiguous output): git log -S 'admitted_by_gate' on roadmap_decomposition.dag = 0 hits on main (verified, empty output). The refusal vocabulary in the expansion witness is NOT main's model-side vocabulary — do not assume it compiles at 91022499e977^; compile-check the backport explicitly, and if it fails, split per-arm and document which arm needs post-fix shapes.

## STANDING RULE: both halves of a historical pair must be confirmed executable
Before naming ANY RED/GREEN commit pair in row text (yours or a discovered closing pair), EXECUTE both halves on srv1 (or prove resolvability) and paste raw output with real unpiped rcs. A closing commit can be unresolvable (e.g. invalid cast in a transitively imported module) while its parent and a later fix both execute — see shell-dag-cron-entry-line-builder, where the named GREEN half refused import-chain resolution and the pair had to be re-pointed to an executable one. A resolve refusal is NOT a verdict; never record a pair you have not seen run at both commits.
## UPDATE (lane manager, 2026-11-26, at staffing) — supersedes stale text above where they disagree
- STAFFING BASE: origin/main f501bdf68ba118b2de7d1cf8da88fd3e094cf1a6 (fetch and verify tip before branching). LAB SERVED revision: a58ba3e3d4ae4725915cadbcf6275bc84a25152f (lab pair swapped break-glass 06:56Z; serves source a58ba3e3 + CI release-bins gunbc sha256 9c7449ef..., --version tree = a58ba3e3^{tree}).
- BOUNDARY LIFTED: gunbc#16964 and #16965 are MERGED — the event-log code files (roadmap_event_cli.dag, roadmap_event_carrier.dag, roadmap_operator_acceptance.dag) and the roadmap-events branch are NO LONGER Manager A's exclusive; roadmap-criteria-digest-validated-at-write remains A's node — do not edit that node's row.
- RECORDING: CLOSED until the OPERATOR announces (not the two PRs — that gate passed). Report at bar/acceptance as 'requirements met, recording blocked (operator recording gate)'.
- SLOTS: lane cap is 2 CONCURRENT srv1 heavy slots now (B's install announcement); you hold at most 1 of them; ask me before assuming the second is free.
- MINT CHECK PASSED: your row is present in a58ba3e3's roadmap_authority.dag and byte-identical to the briefing revision (rowdiff=0). Verbatim row above is authoritative.
- PRE-DISPATCH POPULATION (B's standing rule): your first step re-runs every premise command your brief prints, at current tip, with command+revision+hit counts in your first report to me. A negative grep says inspected-and-absent, never semantic absence.
