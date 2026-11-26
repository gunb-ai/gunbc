# Worker brief — node://roadmap-claim-names-leaf
LANE: roadmap planning (lane manager sleek-fox-889; escalate to me, not to the operator).
Repo: gunbc. Base: origin/main at MY briefing was 1d8a1d397675 — BEFORE anything else, re-check current origin/main (git fetch; git log -1) and restate what changed since 1d8a1d397675 for the files you touch.
DESIGN anchors (DESIGN.md at repo root): gunbc.design_argument::single_authority (one leaf authority, no restated check), gunbc.design_argument::planning_has_one_home
Node headline (as of my briefing): claims name their leaf; grain parse/decode is the same check as append admission

## THE ROW, VERBATIM from origin/main 1d8a1d397675 dag/gunbc/roadmap/roadmap_authority.dag
```
    roadmap_node(
      identity: "rn_01M7NPVR8QQ2EYRW11GZWGRFTB",
      id: "roadmap-claim-names-leaf",
      owner: "planning",
      carriers: carrier(path: "dag/gunbc/roadmap/roadmap_event_log.dag"),
      line: ticket(t: updated(t: fields(
        headline: "A claim names the leaf it claims, in the decomposition's own spelling",
        boundary: "The Claimed payload names the LEAF PATH -- item, stage index, piece index, and the member index for a family at its declared count -- spelled as the decomposition spells it, the same three indexes the carrier's well-formedness check reads. A path the decomposition does not have refuses at append.",
        displaced_cost: "Without it the in-flight set, the realized durations and the offer can only be spoken of per item, which is where the belt stops today: two workers cannot take one item's leaves side by side. A claim that names only its item is refused at append, from the first landing (gunbc.design_ruling::claims_name_their_leaf_from_the_first_landing); what the refusal leaves outstanding is tracked and prioritized rather than admitted.",
        first_slice: "Verify the existing leaf coordinate decoder at append: one real decomposition path admitted, one nonexistent path refused with the log unchanged.",
        red_control: "A planted Claimed whose path is not in the decomposition refuses AT APPEND, by consuming the carrier's existing claim rather than re-checking the spelling here.",
        out_of_scope: "The ruled shape is not reopened here (gunbc.design_ruling::claims_name_their_leaf_from_the_first_landing): no migration arm is built, and a live item-level claim that predates the landing is re-recorded against its leaf or released -- the set of such claims is a work item of its own. No leaf becomes a node.",
        handback: "The accepted append, the refused append output, and the diff."
      ), on: "2026-11-19", note: "Source review at 398136026b345e087968a9db4ba42ec551c5ca4c (2026-11-19); source presence is not acceptance. gunbc.roadmap.roadmap_event_log::roadmap_claim_grain_parse already reads leaf coordinates and preserves pathless history. Residual is proving append admission against a real decomposition and a nonexistent leaf, not adding the leaf field again.")),
      dispatch: dispatchable(),
      parent: in_project(project: "factory", contribution: "Every leaf-grain answer downstream is a fact about a claimed leaf, and a claim that names only an item cannot carry one."),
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
Touches (model, our lane): dag/gunbc/roadmap/roadmap_event_log.dag, dag/gunbc/roadmap/roadmap_decomposition.dag, dag/test/claim/roadmap/roadmap_claim_grain_witness.dag. A's files listed above are off limits. Collides with row roadmap-schedule-leaf-expansion and row roadmap-unprobed-findings-are-unsized only in roadmap_decomposition.dag — if code changes are needed, coordinate with me before editing that file.

## My read-only gap precheck on main (verify, do not trust)
Main precheck (sleek-fox-889, 2026-11-24, origin/main 1d8a1d397675): the gap LIKELY ALREADY CLOSED on main. Evidence: dag/gunbc/roadmap/roadmap_event_log.dag carries the ClaimGrain type (Pathless/AtPath), the shared typed parser roadmap_claim_grain_parse (:786) and the per-generation Claimed decode; dag/gunbc/roadmap/roadmap_decomposition.dag carries the append guard roadmap_claimed_grain_admissible (:504) which calls decomposition_has_leaf_path (:444); dag/test/claim/roadmap/roadmap_claim_grain_witness.dag exists. Candidate closing commit: b1bd67e0aef4 ("roadmap: shared typed grain parser; serve assign route guards before appending", #16683) — confirm by locating every commit that made each of the four red_control witnesses true (they may span more than one commit; the historical pair is then per-witness at each closing commit).
SMALLEST CHECK: run the claim witnesses for the four red_control arms (append admission on BOTH modules, leaf-coordinate decoder in the claim module, parse/decode round-trip incl. fail-closed malformed, CLI append refuses non-leaf on decomposed item) at b1bd67e0aef4^ (RED) and b1bd67e0aef4 (GREEN); if a witness cannot be run historically (not present at parent), say so and show what can. NOTE: any CLI-side enforcement lives in A's roadmap_event_cli.dag — do NOT touch; if a gap there remains, STOP and report it as A-boundary.
Dependents (do not touch): roadmap-leaf-in-flight-set, roadmap-leaf-realized-duration, roadmap-typed-handback, roadmap-return-to-principal-records-acceptance.

## What to send me
One of: (a) "gap still open" + your plan against the row's files; (b) "already closed on main" + the historical-pair evidence (RED at parent, GREEN at commit, raw PASS/FAIL lines, real rc, HOST/BOOT/binary-sha/built-from-commit/heavy-slot lines for both runs); (c) a STOP: what changed, evidence, affected dependents. Then, if requirements met: dashboard-ops work-item request-acceptance roadmap-claim-names-leaf --evidence "...", and report to me; if recording is blocked by #16964/#16965, say "requirements met, recording blocked".

## Pair feasibility (sleek-fox-889 second pass, 2026-11-24, read-only)
- roadmap_claim_grain_witness.dag does NOT exist at b1bd67e0aef4^ (added at the commit). A literal parent-vs-commit witness run is impossible; the historical pair must be the RED-FIRST backport: build/checkout b1bd67e0aef4^, copy the witness file from b1bd67e0aef4 into the parent tree, run — it must compile against pre-fix shapes and FAIL at value level (verify it compiles first; if it cannot compile at parent, document exactly which arm needs the post-fix shape and split per-arm pairs).
- NOTE: b1bd67e0aef4 (#16683) may not be the only closing commit for all four red_control arms (decoder in claim module vs append admission on both modules may land differently). Locate the first commit making each arm true with git log -S; the row's red_control text must name every pair before recording.
- THIRD pass (read-only): all four model-side red_control arms close in the SAME commit b1bd67e0aef4 (#16683) — verified via git log -S for roadmap_claim_grain_witness (added there), roadmap_claim_grain_parse, roadmap_claimed_grain_admissible, ClaimGrain (all introduced at b1bd67e0aef4). One historical pair suffices: RED = witness from b1bd67e0aef4 backported into b1bd67e0aef4^ tree; GREEN at b1bd67e0aef4. ClaimGrain's later touch (cc32c4566d41, #16703) belongs to the DEPENDENT row roadmap-leaf-in-flight-set — do not attribute it here.

## STANDING RULE: both halves of a historical pair must be confirmed executable
Before naming ANY RED/GREEN commit pair in row text (yours or a discovered closing pair), EXECUTE both halves on srv1 (or prove resolvability) and paste raw output with real unpiped rcs. A closing commit can be unresolvable (e.g. invalid cast in a transitively imported module) while its parent and a later fix both execute — see shell-dag-cron-entry-line-builder, where the named GREEN half refused import-chain resolution and the pair had to be re-pointed to an executable one. A resolve refusal is NOT a verdict; never record a pair you have not seen run at both commits.
## UPDATE (lane manager, 2026-11-26, at staffing) — supersedes stale text above where they disagree
- STAFFING BASE: origin/main f501bdf68ba118b2de7d1cf8da88fd3e094cf1a6 (fetch and verify tip before branching). LAB SERVED revision: a58ba3e3d4ae4725915cadbcf6275bc84a25152f (lab pair swapped break-glass 06:56Z; serves source a58ba3e3 + CI release-bins gunbc sha256 9c7449ef..., --version tree = a58ba3e3^{tree}).
- BOUNDARY LIFTED: gunbc#16964 and #16965 are MERGED — the event-log code files (roadmap_event_cli.dag, roadmap_event_carrier.dag, roadmap_operator_acceptance.dag) and the roadmap-events branch are NO LONGER Manager A's exclusive; roadmap-criteria-digest-validated-at-write remains A's node — do not edit that node's row.
- RECORDING: CLOSED until the OPERATOR announces (not the two PRs — that gate passed). Report at bar/acceptance as 'requirements met, recording blocked (operator recording gate)'.
- SLOTS: lane cap is 2 CONCURRENT srv1 heavy slots now (B's install announcement); you hold at most 1 of them; ask me before assuming the second is free.
- MINT CHECK PASSED: your row is present in a58ba3e3's roadmap_authority.dag and byte-identical to the briefing revision (rowdiff=0). Verbatim row above is authoritative.
- PRE-DISPATCH POPULATION (B's standing rule): your first step re-runs every premise command your brief prints, at current tip, with command+revision+hit counts in your first report to me. A negative grep says inspected-and-absent, never semantic absence.
