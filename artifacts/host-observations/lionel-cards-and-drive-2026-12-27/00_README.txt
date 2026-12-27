The three Tesla T10 and the new drive of the Supermicro H8DG6-F (lionel), 2026-12-27. All times are UTC. Copies, unchanged, except where it says part.

readings-ssd-system-2026-12-27.txt: three nvidia-smi listings at 21:45:30, 21:45:38 and 21:45:46 with the engine of card 2 off, then lsblk, lspci and the state of the three engines at 21:45:46. Its last line sums up card 2's watts since the first start from the drive at 21:21.
guard.log: the one line of the program that stopped card 2's engine. The file has no date; the day was 2026-12-27.
temps-around-the-stop.csv: part of the temperature log, lines 8474 to 8479, the sample at that moment and the next one. Columns: time, highest temperature of the board's own sensors, card, card C, W, limit W, MHz, percent busy, MiB in use, NVIDIA's reasons for a lower clock.

At the time of the stop card 2 was at 42:00.0. The drive has that address since it was fitted, and card 2 is at 43:00.0.

Read by gunbc.fleet.gpu_device_observation, gunbc.fleet.host_power_operating_facts, gunbc.fleet.fleet_host_assembly and gunbc.fleet.machine_target_disk_observations.
