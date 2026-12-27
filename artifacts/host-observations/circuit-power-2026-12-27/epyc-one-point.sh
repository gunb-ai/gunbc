#!/bin/bash
# epyc-one-point.sh : on an EPYC 7702P host. Package watts as it is now, then with every core busy for 12 s at 2.0 GHz, boost off. About 25 s. Puts boost and the clock limit back, also if the connection drops.
B=/sys/devices/system/cpu/cpufreq/boost; R=/sys/class/powercap/intel-rapl:0/energy_uj; M=/sys/devices/system/cpu/cpufreq; b0=$(cat $B); m0=$(cat $M/policy0/scaling_max_freq); O=$(mktemp)
setf(){ echo $1 | sudo -n tee $M/policy*/scaling_max_freq >/dev/null; }
restore(){ trap - EXIT; pkill -P $$ openssl 2>/dev/null; setf $m0; echo $b0 | sudo -n tee $B >/dev/null; rm -f $O; echo "restored: boost $(cat $B) max $(sort -u $M/policy*/scaling_max_freq | paste -sd,)"; }; trap restore EXIT; trap 'exit 1' HUP TERM INT
temp(){ for h in /sys/class/hwmon/hwmon*; do [ "$(cat $h/name)" = k10temp ] && echo $(( $(cat $h/temp1_input)/1000 )); done | sort -n | tail -1; }
busy(){ awk '/^cpu /{t=0; for(i=2;i<=9;i++)t+=$i; print t-$5-$6, t}' /proc/stat; }
[ "$(sudo -n cat $R)" -gt 0 ] || { echo "no package counter"; exit 1; }
read u0 t0 < <(busy); a=$(sudo -n cat $R); sleep 6; z=$(sudo -n cat $R); read u1 t1 < <(busy)
echo "$(hostname) $(date -u +%T): as it is, $(( (z-a)/6000000 )) W, $(( (u1-u0)*128*10/(t1-t0) )) tenths of a thread busy, $(pgrep -u gunbc-compile -c) build processes, $(temp) C, clock limit $m0"
echo 0 | sudo -n tee $B >/dev/null; setf 2000000
nice -n 19 openssl speed -multi 124 -seconds 12 rsa2048 > $O 2>/dev/null & p=$!; sleep 4; a=$(sudo -n cat $R); sleep 6; z=$(sudo -n cat $R)
f=$(awk '{s+=$1}END{printf "%d",s/NR/1000}' $M/policy*/scaling_cur_freq); t=$(temp); fan=$(timeout 6 sudo -n ipmitool sdr type Fan 2>/dev/null | awk -F'|' '/RPM/{printf "%s%s; ",$1,$5}' | tr -s ' '); wait $p
echo "every core busy, boost 0 max 2000000: $(( (z-a)/6000000 )) W, $f MHz, $t C, work $(awk '/^rsa/{print $(NF-1)}' $O) sign/s, fans $fan"
