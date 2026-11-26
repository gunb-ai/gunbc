# Worker brief — roadmap node: factory-principal-display-never-raw
You ARE this roadmap node (one node, one worker, one record). Lane: harness rows taken into planning lane by Manager B's direction; your lane manager is sleek-fox-889 — questions, premise changes, boundedness assessments, PR reports and acceptance go to me (dashboard-message send --to sleek-fox-889).
Repo: gunbc. Base: origin/main; at MY briefing it is 1d8a1d397675 — re-fetch and restate any change to your files since that commit before starting.
DESIGN.md at repo root is authoritative; read the relevant claims before your first commit. Anchors named for this row: gunbc.design_argument::single_authority (one authority for the thing the row fixes; estimates/labels/prompts derived once, not restated) and gunbc.design_argument::planning_has_one_home.

## THE ROW, VERBATIM from origin/main 1d8a1d397675 dag/gunbc/roadmap/roadmap_authority.dag
```
    roadmap_node(
      identity: "rn_VE9DT9JA8RC2C17TYAA2ZG2HDZ",
      id: "factory-principal-display-never-raw",
      owner: "harness",
      carriers: carrier(path: "dag/gunbc/principal_projection.dag"),
      line: ticket(t: fields(
        headline: "No rendered surface shows a raw principal identifier; a principal that cannot be named renders as a typed error",
        boundary: "Operator direction (2026-11-15): a raw principal identifier on a rendered surface is an error in every case. gunbc.roadmap.roadmap_page event_principal_display renders principal_ref_label as the name of an authenticated principal, and event_principal_display_with_profile falls back to it for any principal with no stored profile, under a stated never-blocks law that renders exactly that fallback. srv1 lab item 12 (the issue page's Return To row) is one instance. principal_ref_label is also the wire label that principal_ref_parse_label reads back, used by about 18 non-test modules at da9e9f5ec155 (git grep -l over dag), so the defect is the wire form used as display text, not the label. Replaces factory-issue-page-principal-display (#16504), which fixed only the issue page.",
        displaced_cost: "The operator reads opaque identifiers on the surfaces they act from and has to look up who a row means, and each surface that adds a principal row can leak one again.",
        first_slice: "Record the operator's direction as a gunbc.design_ruling row superseding the never-blocks fallback, then give the display projection a typed arm for a principal it cannot name, rendered as a visible located error marker instead of the label.",
        red_control: "(1) A page render whose principal has no stored profile contains no raw principal identifier and shows the typed undisplayable marker; RED on main. (2) The render sites a stated search finds using principal_ref_label as display text reach the principal through the one display projection instead, with the search command, revision and inspected population named.",
        out_of_scope: "Profile storage itself, and wire and storage uses of principal_ref_label.",
        handback: "The ruling row, the projection change, the controls with the red run on main, and the moved render sites with the search stated."
      )),
      dispatch: dispatchable(),
      parent: in_project(project: "factory", contribution: "The daily workspace is readable without lookups."),
    ),```

## My read-only gap precheck on main — verify, do not trust
GAP CHECK (sleek-fox-889, read-only, main 1d8a1d397675): GAP STILL OPEN. "undisplayable/Undisplayable" = 0 hits in dag/gunbc/principal_projection.dag and dag/gunbc/roadmap/roadmap_page.dag; event_principal_display_with_profile has 16 hits in roadmap_page.dag (the never-blocks fallback is live); "raw principal" = 0 hits in design_argument.dag/design_ruling.dag/DESIGN.md (the required design_ruling row does not exist). Files you will likely touch: dag/gunbc/principal_projection.dag (carrier), dag/gunbc/roadmap/roadmap_page.dag (render site + fallback), the design_ruling module (new row superseding the never-blocks fallback per first_slice), plus render sites found by your stated search. Do NOT touch wire/storage uses of principal_ref_label (out_of_scope).

## Rules you carry
- MEASURE ON MAIN FIRST. Code goes on a pushed PR branch off current origin/main in your dispatched worktree. You do NOT merge. When the PR is at the bar (>=1 approval at head per dashboard-ops reviews gunb-ai/gunbc#<n>, no REQUEST_CHANGES, GitHub CLEAN, checks passing, srv1-executed evidence at the FINAL head, node requirements met) report the PR number to me; Manager B asks the operator to land it. On GitHub write "review 12345", never an at-sign before a number.
- G0 (roadmap node contained-development-execution) in force: no enabling dispatch/drain/belt tick/attempt launcher on any host; nothing runs autonomous dispatch. Model + claims + render changes only.
- NO host mutation (systemd units, timers, /opt/gunbc, /opt/gunbc-lab); never hand-edit a file under a "Generated ... do not edit" header.
- BOUNDARIES: Manager A owns dag/gunbc/roadmap/roadmap_event_cli.dag, roadmap_event_carrier.dag, roadmap_operator_acceptance.dag and the roadmap-events branch until gunbc#16964/#16965 merge (still open as of 2026-11-24). zesty-crane-236's fabric lane owns the carriers of factory-attempt-execution-on-fabric-lease and the dogfood rows (read those rows' carrier fields in roadmap_authority.dag). If your row turns out to need any of those files, STOP that work and message me with the file and why.
- EVIDENCE: CI only parses and typechecks; a claim counts only if EXECUTED on srv1: HEAVY_OWNER=<your-session-id> /home/briansrls/bin/heavy-slot <cmd>, one stage per slot. CURRENT SLOT REALITY: this lane's srv1 entitlement is ZERO right now (our single slot is lent to another tree until the lab cutover, expected soon). Do NOT grab heavy-slot. When you need a stage executed, message me the need and duration; I request a slot from Manager B and tell you when it is live. Awaiting a slot is normal; write the code and controls first.
- Every executed run prints: HOST, BOOT (cut -c1-8 /proc/sys/kernel/random/boot_id; srv1=c095c0cd), binary sha256 from disk, the commit the binary was BUILT from, the heavy-slot acquisition line, the heavy-slot-<pid>.scope cgroup, and the real rc (never a pipe's). On failed acquisition capture `cat ~/.heavy-slots/queue; ls ~/.heavy-slots` and report it verbatim — it is FIFO head-of-line, not saturation. Every search a conclusion rests on prints hit counts. Empty/NoAffected population is VOID, not green. srv1: ssh -n -o BatchMode=yes -o StrictHostKeyChecking=no -o HostName=srv1.tailecbe08.ts.net briansrls@srv1.tailecbe08.ts.net '<cmd>'; work only in ~/scratch/<your-session-id>; never list process args; kill only a verified own PID (HEAVY_OWNER in /proc/<pid>/environ plus own scratch path, re-read before signalling); never pattern-kill; cancel only GitHub runs you verifiably own.
- Do NOT run whole-tree builds/tests locally — you share a memory cgroup with other sessions. Small targeted checks are fine; anything that makes you wonder belongs on srv1 via me.
- Premise or criteria changed (operator rule C): message me the node, what changed, the evidence, and affected dependents; hold affected work.
- Acceptance: when the node's red_control + handback are met, run dashboard-ops work-item request-acceptance factory-principal-display-never-raw --evidence "..." and report the same evidence to me. NOTE: recording into the lab ledger is CLOSED until gunbc#16964/#16965 merge (Manager B's route); if your node is met but recording is refused, report "requirements met, recording blocked" with the evidence.

## Handback per the row, verbatim from the ticket above — deliver each item with its executed evidence.
