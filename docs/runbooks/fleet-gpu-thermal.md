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

## Selecting a power cap and clock ceiling

The fleet sweep prints a conservative starting point for a benchmark. It never applies it. Start at the lowest of the installed policy, live cap and fleet fraction of the device default (currently 60%). Respect the hardware minimum. If the card reports thermal slowdown or comes within 2°C of a limit, reduce this trial cap and any known clock ceiling by 10%, rounding down before enforcing the power floor. Missing power bounds or heat evidence leave the trial pending. An unmanaged clock stays unmanaged. The 10% step is a heuristic. A lower ceiling can still exceed the clock observed during throttling.

For a measured decision, call `gunbc.fleet.gpu_thermal.choose` on supported settings from one card and workload at a time. Keep model, context, concurrency and cooling comparable. Record aggregate throughput in thousandths of a token per second, mean board power in mW over the same interval, worst sensor headroom in millidegrees and whether thermal throttling occurred. Exclude incomplete samples. Use separate measurements for sustained prefill and interactive serving.

Pass the approved host and device bounds, minimum throughput (zero for best efficiency) and minimum temperature margin in `Requirements`. The selector rejects throttled points and requires more than 2°C headroom even if a lower margin is requested. Among qualifying points it maximizes tokens per joule, breaking ties by cooler operation, lower draw, lower cap and lower ceiling. An empty result means no measured setting qualifies. Keep the existing admission checks for device support, chassis and circuit constraints before applying any setting.
