# Altra upright rack fit trial

Use the `altra-upright` review root with the existing Altra tray. The printed parts list excludes the existing tray, PSU, fan, straps and fasteners. The model reserves only the tray panel and lower rail. Keep the tray empty, support it by hand and keep power disconnected during fitting.

## Start with the joint

Use the placement inputs under `artifacts/printing/altra-upright`. Check the support preview around the pins, rail lip and strap windows before committing material. All pieces are reusable.

1. Use `deck-0` and `deck-4` to try the first fore-aft seam on a continuous flat shelf. Lower the mating socket over the key. Check that both tiles lie flat and can be separated vertically. Stop if the seam rocks, binds or opens.
2. Add `deck-1` and `deck-5` to the right. Fit the shoes from `shoe-0` and `shoe-1` across the two rows with their tall walls to the left. Check that every peg seats and the full foot contacts the deck.
3. Use the rear stop from `fit`. With the channel removed, slide the supported empty tray toward the stop, PCIe edge up. Check the real seams, posts, handle and rear hardware over the entire stroke. Record play at the top edge and look for lip opening or lifting. Remove the tray.
4. Try the first channel and cover at the front socket row of this smaller base. Check branch exits and removal with a loose cable. Save the second channel, guide and front stop for the full base.

## Full layout

Viewed from above, the rear edge is at the top. Tile IDs increase to the right, then toward the front.

```text
           rear guard and fan
        0     1     2     3
        4     5     6     7
        8     9    10    11
       12    13    14    15
         front DC channel
```

Use the locations in the review manifest. The fan and guard project beyond the rear of the tiled area. Allow additional space for the mains lead, switch, exhaust and I/O. Verify the diagonal through-bolts, opposite locating pins and guard clearance. Check the saddle with a dummy envelope first. The two strap paths still need inspection for vent blockage, pullout and connector interference.

The DC leads leave the PSU toward the front, pass through the two guides, cross toward the tray under lift-off covers, then turn out through the side openings. Check the real bundle cross section, adapter, connector releases and bends. The loom reach estimate excludes bend and service slack. Disconnect and clear the crossing section and front stop before sliding out the tray. Never lift a populated deck by its keys.

## Read the stability screen

The review bundle from `dag/product/printed_chassis/upright_print.dag` reports `manifest.presentation.stability`. The provisional load case combines a tray-top push and base acceleration in the same adverse direction. For each board planning endpoint the model places the board at the seat and the Noctua cooler halfway back from the assumed projection limit. Both are centered vertically and along the tray depth. It treats the shoes and tray as rigidly coupled, using only the outer shoe footprint. The deck, PSU and fan contribute no restoring weight.

The policy sums the fractions of the weakest-edge push and acceleration limits, rounding each factored term up to whole thousandths. A total at or above 1000, missing inputs or a nonpositive static corner reaction prevents a pass. The corner check assumes equal stiffness. The reported sliding resistance is a demand on the contact surfaces.

Before considering loaded use, locate and weigh the installed components including printed parts, memory and cables. Repeat the screen for the complete mass distribution, PSU and fan supports. Measure sliding and joint restraint separately with secured dummy loads on the actual shelf. Check the rail lip, pegs, seams and straps for lift, slip, permanent deformation and creep at operating temperature. Include cable pulls and verify airflow separately. No screen result here authorizes loaded or powered use.
