#!/usr/bin/env bash
# usage: run_leg2.sh <tag> <binary> <worktree> <entry_rel> <fn> [timeout]
# Evidence policy (manager msg_8bb2d01a): rows + full stdout/stderr live in THIS committed dir, never /tmp.
set -u
tag="$1"; BIN="$2"; WT="$3"; ENTRY="$4"; FN="$5"; TO="${6:-3000}"
EVDIR="$WT/docs/measurements/namespace_reference_derived_producer_bounded"
# LIVE outputs under /tmp (appending to a tracked file would make every later leg see a dirty tree);
# harvest.sh copies them into the committed evidence dir at commit time (manager msg_8bb2d01a).
LIVE=/tmp/sc611-live
OUT="$LIVE/$tag.out"; ERR="$LIVE/$tag.err"; ROWS="$LIVE/rows.tsv"
mkdir -p "$LIVE"
POLL="/tmp/sc611-poll.$tag"
head_v="$(git -C "$WT" rev-parse HEAD)"; dirty="$(git -C "$WT" status --porcelain | grep -v '^??' | wc -l)"
bin_sha="$(sha256sum "$BIN" | awk '{print $1}')"
instr_sha="$(sha256sum "$WT/$ENTRY" | awk '{print $1}')"
avail_kb=$(awk '/MemAvailable/{print $2}' /proc/meminfo); load=$(cut -d' ' -f1 /proc/loadavg)
echo "$tag ts_start=$(date -u +%FT%TZ) head=$head_v tracked_dirty=$dirty bin_sha=$bin_sha instr_sha=$instr_sha avail_kb=$avail_kb load=$load"
if [ "$dirty" -ne 0 ]; then echo "$tag REFUSED tracked_dirty=$dirty"; printf '%s\n' "$tag	SKIP	0	0	NA	$avail_kb	$load	$bin_sha	$head_v	$dirty	$instr_sha" >> "$ROWS"; exit 9; fi
rm -f "$POLL"
( m=0
  while true; do
    for p in $(pgrep -x gunbc); do v=$(awk '/VmRSS/{print $2}' /proc/$p/status 2>/dev/null); [ -n "$v" ] && [ "$v" -gt "${m:-0}" ] && m=$v; done
    echo "${m:-0}" > "$POLL"
    sleep 10
  done ) & poll=$!
start=$(date +%s)
STDBUF=""; command -v stdbuf >/dev/null && STDBUF="stdbuf -oL -eL"
( ulimit -v 23068672; cd "$WT" && timeout "$TO" $STDBUF "$BIN" run --source-root dag --source-root src/v2 --entry "$ENTRY" --function "$FN" ) > "$OUT" 2>"$ERR"; rc=$?
end=$(date +%s)
kill "$poll" 2>/dev/null; wait "$poll" 2>/dev/null
wall=$((end-start)); max=$(cat "$POLL" 2>/dev/null || echo 0); rm -f "$POLL"
hwm=$(grep -o "max_rss_kib=[0-9]*" "$ERR" | tail -1 | cut -d= -f2)
echo "$tag rc=$rc wall_s=$wall peak_rss_kb=$max hwm_kib=${hwm:-NA}"
printf '%s\n' "$tag	$rc	$wall	${max}	${hwm:-NA}	$avail_kb	$load	$bin_sha	$head_v	$dirty	$instr_sha" >> "$ROWS"
exit "$rc"
