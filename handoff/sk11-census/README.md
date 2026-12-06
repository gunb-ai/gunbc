# sk11 census receipts (PR 2 / b1)

Executed census over the 5 std closures (nat, integer, algebra, float,
machine_constraints) plus the kernel-home probe, produced by the v1 frontend via
the measurement probe `census_over_std_closures` (typed_census_from_sources),
6203 rows. Gate binary (b1-era): sha256
6b96550caf277e92a2ad2c00f288e3b4f0e4faf580a3b0b285d7d7278323c499.
Measurement-only: not a claim, not on the required path.

Recount with: python3 recount.py   (from this directory)

Findings cited in the b1 PR body:
- (i)   non-home carried declaration with a kernel-spelled leaf: 0 across the
        5 closures (also 0 without any primitive filter) -> the identity rule
        flips nothing beyond fixtures.
- (ii)  bare kernel references reaching the bare-name arm: reproducible count
        from these receipts is 391 (String 198, Int 110, Bool 48, Map 23,
        Json 6, Char 6) under the split_identity=Unavailable filter over
        well-formed rows. The manager-accepted count of record for the same
        run is 1305 (String 569, Int 400, Bool 308, Map 18, Json 6, Float 4);
        its filter includes the malformed-tab rows this recount drops, so the
        two views of the same population differ by parse strictness. Either
        way: the arm is load-bearing and b1 leaves it intact (stated
        divergence).

Verbatim result on the committed receipts (kernel_spelling.dag from the same
base, eadc8c399b8):
  kernel spellings: 16: [Absent, Bool, Bytes, Float, Int, Json, List, Map,
  Optional, Present, Secret, Set, String, Symbol, Unit, Witness]
  rows parsed: 6203  malformed-dropped: 0
  (i)  carried declaration off its kernel leaf: 0 {}
  (ii) bare-name kernel refs on the bare-name arm: 391
       {String: 198, Int: 110, Bool: 48, Map: 23, Json: 6, Char: 6 -> Char has
        no kernel_spelling row; the 6 Char rows are on the list for the record,
        Char is not a kernel spelling under the committed table}
  full-path kernel refs with declaration=none: 0
