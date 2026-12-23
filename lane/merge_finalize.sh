#!/usr/bin/env bash
# Phase B, after Phase A's conflicts are resolved by hand. Light checks only (git + rustfmt); no cargo
# BUILD here -- the build is its own heavy-fifo ticket (t1_build.sh). Prints everything the merge commit
# message and the enrolment step need; commits nothing.
set -uo pipefail
WT=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge
# The CHECKOUT's own target/, not a sibling: heal_check's heal_fresh_process_command spawns the RELATIVE
# target/release/gunbc, so a build that lands elsewhere leaves that binary stale and heal would repair the tree back
# to its own old emitter (gunbc.recurring_failure_mode::a_required_regen_round_repairs_the_tree_back_to_its_own_stale_emitter).
export CARGO_TARGET_DIR=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge/target
export RUSTC_WRAPPER=
cd "$WT" || exit 1

# Run this AFTER the merge commit AND the (c) change commit: the enrolment list must be derived from the
# FINAL merged tree (manager ruling), not from the pre-merge branch. Run it earlier only to read conflicts.
BASE=$(git merge-base origin/main HEAD)
echo "base=$BASE main=$(git rev-parse origin/main) head=$(git rev-parse HEAD)"

echo "== fork guard: every name both PRs added must be defined EXACTLY ONCE in the merged tree =="
for n in canonical_under_workspace workspace_anchored source_root_identity enter_nested_cwd NestedCwd \
         RootIdFixtures ScopeFixtures GovernedRootAlias same_custom_census_identity located_directory_identity \
         custom_root_census_walk the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling; do
  hits=$(grep -rn "^\s*\(pub(\(crate\)\|pub\)\?\s*\(fn\|struct\|enum\|type\|const\|impl\|mod\) \+$n\b" src/v1/stage0/src | wc -l)
  echo "  $n defs=$hits"
done

echo "== added mod-level items in my diff over the merged base (cli_run only) =="
python3 - "$BASE" <<'PY'
import re, subprocess, sys
base = sys.argv[1]
diff = subprocess.run(["git","diff",f"{base}...HEAD","--","src/v1/stage0/src/cli_run/"],
                      capture_output=True, text=True).stdout
cur = None; added = {}
for line in diff.split("\n"):
    if line.startswith("+++ b/"):
        cur = line[6:]; added.setdefault(cur, [])
    elif cur and line.startswith("+") and not line.startswith("+++"):
        body = line[1:]
        m = re.match(r'^(pub(\([a-z]+\))? )?(fn|struct|enum|union|type|const|static|trait|macro_rules!|mod)\s+([A-Za-z_][A-Za-z0-9_]*)', body)
        if m:
            indent = len(body) - len(body.lstrip())
            added[cur].append((indent, m.group(4), m.group(5)))
for f, items in added.items():
    prod = [n for i,k,n in items if i == 0]
    tests = [n for i,k,n in items if i > 0]
    if prod or tests:
        print(f"  {f}\n    mod-level (indent 0): {prod}\n    nested (indent>0): {tests}")
PY

echo "== roster rows present in the merged seed, and which of my added names they cover =="
grep -n "decl_ref(module_path: \"v1_compiler.cli_run" dag/gunbc/run_demand_acquire_seed_growth.dag \
  | sed -e 's/^\s*//' | head -60

echo "== rustfmt (light) =="
( cd src/v1/stage0 && cargo fmt --all --check ) && echo "FMT OK" || echo "FMT FAILED"

echo "== the row this PR files =="
ls -1 dag/gunbc/integration_concern/governed_root_classification_reads_the_process_global_workspace_root.dag 2>/dev/null \
  || echo "  ROW NOT YET ADDED"
