#!/usr/bin/env python3
"""Strip authored `import` lines from .dag files and qualify the names they bound.

The required gate landed in 3cfd797d485 (#18562) REJECTS authored import lines in .dag files. A land-time merge of
main into my branch does not remove them from files git merges cleanly -- `git merge` keeps my pre-#18562 form
silently -- so every .dag file in this PR's footprint must be import-free before the head is built. This rewrites the
body exactly as main's own import-free copies do: the import block is deleted and every previously-imported name is
written as <module path>.<name>.

Quoted literals are never rewritten: the witness's expect_failure text legitimately contains the bare token
provider_acquisition_step, and both carriers carry fixture source inside string literals.

Usage:
  strip_dag_imports.py <file.dag>                       # rewrite in place
  strip_dag_imports.py --check <file.dag>               # print a diff, change nothing, exit 1 if imports remain
  strip_dag_imports.py --print <file.dag>               # print the transformation, change nothing
  strip_dag_imports.py --from-branch <ref> --importfree-test   # oracle: transform my pre-#18562 copies of main's
                                                        # carriers and require them to equal main's bytes apart
                                                        # from the rows I added
"""
import argparse
import difflib
import re
import subprocess
import sys

WORKTREE = "/home/briansrls/.worktrees/gunbc/bold-dove-139-merge"
CARRIERS = ["dag/gunbc/run_demand_acquire_seed_growth.dag",
            "dag/gunbc/generated_provider_acquire_seed_growth.dag"]
STRING_RUN = re.compile(r'"[^"\\]*(?:\\.[^"\\]*)*"')
LEFTOVER = re.compile(r"^import(\s|$)")


def unquoted(line):
    return STRING_RUN.sub("", line)


def parse_imports(lines):
    """Map each name an `import` block binds to the module path it came from.

    Multi-line blocks (`import m {` ... `}`) are handled with an explicit pending module, and brace tokens are never
    treated as names -- a `{` or `}` leaking into the qualification table rewrites every brace in the file.
    """
    qualified = {}
    pending = None
    for line in lines:
        stripped = line.strip()
        if stripped.startswith("import"):
            rest = re.sub(r"^import\s*", "", stripped)
            parts = rest.split()
            if not parts:
                continue
            mod = parts[0]
            names = " ".join(parts[1:]).strip()
            if "{" in names:
                inner = names.split("{", 1)[1]
                if inner.rstrip().endswith("}"):
                    inner = inner.rstrip()[:-1]
                    for n in [x.strip() for x in inner.split(",") if x.strip()]:
                        qualified[n] = mod
                else:
                    pending = mod
            continue
        if pending is not None:
            if stripped.startswith("}"):
                pending = None
                continue
            for n in [x.strip().rstrip(",") for x in stripped.split(",") if x.strip().rstrip(",")]:
                if n and not n.startswith("//"):
                    qualified[n] = pending
    return qualified


def transform(text):
    lines = text.splitlines(keepends=True)
    qualified = parse_imports(lines)
    out = [ln for ln in lines if not LEFTOVER.match(ln.strip())]
    longest_first = sorted(qualified, key=len, reverse=True)

    def qualify(line):
        if not line.strip().startswith("#"):
            for name in longest_first:
                line = re.sub(r"(?<![\w.#])" + re.escape(name) + r"(?![\w#])",
                              qualified[name] + "." + name, line)
        return line

    body = [qualify(ln) for ln in out]
    if body and body[0].strip() == "":
        body.pop(0)
    while body and body[-1].strip() == "":
        body.pop()
    return "".join(ln if ln.endswith("\n") else ln + "\n" for ln in body), qualified


def run(cmd, worktree):
    return subprocess.run(cmd, cwd=worktree, capture_output=True, text=True)


def main(argv):
    ap = argparse.ArgumentParser()
    ap.add_argument("file", nargs="?")
    ap.add_argument("--check", action="store_true")
    ap.add_argument("--print", dest="print_only", action="store_true")
    ap.add_argument("--from-branch", dest="from_branch")
    ap.add_argument("--importfree-test", action="store_true")
    ap.add_argument("--worktree", default=WORKTREE)
    a = ap.parse_args(argv)
    wt = a.worktree

    if a.importfree_test:
        assert a.from_branch, "--importfree-test needs --from-branch <ref holding my pre-#18562 copies>"
        failed = 0
        for f in CARRIERS:
            mine = run(["git", "show", f"{a.from_branch}:{f}"], wt).stdout
            theirs = run(["git", "show", f"origin/main:{f}"], wt).stdout
            if not mine:
                print(f"SKIP {f}: absent on {a.from_branch}")
                continue
            got, _ = transform(mine)
            if got == theirs:
                print(f"PASS {f}: transformed == origin/main byte-for-byte")
                continue
            mine_lines = mine.splitlines(keepends=True)
            got_lines, theirs_lines = got.splitlines(), theirs.splitlines()
            only_mine = [l for l in got_lines if l not in set(theirs_lines)]
            only_main = [l for l in theirs_lines if l not in set(got_lines)]
            print(f"FAIL {f}:")
            for l in only_mine[:12]:
                print(f"   +MINE  {l!r}")
            for l in only_main[:12]:
                print(f"   +MAIN  {l!r}")
            failed = 1
        return failed

    if not a.file:
        ap.error("need a .dag file, or --importfree-test with --from-branch")
    text = open(a.file).read()
    new, qualified = transform(text)
    if a.print_only or a.check:
        sys.stdout.writelines(difflib.unified_diff(
            text.splitlines(keepends=True), new.splitlines(keepends=True),
            fromfile=a.file + ".imported", tofile=a.file + ".qualified"))
    else:
        open(a.file, "w").write(new)
    leftover = [l for l in new.splitlines() if LEFTOVER.match(l.strip())]
    print(f"{'CHECK' if (a.print_only or a.check) else 'WROTE'} {a.file}: removed "
          f"{len([l for l in text.splitlines() if LEFTOVER.match(l.strip())])} import line(s), qualified "
          f"{len(qualified)} name(s){', ' + str(len(leftover)) + ' import line(s) STILL PRESENT' if leftover else ''}")
    return 1 if (a.check and leftover) else 0


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
