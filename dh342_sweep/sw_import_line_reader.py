#!/usr/bin/env python3
"""sw_import_line_reader.py v2 - pre-#18431 import-line authority reader + NO-IMPORT class
tests (a)-(e) per fierce-dove-781 ruling (relayed by stern-ant-257, msg_902fa808).

Read-only. For every (file, name) candidate:
  1) IMPORT-LINE AUTHORITY (unchanged core): the declaring module is the M in that file's
     pre-#18431 `import M { ..., Name, ... }`, read via `git show <pre>:<path>`. Never
     guessed from spelling; the qualify tool may confirm, never replaces. -> CONFIRM.
  2) NO-IMPORT class (no pre-#18431 import names it): apply tests a-e against the CURRENT
     tree (--repo working tree):
     a. exactly one declaration across dag/ AND src/ (any modifier before type/data);
        more than one (incl. both std trees) -> HOLD-MULTI-DECL
     b. declaring file's `module X` line matches its path -> else HOLD-MODULE-PATH
     c. using file does not declare the name (DECLARED-IN-FILE) and the name is not a type
        parameter or local binder in the file's binder set -> HOLD-BINDER
     d. type position only. If the name appears ANYWHERE tree-wide as a variant/constructor
        (`| Name`) and the using file also has non-type-position occurrences -> HOLD-VARIANT;
        if variant exists but all occurrences are type position -> qualify ("position settles").
     e. kernel/container spellings meant to stay bare, READ from the compiler source
        (dag/std/types.dag kernel_type_set + container_type_arity literals + carrier rows
        in std/algebra.dag) -> HOLD-KERNEL. No hand list.
  Statuses: CONFIRM | NOIMPORT-QUALIFY | HOLD-NO-IMPORT | HOLD-MULTI-MODULE |
    HOLD-FILE-ABSENT-PRE | HOLD-UNPARSEABLE-IMPORTS | DECLARED-IN-FILE | LEGAL-not-in-R |
    HOLD-MULTI-DECL | HOLD-MODULE-PATH | HOLD-BINDER | HOLD-VARIANT | HOLD-KERNEL
CSV: file,name,module,import_lineno,status,authority,tp_lines,notes
  authority = IMPORT-LINE | DECLARATION | - ; tp_lines = semicolon list of 1-based lines
  classified as type position (empty for non-qualify rows).
Usage: sw_import_line_reader.py --repo W --pre REV --tsv PATH --out PATH [--names RSET]
"""
import argparse, csv, os, re, subprocess, sys

KERNEL_TYPES_DAG = "dag/std/types.dag"
ALGEBRA_DAG = "dag/std/algebra.dag"

def git_show(repo, rev, path):
    r = subprocess.run(["git", "-C", repo, "show", f"{rev}:{path}"],
                       capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None

IMPORT_HEAD = re.compile(r"^\s*import\s+([A-Za-z0-9_.]+)\s*\{")
DECL = re.compile(r"^\s*(type|data|fn)\s+([A-Za-z0-9_]+)")

def parse_imports(src):
    rows = []
    lines = src.splitlines()
    i = 0
    ok = True
    while i < len(lines):
        m = IMPORT_HEAD.match(lines[i])
        if not m:
            i += 1
            continue
        module = m.group(1)
        start_line = i + 1
        buf = lines[i][m.end():]
        depth = 1
        j = i
        closed = False
        while True:
            k = 0
            while k < len(buf):
                c = buf[k]
                if c == "{":
                    depth += 1
                elif c == "}":
                    depth -= 1
                    if depth == 0:
                        closed = True
                        break
                k += 1
            if closed:
                buf = buf[:k]
                break
            j += 1
            if j >= len(lines):
                ok = False
                break
            buf += "\n" + lines[j]
        if not ok:
            return None
        seg_lines = buf.split("\n")
        base_line = start_line
        for sl in seg_lines:
            for nm in re.findall(r"[A-Za-z0-9_]+", sl):
                rows.append((module, nm, base_line))
            base_line += 1
        i = j + 1
    return rows

def bare_occurrences(src, name):
    """1-based line numbers where name occurs as a bare token (no leading dot, not part of
    a longer identifier). Skips whole import statements."""
    out = []
    pat = re.compile(r"(?<![.\w])" + re.escape(name) + r"(?!\w)")
    in_import = False
    for idx, line in enumerate(src.splitlines(), 1):
        if re.match(r"^\s*import\b", line):
            in_import = "{" not in line or line.count("}") < line.count("{")
            continue
        if in_import:
            in_import = line.count("}") < line.count("{")
            continue
        if pat.search(line):
            out.append(idx)
    return out

TP_PATTERNS = [
    re.compile(r"[:\-]>\s*" + "NAME" + r"\b"),          # return annotation  -> Name
    re.compile(r":\s*" + "NAME" + r"\b"),                # annotation         : Name
    re.compile(r"\b[A-Z][A-Za-z0-9_]*<[^>]*\b" + "NAME" + r"\b"),  # inside generics
    re.compile(r"\b" + "NAME" + r"\s*<"),                # head of type args  Name<...>
    re.compile(r"\bwhere\b[^=\n]*\b" + "NAME" + r"\b"),  # where clause
]

def classify_type_positions(src, name, lines_1based):
    tp = []
    pats = [p.pattern.replace("NAME", re.escape(name)) for p in TP_PATTERNS]
    pats = [re.compile(p) for p in pats]
    for ln in lines_1based:
        line = src.splitlines()[ln - 1]
        if any(p.search(line) for p in pats):
            tp.append(ln)
    return tp

def module_from_path(rel):
    r = rel
    for root in ("dag/", "src/v2/", "src/"):
        if r.startswith(root):
            r = r[len(root):]
            break
    if r.endswith(".dag"):
        r = r[:-4]
    return r.replace("/", ".")

MODULE_LINE = re.compile(r"^\s*module\s+([A-Za-z0-9_.]+)\s*$", re.M)

IDENT = re.compile(r"^[A-Za-z_][A-Za-z0-9_]*$")

# F4: declaration keywords admitted in type position, per the v1 grammar (src/v1/02_parse.dag
# ExpectKeyword rows: "resource" :4341, "service" :3483, "capability", "operation", "fn";
# plus type/data). fn declares values, not type-position names, so it is excluded.
DECL_KW = {"type", "data", "resource", "service", "capability", "operation"}

def decl_tokens(line):
    """Return (kind, name) if line is a type/data/resource/service/capability/operation
    declaration with any modifiers before the keyword; None otherwise. Token-based."""
    toks = line.strip().split()
    if not toks or toks[0].startswith("//"):
        return None
    for i, t in enumerate(toks):
        if t in DECL_KW:
            if i > 3:
                return None
            if any(not IDENT.match(x) for x in toks[:i]):
                return None
            if i + 1 >= len(toks):
                return None
            nm = toks[i + 1].split("<")[0].rstrip(",;:{(")
            return (t, nm) if IDENT.match(nm) else None
        if not IDENT.match(t):
            return None
    return None

def module_line_of(src):
    m = MODULE_LINE.search(src)
    return m.group(1) if m else None

TEST_ROOTS = ("dag/test/", "src/v2/test/", "src/v1/tests/")

def test_root(path):
    """Return the test tree a path belongs to, or None. The three named roots, plus any
    fixtures/ subtree (cut at its first /fixtures/)."""
    for r in TEST_ROOTS:
        if path.startswith(r):
            return r
    i = path.find("/fixtures/")
    if i >= 0:
        return path[:i + len("/fixtures/")]
    if path.startswith("fixtures/"):
        return "fixtures/"
    return None

def tree_scans(repo):
    """One pass over tracked .dag files of the working tree. Returns:
       decls: name -> [(relpath, kind)] for type/data declarations (modifiers allowed)
       variants: set of names appearing as `| Name` arms OR as a member of a single-line
         union `type X = A | B | C` (any position, incl. first after `=`)
       kernel: set of built-in spellings READ from compiler source."""
    r = subprocess.run(["git", "-C", repo, "ls-files", "*.dag"],
                       capture_output=True, text=True)
    files = [f for f in r.stdout.splitlines() if f.endswith(".dag")]
    decls = {}
    variants = set()
    file_members = {}
    for f in files:
        try:
            with open(os.path.join(repo, f), "r", encoding="utf-8", errors="replace") as fh:
                src = fh.read()
        except OSError:
            continue
        lines = src.splitlines()
        i = 0
        while i < len(lines):
            line = lines[i]
            dm = decl_tokens(line)
            if dm:
                decls.setdefault(dm[1], []).append((f, dm[0]))
                if "=" in line:
                    rhs = line.split("=", 1)[1].strip()
                    if rhs == "":
                        # F3: union head with first member on the next non-empty line
                        j = i + 1
                        while j < len(lines) and not lines[j].strip():
                            j += 1
                        if j < len(lines):
                            mm2 = re.match(r"\s*([A-Za-z_][A-Za-z0-9_]*)", lines[j])
                            if mm2 and mm2.group(1) not in DECL_KW:
                                variants.add(mm2.group(1))
                                decls.setdefault(mm2.group(1), []).append((f, "member"))
                                file_members.setdefault(f, set()).add(mm2.group(1))
                    elif "|" in rhs:
                        # F2: single-line union members (any position)
                        for member in rhs.split("|"):
                            mm2 = re.match(r"\s*([A-Za-z_][A-Za-z0-9_]*)", member)
                            if mm2:
                                variants.add(mm2.group(1))
                                decls.setdefault(mm2.group(1), []).append((f, "member"))
                                file_members.setdefault(f, set()).add(mm2.group(1))
            vm = re.match(r"^\s*\|\s*([A-Za-z0-9_]+)\b", line)
            if vm:
                variants.add(vm.group(1))
                decls.setdefault(vm.group(1), []).append((f, "member"))
                file_members.setdefault(f, set()).add(vm.group(1))
            i += 1
    kernel = set()
    try:
        with open(os.path.join(repo, KERNEL_TYPES_DAG), "r", encoding="utf-8") as fh:
            tsrc = fh.read()
        m = re.search(r"data\s+kernel_type_set[^{]*\{(.*?)\}", tsrc, re.S)
        if m:
            kernel |= set(re.findall(r'"([A-Za-z0-9_]+)"', m.group(1)))
        m2 = re.search(r"data\s+container_type_arity[^\n]*", tsrc)
        if m2:
            kernel |= set(re.findall(r'"([A-Za-z0-9_]+)"', m2.group(0)))
    except OSError:
        pass
    try:
        with open(os.path.join(repo, ALGEBRA_DAG), "r", encoding="utf-8") as fh:
            asrc = fh.read()
        m3 = re.search(r"fn\s+carrier_container_arity_rows.*?\{(.*?)\n\}", asrc, re.S)
        if m3:
            for nm in re.findall(r'"([A-Za-z0-9_]+)"\s*,\s*\d', m3.group(1)):
                kernel.add(nm)
    except OSError:
        pass
    return decls, variants, kernel, file_members

BINDER_PATTERNS = [
    re.compile(r"\blet\s+([A-Za-z0-9_]+)\b"),
    re.compile(r"\(([A-Za-z0-9_]+)\s*:"),
    re.compile(r",\s*([A-Za-z0-9_]+)\s*:"),
    re.compile(r"^\s*(?:[A-Za-z_]+\s+)*(?:fn|type|data)\s+[A-Za-z0-9_]+\s*<([^<>]+)>"),
    re.compile(r"([A-Za-z0-9_]+)\s*=>"),
]

def binder_set(src):
    names = set()
    for line in src.splitlines():
        for p in BINDER_PATTERNS:
            m = p.search(line)
            if not m:
                continue
            if m.groups() and "," in (m.group(1) or ""):
                for piece in m.group(1).split(","):
                    piece = piece.strip().split(":")[0].strip()
                    if piece:
                        names.add(piece)
            else:
                names.add(m.group(1))
    return names

def main():
    ap = argparse.ArgumentParser()
    ap.add_argument("--repo", required=True)
    ap.add_argument("--pre", required=True)
    ap.add_argument("--tsv", required=True)
    ap.add_argument("--out", required=True)
    ap.add_argument("--names", default=None)
    a = ap.parse_args()

    rset = None
    if a.names:
        with open(a.names) as f:
            rset = {l.strip() for l in f if l.strip() and not l.startswith("#")}

    decls, variants, kernel, file_members = tree_scans(a.repo)

    cands = []
    with open(a.tsv) as f:
        for line in f:
            line = line.rstrip("\n")
            if not line.strip():
                continue
            parts = line.split("\t")
            if len(parts) < 2:
                continue
            path = parts[0].strip()
            names = sorted(set(t.split(":")[0] for t in parts[1].split() if t))
            for nm in names:
                cands.append((path, nm))

    blob_cache = {}
    cur_cache = {}
    def cur(path):
        if path not in cur_cache:
            try:
                with open(os.path.join(a.repo, path), "r", encoding="utf-8", errors="replace") as fh:
                    cur_cache[path] = fh.read()
            except OSError:
                cur_cache[path] = None
        return cur_cache[path]

    counts = {}
    def bump(k):
        counts[k] = counts.get(k, 0) + 1

    with open(a.out, "w", newline="") as out:
        w = csv.writer(out)
        w.writerow(["file", "name", "module", "import_lineno", "status", "authority", "tp_lines", "notes"])
        for path, name in sorted(set(cands)):
            if rset is not None and name not in rset:
                w.writerow([path, name, "-", 0, "LEGAL-not-in-R", "-", "", ""])
                bump("LEGAL-not-in-R")
                continue
            key = path
            if key not in blob_cache:
                blob_cache[key] = git_show(a.repo, a.pre, path)
            pre_src = blob_cache[key]
            if pre_src is None:
                w.writerow([path, name, "-", 0, "HOLD-FILE-ABSENT-PRE", "-", "", ""])
                bump("HOLD-FILE-ABSENT-PRE")
                continue
            imports = parse_imports(pre_src)
            if imports is None:
                w.writerow([path, name, "-", 0, "HOLD-UNPARSEABLE-IMPORTS", "-", "", ""])
                bump("HOLD-UNPARSEABLE-IMPORTS")
                continue
            mods = sorted({m for (m, n, _l) in imports if n == name})
            csrc = cur(path)
            if csrc is None:
                w.writerow([path, name, "-", 0, "HOLD-FILE-ABSENT-PRE", "-", "", "current tree"])
                bump("HOLD-FILE-ABSENT-PRE")
                continue
            if name in kernel:
                w.writerow([path, name, "-", 0, "HOLD-KERNEL", "-", "", "read from compiler source"])
                bump("HOLD-KERNEL")
                continue
            declared_here = name in file_members.get(path, set())
            if not declared_here:
                for l in csrc.splitlines():
                    dm = decl_tokens(l)
                    if dm and dm[1] == name:
                        declared_here = True
                        break
            if declared_here:
                w.writerow([path, name, "-", 0, "DECLARED-IN-FILE", "-", "", ""])
                bump("DECLARED-IN-FILE")
                continue
            if len(mods) == 1:
                w.writerow([path, name, mods[0],
                            next(l for (m, n, l) in imports if n == name and m == mods[0]),
                            "CONFIRM", "IMPORT-LINE", "", ""])
                bump("CONFIRM")
                continue
            if len(mods) > 1:
                w.writerow([path, name, "|".join(mods), 0, "HOLD-MULTI-MODULE", "-", "", ""])
                bump("HOLD-MULTI-MODULE")
                continue
            # --- NO-IMPORT class: tests a-e ---
            # F1: a declaration inside a test tree is invisible to users outside that same
            # test tree, both for (a)'s count and as an authority.
            use_root = test_root(path)
            dl_all = decls.get(name, [])
            dl = []
            for (f, k) in dl_all:
                dr = test_root(f)
                if dr is None:
                    dl.append((f, k))
                elif use_root is not None and dr == use_root:
                    dl.append((f, k))
            if not dl and dl_all:
                w.writerow([path, name, "-", 0, "HOLD-TEST-DECL", "-", "",
                            "decl only in a test tree"])
                bump("HOLD-TEST-DECL")
                continue
            if len(dl) != 1:
                w.writerow([path, name, "|".join(sorted({f for f, _ in dl})), 0,
                            "HOLD-MULTI-DECL", "-", "", f"n={len(dl)}"])
                bump("HOLD-MULTI-DECL")
                continue
            decl_file, _kind = dl[0]
            dsrc = cur(decl_file)
            if dsrc is None:
                w.writerow([path, name, "-", 0, "HOLD-MODULE-PATH", "-", "", "decl file unreadable"])
                bump("HOLD-MODULE-PATH")
                continue
            ml = module_line_of(dsrc)
            want = module_from_path(decl_file)
            if ml != want:
                w.writerow([path, name, want, 0, "HOLD-MODULE-PATH", "-", "", f"module={ml}"])
                bump("HOLD-MODULE-PATH")
                continue
            occ = bare_occurrences(csrc, name)
            if not occ:
                w.writerow([path, name, want, 0, "NO-BOCCUR", "-", "", "no bare read on current tree"])
                bump("NO-BOCCUR")
                continue
            bs = binder_set(csrc)
            if name in bs:
                w.writerow([path, name, want, 0, "HOLD-BINDER", "-", "", "name is a binder in file"])
                bump("HOLD-BINDER")
                continue
            tp = classify_type_positions(csrc, name, occ)
            non_tp = [l for l in occ if l not in tp]
            has_variant = name in variants
            if has_variant and non_tp:
                w.writerow([path, name, want, 0, "HOLD-VARIANT", "-", "",
                            f"variant tree-wide; non-TP lines {';'.join(map(str, non_tp))[:120]}"])
                bump("HOLD-VARIANT")
                continue
            if not tp:
                w.writerow([path, name, want, 0, "HOLD-NO-TP", "-", "", "no type-position read"])
                bump("HOLD-NO-TP")
                continue
            notes = []
            if has_variant:
                notes.append("variant tree-wide, position settles (all TP)")
            if non_tp:
                notes.append(f"non-TP left alone: {';'.join(map(str, non_tp))[:120]}")
            w.writerow([path, name, want, 0, "NOIMPORT-QUALIFY", "DECLARATION",
                        ";".join(map(str, tp)), "; ".join(notes)])
            bump("NOIMPORT-QUALIFY")
    for k in sorted(counts):
        print(f"COUNT {k} {counts[k]}")
    print(f"OK out={a.out}")

if __name__ == "__main__":
    main()
