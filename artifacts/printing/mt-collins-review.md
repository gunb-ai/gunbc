# Mt Collins cassette fit review

![Assembled tray](mt-collins-assembled.png)

![Separated panels](mt-collins-exploded.png)

These renderings use the review entry’s panel solids. Alternate colours distinguish panels. Gold marks the supports and coral marks the lock posts. The exploded view separates neighbouring panels by 19 mm.

![Top view of the tray](mt-collins-review.svg)

The profile supplies a measured outline, ten round keyhole centres and two locking screw positions. The review uses interval midpoints. MH21 through MH26 belong to the OCP guide and have no tray posts.

The tray includes side rails, one front pull, and the rear attachment holes. Rear accessories, cooling and the power assembly are separate design work. The pull has no loaded lifting qualification.

The generator now refuses this tray. MH1, MH3, MH5, MH8, MH9, MH11, MH12, MH14, N1 and N2 were not measured closely enough for fixed posts; only MH6 and MH15 were. The print results and instructions below are from before that refusal.

## First fit

Lay the assembled tray flat. Check all ten pads for contact and check clearance beneath both socket backplates before starting either screw. Compare N1 and N2 with the pilot centres with the board at rest. N1 depends on a diagonal measurement and the survey assumes the N2 reading ends at the centre. Stop if either is off centre. The M3 × 8 screws and pilot engagement are proposals.

## Sliding capture

[IMG_0377](https://drive.google.com/file/d/1cUreVBYGl63Vh9C0e21SeJgydg_SUv8f/view) and [IMG_0386](https://drive.google.com/file/d/1fz-VOIF21YoJOtOArLhFymGyWEuMxAg1/view) show the narrow ends toward the front. The board would drop onto headed studs and move rearward. With the locked board as the datum, move the studs toward the grip by the locked travel and leave N1 and N2 fixed.

The 14 mm slot length, 8 mm entry and 3 mm neck give a nominal 8.5 mm to the end stop. The original locked travel is unknown. The 3.5 mm slot leaves only 0.25 mm per side for a nominal 3 mm neck. The survey intervals exceed that allowance. A fixed ten-stud pattern needs an alignment check across panels. The stationary trial uses flat supports so there is no sliding retention.

## Reproduce the review

```sh
gunbc run --source-root dag --source-root src/v2 --entry dag/product/printed_chassis/tray_review.dag
```

The entry requests the Collins profile from the same seat and panel generator used by Altra. The output describes local panel geometry, placement, joint order and survey evidence. Keep inventory and print scheduling separate from this review. The Altra rack and residential assemblies own their rear geometry and remain specific to that configuration.

## PSU support study

![PSU interface](mt-collins-psu.svg)

The [installed cage](https://drive.google.com/file/d/1x_lRWUYbFIT6ypihjP4TSd-5L1f_sASj/view) is at the bottom right of the chassis photo. Rotate the view half a turn to match the [bare board](https://drive.google.com/file/d/1cUreVBYGl63Vh9C0e21SeJgydg_SUv8f/view). The sockets run along edge I. The open bay spans J to H and I to G. The panel under it is mainly P1 and extends into P4, with a narrow strip on P2 and P5.

The operator measured the bare PSU bottom 3.5 mm below the board underside on 26 December 2026. The 8 mm panel starts at −4 mm and ends at +4 mm. The PCB underside is at +14.35 mm. The resulting nominal support height is 14.35 − 4 − 3.5 = **6.85 mm**. The CPU backplate reading remains separate.

The fit trial adds two 112 × 10 mm strips on P1, centred 25 mm and 115 mm forward of the tray rear edge. Both run from 32 to 144 mm across the tray from the left edge. These positions are design choices based on the notch and solid bands around the vents. The strips carry the cases directly without the original cage. They provide no lateral retention or latch.

Confirm actual PSU length, width and spacing. Check both cases for level contact on both strips without rocking, loading the connectors or lifting the board. Verify final height after slicing and printing. No fit or load test has been performed.

## Four-panel PlateCycler trial

Use the `mt-collins-tray` root and `a1-mini-petg-functional-v2-platecycler` recipe. The four panels make a contiguous two-by-two section. Each job prints one panel per plate, with the cycler end routine after each panel including the last.

| Printer | Plate order | Request ID |
| --- | --- | --- |
| printer-01 | p2,p5 | mc-trial-20261226-01 |
| printer-02 | p3,p6 | mc-trial-20261226-02 |

Check the first automatic exchange on each printer. The installed cycler reading records hardware presence only. A successful exchange requires the old plate to leave and the new plate to seat correctly before the next panel starts. Keep the same request ID for subsequent status passes.
