# Equality trial programs

Run from the tree root with one gunbc binary:

    python3 trial_scripts/trial_table.py . <path-to-gunbc> <label>

Writes trial_runs/<label>.tsv: program, should, types, observed, blocking, advisory, class, subject, msg, verdict. Nothing typed by hand.

trial_scripts/must_accept.txt and trial_scripts/must_refuse.txt are the two gate sets: every row there must answer as marked. Each program is one module: trial_programs/<name>/should plus trial_programs/<name>/eqh_marker/case_<name>.dag; rows marked earlier also carry a/kinds.dag for a declaration in a module the user module does not name.
