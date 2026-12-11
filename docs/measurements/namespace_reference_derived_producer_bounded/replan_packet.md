REPLAN PACKET - node://namespace-reference-derived-producer-bounded - still-crab-611 - 2026-12-11

WHAT IS MERGED: nothing yet. PR #17716 (head 1076eacb3a) is the node's single PR, awaiting review.

WHAT #17716 ADDS (all executed rows; binary shas printed at each row in
docs/measurements/namespace_reference_derived_producer_bounded/rows.tsv):
- Tree release before the importer fold (pool_and_fold + fold_outcome): minimal_items drops the
  retained tree at consumption; mark_peak prints trees_released=0 fail-closed guard; witness
  claims assert release. import-name-set TOTAL=0 vs 59cb base (import cut honored).
- host_route_entry: the full host door (full src/v2+dag corpus, residency exclusion,
  importer->subject edges) routed through the landed entry-mode fill (declared_facts_closing_import_modules
  -> located_over -> reference_derived_context_for_items -> fold_outcome), with FullNodeMode refused
  at the door (producer guard) and authored==0 refusing vacuity.
- delete-first (manager ruling): the old host_route (dependency door) is removed from the head;
  its RED twin lives at 59cb where it is measured.
- Runner stdbuf fix; measurement artifacts incl. this packet.

GREEN TODAY (closing-scale equivalence, the leaf's first contract):
- s9_entry_after_release rc=0 wall 865 s cpu 3525828 KB-accum peak 2176716 KiB head 80cd7740f3d,
  bin c2f8003fc566, tree_dirty 0 both ends: edges=7 edge_digest=fd434918ca778c96146d09251f511779f24902fbe29f21de69f5b0de772cb0ca
  BYTE-EQUAL to the banked census/read_check/qualification/perturb witnesses (still-cat chain2 + mine).
  AuthoredFactsMode entries 341 authored / 0 full_node / 0 ghost; trees_released=0 guard passed;
  located_roots=12; fold_diagnostics=none.
QUALIFICATION BY INVOCATION: residency-qualification witness claims executed green in CI
v2-bootstrap at every head since the release; still-cat-267's 8 witness legs rc=0 HELD (closing
population, their host, own build e67c44c89a3d at pin 99399796d29).

PRODUCTION DOOR (FULL src/v2+dag importer set, host_importers=10750 measured):
- My host c27b8a4679c6: all heavy legs cgroup-OOM-killed (container memory.max=25769803776 shared
  by all sessions; memory.events oom_kill 8->9 across the manager-gated s10 attempt launched at
  77 MB container usage; rows s9_host_after 137@469s, s9_host_before 137@408s, s9_census_after
  137@498s, s9_census_before 137@431s, s10_host_after 137@289s). Labeled contention deaths.
- Cross-host (still-cat-267, host e4cade53fc21, MemAvailable 250 GB at launch):
  AFTER leg s10_host_after_crosshost2 (host_route_entry at 80cd7740f3, bin
  fc631a1c441d0a11a17ed8189a20f98381e599d3aaaf400118d69f65427ef855, instr 26f2c304ddb5...,
  tracked_dirty=0): rc=247, memory.events oom_kill 0->1 at exit = cgroup-ceiling death, NOT a
  producer verdict (still-cat's guard, labeled ceiling class). No host_edges/digest ever printed.
  wall 7504 s cpu 6786 s; launch_load1 40.82, launch memory.current 5.61 GB, launch MemAvailable
  250 GB; pre-entry printed max_rss 2173588 KiB; sampled VmHWM 24244792 KiB (~24.5 GB at kill).
  After host_importers=10750 (~6 min wall): 326 Filesystem.Read marker lines = 163 unique files
  over ~2 h (~1.4 unique files/min); death inside located_over/entry-mode fill - no located_over
  completion, no refused_stage, no fold marker; last reads dag/extdeps/ci_runner/* (.dag each).
  Phases: demand_layout_acquire 46.8 s, resolve_entry_graph_inclusive 129.6 s.
  BEFORE leg s10_host_before_59cb2 (host_route at 59cb, bin 5e1134230508fc3f8a07abc9538a262362d69d2a87527c61b01967e524135245,
  instr 4a94082ec2d8..., tracked_dirty=0): rc=0 PASS. wall 695 s cpu 678 s, peak_inprocess_printed
  1776460 KiB, launch_load1 27.48, launch memory.current 0.56 GB, launch MemAvailable 276 GB,
  oom_kill 1->1 (no new kill). host_edges=81363
  host_edge_digest=4c6ac9e61e0d3159040e97a382038c52fcc4ec744881bd7a2501a3f6b46166ac.
- Related production datum: the census (whole-pool reference_derived_pool_from_located_roots) at
  99399796d29 died rc=250, 7.65 GB allocation failure @3909 s wall / 3902 s cpu (still-cat, their host).

THE CENTRAL FINDING (measured, not inferred): the pair is INVERTED relative to the plan. The
DELETED dependency door (host_route at 59cb) completes the full 10,750-importer population in
695 s at 1.78 GB peak (81,363 edges, digest 4c6ac9e6...). The entry-mode door I added
(host_route_entry) cannot complete it: five deaths, the cleanest being the ceiling death above,
with the located/entry-mode fill carrying ~2 GB RSS per 1000 importers, compute-bound (cpu 6786 s
at wall 7504 s), ~1.4 unique files/min at the end. The tree release bounds residency AFTER the
located population is built; it cannot bound the located/fill phase.
Open discriminator (untested, no claim made): host_route uses DependencyFactsMode;
host_route_entry uses AuthoredFactsMode via located_over. At closing scale entry-mode was the
LIGHTER leg (2.18 GB vs 7.8 GB hwm); at production scale entry-mode is the one that pins >=24.5 GB.
The rows differ in commit too (59cb / 99399796d29 / 80cd7740f3), confounding the variable;
attributing the flip is the first experiment of any replanned leaf.
Edge-count gap: 81363 (59cb host_route) vs 81369 (head host_route_entry, my s10_host_after/2
pre-death rows) - different doors AND trees, not a twin pair; unexplained six edges; needs
attribution before any production-scale equivalence claim.

HANDBACK LINE: closing-scale handback is met (rewritten door + release guard + byte-equal
edge-projection equivalence + qualification green by invocation); the production-scale pair is
NOT, for the structural reason above - this packet is the stop-and-report the manager authorized.

WHAT IS LEFT (one leaf, with estimate): the located/fill phase must stop minting and holding
FullNode trees per located module - move the release INSIDE located_over (discover -> facts-only
location -> fold, trees never materialized); the keyed-door module_declaration_facts_at_live
(cli_run::keyed_module_lookup) points at the native keyed answer. Estimate: 1 day measurement +
1-2 days implementation with full RED/accepted twin pair gated on the same digest; first
experiment = the DependencyFactsMode/AuthoredFactsMode flip attribution on the full population.
Not started; operator decision.
