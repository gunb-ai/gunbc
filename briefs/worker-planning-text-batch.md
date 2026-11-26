# Worker brief — planning text batch: five row-text edits to dag/gunbc/roadmap/roadmap_authority.dag
You are an AD HOC planning-lane worker (no roadmap node binding — Manager B directed an ad hoc worker for this batch). Lane manager: sleek-fox-889 — all reports, questions, and draft PR links come to me first.
Repo: gunbc. Base: current origin/main (re-fetch; at my briefing it was 2c256fc14a4 — restate anything that touched roadmap_authority.dag since).
CONTENT OWNER: eager-koi-371. It will send you (cc me) FIVE briefs, to be executed SEQUENTIALLY (all five edit the same file): (1) batched red_control rewrites for its accepted rows; (2) the self-host direct-reaches row (for Manager A); (3) the primitive-egress residue row; (4) the optional-at-required-tail population restatement; (5) a consumption row for five consumer-less sites. DO NOT invent or guess row content: if a brief has not arrived, wait; if one is ambiguous, ask eager-koi (cc me).

## Hard rules (from Manager B, binding)
- ONE worker, SEQUENTIAL edits — no parallel branches touching roadmap_authority.dag.
- Fresh identities for any NEW row: rn_ + 26-char Crockford base32 (ULID shape), checked for uniqueness (grep the tree, print hit count 1).
- Cite module.path::decl SYMBOLS, never bare line numbers; a position only beside a symbol.
- Never cite a ruling, ruling row, or 'lane-manager ruling' that does not exist — the roadmap row IS the record. If a brief asks you to cite a ruling, verify the symbol exists on current main first (print the grep count); if it does not exist, STOP that brief and report to me.
- Every draft comes back to ME for forwarding to Manager B, who reviews before any merge. You do NOT merge, ever. PR at the bar = report to me; the operator lands.
- No srv1 slot, no heavy runs: these are plan-text edits; CI parse/typecheck is the automated check; your own checks are grep hit-counts, paren-balance, and (where available) local identity witnesses.
- On GitHub write "review 12345", never an at-sign before a number.

## Per-brief procedure
1. Re-fetch origin/main; restate drift on your file since base.
2. Apply the brief's edit verbatim-as-specified; new rows inserted beside their sibling rows, matching the file's roadmap_node schema exactly (copy a neighbor's field set).
3. Self-check: identity uniqueness (1 hit), id uniqueness (1 hit), citations resolve on main (print hit counts per symbol), paren balance 0.
4. Commit with a message naming the eager-koi brief; push; open/report PR to me with head sha + the self-check outputs.
5. Wait for my go (B's review) before starting the NEXT brief unless the two are independent per eager-koi's sequencing note.

## Reporting cadence
One line per brief to me: what moved, head sha, self-check counts, what blocks. Nothing needs Manager B directly — drafts route through me.
