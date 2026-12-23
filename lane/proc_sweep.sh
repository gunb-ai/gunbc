#!/usr/bin/env bash
# Read-only hygiene sweep: my orphaned processes (ppid=1), identified by exact argv, never by loose pattern.
me=$(id -u)
echo "=== anchored watcher check"
pgrep -u "$me" -af '^bash /home/briansrls/.worktrees/gunbc/bold-dove-139-lane/wait_18368' || echo "none"
echo "=== my orphaned processes (ppid=1)"
found=0
for p in $(ps -u "$me" -o pid=,ppid= | awk '$2==1 {print $1}'); do
  [ -r "/proc/$p/cmdline" ] || continue
  cmd=$(tr '\0' ' ' < "/proc/$p/cmdline" | cut -c1-140)
  case "$cmd" in
    *proc_sweep*|*pgrep*|*"ps -u"*|*"id -u"*) continue ;;
  esac
  st=$(ps -o lstart= -p "$p" 2>/dev/null)
  cwd=$(readlink "/proc/$p/cwd" 2>/dev/null)
  printf 'pid=%s start=[%s] cwd=%s\n  cmd=%s\n' "$p" "$st" "$cwd" "$cmd"
  found=$((found+1))
done
echo "orphans_found=$found"
