#!/usr/bin/env python3
"""The seed-growth enrolment set for a diff under src/v1/stage0/src/cli_run/: every mod-level
item the diff ADDS (file level, or test-module level at 4-space indent). Impl methods and
fn-body items (8-space indent) are excluded by the rule, so they are reported separately."""
import re, subprocess, sys, collections

base, head = sys.argv[1], sys.argv[2]
# The repo to read: pass it explicitly. It used to be hardcoded to one worktree, which silently
# measured a stale checkout when the work moved elsewhere.
repo = sys.argv[3] if len(sys.argv) > 3 else "/home/briansrls/.worktrees/gunbc/bold-dove-139-merge"
diff = subprocess.run(
    ["git", "-C", repo, "diff", f"{base}...{head}",
     "--", "src/v1/stage0/src/cli_run/"],
    capture_output=True, text=True, check=True).stdout
pat = re.compile(r"^\+(?P<indent> *)(?:pub(?:\([a-z]+\))? )?(?:unsafe )?"
                 r"(?P<kind>fn|struct|enum|union|trait|type|static|const|mod) (?P<name>[A-Za-z0-9_]+)")
mod_level, nested = collections.OrderedDict(), collections.OrderedDict()
by_file = collections.defaultdict(set)
cur_file = None
for line in diff.splitlines():
    if line.startswith("+++ b/"):
        cur_file = line[6:]
        continue
    if not line.startswith("+") or line.startswith("+++"):
        continue
    m = pat.match(line)
    if not m:
        continue
    entry = f"{m['kind']} {m['name']}"
    if len(m["indent"]) <= 4:
        (mod_level if len(m["indent"]) <= 4 else nested)[entry] = len(m["indent"])
        if cur_file:
            by_file[cur_file].add(entry)
    else:
        nested[entry] = len(m["indent"])
print("MOD-LEVEL (enrol these):")
for e in sorted(mod_level):
    print(f"  {e}")
print("BY FILE:")
for f in sorted(by_file):
    print(f"  {f}")
    for e in sorted(by_file[f]):
        print(f"    {e}")
print("EXCLUDED (impl methods / fn-body items):")
for e in sorted(nested):
    print(f"  {e}")
