#!/usr/bin/env python3
"""Which of THIS branch's controls write into the walked corpus, and which stay private.

The PR body carries a disclosure list: the controls whose fixtures land inside the repo's walked
corpus (`dag/...` under `workspace_root()`), because those fixtures are briefly visible to a
concurrent whole-tree walk or claim run. Naming them wrongly is worse than not naming them -- a
reviewer who finds an undisclosed corpus write stops trusting the list, and a control listed by
mistake makes the disclosure look invented.

The classification follows helper calls, because most controls create their fixture through a helper
(`one_provider_acquired_once_through`, `custom_corpus_with_alias`, `GovernedRootAlias::create`, the
`*Fixtures::create_*` builders). A control inherits a write location from anything it calls, directly
or through another helper, so this walks the call graph instead of pattern-matching one body.

Write locations:
  corpus  -- a path built from `workspace_root()`/`ws` joined into `dag` (or a literal
             `dag/test/fixture/...`), i.e. inside the tree the walker and claim runs read;
  private -- a path under `target/`, or a temp directory outside the walked roots;
  none    -- creates nothing.

Usage: currency_writes.py [repo] [ref]
"""
import re
import subprocess
import sys
import collections

REPO = sys.argv[1] if len(sys.argv) > 1 else "/home/briansrls/.worktrees/gunbc/bold-dove-139-merge"
REF = sys.argv[2] if len(sys.argv) > 2 else "HEAD"
PATH = "src/v1/stage0/src/cli_run/demand_acquire.rs"

src = subprocess.run(["git", "-C", REPO, "show", f"{REF}:{PATH}"],
                     capture_output=True, text=True, check=True).stdout

CORPUS = re.compile(r'ws\.join\(\s*"dag"|join\("dag"\)|"dag/test/fixture|"dag/gunbc|dag/test/claim')
PRIVATE = re.compile(r'join\(\s*"target"|temp_dir|TempDir|target/')
CREATE = re.compile(r'create_dir_all|fs::write|\.write\(|write_all|symlink|File::create')
CALL = re.compile(r'\b([a-z_][a-z0-9_]*)\s*\(')
TYPECALL = re.compile(r'\b([A-Z][A-Za-z0-9_]*)::(\w+)')

# every fn / method body in the file, keyed by name (the file is one module tree; helper names are unique)
bodies = {}
for m in re.finditer(r"\n(    )(?:pub(?:\([a-z]+\))? )?(?:async )?fn ([A-Za-z0-9_]+)[^\n]*\{", src):
    indent, name = len(m.group(1)), m.group(2)
    start = m.end()
    depth, i = 1, start
    while i < len(src) and depth:
        if src[i] == "{":
            depth += 1
        elif src[i] == "}":
            depth -= 1
        i += 1
    bodies.setdefault(name, src[start:i])

# impl-block methods (GovernedRootAlias::create etc.)
for m in re.finditer(r"\n        fn ([A-Za-z0-9_]+)[^\n]*\{", src):
    name = m.group(1)
    start = m.end()
    depth, i = 1, start
    while i < len(src) and depth:
        if src[i] == "{":
            depth += 1
        elif src[i] == "}":
            depth -= 1
        i += 1
    bodies.setdefault(name, src[start:i])


def classify(name, seen=frozenset()):
    """(creates, writes_corpus, writes_private) including everything reachable through calls."""
    body = bodies.get(name)
    if body is None or name in seen:
        return (False, False, False)
    creates = bool(CREATE.search(body))
    corpus = bool(CORPUS.search(body))
    private = bool(PRIVATE.search(body))
    callees = {c for c in CALL.findall(body) if c in bodies}
    callees |= {t for t, _ in TYPECALL.findall(body) if t in bodies}
    for c in callees:
        if c == name or c in seen:
            continue
        k, co, pr = classify(c, seen | {name})
        creates |= k
        corpus |= co
        private |= pr
    return (creates, corpus, private)


ADDED = sys.argv[3:] if len(sys.argv) > 3 else None
if ADDED:
    names = ADDED
else:
    names = sorted(n for n in bodies if n.startswith(("a_", "the_", "one_", "successive_")))
print(f"{'location':16} {'creates':8} control")
for n in names:
    if n not in bodies:
        print(f"{'NOT FOUND':16} {'-':8} {n}")
        continue
    creates, corpus, private = classify(n)
    loc = "CORPUS" if corpus else ("private" if private else ("none" if not creates else "OTHER"))
    print(f"{loc:16} {str(creates):8} {n}")
