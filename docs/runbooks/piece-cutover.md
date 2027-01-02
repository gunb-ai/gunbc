# Automatic acceptance

The lab judges finished pieces itself. A timer runs one pass at a time from current main, then waits two minutes. The lab page, the web key and the session dashboard play no part.

## The switch

`gunbc.roadmap.piece_switch.mode` applies to every program built from that main.

| Mode | Verdicts | Claims and releases |
|---|---|---|
| `WorkspaceDecides` | people | people |
| `AcceptorDecidesVerdicts` | the acceptor | people |
| `AcceptorDecidesVerdictsAndStarts` | the acceptor | the acceptor |

- Turning it on takes three steps: merge the mode change, update every other instance that writes the event log (production), then update the lab with `instance_release_move`. The lab comes last: its confirm step installs the timer, and until an instance is updated it still records verdicts people give it. An update does not wait for a running pass.
- Turning it off takes one: merge the mode change. Each new pass reads it from main and stops. That stops the judge only: people can give verdicts again on an instance once it has been updated. The next lab update removes the timer.
- A pass that is already running finishes. To stop it at once, stop the acceptor's timer and service on the lab.

## Before turning it on

1. Every program that reads the event log must contain #18968, #19035 and #19068. Older ones refuse the new records.
2. `piece-cutover.json` must exist under the lab's instance root:

   ```json
   {"since":"2026-12-15","exempt":[],"backlog":[]}
   ```

   `since` covers every merge still to be judged. `exempt` holds PR numbers with exact heads that are not judged. `backlog` holds piece lines the operator confirmed for older PRs, with number and head.
3. The recording trial below has passed.
4. The operator has approved turning it on.
5. Before the lab is updated: every other instance that writes the event log runs a release with this mode. Its `/healthz` must name the intended revision; `/readyz` describes the snapshot it serves.

## What reaches the operator

A piece ends as "cannot tell" when it names an approval or its evidence leaves the question open. Its page then offers the operator, and nobody else, three answers: accept it with a note, send it back with a reason, or have it checked again. Each answer holds for what the page showed: if the piece changed since, reload it and decide again. `gunbc.roadmap.piece_switch.notes_admitted` turns the first answer on; an instance offers it once it runs a release that has it on.

## Recording trial

The operator approves this trial first. Use a separate GitHub repository with its own main, pull requests and `roadmap-events` branch. In its main only, set `gunbc_repository_slug` in `gunbc.ci.repository_ci_profile` to that repository and the mode to `AcceptorDecidesVerdicts`. The slug decides which pull requests are listed; the checkout's `origin` decides which event log is written. Check both before the first pass. Do not use the lab or its timer.

Run `once` by hand with absolute paths. Prepare the folders first:

```sh
git clone https://github.com/OWNER/REPLICA /ABSOLUTE/source
git init --bare /ABSOLUTE/state/probes.git
```

Before every pass, update `source` to that repository's main. Trial pieces need no claim.

1. Run a pass with an empty queue. Nothing may change.
2. Let it judge one good piece that nobody claimed. It must be accepted. The pass keeps the verdict in `held.json`, and the next pass records it.
3. Give it a piece whose test fails on main. It must be rejected, and a fix must be judged afresh.
4. Give it a piece whose test also passes without the work. It must go to the operator, not be accepted.
5. Give it a good piece that also names an operator approval. It must go to the operator, not be accepted.
6. Stop a pass halfway. Its piece stays claimed for up to four hours, and no other piece is judged meanwhile. After that it must wait behind every piece returned less often, with nothing recorded twice.
7. Move main between judging and recording. A verdict on changed requirements must be dropped.

After each step, read the replica's event log.

## When something is wrong

Stop the timer first. Keep the event log, `held.json` and `probes.git`: they show what was judged and on which source.

## Moving it to the fabric

One pass is one run of `gunbc.roadmap.piece_loop_cli` `once`, and everything it depends on is passed in or fetched.

| It needs | Where it comes from | To move it |
|---|---|---|
| The program | the lab's release | any gunbc release |
| Current main | its own checkout, `source` | a fresh checkout per run |
| The held verdict and evidence | `state`: `held.json`, `probes.git` | a store that survives between runs |
| The list of older PRs | `cutover` | the same file, or a fabric input |
| One pass at a time | the timer | a queue that never runs two passes together |
| GitHub access | the service user's login | a workload identity |
| Test results | the test hosts | nothing |
| The model | the router | nothing |

Only `gunbc.live_deploy.piece_acceptor_unit` knows that this runs on the lab.

## Checking piece pages

The standings refresh publishes `/pieces.json` alongside the workflow and daily page. It uses the same event revision and builds the PR inventory once per refresh. A change to PRs alone can take until the next refresh to appear. Check `X-Gunbc-Snapshot-Observed-At` and `X-Gunbc-Snapshot-Verdict` before interpreting the result. A 409 means the observation is stale. A missing cutover file leaves the pieces surface unavailable. Never copy a lab inventory into production without verifying the cutover date, exemptions and backlog for that instance.

Admission, worker checks and judging use `/pieces/live.json`. This route still builds a fresh inventory. Keep those callers on the live route even when it is slow or unavailable.

For the first rollout, update the session dashboard before switching the roadmap service to snapshot reads. Coordinate a quiet window for judging and enforcement because the previous roadmap release lacks the live route. Keep the refresh job and HTTP server on the same release. Run a standings refresh after upgrading or rolling back so the reader recognizes every surface in the index. Check both endpoints before resuming decisions.

For latency checks, compare client time to first byte with the `roadmap` duration in `Server-Timing` on the homepage, issue detail, assignment, workflow and pieces routes. The duration is in milliseconds and covers the handler. Waiting for the listener, authentication and network time are outside that measurement.
