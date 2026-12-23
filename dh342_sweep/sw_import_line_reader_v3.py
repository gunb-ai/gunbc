#!/usr/bin/env python3
"""Reader v3: adds two position classes on top of reader v2's gates, per
node compiler-closure-names-homed-and-types-merged / leaf leftover-short-names-sweep:
  CAST  - `expr as Name` casts, Name uppercase-initial, scanned outside string literals.
  SVC   - calls through a dotted service name written WITHOUT its module path
          (`service gcp.IAM` in module extdeps.cloud.gcp.iam; call `gcp.IAM.M(...)`
          -> qualified form `extdeps.cloud.gcp.iam.gcp.IAM.M(...)`).
Gates (same as v2 ruling): single tree-wide declaration, declaring module line matches
path, not declared in the using file, not a binder there, not a kernel spelling.
CSV: file,name,written,decl_module,position,status,authority,lines,notes
Run: python3 sw_import_line_reader_v3.py --repo R --out O [--only cast,svc] [--names f]
"""
import argparse, csv, importlib.util, os, re, subprocess, sys

HERE = os.path.dirname(os.path.abspath(__file__))
spec = importlib.util.spec_from_file_location("rdr2", os.path.join(HERE, "sw_import_line_reader.py"))
rdr2 = importlib.util.module_from_spec(spec)
spec.loader.exec_module(rdr2)

def mask_file(src):
    """Whole-file string masking: returns list of (line_no, code_only_line).
    Strings may span lines; masked chars become spaces, quotes stay."""
    out = []
    in_str = False
    prev_bs = False
    for i, line in enumerate(src.splitlines(), 1):
        chars = []
        for ch in line:
            if in_str:
                if ch == '"' and not prev_bs:
                    in_str = False
                    chars.append('"')
                elif ch == "\\":
                    prev_bs = not prev_bs
                    chars.append(' ')
                else:
                    if ch != "\\":
                        prev_bs = False
                    chars.append(' ')
            else:
                if ch == '"':
                    in_str = True
                    prev_bs = False
                    chars.append('"')
                else:
                    prev_bs = False
                    chars.append(ch)
        out.append((i, "".join(chars)))
    return out

SERVICE_DECL = re.compile(r"^\s*(?:[A-Za-z_]+\s+)*service\s+([A-Za-z0-9_]+(?:\.[A-Za-z0-9_]+)+)")

def svc_declarations(repo):
    """written dotted name -> list of (relpath, module)"""
    out = {}
    files = subprocess.run(["git", "-C", repo, "ls-files", "*.dag"],
                           capture_output=True, text=True).stdout.split()
    for rel in files:
        p = os.path.join(repo, rel)
        try:
            with open(p, "r", encoding="utf-8", errors="replace") as fh:
                src = fh.read()
        except OSError:
            continue
        mod = rdr2.module_line_of(src)
        for line in src.splitlines():
            m = SERVICE_DECL.match(line)
            if m and "." in m.group(1):
                out.setdefault(m.group(1), []).append((rel, mod))
    return out

def code_lines(src):
    """1-based line numbers of code-only lines, whole-file string masking."""
    return mask_file(src)

def module_prefix_present(stripped, start, mod):
    """True if the text right before position `start` ends with mod + '.'"""
    seg = mod + "."
    return stripped[max(0, start - len(seg)):start] == seg

def scan_cast(repo, decls, kernel, paths, name_filter=None):
    rows = []
    for rel in paths:
        p = os.path.join(repo, rel)
        try:
            with open(p, "r", encoding="utf-8", errors="replace") as fh:
                src = fh.read()
        except OSError:
            continue
        own = rdr2.decl_names_in(src) if hasattr(rdr2, "decl_names_in") else set()
        if not own:
            own = set()
            for line in src.splitlines():
                dt = rdr2.decl_tokens(line)
                if dt:
                    own.add(dt[1])
        binders = rdr2.binder_set(src)
        hits = {}
        for ln, s in code_lines(src):
            for m in re.finditer(r"(?<![.\w])as\s+([A-Z][A-Za-z0-9_]*)\b", s):
                nm = m.group(1)
                if name_filter and nm not in name_filter:
                    continue
                hits.setdefault(nm, []).append(ln)
        for nm, lns in sorted(hits.items()):
            if nm in kernel:
                rows.append([rel, nm, nm, "-", "CAST", "HOLD-KERNEL", "-", ";".join(map(str, lns)), "built-in stays bare"]); continue
            ds = decls.get(nm, [])
            ds_files = sorted({d[0] for d in ds})
            if not ds_files:
                rows.append([rel, nm, nm, "-", "CAST", "HOLD-NO-DECL", "-", ";".join(map(str, lns)), "type parameter or local"]); continue
            if rel in ds_files:
                rows.append([rel, nm, nm, "-", "CAST", "DECLARED-IN-FILE", "-", ";".join(map(str, lns)), ""]); continue
            if nm in binders:
                rows.append([rel, nm, nm, "-", "CAST", "HOLD-BINDER", "-", ";".join(map(str, lns)), ""]); continue
            if len(ds_files) > 1:
                rows.append([rel, nm, nm, "-", "CAST", "HOLD-MULTI-DECL", "-", ";".join(map(str, lns)), ",".join(ds_files[:3])]); continue
            decl_path, kind = ds[0]
            dsrc = None
            try:
                with open(os.path.join(repo, decl_path), encoding="utf-8", errors="replace") as fh:
                    dsrc = fh.read()
            except OSError:
                pass
            want = rdr2.module_from_path(decl_path)
            have = rdr2.module_line_of(dsrc) if dsrc else None
            if have != want:
                rows.append([rel, nm, nm, want, "CAST", "HOLD-MODULE-PATH", "DECLARATION", ";".join(map(str, lns)), f"decl module line {have}"]); continue
            rows.append([rel, nm, nm, want, "CAST", "CAST-QUALIFY", "DECLARATION", ";".join(map(str, lns)), ""])
    return rows

def all_modules(repo):
    mods = set()
    for rel in subprocess.run(["git", "-C", repo, "ls-files", "*.dag"],
                              capture_output=True, text=True).stdout.split():
        try:
            with open(os.path.join(repo, rel), encoding="utf-8", errors="replace") as fh:
                m = rdr2.module_line_of(fh.read())
        except OSError:
            m = None
        if m:
            mods.add(m)
    return mods

def scan_svc(repo, svc_decls, paths, name_filter=None, modules=None):
    rows = []
    for rel in paths:
        p = os.path.join(repo, rel)
        try:
            with open(p, "r", encoding="utf-8", errors="replace") as fh:
                src = fh.read()
        except OSError:
            continue
        own = set()
        for line in src.splitlines():
            dt = rdr2.decl_tokens(line)
            if dt:
                own.add(dt[1])
            ms = SERVICE_DECL.match(line)
            if ms:
                own.add(ms.group(1))
        binders = rdr2.binder_set(src)
        hits = {}
        names = sorted([S for S in svc_decls if not name_filter or S in name_filter], key=len, reverse=True)
        if not names:
            continue
        if not hasattr(scan_svc, "_pat_cache"):
            scan_svc._pat_cache = {}
        key = tuple(names)
        pat = scan_svc._pat_cache.get(key)
        if pat is None:
            pat = re.compile(r"(?<![.\w])(" + "|".join(re.escape(S) for S in names) + r")\.")
            scan_svc._pat_cache[key] = pat
        cl = code_lines(src)
        for ln, s in cl:
            for m in pat.finditer(s):
                hits.setdefault(m.group(1), []).append(ln)
        for S, lns in sorted(hits.items()):
            if modules and S in modules:
                rows.append([rel, S, S, "-", "SVC", "HOLD-MODULE-COLLISION", "-", ";".join(map(str, lns)), "receiver name is also a module path"]); continue
            ds = svc_decls[S]
            files = sorted({d[0] for d in ds})
            mods = sorted({d[1] for d in ds if d[1]})
            if len(files) > 1:
                rows.append([rel, S, S, "-", "SVC", "HOLD-MULTI-DECL", "-", ";".join(map(str, lns)), ",".join(files[:3])]); continue
            decl_path, mod = ds[0]
            if mod is None:
                rows.append([rel, S, S, "-", "SVC", "HOLD-MODULE-PATH", "DECLARATION", ";".join(map(str, lns)), "no module line"]); continue
            want = rdr2.module_from_path(decl_path)
            if mod != want:
                rows.append([rel, S, S, want, "SVC", "HOLD-MODULE-PATH", "DECLARATION", ";".join(map(str, lns)), f"decl module line {mod}"]); continue
            head = S.split(".")[0]
            if S in own and rel in files:
                rows.append([rel, S, S, mod, "SVC", "DECLARED-IN-FILE", "-", ";".join(map(str, lns)), "service declared in this file"]); continue
            if head in binders:
                rows.append([rel, S, S, mod, "SVC", "HOLD-BINDER", "-", ";".join(map(str, lns)), "file binder shadows head"]); continue
            rows.append([rel, S, S, mod, "SVC", "SVC-QUALIFY", "DECLARATION", ";".join(map(str, lns)), ""])
    return rows

def pre_import_class(repo, rev, rel, name, mod):
    # fierce-dove-781 authority rule: at the pre-#18431 rev, does an import settle the read?
    out = subprocess.run(["git", "-C", repo, "show", f"{rev}:{rel}"],
                         capture_output=True, text=True)
    if out.returncode != 0:
        return "FILE-NEW-SINCE-BASE", ""
    imps = []; buf = None
    for l in out.stdout.split("\n"):
        ls = l.strip()
        if buf is not None:
            buf += " " + ls
            if "}" in ls: imps.append(buf); buf = None
        elif ls.startswith("import "):
            if "{" in ls and "}" not in ls: buf = ls
            else: imps.append(ls)
    for i in imps:
        m = re.match(r'import\s+([\w.]+)(?:\s*\{\s*([^}]*)\})?', i)
        if not m: continue
        ppath, names = m.group(1), m.group(2)
        if names is not None:
            if name in [x.strip() for x in names.split(",") if x.strip()]:
                return "NAME_IMPORT", i
        else:
            if ppath == mod or ppath == mod.rsplit(".", 1)[0]:
                return "PARENT_IMPORT", i
    return "NONE", ""

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--only", default="cast,svc")
    ap.add_argument("--names", default=None)
    ap.add_argument("--authority-base", default="05ddea727be8")
    a = ap.parse_args()
    nf = None
    if a.names:
        nf = {l.strip() for l in open(a.names) if l.strip() and not l.startswith("#")}
    decls, variants, kernel, file_members = rdr2.tree_scans(a.repo)
    paths = subprocess.run(["git", "-C", a.repo, "ls-files", "*.dag"],
                           capture_output=True, text=True).stdout.split()
    rows = []
    if "cast" in a.only:
        rows += scan_cast(a.repo, decls, kernel, paths, nf)
    if "svc" in a.only:
        svc = svc_declarations(a.repo)
        rows += scan_svc(a.repo, svc, paths, nf, modules=all_modules(a.repo))
    with open(a.out, "w", newline="") as fh:
        w = csv.writer(fh)
        w.writerow(["file", "name", "written", "decl_module", "position", "status", "authority", "lines", "notes", "pre_import_class", "pre_import_line"])
        for r in sorted(rows):
            if r[5] in ("CAST-QUALIFY", "SVC-QUALIFY"):
                cls, line = pre_import_class(a.repo, a.authority_base, r[0], r[2], r[3])
                r = r + [cls, line]
            else:
                r = r + ["-", ""]
            w.writerow(r)
    from collections import Counter
    c = Counter(r[4] + "|" + r[5] for r in rows)
    for k, v in c.most_common():
        print(f"{v:6d}  {k}")
    print("total rows:", len(rows), "out:", a.out)

if __name__ == "__main__":
    main()
