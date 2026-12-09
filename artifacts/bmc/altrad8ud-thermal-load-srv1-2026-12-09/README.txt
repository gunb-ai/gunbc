srv1 thermal load test, 2026-12-09 (operator-approved: "you can do a load test on srv1"; container option "b is preferred").
Instrument: gunbc.bmc.altrad8ud_rail_power altrad8ud_thermal_sampling_observe (host=srv1 samples=300 pause_seconds=14),
binary built from PR #17661 head 5de62a87a59 in ~/.worktrees/srv1-thermal-load. Fans: srv1 operator hold CPU 100 / chassis 100.
Load: docker ubuntu:24.04 (sha256:168a88cc...), stress-ng (distro) --sched idle, --cpu-shares=2, --memory=48g; serving + 5 CI runners kept running.
Stages (UTC): baseline 04:27:57-04:30:54; install 04:30:54-04:31:09; cpu32 04:31:09-04:46:09; cpu64 -05:01:09; cpu128 -05:16:10;
vm (--vm 32 --vm-bytes 1G) 05:16:10, ABORT at sample 0206 05:20:22 (TEMP_DIMM_G1 80 C), watchdog docker kill 05:20:32 rc=0; cool-down observed to 05:44:24.
Files: samples/ (300 sample files + summary.txt), preflight/, analysis.py output analysis.txt, gpu.csv (nvidia-smi 15 s), watchdog.log, container-start.txt, cleanup.txt.
Memory errors: CE single-bit ECC lines 0 before and 0 after; Memory failure 0/0; HardwareCorrupted 4 kB before and after.
Cleanup: container removed (--rm), ubuntu:24.04 image deleted, remote nvidia-smi logger stopped by PID.
Watchdog note: first instance mis-read grep -c's exit 1 on a zero count as an SSH failure; fixed and restarted at 04:28:11, before any load.
