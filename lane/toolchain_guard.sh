#!/usr/bin/env bash
# Source this from any build or test leg. rustup chooses the toolchain from the CURRENT DIRECTORY, not from
# --manifest-path: a build started outside the checkout runs the image default (1.100.1 here) instead of
# rust-toolchain.toml's pinned channel (1.93.0), and its failures look like source defects. So: cd into the
# checkout FIRST, print the toolchain, and refuse unless rustc matches the pinned channel. Never build with
# --manifest-path from elsewhere.
toolchain_guard() {
  local wt="$1" want have
  want=$(sed -n 's/^channel = "\([^"]*\)".*/\1/p' "$wt/rust-toolchain.toml" | head -1)
  cd "$wt" || return 9
  echo "toolchain_guard: cwd=$(pwd) pinned_channel=${want:-none}"
  echo "toolchain_guard: rustc=[$(rustc --version 2>&1)] cargo=[$(cargo --version 2>&1)]"
  have=$(rustc --version 2>/dev/null | awk '{print $2}')
  if [ -z "$want" ]; then echo "toolchain_guard: rust-toolchain.toml names no channel, refusing" >&2; return 43; fi
  if [ "$have" != "$want" ]; then
    echo "toolchain_guard: rustc $have is not the pinned channel $want -- wrong toolchain, not a source result" >&2
    return 43
  fi
  echo "toolchain_guard: ok ($have)"
  return 0
}

# Queue guard: HEAVY_FIFO_TURN alone can be satisfied OFF-SLOT (a launcher that exports the variable passes its
# own check). A real check finds a LIVE owner line -- .heavy-queue/run-<ticket> naming this session and step,
# touched by the heartbeat within FRESH seconds.
fifo_slot_guard() {
  local session="$1" step="$2" fresh="${3:-60}" qdir="${GUARD_QDIR:-/home/briansrls/.worktrees/gunbc/.heavy-queue}" f age sess stp rest
  echo "fifo_slot_guard: HEAVY_FIFO_TURN=${HEAVY_FIFO_TURN:-<unset>} expected=$session/$step qdir=$qdir"
  local found=""
  for f in "$qdir"/run-*; do
    [ -e "$f" ] || continue
    # Split the owner line into fields: in a case pattern a quoted * is a LITERAL asterisk, and a guard written
    # that way refuses every real grant.
    IFS='|' read -r sess stp rest < "$f" || continue
    sess=${sess// /}; stp=${stp// /}
    [ "$sess" = "$session" ] && [ "$stp" = "$step" ] || continue
    age=$(age_of_file "$f") || continue
    [ "$age" -lt "$fresh" ] || continue
    found="$f (age ${age}s)"
  done
  if [ -z "$found" ]; then
    echo "fifo_slot_guard: no live owner line naming $session/$step in $qdir -- this turn is OFF-SLOT, refusing to build or test" >&2
    return 41
  fi
  echo "fifo_slot_guard: on-slot at $found"
  return 0
}
age_of_file() { local mt; mt=$(stat -c %Y "$1" 2>/dev/null) || return 1; echo $(( $(date +%s) - mt )); }

# Clean-tree gate: build.rs computes -dirty from `git status --porcelain` over the whole worktree but reruns only
# on the build slice plus HEAD/refs/index, so the stamp is wrong BOTH ways -- a cleaned tree keeps a stale
# "-dirty", and a clean build stays "clean" after untracked files appear. So the stamp alone proves nothing:
# check the tree itself, immediately before the build and again before citing any result.
clean_tree_gate() {
  local W="$1" out
  out=$(git -C "$W" status --porcelain)
  if [ -n "$out" ]; then
    echo "clean_tree_gate: $(git -C "$W" rev-parse --short HEAD) has uncommitted/untracked lines -- refusing to build or to cite:" >&2
    printf '%s\n' "$out" | head -10 >&2
    return 42
  fi
  echo "clean_tree_gate: worktree clean at $(git -C "$W" rev-parse --short HEAD)"
  return 0
}
