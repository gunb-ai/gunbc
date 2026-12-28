# Automatic acceptance trial

Keep `gunbc.roadmap.piece_switch.mode` at `WorkspaceDecides` until the operator authorizes an isolated trial. `AcceptorDecidesVerdicts` gives the acceptor every verdict and leaves claims and releases with people. `AcceptorDecidesVerdictsAndStarts` gives it both. The mode applies to every instance of the binary. Never mix old writers and new writers on one event branch. Stop old writers and pin main while capturing the initial inventory and freezing requirements.

Use a disposable replica with its own main, roadmap-events, Fabric credentials and read access to the matching PR inventory. Install a separate supervisor-only signing key as `piece-recorder-key` under the instance root. Make the supervisor's bare evidence mirror readable at `piece-probes.git`. Neither the key nor the mirror belongs in a judge checkout.

Save `piece-cutover.json` under the instance root. Set `since` to the earliest date needed to include all backlog merges. Record every open PR number and exact head in `exempt`. Record operator-verified historical mappings in `backlog` with the number, head and effective piece lines. The mapping expires on a new head.

```json
{"since":"2026-12-01","exempt":[],"backlog":[]}
```

1. Check the replica's GET /pieces.json against the plan, PRs and prior acceptances. The merged inventory is read in closed windows of at most seven days each from `since` through the day after the current UTC day, newest window first, and joined, so a merge around the UTC midnight of the run is still read and the page cap binds per window: a single window alone reaching the 1000 PR cap blocks the trial and names that window's two dates; an unreadable source or a malformed row blocks it with its own reason and names no dates. Do not move the date forward to work around it.
2. Set `AcceptorDecidesVerdicts` only in the isolated build. Verify a legacy acceptance is refused. Start ctrl in judge mode and wait for the first complete backlog batch to be published. Verify saved names, digests, main and backlog flags before unpinning main. If the batch fails, keep dispatch stopped.
3. Compare the FIFO queue against the candidate deliveries. Observe a real pass, then a rejection, fix and fresh pass. Check the event branch and ctrl after each step. Route operator approvals to the operator. Resolve missing checks in the plan.
4. Confirm active results in the plan before observing starts. The empty default permits no new starts. Move to `AcceptorDecidesVerdictsAndStarts`, and ctrl from judge to enforce, only after reviewing refusals and obtaining operator approval.

Stop the supervisor and writers on unexpected results. Preserve the log and evidence mirror for reconciliation. Older binaries may reject the new event schema.
