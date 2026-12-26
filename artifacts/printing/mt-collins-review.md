# Mt Collins cassette fit review

![Assembled tray](mt-collins-assembled.png)

![Separated panels](mt-collins-exploded.png)

These renderings use the review entry’s panel solids. Alternate colours distinguish panels. Gold marks the supports and coral marks the lock posts. The exploded view separates neighbouring panels by 19 mm.

![Top view of the tray](mt-collins-review.svg)

The profile supplies a measured outline, ten round keyhole centres and two locking screw positions. The review uses interval midpoints. MH21 through MH26 belong to the OCP guide and have no tray posts.

The tray includes side rails, one front pull, and the rear attachment holes. Rear accessories, cooling and the power assembly are separate design work. The pull has no loaded lifting qualification.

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

The board underside is 10.35 mm above the panel surface in the emitted model. The 8 mm panel starts at −4 mm and ends at +4 mm, and the seat is at +14.35 mm. The original 3 mm stud seat is measured from its own base. Neither dimension establishes the height of the cage floor relative to the PCB. Measure the signed offset from the PCB underside to the cage bottom at both ends with the cage supported in its original position. Add that offset to 10.35 mm, positive upward. A negative result requires relief. Check the cage footprint, insertion path and retention separately. No support strips are present in the emitted tray.
