#!/usr/bin/env bash
# Honest interpretive runner: Bool cells print "returned `true`" or "returned `false`".
cd /home/briansrls/.worktrees/gunbc/neat-pike-903 || exit 1
ENTRY=src/v2/test/claim/compiler/collection_roster_named_identity.dag
BIN=./target/release/gunbc
OUT=tmp/interp_new.log
: > "$OUT"
CELLS="crni_fold_qualified_lowers_and_bare_parity
crni_map_qualified_lowers_and_bare_parity
crni_all_qualified_lowers_and_bare_parity
crni_filter_qualified_lowers_and_bare_parity
crni_any_qualified_lowers_and_bare_parity
crni_concat_qualified_lowers_and_bare_parity
crni_length_is_the_size_row_identity_and_the_call_compiles
crni_length_qualified_call_compiles
crni_count_bare_lowers_with_row_parity
crni_foreign_count_does_not_bind_the_roster_row
crni_roster_has_exactly_the_seven_declaring_paths
crni_eighth_qualified_spelling_refuses
crni_eighth_bare_spelling_refuses"
for c in $CELLS; do
  timeout 420 "$BIN" run --source-root dag --source-root src/v2 --entry "$ENTRY" --function "$c" >/tmp/cellrun_$c.log 2>&1
  if grep -q 'returned `true`' /tmp/cellrun_$c.log; then
    echo "$c TRUE" >> "$OUT"
  elif grep -q 'returned `false`' /tmp/cellrun_$c.log; then
    echo "$c FALSE" >> "$OUT"
  elif grep -q 'error' /tmp/cellrun_$c.log; then
    echo "$c ERROR" >> "$OUT"
  else
    echo "$c NOVERDICT" >> "$OUT"
  fi
done
echo "ALLDONE" >> "$OUT"
