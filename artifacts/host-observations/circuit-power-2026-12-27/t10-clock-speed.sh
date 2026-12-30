#!/bin/bash
# board-clock-speed.sh <card> : on the board as root. Speed and watts of one T10 at normal clocks and with a ceiling, order N 1000 800 1000 N, new prompt text each run. Clocks reset on exit; stops at 82 C.
C=$1; cd /home/ubuntu; sed 's/^t0=time.time(); first/text=os.environ["TAG"]+" "+text\n&/' board-ask.py > /tmp/ask-tag.py; trap 'nvidia-smi -i $C -rgc >/dev/null; kill $M 2>/dev/null; rm -f /tmp/ask-tag.py /tmp/cs.csv; echo "clocks reset"' EXIT
run(){ if [ $1 = N ]; then nvidia-smi -i $C -rgc >/dev/null; else nvidia-smi -i $C -lgc 300,$1 >/dev/null; fi
 t=$(nvidia-smi -i $C --query-gpu=temperature.gpu --format=csv,noheader); [ $t -ge 82 ] && { echo "$t C: stopping"; exit 1; }
 nvidia-smi -i $C --query-gpu=power.draw,clocks.sm,temperature.gpu,utilization.gpu --format=csv,noheader,nounits -lms 250 > /tmp/cs.csv & M=$!
 r=$(TAG="Run $RANDOM$RANDOM$RANDOM." python3 /tmp/ask-tag.py $C $2 $3 | head -1); kill $M; wait $M 2>/dev/null
 echo "$1: $r | $(awk -F', *' '$4>20{n++;p+=$1;f+=$2;if($3>m)m=$3;if($1>x)x=$1}END{printf "%.0f W avg, %.0f W peak, %.0f MHz avg, up to %d C, %d samples",p/n,x,f/n,m,n}' /tmp/cs.csv)"; }
run N 200 20 >/dev/null; for s in N 1000 800 1000 N; do run $s 1000 130; done
