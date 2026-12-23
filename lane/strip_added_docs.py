#!/usr/bin/env python3
"""Delete the explanatory Rust comments this branch ADDS, per the source-prose rule.

The fleet rule a reviewer enforces on this repo is that a Rust file carries no explanatory prose:
what a control means is carried by its name and by its checks (an assertion message is data a check
compares, so it stays). Anything a comment states as a RULE therefore has to become a check or it
goes away -- and an explanation that cannot become a check was not a rule.

What it removes, and only where this branch introduced it:
  * a line whose first non-blank characters are `///` or `//` (a comment-only line), when that line
    appears as an ADDED line in `git diff base...head`;
  * nothing else. Attributes, code, string contents, trailing comments after code, and every comment
    main already had are untouched, so a reviewer's diff shows only my own prose leaving.

Safety, in order:
  * it reads the diff from the commits you name, so it cannot guess;
  * it refuses to write unless the working tree is clean, so an apply is one reviewable edit;
  * it re-reads each targeted line before writing and refuses if the text differs from the diff;
  * `--apply` is opt-in; the default is a dry run that prints counts and a sample.

Usage:
  strip_added_docs.py <repo> <base> <head> [--apply]
"""
import re
import subprocess
import sys
import collections

HUNK = re.compile(r"^@@ -\d+(?:,\d+)? \+(\d+)(?:,(\d+))? @@")


def lines_starting_outside_strings(text):
    """Set of 1-based line numbers whose first non-blank character is reached while NOT inside a
    string literal.

    This exists because the controls in this file author `.dag` sources as Rust string literals. A
    fixture's own comment line begins with `//` exactly like a Rust comment, and a naive line rule
    would delete it and silently corrupt the fixture the control reads. The walk understands raw
    strings (`r"`, `r#"`, `r##" ... "##`) and ordinary strings with escapes, so a line is only a
    candidate when the file's lexical state at its first character is plain code.
    """
    outside = set()
    i, n, line = 0, len(text), 1
    outside.add(line)
    state = "code"          # code | str | raw
    hash_count = 0
    while i < n:
        c = text[i]
        if c == "\n":
            line += 1
            if state == "code":
                outside.add(line)
            i += 1
            continue
        if state == "code":
            if c == "r" and i + 1 < n and text[i + 1] in '"#':
                j = i + 1
                hashes = 0
                while j < n and text[j] == "#":
                    hashes += 1
                    j += 1
                if j < n and text[j] == '"':
                    state, hash_count = "raw", hashes
                    i = j + 1
                    continue
            elif c == '"':
                state = "str"
            elif c == "/" and i + 1 < n and text[i + 1] == "/":
                while i < n and text[i] != "\n":
                    i += 1
                continue
            elif c == "/" and i + 1 < n and text[i + 1] == "*":
                depth = 1
                i += 2
                while i < n and depth:
                    if text.startswith("/*", i):
                        depth += 1
                        i += 2
                    elif text.startswith("*/", i):
                        depth -= 1
                        i += 2
                    else:
                        if text[i] == "\n":
                            line += 1
                            outside.add(line)
                        i += 1
                continue
            i += 1
        elif state == "str":
            if c == "\\":
                i += 2
                continue
            if c == '"':
                state = "code"
            i += 1
        else:  # raw
            if c == '"':
                k = i + 1
                got = 0
                while k < n and text[k] == "#" and got < hash_count:
                    got += 1
                    k += 1
                if got == hash_count:
                    state = "code"
                    i = k
                    continue
            i += 1
    return outside


def parse_added_comment_lines(repo, base, head):
    """Return {path: [(new_line_number, text), ...]} for comment-only lines this diff adds."""
    out = collections.OrderedDict()
    files = subprocess.run(
        ["git", "-C", repo, "diff", "--name-only", f"{base}...{head}", "--", "*.rs"],
        capture_output=True, text=True, check=True).stdout.split()
    for path in files:
        diff = subprocess.run(
            ["git", "-C", repo, "diff", "--unified=3", f"{base}...{head}", "--", path],
            capture_output=True, text=True, check=True).stdout.splitlines()
        new_no = None
        hits = []
        for line in diff:
            m = HUNK.match(line)
            if m:
                new_no = int(m.group(1))
                continue
            if new_no is None or line.startswith(("+++", "---")):
                continue
            if line.startswith("+"):
                body = line[1:]
                if body.lstrip().startswith(("//", "///")):
                    hits.append((new_no, body))
                new_no += 1
            elif line.startswith("-"):
                pass
            else:
                new_no += 1
        if hits:
            text = subprocess.run(["git", "-C", repo, "show", f"{head}:{path}"],
                                  capture_output=True, text=True, check=True).stdout
            allowed = lines_starting_outside_strings(text)
            kept = [(n, t) for (n, t) in hits if n in allowed]
            dropped = len(hits) - len(kept)
            if dropped:
                print(f"{path}: skipped {dropped} comment-looking line(s) that sit inside a string "
                      f"literal (a fixture's own comment, not Rust prose)")
            for n, t in hits:
                if n not in allowed:
                    print(f"    kept-in-string {n}: {t.strip()[:96]}")
            if kept:
                out[path] = kept
    return out


def main():
    if len(sys.argv) < 4:
        print(__doc__)
        return 2
    repo, base, head = sys.argv[1], sys.argv[2], sys.argv[3]
    apply = "--apply" in sys.argv[4:]

    tree = subprocess.run(["git", "-C", repo, "status", "--porcelain"],
                          capture_output=True, text=True, check=True).stdout
    if apply and tree.strip():
        print("REFUSING to write: the working tree is not clean:\n" + tree)
        return 3

    plan = parse_added_comment_lines(repo, base, head)
    total = 0
    for path, hits in plan.items():
        print(f"{path}: {len(hits)} added comment-only lines")
        total += len(hits)
        for n, text in hits[:3]:
            print(f"    e.g. {n}: {text.strip()[:96]}")
    print(f"TOTAL comment-only lines this branch adds: {total}")

    if not apply:
        print("dry run: nothing written (pass --apply)")
        return 0

    for path, hits in plan.items():
        text = subprocess.run(["git", "-C", repo, "show", f"HEAD:{path}"],
                              capture_output=True, text=True, check=True).stdout
        if text.endswith("\n"):
            lines = text.split("\n")[:-1]
            trailing_newline = True
        else:
            lines = text.split("\n")
            trailing_newline = False
        for n, expected in hits:
            if lines[n - 1] != expected:
                print(f"REFUSING: {path}:{n} is not what the diff added")
                print(f"   have: {lines[n - 1]!r}")
                print(f"   want: {expected!r}")
                return 4
        drop = {n for n, _ in hits}
        kept = [l for i, l in enumerate(lines, 1) if i not in drop]
        with open(f"{repo}/{path}", "w", encoding="utf-8") as fh:
            fh.write("\n".join(kept) + ("\n" if trailing_newline else ""))
        print(f"wrote {path}: removed {len(drop)} lines")
    return 0


if __name__ == "__main__":
    sys.exit(main())
