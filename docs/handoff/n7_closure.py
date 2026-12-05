#!/usr/bin/env python3
"""Derive the n7 read set as the TEXTUAL import closure from the entry module.
Superset of the demand closure (reads are demanded from references; every reference
comes from a module in the import closure... imports may exceed demand: extra files are
reported so the census denominator is honest)."""
import re, os, sys
from collections import deque

wt = sys.argv[1]
entry = "src/v2/test/claim/parse/expression_bodied_fn_decl_parse.dag"
roots = ["", "src/v2/", "dag/"]  # module a.b.c may live at <wt>/a.b.c, src/v2/a/b/c.dag or dag/a/b/c.dag

def mod_to_file(mod):
    rest = mod[3:] if mod.startswith("v2.") else mod
    rest = rest.replace(".", "/")
    for r in roots:
        p = os.path.join(r + rest + ".dag")
        if os.path.exists(os.path.join(wt, p)):
            return p
    return None

def longest_module(dotted):
    parts = dotted.split(".")
    for k in range(len(parts), 1, -1):
        f = mod_to_file(".".join(parts[:k]))
        if f: return f
    return None

seen, missing, q = set(), set(), deque([entry])
seen.add(entry)
texts = {}
while q:
    p = q.popleft()
    text = open(os.path.join(wt, p), encoding="utf-8", errors="replace").read()
    texts[p] = text
    for m in re.finditer(r'^\s*import\s+([\w.]+)(\.\*)?\s*(\{[^}]*\})?', text, re.M):
        mod = m.group(1)
        f = mod_to_file(mod)
        if f is None:
            missing.add(mod); continue
        if f not in seen:
            seen.add(f); q.append(f)
    # qualified-path references (no import needed): any v2.a.b.... token
    for m in re.finditer(r'(?<![\w.])(v2(?:\.[A-Za-z_0-9]+){2,})\b', text):
        f = longest_module(m.group(1))
        if f and f not in seen:
            seen.add(f); q.append(f)
out = sorted(seen)
open("/tmp/readset_n7_import_closure.txt", "w").write("\n".join(out) + "\n")
print(f"closure_files={len(out)} missing={len(missing)}")
for m in sorted(missing): print("MISSING", m)
