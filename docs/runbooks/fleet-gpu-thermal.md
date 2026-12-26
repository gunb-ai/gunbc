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

## Model, device and configuration matrix

Run these commands in sequence from the repository root. The second command reads the first command's local snapshot. It does no SSH or device configuration.

```sh
gunbc run --source-root dag --source-root src/v2 \
  --entry dag/gunbc/instruments/fleet_gpu_thermal.dag --function observe &&
gunbc run --source-root dag --source-root src/v2 \
  --entry dag/gunbc/instruments/gpu_efficiency_matrix.dag --function efficiency_matrix
```

Open `target/gpu-efficiency-matrix.txt`. The final section uses pipe-separated columns. Filter by host and PCI address to examine a device, or by artifact, stack, cards and active requests to compare equivalent work. A row describes a candidate. It does not grant permission to start an engine or set a limit.

* The snapshot associates enrolled endpoints with PCI functions, card memory, power, temperature and selected systemd services. For the known Strata JSON paths it reads selected model and sizing fields. A service path is evidence of a launch configuration. Defaults, build identity and runtime overrides can still require verification.
* The reference tables preserve the declared replica roster, host RAM and disk accounting, concurrency observations, prefill measurements, historical two-card results, R9700 power samples and Flash Next quantization outcomes. A declared replica can outlive its underlying hardware. Rented stacks remain reference configurations. A missing reading stays unknown.
* The matrix crosses devices with the roster, live configurations, Muse and Qwen4 workflows, the Ada pair plan and Flash Next quantization rows at each active level of `serving_benchmark_v1`. Different sources can describe the same deployment at different levels of detail. Avoid pooling them until you verify the exact artifact, engine build, context, KV cache, residency, parallelism and topology.
* The screen applies the existing Ada plan's 1,024 MiB idle bound to all cards as a conservative scheduling heuristic. The context check includes the high end of the retained-context band, tool delta, template allowance and output. It checks active slots separately. Retained-session fit, runtime overhead, host memory, interconnect, bandwidth and real placement still require validation. A group row describes one potential member. A different group size needs its own measurements.
* The device range reflects power settings and the fleet fraction. Host electrical status comes from the repo's PSU, circuit and allocation derivation. Any unresolved outcome on the host keeps that host under review. An inventory mismatch requires reconciliation before using a derived allocation. Reported watt limits do not bound short peaks.
* With no verified clock control, power-only measurements can set both `max_mhz` and `ceiling_mhz` to zero. This explicitly denotes an unmanaged clock. It cannot qualify as a measured positive clock lock. On AMD, missing throttle evidence still needs resolution before qualification.

### Energy evidence

The existing benchmark runner now reports estimated GPU millijoules per generated token for admitted levels. It sums board mean milliwatts across all participating devices and multiplies by the measured round windows in seconds, then divides by total generated tokens. This includes prefill within the active rounds. It excludes idle gaps and host power. Keep group power and group throughput together. The native runner still targets its configured NVIDIA cell. Reading AMD sensors does not provide a vendor-neutral benchmark launcher.

On Dan, the two historical R9700 Strata runs without conversation caching recorded the following figures.

| Cap | Busy mean | Sampled peak | Junction max | Turn 2 aggregate | Turn 3 aggregate |
|---|---|---|---|---|---|
| 210 W | 204 W | 234 W | 90°C | 13.36 tok/s | 12.27 tok/s |
| 300 W | 266 W | 392 W | 100°C | 14.16 tok/s | 15.01 tok/s |

The historical power samples span more than the two turns. These rows cannot establish joules per token or the best clock. The 210 W cap is the recorded board minimum. Keep the second board's policy unresolved until the physical inventory links its PCI identity. The current driver clock-control concern remains open.

### December 24 fleet snapshot

The [read-only snapshot](../../fixtures/gpu_bench/fleet/2026-12-24.txt) records the source for the following cross-check. Reproduce it offline by copying the fixture to `target/fleet-gpu-thermal.txt` in a clean checkout and running the second command above. That copy replaces any existing local snapshot. The matrix resolves declared facts from the current checkout.

| Host | Observed service layout | Model and configuration | Measurement boundary |
|---|---|---|---|
| srv1 | Two lil-vLLM replicas | Flash Next, one Max-Q and one Workstation | Separate the two board variants |
| srv3 and srv4 | One Strata service per RTX 2000 Ada | Qwen4 Compact, INT8 KV, one active slot per card | Keep host power policies separate |
| Ken | One engine across three T10s | Flash Next IQ3_S, Q4 KV, 65,536 resident, four active slots | Sum all three boards and use the smallest thermal margin |
| Dan, PCI 01 | One T10 | Qwen4 Compact, INT8 KV, two active slots | Separate from the historical Muse runs |
| Dan, PCI 83 and c3 | One engine per R9700 | Flash Next IQ3_S, Q4 KV, 32,768 resident, active slots unspecified | Separate board samples and account for shared host resources |

Both Flash Next IQ3_S layouts configure 229,376 tokens. Their different KV residency and GPU counts change the work done on each card. The older A16 entries are declarations and did not appear on PCI in this snapshot.

The snapshot produced 1,392 candidate rows across 12 GPUs, 29 configuration records and four active levels. All five hosts with visible GPUs had unresolved electrical inputs. Missing facts included PSU ratings or efficiency, non-GPU loads, and shared supply limits. Dan's T10 lacked a physical board identity and the second R9700 was still recorded as absent. All 12 GPUs exceeded the borrowed idle threshold. This snapshot supports planning only. No new workload was launched.
