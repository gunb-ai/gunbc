#!/bin/bash
# Runs INSIDE the throwaway container. Each stage carries its own --timeout,
# so the load ends on its own even if the srv2 controller dies.
set -u
stamp(){ echo "STAGE $1 $(date -u +%Y-%m-%dT%H:%M:%SZ)"; }
stamp install-begin
export DEBIAN_FRONTEND=noninteractive
apt-get update -qq >/dev/null && apt-get install -y -qq stress-ng >/dev/null || { stamp install-failed; exit 3; }
stress-ng --version
stamp install-done
stamp cpu32-begin;  stress-ng --sched idle --cpu 32  --cpu-method matrixprod --timeout 15m --metrics-brief; stamp cpu32-end
stamp cpu64-begin;  stress-ng --sched idle --cpu 64  --cpu-method matrixprod --timeout 15m --metrics-brief; stamp cpu64-end
stamp cpu128-begin; stress-ng --sched idle --cpu 128 --cpu-method matrixprod --timeout 15m --metrics-brief; stamp cpu128-end
stamp vm-begin;     stress-ng --sched idle --vm 32 --vm-bytes 1G --vm-method all --timeout 15m --metrics-brief; stamp vm-end
stamp all-done
