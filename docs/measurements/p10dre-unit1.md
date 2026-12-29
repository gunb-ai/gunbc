# yussuf · JWIPC P10DRE-N4I unit 1

Fleet handle `host-2de75a` has the reserved name `yussuf`. The bench asset remains `jwipc-p10dre-n4i-unit1`. The operator identified BMC eth1 as `8c:32:23:13:7a:c5`. Its DHCP address can change. Verify the controller identity and credential rotation before enrollment. After a reliable POST, verify the host NIC separately, apply the registered name at install and verify LAN, host key and tailnet identity before any serving admission.

**Bench decision, 2026-12-28. Keep power disconnected.** Inspect F1 and the displaced P1 first. Defer CPU swaps until the physical damage has been assessed and repaired. Both Gold 6262V processors were reported installed, J2 open and T10s removed.

## Photo index and terminal map

[Rear overview](https://drive.google.com/file/d/18cG-EOBLT275H2fxuuIbX8Ze5uKIKGWo/view) is the location key. Use the original portrait frame with CPU1 above CPU2 and the laptop at the top.

| Red circle | Landmark | Registration |
|---|---|---|
| Below CPU2 | Seven black packages between two screws, four spaced and three close together | Rotate 160919 a quarter turn counterclockwise. Its top screw lands at the left end, with P1 nearest that screw and P2 one group to the right. The 470 bodies are above the small components. |
| Lower left | Row ends of the DIMM connectors by the board edge | One of the two remaining damage areas |
| Upper right | Board corner above the expansion connector rows, near the mounting hole | The other remaining damage area |

The last two circles localize the K and F groups collectively. The red strokes and image scale leave the individual assignment uncertain. Use the close-up IDs for probing. No additional photographs are needed to start. JPWR2 is on the opposite face.

Use each linked photo as displayed, without rotating it. Directions name **board pads** in that frame. The [site records](../../dag/product/p10dre/damage.dag) use local IDs, independent of printed designators. Boxes start at the upper left of the upright original, with x increasing right and y down. The [archive](../../dag/product/p10dre/photographs.dag) records original hashes and Drive IDs. Camera dates remain unverified.

| Site | Photo and orientation | Observation | Open question |
|---|---|---|---|
| P1 | [160919](https://drive.google.com/file/d/19-SR5sybwonp6D2iAfP_XuIWMGC_aYGW/view), screw above, 470 bodies right | Upper vertical tan part beside 2R2 is offset to the right | Does either end still contact its pad? |
| P2 | Same view, one repeated group below P1 | Bare vertical pair with residue | Compare against [160924](https://drive.google.com/file/d/1SuRFtwaYshOQlcmTR1nGsEdCbY8ZipRw/view) and [160928](https://drive.google.com/file/d/1m_61G6VnIIijz53i1Uslmmpb9JC0CAwu/view). Check for torn copper or ceramic remnants. |
| K1 | [160959](https://drive.google.com/file/d/1M3ktOEKgeS_fUqQwlFUQzj9gpKuL6Ums/view), KL3 upside down, two leads above | Operator suspects lift | Side view of all three joints. Marking alone cannot settle identity or pinout. |
| K2 | Same view, horizontal pair immediately right of K1's upper right lead and adjacent small body | Bare pads with residue | [160953](https://drive.google.com/file/d/1wvOkjW94ElUx4dYpEL9PToK5VFd7vM70/view) has a tan body in a similar location. Check both endpoints before treating it as equivalent. |
| K3 | Same view, upper horizontal trace near right edge | Second vacant pair | Original population unknown. Leave open pending evidence. |
| F1 | [161016](https://drive.google.com/file/d/1u0fXv2KkZMIJDHA4eH9h_44nBXq-qckb/view), 0 marking at lower left | Fractured body along lower-left to upper-right diagonal | Inspect both lands, adjacent copper and loose fragments. Value and net unknown. |
| JPWR2 | [IMG_0429 before break](https://drive.google.com/file/d/1xOhCrfbl9fSemYrXctvInEKFh9ezTqJF/view), component side, latch below | Operator reports broken latch-side contact nearest JPWR1 and fragment removed | Inspect header, mating terminal and solder joints. Replace damaged header before return to service. |

## Partial netlist

One reported connection joins an unspecified +12 V contact on JPWR1 to an unspecified +12 V contact on JPWR2. Both inputs reportedly showed rising resistance to ground. No specific pair, meter baseline or settled resistance was recorded. Keep this report separate from the GH200/P4261 measured-net builder. It establishes neither current capacity nor which regulator each header supplies.

All 14 named damage-site terminals are unassigned. Unknown pads may share nets. The two filmed starts support a VCCIN-stage hypothesis under the V10 interpretation of P10DRE08. They do not tie any photographed pad to VCCIN.

## Next bench session

1. With power disconnected and the board discharged, inspect F1 and P1 for loose fragments, detached copper and accidental contact. Leave loose parts untouched for the repairer. Do not press on them with probes.
2. Use 160924 as the immediate P2 comparison. Both groups show a vertical tan body below and right of 2R2, between the small upper horizontal part and the larger lower horizontal part. That makes a lost component plausible at P2. Check intact, accessible pads against verified ground, comparing top with top and bottom with bottom in the original frames. Record settled resistance, including units and lead baseline. A similar reading alone cannot identify a component value.
3. Check the K group paths below. Record point IDs, board state and readings directly in the bench log. If a trace measures open, first distinguish a failed joint from a damaged trace by comparing the board pad and device lead to the same reference. No resistance reading alone establishes the cause of the shutdown.
4. Once repairs and connector integrity are verified, repeat the filmed single-CPU A1 configuration with J2 open, changing only the processor between trials. Compare the last LED transitions with the [existing start analysis](../../dag/gunbc/machine_intake/jwipc_p10dre_n4i_start_gap.dag). Record any change before attributing a cause.

## First trace checks in the KL3 group

In [160959](https://drive.google.com/file/d/1M3ktOEKgeS_fUqQwlFUQzj9gpKuL6Ums/view), K4 is the slightly skewed vertical black chip immediately right of K1. K5 is directly below K4. K6 is the horizontal black chip directly below K2. K7 sits left of K3 on the upper trace.

These three paths follow visible copper. Check each pair separately after inspection. A lifted lead may be open to its own board pad even when the copper between pads is intact.

```text
K7 right ─── K3 left                 K3 right → via

K1 upper right ─── K4 bottom ─── K5 top
                    [body]
                   K4 top ────── K2 left ─── K6 left
```

The drawing groups endpoints by candidate net. Use the photo for physical positions. K4 separates two candidate paths. Do not bridge across K4, K2 or K3. Keep measurements at the board pads distinct from measurements at component leads.
