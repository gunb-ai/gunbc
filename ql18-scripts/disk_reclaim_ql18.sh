#!/usr/bin/env bash
# disk_reclaim_ql18.sh -- per A-via-B disk order (msg_9213b6a6): remove target/ trees of FINISHED
# legs inside /home/briansrls/scratch/quiet-lynx-18 ONLY. Copies cited binaries into evidence/bin
# (re-hashed after copy) BEFORE removal. Keeps: gunbc/target (RUNNING battery17h leg, pid recorded
# via pgrep "bash battery17h"; and its binary 36e7573559850548 is C5-cited in place), evidence/
# whole, all source trees. Per-path realpath guard to the scratch prefix; one rm -rf -- per path.
set -u
S=/home/briansrls/scratch/quiet-lynx-18
PREFLIGHT_ABNORMAL=0
trap 'rc=$?; if [ "$PREFLIGHT_ABNORMAL" = 0 ] && [ $rc -gt 2 ]; then echo "PREFLIGHT_ABNORMAL_EXIT rc=$rc line=${BASH_LINENO[0]:-?} cmd=${BASH_COMMAND:0:120}"; fi' ERR
if pgrep -f "battery17[h].sh" >/dev/null; then echo "RUNNER_17H_ALIVE=$(pgrep -f 'battery17[h].sh' | head -1) -- gunbc/target is IN-FLIGHT, excluded"; else echo "RUNNER_17H_NOT_RUNNING (still excluding gunbc/target: binary 36e7 cited by C5 rows in place)"; fi
echo "DF_BEFORE=$(df -BG --output=avail / | tail -1 | tr -d ' ')GB"
mkdir -p "$S/evidence/bin"
for p in gunbc-main-f2aa-git gunbc-red gunbc-rrf; do
  b="$S/$p/target/release/gunbc"
  [ -f "$b" ] || { echo "COPY_MISSING $b"; exit 87; }
  rp=$(realpath "$b")
  case "$rp" in /home/briansrls/scratch/quiet-lynx-18/*) ;; *) echo "REALPATH_GUARD_FAIL $rp"; exit 87;; esac
  cp -f "$b" "$S/evidence/bin/${p}__gunbc"
  sha=$(sha256sum "$S/evidence/bin/${p}__gunbc" | cut -d" " -f1)
  echo "COPIED_REHASHED $p $sha"
done
for p in gunbc-main-f2aa-git gunbc-red gunbc-rrf gunbc-main-f2aa; do
  t="$S/$p/target"
  [ -d "$t" ] || { echo "NO_TARGET $p"; continue; }
  rp=$(realpath "$t")
  case "$rp" in /home/briansrls/scratch/quiet-lynx-18/*/target) ;; *) echo "REALPATH_GUARD_FAIL_DELETE $rp"; exit 87;; esac
  sz=$(du -sm "$rp" | cut -f1)
  rm -rf -- "$rp"
  echo "DELETED $rp size_MB=$sz"
done
echo "DF_AFTER=$(df -BG --output=avail / | tail -1 | tr -d ' ')GB"
echo "DUAL_SEARCH:"
find "$S" -maxdepth 6 -type f -name "gunbc" 2>/dev/null | while read -r f; do echo "$(sha256sum "$f" | cut -c1-16) $f"; done
echo "STAGE1_PLANT1_SEARCH: $(find "$S" -maxdepth 6 -type f \( -name "*gunbc*" -o -name "gunbc" \) 2>/dev/null | wc -l) candidate files scanned above; grep for 48e22526/17e4e741 in receipts:"
grep -al "48e22526986abc\|17e4e741eaa725" "$S"/evidence/*/* "$S"/*.log /tmp/ql18-*.rc 2>/dev/null | head -5
echo "RECLAIM_RC=0"
