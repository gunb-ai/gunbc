#!/bin/bash
# ON THE BOARD as root, once per start (unit fan-inputs). The fan chip's temperature inputs 3 and 4 have no sensor on this board and
# would hold every fan it drives at 100 %. This takes them off the fans; the board's own curve then follows the processors:
# 30 % up to 55 C, 100 % at 65 C. If a write does not take, nothing else is changed and the unit fails: the fans stay at full speed.
P="raw 0x06 0x52 0x05 0x5e"; I="timeout 8 ipmitool"
sel(){ $I $P 0x00 0x00 0x8$1 >/dev/null 2>&1; }
one(){ sel $1 && $I $P 0x01 0x$2 2>/dev/null | tr -d ' \n'; }
# the BMC reads the same chip and may switch its page between two commands: a read counts when three agree, the page is confirmed before a write
rd(){ local -A c; local i v; for i in 1 2 3 4 5 6 7 8 9; do v=$(one $1 $2); [ -n "$v" ] || continue; c[$v]=$(( ${c[$v]:-0}+1 )); [ ${c[$v]} -ge 3 ] && { echo $v; return; }; done; }
wr(){ local i; for i in 1 2 3 4 5; do [ "$(rd $1 $2)" = "$3" ] && return 0; sel $1; [ "$($I $P 0x01 0x00 2>/dev/null | tr -d ' \n')" = "8$1" ] && $I $P 0x00 0x$2 0x$3 >/dev/null 2>&1; done; [ "$(rd $1 $2)" = "$3" ]; }
bad=0
# page 2: start of both processor curves (30 %), inputs 3 and 4 drive no fan; page 0: the chip's inputs as the BIOS sets them
for k in 2:88:4c 2:98:4c 0:04:33 0:05:50 2:04:00 2:05:00; do IFS=: read p r w <<<"$k"; if wr $p $r $w; then echo "page $p register $r = $w"; else echo "page $p register $r reads $(rd $p $r), not $w"; bad=1; fi; done
sel 0; exit $bad
