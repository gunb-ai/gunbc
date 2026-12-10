# seeded-parse-hang legs (row: gunbc.recurring_failure_mode::a_single_governed_file_hangs_the_seeded_parse_phase, PR #17736)

pn2_s_parse_types: one bounded leg (tree still-cat-267-main @ 84faa4ef249, own-build binary
2a7914be3323f5fb18ddd06668af5d020aacc4fab45f0324129dd67f4bad397b, host e4cade53fc21, ulimit -v 23068672,
240s cap, rc=124) whose instrument (sc267_slice1_instrument_37efe75f720.dag, drivers branch
session/still-cat-267-drivers-b591c @ 37efe75f720) writes the index-1 ingest witness's carried text to
pn_path2_carried_witness.log BEFORE invoking v2.compiler.parse::parse_module_prepared_seeded.
EXECUTED comparison (this host, in-tree at 84faa4ef249): marker content minus the 11-byte 'PN2|w1path='
prefix EQUALS dag/std/types.dag EXACTLY - 31,962 characters / 31,981 bytes (DagSourceReadWitness carries
the read content, no path field; identity is by content, not by declared-order position).
pn_markers.log: last streamed stage marker PN|tok:ok (tokenize passed; parse did not terminate within the cap).
rows.tsv: 13-col provenance row for this leg.
