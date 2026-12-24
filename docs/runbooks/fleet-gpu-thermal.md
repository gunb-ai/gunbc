# Fleet GPU heat, power and clocks

Run from the repository root with the fleet automation SSH key. The instrument uses enrolled host keys and reads each host once per sweep. It makes no remote changes.

```sh
gunbc run --source-root dag --source-root src/v2 \
  --entry dag/gunbc/instruments/fleet_gpu_thermal.dag --function check
cat target/fleet-gpu-thermal.txt
```

Each completed sweep replaces the local report. Use `--function observe` to collect the same report without failing on findings. Neither command schedules further checks.

* Check PCI counts against the device catalogue. A matching count alone cannot establish identity. Power comparisons use installed board intents and host plus GPU UUID, falling back to PCI when the catalogue lacks a UUID. Dan's T10 has a separate 100 W boot setting.
* NVIDIA reports either an absolute operating limit or remaining thermal headroom. AMD readings pair hwmon temperature channels 1–3 with their critical limits in millidegrees Celsius. The 2°C warning margin is advisory. A power cap event alone does not establish thermal throttling.
* Compare sampled SM clocks with recorded boot settings where available. Dan's T10 uses 450 MHz for Qwen4 serving and 405 MHz for Muse prefill. A low sample cannot prove a lock is installed. Unknown ceiling policies and unavailable AMD throttle flags are informational.
* A nonzero check warrants review for inventory differences, missing NVIDIA rows, unread hosts, missing temperature or cap evidence, unknown power policy, cap drift, clock read errors on NVIDIA, sampled clocks above policy, heat warnings or thermal slowdown. Negative sensor placeholders indicate missing data. Inspect the affected card under representative load and verify cooling and boot settings before changing limits.
