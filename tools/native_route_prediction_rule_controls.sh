#!/usr/bin/env bash
# Executable controls for the prediction class rule.
#
# The in-repo witness (dag/test/claim/native_route_prediction_rule_witness.dag, 18 test fns)
# measures the .dag derivation itself. This script measures the OTHER half: that the
# witness genuinely READS the committed authority data -- mutate the authority in a copy
# of the tree, and the claim suite must go red. If a mutation changes nothing, the claim
# suite has a private copy of the data and this script is red.
#
# Usage: native_route_prediction_rule_controls.sh <gate-binary> <repo> <receipt-path>
#   <gate-binary> must be a gunbc built from this checkout's build slice.
set -u
GATE=${1:?gate binary}; REPO=${2:?repo}; RECEIPT=${3:?receipt path}
mkdir -p "$(dirname "$RECEIPT")"; : > "$RECEIPT"
fail=0
say() { echo "$*" | tee -a "$RECEIPT"; }
AUTH_REL="dag/gunbc/roadmap/native_route_prediction_rule.dag"
WIT_REL="dag/test/claim/native_route_prediction_rule_witness.dag"
TARGET="//test/claim/native_route_prediction_rule_witness:all"

SUITELINE=""
run_suite() { # <tree> <label> -> prints tail line, sets SUITELINE; returns 0 iff all held
  local tree=$1 label=$2 out
  out=$( cd "$tree" && GUNBC_ROOT=$tree GITHUB_SHA=$(git -C "$tree" rev-parse HEAD) RUST_MIN_STACK=33554432 \
         timeout 1200 "$GATE" test "$TARGET" 2>&1 | grep "claim route:" )
  SUITELINE="$label: $out"
  echo "$SUITELINE" | tee -a "$RECEIPT" >/dev/null
  [[ -n "$out" ]] || { echo "$label: FATAL -- suite produced no claim-route line" | tee -a "$RECEIPT" >/dev/null; return 2; }
  echo "$SUITELINE" | grep -qE "0 did not hold, 0 unobserved"
}

# apply_mutation <name> <tree> -- structural, line-precise mutations of the AUTHORITY file.
# Each named mutation must change the file exactly where its control claims; an unknown
# name, a missing anchor, or a zero-diff is a hard error (the mutation would be vacuous).
apply_mutation() {
  python3 - "$1" "$2/$AUTH_REL" <<'PY'
import sys
name, path = sys.argv[1], sys.argv[2]
t = open(path).read()

def entry_block(seq):
    a = t.index(f"comparison_seq: {seq},")
    b = t.index("LedgerEntry {", a) if "LedgerEntry {" in t[a:] else t.index("]", a)
    return a, b

def sub_in_seq(seq, old, new, count=1):
    global t
    a, b = entry_block(seq)
    seg = t[a:b]
    assert old in seg, f"anchor {old!r} not in entry {seq}"
    seg2 = seg.replace(old, new, count)
    assert seg2 != seg, f"no-op in entry {seq}"
    t = t[:a] + seg2 + t[b:]

if name == "corrupt_readset_pin":
    old = 'roster_sha256: "'
    i = t.index('name: "READ_SET"')
    j = t.index(old, i)
    k = t.index('"', j + len(old))
    dig = t[j + len(old):k]
    flipped = ("0" if dig[0] != "0" else "1") + dig[1:]
    t = t[:j + len(old)] + flipped + t[k:]
elif name == "flip_r34_tuple":
    sub_in_seq(34, 'class_tuple: "000|101"', 'class_tuple: "000|010"')
elif name == "flip_r34_direction":
    sub_in_seq(34, "direction: ObservedDiffers", "direction: ObservedSame")
elif name == "flip_decision":
    # force the row that REQUIRES DIFFERS to require SAME instead
    old = 'label: "all_differs" as NonEmptyStr, outcome: ForcedDiffers'
    assert old in t, "all_differs decision row not found"
    t = t.replace(old, 'label: "all_differs" as NonEmptyStr, outcome: ForcedSame', 1)
elif name == "adoption_boundary":
    assert "data adoption_boundary_seq: Int = 42" in t
    t = t.replace("data adoption_boundary_seq: Int = 42", "data adoption_boundary_seq: Int = 41", 1)
elif name == "drop_r27":
    p27 = t.index("seq: 27,")
    a = t.rindex("IneligibleReading {", 0, p27)
    b = t.index("}", t.index("criterion: \"fire_receipt_absent\"", a)) + 1
    # also swallow the trailing comma and the record's closing brace line
    b2 = t.index("\n", b) + 1
    seg = t[a:b2]
    assert "seq: 27" in seg and len(seg) < 4000, "r27 record not found cleanly"
    t = t[:a] + t[b2:]
else:
    print(f"unknown mutation {name}"); sys.exit(3)

open(path, "w").write(t)
PY
}

say "CONTROLS: prediction class rule (authority consumption)"
say "gate: $GATE sha256 $(sha256sum "$GATE" | awk '{print $1}')"
say "repo: $REPO @ $(git -C "$REPO" rev-parse HEAD)"
say "authority sha256: $(sha256sum "$REPO/$AUTH_REL" | awk '{print $1}')"
say "witness   sha256: $(sha256sum "$REPO/$WIT_REL" | awk '{print $1}')"
say ""

# C0: the unmutated head must be green, or every mutation below is meaningless.
if run_suite "$REPO" "C0 baseline"; then say "C0: PASS (suite green at the head)"; else say "C0: FAIL -- head is not green; refusing to score mutations"; exit 1; fi

for m in corrupt_readset_pin flip_r34_tuple flip_r34_direction flip_decision adoption_boundary drop_r27; do
  tree=$(mktemp -d)
  git -C "$REPO" worktree add --detach "$tree" HEAD >/dev/null 2>&1 || { say "M $m: FAIL -- worktree add"; fail=1; continue; }
  if ! apply_mutation "$m" "$tree"; then
    say "M $m: FAIL -- mutation could not be applied (anchor missing?)"
    fail=1; git -C "$REPO" worktree remove --force "$tree" >/dev/null 2>&1; continue
  fi
  if cmp -s "$REPO/$AUTH_REL" "$tree/$AUTH_REL"; then
    say "M $m: FAIL -- mutation was a no-op (the suite cannot see this field)"
    fail=1; git -C "$REPO" worktree remove --force "$tree" >/dev/null 2>&1; continue
  fi
  if run_suite "$tree" "M $m"; then
    say "M $m: FAIL -- suite stayed GREEN under the mutation (control does not read the authority)"
    fail=1
  else
    say "M $m: PASS (suite refused: $(echo "$SUITELINE" | grep -oE '[0-9]+ did not hold, [0-9]+ unobserved'))"
  fi
  git -C "$REPO" worktree remove --force "$tree" >/dev/null 2>&1
done

say ""
if [[ $fail -eq 0 ]]; then say "RESULT: CONTROLS PASS"; else say "RESULT: CONTROLS FAIL"; fi
exit $fail
