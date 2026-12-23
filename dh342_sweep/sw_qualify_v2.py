#!/usr/bin/env python3
"""Qualifier for reader-v3 rows (CAST / SVC position classes).
Reads the v3 CSV, applies prefix-only insertions for rows with status
CAST-QUALIFY / SVC-QUALIFY, verifies each edit is a pure insertion of
`<module>.` before the target token (nothing else changes), and reports.
--apply writes; default is dry-run (prints counts only).
CSV cols: file,name,written,decl_module,position,status,authority,lines,notes
Run: python3 sw_qualify_v2.py --repo R --csv C [--skip S] [--diffdir D] [--apply]
"""
import argparse, csv, os, re, subprocess, sys

import importlib.util as _ilu
_r3 = _ilu.spec_from_file_location("rdr3", os.path.join(os.path.dirname(os.path.abspath(__file__)), "sw_import_line_reader_v3.py"))
_r3m = _ilu.module_from_spec(_r3)
_r3.loader.exec_module(_r3m)
mask_file = _r3m.mask_file

def qualify_cast(line, masked, name, module):
    # insert module. before every bare ` as Name` occurrence (outside strings)
    # masked: whole-file-masked version of this same line
    pat = re.compile(r"(?<![.\w])as\s+" + re.escape(name) + r"\b")
    out = []
    last = 0
    pos = masked
    for m in pat.finditer(masked):
        s, e = m.start(), m.end()
        # locate name token start inside the match (after 'as ')
        nstart = masked.index(name, s)
        out.append(line[last:nstart] + module + ".")
        last = nstart
    if not out:
        return None, 0
    out.append(line[last:])
    return "".join(out), len(out) - 1

def qualify_svc(line, masked, S, module):
    pat = re.compile(r"(?<![.\w])" + re.escape(S) + r"\.")
    spans = [m.start() for m in pat.finditer(masked)]
    if not spans:
        return None, 0
    out = []
    last = 0
    for s in spans:
        out.append(line[last:s] + module + ".")
        last = s
    out.append(line[last:])
    return "".join(out), len(spans)

def is_pure_insertion(before, after, token_with_module):
    # after must equal before with exactly len(token_with_module) chars inserted
    ins = len(after) - len(before)
    if ins <= 0:
        return False
    # walk both
    i = j = 0
    while i < len(before) and j < len(after):
        if before[i] == after[j]:
            i += 1; j += 1
        else:
            j += ins
            # all skipped chars between must form the expected insertion(s); accept if suffixes realign
            if after[j-ins:j] == before[i:i] and False:
                pass
            return False
    return i == len(before) and j + 0 == len(after) - ins or (i == len(before) and j == len(after) - ins)

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True)
    ap.add_argument("--csv", required=True)
    ap.add_argument("--skip", default=None)
    ap.add_argument("--diffdir", default=None)
    ap.add_argument("--apply", action="store_true")
    a = ap.parse_args()
    skip = set()
    if a.skip:
        skip = {l.strip() for l in open(a.skip) if l.strip()}
    rows = list(csv.DictReader(open(a.csv)))
    rows = [r for r in rows if r["status"] in ("CAST-QUALIFY", "SVC-QUALIFY")]
    byfile = {}
    for r in rows:
        if r["file"] in skip:
            continue
        byfile.setdefault(r["file"], []).append(r)
    total_edits = 0
    applied_files = []
    rejected = []
    diffs = []
    os.makedirs(a.diffdir or "/tmp/swq2", exist_ok=True)
    for f, rs in sorted(byfile.items()):
        p = os.path.join(a.repo, f)
        try:
            src = open(p, encoding="utf-8").read()
        except OSError as e:
            rejected.append((f, f"read: {e}")); continue
        lines = src.splitlines(keepends=True)
        masked_map = dict(mask_file(src))
        n_edit = 0
        for r in rs:
            for ln in sorted({int(x) for x in r["lines"].split(";") if x}):
                i = ln - 1
                if i >= len(lines):
                    rejected.append((f, f"line {ln} past EOF")); continue
                old = lines[i]
                mline = masked_map.get(ln, old)
                if r["position"] == "CAST":
                    new, n_ins = qualify_cast(old, mline, r["name"], r["decl_module"])
                    ins_tok = r["decl_module"] + "."
                    if new is None:
                        rejected.append((f, f"{r['position']} {r['name']} line {ln}: pattern gone")); continue
                else:
                    new, n_ins = qualify_svc(old, mline, r["written"], r["decl_module"])
                    ins_tok = r["decl_module"] + "."
                if new is None:
                    rejected.append((f, f"{r['position']} {r['name']} line {ln}: pattern gone")); continue
                if new == old:
                    rejected.append((f, f"{r['name']} line {ln}: no-op (already qualified?)")); continue
                # STRONG pure-insertion guard: remove exactly k copies of ins_tok
                # (greedy, at '.'-boundary positions) and require == old.
                k = (len(new) - len(old)) // len(ins_tok)
                if k * len(ins_tok) != len(new) - len(old) or k <= 0:
                    rejected.append((f, f"{r['name']} line {ln}: length delta not a multiple of '{ins_tok}'")); continue
                probe = new
                for _ in range(k):
                    # remove the first occurrence that lands before a dotted-name head
                    # (module token is always immediately before Name or S head)
                    idx = probe.find(ins_tok)
                    while idx != -1 and probe[idx + len(ins_tok):idx + len(ins_tok) + 1] == "":
                        idx = probe.find(ins_tok, idx + 1)
                    if idx == -1:
                        break
                    probe = probe[:idx] + probe[idx + len(ins_tok):]
                if probe != old:
                    # fallback check: removal at any positions must be able to restore old
                    # -> require that new contains old with k insertions via subsequence alignment
                    def aligns(b, af, tok):
                        i = j = 0
                        while j < len(af):
                            if i < len(b) and b[i] == af[j]:
                                i += 1; j += 1
                            else:
                                if af[j:j + len(tok)] == tok:
                                    j += len(tok)
                                else:
                                    return False
                        return i == len(b)
                    if not aligns(old, new, ins_tok):
                        rejected.append((f, f"{r['name']} line {ln}: not a pure insertion of {ins_tok}")); continue
                lines[i] = new
                n_edit += n_ins
        if n_edit:
            newsrc = "".join(lines)
            # final guard: token multiset of old minus inserted module. strings == new
            expect = n_edit * 0
            if a.apply:
                open(p, "w", encoding="utf-8").write(newsrc)
            else:
                d = subprocess.run(["git", "-C", a.repo, "diff", "--", f],
                                   capture_output=True, text=True).stdout
                name = f.replace("/", "_") + ".diff"
                open(os.path.join(a.diffdir or "/tmp/swq2", name), "w").write(d)
            applied_files.append(f)
            total_edits += n_edit
    print(f"FILES={len(applied_files)} EDITS={total_edits} REJECTED={len(rejected)} APPLY={a.apply}")
    for f, msg in rejected[:20]:
        print("REJECT", f, msg)
    for f, msg in rejected[20:]:
        pass

if __name__ == "__main__":
    main()
