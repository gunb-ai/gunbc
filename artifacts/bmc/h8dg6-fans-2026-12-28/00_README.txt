H8DG6-F at its quiet fan floor (2026-12-28, read on the machine). Times are UTC.
Unit: Supermicro H8DG6-F, board serial ZM14BS600110. The three T10 were idle and served nothing. The earlier captures are in
artifacts/bmc/h8dg6-fans-2026-12-26.

  readings-0519.txt    processor and card temperatures every 28 s from 05:19:37, then the fan unit's log. This is the first version
                       of the quiet script, whose processor ramp began at 45 C: at 46 to 48 C the fans rose from 20 to 36 %.
  readings-after.txt   floor file, card temperatures and watts, fan speeds and the BMC's fan alarm limits, begun at 05:25:02,
                       still under that first version.
  readings-settle.txt  temperatures every 54 s from 05:25:49 to 05:33:56 under the version installed at 05:25:24, the unit's log of
                       that start, and one line of fan speeds read after the last temperature.

LIMITS
- The scripts are not here. The installed one is named by its sha256 in gunbc.machine_intake.supermicro_h8dg6_fan_control.
- The duty is from the unit's log, which prints a new duty only after the chip read it back. Nobody read the output registers.
- That the alarm limits were 784, 576 and 400 RPM before, and that ipmitool sets them as the square root of the RPM, is from the
  session's notes. The limits as they are now are in readings-after.txt.
- Later readings without a capture here: until 06:39 the fans rose twelve times for about half a minute, seven times to 28 % and
  five times to 36 %; from then to 08:07 they stayed at 20 %. The last of these rises fell together with Ubuntu's daily update jobs.
