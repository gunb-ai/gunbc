# (b1) kernel-identity census receipts (measurement only, not a claim)

Produced by kernel_spelling_alias_census_probe_test.rs::census_over_std_closures
(typed_census_from_sources) over the std closures nat, integer, algebra, float,
machine_constraints. 6203 rows total. Executed on the (b1) gate binary
sha256 6b96550caf277e92a2ad2c00f288e3b4f0e4faf580a3b0b285d7d7278323c499.

Findings cited in the (b1) PR:
  (i)  non-home carried declaration with a kernel-spelling leaf collapsing to a
       primitive: 0 (also 0 without the primitive filter).
  (ii) references reaching the bare-name DeclarationIdentityAbsent arm: 1305
       (String 569, Int 400, Bool 308, Map 18, Json 6, Float 4) -> genuine bare
       kernel uses; that arm is load-bearing, left intact.
All 8 rust checkpoint rows (Int,Float,Bool,Unit,String,Bytes,Secret,Json) have a
std.kernel_spelling home, so the identity lookup flips no whole class.
