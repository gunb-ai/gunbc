#!/usr/bin/env bash
# Phase A of the real merge (run AFTER keen-otter-775 says #18368 has landed). Light git only: no cargo,
# no push. Leaves the merge uncommitted so the conflict resolutions below are made by hand.
#
# Resolutions to apply when this prints CONFLICTS:
#   src/v1/stage0/src/cli_run/demand_acquire.rs  -> take #18368's machinery (source_root_identity,
#     canonical_under_workspace, workspace_anchored, enter_nested_cwd(tag), NestedCwd, RootIdFixtures,
#     ScopeFixtures, GovernedRootAlias, same_custom_census_identity) and keep my acquisition block; then
#     delete my copies of the names in conflict_plan_v2 section 2 and rename my five governed-corpus
#     controls to ..._acquires_the_provider_once (acquisitions == 1, disk_observed == 0 only).
#   src/v1/stage0/src/cli_run/resolved_program_store.rs -> keep my canonical relation on both sides of the
#     store-inside-a-root refusal in program_scope ONLY IF #18368 did not already carry it; otherwise take
#     #18368's and drop the_stored_program_scope_follows_the_directory_a_root_names_not_its_spelling from
#     my file.
set -uo pipefail
WT=/home/briansrls/.worktrees/gunbc/bold-dove-139-merge
BRANCH=piece/provider-expansion-acquires-unchanged-bytes-once
PUSHED=83f2a6b970f37c323626c9e697c712782c98db3b   # the remote head of this PR, verified below
SCRATCH=scratch/merge-2b0b6c3f735                 # local-only parking place for the scratch merge
cd "$WT" || exit 1
[ -z "$(git status --porcelain)" ] || { echo "merge_main: the worktree is not clean, refusing"; git status --porcelain | head -5; exit 31; }
[ "$(git rev-parse --abbrev-ref HEAD)" = "$BRANCH" ] || { echo "merge_main: not on $BRANCH"; exit 31; }

# The scratch merge of main@2b0b6c3f735 stays LOCAL ONLY (keen-otter-775's ruling): park it on a local
# branch for reference, then bring the branch back to the one commit the remote carries. Nothing is
# force-pushed -- the remote head never moves -- and no history that was ever pushed is rewritten: the
# reset drops a single local, never-pushed merge commit. That scratch merge is also why no rebase is
# possible here: the real merge is made on top of the pushed head by `git merge`.
# Capture, then test: `producer | grep -q .` under `set -o pipefail` can report 141 even when the
# pattern matches (grep exits at the first hit, the producer dies of SIGPIPE, pipefail takes 141).
# Here that would have skipped the park and reset would have dropped the local merge unrecorded --
# so this guard is fail-CLOSED: no sha, no merge.
current_sha=$(git rev-parse --verify -q HEAD || true)
if [ -n "$current_sha" ]; then
  git branch -f "$SCRATCH" HEAD
  echo "parked local-only merge commit $(git rev-parse HEAD) on $SCRATCH (never pushed)"
else
  echo "merge_main: HEAD does not resolve to a commit; refusing to reset with nothing parked" ; exit 31
fi
if [ "$(git ls-remote origin "refs/heads/$BRANCH" | cut -f1)" != "$PUSHED" ]; then
  echo "merge_main: the remote head is not $PUSHED; re-read it before resetting" ; exit 31
fi
git reset --hard "$PUSHED"
echo "branch reset to the remote head $PUSHED (scratch merge kept on $SCRATCH)"
git fetch -q origin main
echo "main=$(git rev-parse origin/main)"
BASE=$(git merge-base origin/main HEAD)
echo "merge-base=$BASE"
git merge --no-ff --no-commit origin/main
rc=$?
if [ $rc -ne 0 ]; then
  echo "CONFLICTS rc=$rc"
  git diff --name-only --diff-filter=U
  exit 1
fi
echo "CLEAN-MERGE-STAGED (nothing committed yet)"
git diff --cached --stat | tail -3
