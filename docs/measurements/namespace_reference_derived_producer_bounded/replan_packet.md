Replan packet - node namespace-reference-derived-producer-bounded (handback status at the 12-12 21:31Z stop)
=============================================================

WHAT IS MERGED: nothing yet for this node; #17716 is the node's PR (head 9c0c4e827fb; code head
80cd7740f3d CI-green by execution: heal-generated-artifacts SUCCESS + witnesses v2-bootstrap
SUCCESS at every code head since 81f17af167).

WHAT #17716 ADDS:
- Symbol-index carrier: entries AuthoredFacts | FullNode; authored fill computes kind_tag/
  member_shape/category via type_decl_view / arrow_constant_member_codomain / declared_payload_at;
  symbol_index_lookup stays the single full-path read; node reads routed through
  symbol_index_node_read (no-Node-fallback fork); context-threaded located fold. No new import
  names (shared-script TOTAL=0), no new by-spelling binder.
- Bounded producer route: host_route_entry - the full host door through the existing entry-mode
  fill; the unbounded host_route dependency door DELETED from the head (delete-first, manager
  msg_d38feb5c). Producer guards: FullNodeMode refuses at the door; unbacked index refuses as
  vacuous; importer facts with zero located roots refuse by name (tree_release_guard).
- Tree release: located trees released before the long importer edge fold in pool_and_fold +
  fold_outcome twins.
- RED twins landed: perturb digest control (cc326dba...), removed_all=0, H4 refused,
  spelling-lookup mutant, corpus_inputs_filtered fails-open refusal.
- Evidence: rows.tsv + per-leg summaries with head/bin-sha/instr-sha/load/peak per row; CI logs
  cited by run id.

EXECUTED EQUIVALENCE (closing population): s9_entry_after_release rc=0 wall 865 s (head
80cd7740f3, bin c2f8003fc566): edges=7 edge_digest=fd434918ca778c96146d09251f511779f24902fbe29f
21de69f5b0de772cb0ca BYTE-EQUAL to the pre-release baseline; AuthoredFactsMode 341/0/0;
located_roots=12; fold_diagnostics=none. The release+guards preserve the edge projection where
the door completes.

QUALIFICATION BY INVOCATION: residency-qualification witness claims executed green in CI
v2-bootstrap at every head since the release; still-cat-267's 8 witness legs rc=0 HELD (closing
population, their host, own build e67c44c89a3d at pin 99399796d29).

PRODUCTION DOOR (the open half - FULL src/v2+dag importer set, host_importers=10750 measured):
- My host c27b8a4679c6: all heavy legs cgroup-OOM-killed (container memory.max=25769803776 shared
  by all sessions; memory.events oom_kill 8->9 across the manager-gated s10 attempt launched at
  77 MB container usage; rows s9_host_after 137@469s, s9_host_before 137@408s, s9_census_after
  137@498s, s9_census_before 137@431s, s10_host_after 137@289s). Labeled contention deaths.
- Cross-host (still-cat-267, host e4cade53fc21, MemAvailable 250 GB at launch, oom_kill flat 0):
  AFTER leg s10_host_after_crosshost2 at 80cd7740f3 (bin fc631a1c441d, instr 26f2c304ddb5,
  tracked_dirty=0): demand_layout_acquire 46.8 s, resolve_entry_graph_inclusive 129.6 s,
  host_importers=10750 done in 3 minutes - then the located/entry-mode fill ran 1.5 h+ pinned at
  cpu 96 pct single-core and VmRSS=VmHWM 23.54 GB at the 24 GiB cgroup ceiling; cap 14400 s
  FINAL (s10_host_after_crosshost2): rc=247 with memory.events oom_kill 0->1 at exit =
  cgroup-ceiling death, NOT a producer verdict (still-cat's guard, labeled ceiling class). No
  host_edges/host_edge_digest ever printed. Row: head 80cd7740f3d0f9280b31e81ef91a5668afede11b
  tracked_dirty=0 bin fc631a1c441d0a11a17ed8189a20f98381e599d3aaaf400118d69f65427ef855 instr
  26f2c304ddb56175159ba0528cc7e9724f5c8f08dba6fa729e02f3e055ad8db9 launch 2026-12-11T20:26:26Z
  launch_load1=40.82 end_load1=24.08 launch memory.current=5.61 GB launch MemAvailable=250 GB
  wall 7504 s cpu 6786 s (wait4/RUSAGE_CHILDREN); pre-entry printed max_rss 2173588 KiB; sampled
  VmHWM 24244792 KiB (~24.5 GB RSS at kill). After host_importers=10750 (marker at ~6 min wall):
  326 Filesystem.Read marker lines = 163 unique files over ~2 h (~1.4 unique files/min), death
  inside located_over/entry-mode fill, no located_over completion, no refused_stage, no fold
  marker; last reads dag/extdeps/ci_runner/* (.dag each).
  BEFORE leg (host_route at 59cb0f2439a8, bin 5e1134230508, instr 4a94082ec2d8): IN FLIGHT since 22:33Z cap 14400 s; row at decision (still-cat).

STRUCTURAL FINDING (measured, not inferred): the interpreter-side located_over/entry-mode fill
carries ~2 GB RSS per 1000 importers (23.54 GB at 10750) and is compute-bound at that scale
(cpu 5360 s at wall 5580 s at sample). The tree-release bounds residency AFTER the located
population is built; it does not bound the located/fill phase itself. At the 12-file closing scale
the door completes in 865 s; at 10750 it cannot complete inside 4 h on either host. This is the
"structural cost versus contention" datum for the operator.

WHAT I BELIEVE IS LEFT (one leaf, with estimate): the located/fill phase must stop minting and
holding FullNode trees per located module - i.e., move the tree release INSIDE located_over
(discover -> facts-only location -> fold, trees never materialized), which the keyed-door
module_declaration_facts_at_live (cli_run::keyed_module_lookup) already points at as the native
keyed answer. Estimated one day of measurement + one to two days of implementation with a full
RED/accepted twin pair, gated on the same digest. Not started; operator decision.
