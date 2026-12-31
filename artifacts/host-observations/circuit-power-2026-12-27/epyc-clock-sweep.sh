B=/sys/devices/system/cpu/cpufreq/boost; R=/sys/class/powercap/intel-rapl:0/energy_uj; b0=$(cat $B); m0=$(cat /sys/devices/system/cpu/cpufreq/policy0/scaling_max_freq)
setf(){ echo $1 | sudo -n tee /sys/devices/system/cpu/cpufreq/policy*/scaling_max_freq >/dev/null; }
restore(){ pkill -P $$ openssl 2>/dev/null; echo $b0 | sudo -n tee $B >/dev/null; setf $m0; echo "restored: boost $(cat $B) max $(sort -u /sys/devices/system/cpu/cpufreq/policy*/scaling_max_freq | paste -sd,)"; }; trap restore EXIT
temp(){ for h in /sys/class/hwmon/hwmon*; do [ "$(cat $h/name)" = k10temp ] && echo $(( $(cat $h/temp1_input)/1000 )); done | sort -n | tail -1; }
for c in "1 2000000" "0 2000000" "0 1800000" "0 1500000"; do set -- $c; echo $1 | sudo -n tee $B >/dev/null; setf $2
 nice -n 19 openssl speed -multi 124 -seconds 7 rsa2048 > /tmp/os.$$ 2>/dev/null & p=$!; sleep 2.5; a=$(sudo -n cat $R); sleep 4; z=$(sudo -n cat $R); f=$(awk '{s+=$1}END{printf "%d",s/NR/1000}' /sys/devices/system/cpu/cpufreq/policy*/scaling_cur_freq); t=$(temp); kill -0 $p 2>/dev/null && wait $p
 echo "boost $1 max $2: $(( (z-a)/4000000 )) W, $f MHz, $t C, work $(awk '/^rsa/{print $(NF-1)}' /tmp/os.$$) sign/s"; [ "${t:-99}" -ge 85 ] && { echo "hot: stop"; exit 1; }; done; rm -f /tmp/os.$$
