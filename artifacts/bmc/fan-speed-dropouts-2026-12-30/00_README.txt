Fan entries of the BMC event logs, read on 2026-12-30 with "ipmitool sel elist" on each machine. Nothing was written. Times are UTC.

  bobo.txt, butch.txt, john-tok.txt, sam.txt, ken.txt     every entry about a fan that the log held
  srv1-and-srv2-first-and-last-entry.txt                  their logs hold no entry about a fan; the first and last entry show the span

COUNTING
A lost reading is an entry "Lower Critical going low | Asserted" whose reading is 0. It lasts until the next "Deasserted" entry of the
same header.

  machine    header   lost   longest   slowest reading on return
  bobo       FAN2       34       6 s   1600 RPM
  bobo       FAN3       98       6 s   1400 RPM
  bobo       FAN4       47     185 s   1200 RPM
  butch      FAN2       12       2 s   1600 RPM
  butch      FAN4       79       2 s   1600 RPM
  john-tok   FAN3       51       2 s   1600 RPM
  john-tok   FAN4        4       8 s   2000 RPM
  sam        FAN3        4       1 s   1600 RPM
  sam        FAN4        4       0 s   1800 RPM

LIMITS
- That the fan kept turning is inferred: 279 of the 333 gaps are one second or shorter, and all end at 1200 RPM or more. Nobody watched a fan.
- butch's log holds 98 entries for a returned reading of FAN3 and none for a lost one, so FAN3 is not in the table.
- The entries fall on a few days (bobo 2026-10-09, -10, -17, -28, 2026-12-09, -10, -17; butch 2026-12-03; sam and john-tok 2026-12-16).
  What was done to the machines on those days is not in the log.
- ken's fans fell to their alarm limit of 500 RPM on two headers and once to 0; its log clock was wrong for three of the four.
- srv3 and srv4 answered "Get SEL Info command failed", so their logs are unread. dan and lionel were not read.
