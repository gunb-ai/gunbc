#!/usr/bin/env bash
# Insert the four temporary diagnostic eprintln lines described in t2_diagnostic.md into a copy of
# cli_run/demand_acquire.rs given as $1 (edited in place). Each insertion is anchored on a fixed
# string that exists once in the file; the script refuses if any anchor is missing or ambiguous, so
# it cannot silently produce a half-instrumented file. Lines it adds all carry the token `DIAG `,
# which strip_diagnostic.sh removes. Never run against a checkout: the strip restores from git instead.
set -euo pipefail
f="${1:?usage: apply_diagnostic.sh <copy-of-demand_acquire.rs>}"
count_anchor() { awk -v a="$2" 'index($0,a)==1{n++} END{print n+0}' "$f"; }
for a in \
  '    let key = canonical_under_workspace(&workspace_root(), path);' \
  'fn read_set_note_acquisition(kind: &str, path: &str) {' \
  '    if matches!(count, CountAcquisition::Yes) && !(kind == "file" && consumed.is_none()) {'; do
  n=$(count_anchor x "$a")
  [ "$n" -eq 1 ] || { echo "apply_diagnostic: anchor count $n for [$a] -- refusing" >&2; exit 3; }
done
awk '
{ print }
index($0,"    let key = canonical_under_workspace(&workspace_root(), path);")==1 {
  print "    eprintln!(\"DIAG acquire key=[{:?}]\", key);"
}
index($0,"fn read_set_note_acquisition(kind: &str, path: &str) {")==1 {
  print "    eprintln!(\"DIAG raise kind=[{kind}] path=[{path}]\");"
}
index($0,"    if matches!(count, CountAcquisition::Yes) && !(kind == \"file\" && consumed.is_none()) {")==1 {
  print "    eprintln!(\"DIAG to_with kind=[{kind}] path=[{path}] consumed=[{}] yes=[{}] frame=[{}] collecting=[{}]\", consumed.is_some(), matches!(count, CountAcquisition::Yes), read_fact_frame_open(), read_set_collecting());"
}
' "$f" > "$f.diag" && mv "$f.diag" "$f"
echo "apply_diagnostic: inserted $(grep -c 'DIAG ' "$f") DIAG lines into $f"
