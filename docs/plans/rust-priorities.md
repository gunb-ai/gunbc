# Which Rust can go first?

[Filter the inventory](rust-priorities.tsv) by priority and set `test_lines` to zero for implementation work.
The snapshot covers 153 files at `88f6d60eabf`, including the divergent stage0 entry.
It excludes 203 generated files. The counts measure review scope. Actual savings depend on what survives verification.

| Priority | Source lines | First decision |
| --- | ---: | --- |
| P0 | 609 | Check 34 groups with no outside Rust reference. Start with the 139-line mock scan, then check public consumers of the 169-line declaration projection. |
| P1 | 6,617 | Check 101 groups referenced from tests alone. Start with cost partitioning and JSON rendering (560 lines). Keep live span measurements. |
| P2 | 15,251 | Compare with an existing DAG model. Start with compile-clean diagnostics and witness admission. Delete duplicate policy after checking both acceptance and refusal. |
| P3 | 38,752 | Fill missing behavior or establish who still needs it. Trace standalone witness binaries before porting them. |
| P4 | 39,786 | Keep early loading, host observations and enforcement working. Split out decisions only when a caller can run the replacement in time. |
| Separate test evidence | 66,550 | P1 rows with positive test counts cover harnesses, fixtures and inline tests. Preserve independent checks. |

## How to read a row

Each source line counts once. First take the exact P0 and P1 function spans, then test spans,
then the remainder of each P2–P4 range including comments, declarations and wiring.
The ranges are navigation aids. A priority describes the next decision for that area.
For example, the memory governor has separate entries for policy, sampling and enforcement.
A DAG file marked as context can describe the surrounding module only. Plans, growth records,
transport wrappers and evidence do not establish an equivalent implementation.

The scan used Rust syntax trees and treated test modules and test-gated items separately.
It started with unique non-test shell function names of at least seven characters absent from generated Rust.
It repeatedly removed functions referenced by production identifiers outside the candidate set,
then grouped connected survivors. A test hit anywhere in a group puts it in P1.
For remaining areas the table gives a sample reference or entry point where available.

This is a static screen. Names can collide. Public clients, generated strings, implicit trait calls,
platform configurations and macros need manual checks. Before deleting a group, check those paths,
exercise its consumer, and report handwritten and generated line changes separately.
