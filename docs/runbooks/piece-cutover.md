# Automatic acceptance

The lab judges finished pieces itself. A timer runs one pass at a time from current main, then waits two minutes. The lab page, the web key and the session dashboard play no part.

## The switch

`gunbc.roadmap.piece_switch.mode` applies to every program built from that main.

| Mode | Verdicts | Claims and releases |
|---|---|---|
| `WorkspaceDecides` | people | people |
| `AcceptorDecidesVerdicts` | the acceptor | people |
| `AcceptorDecidesVerdictsAndStarts` | the acceptor | the acceptor |

- Turning it on takes two steps: merge the mode change, then update the lab. The lab update installs the timer.
- Turning it off takes one: merge the mode change. Each new pass reads it from main and stops. The next lab update removes the timer.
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

## Recording trial

The operator approves this trial first. Use a replica with its own main and its own `roadmap-events` branch, and set `AcceptorDecidesVerdicts` in that main only. Never point it at the real event log.

1. Run a pass with an empty queue. Nothing may change.
2. Let it judge one good piece. The pass keeps the verdict in `held.json`, and the next pass records it.
3. Give it a piece whose test does not depend on the work. It must be rejected, and a fix must be judged afresh.
4. Give it a piece it cannot decide. It must go to the operator, not be accepted.
5. Stop a pass halfway. Its piece stays claimed for up to four hours, and no other piece is judged meanwhile. After that it must go to the back of the queue, with nothing recorded twice.
6. Move main between judging and recording. A verdict on changed requirements must be dropped.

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
