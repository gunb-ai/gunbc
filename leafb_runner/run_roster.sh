#!/usr/bin/env bash
# leaf (b) roster runner: one gunbc run --entry <file> --function <cell> per witness cell.
# Population: the 21-cell floor first (witness_cells_direct.txt), then the 127-cell roster
# (witness_cells_127.txt, lines 'file :: cell :: class'), one LIGHT leg at a time.
# Per leg: rc, stdout tail, timestamps; binary sha256 + head printed beside every row.
# Memory gate: refuse to start a leg unless MemAvailable >= 64000000 kB; abort the run below floor.
# Usage: run_roster.sh <repo_root> <binary> <roster_file> <out_prefix> [max_legs]
set -u
REPO=$1; BIN=$2; ROSTER=$3; OUT=$4; MAXL=${5:-999999}
mkdir -p "$OUT"
BSHA=$(sha256sum "$BIN" | awk '{print $1}')
HEAD=$(git -C "$REPO" rev-parse HEAD)
TREE=$(git -C "$REPO" rev-parse 'HEAD^{tree}')
echo "runner=royal-ibex-569 binary_sha256=$BSHA head=$HEAD tree=$TREE roster=$ROSTER" | tee "$OUT/header.txt"
n=0
while IFS= read -r line; do
  case "$line" in ''|\#*|*'TOTAL '*|*':: direct)'?'') ;; esac
  case "$line" in *' :: '*) ;; *) continue ;; esac
  f=${line%% :: *}; rest=${line#* :: }; cell=${rest%% :: *}
  avail=$(awk '/MemAvailable/ {print $2}' /proc/meminfo)
  if [ "$avail" -lt 64000000 ]; then echo "ABORT mem_available_kb=$avail below floor at leg $n" | tee -a "$OUT/abort.txt"; exit 2; fi
  n=$((n+1)); [ "$n" -gt "$MAXL" ] && { echo "stopped at max_legs=$MAXL" | tee -a "$OUT/header.txt"; break; }
  t0=$(date -u +%FT%T%Z)
  out=$(cd "$REPO" && "$BIN" run --source-root dag --source-root src/v2 --entry "$f" --function "$cell" 2>&1); rc=$?
  t1=$(date -u +%FT%T%Z)
  { echo "=== leg=$n cell=$f :: $cell rc=$rc t0=$t0 t1=$t1 binary=$BSHA head=$HEAD"; echo "$out" | tail -8; } >> "$OUT/legs.log"
  echo "leg=$n rc=$rc $f :: $cell" >> "$OUT/index.txt"
done < "$ROSTER"
echo "done legs=$n" | tee -a "$OUT/header.txt"
