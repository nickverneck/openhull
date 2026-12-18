# Local measurements

Arch Linux, Ryzen 7 2700X, 16 logical CPUs, Rust 1.100.1. Native graphical smoke used an NVIDIA RTX 3080 with Vulkan driver 620.85.02 on Xvfb. The headless timings below are CPU measurements. The integration workspace uses release opt-level s. Measurements are one local sample with no fixed clocks or isolated cores.

| LIVE step with three Okeanous waves | Median ms | p95 ms | p99 ms |
|---|---:|---:|---:|
| Monohull | 0.156 | 0.197 | 0.230 |
| Catamaran | 0.310 | 0.364 | 0.436 |
| Trimaran | 0.461 | 0.488 | 0.577 |

`python benchmarks/run.py` builds, launches each executable directly and records peak RSS in KiB. [CPU results](../benchmarks/cpu.csv) use 30 warmups and sorted nearest-rank samples. Each column is nanoseconds. Generation includes topology and mass. Clip is flat-water integration. Sample measures the full vertex batch. Forces include sampling again. Step includes forces and integrator. Do not sum nested costs. The 1,000-step monohull run used a median 102 µs for the isolated water batch. An advance alone was about 0.11 µs. Peak process RSS was 14,960 KiB for the harness. A separate release parallel search measured 7,678 designs/s and 23,528 KiB peak including the process. Its timer excludes CSV writing. See [accuracy](validation.md).

| Chromium 158.0.8127.107 SwiftShader intervals | Samples | Median ms | p95 ms | p99 ms |
|---|---:|---:|---:|---:|
| Desktop | 240 | 119.3 | 188.6 | 280.6 |
| IWER stereo | 30 | 183.9 | 407.7 | 1418.6 |

Software WebGL2 at 960 × 540 includes startup stalls. The small XR sample is a smoke diagnostic. [Stereo metrics](../benchmarks/metrics.json) and [timings](../benchmarks/timings.json) contain no physical headset measurements. The combined native and standalone headset frame budgets are unverified. The uncompressed browser WASM is about 75 MB. Profile download and shader startup, steady-state frame intervals, sampling and render passes on the target hardware before increasing resolution.
