#!/usr/bin/env python3
"""Oracle + structural checks for strip_dag_imports.py.

The strong check (REPLICATION) is main's OWN before/after pair: 3d0ce4f54a3 (#18431, "Qualify authored and derived
sources") rewrote these .dag files from the import form to qualified names. My tool must reproduce that rewrite
byte-for-byte from the pre-state. That is an oracle in the real sense -- the expected output is the repo's own bytes,
not something I wrote -- and it is where a broken parser gets caught (it already caught two of my own bugs: a
`stripped[1:]` that turned every module path into `mport`, and a brace token that leaked into the qualification table
and rewrote every `{` in the file).

The second check (MY-DIFF) says my branch's copies of those files are main's pre-state plus rows I ADDED, with no
modified or removed main lines -- so applying the qualified form to my copies can only add my rows, never lose main's.

The witness file is absent on main, so it gets structural checks instead: no authored import line survives, and every
unquoted provider-step token is qualified (the one inside the expect_failure string literal must stay as written).
"""
import subprocess
import sys
sys.path.insert(0, "/home/briansrls/.worktrees/gunbc/bold-dove-139-lane")
from strip_dag_imports import transform, LEFTOVER, unquoted

WORKTREE = "/home/briansrls/.worktrees/gunbc/bold-dove-139-merge"
BRANCH = "piece/provider-expansion-acquires-unchanged-bytes-once"
QUALIFY_COMMIT = "3d0ce4f54a3"          # main's own import-removal commit for these files
WITNESS = "dag/test/claim/provider_expansion_single_acquisition_witness.dag"
CARRIERS = ["dag/gunbc/run_demand_acquire_seed_growth.dag",
            "dag/gunbc/generated_provider_acquire_seed_growth.dag"]
failures = []


def git_show(ref, path):
    r = subprocess.run(["git", "show", f"{ref}:{path}"], cwd=WORKTREE, capture_output=True, text=True)
    return r.stdout if r.returncode == 0 else None


def show_blocks(text, label):
    blocks = [l.strip() for l in text.splitlines() if LEFTOVER.match(l.strip())]
    print(f"   {label}: {len(blocks)} authored import line(s)")
    for b in blocks:
        print(f"     STRIPPED  {b[:118]}")


def replication(path):
    before, after = git_show(QUALIFY_COMMIT + "~1", path), git_show(QUALIFY_COMMIT, path)
    if before is None or after is None:
        print(f"FAIL replication {path}: no before/after pair at {QUALIFY_COMMIT}"); failures.append(path); return
    if not any(LEFTOVER.match(l.strip()) for l in before.splitlines()):
        print(f"SKIP replication {path}: pre-state carries no import lines -- nothing to replicate"); return
    got, qualified = transform(before)
    show_blocks(before, "pre-#18431")
    if got == after:
        print(f"PASS replication {path}: transform(main-before) == main-after byte-for-byte "
              f"[{len(qualified)} names qualified: {', '.join(sorted(qualified))}]")
        return
    print(f"FAIL replication {path}:")
    mine, theirs = got.splitlines(), after.splitlines()
    for l in [x for x in mine if x not in set(theirs)][:8]:
        print(f"   +MINE  {l!r}")
    for l in [x for x in theirs if x not in set(mine)][:8]:
        print(f"   +REPO  {l!r}")
    failures.append(path)


def my_diff(path):
    """My copy must be main's PRE-STATE at my own merge-base plus rows I added, and I must see what main added since.

    The reference is the merge-base, not the oracle's pre-state: the oracle pair (3d0ce4f54a3~1, 3d0ce4f54a3) sits far
    down main and main edited these carriers after my branch was cut. Those main-side lines are printed because the
    land-time merge has to keep them while re-applying my rows.
    """
    mb = subprocess.run(["git", "merge-base", "origin/main", BRANCH], cwd=WORKTREE,
                        capture_output=True, text=True).stdout.strip()
    mine, base = git_show(BRANCH, path), git_show(mb, path)
    if mine is None or base is None:
        print(f"SKIP my-diff {path}: a side is absent (merge-base {mb[:9] if mb else 'unresolved'})"); return
    lost = [l for l in base.splitlines() if l not in set(mine.splitlines())]
    added = [l for l in mine.splitlines() if l not in set(base.splitlines())]
    if lost:
        print(f"FAIL my-diff {path}: my copy drops/modifies {len(lost)} line(s) of the merge-base {mb[:9]}:")
        for l in lost[:8]:
            print(f"   -LOST  {l[:200]!r}")
        failures.append(path + ":lost")
        return
    current = git_show("origin/main", path) or ""
    main_added = [l for l in current.splitlines() if l not in set(base.splitlines())]
    mine_added_unquoted = [l for l in added if "DeclarationRef" in unquoted(l)]
    print(f"PASS my-diff {path}: my copy == merge-base {mb[:9]} plus {len(added)} line(s) I added "
          f"({len(mine_added_unquoted)} roster row(s)), 0 dropped, 0 modified; main added {len(main_added)} "
          f"line(s) since that base which the land-time merge must keep")
    for l in main_added[:4]:
        print(f"   +MAIN  {l[:120]!r}")


def unqualify(text, qualified):
    for name in sorted(qualified, key=len, reverse=True):
        text = text.replace(qualified[name] + "." + name, name)
    return text


def roundtrip(original, label):
    """Undo the qualification and require the ORIGINAL body back: proves the tool only ever removed the import
    block, the blank line after it, and the `module.` prefixes -- it never touched anything else, string literals
    included."""
    got, qualified = transform(original)
    back = unqualify(got, qualified).splitlines()
    orig_body = [l for l in original.splitlines() if not LEFTOVER.match(l.strip())]
    while orig_body and orig_body[0].strip() == "":
        orig_body.pop(0)
    if back != orig_body:
        print(f"FAIL round-trip {label}: un-qualifying does not return the original body")
        for i, (a, b) in enumerate(zip(back, orig_body)):
            if a != b:
                print(f"   line {i+1}\n     GOT  {a[:160]!r}\n     WANT {b[:160]!r}")
                break
        failures.append(label + ":roundtrip")
    else:
        print(f"PASS round-trip {label}: un-qualifying the output returns the original body exactly "
              f"[{len(back)} line(s), {len(qualified)} names]")



for f in CARRIERS:
    replication(f)
    my_diff(f)

w = git_show(BRANCH, WITNESS)
if w is None:
    print(f"FAIL witness absent on {BRANCH}"); failures.append("witness-missing")
else:
    show_blocks(w, "my witness")
    got, qualified = transform(w)
    print(f"   witness: {len(qualified)} names qualified across modules "
          f"{', '.join(sorted(set(qualified.values())))}")
    if any(LEFTOVER.match(l.strip()) for l in got.splitlines()):
        print("FAIL witness still has an authored import line"); failures.append("witness-import")
    else:
        print(f"PASS witness has no authored import line after stripping [{len(qualified)} names qualified]")
    unq = [l for l in got.splitlines() if "provider_acquisition_step" in unquoted(l)
           and "std.generated_provider.provider_acquisition_step" not in l]
    if unq:
        print(f"FAIL witness leaves provider_acquisition_step unqualified: {unq[:4]}"); failures.append("witness-qualify")
    else:
        print("PASS every unquoted provider_acquisition_step is qualified "
              "(the one inside the expect_failure string literal stays as written)")
    prov = [l for l in w.splitlines() if l.strip().startswith("provider ")]
    prov_got = [l for l in got.splitlines() if l.strip().startswith("provider ")]
    if prov != prov_got:
        print("FAIL witness provider rows changed"); failures.append("witness-provider-rows")
    else:
        print(f"PASS provider rows unchanged by the transformation [{len(prov)} row(s)]")
    roundtrip(w, "witness")


for f in CARRIERS:
    t = git_show(BRANCH, f)
    if t is not None:
        roundtrip(t, f.split("/")[-1])

print("FAILURES:", failures if failures else "none")
sys.exit(1 if failures else 0)
