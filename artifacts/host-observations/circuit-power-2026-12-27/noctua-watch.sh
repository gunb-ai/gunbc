#!/bin/bash
# noctua-watch.sh <samples> : every 10 s, processor watts (CPU + IO rails), chip temperature, FAN1 rpm; read only, runs no load
h=$(for x in /sys/class/hwmon/hwmon*; do grep -q apm_xgene $x/name && echo $x && break; done); r(){ for f in $h/$1*_label; do [ "$(cat $f)" = "$2" ] && cat ${f%_label}_input; done; }
for i in $(seq $1); do w=$(( ($(r power "CPU power") + $(r power "IO power")) / 1000 )); t=$(r temp "SoC Temperature"); [ $((i%6)) = 1 ] && f=$(sudo -n ipmitool sdr get FAN1 2>/dev/null | awk -F: '/Sensor Reading/{print $2+0}'); echo "$(hostname),$(date -u +%s),$w,$t,$f"; sleep 10; done
