Memory per slot, fan speeds and temperatures of eleven machines, read 2026-12-17, about 16:18 UTC.

census.json has one entry per machine: bobo, butch, dan, john, john-tok, ken, sam, srv1, srv2, srv3, srv4.
  dimms   one entry per slot for which dmidecode listed a stick: slot, size, rank, maker, part, serial, speed.
          A slot that is absent had no stick listed. That is not proof that the slot is empty: a stick the
          firmware disabled is absent too (dan H1).
  fans    rpm per board header; "nan" means the board gave no reading.
  pwm     the duty register, 0 to 255, on the ALTRAD8UD boards only.
  temps   degrees C.
Nothing was written to any machine.

Read by gunbc.fleet.fleet_dimm_slots and gunbc.fleet.fleet_fan_placement.
