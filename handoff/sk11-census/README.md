# sk11 census receipts (PR 2 / b1)

Executed census over the 5 std closures (nat, integer, algebra, float,
machine_constraints) plus the kernel-home probe, produced by the v1 frontend
via the reference-census instrument (compile_dag_diagnostic_census path,
measurement on). Each census_*.txt is one closure's structured census output;
census_summary.txt is the per-closure refused/rows count; census_probe*.txt are
the kernel-home probe rows.

These back the b1 claims:
- (i) references carrying a non-home declaration with a kernel-spelled leaf: 0
  beyond fixtures -> nothing flips primitive->named from the identity rule.
- bare kernel references still reaching DeclarationIdentityAbsent by name:
  1305, kept on the existing arm (declaration-identity-switchover's population).
- full-path kernel-spelled references with declaration=none: 0 -> the two
  dead emitter rows in b1 are provably dead.
