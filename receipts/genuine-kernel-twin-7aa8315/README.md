# Genuine-kernel twin: main vs merge-head 7aa8315 (declaration-identity-switchover / #17458)
- main binary: 293e97242a8  sha256 4712b15f3394556c...   (/tmp/sk11-main-target/release/gunbc)
- post binary: 7aa8315f0b8  sha256 f90eff0ac57e255e...   (/tmp/sk11-post-target/release/gunbc)
Both built clean from their committed tips (separate CARGO_TARGET_DIRs).
Command: gunbc compile --source-root dag --source-root src/v2 [--source-root fixtures/kq_eq_iso] --entry <x> --target rust --output-dir <x>
Scope: eq fixture (bare Int/Bool/String + home paths std.types.Bool, std.integer.Int, v2.std.node.String, std.host_text.HostText) and 5 std closures (nat, integer, algebra, float, machine_constraints).
Result: emitted output identical EXCEPT std_types.rs SecretValue (pub type SecretValue = std::string::String -> String; secret_of_text return) — the explained qualification change. Diagnostics identical across all six.
