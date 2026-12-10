#!/usr/bin/env bash
# pair-inventory driver for the prediction class rule.
#
# MECHANICAL ONLY: this driver enumerates git facts and prints them in the shape the
# authority's data classes expect. It carries NO rule constant and NO semantics -- the
# populations, class tuples, eligibility and dispositions all live in
# dag/gunbc/roadmap/native_route_prediction_rule.dag and are measured by the witness at
# //test/claim/native_route_prediction_rule_witness. The seal records this inventory
# verbatim; the derivation is then reproducible from the committed authority alone.
#
# Usage: native_route_prediction_driver.sh <repo> <base> <head>
#   paths are taken with --no-renames: a rename is a delete at one endpoint and an add at
#   the other, which is exactly the either-endpoint semantics the authority states; no
#   pairing heuristic decides what counts as changed.
set -eu
# verify-pairs <repo> <authority-file> [--remote-ref origin/main]
# MECHANICAL git check of every pinned base_head_full in the authority ledger: both
# endpoints exist as commits, head's first or second parent is base, and head is an
# ancestor of the remote ref (default origin/main). Any failure is REFUSED -- a ledger
# row whose pair is not a real merged parent-child pair on main is not evidence.
if [[ "${2:-}" == "verify-pairs" ]]; then
  REPO=${1:?repo}; AUTH=${3:?authority file}; REF=${4:-origin/main}
  seen=0
  while IFS= read -r pair; do
    A=${pair%%..*}; B=${pair##*..}
    git -C "$REPO" cat-file -e "${A}^{commit}" 2>/dev/null || { echo "REFUSED: base $A not a commit" >&2; exit 9; }
    git -C "$REPO" cat-file -e "${B}^{commit}" 2>/dev/null || { echo "REFUSED: head $B not a commit" >&2; exit 9; }
    P1=$(git -C "$REPO" rev-parse "${B}^1" 2>/dev/null) || { echo "REFUSED: $B has no parent" >&2; exit 9; }
    P2=$(git -C "$REPO" rev-parse "${B}^2" 2>/dev/null || true)
    if [[ "$P1" != "$A" && "$P2" != "$A" ]]; then echo "REFUSED: $A is not a parent of $B" >&2; exit 9; fi
    git -C "$REPO" merge-base --is-ancestor "$B" "$REF" || { echo "REFUSED: $B not an ancestor of $REF" >&2; exit 9; }
    seen=$((seen+1))
  done < <(grep -oE '"[0-9a-f]{40}\.\.[0-9a-f]{40}"' "$AUTH" | tr -d '"')
  echo "verify-pairs: $seen pinned pair range(s) verified against git and $REF"
  [[ $seen -gt 0 ]] || { echo "REFUSED: no pinned pairs found in authority" >&2; exit 9; }
  exit 0
fi
REPO=${1:?repo}; BASE=${2:?base}; HEAD=${3:?head}
[[ "$BASE" =~ ^[0-9a-f]{40}$ && "$HEAD" =~ ^[0-9a-f]{40}$ ]] || { echo "REFUSED: pass full 40-hex endpoints" >&2; exit 9; }
echo "changed_paths (git diff --name-only --no-renames, sorted, deduped):"
git -C "$REPO" diff --name-only --no-renames "${BASE}..${HEAD}" | sort -u | sed 's/^/  /'
for ep in "$BASE" "$HEAD"; do
  echo "seed manifest at $ep (git show src/v1/stage0/linked_partition_crates.generated.txt, comments dropped, trailing slashes stripped):"
  git -C "$REPO" show "${ep}:src/v1/stage0/linked_partition_crates.generated.txt" \
    | sed -e 's/^[[:space:]]*//' -e '/^$/d' -e '/^#/d' -e 's:/*$::' | sort -u | sed 's/^/  /'
done
