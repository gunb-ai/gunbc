# ci-runner-variance — matched comparison of two attempts of run 49167074140

Intention: gunbc.plans pipeline_runs_in_seconds (`gunbc.plans::pipeline_runs_in_seconds`, piece `gunbc.planning.piece.pipeline_runs_in_seconds`, id `pipeline-runs-in-seconds`). Work item: node://ci-runner-variance. Investigation only — nothing changed, no PR.

## Run readability (checked first)
Run 49167074140 is **still readable**: run metadata present and full logs retrievable for both attempts (attempt 1: 283,596 B; attempt 2: 273,776 B). Logs have NOT expired.
Run = "witnesses" / PR #17852 `remote-compile-reuse-on-main` ("Restricted compile reuses the compiler build, on main (supersedes #17709)"), run_number 60383, event pull_request, head_sha `b7472d2b848206589790e96a993b7c1cee907456`.
- Attempt 1: started 2026-12-13T21:36:17Z on runner `srv3-11-1797197053-3140456`, cancelled 23:06:38Z.
- Attempt 2: started 23:07:27Z on runner `srv4-11-1797203128-4134504`, success 00:34:22Z (2026-12-14).
Cancellation actor/reason is recorded nowhere retrievable: no issue timeline events, no comments in the 22:30–23:30 window; the log carries only the runner-side `##[error]The operation was canceled.` (23:06:29.80Z), 47 s before attempt 2 began.

## Matched inputs (all equal across attempts — verified from both logs)
- Judged subject: identical checkout `HEAD is now at b1dfc35fe1 Merge b7472d2b848206589790e96a993b7c1cee907456 into 78cdf30e2be6a4d3bfef7bfa467342a205aaddec` (same merge ref).
- Workflow contract stamp paired: `running=8b09a9b18d5dc731 tree=8b09a9b18d5dc731` (both).
- Step list: 89 steps, names byte-identical (`diff` of step-name lists empty).
- Toolchain: `rustc 1.93.0 (254b59607 2026-01-19)`, aarch64-unknown-linux-gnu (both).
- Build env: `RUSTFLAGS=-D warnings`, `CARGO_PROFILE_DEV_DEBUG: 0`, `MALLOC_ARENA_MAX: 2`, sparse registry (both).
- Cargo cache: same primary key hit `cargo-ci-Linux-ARM64-4fba13b6c210761984cd99c86cf97be60a02972db5fff69eb52e9c7880ed844f` (both).
- Fast-lane decision: identical — `anchor=78cdf30e...`, classify `full_own`, identical changed-path list (`dag/extdeps/exec/command.dag`, `dag/extdeps/exec/program.dag`, `dag/extdeps/filesystem/filesystem_io.dag`, `dag/extdeps/tools/gnu_coreutils.dag`, `dag/std/content_hash.dag`, `dag/std/primitive_identity.dag`). Full build on both routes.
- Recorded build identities: host compiler `target/release/gunbc` **byte-identical** across attempts (`sha256:6b64aa732c5986340d4ef22bc9d48965c72371879a0a425f2bdfea393f1105a8`); `seed_sha256=a1be495b...` and `closure_identity=6b00af59...`/`96b9bf75...` identical; parse-compiler identity `0efc6d9997006c7c...` identical.
- parse-verdict restore: all 30 base-ancestor cache keys missed in BOTH attempts.

## Artifact differences
- **Uploaded artifacts: none, in either attempt.** The run has zero artifacts (`/actions/runs/49167074140/artifacts` → empty); `witnesses.yml` contains no `upload-artifact` step. So the only artifact evidence is the digests printed in the logs.
- **The emitted native-route binaries differ across attempts at equal recorded inputs** — this is the runner variance, and it is structural:
  - `gunbc-emitted-closure-src-v2-cli-compile-cli-dag`: a1 `e3b143be398c01d07b0e8462e89ce5034c64b64e1af8f1936716b435ed889cef` vs a2 `e9c8c3d4c8288af3fdc4740762dbff967bdd1ec32f80d1cd589eda30d0e7e603`, with the SAME `closure_identity=96b9bf75...` and SAME `seed_sha256=a1be495b...`.
  - `gunbc-emitted-closure-src-v2-compiler-source-root-eval-dag`: a1 `027f1404...` vs a2 `f23b4445...`.
  - Meanwhile the cargo-built host compiler is byte-identical across attempts. So the non-determinism is confined to the emitted (v2-native-route) products, and `closure_identity` demonstrably does not determine binary bytes — something that affects bytes is outside the identity model.
- Fast-lane cache state drifted between attempts (an Actions-cache input difference): `gunbc-materialization-fast-lane-ARM64-78cdf30e...` was ABSENT in attempt 1 (21:36) and HIT in attempt 2 (23:07) — another run published it in between; attempt 1 hit `...2dc1dd08...` instead. No route effect: both classified `full_own`.

## Paths
- Different machines/workdirs: `/opt/actions-runner/srv3-11/_work/gunbc/gunbc` vs `/opt/actions-runner/srv4-11/...`.
- emit-compile private probe roots embed pid+nanoseconds, unique per execution: `gunbc-emit-compile-3180739-1797198569498280340-0`, `-3224617-1797200120629080878-0` (a1); `gunbc-emit-compile-39874-1797205376457080617-0`, `gunbc-emit-compile-4156533-1797203876774566765-0` (a2).
- Divergence point: step "Walk parse-population reusing the nearest published ancestor's receipts" (`$RUNNER_TEMP/v2-native-cli-gen-one parse-population --compiler <identity> --reuse-from . --source-root dag --source-root src/v2`).
  - a1: env dump ends 22:51:16.289; next log line is the cancellation 23:06:29.805 — 15 m 13 s of zero output; post-cleanup `Terminate orphan process: pid (3283600) (v2-native-cli-gen-one)` (the only orphan kill in either attempt).
  - a2: env dump `##[endgroup]` 00:16:13.691 and the step's single summary line 00:34:12.084 are ADJACENT log lines — 17 m 59 s of the same zero output, ending successfully with `parse-verdict reuse: ancestor=none reused=0 miss_identity_absent=10865 miss_identity_mismatch=0 miss_entry_absent=0 miss_digest_unseen=0 miss_declared_refused=0`.

## What can be concluded
1. The attempts are matched on every log-recorded input (subject merge SHA, stamp, toolchain, env, cache keys queried, step list, fast-lane classification, seed/closure identities). No recorded input difference explains the different outcomes; anything that differed is outside what the log records.
2. Structural runner variance in the artifact sense: equal recorded inputs produced different binary_sha256 for the emitted v2-native-route binaries while the host compiler stayed byte-identical. The identity model (`closure_identity`, `seed_sha256`) does not pin the bytes it claims to identify.
3. The reuse route exercised by the Walk step had nothing to reuse on either attempt: `ancestor=none reused=0`, all 30 parse-verdict ancestor units cache-missed, 10,865 identity-absent misses — the full population was walked.
4. Attempt 1's termination was an external cancel (runner-side message; 47 s to attempt 2 start), not a step error; no in-log failure of any kind (`##[error]` appears exactly once, the cancellation).

## What cannot be concluded
- Whether attempt 1's Walk step was progressing or stuck when cancelled: the step emits no output until its final summary, so its in-flight log is structurally identical to the successful attempt's silence. The orphan-process kill shows the binary was alive at teardown, which does not distinguish productive work from a stall.
- The cause of the emitted-binary byte difference. The path-embedding hypothesis (srv3-11 vs srv4-11 workspace path, pid+nanotime probe roots leaking into rustc-embedded strings) is consistent with the data but unconfirmed — the binaries lived only in `runner.temp` and were never uploaded.
- Whether memory-envelope accounting differed between attempts: neither attempt logged a MEMORY RECEIPT for the subject steps (both show `user_work_scope: skip wrap into gunbc-user-work.slice (CiExempt)` and `memory-cgroup-bind: not requested`), so memory pressure is neither established nor excluded as an attempt-to-attempt confound.
- Who cancelled attempt 1 and why.

## Missing observation (named)
In-flight telemetry from `v2-native-cli parse-population` — per-unit/per-ancestor progress or receipt-ledger heartbeats — is absent in both attempts. That is precisely the observation that would let the cancelled attempt be classified (working vs stalled) from the log alone. A second missing observation: the emitted binaries (or a same-machine double-build digest pair) were never captured as artifacts, so the byte difference cannot be attributed beyond the digests printed in the logs.

Per the operator ruling (gunbc.design_ruling::work_is_reasoned_from_first_principles_not_measured_2026_12_06): durations above are descriptive of the two recorded attempts, not premises for any change; no fleet, timeout or scheduling recommendation is made (out of scope).

## Ticket premise check (origin/main)
The contracted ticket does not exist on origin/main: no node `ci-runner-variance` in `dag/gunbc/roadmap/roadmap_authority.dag` (which declares no inline nodes at all — nodes are derived via `plan_roadmap_nodes()`), no piece/plan carrier with that slug anywhere in `dag/`, and no `ci-performance` lane symbol. The parent plan `pipeline-runs-in-seconds` does exist (`dag/gunbc/planning/piece/pipeline_runs_in_seconds.dag`, `dag/gunbc/plans/pipeline_runs_in_seconds.dag`). The investigation was performed from the ad-hoc node's own statement of the deliverable; the roadmap ticket itself is missing from the authority.
