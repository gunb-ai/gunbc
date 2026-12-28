# Muse Glimmer 1.5 30B on Dan

The [instrument](../../dag/gunbc/instruments/muse_glimmer_t10.dag) runs [Unsloth UD-Q3_K_XL](https://huggingface.co/unsloth/Muse-Glimmer-1.5-30B-GGUF/tree/3fd47b689ebdc2e160b537717cae869a85e1811a) on Dan's Tesla T10 with [llama.cpp b13678](https://github.com/ggml-org/llama.cpp/releases/tag/b13678). On Dan use the OpenAI-compatible URL `http://127.0.0.1:18085/v1` and model ID `muse-glimmer-1.5-30b`. This is a text-only, single-slot service. It has no API key. Keep it bound to loopback.

The standalone context is 262,144 tokens including output. The [fleet cap](../../dag/gunbc/serving/serving_context_cap.dag) remains 229,376. This endpoint is outside the router. The model and both Q4_0 KV caches use CUDA. Tokenization, orchestration, prompt checkpoints and host-side staging still use CPU and system RAM.

## Deploy

Run from the checkout root with a matching gunbc build, tailnet access and the fleet-automation SSH identity. The instrument materializes the fleet known-hosts registry in target. Allow 17 GiB free on Dan for Q3, the CUDA runtime and extraction, plus 18 GiB if retaining the original Q4. Run actions in sequence and check each exit status.

```sh
entry=dag/gunbc/instruments/muse_glimmer_t10.dag
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function check
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function prepare
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function deploy
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function status
```

Prepare requires an inactive unit. For the original Q4 installation with the same runtime, use `stage_q3` while Q4 serves, then `stop` and `deploy`. The transient system service runs as ubuntu. Run deploy after a reboot. To stop without deleting weights use `stop`. With the original Q4 still cached, `rollback_q4` after stopping restores the 36-layer, 4,096-token launch.

Deploy verifies three SHA-256 digests, starts llama-server, checks HTTP health and runs `placement`. This checks the current systemd invocation for the model path, 53/53 layers, CUDA model and KV buffers and the configured slot size. If the placement check fails, inspect `status` before deciding whether to stop the unit. Successful actions overwrite local `target/muse-<action>.txt` files. A previous receipt can survive a failed run.

## Measure

The [pinned kit reader](../../dag/extdeps/gpu_bench/kit_source.dag) requires local gh access to gunb-ai/gunbc-private. It verifies the SHA-256 of the [v4 kit](https://github.com/gunb-ai/gunbc-private/blob/bc50f631d0cdf65b953ccf69cd3b69802277107d/tools/gpu-bench/longctx.py) and streams it to Python 3 on Dan over SSH. GitHub credentials stay on the controller. The kit writes unique JSONL files and phase metrics under the model directory. The controller saves the raw rows locally before scoring.

Run these separately while the slot is idle. Reserve the slot throughout each run. The short chat smoke checks visible responses with low reasoning effort. The two kit runs use the kit's own sampling and streaming settings.

```sh
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function kit_check
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function benchmark
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function calibrate
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function longctx
```

Use `progress` during a run for recent server timings and a GPU snapshot. Use `score_calibration` or `score_longctx` to rescore local receipts without contacting Dan. The score files report rates in thousandths of a token per second. Timing uses warm rows only. A one-token prime may have no visible first-token timestamp.

| Run | Kit CTX input | Retained sessions | Warm rounds | Tool delta | Output per round |
|---|---:|---:|---:|---:|---:|
| calibrate | 8,000 | 1 | 1 | 2,000 | 128 |
| longctx | 258,700 | 1 | 2 | 2,000 | 1,024 |

The kit converts CTX to a synthetic word count. The scorer checks the actual long prime against the [serving-benchmark/1](../../dag/gunbc/serving/serving_benchmark.dag) target of 199,466 tokens ±1%. It checks warm cache reuse and uses the repo's v4 request parser and warm level calculations. The single-session result excludes the full suite's eight retained sessions, concurrency sweep and hardware telemetry requirements. It cannot establish fleet capacity or answer quality.

## Observations on 2026-12-24 UTC

Q3 used 15,167 of 16,384 MiB at startup. llama.cpp reported 13,448.73 MiB of CUDA weights and 936.01 + 27.44 MiB of CUDA KV buffers. The calibration reused 6,346 tokens and measured 12.05 decode tokens/s.

The original ggml-org Q4_K_M smoke run measured 8.57 median decode tokens/s on three short requests with 36 layers on CUDA. For short answers send `"chat_template_kwargs":{"reasoning_effort":"low"}`. The [model template](https://huggingface.co/meta-models/Muse-Glimmer-1.5-30B/blob/main/chat_template.jinja) defaults to xhigh.

## Chassis cooling and clock control

Use the same entry with `--function thermal` to capture the BMC's zone 1 duty in hex, sensor table, GPU utilization, clocks, power, temperature and event counters. The first line is UTC. The next line should read `64` (hex 0x64, 100%). FANB is the shared chassis tachometer. FAN3 belongs to the CPU.

The passive T10 reached 86°C under sustained prefill with software thermal slowdown active. Zone 1 read 100%, FANB 3,000 RPM, system 31°C and peripheral 35°C. The existing chassis timer had restored lower readings earlier. No subsequent duty corrections appeared during the observed throttling interval. A single tachometer cannot confirm all three fans or airflow through the passive card. Check the physical fan orientation, ducting and heatsink clearance before increasing clocks.

For a reversible test on this GPU only, run

```sh
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function cap_clock
gunbc run --source-root dag --source-root src/v2 --entry "$entry" --function thermal
```

The clock action checks Q3 placement, saves pre-change observations and requests 300–405 MHz. It applies to the whole T10, independently of the service. NVIDIA persistence mode is off. Recheck after driver reload or reboot. The 100 W power cap and chassis control are unchanged. To restore the GPU's default clock policy use `--function reset_clock`. The reset can allow thermal throttling to return under load.

Compare the software thermal slowdown counter in successive readings under sustained load. A nonzero historical total alone does not establish current throttling. At 405 MHz, the observed temperature fell to 84°C, power averaged about 77 W and the counter stayed at 273,857,499 µs over an 88-second interval.

## Long-context receipt

The [v4 rows](../../fixtures/gpu_bench/v4_muse_t10/longctx.jsonl) cover one prime and two warm turns. The prime processed a 199,548-token request, including 5,829 cached tokens from calibration. Its 1,269.5 seconds include the switch to a 405 MHz ceiling and a queued smoke request that timed out. Treat this as a capacity observation. Both measured follow-ups ran under the ceiling.

| Warm turn | Prompt tokens | Cached tokens | Generated tokens | First token | Total |
|---|---:|---:|---:|---:|---:|
| 1 | 201,614 | 199,548 | 1,024 | 25.26 s | 517.58 s |
| 2 | 203,689 | 201,609 | 1,024 | 25.72 s | 544.48 s |

Median decode was 2.024 tokens/s and aggregate end-to-end throughput was 1.928 tokens/s. During the second turn the T10 held 82°C at 99–100% utilization. The software thermal counter was still 273,857,499 µs near the end of that turn. The deepest prompt tested was 203,689 tokens. Filling the entire 262,144-token allocation remains untested.

To check both recorded workloads and placement rejection cases without contacting Dan, run

```sh
gunbc test --wet //test/claim/serving/muse_glimmer_t10:all
```

After the long run, three isolated short chat requests at the 405 MHz ceiling returned the expected 1–10 sequence. Their decode rates were 5.55, 5.20 and 5.11 tokens/s. The original Q4 smoke ran with a different clock policy, context and cache format, so the difference cannot be attributed solely to quantization. The software thermal counter stayed unchanged from 02:42:40 to 03:13:03 UTC.

## Historical Qwen4 comparison

Run `score_longctx` and `compare_replay` for the Muse and Qwen4 receipts respectively. Aggregate decode counts tokens after the first token per request and divides by the union of first-token-to-completion intervals. This counts overlap once and excludes idle gaps and time when only prefill was running.

The [Qwen4 Compact replay](../../fixtures/gpu_bench/qwen4_t10/replay-slotpatch-s2-20261210T075506Z.jsonl) comes from Dan's qwen4/results/replay-slotpatch-s2-20261210T075506Z/turns.jsonl. Its 31 serve rows give 10,596 tokens over approximately 356.06 active decode seconds, or 29.76 tokens/s. The timestamps are rounded. The Strata replay had two sessions at 92,224–140,076 prompt tokens, with different GPU clocks. The Muse run had one llama.cpp session at 201,614–203,689 prompt tokens, capped at 405 MHz. The observed ratio does not isolate model architecture.

See [fleet GPU heat, power and clock checks](fleet-gpu-thermal.md) for the read-only sweep.
