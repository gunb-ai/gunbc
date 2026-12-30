H8DG6-F with two case fans on 4-pin to 3-pin adapters (2026-12-30, read on the machine). Times are UTC.
Unit: Supermicro H8DG6-F, board serial ZM14BS600110. Two of the three T10 had their engines running and were idle.

  reading.txt     the last run of the unit fan-inputs with each register as read back, all eight fan headers, card temperatures and the
                  state of the units, begun at 02:40:12.
  fan-inputs.sh   the script that unit runs once per start: six registers of the fan chip, each read back three times.

LIMITS
- Which headers carry an adapter was not looked up in the case. FAN3 and FAN4 turn at 2025 RPM while the board orders 30 %, and FAN1
  and FAN2 follow that order.
- The fan speeds are the management controller's; the duty is the lowest point of the chip's curve, not a read output register.
- Nobody watched the time from power-on until the unit runs, and the unit has not yet been through a restart of the machine.
