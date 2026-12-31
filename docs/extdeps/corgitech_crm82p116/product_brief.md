# CORGITECH CRM82P116 riser card: the maker's product brief

Source for `extdeps.corgitech.crm82p116` and the rows that cite it.

The seller of a CRM82P116 riser kit sent its buyer, this repository's operator, three page images
of the maker's "CRM82P116 Product Brief" on 2026-11-12, and the operator passed them on for
recording on 2026-12-31. The maker's site, www.corgitech.us, carried no copy on the pages read on
2026-12-31 (its home page, its networking collection and its servers page), so this file is the
citation. The page images themselves are not in this repository. They are identified by their
SHA-256 values:

| Page | Format | SHA-256 |
|---|---|---|
| 1 | WebP, 1131 x 1600 | `4c9f98ed06697ec174f144ce00dda0a050eb6081ed9254d97dbe18e087aa4762` |
| 2 | PNG, 1131 x 1600 | `d9a69c006df9005d250529d035625fb85be1c3dcd1d988620a5be88a34311076` |
| 3 | PNG, 1131 x 1600 | `f3b3b2ccb5aef1b9f5dd09c4ce33cdaa6a7647cb001bcddf1f5896f795dbae99` |

What follows is a transcription of what the pages state. Nothing here was measured on a card. The
brief prints a typographic minus in `REFCLKA−`, `REFCLKB−` and the lane polarities; it is written
`-` below.

## Page 1: what the card is

Title "CRM82P116 Product Brief", subtitle "2 x MCIO x8 to PCIe 5.0 x16 riser card".

Product introduction: the card is "a PCIe riser card with 2 x MCIO X8 to PCIe X16 slots".

Product features, as numbered on the page:

1. 2 MCIO X8 interfaces.
2. 1 PCIe 5.0 X16 slot.
3. The bus bandwidth is 64GB/s.
4. It supports external power supply, providing a 6PIN power port.
5. This product does not require an operating system or specific motherboard model support.
   Just by equipping the appropriate cables at the motherboard interface, it can be easily
   expanded.

The photographs show the slot J1 along one long edge, the two MCIO sockets J4 and J5 standing
across the board, the six-position power connector CON4 at the end nearer J5, a fan header FAN1 at
the other end, and the board revision print "V:A0". The label on the back of the pictured card
reads "CRM82P116 Riser 2*MCIO x8 PCIe5.0 x16" and "SN:845R0013".

## Page 2: MCIO x8 connector pin definition (J4, J5)

One table serves both sockets. Its columns are Pin, Signal, I/O and Description.

| Pin | Signal | I/O | Description | Pin | Signal | I/O | Description |
|---|---|---|---|---|---|---|---|
| A1 | GND | GND | Ground | B1 | GND | GND | Ground |
| A2 | PETp0 | Output | Transmitter data 0 (+) | B2 | PERp0 | Input | Receiver data 0 (+) |
| A3 | PETn0 | Output | Transmitter data 0 (-) | B3 | PERn0 | Input | Receiver data 0 (-) |
| A4 | GND | GND | Ground | B4 | GND | GND | Ground |
| A5 | PETp1 | Output | Transmitter data 1 (+) | B5 | PERp1 | Input | Receiver data 1 (+) |
| A6 | PETn1 | Output | Transmitter data 1 (-) | B6 | PERn1 | Input | Receiver data 1 (-) |
| A7 | GND | GND | Ground | B7 | GND | GND | Ground |
| A8 | BP_TYPEA | Input | Device type determination | B8 | 2W-CLKA | Output | SMBus clock |
| A9 | CWAKEA# | Output | NC | B9 | 2W-DATAA | I/O | SMBus data |
| A10 | GND | GND | Ground | B10 | GND | GND | Ground |
| A11 | REFCLKA+ | Input | 100 MHz clock | B11 | PERSTA# | Input | PCIe reset |
| A12 | REFCLKA- | Input | 100 MHz clock | B12 | CPRSNTA# | Output | Device presence detect |
| A13 | GND | GND | Ground | B13 | GND | GND | Ground |
| A14 | PETp2 | Output | Transmitter data 2 (+) | B14 | PERp2 | Input | Receiver data 2 (+) |
| A15 | PETn2 | Output | Transmitter data 2 (-) | B15 | PERn2 | Input | Receiver data 2 (-) |
| A16 | GND | GND | Ground | B16 | GND | GND | Ground |
| A17 | PETp3 | Output | Transmitter data 3 (+) | B17 | PERp3 | Input | Receiver data 3 (+) |
| A18 | PETn3 | Output | Transmitter data 3 (-) | B18 | PERn3 | Input | Receiver data 3 (-) |
| A19 | GND | GND | Ground | B19 | GND | GND | Ground |
| A20 | PETp4 | Output | Transmitter data 4 (+) | B20 | PERp4 | Input | Receiver data 4 (+) |
| A21 | PETn4 | Output | Transmitter data 4 (-) | B21 | PERn4 | Input | Receiver data 4 (-) |
| A22 | GND | GND | Ground | B22 | GND | GND | Ground |
| A23 | PETp5 | Output | Transmitter data 5 (+) | B23 | PERp5 | Input | Receiver data 5 (+) |
| A24 | PETn5 | Output | Transmitter data 5 (-) | B24 | PERn5 | Input | Receiver data 5 (-) |
| A25 | GND | GND | Ground | B25 | GND | GND | Ground |
| A26 | BP_TYPEB | Input | Device type determination | B26 | 2W-CLKB | Output | SMBus clock |
| A27 | CWAKEB# | Output | NC | B27 | 2W-DATAB | I/O | SMBus data |
| A28 | GND | GND | Ground | B28 | GND | GND | Ground |
| A29 | REFCLKB+ | Input | 100 MHz clock | B29 | PERSTB# | Input | PCIe reset |
| A30 | REFCLKB- | Input | 100 MHz clock | B30 | CPRSNTB# | Output | NC |
| A31 | GND | GND | Ground | B31 | GND | GND | Ground |
| A32 | PETp6 | Output | Transmitter data 6 (+) | B32 | PERp6 | Input | Receiver data 6 (+) |
| A33 | PETn6 | Output | Transmitter data 6 (-) | B33 | PERn6 | Input | Receiver data 6 (-) |
| A34 | GND | GND | Ground | B34 | GND | GND | Ground |
| A35 | PETp7 | Output | Transmitter data 7 (+) | B35 | PERp7 | Input | Receiver data 7 (+) |
| A36 | PETn7 | Output | Transmitter data 7 (-) | B36 | PERn7 | Input | Receiver data 7 (-) |
| A37 | GND | GND | Ground | B37 | GND | GND | Ground |

The page's connector footprint drawing is captioned "pin A1 at upper right". It shows row A along
the top with A1 at the right and A37 at the left, row B along the bottom with B1 at the right and
B37 at the left, and the notch in the connector outline on the row B side.

## Page 3: power connector, outline and specifications

Power connector pin definition (CON4):

| Pin | Definition |
|---|---|
| 1 | +12V |
| 2 | +12V |
| 3 | +12V |
| 4 | GND |
| 5 | GND (sense) |
| 6 | GND |

The drawing beside the table shows the latch above pins 4, 5 and 6, the ground row, and pins 1, 2
and 3, the +12V row, on the side away from the latch, with the note "Pin 5 = sense (GND)".

Structure diagram: the board outline is 145.0 mm by 38.0 mm with four mounting holes. Two are
4.1 mm from the end that carries FAN1, one 5.0 mm from the slot edge and one 5.1 mm from the
opposite edge. One is 40.8 mm from the CON4 end and 5.0 mm from the slot edge. One is 4.5 mm from
the CON4 end and 4.8 mm from the edge opposite the slot. On the diagram CON4 sits on a footprint
with more pad positions than the six the connector uses.

Specifications:

| Item | Value |
|---|---|
| Connector 1 | 1 x PCIe 5.0 x16 |
| Connector 2 | 2 x MCIO x8 |
| Certification | FCC, CE, RoHS |
| Dimensions | 145 mm x 38 mm x 1.6 mm |
| Application range | Aleo Domain, PCIe Expansion |
| Ordering: 2 ports | CRM82P116 |
| Weight | 40 g |
| Storage humidity | 85% relative humidity |
| Storage temperature | -20 °C to 65 °C |
| Operating temperature | 0 °C to 55 °C |

The footer names CORGITECH LLC and its website. Its telephone, e-mail and postal lines are not
transcribed.

## What the brief does not state

- The wiring of the two 60 cm MCIO cables sold with the card: which contacts they carry end to
  end, which they tie to ground, and whether a row lands on the same row at the far plug.
- Signalling voltages, and which of the sideband contacts the card passes on to the slot.
- A current rating for CON4 or for the card's 3.3 V supply.
