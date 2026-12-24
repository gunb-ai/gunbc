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

For a fixed workload, energy per token equals mean watts divided by tokens per second. A setting that uses 20% more power for 5% more throughput costs about 14% more energy per token. Conversely, lowering the clock can stretch the work long enough to increase energy per token. A power cap limits permitted draw. Only measured draw belongs in this calculation.

1. Establish the range of settings to benchmark. The sweep reports the hardware power minimum through the lower of the live cap, installed policy and fleet budget (60% of default, raised to the device minimum if needed). These are bounds on experiments. The existing lock is diagnostic only. Missing evidence or a heat warning blocks a new sweep. Retain device, chassis and circuit admission checks.
2. Build a shared reference curve from supported cap and clock pairs. Use one representative point per setting. Key the workload by model, quantization, runtime, context, concurrency, parallelism and workload phase. Keep single-card decode, multi-card serving and sustained prefill separate. Measure useful tokens and board energy over the same warmed-up interval. For a group use aggregate output and summed power across the same boards. Do not attribute group throughput to one card.
3. Supply aggregate throughput in thousandths of a token per second, mean power in mW, worst headroom in millidegrees and thermal slowdown status. Exclude incomplete evidence. Set explicit approved maximum watts and MHz, required minimum throughput and minimum headroom. The 2°C warning band is an advisory floor. Increase the required margin to cover local variation.
4. Use `gunbc.fleet.gpu_thermal.choose` for a reference candidate. Discard settings that miss requirements or throttle. Among settings within the specified tolerance of peak tokens per joule, prefer greater thermal headroom, then lower measured draw, cap and ceiling. Set `efficiency_tolerance_permille` to zero for strict efficiency or use a band justified by repeatability (10 means 1%). Compare every point to the same peak.
5. Call `choose_on_device` with the shared reference and runs from one target device or group. It returns a reference setting only if at least one local run matches it and every matching local run passes. An empty result leaves the choice unresolved. No clock or power change is automatic.

Dan's 405 and 450 MHz and Ken's 1,000 MHz are historical settings. Their different workloads and cooling conditions do not establish an efficiency curve.
