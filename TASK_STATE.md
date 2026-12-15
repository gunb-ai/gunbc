
## 2026-12-15 late: CI parse-lane fix + durable lane (reply msg_b00b54dc to msg_3d4aebc0/msg_5acb8c50)
- CI failed 6030680586d: parse_g0_tokens_remain in the two MOVE-repointed v2 consumers (import blocks had '.' separators). Repaired (29 lines) -> head 9362906056e43d0b7f95440f7e69ecf4ffb4fb3d (includes rustfmt of branch-owned native_cache_namespace.rs; pre-push rustfmt refusal was on my own file, resolved with rustfmt, not bypassed). All imported names verified present in witness. Addendum posted: issuecomment-7723673870. CI re-running (runs 49464379002 heal / 49464378918 v2-bootstrap).
- Reds remain sole-parent 6030680586dd (= head at cut time) — documented honestly in addendum; final re-cut at post-#17701 head.
- FLEET HAZARD (msg_5acb8c50): /tmp/wt-* deletions hitting others. My /tmp trees intact; durable copies at target/native-lane/{wt-native-src,reds,reds6} (gitignored target/ path, inside my worktree). Run heavy verification from the lane from now on.

## 2026-12-15: #18051 round-3 (P3 discovery admission) — heads ece79bc0cfe, 08f122ebc37
- Review msg_3557212c: P1,P2,P4 + 75/75 ACCEPTED; blocker P3 only: discovery admission — supplied excluded_from_discovery:true, no frontier row matches new witness path.
- Fix: file-grain WitnessExclusionRow (OfflineLocalRecipe) in gunbc.ci.ci_layer_roots.witness_exclusion_frontier for native_cache_measurement_preconditions_witness.dag (reason+dissolution honest); consumer claim witness_field_access_wet_falsifier_consumer_holds DERIVES via witness_row_excluded_from_discovery; runner_move_discovery_note(1) rewritten.
- Collateral: dag/gunbc/witness/witness_execution_class.dag bare fold_list call -> explicit import std.algebra { fold_list } (08f122ebc37). PROVEN PRE-EXISTING-BROKEN: census :all UNOBSERVED ClosureDiagnostics at MAIN too (mainb binary, receipt lane/censusmain.txt). At my head fold_list fixes -> claim EXECUTES; remains DID-NOT-HOLD on [expectation-frontier] 2 sites/60 dispatches undeclared (Filesystem.List=54, Filesystem.Read=6) — pre-existing claim-side gap, census claim never executed anywhere; report honestly, not credited HELD.
- Battery at 08f122ebc37 (bin 51033e492c…, lane/bin/p3f): module :all 75H/0D/0U wet; deferral-freeze :all 18H/0bad; reconciliation :all 14H/0bad; census 0H/1D (above); consumer //v2 witness_admission native-route runs IN FLIGHT (native test route is the correct route for src/v2 claims; GITHUB_SHA set).
- Lane: all heavy runs from target/native-lane (wt-native-src@head, wt-main@origin/main, bin/{p3,p3f,mainb}); /tmp superseded.
- pkill SELF-MATCH BIT AGAIN (pkill -f pattern that's in own cmdline) — always bracket patterns.

## 2026-12-15 round-3 FINAL: head 584bdc646ef sent for re-review (msg to keen-otter; receipt issuecomment-7726616073)
- Derivation claim HELD 18705; module :all 76H/0/0; deferral-freeze 18H; reconciliation 14H. Bins: 296bf10319bd@584bdc646ef, 51033e492c50@08f122ebc37, mainb@8a048796ce (main control: census UNOBSERVED pre-existing).
- Census residual DNH pre-existing (expectation-frontier Filesystem 54/6) — disclosed, not credited, not fixed.
- src/v2 consumer claim native-route refuses pre-claim — disclosed; merry-bat asked (msg_a1846f2e) for canonical instrument.
- Awaiting: keen-otter re-review; merry-bat answer; #17701 (still OPEN).

## 2026-12-15 discrimination (merry-bat method): src/v2 native route broken module-wide
- Sibling non-derived label same signature: ACQUISITION-REFUSED extdeps/cloud/gcp/gcp.dag body_lowering_reason_interface_member_unmodeled pre-selection, 0 driver rows. Pre-existing, not my edit. Addendum issuecomment-7727380092; merry-bat informed.
