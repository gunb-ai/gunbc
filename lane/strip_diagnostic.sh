#!/usr/bin/env bash
# Remove every line apply_diagnostic.sh added (each carries the token `DIAG `) from the copy at $1.
set -euo pipefail
f="${1:?usage: strip_diagnostic.sh <copy-of-demand_acquire.rs>}"
[ -f "$f" ] || { echo "strip_diagnostic: no such file: $f" >&2; exit 2; }
grep -v 'DIAG ' "$f" > "$f.clean" && mv "$f.clean" "$f"
echo "strip_diagnostic: DIAG lines remaining: $(grep -c 'DIAG ' "$f" || true) in $f"
