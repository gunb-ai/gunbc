#!/usr/bin/env bash
# usage: repro_verdict.sh <worktree> <binary> <repro-base ...>
# Judgement per stern-ant-257: RETURNED VALUE vs stated expectation fixed before the run
# (sc611_repro_a..d expect 8946; sc611_repro_e,f expect 0). Expected and observed print side by side.
# PASS = observed == expected. Class-regression marker (reported alongside, never as the verdict basis):
# any 'not found in type' diagnostic line.
set -u
WT="$1"; BIN="$2"; shift 2
cd "$WT" || exit 2
expect_for(){ case "$1" in sc611_repro_a|sc611_repro_b|sc611_repro_c|sc611_repro_d) echo 8946;; sc611_repro_e|sc611_repro_f) echo 0;; *) echo NONE;; esac; }
echo "provenance: head=$(git rev-parse HEAD) tree_dirty=$(git status --porcelain | grep -vc sc611_repro || true) binary_sha256=$(sha256sum "$BIN" | cut -d' ' -f1) mem_gb=$(awk '/MemAvailable/{printf \"%d\", $2/1048576}' /proc/meminfo)"
for f in "$@"; do
  [ -f "/tmp/sc611-a-pr/repro/$f.dag" ] || { echo "== $f MISSING"; continue; }
  exp=$(expect_for "$f")
  cp "/tmp/sc611-a-pr/repro/$f.dag" "dag/gunbc/instruments/$f.dag"
  ( ulimit -v $((12*1024*1024)); timeout 900 "$BIN" run --source-root dag --source-root src/v2 --entry "dag/gunbc/instruments/$f.dag" --function main ) > "/tmp/sc611-tools/rv_$f.out" 2> "/tmp/sc611-tools/rv_$f.err"
  rc=$?
  obs=$(grep -o 'returned `[^`]*`' "/tmp/sc611-tools/rv_$f.err" | head -1 | tr -d '`' | awk '{print $2}')
  [ -z "${obs:-}" ] && obs=NONE
  vf=$(grep -c 'not found in type' "/tmp/sc611-tools/rv_$f.err" || true)
  verdict=FAIL_NO_RETURN; [ "$obs" != "NONE" ] && { [ "$obs" = "$exp" ] && verdict=PASS || verdict=FAIL_VALUE; }
  echo "== $f verdict=$verdict expected=$exp observed=$obs variant_diags=$vf rc=$rc"
  rm -f "dag/gunbc/instruments/$f.dag"
done
echo "cleanup_left=$(ls dag/gunbc/instruments/ 2>/dev/null | grep -c sc611_repro) tree_dirty_final=$(git status --porcelain | wc -l)"
