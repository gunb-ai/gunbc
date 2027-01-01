H8DG6-F starts with all sixteen modules refitted (2026-12-27, read from srv2). Times are UTC.
Same unit as artifacts/bmc/h8dg6-start-2026-12-26. The LAN address and the console command were removed from the serial logs.

STARTS
  four starts, text at 00:05:28, 00:06:38, 00:07:48, 00:08:57   262144MB counted, then the script cut power. They show memory
                                                                setup only. Power-on times are the text times less +39 or +40 s.
  00:09:14  text by +44 s, then stopped at code 56   post-lionel-full-1.txt, sol-lionel-full-1-stuck56.log
  00:12:22  text by +44 s, then stopped at code 56   post-lionel-full-2.txt, sol-lionel-full-2-stuck56.log
  00:15:17  text by +40 s, kernel loading at +72 s, SSH at 00:18:11   post-lionel-plain-1.txt
  tests.log has the times. hang56.png is the screen at the first stop, 00:12.

THE STOP AT 56
- Both end with 84 85 87 8d 8c 56 and stay at 56 until the restart. Memory had been counted and both network ROMs had printed.
  The last serial line is "BMC Responding". The screen adds "Checking NVRAM..".
- The manual (rev 1.1c, appendix B) has no entry for 56. It lists the other five, but not in this order.
- Both stopped starts had the BMC's network boot flag set and F12 pressed over the KVM. The 00:15:17 start had neither.
  The eight-module starts from 21:46:11 to 22:11:56 on 2026-12-26 had both and did not stop.
  Which of these mattered, if any, is not known. The flag and the key were never tried apart.

FROM THE SESSION'S NOTES, WITH NO CAPTURE HERE
- The other eight modules went back in at about 23:38 on 2026-12-26. Why the restart loop of that evening is gone is not known.
- A start by the power button at about 23:40 with all sixteen reached Linux. stressapptest then ran on 185 GB for 240 s with no
  errors, and all four memory controllers counted none.
- The BMC's event log has one correctable memory error, DIMM3A (CPU1), at 23:08:06 on 2026-12-26, with eight modules fitted.
