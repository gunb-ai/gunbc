# Handback — node `execution-uncertainty-one-carrier` (S4a)

One carrier (`std.delivery`): `Answered{answer,running}` / `ProvenNotSent{cause}` /
`Uncertain{cause}`. Uncertainty is settled **only** by a readback
(`settle_by_readback`), never by re-sending a non-idempotent effect
(`may_resend_non_idempotent` is true on `ProvenNotSent` only) and never by a lease
running out (`Readback` has no expiry arm; no transition from expiry exists).
First consumer: `gunbc.compute.remote_build` `HostOutcomeUnknown`, re-attach routed
through `settle_by_readback` (slice #17669).

## Cited grep — what was inspected

Candidate census (every delivery-state-shaped coproduct arm across `dag/`):

```
git grep -nE "OutcomeUnknown|OutcomeUnresolved|NotSent|NotDelivered|Unreached|Undecodable|ReplyLost|Unknown\b" origin/main -- 'dag/**/*.dag' | grep -viE "plans/|roadmap/|rung_drop"
```

That grep is deliberately noisy — most `*Unknown`/`*Undecodable` members are parse/
domain unknowns (`ActWordUnknown`, `DimmUndecodable`, `BasisUnknown`…), **not**
deliveries. The ~21 genuine delivery-shaped candidates were triaged with the manager
into the families below (R2-write; secret/token mint; tailnet/delete/exchange/push/
print) plus a not-this-concept trio. The migrated set is exactly the modules the
three family branches touch (`git diff --name-only 9cdd7139b33..HEAD -- dag/`).

## RECONCILED — migrated onto the carrier AND the readback is implemented

| Sibling | Module | Readback | Witness |
|---|---|---|---|
| `HostOutcomeUnknown` (first consumer) | `gunbc.compute.remote_build` | re-attach answers settle the open delivery (`settle_by_readback`) | remote_build re-attach claims, #17669 |
| R2 object put | `gunbc.fabric.fabric_object_r2` | `put_fabric_object_r2` → `get_fabric_object_r2` fetch-back; matching bytes ⇒ PresentVerified, foreign ⇒ OccupiedByOther, unresolved ⇒ stays Uncertain | `workspace_checkpoint_instrument` 7/7 HELD (5c4569ab73c) |
| R2 head advance | `gunbc.fabric.fabric_storage_r2_head` | `r2_head_result_of(..., readback: FabricHeadRead?)` | R2HeadAdvance claims (family-1) |
| container delete (fenced) | `gunbc.fleet.printer_credential_migration` | `container_deletion_readback`: absent/other-etag ⇒ ObservedFinished, same-etag ⇒ ObservedRunning (fresh fence, never the stale etag) | `printer_credential_migration_witness` 6/6 HELD (264b9b91c8e9) |
| tailnet policy write | `gunbc.tailscale_tailnet_converge` | `tailnet_policy_read_back_after` wired into the run driver | `tailscale_tailnet_converge_witness` 4/4 HELD (264b9b91c8e9) |
| R2 token mint | `gunbc.cloudflare.r2_token_mint_run` | `r2_token_mint_readback` listing matched by token identity; a hit ⇒ "landed, revoke by id", never a credential | family-2 mint claims HELD (58343b12ec27) |

## CARRIED — migrated onto the carrier; uncertainty preserved; no readback yet

| Sibling | Module | Why carried |
|---|---|---|
| `R2PutVerdict` | `gunbc.cloudflare.r2_staged_transfer` | `Delivery<R2PutAnswer, NonEmptyStr>`; store answers are `Answered`, never-sent `ProvenNotSent`, lost reply `Uncertain`; the fetch-back reconciliation lives one layer up in `fabric_object_r2` |
| `OriginPut` | `gunbc.cloudflare.r2_origin_object` | `Delivery<OriginPutAnswer, OriginPutUnanswered>`; the `OriginPutRefused` fork split into transport-absent (ProvenNotSent) vs target 4xx (Answered) |
| `FabricBlobPut` | `gunbc.fabric.fabric_blob_r2` | `Delivery<FabricBlobAnswer, FabricBlobUnanswered>`; `landed` is a domain reading in `std.fabric_blob` (`Answered{Stored|Occupied}`) |
| `WorkspaceInstrumentCommit` | `gunbc.fabric.workspace_checkpoint_instrument` | process coproduct; head-advance step holds the family-1 `R2HeadAdvance` Delivery; **dangling** — only its witness calls `workspace_instrument_commit` (recorded, not deleted, per instruction) |
| secret container create / add-version | `gunbc.secret_provision_actuator` | `SecretContainerCreation = Delivery<...>`; `*may_be_retried` deleted (no production retry decision) |
| key provision standing | `gunbc.auth.approval_mac_key_provision` | `KeyProvisionStanding` = process steps; effect steps hold their `Delivery`; preconditions (mint/snapshot/pin) are steps, not deliveries |
| GCP IAM election | `gunbc.auth.gcp_iam_bootstrap(+_journal)` | one fn maps Delivery→journal mark (Closure/Refusal/NotSent/none); `NotSent` stays resolved & non-blocking, only `Uncertain` blocks; old journals read unchanged |
| fleet keypair mint | `gunbc.host.fleet_keypair_mint` | `FleetKeypairMintVerdict` = process steps; typed N carries public_line+fingerprint; only answered refusal is the store refusal; no-private-material invariant on new arms |
| slot exchange (strata) | `gunbc.serving.strata_checkpoint_transfer` | `Delivery<SlotReply,String>`; **dangling** (witness-only) |
| census-app exchange | `gunbc.instruments.github_app_acquire`(+acquisition) | `Delivery<...>`; POST that mints, no proven-not-sent path ⇒ no `ProvenNotSent` constructed |
| device push | `gunbc.auth.approval_apns_publish`(+redemption, request_submission), `extdeps.apple.apns` | `PushProviderAnswer` = APNs answers; `push_outcome_of_apns` ⇒ `Delivery`; `DevicePushSent/NotSent` deleted, record `{enrollment_id, delivery}`; `push_may_repeat = is_open` is the declared at-least-once policy |

## NOT THIS CONCEPT (with reason)

| Sibling | Reason |
|---|---|
| `SmproNotSent` | a lost read mutates nothing — not an effect, not a delivery |
| `OperatorProbeNotSent` | a prediction is not an effect |
| `SpareScreenOutcomeUnknown` | a prediction is not an effect |

## Red controls recorded

- Remote-build re-attach red (first consumer) — landed with slice #17669 (`d2e3360744c`); probes on `red-control/execution-uncertainty-one-carrier*`.
- Family 1 (#17689) — head `d7b8dc899b4`, clean binary sha256 `2cbbf877d604…` (`gunbc d7b8dc899b4`). GREEN 52/52 HELD (one process, 52 exact per-test-fn labels, never `:all`). RED probe `red-control/family1-one-carrier` @ `9f2c1803d72` (one commit on this head): `classify_r2_put` commit-ambiguous→`proven_not_sent` ⇒ `origin_put_classifies_stored_present_refused_and_unknown` DID-NOT-HOLD, other 51 HELD. v2-bootstrap + heal SUCCESS at `d7b8dc899b4`. (Receipt: #17689 comment.)
- Family 2 (held; opens after family 1 lands): fleet_keypair_mint + boot_medium_reader_key_mint no-private-material invariants + gcp election (a)/(b)/(c) outer-boundary controls — **to be re-run with a checkout-built binary at the family-2 opening head.**
- Family 3 (held; opens after family 2 lands): deletion 6/6, tailnet 4/4 (incl. `an_uncertain_write_settles_only_by_reading_the_policy_back`), strata 2/2, device-push red-controls (Undecodable/Unreached not a resend licence) redemption 6/6 / apns_publish 2/2 / request_submission 2/2 — **to be re-run with a checkout-built binary at the family-3 opening head.**

## Landing order

Slice #17669 (remote_build) → operator lands. Then family-1 (#17689, R2-write),
family-2, family-3 retargeted to main once the slice is in main so each shows only
its family diff and gets v2-bootstrap. Families do NOT reference each other; each
descends from the slice.
