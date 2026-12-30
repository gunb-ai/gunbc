H8DG6-F starts and startup codes (2026-12-26, read from srv2)
Unit: Supermicro H8DG6-F, board serial ZM14BS600110 (facts-pci.txt), BMC MAC 0c:c4:7a:45:1a:0e, BMC firmware 3.16.
Two Opteron 6376, three Tesla T10 16 GB fitted throughout. BIOS 3.5c, 03/18/2016. Times are UTC.

Copies of files another session was still writing. tests.log is cut after the 22:14:45 line; a later start was under way.
The LAN addresses in the captures were replaced with names in angle brackets, and the console command was removed from
the first line of each serial log. The checksums are of the files as they stand here. No file holds a password.

STARTS
  sixteen modules: 20:45:45 silent 466 s, with a hard reset at 20:51:17   watch.log, sol-boot1.log
                   20:53:50 first text by +126 s, then network boot         f12.log, sol-boot1.log
                   21:01:11 silent until 21:11                            boot2.log, sol-before-A-slots-8.log
                   21:11:56, 21:15:58, 21:19:59 silent for 210 s each     starts.log, sol-before-A-slots-8.log
  eight modules, A slots only (P1/P2 1A to 4A):
                   21:42:37 text by +35 s, then BIOS setup                tests.log, sol-before-A8-ubuntu1.log
                   21:46:11 text by +31 s, SSH by +180 s                  tests.log, dmesg-A8-ubuntu1.txt
                   21:55:43 text by +31 s, kernel loading, stopped by hand  tests.log
                   21:58:17 text by +37 s, kernel loading, stopped by hand  tests.log
                   22:01:31 text by +31 s, SSH by +175 s                  tests.log
                   22:11:56 text by +37 s, SSH by +169 s                  tests.log
  The 22:07:43 line in tests.log is a kexec, not a start of the board.
The times after power-on are when the watching script noticed the event, polling every few seconds.

STARTUP CODES (the BMC web page misc_snoopy, query SNOOPING.XML=(0,0), about two samples a second)
  post-stuck-2.txt       21:19:59 start, sampled while silent: d0 d1 d2 d3 01 3f, then d1 again.
  post-off-1.txt         control, host off: 3f for all 46 samples.
  post-A-slots-8.txt     first eight-module start, three windows with short gaps between them.
  post-A8-ubuntu1.txt to post-A8-ubuntu5.txt   second to sixth eight-module start, four windows each.
Records in gunbc.machine_intake.supermicro_h8dg6_start_observation join the windows and drop a code repeated across a
window edge. Codes shorter than about half a second can be missed.

LIMITS
- The BMC shows codes late: d2 and d3 were still read just after a power-off. The time of one pass is approximate.
- The code before a start's first d0 or d1 belongs to what came before it (00, 87, e2 and 3f here).
- The manual (rev 1.1c, appendix B) has no entry for 01, 02, 3e, 3f, 78, ac, c6 or d2. It lists 00, 03, 0a, 34, 37, 38,
  39, 3a and 46, but the order seen here is not the order it lists, so those are not read as the manual's checkpoints.
- Which part stops the sixteen-module starts is not known: modules, slots, processor memory controllers or supply.
  The two groups of starts differ in both the modules and the slots used.
- One of six starts sent text with sixteen modules and six of six with eight. The count is small. All sixteen
  went back in later and started: see artifacts/bmc/h8dg6-start-2026-12-27.
- The module serials were read during the second eight-module start only. No beep or board LED was recorded.
- In the 20:53:50 start the image download was seen to stop at 2024 of 3303 MB. No capture of that was kept, so it is not
  in the records. Its cause is not known. The kernel had no working serial console in that start (bios-remote-access.txt:
  COM3, 3E8h, IRQ 7), so its silence on serial says nothing.
- In the 21:46:11 start the kernel could not place the T10s' 16 GB and 32 MB windows (dmesg-A8-ubuntu1.txt, "can't assign;
  no space"), nouveau failed with -12 and a soft lockup followed. That came after the download and does not explain 20:53:50.

OTHER FILES
  bios-eventlog-1.txt    BIOS event log: two CMOS checksum errors, dated 05/05/25; no memory entry.
  bios-health-1/2.txt    BIOS hardware health page.
  bios-remote-access.txt BIOS serial redirection settings.
  bmc-sdr-os-up.txt      BMC sensors with Linux up. watch.log has none while the 20:45:45 start was silent with power on.
  facts-memory.txt       modules by slot, and memory error counts of zero shortly after boot.
  facts-pci.txt, facts-gpu-bars.txt   board serial, T10 windows.
