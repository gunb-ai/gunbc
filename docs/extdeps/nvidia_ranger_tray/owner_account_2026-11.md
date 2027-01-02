# A running Ranger tray: one owner's account, November 2026

Source for `extdeps.nvidia.ranger_tray`, `extdeps.nvidia.gracebmc_ranger`,
`extdeps.zt_systems.ranger_front_io_board` and the pin rows that cite it.

An owner of a running NVIDIA Ranger compute tray wrote to this repository's operator between
2026-11-16 and 2026-12-31 (each message is dated below) and allowed the content to be recorded
here. At the owner's request the owner and the lab are not named: "an owner of a running Ranger
tray" is the whole attribution. The text below is a transcription of the technical content with
identities and correspondence removed. Nothing here was read by this repository on a tray.

## Message 1, 2026-11-16: the tray, its cables and its power

- The tray is NVIDIA's "TS1C RANGER COMPUTE", P/N 675-24265-2020-T1C, with ZT Systems boards. Its
  cable map is the label inside the lid, H88-1516-001 REV X02.
- The controller is a plug-in management module in the slot printed "J18 DC-SCM" on the tray's
  front IO board (ZT Systems board 1395A3492101, rev X03, also marked BD-00325-003). No part number
  was read on the module itself.
- It carries an ASPEED AST2600 and runs NVIDIA's OpenBMC build GraceBMC-23.06-2-rc1, machine name
  "ranger" (model string "AST2600 Ranger BMC").
- One E1-type P4261 with a 699-2G530-0215-DV5 module runs in the tray.

Cables, from the lid label ("FIO" is the front IO board, "BB" the P4261 baseboard):

| Cable | From | To | Print |
|---|---|---|---|
| CA-03379-001 | BB-J7 | FIO-J12 | MCIO1 CONN |
| CA-03428-001 | BB-J8 | FIO-J13 | MCIO2 CONN |
| CA-03429-001 | BB-J13 | FIO-J20 | MGMT1 CONN |
| CA-03378-001 | BB-J14 | FIO-J19 | MGMT2 CONN |
| CA-03382-001 | power board J4 | BB-J20 | (power) |

The socket prints on the front board agree with the label where photographed (J13 "MCIO2 CONN",
J20 "MGMT1 CONN"), and BB-J8 to FIO-J13 was traced by hand.

Power. The tray's power board is fed with 48 V. There is no reading of the whole tray's input
current (fans and front board included). What exists are the P4261's own two readings, as its FPGA
reports them to the controller, which calls them "HSC 0" and "StandbyHSC 0":

- Standby, host off: HSC 0 = 7 W, StandbyHSC 0 = 27 W. Together about 0.7 A at 48 V.
- Running: StandbyHSC 0 = 37 W. HSC 0 = 162 W right after power-on, 140 to 150 W at idle, and up to
  412 W under load with the owner's own limits set (module 450 W, GPU 300 W). About 3.7 to 3.9 A at
  idle and 9.4 A at that maximum.

No contact level was measured on the running tray, and none is planned. Contacts are numbered as
SFF-TA-1016 does: rows A and B, 1 to 37, row B on the latch side.

## Message 2, 2026-11-16: the controller's lines and their order

From the controller's own start-up scripts and its pin table (GraceBMC-23.06-2-rc1 on this tray),
read on the controller. Not measurements at the sockets: the lines can be named, not which contact
carries which. "out" = the controller drives the board; "in" = the board answers. Levels are logic
levels at the controller.

A. At the controller's own boot, before standby
1. out, all set to 0 (done when FPGA_READY reads 0 at that moment, that is, when the board is not
   already up): BMC_READY, RUN_POWER_EN, LOCAL_RUN_PWR_EN, IOM_PWR_EN, EROT_FPGA_RST_L, FPGA_RST_L,
   BMC_EP_PERST_EN, PWR_BRAKE_L, SHDN_REQ_L, SHDN_FORCE_L, SYS_RST_IN_L, GLOBAL_WP.
2. in: BB_PRSNT_L must read 0 (board present). Nothing else is checked before standby or run
   power: no voltage, part number or FRU check.

B. Standby
3. out: STBY_POWER_EN = 1.
4. in: wait for STBY_POWER_PG = 1 (limit 20 s; on a miss STBY_POWER_EN goes back to 0).
5. out: BMC_EROT_FPGA_SPI_MUX_SEL = 1 (then released), FPGA_EROT_RECOVERY_L = 1.
6. out: PWR_BRAKE_L = 1, SHDN_REQ_L = 1, SHDN_FORCE_L = 1; SYS_RST_IN_L stays 0.
7. out: EROT_FPGA_RST_L = 1, then FPGA_RST_L = 1, with no pause between the two.
8. in: wait for FPGA_READY = 1 (limit about 60 s).
9. Bus work left out: the PCIe reset toward the FPGA is released and a few I2C messages go to the
   board.
10. out: BMC_READY = 1.

C. Run power (the controller's power-on)
11. out: SHDN_REQ_L = 1, SHDN_FORCE_L = 1; SYS_RST_IN_L = 0.
12. out: BMC_EP_PERST_EN = 1.
13. out: LOCAL_RUN_PWR_EN = 1 (by the scripts, the tray's own run power).
14. out: RUN_POWER_EN = 1.
15. in: wait for RUN_POWER_PG = 1 (limit 20 s; on a miss a forced shutdown).
16. IOM_PWR_EN would be raised here if an IO module were present; this tray has none, so it stays 0.
17. out: SYS_RST_IN_L = 1.
18. in: wait for SYS_RST_OUT_L = 1.
19. in: RUN_POWER_PG is read once more 5 s later.

D. Lines the controller only watches (active low; they rest at 1 on the running tray)
- SHDN_OK_L: when it falls, SYS_RST_IN_L = 0 and, 2 s later, RUN_POWER_EN = 0.
- RUN_POWER_FAULT_L, THERM_BB_OVERT_L, THERM_FPGA_OVERT_L: a fall means a hard power-off.
- THERM_BB_WARN_L and FPGA_EROT_FATAL_ERROR_L: a fall is logged.
- RUN_POWER_PG is watched as well: when it falls, SYS_RST_IN_L = 0.

E. Power-off and reset
- Graceful off: SHDN_REQ_L = 0 for 0.5 s, then 1; the board answers on SHDN_OK_L and the rule above
  does the rest.
- Forced off: SHDN_REQ_L = 0 and SHDN_FORCE_L = 0, BMC_EP_PERST_EN = 0; wait for SHDN_OK_L = 0 (up
  to 40 s); 2 s later RUN_POWER_EN = 0; wait for RUN_POWER_PG = 0; LOCAL_RUN_PWR_EN = 0; both SHDN
  lines back to 1.
- Host reset: SYS_RST_IN_L = 0 for 0.1 s, then 1.
- Standby off: all outputs 0, then STBY_POWER_EN = 0.

## Message 3, 2026-11-17: the controller's pins

For every line above: the AST2600 GPIO port and bit, the ball, and the line number, from the
controller's pin table. The number is the line's offset on the controller's main GPIO chip (8
lines per port, port A = 0); in sysfs numbering this firmware adds 816 (gpio-928, gpio-931 and
gpio-860 were read for O0, O3 and F4). Which contact of which connector carries each line is not
in the controller's files, so the table stops at the controller's pins.

Outputs (the controller drives the board)

| Line | Port | Ball | Number |
|---|---|---|---|
| STBY_POWER_EN | W7 | AD8 | 183 |
| BMC_EROT_FPGA_SPI_MUX_SEL | R4 | U25 | 140 |
| FPGA_EROT_RECOVERY_L | R6 | W26 | 142 |
| PWR_BRAKE_L | O2 | AD23 | 114 |
| SHDN_REQ_L | B5 | G26 | 13 |
| SHDN_FORCE_L | Q4 | Y26 | 132 |
| SYS_RST_IN_L | N3 | N24 | 107 |
| EROT_FPGA_RST_L | R5 | T23 | 141 |
| FPGA_RST_L | W5 | AF7 | 181 |
| BMC_READY | V2 | AD14 | 170 |
| BMC_EP_PERST_EN | R2 | V24 | 138 |
| LOCAL_RUN_PWR_EN | O0 | AD26 | 112 |
| RUN_POWER_EN | O3 | AD24 | 115 |
| IOM_PWR_EN | F4 | C22 | 44 |
| GLOBAL_WP | I6 | B16 | 70 |

Inputs the sequence waits on

| Line | Port | Ball | Number |
|---|---|---|---|
| BB_PRSNT_L | P4 | W23 | 124 |
| STBY_POWER_PG | W6 | AD7 | 182 |
| FPGA_READY | R0 | V25 | 136 |
| RUN_POWER_PG | O1 | AD22 | 113 |
| SYS_RST_OUT_L | N2 | N25 | 106 |

Inputs the controller only watches

| Line | Port | Ball | Number |
|---|---|---|---|
| SHDN_OK_L | B4 | J23 | 12 |
| RUN_POWER_FAULT_L | O4 | AD25 | 116 |
| THERM_BB_OVERT_L | O5 | AC22 | 117 |
| THERM_FPGA_OVERT_L | O7 | AC23 | 119 |
| THERM_BB_WARN_L | O6 | AC24 | 118 |
| FPGA_EROT_FATAL_ERROR_L | R7 | U26 | 143 |

LOCAL_RUN_PWR_EN also goes from 0 to 1 on the way to running (step 13, one step before
RUN_POWER_EN). It is a controller output (O0, ball AD26) that the scripts treat as the tray's own
run power. Where it lands has not been measured, so whether it reaches the P4261 or stays on the
power board's side is not known. (An earlier summary of "five lines that change between standby
and running" left it out; this message corrects that.)

## Message 4, 2026-11-17: where the sequence and pin table live, and the bus work before BMC_READY

Sent with the owner's agreement, in answer to two questions.

**Where the sequence and the pin table came from.** All of it is on the tray's controller
(GraceBMC-23.06-2-rc1).

- The sequence up to BMC_READY is `/usr/bin/bmc_ready.sh`. The run-power part after it is
  `/usr/bin/powerctrl.sh`. The standby request and the watchers are small scripts beside them:
  `stbypowerctrl.sh`, `standby_power_status_monitor.sh`, `power_status_monitor.sh`,
  `fpga_ready_monitor.sh`, `shutdown_ok_monitor.sh`.
- The pin table is not a file of its own. The line names are the `gpio-line-names` of the main GPIO
  controller (`gpio@1e780000`, chip 0, 208 lines) in the device tree the firmware boots with. They
  were read on the running controller with `gpioinfo` and `/sys/kernel/debug/gpio`. The port and bit
  follow from the offset (offset divided by 8 gives the letter, the remainder the bit), and the ball
  comes from the pin controller's own pin list in debugfs. There is also
  `/usr/share/gpio-config.json`, but it holds only two alert lines for a monitor.

**Bus work before BMC_READY.** All of it is in `bmc_ready.sh`, after FPGA_READY has read 1 and the
controller's PCIe reset is released, and all of it is on one bus: i2c-2 (adapter
`1e78a180.i2c-bus`).

- The script declares five EEPROM devices to the kernel. Its own comment places them behind the FPGA
  and says they do not answer on a cold start until the FPGA is ready: a 24c02 at 0x4e, and four
  24c64 at 0x50, 0x51, 0x52 and 0x53.
- Just before BMC_READY it writes to target 0x60 on the same bus: four pairs of writes, each a data
  register and then a command register, which the script's comments call SMBPBI registers of the
  FPGA. By those comments they set a thermal alert threshold of 105 C for four modules.
- Nothing else in that script touches I2C before BMC_READY, and the run-power script that follows
  contains no I2C command at all.
- The device tree also declares a 24c02 at 0x67 on that bus. No driver is bound to it and no script
  reads it.

Whether the board starts without the EEPROM declarations or the four threshold settings was not
tested. The voltage and current readings of HSC 0 and StandbyHSC 0 are to follow when the tray's
long job has ended.

## Message 5, 2026-12-09: the 0x60 bytes, the PCIe reset, failure handling, GPIO flags, HSC

Sent with the owner's agreement. All of points 1 are in `bmc_ready.sh`, same firmware
(GraceBMC-23.06-2-rc1).

**The four write pairs to 0x60 on i2c-2.** Each write is six bytes: the register, a count of 4,
then four data bytes. In each pair the data register is written first.

- Data register 0x5d: `04 69 00 00 00` (0x69 is 105 C), the same in all four pairs.
- Command register 0x5c: `04 ba e0 01 80` in the first pair, then `04 ba e1 01 80`,
  `04 ba e2 01 80` and `04 ba e3 01 80`.
- By the script's comments, 0xba is the SMBPBI opcode SET_THERMAL_PARAMETER, e0 to e3 and 01 are its
  two arguments, and 0x80 goes in with it as the completion code.

**The PCIe reset.** One register write each way.

- Asserted before standby power by writing 0x40000 to SCU register 0x1e6e2040 (bit 18), and only
  when FPGA_READY reads 0 at that moment, as on a cold start.
- Released after FPGA_READY has read 1, with a 0.1 s pause before it, by writing the same value to
  0x1e6e2044, which clears that bit. The release is unconditional.
- By the script's comments this is the root complex reset and it also drives PERST to the FPGA's
  endpoint. The next line gives PCI ID 1172:0000 to vfio-pci, and the five EEPROM declarations
  follow.
- BMC_EP_PERST_EN is set to 0 in the first block and this script never raises it.

**Failures.**

- Neither the EEPROM declarations nor the 0x60 writes are checked: no test of the result, no retry,
  no stop. The script carries on, sets BMC_READY to 1 and exits 0.
- On the board's side it stops in two places only: STBY_POWER_PG not high within 20 s (it then drops
  STBY_POWER_EN again) and FPGA_READY not high within 60 s.
- BB_PRSNT_L is read once at the start; if it reads high the script waits forever without reading
  it again.

**Device-tree flags for the 26 lines.** The tree carries none.

- The `gpio@1e780000` node holds the controller's standard properties and the 208 line names, and
  nothing per line. No child nodes, and no GPIO hog anywhere in the tree.
- On the running controller `gpioinfo` shows all 26 as active-high, with no open-drain, open-source
  or bias flag, and with the directions of the pin table. So the scripts drive the "_L" lines by
  their electrical level.
- Most outputs are set with `gpioset` in its exit mode (set, then let go). LOCAL_RUN_PWR_EN,
  RUN_POWER_EN and IOM_PWR_EN are exported through sysfs and kept. BMC_EROT_FPGA_SPI_MUX_SEL and
  FPGA_EROT_RECOVERY_L are exported, driven high and unexported.
- A node named `power-gpios` lists lines 106 and 107 (SYS_RST_OUT_L and SYS_RST_IN_L) with flag
  0x10, the pull-up bit, but it has no compatible string and the kernel shows no pull-up on either
  line. The pads' own pull settings in the SCU were not read.

**HSC 0 and StandbyHSC 0.** The controller reports one quantity for each: power in watts
(`Baseboard_0_HSC_0_Power_0` and `Baseboard_0_StandbyHSC_0_Power_0`). It has no voltage or current
reading for either. A second tray of the same kind reads the same at standby: about 8 W and 27 to
32 W.

The owner also asked two questions of their own, about a module locked to an earlier owner and
about a 12 V module variant; they are correspondence, not facts of this tray, and are not
transcribed here.

## Not available from this controller

- Voltage and current for HSC 0 and StandbyHSC 0. The controller has no such reading (message 5);
  power in watts is all it reports. This is not an open request.

## What was not supplied

- A part number for the management module. The notes of 2026-12-31 give what the tray's own
  records and the module's faceplate call it, and no part number.
- Which contact of BB-J13, BB-J14, BB-J7 or BB-J8 carries which line, the module's console
  included. The follow-up of 2026-12-31 identifies none by measurement; its placing of lines by
  socket is the owner's inference.
- For the generic cable used on BB-J13: its part number, whether it crosses its rows, and from
  which end its contacts were counted.
- The scripts of the later controller build, GraceBMC-23.08-1-rc1, under which the K1 was started.
- What started the K1's second start on December 14, and when the external enables were raised
  relative to its two starts.
- The signalling voltage of any line.
- The whole tray's input current.
- The pads' own pull settings in the SCU for the 26 lines (not read; message 5).
- Whether the board starts without the EEPROM declarations or the threshold writes (not tested).
- Which files hold the power-off and reset flows.
- Photographs.

## An earlier note from the same owner, 2026-10-31

About a K1-type P4261 in the server chassis it was pulled from (not the Ranger tray above): a PCIe
riser, HEPCBG4143, was cabled to the baseboard's J5 and J6 by cable RRC164-0688, with its top edge
plugged into a separate front board with a coin cell, which appeared to hold the controller and
power the riser slot. A ZT Systems power distribution board (PCB 1395A3492201, label PB-00185-003)
took 48-54 V on two round posts; a plug-in "12V VRM" card stepped that down, and a harness labelled
RWHHW-U220 (PDB-J4 to BB-J20) fed J20 with 12 V. Source for `extdeps.nvidia.p4261_k1_chassis`.

## Separate P4261 observations from the same source

These are summaries of two later accounts, outside the working Ranger tray sequence.

**December 9, 2026** — A single 699-2G530-0204-DV2 from a four-module system was installed
alone on a P4261. Its first boot stage reported socket mask `0xf`. It attempted one NVLink lane
group and stopped when the clock failed to lock. The later reply identifies the controller console path. It supplies no first-stage observation for the local DV5 or DV9.

**December 24, 2026** — The 12 V baseboard described above was identified as K1.
The owner saw no autonomous start at 12 V and reported standby with external 3.3 V enable.
This is one specimen in a different setup. Its divider values and operating limits remain unknown.
The follow-up below gives the run-power result.

The owner described BB-J13 and BB-J14 as 74-contact MCIO (SFF-TA-1016) and reported that
a generic MCIO cable latched into BB-J13 on that K1 as a breakout. This establishes one
mechanical fit. The follow-up identifies some grounds. No J14 mating result, E1 fit or complete cable table was supplied.

## Follow-up to the December 27 and 30 questions, recorded December 31

These are anonymous reports from the same source, sent on 2026-12-31 in answer to three
questions of 2026-12-27 (the cable on BB-J13, contacts identified, what counted as standby) and
four of 2026-12-30 (watching the first boot stage, the first sign of firmware, tray parts, the
E4833 with a P2312). The November cable observation, December standby trial, working E1 and
standalone management-card trial used distinct setups. The owner: "Where something is a reading
of the layout and not a measurement, I say so." Sentences in quotation marks are the owner's;
a sentence that begins "This repository" is a caution added here and is not the owner's.

### November 5 — bare K1, free plug of a cable connected to BB-J13

The cable was a generic LetLinkSo 74-contact MCIO cable without a recorded part number.
The owner used SFF-TA-1016 numbering at the **free plug**. Seen nose-on with the latch
up, B is the latch row and 1 is at the right. The notes do not establish the direction
actually used to count the pairs or whether the cable exchanges rows. Long ground pads
at every third position tied 10 and 28 on each row to ground on this cable.

The board was at 12 V standby with its FPGA domain off. On the latch face, one pair
of sideband pads read 3.3 V through approximately 400 kΩ, a neighbour read 0.13 V
and the remaining sideband pads read 0 V. All eight on the other face read 0 V.
The owner: "Driving the low pads high and the high pair low changed nothing." No lane
pads were read. BB-J14 was never read. No numbered baseboard contact was identified:
"Because of the two cautions above we named no contact from this." The two cautions are the
unchecked row crossing and the unrecorded counting end.

The following placement is the owner's layout and firmware interpretation, at
roughly 70% confidence. The owner tentatively places run request and good, FPGA
and BMC readiness, resets, shutdown, thermal signals, console UART and RoT SPI
on BB-J13. BB-J14 may carry I²C links and the controller's single PCIe lane to
the FPGA. Presence, standby request and standby good remain unplaced. The
observations above cannot validate this assignment.

### December 14 — K1 in the tray, module absent

The tray controller and factory cables were present, with 48 V to the tray and a
separate 12.00 V supply to baseboard J20. With external enables asserted, the
controller reported STBY_POWER_PG about one second later and FPGA_READY about
eight seconds after that. Controller startup completed. Without the override the
standby-good wait was reported to fail after 25 seconds.

The board supply showed 0.265 A. The board's hot-swap telemetry showed 2.57 W.
An earlier controller-disconnected reading was 40 mA. These are different
measurement boundaries or setups. The controller automatically requested run
power. RUN_POWER_PG stayed low for about two minutes before the controller gave
up and marked the host quiesced. The owner's reading: "So the main stage did not
close at 12 V". This repository keeps the cause unresolved: the trial had no module
fitted as well as a 12 V input, and RUN_POWER_PG staying low does not say which of
the stage, its power-good threshold or the absent module held it there.

The earlier script account describes individual waits of 20 seconds for each
power-good signal. This letter left the scope of the two longer intervals
unresolved and supplied no script constants or retry counts. The notes sent
later the same day, recorded below, give the controller's log of both.

### Module console and working E1 reference

The owner saw both the stalled 0204-DV2 and working E1/DV5 through the module
console via the baseboard and a management cable to the tray controller's UART3
at 115200 baud. OpenBMC's obmc-console logged the stream and served it over SSH.
No separate debug adapter or direct console receptacle was used. The owner's
words: "Only through the tray's controller." and "No debug adapter, and no connector
on the board or the module." Neither a numbered contact nor its electrical levels
were established: "We do not know which contact carries it; by the inference above
it would be on BB-J13."

The first output on the working DV5 was MB1. The timestamps below are on MB1's
own clock. The observed power-on to Linux login interval was 2.5 to 3 minutes.

```text
[0000.154] I> MB1 (version: 1.3.1.5-th500-66838280-928fb25f)
[0000.160] I> th500-A02-0-Silicon (0x22417) Prod
[0000.165] I> Boot-mode : Coldboot-BSS
[0000.184] I> Socket mask: 0x1
[0000.187] I> Socket id: 0
[0000.343] I> Task: UPHY init
[0000.346] I> UPHY0: Config - 1
```

The owner suspects a missing start sequence in the local 16 W case: "even the
0204, which stops, prints these lines first, so a module that prints nothing has
probably not been started by the board's sequence. And without the tray's controller
the console has to be picked up on the management socket, which we have not mapped."
"Nothing is printed before MB1." This repository's caution: the local observation path
remains unverified, so the absence of observed output cannot distinguish that
hypothesis from a console that was never being monitored.

### Original management hardware and separate E4833 experiment

The owner obtained whole trays without baseboards from one eBay reseller. These
included the front IO and power boards and four baseboard cables. One missing
management module was supplied separately afterwards. That seller reported no
more stock. The owner had seen no separate offerings and found no baseboard,
management module or tray outside eBay in a December 24 search. This describes
one search, with no claim about current availability.

On the owner's E4833 with a P2312 labelled HGX Hopper 8 GPU HMC card, the
baseboard riser slot stayed dark. The owner attributed its supply to the front
IO board. A powered PCIe slot provided 12 V and the card drew about 0.18 A
with a blinking heartbeat. Its DC jack alone did not start it. A USB port
was reported never to enumerate and a network jack linked without obtaining
an address. No P4261 start or communication with the baseboard was observed.
No USB jack designator was supplied in this letter; a note later the same day
names J19. The owner's working controller is the
tray management module in the front IO board's J18 DC-SCM slot. The owner
reports the HMC has a different pinout and was kept out of that slot.

## Two notes of 2026-12-31, later the same day

These are anonymous reports from the same source, sent after the follow-up above in answer to
three further questions: what the tray's own records call the management module in J18, whether
the 25 seconds and the two minutes of the December 14 trial are single waits, and which USB port
of the E4833 was tried. Sentences in quotation marks are the owner's; a sentence that begins
"This repository" is a caution added here and is not the owner's.

### The management module in J18

No part number was supplied. The owner gave what the tray's records and the module's faceplate
show.

| Where | What it shows |
| --- | --- |
| Controller FRU objects | `P4265` and `P4265_0` |
| Controller inventory | the card is called `TEMP_DCSCM` |
| The card's record chip | a 24c02 on controller bus 11 at address 0x50 |
| Host DMI table | a "System Management Module" from NVIDIA |
| Faceplate | "a wide port printed SUV, an RJ45 printed MGMT, a power button, a button printed ID, a pinhole printed RST and a warning light" |
| Seating | "Its card edge sits in the front IO board's slot printed J18 DC-SCM." |

This repository's caution: `P4265` is the letter P followed by the last four characters of the
second field of the tray's own part number, 675-24265-2020-T1C. The FRU name may therefore name
the tray platform, and it does not by itself identify the module as a separate part. `P4265_0`
is a second object name and is not that number. `TEMP_DCSCM` and "System Management Module" are
recorded as labels: which field of the controller's inventory or of the host DMI table carries
each was not reported, so neither is read as the module's product name. Only a part number
would identify the module, and none was supplied.

### December 14 — the two intervals, from the controller's log

"Both are whole elapsed times, and neither holds a retry that we can see."

**Standby.** The controller logged "Waiting for STBY_POWER_PG-I to assert" at 05:12:26.28 "and
the unit failed at 05:12:51.68, so the one wait took 25.4 s". In the scripts of message 2 that
wait is "200 passes of 0.1 s, 20 s nominal, and each pass costs more than 0.1 s". Those scripts
were read on another tray. The K1 sat in a tray whose controller runs a later build,
GraceBMC-23.08-1-rc1 against 23.06-2-rc1, "and we have not read that build's scripts".

"The same unit then started a second time, 27 s after its first start. Its restart count reads
0 and we do not know what started it." In that second run:

| Interval | Reported |
| --- | --- |
| STBY_POWER_EN to STBY_POWER_PG | 0.96 s |
| The two FPGA resets released to FPGA_READY | 7.5 s |
| FPGA_READY to BMC_READY | 1.1 s |

This repository's caution: the follow-up above reports the failed standby wait as the start
without the override, and STBY_POWER_PG about one second after the external enables were
asserted. These notes time the second run from STBY_POWER_EN, the controller's own output.
They do not say that the enables were held in the second run, when they were raised relative
to the two starts, or what started the second. The first start cannot have begun after its own
logged wait, so the second start came at most about 1.6 s after the failure.

**Run power.** The request began about 2 s after BMC_READY. The host was marked Quiesced
between 123 and 129 s after BMC_READY; the state was sampled every 6 s. "One powerctrl process
was running at every sample, and we did not log its inner steps." By the scripts of message 2
the run power-good wait is 200 passes, and a miss is followed by a forced shutdown that waits
up to 40 s for SHDN_OK_L. The owner: "That accounts for roughly half of the two minutes; we
cannot account for the rest."

This repository's arithmetic on those figures keeps the two builds apart. Observed on the K1's
tray, under GraceBMC-23.08-1-rc1: the standby wait of 25.4 s, and a span from the request to
Quiesced of about 121 to 127 s (the request time is "about 2 s" and the state was sampled every
6 s). Stated by the scripts of message 2, read on another tray under GraceBMC-23.06-2-rc1: the
pass counts, the pauses and the limits. The later build's scripts were not read, so every figure
below that combines the two is conditional on that build running the same loops.

| Figure | Standing |
| --- | --- |
| 25.4 s standby wait | observed under 23.08-1-rc1 |
| 200 passes of 0.1 s, 20 s nominal | stated by the 23.06-2-rc1 scripts |
| 5.4 s over the nominal wait | the difference of those two figures |
| 127 ms a pass | holds only if the later build runs the same 200 passes |
| about 121 to 127 s from the request to Quiesced | observed under 23.08-1-rc1, approximate |
| 22 to 62 s after a missed run power-good | nominal path of the 23.06-2-rc1 scripts |
| 59 to 105 s | the span less that nominal path; bounds nothing on the later build |

The nominal path is the 20 s wait and the 2 s pause after the shutdown wait, 22 s, plus the
wait for SHDN_OK_L, which is stated only as an upper limit of 40 s and whose length was not
logged. The owner's "roughly half" matches the case in which that wait ran its whole 40 s. The
later wait for RUN_POWER_PG to read 0 has no stated limit. One elapsed time does not count the
executions of a loop: the standby figure is compared with the nominal wait and is not read as a
number of waits or of passes. These figures replace "after 25 seconds" and "about two minutes"
in the follow-up above.

### The E4833's USB port

"J19, with three different cords. It never enumerated."

### The original reseller

The owner reported that the seller of the trays "is gone", "so there is no one left to ask
there". The reason given is personal to that seller and is not recorded. This repository reads
the report as a reseller who no longer trades.

Asked whether a tray's management set (front IO board, management module, power board and
cables) ever goes unused there, the owner wrote: "On the management set I have no answer for
you yet."

## Permission

"You may record what we send in your public repository. Please do not name the lab or its owner
there; 'an owner of a running Ranger tray' is enough." Repeated with each later message.

## What the owner asked for in return

Where each non-ground contact of BB-J13 and BB-J14 leads on a bare E1 or K1 board (the first part
it reaches), a partial list being useful; and, if easy, the same for the sideband contacts of BB-J7
and BB-J8 (8 to 12 and 26 to 30 of each row). Also whether the rear cable cartridge between the
compute trays and the NVLink switch trays ("Ranger switch tray", 675-24265-3000-T1C) has been seen
anywhere: a part number, a photo, a listing or a teardown.
