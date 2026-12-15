#!/bin/bash
# usage: run_compare.sh <label> <binary>
# Prints hard diagnostics + summary for cb(1) and h(1) fixtures with the given binary.
D=$(cd "$(dirname "$0")" && pwd)
BIN=$2; LABEL=$1
export HOME=/session-home GUNBC_HOME=/session-home
for f in entry_cb entry_h; do
  echo "== $LABEL $f =="
  timeout 300 $BIN compile --source-root $D --entry ncda/$f.dag --output-dir /tmp/ncall-work/cmp-$LABEL-$f 2>&1 | sed 's/\x1b\[[0-9;]*m//g' | grep -E "^(error|warning|advisory)\[|hard diagnostic|Compilation|diagnostics:|exit" | head -25
  echo "rc=$?"
done
