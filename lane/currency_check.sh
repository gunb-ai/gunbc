#!/usr/bin/env bash
# Read-only currency check: what changed in main that my branch has to know about, and whether my
# plans still describe the tree. Run it any time main moves. It writes nothing into the checkout and
# runs no compiler: git reads and file existence only.
#
#   currency_check.sh [repo] [remote-main-ref]
#
# Every section prints a verdict line, so the log answers "is the plan still current?" on its own.
set -uo pipefail
REPO="${1:-/home/briansrls/.worktrees/gunbc/bold-dove-139-merge}"
MAIN="${2:-origin/main}"
LANE=/home/briansrls/.worktrees/gunbc/bold-dove-139-lane
BRANCH=piece/provider-expansion-acquires-unchanged-bytes-once
PUSHED=$(git -C "$REPO" ls-remote origin "refs/heads/$BRANCH" | cut -f1)

cd "$REPO" || exit 1
git fetch -q origin main "$BRANCH" || { echo "currency_check: fetch failed"; exit 5; }
M=$(git rev-parse "$MAIN")
echo "== main $M  $(git log -1 --format=%ci $M)  |  pushed head ${PUSHED:0:11}"

echo
echo "== 1. is a competing root-identity authority in main yet? (delete-list target) =="
main_hits=$(git grep -lE "fn (canonical_under_workspace|canonical_root_identity|root_identity)\b" "$M" -- 'src/v1/stage0/src' || true)
if [ -n "$main_hits" ]; then
  echo "PRESENT in main -- the delete-list should target these, not my helpers:"
  printf '%s\n' "$main_hits"
  git grep -nE "fn (canonical_under_workspace|canonical_root_identity|root_identity)\b" "$M" -- 'src/v1/stage0/src' \
    | sed 's/^/   /' | cut -c1-150
else
  echo "absent -- my relation is still the only authority, so #18368 has not landed its version"
fi

echo
echo "== 2. name collisions between my added items and main's =="
collide=0
while read -r name; do
  [ -n "$name" ] || continue
  if git grep -qE "(fn|struct|enum|trait|const|static) $name\b" "$M" -- 'src/v1/stage0/src/cli_run' 2>/dev/null; then
    echo "COLLISION: $name also exists in main's cli_run"
    collide=$((collide+1))
  fi
done < <(python3 "$LANE/enrolment_extract.py" "$M" "$PUSHED" "$REPO" \
          | sed -n '/^MOD-LEVEL/,/^EXCLUDED/p' | sed -n 's/^  \(fn\|struct\|enum\|trait\|const\|static\|type\|mod\) //p')
echo "collisions: $collide"

echo
echo "== 3. fixtures my controls read, as of main =="
python3 - "$REPO" "$M" <<'PY'
import re, subprocess, sys, pathlib
repo, m = sys.argv[1], sys.argv[2]
src = subprocess.run(["git", "-C", repo, "show", f"{m}:src/v1/stage0/src/cli_run/demand_acquire.rs"],
                     capture_output=True, text=True, check=True).stdout
mine = subprocess.run(["git", "-C", repo, "show", "HEAD:src/v1/stage0/src/cli_run/demand_acquire.rs"],
                      capture_output=True, text=True, check=True).stdout
paths = {p for p in re.findall(r'"(dag/[^"{}]+\.dag)"', mine) if "{" not in p}
synthetic = {"dag/a.dag", "dag/b.dag", "dag/never/recorded.dag"}
missing = sorted(p for p in paths if p not in synthetic
                 and subprocess.run(["git", "-C", repo, "cat-file", "-e", f"{m}:{p}"],
                                    capture_output=True).returncode != 0)
print(f"literal fixture paths read by my controls: {len(paths - synthetic)}; missing at main: {len(missing)}")
for p in missing:
    print("   MISSING AT MAIN:", p, "(present in my branch)"
          if subprocess.run(["git","-C",repo,"cat-file","-e",f"HEAD:{p}"],capture_output=True).returncode==0
          else "(nowhere -- check whether main renamed it)")
PY

echo
echo "== 4. conflicts my branch would have against this main =="
git merge-tree --write-tree --name-only "$PUSHED" "$M" 2>/dev/null | sed -n '2,20p' | sed 's/^/   /'

echo
echo "== 5. emitter-input and tier-0 paths my diff must never touch =="
for f in src/v1/stage0/src/source_layout_seed_projection_generated.rs .gitattributes .gitignore; do
  d=$(git diff --name-only "$M...$PUSHED" -- "$f")
  echo "   $f: $([ -z "$d" ] && echo untouched || echo "CHANGED BY MY BRANCH")"
done
d=$(git diff --name-only "$M...$PUSHED" -- provisioning .github/workflows)
echo "   provisioning/ .github/workflows/: $([ -z "$d" ] && echo untouched || echo "CHANGED: $d")"

echo
echo "== 6. the witness stays judgeable remotely =="
w=dag/test/claim/provider_expansion_single_acquisition_witness.dag
if git cat-file -e "$PUSHED:$w" 2>/dev/null; then
  imports=$(git show "$PUSHED:$w" | grep -oE "^import [a-z0-9_.]+" | tr '\n' ' ')
  v1=$(git show "$PUSHED:$w" | grep -c "v1\." || true)
  echo "   $w present; imports: $imports; lines naming a v1. module: $v1"
  echo "   verdict: $([ "$v1" = "0" ] && echo "no src/v1 import -- remote-judgeable" || echo "NAMES src/v1 -- unjudgeable remotely")"
else
  echo "   MISSING on the pushed branch"
fi

echo
echo "== 7. seed-growth added-item population over cli_run/ =="
python3 "$LANE/enrolment_extract.py" "$M" "$PUSHED" "$REPO" | sed -n '1,3p;/TOTAL/p' | sed 's/^/   /'
echo "currency_check end=$(date -u +%FT%TZ)"
