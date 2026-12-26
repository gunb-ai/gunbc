# Proposed interface for independent piece acceptance

This is the interface expected by ctrl's staged dashboard implementation. The current
standings feed alone cannot enable automatic acceptance. Keep the dashboard in its
default mode until the recorder, export, active results and judge are deployed together.

## Read a consistent snapshot

Serve GET `/pieces.json` beside `/standings.json`. Return an error when the plan,
GitHub PR inventory, main or the log is unreadable. Supply the current event log
head in `head`, the full main SHA in `main`, and the active result roots as piece
IDs in `active_results`. Resolve separate result identifiers to their producing
pieces. Include every transitive dependency.

Each entry of `pieces` has these fields. A piece with operator approval
obligations carries `approvals` as a list of their names. They are excluded
from `tests` and from the acceptor brief. After all machine checks succeed,
an outstanding approval goes to the operator through cannot_tell. A piece
without any checks cannot start or enter judging. An approval-only piece
goes directly to the operator after finishing. A changed name requires a
new start even if the unchanged criteria digest still matches.

The snapshot carries `max_ahead` from the plan. A value of zero requires
accepted dependencies. A value of one admits a finished or judging direct
dependency whose own dependencies have all been accepted.

| Field | Meaning |
| --- | --- |
| id, name, output | Stable plan ID, neutral display name and required product |
| dependencies, tests | Direct piece IDs and distinct required test names |
| requirements_digest | Existing roadmap_criteria_digest of outputs, dependencies and checks. Compare name separately |
| state | open, started, finished, judging, accepted or cannot_tell |
| worker, saved | Session binding and the immutable start snapshot with name, output, tests, requirements_digest, main and backlog flag |
| backlog | True for work already started at cutover and awaiting its first snapshot |
| after_merge | Last merge sequence excluded from this attempt, including on rejection or revocation |
| sequence, merges | Unique FIFO position and all attributable first-parent merge or squash SHAs for this piece on main |
| last_verdict, missing | Current rejection, revocation or operator referral and its actionable gaps |

The last verdict values used by ctrl for pausing are `reject` and `revoked`.
Keep them until the piece is accepted again. Fold a rejected or revoked piece
back to started. An operator referral stays unresolved until the operator handles it.

Supply `prs` for the repositories participating in the plan. Each entry has
`repo` (dashboard slug), numeric `number`, `head`, `body`, and `merged` (null
for open or the increasing merge sequence on main). Exclude abandoned PRs.
Use the body at merge for merged PRs. At cutover freeze `exempt_head` for each
already open PR and clear it permanently on the next push. Include reviewed
backlog mappings for pre-cutover merges. Never infer a finish from a closed PR.

## Record through Fabric

POST `/fabric/pieces` uses the existing Fabric form and MAC with ordered fields
`event` (JSON string) and `issued_at_ms`, followed by `tag`. Return HTTP 200 and
`{"ok":true}` only after the write to roadmap-events succeeds. Check freshness,
replay, principal, log head and main under the recorder's lock. Re-read the plan
and PR state at write time. Reject stale writes. Never grant session principals
the ability to issue these events. Retire the legacy manager acceptance route at
the same cutover.

| Event kind | Recorder action |
| --- | --- |
| started | Check all starts atomically against open status, active ancestry, one-step limit and fixed requirements. Bind worker and store starts. A changed digest needs a new start that invalidates any old lease. |
| spawn_failed | Release only the matching worker's unused starts after failed provisioning. |
| backlog | Freeze current requirements once for each cutover member and retain the marker through verdict. |
| finished | Verify every PR merged, a Finishes declaration exists, and the submitted IDs are in final merge order. Append FIFO positions. |
| judging | Lease only the oldest finished piece to the independent acceptor. Return a single-use opaque token. Support recovery after expiry. |
| verdict | Verify the lease, digest, main ancestry, inclusion of every merge, complete test evidence and non-accept explanations. Call the existing acceptance recorder or append rejection or cannot-tell events. |

The recorder owns recovery after a lease expires or the plan changes during
judging. Return a changed piece to a restartable state. A failed HTTP request
must never be interpreted as acceptance. ctrl reads the next standing from the
export and keeps no local verdict ledger.

## Control evidence and ownership

The trusted supervisor adds `red_at`, `red_base` and `probe_ref` to the
verdict after the isolated run. It preserves the exact control commit in a
private evidence mirror at `refs/heads/red-control/<red_at>`. Its sole parent
is the tested main commit, recorded as red_base. Neither the branch nor the
commit coordinates enter the model's input. The recorder checks this reference,
the parent, different trees and main ancestry. It obtains the delivery URL
from the merge event.

A new start and its Claimed event publish together. The snapshot contains
requirements only. The worker comes from the claim's assignee. Freezing a
backlog member reuses its existing claim. A failed provision releases the
claim and voids its start in the same conditional publication.

The dedicated Fabric key authenticates the service for this route.
The old session key cannot authorize a piece verdict. The same deployment
switch guards the new writer and all legacy acceptance appends.
