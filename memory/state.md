---
name: state
description: Live working state for the N7 seed-only-callable-builtin lane (PRs, readings, blocked items, harness)
metadata:
  type: project
---

N7 lane (node://adhoc-2c5ad2da-fc2; manager quiet-bear-113; measure via jolly-eagle-502). See [[n7-seed-only-builtins]] for the durable map.

**PRs MERGED:** #17411 (map_get/map_keys/flat_map/sort_by -> declared equivalents), #17422 (FinitePowerSet SuspectedCapabilityGap row), #17452 (qualified_name.dag single-unfold crossing + text.string_substring; cleared r16 wall string_length@:304), #17459 PR A (measured: body_lowering_fold:12085 to_string -> status_class_label_of_digit, consolidated with http_status_class_label over std.integer.int_to_decimal_string; merge 861afd6059bd), #17461 PR B (design-driven: operator_realization:371, literal_elaboration:376, http_semantics:138/158 via nat_to_int; merge 4c6d93ffecc head 04470092eb1).

**PR OPEN:** #17464 — per-name disposition ConcernSighting appended to integration_concern::roster_only_callable_fold_named_step_has_no_bindable_declaration; disposition kept Open (seven-named-step general repair = kernel-names lane boundary). Citation fixes pushed @ 9521bc26837 (module v2.compiler.service_realization for status_class_label_of_digit; PR B merge 4c6d93ffecc). Not stage0-mirrored -> no wet heal. Awaiting manager watcher.

**Readings (jolly, native route, ~90min fire->report):** r16 wall string_length@qualified_name:304 (cleared #17452). r17 wall `unbound_symbol @ v2:compiler/body_lowering_fold.dag:12085 token to_string` (record #17460; cleared #17459). **r18 @ 861afd6059b (record #17462, verify_row 46/0)**: ZERO to_string in driver rows = PR A cleared confirmed by measurement. **New wall `unbound_symbol @ v2:std/list_introduction.dag:81 token TypeNode` = IMPORT family (fierce's lane), NOT seed-only-builtin.** r19 fires after fierce's import PR.

**LANE STATUS: natural pause** — no seed-only-builtin stop currently located; author only on a measured stop. Ping when r19 scheduled; if r19 stops on checked_arithmetic/decimal/content_hash, bring manager the Int-to-decimal LAYER question (its users sit below std.integer, so int_to_decimal_string may not belong in std.integer) BEFORE code — never cut an edge into std.integer.

**Reading-17 key fact:** bare 3-arg `concat` (qualified_name:348) and `count` BIND natively (collection/text roster) with no .dag fn and no mint row. "no fn X => refusal" static rule UNSOUND. Do NOT open a concat/count sweep. Dropped branch session/snappy-seal-194-qualified-name-concat.

**Held (cycle-blocked, per manager):** Int to_string at checked_arithmetic:97,98; decimal:37,39; content_hash:410 — cannot `import std.integer` (cycle std.integer->{std.measure->decimal/checked_arithmetic, std.induction->checked_arithmetic, std.decl_ref->content_hash}). (c)-class stops reported not stubbed: parse_int, any/all (fold_lowering), flat_map/sort_by non-Int, split arity, sorted_map_keys, FinitePowerSet set_contains/set_insert/empty_set.

**Heal workflow:** editing a stage0-mirrored .dag owes mirror regen: `target/release/gunbc run --source-root dag --source-root src/v2 --entry dag/gunbc/heal_check.dag --function heal_repair` (~40min, rebuilds seed to FixedPoint; docs/runbooks/stage0-regeneration.md). MUST regen+commit locally (CI heal is READ-ONLY/report-only). Use a FRESH compiler (stale gunbc emits atom_identity_hash self-recursion into std_content_hash.rs). Rebuild gunbc: `CARGO_TARGET_DIR=$PWD/target CARGO_BUILD_JOBS=6 cargo build --release --bin gunbc`. ctrl-build shim forces CARGO_TARGET_DIR=/cargo-target unless overridden.

**Local emit+cargo-check harness:** `gunbc compile --entry <f>.dag --source-root dag --source-root src/v2 --target rust --output-dir /tmp/X` then `cd /tmp/X && CARGO_TARGET_DIR=/tmp/Xt cargo check --offline` -> "Finished"=green. NOT proof of native binding (seed blind to this class).
