# Trial programs

106 programs, each a folder under `trial_programs/<name>/` with a `should` file and the
modules under `eqh_marker/`. Five names end in `_g`: the expected answer there is the
refusal the compiler does not give today, so they are open gaps and not gate rows.

Gate lists are `must_accept.txt` (52), `must_refuse.txt` (43) and `open_gaps.txt` (5),
100 programs; the six `visited_*` probes sit outside the gate, their answers being
reported separately. `trial_table.py <tree> <binary> <label>` writes a TSV in which every
cell comes from the compile's own output; `should` is the only hand-written expectation.

No run output is kept on this branch. Every table cited in a PR body lives in the private
ctrl repo under `evidence/keen-stag-546/18685-tables/`, and each of its rows was produced
by a compiler named by commit, sha256 and target folder, built in a folder empty at the
start or with the changed crate shown compiling. A run whose binary cannot be named that
way is not evidence and must not be cited, so nothing here carries a run label.
