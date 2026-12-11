# namespace-reference-derived-closure: production witness handback rows

Node adhoc-6cb229d2-2e6 (namespace-reference-derived-closure), series
gunbc.plans.names_without_imports. Witness:
`dag/test/claim/namespace_reference_derived_closure_acceptance.dag`.

## AFTER battery (EXECUTED, this PR's tree, final head incl. regen)

Tree: branch session/still-cat-267-witness-production at head b3908d9272e
(code 88bf8ffb197, rows 9ca78339886, regen c24fc550014, sentences b3908d9272e),
tracked_dirty=0 at battery start and end.
Binary: `target/release/gunbc`, file sha256
21a8639e5ba921b5c92f67ca41417cbd14a68918b3fca5fd385f5667cdcc602c (own build of
this tree, `cargo build --release -p v1-compiler --bin gunbc`); the runner's
own freshness line printed beside every claim:
`binary fresh against this checkout's build slice ... (sha256:9370b196832f059cb91dd14cdf1213d7fe28710a2a1f06f85f80f7a55e0749c9)`.
Claim route: `gunbc test //test/claim/namespace_reference_derived_closure_acceptance:<fn> --source-root dag --source-root src/v2`.
14/14 HELD rc=0 (witness_rows.tsv, tag b3_*); wall ~= cpu (one core), load1 at
leg start 7.7-15.6 on a 96-core host. eval_steps match the pre-regen run
(962, 884, 1373, 1378, 875, 960, 1307, 954, 268059, 38934680, 38934702,
82830537, 21183520, 21221968) claim-for-claim — the regen changed no behavior.

RED control (EXECUTED): producer call removed from the inhabitance claim
(`assemble_occurrence_transport` call deleted; Assembled arm unreachable; plant
restored byte-identical to HEAD after) -> DID-NOT-HOLD outcome=Fail
eval_steps=247255, receipt wit_b3_inhabit_RED.out; accepted twin is the HELD
inhabitance row above, same binary.

## BEFORE (main 62e4cfb34c2, binary 1cce77b5b2c4f4597ae4a77924684b7f8d4d55c128df41f82b8263d55aa6e8a3, own build of 62e4cfb34c2 + 88bf8ffb197)

closing witness DID-NOT-HOLD rc=1 eval_steps=38926933 wall=205s (expect-red,
QuarantineProbeExpectRed); refuses_on_a_d HELD eval_steps=38927095;
discriminator HELD eval_steps=82825830 wall=318s; e HELD 21183520;
f HELD 21221968.

## Regen (EXECUTED)

heal_repair rc=0 (1067 s wall, load1 16.5 start / 24.7 end) then heal_check
rc=0 FixedPoint, seeded with the in-tree binary above. Diff: two files, four
deleted lines — the mirror's NoDagReachableNativeOccurrenceTransportProducer
enum arm + generated unit struct (generated, regen route, never hand-edited)
and the runner's dead total-match arm in the authored
src/v1/stage0/src/v1_interpreter.rs. Within dag/ and src/, git grep for the variant name now returns
exactly the two dissolution sentences (contract header, witness header) and nothing else; the only
other occurrence in the tree is this receipt paragraph itself.

## Distinct questions kept apart

Generated-provider demand and occurrence loss are NOT decided here; this
handback only dissolves the typed-unavailable admission premise for clauses
a-d (supplied transport at structural_binding_resolution_from_candidates + one
inhabited production route) and re-bases e/f observations on the ordinary
compile route. Producer memory bounding is namespace-reference-derived-producer-bounded
(still-crab-611), not this node.
