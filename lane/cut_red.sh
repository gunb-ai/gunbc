#!/usr/bin/env bash
# Cut ONE red as the sole child of the PR head, push it by literal refspec, and read it back.
#
# The rules this enforces, in the order it checks them:
#   * the prediction is registered BEFORE the cut (the red id must exist in red_predictions.md with a
#     PREDICTION line, or the cut is a guess dressed up as an experiment);
#   * the red is the sole child of the head -- clean tree, and HEAD equals the remote head of the PR
#     branch (a red cut on top of another red judges two changes at once);
#   * one file -- the patch must touch exactly one path, otherwise the falsification is not localized;
#   * literal refspec with ls-remote read-back, and never a move: if refs/heads/<red-ref> already
#     exists this refuses, because a judged red's commit is evidence and evidence does not move;
#   * never a force-push.
#
# Usage:
#   cut_red.sh <red-id> <patch-file> [red-branch-suffix]
# example:
#   cut_red.sh 18187-roster-entry-dropped-r1 /path/lane/reds/18187-roster-entry-dropped-r1.patch
set -uo pipefail

LANE=/home/briansrls/.worktrees/gunbc/bold-dove-139-lane
REPO=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge
BRANCH=piece/provider-expansion-acquires-unchanged-bytes-once
PREDICTIONS=${PREDICTIONS:-$LANE/red_predictions.md}

red="${1:?usage: cut_red.sh <red-id> <patch-file> [red-branch-suffix]}"
patch="${2:?usage: cut_red.sh <red-id> <patch-file> [red-branch-suffix]}"
suffix="${3:-$red}"
# This PR's judged reds were cut under refs/red-control/ (all 42 of them answer ls-remote there, and the
# reviewer cites them by that name). refs/heads/red/ is another convention in the same repo, so a name is
# forbidden in BOTH namespaces -- a cut must never shadow or re-use a judged red's name.
RED_NS=${RED_NS:-refs/red-control}
red_ref="$RED_NS/$suffix"

fail() { echo "cut_red: REFUSED -- $*" >&2; exit 40; }

[ -f "$patch" ] || fail "no such patch file: $patch"
# Resolve before any cd: the git steps below run in the repo, and a patch named relative to the calling
# directory would otherwise vanish (and its absence looks like "touches no file", which is a lie).
patch=$(readlink -f -- "$patch")

# 1. the prediction must be on the record before the cut
# Captured first and tested with here-strings: `producer | grep -q` under pipefail can report 141 on a
# match, and a withdrawn registration must never license a cut.
block=$(grep -A3 -E "$red" "$PREDICTIONS" || true)
[ -n "$block" ] || fail "$red is not registered in $PREDICTIONS"
if ! grep -qi "predict" <<<"$block"; then
  fail "$red has no PREDICTION line; register what you expect to fail and why, then cut"
fi
if grep -qi "withdrawn" <<<"$block"; then
  fail "$red is marked withdrawn on the record; re-register it under a new suffix with a live prediction"
fi

cd "$REPO" || fail "no repo at $REPO"

# 2. sole child of the head
[ -z "$(git status --porcelain)" ] || fail "the worktree is not clean:
$(git status --porcelain | head -5)"
head=$(git rev-parse HEAD)
ORIG_REF=$(git rev-parse --abbrev-ref HEAD)   # restored on any failure after the red branch is created
remote=$(git ls-remote origin "refs/heads/$BRANCH" | cut -f1)
[ -n "$remote" ] || fail "the PR branch has no remote head"
[ "$head" = "$remote" ] || fail "HEAD $head is not the remote head $remote; a red must be the sole child of the head the reviewer sees"

# 3. exactly one file, and it must apply
mapfile -t touched < <(git apply --numstat "$patch" | awk '{print $3}')
[ "${#touched[@]}" -ge 1 ] || fail "the patch is malformed or changes nothing (git apply --numstat found no file)"
[ "${#touched[@]}" -eq 1 ] || fail "the patch touches ${#touched[@]} files (${touched[*]}); a red is one file"
git apply --check "$patch" || fail "the patch does not apply cleanly at $head"

# 4. never move a judged red: the name must be free in every red namespace and locally
# Three namespaces are in live use in this repo (refs/red-control/, refs/heads/red-control/, refs/heads/red/),
# so a name that collides in ANY of them is refused. This PR's judged reds are under refs/red-control/.
for ns in refs/red-control refs/heads/red-control refs/heads/red; do
  existing=$(git ls-remote origin "$ns/$suffix" | cut -f1)
  [ -z "$existing" ] || fail "$ns/$suffix already exists at $existing; a judged red is never moved or overwritten"
done
if git show-ref --verify --quiet "refs/heads/red/$suffix"; then
  fail "a local branch red/$suffix already exists; a judged red is never re-cut, cut a new suffix"
fi

echo "cut_red: red=$red file=${touched[0]} parent=$head"
# If anything from here on fails (a rejected push, a failed pre-commit hook), the checkout must not be left
# standing on the red branch with a stray commit: undo on any exit, and keep the branch only on success.
restore_after_cut() {
  local rc=$?
  if [ -n "${TEMP_BRANCH:-}" ]; then
    if [ -n "${ORIG_REF:-}" ] && [ "$ORIG_REF" != "HEAD" ]; then
      git checkout -q "$ORIG_REF" 2>/dev/null || git checkout -q "$head" 2>/dev/null || true
    else
      git checkout -q "$head" 2>/dev/null || true
    fi
    git branch -D "$TEMP_BRANCH" >/dev/null 2>&1 || true
    echo "cut_red: undone -- the checkout is back at $head and $TEMP_BRANCH is deleted" >&2
  fi
  return "$rc"
}
trap restore_after_cut EXIT
TEMP_BRANCH="red/$suffix"
git checkout -q -b "red/$suffix"
git apply "$patch"
git add -- "${touched[0]}"
prediction=$(grep -A3 -E "$red" "$PREDICTIONS" | grep -i -m1 "predict" | sed 's/^[[:space:]]*//')
git commit -q -F - <<MSG
red($red): the mutation that this red was registered to falsify

Registered prediction: $prediction

This commit exists to be refused. It is the sole child of $head, changes one file
(${touched[0]}), and carries no other change so that the refusal names this mutation.

Co-Authored-By: Claude Opus 5.5 <noreply@anthropic.com>
MSG
git push -q origin "HEAD:$red_ref" || fail "push of $red_ref failed"
back=$(git ls-remote origin "$red_ref" | cut -f1)
child=$(git rev-parse HEAD)
[ "$back" = "$child" ] || fail "ls-remote read-back mismatch: pushed $child, remote says $back"
echo "cut_red: pushed $red_ref = $back (parent $(git rev-parse "$child"^)) file ${touched[0]}"
git checkout -q "$BRANCH"
# the cut stands on the remote: keep the local branch, no undo on exit
TEMP_BRANCH=""
echo "cut_red: back on $BRANCH at $(git rev-parse HEAD)"
