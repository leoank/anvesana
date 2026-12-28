# bbaum-pc-7 linux 2026-12-28 baseline-performance-llm vs bbaum-pc-7 linux 2026-12-28 baseline-balanced-llm


### System

|  | bbaum-pc-7 linux 2026-12-28 baseline-performance-llm | bbaum-pc-7 linux 2026-12-28 baseline-balanced-llm |
|---|---:|---:|
| run | bbaum-pc-7_2026-12-28_204507_linux_baseline-performance-llm | bbaum-pc-7_2026-12-28_204035_linux_baseline-balanced-llm |
| started | 2026-12-28T20:45:07+00:00 | 2026-12-28T20:40:35+00:00 |
| hostname | curiosity | curiosity |
| platform | Linux-7.0.14-aarch64-with-glibc2.42 | Linux-7.0.14-aarch64-with-glibc2.42 |
| bios | Insyde G2621NMS.111 (11/06/2026) | Insyde G2621NMS.111 (11/06/2026) |
| nvidia_driver | 615.78.08 | 615.78.08 |
| power_profile | governor=performance | governor=performance |
| on_ac_power | True | True |
| ram_gb | 128.9 | 128.9 |
| gpu_mem_total_gb | - | - |
| gpu_power_limit_w | None | None |
| gpu_max_sm_clock_mhz | 3003 | 3003 |
| python | 3.12.15 | 3.12.15 |
| gpu | NVIDIA RTX Spark N1X (6144-core Blackwell RTX GPU) | NVIDIA RTX Spark N1X (6144-core Blackwell RTX GPU) |

### Benchmarks

| metric | unit | bbaum-pc-7 linux 2026-12-28 baseline-performance-llm | bbaum-pc-7 linux 2026-12-28 baseline-balanced-llm | change |
|---|---:|---:|---:|---:|
| llm.gpt_oss_20b_pp512 | tok/s | 5,351.66 | 5,298.55 | -1.0% |
| llm.gpt_oss_20b_pp512.avg_power | W | 22.86 | 17.57 | -23.1% better |
| llm.gpt_oss_20b_pp512.efficiency | tok/s/W | 234.11 | 301.54 | +28.8% better |
| llm.gpt_oss_20b_pp512.avg_sm_clock | MHz | 2,522.00 | 2,471.18 | -2.0% worse |
| llm.gpt_oss_20b_pp512.throttle_reasons | NVML mask | 1,024.00 | 1,024.00 | +0.0% |
| llm.gpt_oss_20b_tg128 | tok/s | 92.25 | 91.91 | -0.4% |
| llm.gpt_oss_20b_tg128.avg_power | W | 50.90 | 50.55 | -0.7% |
| llm.gpt_oss_20b_tg128.efficiency | tok/s/W | 1.81 | 1.82 | +0.3% |
| llm.gpt_oss_20b_tg128.avg_sm_clock | MHz | 2,536.24 | 2,537.91 | +0.1% |
| llm.gpt_oss_20b_tg128.throttle_reasons | NVML mask | 1,024.00 | 1,024.00 | +0.0% |
| llm.gpt_oss_120b_pp512 | tok/s | 2,115.09 | 2,137.62 | +1.1% better |
| llm.gpt_oss_120b_pp512.avg_power | W | 49.98 | 47.36 | -5.3% better |
| llm.gpt_oss_120b_pp512.efficiency | tok/s/W | 42.31 | 45.14 | +6.7% better |
| llm.gpt_oss_120b_pp512.avg_sm_clock | MHz | 2,472.29 | 2,521.05 | +2.0% better |
| llm.gpt_oss_120b_pp512.throttle_reasons | NVML mask | 1,024.00 | 1,024.00 | +0.0% |
| llm.gpt_oss_120b_tg128 | tok/s | 65.42 | 65.12 | -0.5% |
| llm.gpt_oss_120b_tg128.avg_power | W | 54.58 | 53.60 | -1.8% better |
| llm.gpt_oss_120b_tg128.efficiency | tok/s/W | 1.20 | 1.21 | +1.3% better |
| llm.gpt_oss_120b_tg128.avg_sm_clock | MHz | 2,515.15 | 2,541.08 | +1.0% better |
| llm.gpt_oss_120b_tg128.throttle_reasons | NVML mask | 1,024.00 | 1,024.00 | +0.0% |

### Telemetry per phase

| phase | measure | bbaum-pc-7 linux 2026-12-28 baseline-performance-llm | bbaum-pc-7 linux 2026-12-28 baseline-balanced-llm | change |
|---|---:|---:|---:|---:|
| idle | avg_gpu_power_w | 2.6 | 2.6 | -0.4% |
| idle | peak_gpu_power_w | 2.7 | 2.6 | -3.3% better |
| idle | avg_gpu_sm_clock_mhz | 2,340.0 | 2,340.0 | +0.0% |
| idle | avg_gpu_clock_mhz | 2,340.0 | 2,340.0 | +0.0% |
| idle | peak_gpu_temp_c | 41.0 | 42.0 | +2.4% worse |
| idle | peak_soc_temp_c | 43.7 | 44.7 | +2.3% worse |
| idle | peak_thermal_c | 43.7 | 44.7 | +2.3% worse |
| idle | avg_cpu_util_pct | 0.3 | 0.6 | +93.3% better |
| idle | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| idle | peak_ram_used_gb | 5.6 | 5.7 | +1.2% worse |
| idle | gpu_energy_wh | 0.0058 | 0.0057 | -1.7% better |
| llm | avg_gpu_power_w | 16.9 | 10.9 | -35.4% better |
| llm | peak_gpu_power_w | 55.2 | 61.1 | +10.8% worse |
| llm | avg_gpu_sm_clock_mhz | 2,388.4 | 2,370.3 | -0.8% |
| llm | avg_gpu_clock_mhz | 2,388.4 | 2,370.3 | -0.8% |
| llm | peak_gpu_temp_c | 67.0 | 64.0 | -4.5% better |
| llm | peak_soc_temp_c | 80.3 | 72.5 | -9.7% better |
| llm | peak_thermal_c | 80.3 | 72.5 | -9.7% better |
| llm | avg_cpu_util_pct | 22.7 | 28.4 | +24.9% better |
| llm | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| llm | peak_ram_used_gb | 66.5 | 66.6 | +0.2% |
| llm | gpu_energy_wh | 0.3295 | 0.3831 | +16.3% worse |
| whole run | avg_gpu_power_w | 14.4 | 9.9 | -31.0% better |
| whole run | peak_gpu_power_w | 55.2 | 61.1 | +10.8% worse |
| whole run | avg_gpu_sm_clock_mhz | 2,378.3 | 2,366.4 | -0.5% |
| whole run | avg_gpu_clock_mhz | 2,378.3 | 2,366.4 | -0.5% |
| whole run | peak_gpu_temp_c | 67.0 | 64.0 | -4.5% better |
| whole run | peak_soc_temp_c | 80.3 | 72.5 | -9.7% better |
| whole run | peak_thermal_c | 80.3 | 72.5 | -9.7% better |
| whole run | avg_cpu_util_pct | 18.1 | 24.9 | +37.3% better |
| whole run | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| whole run | peak_ram_used_gb | 66.5 | 66.6 | +0.2% |
| whole run | gpu_energy_wh | 0.3633 | 0.4083 | +12.4% worse |
