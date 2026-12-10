# Restoration item — investigation notes (measure-now rows; committed specimens land as the item's first commit AFTER #17701)

Measured 2026-12-10 on binary sha256 af66a3baf5c39a3c9a5498a70e7fc9b8b39d8c25ab0c756f5c253a53dfa48ed6 (release build of c57b6cd4f74; the merge commits are corpus/fixtures-only, build unaffected), tree head 8c161e4b215, command form:
`gunbc compile --output-dir <out> --source-root dag --source-root src/v2 --source-root fixtures/sk11_regression --entry fixtures/sk11_regression/<fx>.dag --target rust`, GUNBC_ROOT=$PWD.

## Specimen table (manager's 3 rows), EXECUTED

| row | subject | arms | now | after (expected) |
| --- | --- | --- | --- | --- |
| R1 fx_resto_r1_bare.dag | `s: String` with `import v2.std.text { String }` (bare-imported; declared type IS the structural v2.std.text.String = FreeMonoid<Char>) | qualified `std.algebra.Empty` / `std.algebra.Cons{head,tail}` | **REFUSE** `variant 'std.algebra.Empty' not found in type 'String'` 12:5 + `Cons` 13:5 | ACCEPT |
| R2 fx_resto_r2_explicit.dag | `s: v2.std.text.String` EXPLICITLY QUALIFIED | same qualified arms | **ACCEPT** rc=0 | ACCEPT |
| R3 fx_resto_r3_kernel.dag | `s: String` bare, NO import (kernel mint) | same qualified arms | **REFUSE** same two located diagnostics 8:5/9:5 | REFUSE (control) |

Decisive separation achieved: R2 accepts, so general qualified-arm pattern-identity is HEALTHY; the defect is specific to the BARE-IMPORTED type reference — its recorded reading loses the declaration identity and the subject is judged as kernel `String` (the refusal text `in type 'String'` is identical to R3's, which is the smoking gun: two different declared types reach the same subject reading).

Consequence for the claim instrument: R1 and R3 are INDISTINGUISHABLE by verdict/diagnostic today; the claim must read the declaration identity actually recorded on the subject's type reference (R1: v2.std.text::String declaration; R3: the kernel mint; R2 as accepted twin). Mechanism candidates to investigate when the item starts: the #17701 reference-census route in src/v1/04_env.dag (census type-declaration reading already records declaring-module + kind), or the emitted variant-pattern parent identity route. NOT yet chosen.

## Open-PR symbol search (per plan; owners named)

`gh pr list --search` over: text_representation_by_identity (0 hits), VariantNotFound (0), infer_patterns (0), resolved_reference_identity (0).
Adjacent-file owners from the standing ledger: #17640 (gunbai-bot, src/v1/04_infer.dag), #17663 (clever-tern-343, 04_infer/05_emit/05_emit_rust/04_emit_info), #17683 (tidy-wren-636, 00_core/02_parse/04_infer route B; owns caret identity), #17726 (gunbai-bot, v2 infer callback seeding — v2 route, not v1 b2 gate).
Text-boundary gate loci (seed reading candidates): src/v1/04_infer.dag:1556 (host-text vs code-point fold), :8761/:8861 (crossing refusals), :9435 (text_representation_by_identity, v1.compiler.infer_env). The b2 gate that turns the seed misread into the hard refusal traces to #17586's identity gate; the reading ITSELF is by spelling for a bare-imported type reference — restoration capability per rung_drop.text_boundary_identity_wall fifth population: "the resolver records declaration identity on a bare imported type reference".

## RED/CONTROL skeleton (item's first commit, after #17701 lands)

- RED: R1 fixture must ACCEPT (currently refuses, rows above).
- CONTROL: R3 refuses before AND after; R2 accepts before AND after (no-regression twin).
- Claim asserts recorded identity on the subject type reference per row, not compilation.
- Do not start before #17701 merges (manager sequencing).
