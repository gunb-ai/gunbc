
## 2026-12-15 late: CI parse-lane fix + durable lane (reply msg_b00b54dc to msg_3d4aebc0/msg_5acb8c50)
- CI failed 6030680586d: parse_g0_tokens_remain in the two MOVE-repointed v2 consumers (import blocks had '.' separators). Repaired (29 lines) -> head 9362906056e43d0b7f95440f7e69ecf4ffb4fb3d (includes rustfmt of branch-owned native_cache_namespace.rs; pre-push rustfmt refusal was on my own file, resolved with rustfmt, not bypassed). All imported names verified present in witness. Addendum posted: issuecomment-7723673870. CI re-running (runs 49464379002 heal / 49464378918 v2-bootstrap).
- Reds remain sole-parent 6030680586dd (= head at cut time) — documented honestly in addendum; final re-cut at post-#17701 head.
- FLEET HAZARD (msg_5acb8c50): /tmp/wt-* deletions hitting others. My /tmp trees intact; durable copies at target/native-lane/{wt-native-src,reds,reds6} (gitignored target/ path, inside my worktree). Run heavy verification from the lane from now on.
