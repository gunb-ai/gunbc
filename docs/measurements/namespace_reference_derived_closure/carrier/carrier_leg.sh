#!/usr/bin/env bash
set -u
TREE=${TREE:-/home/briansrls/.worktrees/gunbc/still-cat-267-pr2}
BIN=${BIN:-/tmp/sc267-target/carrier/release/gunbc}
RS=/tmp/sc267-target/carrier_rows.tsv
[ -f "$RS" ] || printf 'ts\tleg\trc\twall_s\tload1_start\tload1_end\tbinary_file_sha256\ttree_head\ttree_dirty\tout_tail\n' > $RS
leg() { # fnname tag cap
  mem=$(awk '/MemAvailable/{print $2}' /proc/meminfo)
  [ "$mem" -lt 67108864 ] && { echo "[cleg] mem gate $mem"; return 98; }
  td=$(cd $TREE && git status --porcelain | wc -l)
  export GUNBC_ROOT=$TREE HEAVY_OWNER=still-cat-267
  lstart=$(awk '{print $1}' /proc/loadavg)
  s=$(date +%s)
  ( cd $TREE && ulimit -v 23068672; /usr/bin/timeout -k 5 "${3:-900}" $BIN run --source-root dag --source-root src/v2 --entry tmp_runners/barecall/measure_v2.dag --function "$1" > /tmp/sc267-target/cleg_$2.out 2>&1 ); rc=$?
  e=$(date +%s)
  lend=$(awk '{print $1}' /proc/loadavg)
  tail1=$(tail -c 4000 /tmp/sc267-target/cleg_$2.out | tr '\n\t' '  ')
  printf '%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\t%s\n' "$(date -u +%FT%TZ)" "$2" "$rc" "$((e-s))" "$lstart" "$lend" "$(sha256sum $BIN | cut -d' ' -f1)" "$(cd $TREE && git rev-parse HEAD)" "$td" "$tail1" >> $RS
  echo "[cleg] $2 rc=$rc wall=$((e-s))s load=$lstart->$lend dirty=$td"
}
if [ "${1:-}" = "leg" ]; then leg "$2" "$3" "${4:-900}"; exit 0; fi
leg prod_rows2 prod_rows2 900
leg prod_deps prod_deps 900
