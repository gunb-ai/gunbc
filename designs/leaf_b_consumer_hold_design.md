# leaf (b) design: the bounded door holds every resolve_in_context consumer
node namespace-reference-derived-producer-bounded (rn_P4WR8PZ5D6W4TMR1RZ7G87416F), compiler-core leaf (b).
Author: royal-ibex-569. Reads at origin/main 96ded628402 unless marked EXECUTED. Sibling: still-crab-611's leaf (a) = PR #18017 (door: resolution_context_of_importer_roots_and_census_roots, CensusTree carried by HomeModuleCensusParsed, home_module_census_read; claim v2.test.claim.name_resolve.bounded_context_census_entries, 8 legs, 5 rows in).

## What the door is (parsed, #18017)
resolution_context_of_importer_roots_and_census_roots(lm, importer_roots: FreeMonoid<NormalizedTree>, census_roots: FreeMonoid<CensusTree>, index, active_roots, policy): importer side fills entries via normalized_tree_roots_to_binding_sources; census side via census_tree_binding_source {root, import_bindings, record_declarations, resource_declarations}. Both enter the SAME fill route (symbol_index_fill_module_roots); membership decided by the caller.

## What census entries drop (parsed, normalize.dag 680-790)
- fn decl -> signature-only Arrow; params/return folded exactly as the full fold (body expressions dropped).
- data decl, test fn decl -> parse shells kept UNLOWERED (graft keys by keyword-then-ident edge; values/bodies never entered; non-members contribute no TestCodeIndex rows).
- service/resource decl -> shell + body_lower_service_decl / body_lower_resource_decl (realization facts kept).
- everything else (module spine, type, variant, record, IMPORT AND ALIAS declarations) -> full fold unchanged.
- import_bindings (AliasBindingRow) + imported_modules captured from the parse tree; type_declaration_modifiers from the parse nodes; well_formed gate identical.
=> the ONLY drops are fn/test-fn body expressions and data values. Every declaration-level fact a consumer can read from an index entry survives. normalize_census refuses retention through admit_retention_free exactly as the full route.

## Consumer map (resolve_in_context consumers at current main; 33 files, 23 claim files, 28 non-comment call sites; #17984 baseline: 22 files/21 direct cells at e9614f74d9b)
A. src/v2/compiler/name_resolve.dag (declaration + internals)
   - closure_declarations_demand (name_resolve): reads ONLY shared.roots.roots (importer side). Census roots never enter roots (they enter only symbol_index) => closure demand is bounded by construction. leg: bounded_total < full_total preserved with closure_declarations Present vs Absent (the module_graph:870 comment says it short-circuits on Present; both arms must answer identically).
   - subject_member_kind_channel -> ResolvedTree.member_kinds -> compile validate_then_compile mandatory_tag gate: door-grain link EXECUTED BY NO CLAIM (guarantee_stall member_kind_door_binding_executed_by_no_claim_stall; door-grain control refused member_not_a_binder ahead of mandatory_tag; ~470-560k eval steps -> long lane). Census side keeps member_declarations in shells => channel must answer from a census-adjacent subject; disposition: STALL STAYS (long lane), my roster names it as the one consumer read the claim population cannot execute until the extdeps roster-lens refusal (#13513 lane) clears; a door-grain cell turning the channel red is the stall's release test (next_rung_trigger wording adopted).
B. src/v2/compiler/resolve.dag (the walk)
   - Lexical selection: lookup_symbol_index_atom_identity + symbol_index_candidate_category / enclosing_declaration reads index entries' member kinds + spelling; census shells keep member_declarations => census-safe. leg: identical none/one/many verdict over the census roster keys, bounded vs full.
   - resolved_declarations = subject's declarations WITH RESOLVED BODIES, from resolved_declarations_of(ONE subject root) => subject side must be importer-side NormalizedTree; the door already keeps it there. leg: identical resolved_declarations for the subject with census entries swapped for full roots on the name-table side.
C. src/v2/compiler/infer.dag
   - symbol_index_lookup asks for the WHOLE declaring Node (1052, 1351, 1796); symbol_index_declared_type_params_at (1357, 1630, 1812); symbol_index_declares_service_payload_at (realization_entries, import line 61). All three answer from what census entries carry (signature Arrow params/return, TypeAlias binders, service lowered shell). legs: identical lookup/type-params/payload answers for every census-roster key, bounded vs full; RED twin: a planted consumer read of BODY content through an index entry (e.g. a lens that reads a fn body expression off entries) must be REFUSED on the census side with a named cause and served on the full side -> if it is ever served off census, that is the defect (fail-closed, gunbc.design_argument::fail_closed).
D. src/v2/compiler/source_root_eval.dag
   - native_import_target_attribution reads normalized_tree_import_bindings (a NormalizedTree projection, line 296); the census analogue (CensusTree.import_bindings, exposed via census_tree_binding_source) is captured from the parse tree by the SAME import_binding_capture. disposition: attribute refusals to census-side import targets through the ModuleBindingSource already handed to fill (no new by-spelling lookup; one projection, no fork). leg: a refusal attributed to a census-module import target carries the same target text on both sides.
   - closure_declarations_demand calls at 3010/3039: importer side only (see A).
E. src/v2/lens/module_graph.dag (the producer this node bounds)
   - edge fold (811) lookups discard the Node (owners at 816); trees read at 894/897/904 for the importer's own root only. The ONE genuine Node demand is equality in index construction -> per-key digest. legs (node boundary, already measured): identical edge projection full vs bounded, keyed-door answer by full name, per-key digest serves the equality discriminant.
F. src/v2/lens/service_operation_visibility.dag
   - resolves through resolve_in_context then reads markers off resolved.root (subject side); the census-side question is whether the SUBJECT resolving a census-side service operation gets identical markers. leg: identical visibility markers with the operations' modules census-side.
G. claim population: 23 claim files / 28 call sites now; the LEAF FLOOR is 21 direct cells (the #17984 rule: claim files at e9614f74d9b whose test fns call resolve_in_context; exact per-file attribution to be settled with still-crab-611 -- my grep gives 23 files at main; two files postdate the baseline).
   ROSTER: #18017's census-side roster run once at the final head. Their rows print 141/141 twin totals over 2 importer + 7 census modules (v2.lens.visibility, v2.lens.determinism | simulated_relationship, structural_similarity, table_decision_tree, identical_variant_payload, mock_totality, application_serializer, disposition_redundancy); 127 = census-side share (141 - 14 importer) is my reading of "127-cell roster" -- CONFIRM with still-crab-611.

## Alias expansion over census entries (the executed half)
Fill binds pending rows to a fixed point: symbol_index_pending_of_source = alias rows scanned from the root (symbol_index_alias_rows_of) + captured AliasBindingRows; symbol_index_bind_pending_round DEFERS (never drops) a row whose target is not yet in the index -- target may be another row, possibly from the OTHER side. Legs (executed, in #18017's harness, never a hand-list):
1. census-side alias declaration (alias kept by unlowered shell / TypeAlias binders): importer subject resolves alias -> census entry; served Node equals the full-side Node's digest.
2. captured import rows (re-export chain): census module M imports N {x as y}; subject resolves M.y; census-side both modules; identical answer bounded vs full.
3. cross-boundary deferral: alias row whose target lives importer-side, and its mirror (importer alias -> census target); both bind at fixed point; order-independence shown by permuting the census fold (deferred rows are the test).
4. fail-closed RED twin: alias whose target module is absent from BOTH sides -> resolve_module_not_found on both sides (the refusal-with-reason discriminator from #18017's twin semantics: bounded refuses WITH resolve_module_not_found; full refuses without).

## Deliverables
- New claim file v2.test.claim.name_resolve.bounded_context_consumer_hold (or legs added to still-crab-611's file -- their call), zero import lines, full paths only, reusing their key_roster/census_roster_from_full oracle and mark instrumentation; no second oracle, no by-spelling binder.
- Consumer legs A-F above, each twin bounded-vs-full with per-leg marks + rc, executed with binary sha256 + head beside each row.
- Floor: 21 direct cells executed at the final head; roster: the 127-key census roster run once at the final head.
- RED (accepted twin, two shapes): (i) a consumer read of census-dropped content (body) served off an index entry -> red; with the fix, refused with named cause. (ii) alias target absent -> refusal-reason discriminator flips.

## Coordination asks to still-crab-611 (before any code)
1. Confirm 127 = census-side roster keys (141-14) and the 21-direct-cell counting rule at e9614f74d9b.
2. Legs in your claim file beside the 8, or a separate consumer-hold claim file beside yours?
3. You own the door (leaf a); I own consumer-hold legs + alias-expansion legs (leaf b). The per-key digest for module_graph's equality discriminant: my leg or the producer rewrite lane?
4. Stall member_kind_door_binding stays open with my door-grain release test named in the roster; I do not touch #13513's lane.

No heavy runs until #18017's legs clear the host (per stern-ant-257). Evidence will be EXECUTED with binary sha256 + tree beside each verdict; anything read-not-run stays labelled parsed.

## Pre-PR checklist (stern msg_6be25e27 NOTE 2, msg_8a183a94 guardrails, msg_5f6c4fa9)
- [ ] No stub cells remain at land time; claim_all conjoins EVERY cell.
- [ ] Delete status/run-state comment text from bounded_context_consumer_hold.dag (STATUS block,
      "(WRITTEN, awaiting run)", parse-check receipts). File keeps RATIONALE only; rows + shas live in
      the PR body. Rows never live in file comments.
- [ ] All rows EXECUTED at final head with binary sha256 + tree beside each; 21-cell floor then the
      127-cell roster, one light leg at a time, per-cell rc + stdout.
- [ ] Zero import lines preserved; oracle called by full path; no copies of sc611 code.
