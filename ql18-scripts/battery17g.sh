#!/usr/bin/env bash
# battery17g.sh -- quiet-lynx-18: two additions required by wise-lark-694 msg_29a06efe for the
# B17F_FINAL acceptance block, run AFTER battery17f at the same head 8e972e9f10f:
#  (1) node-digest tool leg: pinned tool sha256/16=0835b1a7f0cdec46 (B msg_1a906d00), under
#      heavy-slot + 50GB disk tier (no prior measurement exists for this tool -> 50GB per B
#      msg_8e46680d), du before/after printed over scratch + ~/shared/node-digest + lab dir
#      (converts future re-runs to measured class; msg_a71d). Refusal rc3 (lab copy pinned) or
#      MISSING (row not in lab-served text -- true until the lab cutover this PR unblocks) is
#      printed raw and the leg marked DEFERRED_TO_ADVANCE, per manager instruction; NO hand
#      computation substituted. CHECK_PROBE_DIGEST_EQ compares the tool DIGEST line against the
#      saved probe-positive digest (bb96d860715b126d) with a real rc.
#  (2) determinism row: claim-line COUNTS of both saved witness runs + seq-diff rc (0 = equal).
set -u
S=/home/briansrls/scratch/quiet-lynx-18
ND=$HOME/shared/node-digest/node-digest
ND_SHA=0835b1a7f0cdec46
LABDIR=$HOME/shared/node-digest/lab
LAB_SOURCE=/opt/gunbc-lab/codex-provider-feedback-v0/source
ROWID=fleet-converge-descending-main-admit
W1=/tmp/ql18-b17e-wit-head-1.out
W2=/tmp/ql18-b17e-wit-head-2.out
L4OUT=/tmp/ql18-b17e-probe-pos-head.out
OWNER=quiet-lynx-18
FAILS=0; PREFLIGHT_ABNORMAL=0
CRITICAL=(S ND ND_SHA LABDIR LAB_SOURCE ROWID W1 W2 L4OUT OWNER)
for _v in "${CRITICAL[@]}"; do
  _val=${!_v:-}
  [ -n "$_val" ] || { echo "CRITICAL_VARIABLES empty: $_v"; PREFLIGHT_ABNORMAL=1; exit 87; }
done
trap 'rc=$?; if [ "$PREFLIGHT_ABNORMAL" = 0 ] && [ $rc -gt 2 ]; then echo "PREFLIGHT_ABNORMAL_EXIT rc=$rc line=${BASH_LINENO[0]:-?} cmd=${BASH_COMMAND:0:120}"; fi' ERR
[ -x "$ND" ] || { echo "PREFLIGHT nd tool missing $ND"; PREFLIGHT_ABNORMAL=1; exit 87; }
got=$(sha256sum "$ND" | cut -c1-16); [ "$got" = "$ND_SHA" ] || { echo "PREFLIGHT nd sha got=$got want=$ND_SHA"; PREFLIGHT_ABNORMAL=1; exit 87; }
for f in "$W1" "$W2" "$L4OUT"; do [ -r "$f" ] || { echo "PREFLIGHT missing $f"; PREFLIGHT_ABNORMAL=1; exit 87; }; done
L4_DIGEST=$(grep -aoE "^[0-9a-f]{16}$" "$L4OUT" | head -1)
[ -n "$L4_DIGEST" ] || { echo "PREFLIGHT no 16-hex digest in $L4OUT"; PREFLIGHT_ABNORMAL=1; exit 87; }
echo "PREFLIGHT_OK $(date -u +%FT%TZ) BOOT=$(cat /proc/sys/kernel/random/boot_id) ND_SHA=$got L4_DIGEST=$L4_DIGEST"
echo "LAB_HEAD_TOOL_COPY=$(git -C "$LABDIR" rev-parse HEAD 2>&1)"
echo "LAB_HEAD_LIVE_SOURCE=$(git -C "$LAB_SOURCE" rev-parse HEAD 2>&1) (read-only check)"
dfmin(){
  local a b c m
  a=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G'); sleep 20
  b=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G'); sleep 20
  c=$(df -BG --output=avail / 2>/dev/null | tail -1 | tr -d ' G')
  for v in "$a" "$b" "$c"; do case "$v" in ''|*[!0-9]*) return 2 ;; esac; done
  m=$a; [ "$b" -lt "$m" ] && m=$b; [ "$c" -lt "$m" ] && m=$c
  echo "DF_TRIPLE a=${a}GB b=${b}GB c=${c}GB MIN=${m}GB"; echo "$m" > /tmp/ql18-b17g-dfmin; return 0
}
slotwatch(){ while :; do
  local n=0 names=""
  for w in "$HOME"/.heavy-slots/*.who; do [ -r "$w" ] || continue; n=$((n+1))
    awk -v o="$OWNER" '$1==o{f=1} END{exit !f}' "$w" && names="$names $(basename "$w" .who)"
  done
  echo "SLOT_HELD_COUNT=$(echo $names | wc -w) HELD_SLOTS=$names"; sleep 30
done; }
echo "### G1 node-digest tool leg (50GB tier; measured du this run)"
disk_park=0
for attempt in 1 2 3 4 5 6 7 8 9 10 11 12; do
  dfmin || { echo "DISK_GATE label=nd-leg UNPARSEABLE refuse"; exit 87; }
  m=$(cat /tmp/ql18-b17g-dfmin)
  if [ "$m" -ge 50 ]; then echo "DISK_GATE label=nd-leg MIN=${m}GB TIER=50GB GO attempt=$attempt CITE=unmeasured-tool-50GB-per-B-msg_8e46680d"; break; fi
  echo "DISK_GATE label=nd-leg MIN=${m}GB below50 sleep=600 attempt=$attempt"; disk_park=1; sleep 600
done
if [ "$disk_park" = 1 ]; then
  m=$(cat /tmp/ql18-b17g-dfmin); [ "$m" -ge 50 ] || { echo "DISK_GATE label=nd-leg QUEUE_HELD attempts=12"; exit 93; }
fi
t0=$(du -sb "$S" "$HOME/shared/node-digest" "$LABDIR" 2>/dev/null | awk '{s+=$1} END {print s}')
slotwatch & SWPID=$!
HEAVY_OWNER=$OWNER ~/bin/heavy-slot "$ND" "$ROWID" > /tmp/ql18-b17g-nd.out 2>&1
rc=$?
kill "$SWPID" 2>/dev/null || true; wait "$SWPID" 2>/dev/null || true
t1=$(du -sb "$S" "$HOME/shared/node-digest" "$LABDIR" 2>/dev/null | awk '{s+=$1} END {print s}')
echo "RC=$rc LABEL=nd-leg DU_BEFORE_BYTES=$t0 DU_AFTER_BYTES=$t1 DU_DELTA_BYTES=$((t1-t0)) SOURCE_RUN=battery17g"
echo "$rc" > /tmp/ql18-b17g-nd.rc
# ACQ banner check from the leg output (17e-proven shape)
: > /tmp/ql18-b17g-nd.acq
grep -aE "acquired by $OWNER" /tmp/ql18-b17g-nd.out | tr -d '"' >> /tmp/ql18-b17g-nd.acq || true
for c in "node-digest" "$ROWID"; do
  grep -qF -- "$c" /tmp/ql18-b17g-nd.acq || { echo "ACQ_MISMATCH nd-leg want='$c'"; head -c 300 /tmp/ql18-b17g-nd.acq; exit 94; }
done
echo "ACQ_OK nd-leg"
echo "--- RAW node-digest output lines (verbatim) ---"
grep -av "^heavy-slot:\|^SLOT_HELD_COUNT=\|^user_work_scope:" /tmp/ql18-b17g-nd.out | cut -c1-200
ND_DIGEST=$(grep -a "^DIGEST $ROWID " /tmp/ql18-b17g-nd.out | awk '{print $3}' | head -1)
if [ -n "$ND_DIGEST" ]; then
  [ "$ND_DIGEST" = "$L4_DIGEST" ]
  eqrc=$?
  echo "CHECK_PROBE_DIGEST_EQ tool=$ND_DIGEST probe=$L4_DIGEST strings_nonzero=1 eq_rc=$eqrc"
  [ "$eqrc" = 0 ] || FAILS=$((FAILS+1))
else
  cause=$(grep -a "MISSING $ROWID\|REFUSED" /tmp/ql18-b17g-nd.out | head -1 | cut -c1-190)
  echo "CHECK_PROBE_DIGEST_EQ tool=<none> probe=$L4_DIGEST result=DEFERRED_TO_ADVANCE rc=$rc raw='$cause'"
  echo "NOTE: row exists only at head 8e972e9f10f (my PR); lab-served text predates the cutover this PR unblocks. Per msg_29a06efe: refusal printed raw, no hand computation substituted."
fi
echo "### G2 determinism row (saved witness files; counts + seq-diff rc)"
c1=$(grep -ac "test/claim/fleet_converge_descending_main_admit_witness:" "$W1")
c2=$(grep -ac "test/claim/fleet_converge_descending_main_admit_witness:" "$W2")
diff <(grep -a "test/claim/fleet_converge_descending_main_admit_witness:" "$W1") <(grep -a "test/claim/fleet_converge_descending_main_admit_witness:" "$W2") >/dev/null
drc=$?
echo "DETERMINISM claim_counts=$c1/$c2 SEQ_DIFF_RC=$drc (0 = sequences equal)"
[ "$c1" = "$c2" ] && [ "$drc" = 0 ] || FAILS=$((FAILS+1))
echo "B17G_FINAL FAILS=$FAILS nd_rc=$rc $(date -u +%FT%TZ)"
[ "$FAILS" = 0 ] && exit 0 || exit 1
