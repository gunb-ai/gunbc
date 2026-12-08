# sc611 repro a-f: expectation table

Fixation history (honest record):
- The manager fixed, BEFORE the 03f9 run: a-d expect 8946, e/f expect 0 (msg_a8f55c54 lineage), based on the
  pre-final d0c6687208c run values.
- CORRECTION from the executed logs now in this branch's RUN_TABLES.md: **f == 0 was never observed**.
  At d0c6687208c (binary f13234046...) f returned **8946**; at 03f925df2c6 (binary 1f07e143...) f returned
  **8954**. The "f pass with 0" row in an earlier status message of mine was wrong (stale note, not a log).

What each entry actually computes (read from the sources in this directory):
- e = arm_probe alone: match over source_refs_from_declared(declared: [], pool_roots: ["dag"]) -> Accepted{value: vs}
  arm with declared EMPTY => vs is empty => **0 structurally**, corpus-independent.
- a = arm_probe (0) + filter_probe;  b/c/d = same shape with door variants;  f = filter_probe alone.
- filter_probe = std.algebra.length(filter(module_declaration_facts_live(pool_roots: ["dag"]), keep-all predicate)).
  This is a **corpus census over the run tree's dag/ directory** - tree-dependent, not binary-dependent.

Therefore the correct, tree-independent landing condition is:
1. All six entries **EXECUTE** (print "returned <N>", rc=2) with **zero** `not found in type` and
   `not found in scope` diagnostics. (This is the #17586 class predicate: refusal appears as FAIL_NO_RETURN plus
   variant/scope diagnostics, as measured before the fix.)
2. **e == 0** (structural).
3. **a == b == c == d == f** over the SAME tree (arm_probe contributes 0; the doors must not move the census).
4. Report the census value as a ROW, do not pin it: it moves with corpus merges (+8 observed between
   d0c6687208c and 03f925df2c6 trees; attribution in RUN_TABLES.md, executed same-binary/two-tree pair).
