#!/usr/bin/env python3
"""Instrument 2: source reading over the n7 read set, roster-head census by classification.

Usage: roster_census.py <read_set_file> <worktree>
  <read_set_file>: one path per line (repo-relative, as printed by the native route's
  Filesystem.Read lines, e.g. "dag/std/algebra.dag" or "src/v2/.../x.dag").

For each .dag file in the read set, find every CALL-HEAD occurrence of a roster surface
head (fold, map, all, filter, any, concat, count) — text where the head appears in call
position `head(` at a word boundary — and classify:
  declared_in_module : file declares `fn <head>`
  imported           : file has an import line naming <head> among members
  lexically_bound    : a binder named <head> appears in the same file's text in a
                       position that shadows a call head: parameter `head:`/`(head,`/
                       `fn(... head ...)` or `let head =` — coarse, per-file
  none               : none of the above — the population that refuses after the deletion
Limitations (reported to the manager verbatim): grep-based, per-file not per-scope;
method-call forms and dotted receivers (x.fold(...)) are SKIPPED (qualified head, not the
bare door); a binder in a different function than the site still counts as bound (false
bound); string literals containing `fold(` count (rare; excluded by a crude quote filter).
"""
import re, sys, os, json

HEADS = ["fold", "map", "all", "filter", "any", "concat", "count"]

def strip_strings(line):
    # crude: remove double-quoted spans
    return re.sub(r'"[^"]*"', '""', line)

def classify(path, text):
    lines = text.splitlines()
    code = [strip_strings(l) for l in lines]
    decl = {h for h in HEADS if re.search(r'\bfn\s+' + h + r'\b', text)}
    imp = set()
    for l in code:
        if l.strip().startswith("import"):
            for h in HEADS:
                if re.search(r'\b' + h + r'\b', l):
                    imp.add(h)
    binder = set()
    for h in HEADS:
        if re.search(r'\blet\s+' + h + r'\s*=', text) or \
           re.search(r'[\(,]\s*' + h + r'\s*:', text) or \
           re.search(r'\bfn\s*\([^)]*\b' + h + r'\b[^)]*\)', text):
            binder.add(h)
    sites = []
    for i, l in enumerate(code, 1):
        for h in HEADS:
            # bare call head: not preceded by '.' or word char, followed by '('
            for m in re.finditer(r'(?<![.\w])' + h + r'\s*\(', l):
                col = m.start() + 1
                if h in decl: cls = "declared_in_module"
                elif h in imp: cls = "imported"
                elif h in binder: cls = "lexically_bound"
                else: cls = "none"
                sites.append({"file": path, "line": i, "col": col, "head": h,
                              "class": cls, "text": lines[i-1].strip()[:120]})
    return sites

def main():
    rs, wt = sys.argv[1], sys.argv[2]
    paths = [p.strip() for p in open(rs) if p.strip() and p.strip().endswith(".dag")]
    all_sites, missing = [], []
    for p in paths:
        full = os.path.join(wt, p)
        if not os.path.exists(full):
            missing.append(p); continue
        all_sites += classify(p, open(full, encoding="utf-8", errors="replace").read())
    totals = {}
    for s in all_sites:
        totals.setdefault(s["head"], {}).setdefault(s["class"], 0)
        totals[s["head"]][s["class"]] += 1
    out = {"files": len(paths), "missing": missing, "sites": len(all_sites),
           "totals_by_head": totals,
           "none_sites": [s for s in all_sites if s["class"] == "none"]}
    print(json.dumps(out, indent=1))

main()
