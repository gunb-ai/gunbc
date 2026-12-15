# Work notes — witty-pike-887 (digest-batches leaf)
Updated: 2026-07-16T12:58Z (UTC). If you are a resumed me: read top to bottom before acting.

## TASK
(Active) digest-batches leaf assigned by bold-eagle-238: node `compute-digest-batches-non-tail-effectful-self-recursion-is-inexpressible` (rn_DOHPB0DFQIOVNJ3KFGHOG5EFLF), filed by gunb-ai/gunbc#18054 (merged 108e7933); row `dag/gunbc/roadmap/roadmap_authority.dag:~15100-15120` (owner language-integrity, project v2-compiler-live). Contract: RED = bounded direct-module compile on main (`gunbc compile --entry dag/gunbc/compute/work_provider_local.dag --source-root dag --source-root src/v2 --target rust --output-dir <dir>`) answers exactly ONE blocking diagnostic, `error[dag/gunbc/compute/work_provider_local.dag:440:1] effectful declaration 'compute_digest_batches' calls itself outside tail position`; GREEN = same route, no blocking diagnostic, after a rewrite that keeps batching semantics (digests in path order; NO second batching path; NO widening/softening of the refusal — out_of_scope, fail_closed). Evidence: main-vs-head compiles each with binary `--version`, sha256, CARGO_TARGET_DIR (private target named in every row); behavioural controls executed (batched vs non-batched equality on a real corpus incl. 200/201 boundary, empty corpus, refusal in a later batch) with per-claim `HELD outcome=Pass`, 0 unobserved, exit status on its own line; sibling scan bounded git grep stating pattern+revision, no census; mirrors: NONE for this module (git ls-files shows only the .dag) → no heal_repair needed. PR names node+leaf in title/body, cites by symbol (module.path::decl); don't merge, don't request acceptance, don't touch srv1/CI/budgets; report PR head to bold-eagle-238; if the fix needs a language change, STOP and tell manager first. Manager also REQUIRES (msg_781e34a0): state how `List` concat realizes (v1 interp AND emitted Rust); if `concat(acc, head)` copies the accumulator, pick a non-copying shape; name the choice + reason by symbol.

(Standing) #18063 impl leaf: HELD, no pushes; sunny-eagle-345's #18077 carries that node (I do NOT close #18063; don't touch its red refs). #18071 planning leaf: APPROVED at ae1567cb211dbbb7674f28204adb598ec6e70f48 — DO NOT PUSH anything to session/witty-pike-887-planning; acceptance only after merge + red-control probe on the merge commit, when manager says. Never merge anything myself.

DONE:
- #18071 finished (head ae1567cb211, APPROVED by manager, FROZEN; acceptance waits merge+probe). #18063 HELD for sunny-eagle-345's #18077 (don't touch; I don't close it). Handover delivered & adopted. Exit-status finding closed reader-side.
- digest lane: branch session/witty-pike-887-digest-batches; HEAD NOW = 777af7948f3c83aadad2d49f682e4c045d618714 = ONE fix commit (4df728fe79f) + merge origin/main (336179db011, contains seed-fix 2e765e82696 fixed point). Files changed vs main by my commit: dag/gunbc/compute/work_provider_local.dag (accumulator rewrite), dag/test/claim/compute/digest_batches_batching_wet_witness.dag (NEW, 5 wet claims), dag/gunbc/ci/ci_layer_roots.dag (WitnessExclusionRow LocalRepoWetLane + reason + excl_local_repo_wet_dissolve), src/v2/workflow/local_repo_wet_terminal.dag (5 WetScheduledClaim entries in local_repo_wet_schedule).
- Fix shipped: fn compute_digest_batches_from(directory, paths, accumulated: List<Digest>) -> SubjectDigestsReading (self-call is the arm's FINAL expression, accumulator param concat(accumulated, head), refusal short-circuits); compute_digest_batches = one-line delegation with accumulated: []; public signature + callers (work_provider_local:573, restricted_compile_serve:996/:999) unchanged. Chunking (take_prefix/skip 200) exists once.
- RED recorded (main 5a67ea6fd8e): binary VERSION gunbc 5a67ea6fd8e…, sha256 7af3949b8866c94d061c04db98c971daad97c78f6e5ab063f71299808370fc1f, target /session-home/witty-pike-887/cargo-target-digest-main-5a67ea6; `$B compile --entry dag/gunbc/compute/work_provider_local.dag --source-root dag --source-root src/v2 --target rust --output-dir /tmp/red-out`; EXIT=1; "1 blocking error(s), 21889 advisory"; single blocking row error[...work_provider_local.dag:440:1] effectful declaration 'compute_digest_batches' calls itself outside tail position (log /tmp/red_direct.log).
- Behavioural pair EXECUTED at head 777af7948f3 (job jc6277cc4; log /tmp/claims4.log): `$B test --wet //test/claim/compute/digest_batches_batching_wet_witness:all` with binary VERSION gunbc 777af7948f3c83aadad2d49f682e4c045d618714, sha256 7e3c222849869334e8b27a589502922766e53af83edabd4c4dd75ec2e6a84162, CARGO_TARGET_DIR=/session-home/witty-pike-887/cargo-target-digest-head-777af79 → 5 HELD outcome=Pass lines (5-file, exact-200+empty-tail eval_steps=46173, 201-boundary eval_steps=50239, empty 626, later-batch refusal 9934), summary "5 claim(s): 5 held, 0 did not hold, 0 unobserved", CLAIMS_EXIT=0. Frontier receipt printed: "[expectation-frontier] 3 site(s), 665 dispatch(es) undeclared: Filesystem.Write=655 shell.Mktemp.Dir=5 shell.Remove.RecursiveForce=5" (documented in witness header; instrument tally, not a failure - see dag/test/claim/expectation_frontier_witness.dag).
- Cost-shape answered with symbols (interp stage0::v1_interpreter::Value::List(Rc<RrbVector<Value>>) at src/v1/stage0/src/v1_interpreter.rs:1289; emitted src/v1/runtime_rust.dag:12 im Vector alias, rc_list_concat :1096, append_persistent :413 ONE APPEND RULE, LIST_CONCAT_ELEMENTWISE_MAX=4096; precedent flex_walk_charges).
- Sibling scan: pattern+revision recorded (5a67ea6fd8e; 9251 files, 77957 decls, 5 hits; only compute_digest_batches non-tail).
- Trace + earlier messages all sent (MSG_DIGEST_TRACE.md etc.).

RULED OUT:
- Do NOT soften/widen `EffectfulSelfRecursionUnrealized` (src/v1/00_core.dag:883, raise at 05_emit_rust.dag:18506) nor add ambient/fallback arms — row out_of_scope, fail_closed.
- Main's TRUE shape is NOT a let-initializer: it is the nested match (self-call in inner scrutinee; see DONE trace). The earlier summary text (`let rest = ...` with `head` free) was a misread; use `git show HEAD:dag/gunbc/compute/work_provider_local.dag` lines 440-451 verbatim (440 fn decl; 442 `if count(paths) == 0 {`; 443 `SubjectDigestsRead { digests: [] }`; 445 `match compute_digest_batch(directory: directory, paths: take_prefix(paths, 200)) {`; 446 Refused arm; 447-450 inner `match compute_digest_batches(...)` with `concat(head, rest)`; 451 closes).
- A self-call in a `let` INITIALIZER is NOT tail for `v1.core::expr_has_non_tail_self_call` (src/v1/00_core.dag:2500-2502 visits let_value in_tail=false) → it would still refuse. Tail position = arm body final expression / if branch / block last statement (00_core.dag:2498-2518). is_tco_candidate (src/v1/05_emit.dag:2031-2047) is a DIFFERENT predicate that does treat a let-init as tail candidate — don't confuse them; the refusal uses expr_has_non_tail_self_call.
- RED compile WITHOUT `--output-dir` fails arg-parse (EXIT=2, "required arguments were not provided: --output-dir"); always pass `--output-dir`.
- Do NOT run heal_repair/heal_check while based on 5a67ea6fd8e (seed `qualify_borrowed_type_names` break since #17701; fixed on main by #18093 at 2e765e82696, which is now a CONFIRMED fixed point, mirrors=181 artifacts=11 — heal drift on branches containing 2e765e82696 is your own). My leaf needs no mirrors at all; if I ever need regen, merge main ≥2e765e82696 first. Approved branches (#18071 etc.): do NOT merge main unless manager asks.
- `gunbc test` exits 2 on all-UNOBSERVED (my earlier "exits 0" was a harness/pipe misread); always capture `EXIT=$?` directly after the process, never via `tail`/pipe status; read full output (no `tail -1` counting).
- Shared/other-session targets forbidden; every evidence run prints `$B --version` + sha256 first and the version must equal the tested commit.

OPEN:
1. GREEN compile at head 777af7948f3 IN FLIGHT (job jedf362a3; binary 7e3c2228…; --output-dir /tmp/green-final; expect 0 blocking rows; earlier runs of this route spent ~25 min in compile.emit because unlike main's early refusal it must actually generate; if it exceeds ~40 min investigate rather than assume).
2. Then run hermetic enrollment checks: gunbc test //test/claim/witness_exclusion_reconciliation:all (and if cheap //test/claim/exact_witness_admission:all) at head binary; per-claim HELD lines + EXIT.
3. Fill /tmp/PR_BODY_digest.md evidence (RED block DONE above; GREEN block; claims block; enrollment paragraph; note base merge of main incl. 2e765e82696; no mirrors/heal needed - state why). Open PR (title/body name node+leaf; symbol cites). Do NOT merge. Push branch; report head to bold-eagle-238 with evidence; do NOT request acceptance.
4. Await manager gates for #18071 merge (needs #18077 merged + heal/v2-bootstrap green on merge ref) and #18063 closure after sunny's carry-over comment.
1. Apply the fix in the digest worktree: move the recursive call from the inner-match SCRUTINEE (:447) to the arm's tail. Target shape (keeps batching semantics + effect order; NO let-init recursion):
```
fn compute_digest_batches(directory: String, paths: List<String>) -> SubjectDigestsReading {
  if count(paths) == 0 {
    SubjectDigestsRead { digests: [] }
  } else {
    match compute_digest_batch(directory: directory, paths: take_prefix(paths, 200)) {
      SubjectDigestsRefused { detail } => SubjectDigestsRefused { detail: detail }
      SubjectDigestsRead { digests: head } =>
        let rest = compute_digest_batches(directory: directory, paths: skip(xs: paths, n: 200));
        match rest {
          SubjectDigestsRefused { detail } => SubjectDigestsRefused { detail: detail }
          SubjectDigestsRead { digests: rest_digests } => SubjectDigestsRead { digests: concat(head, rest_digests) }
        }
```
   → NO: let-init recursion still refuses. Correct shape = recursive call is the arm body's FINAL expression, with the concat applied after: use a nested match on the recursive result where the arms are the final expressions (main already does this!) — wait, main's inner match SCRUTINEE is the call itself; that's the defect. Correct rewrite: accumulate with an explicit helper is NOT allowed (second batching path). Use the tail idiom: `fn compute_digest_batches(...) { if count(paths) == 0 { SubjectDigestsRead { digests: [] } } else { match compute_digest_batch(...) { Refused => ..., Read { digests: head } => compute_digest_batches_accumulate(directory, skip(...), head) } } }` — BUT that adds a helper fn (allowed? it is the SAME batching path, parameterized by accumulator; the row says "no SECOND batching path" = no duplicate chunking logic; an accumulator-threading tail helper reusing take_prefix/skip would duplicate chunking → prefer NO helper). DECISION: single-function tail-accumulator rewrite — change signature? Signature is pinned by callers (compute_source_manifest). So the accepted shape: recursive call as the arm's final expression returning the FINALIZED value requires concat BEFORE the tail call → concat(acc, batch) accumulator param again needs signature change → NOT allowed. Therefore the shape must be: recursive call in tail position whose arms directly construct the result; the ONLY way to concat in path order without a new param is to have the recursive call be in tail position and let the OUTER frame apply concat — impossible without a param. RESOLUTION (decide with evidence, not in this note): inspect how `v1.core::expr_has_non_tail_self_call` treats a call inside match ARMS when the arm body is the final expression of a nested match (tail=true propagates through arms and if-branches, 00_core.dag:2498-2508) — i.e., the accepted spelling is likely: outer match on first batch; Read arm → inner match on the RECURSIVE call is fine ONLY if the call is not the scrutinee; so bind via the arm's tail: `SubjectDigestsRead { digests: head } => ...` where ... is `compute_digest_batches_with(...)` (needs accumulator) OR restructure to a bottom-up walk: recurse on the SUFFIX first (tail call, result returned unchanged) and then concat requires post-processing → the genuinely inexpressible bit. NEXT ACTION: check the bmc_first_contact_reading::bmc_fold_row_readings (:2404-2415) shipped shape — it threads the accumulator (`concat(acc, [row])`) as a PARAMETER and passes the result through in tail position. It is a private helper of a public entry. So the fix = add accumulator-threading to a private tail-recursive helper (SAME single batching path: only compute_digest_batches chunking, helper takes remaining paths + accumulated digests) and have compute_digest_batches delegate to it (tail call, no post-processing). Verify caller sites of compute_digest_batches (grep the module) keep signature; keep effect order (read current batch, then recurse only when the batch was Read; refusal short-circuits with the same detail).
2. Commit; build head binary into `/session-home/witty-pike-887/cargo-target-digest-<sha>` (seed `cp -al` from cargo-target-digest-main-5a67ea6); GREEN compile same route (expect 0 blocking; capture EXIT line; also confirm the emitted Rust for the function if emitted).
3. New claim file under dag/test/claim/ (name e.g. digest_batches_batching_witness.dag) executing, on a real on-disk corpus via std.resources.Filesystem writes + a real sha256sum (env_absolute_program): batched vs one-batch `compute_digest_batch` equality over the same paths; 200/201 boundary; empty corpus; a refusal appearing in a later batch (unreadable path) yielding the SAME SubjectDigestsRefused detail in both shapes. Follow precedents in dag/test/claim/compute/ (or the nearest effectful-exec claim, e.g. dag/test/claim/effectful_item_kind_collapse_witness.dag uses gunbc.compile_census_probe for compile-class controls). Run with the head binary; full output; per-claim HELD lines, 0 unobserved, `EXIT=$?`.
4. Open PR (title/body name node+leaf; symbol cites; cost-shape paragraph; sibling scan pattern+revision; note the red-control is the row's own compile; no mirrors/heal needed and why; v2-bootstrap/heal CI status quoted); report head + evidence to bold-eagle-238; keep this file current; do NOT request acceptance.
5. Await: manager gates for #18071 merge (seed fix LANDED 2e765e82696 → gates now (2) #18077 merged, (3) heal+v2-bootstrap green on merge ref); #18063 closure after sunny-eagle-345's carry-over comment.

STATE:
- Worktrees: digest `/home/briansrls/.worktrees/gunbc/witty-pike-887-digest` @ 5a67ea6fd8e (branch session/witty-pike-887-digest-batches, CLEAN, no commits yet); planning `/home/briansrls/.worktrees/gunbc/witty-pike-887-planning` @ ae1567cb211 (FROZEN, clean); impl `/home/briansrls/.worktrees/gunbc/witty-pike-887` @ 753a13dd5a9 (FROZEN).
- Binaries/targets under /session-home/witty-pike-887/: cargo-target-digest-main-5a67ea6 → `7af3949b8866c94d061c04db98c971daad97c78f6e5ab063f71299808370fc1f` (= 5a67ea6fd8e, the RED binary); cargo-target-18071-ae1567c → 9820ccddda23…; cargo-target-18071-e33b316 → 6cc17a1853…; cargo-target → b5a1d8288d… (= 753a13dd). Build cmd: `CARGO_TARGET_DIR=<dir> CARGO_BUILD_JOBS=24 cargo build --release -p v1-compiler --bin gunbc` (~8 min seeded).
- Red log at /tmp/red_direct.log (87202 lines; blocking rows at lines 12-13 and the tail summary).
- Message files live in /home/briansrls/.worktrees/gunbc/witty-pike-887/ (MSG_DIGEST_TRACE.md, MSG_EXIT_STATUS.md, WORKING_NOTES.md main copy). Send: `dashboard-message send --to parent --body "$(cat file)"`; on curl-28 retry ≤3 × 25-30s; NEVER send a bare continuation token.
- Pre-push hook runs `cargo fmt --all --check` (only if committed files match **/*.rs). Disk ~93% used (126G free). Old targets can be pruned if space tightens (keep the 3 recent ones).
- CI note: #18071 heal red = inherited seed break at that head (reviewer confirmed); gates will re-run on the merge ref.


## digest lane (TASK A) - registration ruling answered, head 955cc9dd99e

Manager msg_d0b7ad46: (1) GREEN as claimed accepted (residual UInt8 ambiguity is
pre-existing, manager raises with stern-ant-257; I do NOT file it). (2) main merge
at 336179db011 kept. (3) STOP CI registration; answer (a)/(b) by EXECUTED check.

Executed answer (witness present in the corpus, BOTH registrations removed),
binary gunbc 777af7948f3c83aadad2d49f682e4c045d618714 (sha256
7e3c222849869334e8b27a589502922766e53af83edabd4c4dd75ec2e6a84162):
  //test/claim/witness_exclusion_reconciliation:all        14 held  / 0 fail / 0 unobs
  //test/claim/wet_hermetic_equivalence_witness:all         1 held  / 0 fail / 0 unobs
  //test/claim/exact_witness_admission_witness:all         21 claims: 19 held, 2 DID-NOT-HOLD
  //test/claim/required_lane_claim_agreement_witness:all    6 claims:  4 held, 2 DID-NOT-HOLD
The same 4 claims fail on a tree WITHOUT the witness (oidc worktree, tree
ef3ef509a0f, same binary) => pre-existing, guard-neutral. So (a) NO guard refuses
without the WitnessExclusionRow; (b) NO guard refuses without the WetScheduledClaim
entries. Both removed, comment block updated; both CI files byte-identical to main
(diff 0 lines vs merge-base AND vs origin/main tip).
Commit 955cc9dd99e "test(digest): drop wet-lane enrolment..."; pushed.
PR diff = 2 files (work_provider_local.dag +31/-6, new witness +213/-0).

Evidence re-run at the pushed head with a head-matched binary:
TARGET /session-home/witty-pike-887/cargo-target-digest-head-955cc9d
VERSION gunbc 955cc9dd99e6c3d606d14b862af079b5dd71bf89
SHA256  ae6ac883fbeca1d5a2f8e9f8b21a3e0406473bb7ad6c5082d80df60a0cc9144b

## TASK B (stern-ant-257) - oidc UInt8 qualification

Branch session/witty-pike-887-oidc-uint8-qualification off origin/main
(6cdb36b92ca = #18095), worktree
/home/briansrls/.worktrees/gunbc/witty-pike-887-oidc, commit ef3ef509a0f.
8 sites, all `List<UInt8>` -> `List<std.integer.UInt8>` (grep `UInt8` = exactly 8
lines: 692,709,719,731,735,741,745(x2),779): data DerOctets::octets,
::der_tlv, ::der_integer, ::der_sequence, ::der_bitstring,
::der_rsa_algorithm_identifier, ::der_rs256_public_key, ::rsa_public_key_pem.
UInt8 NOT added to the import list (import gate refuses net-added names).
Precedent for the spelling: dag/test/claim/random_bytes_csprng_witness.dag:10
`List<std.integer.UInt8>`, dag/test/claim/machine_word_witness.dag:9 (states the rule).
Witnesses admitting the module: //test/claim/google_oidc_verdict_witness,
//test/claim/auth/auth_store_seal_witness, //test/claim/roadmap/roadmap_dashboard_instance_witness.
RED (main, same route) already recorded: /tmp/uint8_main.log at 5a67ea6fd8e,
1 blocking, 6210 advisory, exit 1, 458s.


## 2026-12-15 ~19:00Z state refresh

LANE A #18097 (digest leaf) — HEAD 89747469ac9ebeb854d0c8b3dc321471bf8bd90e, branch session/witty-pike-887-digest-batches, PR #18097 MERGEABLE.
- 2 files only; no comments added. Witness module test.claim.compute.digest_batches_emit_and_order_witness (9 claims: 5 wet order + 4 emission/red-control).
- RED recorded at main 05af3d30657 (binary cargo-target-main-05af3d3, sha 25b4961a79): exit1, 1 blocking, 21814 advisory, span dag/gunbc/compute/work_provider_local.dag:369:1.
- GREEN at head (cargo-target-digest-head-r3, sha ded7aa4616): 0 class occurrences, 1 blocking (UInt8 pre-existing), 21814 advisory, GREEN_EXIT=1, 46m49s.
- CI at head: heal pass 33m21s (run 49603268537), v2-bootstrap pass 25m53s (run 49603268436).
- Head + all evidence SENT to manager (msg_1a187888). Awaiting review; do not merge.

LANE B #18071 re-expression → PR #18108 (created). Head 71455ac6202b2c510fbe42a90570e0e5647d4283 = 5c29bf52da2 (3 files) + merge origin/main fae2e2bd8b9. Files: dag/gunbc/planning/piece/symbol_index_declaration_identity.dag (new), dag/gunbc/planning/plan_identity.dag (+1 row rn_AG0D1S90K5GEQ6YVEUZTL28WPW owner namespace), dag/gunbc/planning/piece/namespace_unique_on_chain.dag (+import,+needs). Zero comments. needs: [] as ruled; census_data_item_decl changes() omitted (#18077 unmerged), stated in body.
- Witnesses at head (binary cargo-target-planning-71455ac6, sha 840a145e22): piece_witness 17/17 exit0; projection_witness 8/8 exit0; roadmap_identity_witness 9/9 exit0; roadmap_intention_binding_witness 6/6 exit0. Per-claim HELD rows in PR body.
- Needs-less leaf: no refusal (the_whole_plan_is_admitted Pass eval_steps=3570951).
- check_refusals probe: changes() on a decl absent from main is NOT refused (17/17 held with probe line added; probe reverted). Reported as planning-finding candidate.
- #18071 closed as superseded (comment names #18084 + identity carried).
- Head + evidence SENT to manager. CI pending (heal, v2-bootstrap) — check later.

LANE C UInt8 PR — DROPPED by manager ruling (a); handed to stern-ant-257 with my measurements. Do not open.

Bound ctrl work item: applying-a-non-callable-data-value-refuses-at-its-own-occurrence — implementation carried by sunny-eagle-345's #18077; no acceptance request from me until that lands and manager decides.

Targets kept: digest-head-r3 (head), main-05af3d3 (RED), planning-71455ac6 (head), digest-head-777af79 (guard-evidence binary). Disk 97% (66G free).
