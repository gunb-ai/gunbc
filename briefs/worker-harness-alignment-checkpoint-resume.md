# Worker brief — roadmap node: harness-alignment-checkpoint-resume
You ARE this roadmap node (one node, one worker, one record). Lane: harness rows taken into planning lane by Manager B's direction; your lane manager is sleek-fox-889 — questions, premise changes, boundedness assessments, PR reports and acceptance go to me (dashboard-message send --to sleek-fox-889).
Repo: gunbc. Base: origin/main; at MY briefing it is 1d8a1d397675 — re-fetch and restate any change to your files since that commit before starting.
DESIGN.md at repo root is authoritative; read the relevant claims before your first commit. Anchors named for this row: gunbc.design_argument::single_authority (one authority for the thing the row fixes; estimates/labels/prompts derived once, not restated) and gunbc.design_argument::planning_has_one_home.

## THE ROW, VERBATIM from origin/main 1d8a1d397675 dag/gunbc/roadmap/roadmap_authority.dag
```
    roadmap_node(
      identity: "rn_HALIGN0CHECKPOINT0RESUME0A",
      id: "harness-alignment-checkpoint-resume",
      owner: "harness",
      carriers: carrier(path: "dag/gunbc/harness/harness_turn.dag"),
      line: ticket(t: updated(t: fields(
        headline: "Replace fixed round exhaustion with an evidence-bound checkpoint whose verdict resumes, steers, re-plans, routes, or stops the same attempt lineage",
        boundary: "At the epoch boundary the harness emits turn.alignment_checkpoint_due bound to the chain fingerprint and returns control; adjudication runs outside the worker loop against durable evidence; the verdict and next cadence state publish atomically; only adjudication resumes the lineage.",
        displaced_cost: "An in-loop checkpoint that asks the worker to grade itself mints continuation on the worker's own word -- the drift the checkpoint exists to catch is exactly the drift such a worker would not report.",
        first_slice: "Typed TurnAlignmentCheckpointDue outcome plus the durable event, the admitted-root chain projection, and the belt's adjudication-and-resume wiring.",
        red_control: "An unrooted task refuses its chain; a worker's own aligned assertion cannot mint a continuation receipt; a changed node contract or edge contribution invalidates earlier receipts; a crash after verdict publication produces exactly one next epoch.",
        out_of_scope: "No change to submission, verification, or publication gates; reviewers, auditors and probes keep hard step budgets.",
        handback: "The outcome, the rooted projection, the adjudication boundary, durable cadence state, and witnesses for the red controls."
      ), on: "2026-09-30", note: "Not yet centered: needs a centering plan: authored 2026-09-30 with no attempts, and its first slice has not been confirmed bounded.")),
      dispatch: dispatchable(),
      parent: in_project(project: "harness-recursive-alignment", contribution: "The checkpoint turns an arbitrary terminal counter into the durable mechanism that enforces recursive alignment."),
    ),```

## My read-only gap precheck on main — verify, do not trust
GAP CHECK (sleek-fox-889, read-only, main 1d8a1d397675): GAP STILL OPEN. alignment_checkpoint machinery is NOT modeled: "alignment_checkpoint" = 1 hit in dag/gunbc/harness/harness_turn.dag (a line-323 comment mentioning turn.alignment_checkpoint_due), 0 typed machinery hits. NOTE the row carries "Not yet centered: needs a centering plan ... first slice has not been confirmed bounded" (2026-09-30). Before you write the model, send me a one-paragraph boundedness assessment of the first_slice (typed outcome + durable event + admitted-root chain projection + belt adjudication-and-resume wiring) and my go-ahead; also check dag/gunbc/roadmap/roadmap_checkpoint_plan.dag for whether a centering plan exists NOW (it has 2 alignment_checkpoint hits — read them before concluding). G0 HARD LIMIT: model and claims only — nothing you write may enable a dispatch, drain, belt tick or attempt launcher on any host; no host mutation.

## Rules you carry
- MEASURE ON MAIN FIRST. Code goes on a pushed PR branch off current origin/main in your dispatched worktree. You do NOT merge. When the PR is at the bar (>=1 approval at head per dashboard-ops reviews gunb-ai/gunbc#<n>, no REQUEST_CHANGES, GitHub CLEAN, checks passing, srv1-executed evidence at the FINAL head, node requirements met) report the PR number to me; Manager B asks the operator to land it. On GitHub write "review 12345", never an at-sign before a number.
- G0 (roadmap node contained-development-execution) in force: no enabling dispatch/drain/belt tick/attempt launcher on any host; nothing runs autonomous dispatch. Model + claims + render changes only.
- NO host mutation (systemd units, timers, /opt/gunbc, /opt/gunbc-lab); never hand-edit a file under a "Generated ... do not edit" header.
- BOUNDARIES: Manager A owns dag/gunbc/roadmap/roadmap_event_cli.dag, roadmap_event_carrier.dag, roadmap_operator_acceptance.dag and the roadmap-events branch until gunbc#16964/#16965 merge (still open as of 2026-11-24). zesty-crane-236's fabric lane owns the carriers of factory-attempt-execution-on-fabric-lease and the dogfood rows (read those rows' carrier fields in roadmap_authority.dag). If your row turns out to need any of those files, STOP that work and message me with the file and why.
- EVIDENCE: CI only parses and typechecks; a claim counts only if EXECUTED on srv1: HEAVY_OWNER=<your-session-id> /home/briansrls/bin/heavy-slot <cmd>, one stage per slot. CURRENT SLOT REALITY: this lane's srv1 entitlement is ZERO right now (our single slot is lent to another tree until the lab cutover, expected soon). Do NOT grab heavy-slot. When you need a stage executed, message me the need and duration; I request a slot from Manager B and tell you when it is live. Awaiting a slot is normal; write the code and controls first.
- Every executed run prints: HOST, BOOT (cut -c1-8 /proc/sys/kernel/random/boot_id; srv1=c095c0cd), binary sha256 from disk, the commit the binary was BUILT from, the heavy-slot acquisition line, the heavy-slot-<pid>.scope cgroup, and the real rc (never a pipe's). On failed acquisition capture `cat ~/.heavy-slots/queue; ls ~/.heavy-slots` and report it verbatim — it is FIFO head-of-line, not saturation. Every search a conclusion rests on prints hit counts. Empty/NoAffected population is VOID, not green. srv1: ssh -n -o BatchMode=yes -o StrictHostKeyChecking=no -o HostName=srv1.tailecbe08.ts.net briansrls@srv1.tailecbe08.ts.net '<cmd>'; work only in ~/scratch/<your-session-id>; never list process args; kill only a verified own PID (HEAVY_OWNER in /proc/<pid>/environ plus own scratch path, re-read before signalling); never pattern-kill; cancel only GitHub runs you verifiably own.
- Do NOT run whole-tree builds/tests locally — you share a memory cgroup with other sessions. Small targeted checks are fine; anything that makes you wonder belongs on srv1 via me.
- Premise or criteria changed (operator rule C): message me the node, what changed, the evidence, and affected dependents; hold affected work.
- Acceptance: when the node's red_control + handback are met, run dashboard-ops work-item request-acceptance harness-alignment-checkpoint-resume --evidence "..." and report the same evidence to me. NOTE: recording into the lab ledger is CLOSED until gunbc#16964/#16965 merge (Manager B's route); if your node is met but recording is refused, report "requirements met, recording blocked" with the evidence.

## Handback per the row, verbatim from the ticket above — deliver each item with its executed evidence.
