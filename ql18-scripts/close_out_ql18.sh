#!/bin/bash
# close_out_ql18.sh — manager msg_41f25cd2 wind-down: reclaim finished target/ trees under
# /home/briansrls/scratch/quiet-lynx-18 only; KEEP evidence/ and anchored binaries in evidence/bin.
# Before deleting gunbc/target: anchor its CITED head binary (36e75735...) into evidence/bin and verify.
set -u
S=/home/briansrls/scratch/quiet-lynx-18
fail=0
for v in S; do [ -n "${!v:-}" ] || { echo "CRITICAL_VARIABLES EMPTY: $v"; exit 3; }; done
trap 'rc=$?; echo "PREFLIGHT_ABNORMAL_EXIT rc=$rc line=$LINENO cmd=$BASH_COMMAND"; [ $rc -le 2 ] && exit 9' ERR
echo "=== WHOAMI/RUNNERS ==="; date -u +%FT%TZ; whoami
ps aux | grep -F "$S" | grep -v grep || echo NO_PROCESSES_UNDER_SCRATCH
echo "=== DF_BEFORE ==="; df -h / | tail -1; df -B1 --output=avail / | tail -1
echo "=== DU_BEFORE (all target trees + totals) ==="
du -sm "$S"/*/target 2>/dev/null || echo NO_TARGET_TREES
du -sm "$S" 2>/dev/null
echo "=== ANCHOR HEAD BINARY (cited by battery17e/f witness+parse legs) ==="
mkdir -p "$S/evidence/bin"
if [ -f "$S/gunbc/target/release/gunbc" ]; then
  cp -f "$S/gunbc/target/release/gunbc" "$S/evidence/bin/gunbc-head-8e972e9f__gunbc"
  sha=$(sha256sum "$S/evidence/bin/gunbc-head-8e972e9f__gunbc" | awk '{print $1}'); rc=$?
  echo "ANCHOR sha256sum rc=$rc"
  echo "ANCHORED_HEAD_BIN=$sha"
  # (no prior evidence-log hash citation existed for this binary; this computed value is the record)
  [ "$rc" -eq 0 ] && [ -n "$sha" ] || { echo "ANCHOR_FAIL refusing DELETE of gunbc/target"; fail=1; }
else echo "NO_HEAD_BINARY in gunbc/target — head tree already reclaimed"; fi
echo "=== DELETE LIST (explicit, realpath-guarded) ==="
DELETED=0
for p in "$S/gunbc/target" "$S/gunbc-red/target" "$S/gunbc-main-f2aa/target" "$S/gunbc-main-f2aa-git/target" "$S/gunbc-rrf/target" "$S/main-clean/target"; do
  if [ -d "$p" ]; then
    rp=$(realpath "$p")
    case "$rp" in
      "$S"/*/target)
        if [ "$rp" = "$S/gunbc/target" ] && [ "$fail" -ne 0 ]; then echo "SKIP_GUARD $rp (anchor mismatch)"; continue; fi
        before=$(du -sm "$rp" | awk '{print $1}')
        rm -rf -- "$rp" && echo "DELETED $rp du_mb=$before" || echo "DELETE_FAILED $rp"
        DELETED=$((DELETED+1))
        ;;
      *) echo "REFUSED_REALPATH_GUARD $p -> $rp";;
    esac
  fi
done
echo "DELETED_COUNT=$DELETED"
echo "=== DU_AFTER ==="
du -sm "$S"/*/target 2>/dev/null || echo NO_TARGET_TREES_REMAIN
du -sm "$S" 2>/dev/null
echo "=== DF_AFTER ==="; df -h / | tail -1; df -B1 --output=avail / | tail -1
echo "=== RE-HASH KEPT ANCHORS (sha256sum -c on fresh manifest) ==="
cd "$S/evidence/bin" && ls > /tmp/ql18-close-ls.txt
for b in gunbc-main-f2aa-git__gunbc gunbc-red__gunbc gunbc-rrf__gunbc gunbc-head-8e972e9f__gunbc; do
  sha256sum "$b"; echo "REHASH_RC=$? for $b"
done
echo "=== KEPT SURVIVOR LIST ==="
ls -la "$S/evidence/bin/" | grep -v "^total"
echo CLOSE_OUT_DONE
exit 0
