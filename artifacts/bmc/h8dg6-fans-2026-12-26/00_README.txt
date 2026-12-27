H8DG6-F fan control and a load test (2026-12-26, read from srv2). Times are UTC.
Unit: Supermicro H8DG6-F, board serial ZM14BS600110. The start captures are in artifacts/bmc/h8dg6-start-2026-12-26.

  fanmap-1.txt       BMC fan speeds before and after output 1 of the W83795 fan chip was taken off temperature inputs 3 and 4.
                     Its duty register (210) went from ff to a5. The other outputs stayed at ff. The registers were put back.
  fan-chip-1..3.txt  register reads of the same chip, before the test. 20f = 00 is the output mode.
  temps-ubuntu6.csv  one line per T10 every 5 s: time, hottest CPU C, card, card C, W, W limit, MHz, load %, MiB, throttle bits.

LIMITS
- All six headers with a reading slowed: FAN1 to FAN4, FAN7, FAN8. FAN5 and FAN6 had no reading, so nothing is known of them.
- The speeds after the change were read about 10 s later and may not have settled.
- Nobody has traced the fan cables or read a fan or cooler label. The manual's board drawing names FAN7/CPU1 and FAN8/CPU2.
- The load test ran on all three cards from about 22:35. The highest reading in this file is 86, 86 and 87 C for cards 0, 1 and 2.
  A separate guard stopped each engine at 87 C. Its log is not here.
- That the fans were at full duty during the load test comes from the session's notes. This file has no fan reading.

AFTER THESE CAPTURES, FROM THE SESSION'S NOTES
- The operator turned the chassis fans around between about 23:18 and 23:33. All of them had been blowing out of the case.
  FAN4 was left unplugged until about 23:47, then read 1521 RPM.
- With the fans turned, the three cards ran for 15 min at 450 MHz under a controller that puts a card in its low-power state at 84 C
  until it is back at 75 C. The highest readings were 83, 83 and 84 C. The cards spent 41, 82 and 90 % of the time in low power.
  So that run is not comparable with temps-ubuntu6.csv.
