# bbaum-pc-7 linux 2026-11-18 nixos-curiosity-perf-ac vs bbaum-pc-7 linux 2026-12-28 baseline-performance-3


### System

|  | bbaum-pc-7 linux 2026-11-18 nixos-curiosity-perf-ac | bbaum-pc-7 linux 2026-12-28 baseline-performance-3 |
|---|---:|---:|
| run | bbaum-pc-7_2026-11-18_143844_linux_nixos-curiosity-perf-ac | bbaum-pc-7_2026-12-28_200902_linux_baseline-performance-3 |
| started | 2026-11-18T14:38:44+00:00 | 2026-12-28T20:09:02+00:00 |
| hostname | curiosity | curiosity |
| platform | Linux-7.0.14-aarch64-with-glibc2.42 | Linux-7.0.14-aarch64-with-glibc2.42 |
| bios | Insyde G2621NMS.10B (09/30/2026) | Insyde G2621NMS.111 (11/06/2026) |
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

| metric | unit | bbaum-pc-7 linux 2026-11-18 nixos-curiosity-perf-ac | bbaum-pc-7 linux 2026-12-28 baseline-performance-3 | change |
|---|---:|---:|---:|---:|
| cpu.math_mops | MOps/s | 1,687.20 | 1,723.90 | +2.2% better |
| cpu.math_mops_1core | MOps/s | 136.05 | 137.44 | +1.0% better |
| cpu.fp64_gemm | GFLOPS | 411.79 | 409.56 | -0.5% |
| cpu.mem_copy_bandwidth | GB/s | 156.75 | 156.54 | -0.1% |
| cpu.mem_copy_bandwidth_1core | GB/s | 48.35 | 47.82 | -1.1% worse |
| gpu.mem_copy_bandwidth | GB/s | 253.13 | 251.52 | -0.6% |
| gpu.fp32_fma | TFLOPS | 29.41 | 29.60 | +0.6% |
| gpu.fp32_fma.avg_power | W | 67.59 | 68.97 | +2.0% worse |
| gpu.fp32_fma.efficiency | TFLOPS/W | 0.44 | 0.43 | -1.4% worse |
| gpu.fp32_fma.avg_sm_clock | MHz | 2,503.17 | 2,523.52 | +0.8% |
| gpu.fp16_mma_legacy | TFLOPS | 123.35 | 122.76 | -0.5% |
| gpu.fp16_mma_legacy.avg_power | W | 57.79 | 55.46 | -4.0% better |
| gpu.fp16_mma_legacy.efficiency | TFLOPS/W | 2.13 | 2.21 | +3.7% better |
| gpu.fp16_mma_legacy.avg_sm_clock | MHz | 2,535.00 | 2,535.00 | +0.0% |
| tensor.fp16 | TFLOPS | 124.73 | 125.82 | +0.9% |
| tensor.fp16.avg_power | W | 64.00 | 62.51 | -2.3% better |
| tensor.fp16.efficiency | TFLOPS/W | 1.95 | 2.01 | +3.3% better |
| tensor.fp16.avg_sm_clock | MHz | 2,537.97 | 2,555.95 | +0.7% |
| tensor.fp16_f16acc | TFLOPS | 124.58 | 125.88 | +1.0% better |
| tensor.fp16_f16acc.avg_power | W | 51.74 | 50.51 | -2.4% better |
| tensor.fp16_f16acc.efficiency | TFLOPS/W | 2.41 | 2.49 | +3.5% better |
| tensor.fp16_f16acc.avg_sm_clock | MHz | 2,535.00 | 2,561.00 | +1.0% better |
| tensor.bf16 | TFLOPS | 124.56 | 125.86 | +1.0% better |
| tensor.bf16.avg_power | W | 53.79 | 52.54 | -2.3% better |
| tensor.bf16.efficiency | TFLOPS/W | 2.32 | 2.40 | +3.4% better |
| tensor.bf16.avg_sm_clock | MHz | 2,535.00 | 2,561.00 | +1.0% better |
| tensor.fp8 | TFLOPS | 248.07 | 248.94 | +0.3% |
| tensor.fp8.avg_power | W | 67.96 | 68.06 | +0.2% |
| tensor.fp8.efficiency | TFLOPS/W | 3.65 | 3.66 | +0.2% |
| tensor.fp8.avg_sm_clock | MHz | 2,521.73 | 2,528.00 | +0.2% |
| tensor.nvfp4 | TFLOPS | 486.76 | 491.03 | +0.9% |
| tensor.nvfp4.avg_power | W | 61.86 | 64.14 | +3.7% worse |
| tensor.nvfp4.efficiency | TFLOPS/W | 7.87 | 7.66 | -2.7% worse |
| tensor.nvfp4.avg_sm_clock | MHz | 2,473.48 | 2,496.56 | +0.9% |
| tensor.mxfp4 | TFLOPS | 488.33 | 492.17 | +0.8% |
| tensor.mxfp4.avg_power | W | 61.72 | 63.62 | +3.1% worse |
| tensor.mxfp4.efficiency | TFLOPS/W | 7.91 | 7.74 | -2.2% worse |
| tensor.mxfp4.avg_sm_clock | MHz | 2,482.79 | 2,502.00 | +0.8% |
| tensor.fp16_sparse | TFLOPS | 243.38 | 246.39 | +1.2% better |
| tensor.fp16_sparse.avg_power | W | 61.60 | 63.68 | +3.4% worse |
| tensor.fp16_sparse.efficiency | TFLOPS/W | 3.95 | 3.87 | -2.1% worse |
| tensor.fp16_sparse.avg_sm_clock | MHz | 2,474.56 | 2,507.67 | +1.3% better |
| tensor.fp8_sparse | TFLOPS | 480.12 | 488.29 | +1.7% better |
| tensor.fp8_sparse.avg_power | W | 61.48 | 63.53 | +3.3% worse |
| tensor.fp8_sparse.efficiency | TFLOPS/W | 7.81 | 7.69 | -1.6% worse |
| tensor.fp8_sparse.avg_sm_clock | MHz | 2,440.38 | 2,483.00 | +1.7% better |
| tensor.nvfp4_sparse | TFLOPS | 944.09 | 963.57 | +2.1% better |
| tensor.nvfp4_sparse.avg_power | W | 61.23 | 63.46 | +3.6% worse |
| tensor.nvfp4_sparse.efficiency | TFLOPS/W | 15.42 | 15.18 | -1.5% worse |
| tensor.nvfp4_sparse.avg_sm_clock | MHz | 2,403.35 | 2,456.67 | +2.2% better |
| cublaslt.fp32 | TFLOPS | 13.33 | 13.66 | +2.5% better |
| cublaslt.fp32.avg_power | W | 56.04 | 58.79 | +4.9% worse |
| cublaslt.fp32.efficiency | TFLOPS/W | 0.24 | 0.23 | -2.3% worse |
| cublaslt.fp32.avg_sm_clock | MHz | 1,951.61 | 2,002.01 | +2.6% better |
| cublaslt.tf32 | TFLOPS | 44.35 | 45.47 | +2.5% better |
| cublaslt.tf32.avg_power | W | 50.98 | 52.72 | +3.4% worse |
| cublaslt.tf32.efficiency | TFLOPS/W | 0.87 | 0.86 | -0.8% |
| cublaslt.tf32.avg_sm_clock | MHz | 1,951.12 | 1,999.97 | +2.5% better |
| cublaslt.fp16 | TFLOPS | 76.35 | 80.92 | +6.0% better |
| cublaslt.fp16.avg_power | W | 50.85 | 53.52 | +5.2% worse |
| cublaslt.fp16.efficiency | TFLOPS/W | 1.50 | 1.51 | +0.7% |
| cublaslt.fp16.avg_sm_clock | MHz | 1,796.67 | 1,889.96 | +5.2% better |
| cublaslt.bf16 | TFLOPS | 79.00 | 83.25 | +5.4% better |
| cublaslt.bf16.avg_power | W | 51.50 | 53.04 | +3.0% worse |
| cublaslt.bf16.efficiency | TFLOPS/W | 1.53 | 1.57 | +2.3% better |
| cublaslt.bf16.avg_sm_clock | MHz | 1,842.68 | 1,878.97 | +2.0% better |
| cublaslt.fp8 | TFLOPS | 158.42 | 165.00 | +4.1% better |
| cublaslt.fp8.avg_power | W | 53.73 | 54.82 | +2.0% worse |
| cublaslt.fp8.efficiency | TFLOPS/W | 2.95 | 3.01 | +2.1% better |
| cublaslt.fp8.avg_sm_clock | MHz | 1,866.93 | 1,901.66 | +1.9% better |
| cublaslt.nvfp4 | TFLOPS | 288.44 | 305.29 | +5.8% better |
| cublaslt.nvfp4.avg_power | W | 46.90 | 50.30 | +7.3% worse |
| cublaslt.nvfp4.efficiency | TFLOPS/W | 6.15 | 6.07 | -1.3% worse |
| cublaslt.nvfp4.avg_sm_clock | MHz | 1,710.60 | 1,792.02 | +4.8% better |
| tensorrt_rtx.fp16 | TFLOPS | 33.70 | 32.83 | -2.6% worse |
| tensorrt_rtx.fp16.avg_power | W | 47.67 | 43.70 | -8.3% better |
| tensorrt_rtx.fp16.efficiency | TFLOPS/W | 0.71 | 0.75 | +6.3% better |
| tensorrt_rtx.fp16.avg_sm_clock | MHz | 2,405.65 | 2,416.49 | +0.5% |
| tensorrt_rtx.bf16 | TFLOPS | 33.97 | 33.09 | -2.6% worse |
| tensorrt_rtx.bf16.avg_power | W | 48.59 | 45.10 | -7.2% better |
| tensorrt_rtx.bf16.efficiency | TFLOPS/W | 0.70 | 0.73 | +4.9% better |
| tensorrt_rtx.bf16.avg_sm_clock | MHz | 2,409.62 | 2,428.42 | +0.8% |
| tensorrt_rtx.fp8 | TFLOPS | 77.79 | 83.04 | +6.8% better |
| tensorrt_rtx.fp8.avg_power | W | 49.21 | 53.99 | +9.7% worse |
| tensorrt_rtx.fp8.efficiency | TFLOPS/W | 1.58 | 1.54 | -2.7% worse |
| tensorrt_rtx.fp8.avg_sm_clock | MHz | 1,757.54 | 1,904.88 | +8.4% better |
| tensorrt_rtx.nvfp4 | TFLOPS | 32.14 | 32.52 | +1.2% better |
| tensorrt_rtx.nvfp4.avg_power | W | 41.71 | 40.88 | -2.0% better |
| tensorrt_rtx.nvfp4.efficiency | TFLOPS/W | 0.77 | 0.80 | +3.2% better |
| tensorrt_rtx.nvfp4.avg_sm_clock | MHz | 2,370.44 | 2,391.30 | +0.9% |
| tensorrt_rtx.fp16_sparse | TFLOPS | 33.00 | 33.31 | +0.9% |
| tensorrt_rtx.fp16_sparse.avg_power | W | 41.97 | 39.49 | -5.9% better |
| tensorrt_rtx.fp16_sparse.efficiency | TFLOPS/W | 0.79 | 0.84 | +7.3% better |
| tensorrt_rtx.fp16_sparse.avg_sm_clock | MHz | 2,399.76 | 2,413.98 | +0.6% |
| tensorrt_rtx.fp8_sparse | TFLOPS | 79.93 | 81.67 | +2.2% better |
| tensorrt_rtx.fp8_sparse.avg_power | W | 50.08 | 55.29 | +10.4% worse |
| tensorrt_rtx.fp8_sparse.efficiency | TFLOPS/W | 1.60 | 1.48 | -7.4% worse |
| tensorrt_rtx.fp8_sparse.avg_sm_clock | MHz | 1,922.48 | 2,050.20 | +6.6% better |
| tensorrt.fp16 | TFLOPS | 78.13 | 87.00 | +11.4% better |
| tensorrt.fp16.avg_power | W | 51.61 | 56.13 | +8.7% worse |
| tensorrt.fp16.efficiency | TFLOPS/W | 1.51 | 1.55 | +2.4% better |
| tensorrt.fp16.avg_sm_clock | MHz | 1,810.17 | 1,922.13 | +6.2% better |
| tensorrt.bf16 | TFLOPS | 80.84 | 85.96 | +6.3% better |
| tensorrt.bf16.avg_power | W | 50.36 | 55.10 | +9.4% worse |
| tensorrt.bf16.efficiency | TFLOPS/W | 1.61 | 1.56 | -2.8% worse |
| tensorrt.bf16.avg_sm_clock | MHz | 1,809.90 | 1,915.57 | +5.8% better |
| tensorrt.fp8 | TFLOPS | 138.58 | 142.69 | +3.0% better |
| tensorrt.fp8.avg_power | W | 54.42 | 57.38 | +5.4% worse |
| tensorrt.fp8.efficiency | TFLOPS/W | 2.55 | 2.49 | -2.4% worse |
| tensorrt.fp8.avg_sm_clock | MHz | 1,798.07 | 1,870.38 | +4.0% better |
| tensorrt.nvfp4 | TFLOPS | 65.83 | 68.25 | +3.7% better |
| tensorrt.nvfp4.avg_power | W | 55.68 | 57.99 | +4.2% worse |
| tensorrt.nvfp4.efficiency | TFLOPS/W | 1.18 | 1.18 | -0.4% |
| tensorrt.nvfp4.avg_sm_clock | MHz | 1,970.67 | 2,030.41 | +3.0% better |
| tensorrt.fp16_sparse | TFLOPS | 85.66 | 81.93 | -4.4% worse |
| tensorrt.fp16_sparse.avg_power | W | 51.62 | 53.60 | +3.8% worse |
| tensorrt.fp16_sparse.efficiency | TFLOPS/W | 1.66 | 1.53 | -7.9% worse |
| tensorrt.fp16_sparse.avg_sm_clock | MHz | 1,939.63 | 1,923.09 | -0.9% |
| tensorrt.fp8_sparse | TFLOPS | 185.02 | 191.87 | +3.7% better |
| tensorrt.fp8_sparse.avg_power | W | 57.38 | 59.19 | +3.2% worse |
| tensorrt.fp8_sparse.efficiency | TFLOPS/W | 3.22 | 3.24 | +0.5% |
| tensorrt.fp8_sparse.avg_sm_clock | MHz | 2,035.97 | 2,077.70 | +2.0% better |
| cutlass.nvfp4 | TFLOPS | 108.21 | 104.05 | -3.9% worse |
| cutlass.nvfp4.avg_power | W | 25.83 | 24.35 | -5.7% better |
| cutlass.nvfp4.efficiency | TFLOPS/W | 4.19 | 4.27 | +2.0% better |
| cutlass.nvfp4.avg_sm_clock | MHz | 2,362.68 | 2,361.61 | -0.0% |
| cutlass.mxfp4 | TFLOPS | 105.78 | 114.88 | +8.6% better |
| cutlass.mxfp4.avg_power | W | 29.47 | 28.28 | -4.0% better |
| cutlass.mxfp4.efficiency | TFLOPS/W | 3.59 | 4.06 | +13.2% better |
| cutlass.mxfp4.avg_sm_clock | MHz | 2,368.53 | 2,369.48 | +0.0% |
| cutlass.mxfp8 | TFLOPS | 49.07 | 46.95 | -4.3% worse |
| cutlass.mxfp8.avg_power | W | 23.75 | 22.14 | -6.8% better |
| cutlass.mxfp8.efficiency | TFLOPS/W | 2.07 | 2.12 | +2.6% better |
| cutlass.mxfp8.avg_sm_clock | MHz | 2,348.24 | 2,347.98 | -0.0% |
| cutlass.fp8_blockwise | TFLOPS | 52.06 | 49.88 | -4.2% worse |
| cutlass.fp8_blockwise.avg_power | W | 24.99 | 23.62 | -5.5% better |
| cutlass.fp8_blockwise.efficiency | TFLOPS/W | 2.08 | 2.11 | +1.4% better |
| cutlass.fp8_blockwise.avg_sm_clock | MHz | 2,347.98 | 2,351.67 | +0.2% |
| cutlass.fp4_sparse | TFLOPS | 93.58 | 91.73 | -2.0% worse |
| cutlass.fp4_sparse.avg_power | W | 35.80 | 33.53 | -6.3% better |
| cutlass.fp4_sparse.efficiency | TFLOPS/W | 2.61 | 2.74 | +4.7% better |
| cutlass.fp4_sparse.avg_sm_clock | MHz | 2,381.36 | 2,377.74 | -0.2% |
| cutlass.fp8_sparse | TFLOPS | 57.82 | 59.79 | +3.4% better |
| cutlass.fp8_sparse.avg_power | W | 24.58 | 23.88 | -2.9% better |
| cutlass.fp8_sparse.efficiency | TFLOPS/W | 2.35 | 2.50 | +6.5% better |
| cutlass.fp8_sparse.avg_sm_clock | MHz | 2,352.18 | 2,352.09 | -0.0% |
| llm.gpt_oss_20b_pp512 | tok/s | - | 5,322.39 |  |
| llm.gpt_oss_20b_pp512.avg_power | W | - | 16.88 |  |
| llm.gpt_oss_20b_pp512.efficiency | tok/s/W | - | 315.31 |  |
| llm.gpt_oss_20b_pp512.avg_sm_clock | MHz | - | 2,372.00 |  |
| llm.gpt_oss_20b_pp512.throttle_reasons | NVML mask | - | 1,024.00 |  |
| llm.gpt_oss_20b_tg128 | tok/s | - | 92.83 |  |
| llm.gpt_oss_20b_tg128.avg_power | W | - | 53.26 |  |
| llm.gpt_oss_20b_tg128.efficiency | tok/s/W | - | 1.74 |  |
| llm.gpt_oss_20b_tg128.avg_sm_clock | MHz | - | 2,506.64 |  |
| llm.gpt_oss_20b_tg128.throttle_reasons | NVML mask | - | 1,024.00 |  |
| llm.gpt_oss_120b_pp512 | tok/s | - | 2,081.68 |  |
| llm.gpt_oss_120b_pp512.avg_power | W | - | 42.66 |  |
| llm.gpt_oss_120b_pp512.efficiency | tok/s/W | - | 48.80 |  |
| llm.gpt_oss_120b_pp512.avg_sm_clock | MHz | - | 2,452.50 |  |
| llm.gpt_oss_120b_pp512.throttle_reasons | NVML mask | - | 1,024.00 |  |
| llm.gpt_oss_120b_tg128 | tok/s | - | 65.48 |  |
| llm.gpt_oss_120b_tg128.avg_power | W | - | 54.29 |  |
| llm.gpt_oss_120b_tg128.efficiency | tok/s/W | - | 1.21 |  |
| llm.gpt_oss_120b_tg128.avg_sm_clock | MHz | - | 2,516.39 |  |
| llm.gpt_oss_120b_tg128.throttle_reasons | NVML mask | - | 1,024.00 |  |
| disk.seq_write | MB/s | - | 283.82 |  |
| disk.seq_read | MB/s | - | 2,155.45 |  |
| disk.rand4k_write_qd1 | IOPS | - | 85.42 |  |
| disk.rand4k_write_qd1_latency | ms | - | 11.71 |  |
| disk.rand4k_read_qd1 | IOPS | - | 12,735.15 |  |
| disk.rand4k_read_qd1_latency | ms | - | 0.08 |  |
| disk.rand4k_read_qd8 | IOPS | - | 60,615.43 |  |

### Telemetry per phase

| phase | measure | bbaum-pc-7 linux 2026-11-18 nixos-curiosity-perf-ac | bbaum-pc-7 linux 2026-12-28 baseline-performance-3 | change |
|---|---:|---:|---:|---:|
| idle | avg_gpu_power_w | 4.1 | 2.6 | -35.8% better |
| idle | peak_gpu_power_w | 4.7 | 2.8 | -40.3% better |
| idle | avg_gpu_sm_clock_mhz | 2,353.9 | 2,340.0 | -0.6% |
| idle | avg_gpu_clock_mhz | 2,353.9 | 2,340.0 | -0.6% |
| idle | peak_gpu_temp_c | 50.0 | 44.0 | -12.0% better |
| idle | peak_soc_temp_c | 52.8 | 46.7 | -11.6% better |
| idle | peak_thermal_c | 52.8 | 46.7 | -11.6% better |
| idle | avg_cpu_util_pct | 2.4 | 0.3 | -88.1% worse |
| idle | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| idle | peak_ram_used_gb | 24.7 | 5.7 | -77.1% better |
| idle | gpu_energy_wh | 0.0104 | 0.0059 | -43.3% better |
| cpu | avg_gpu_power_w | 4.7 | 4.0 | -12.9% better |
| cpu | peak_gpu_power_w | 5.9 | 4.8 | -19.1% better |
| cpu | avg_gpu_sm_clock_mhz | 2,271.4 | 2,301.7 | +1.3% better |
| cpu | avg_gpu_clock_mhz | 2,271.4 | 2,301.7 | +1.3% better |
| cpu | peak_gpu_temp_c | 67.0 | 61.0 | -9.0% better |
| cpu | peak_soc_temp_c | 89.3 | 98.4 | +10.2% worse |
| cpu | peak_thermal_c | 89.3 | 98.4 | +10.2% worse |
| cpu | avg_cpu_util_pct | 81.0 | 81.6 | +0.7% |
| cpu | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cpu | peak_ram_used_gb | 27.6 | 8.7 | -68.6% better |
| cpu | gpu_energy_wh | 0.1525 | 0.1342 | -12.0% better |
| gpu | avg_gpu_power_w | 60.7 | 60.0 | -1.2% better |
| gpu | peak_gpu_power_w | 74.3 | 74.5 | +0.3% |
| gpu | avg_gpu_sm_clock_mhz | 2,519.3 | 2,529.5 | +0.4% |
| gpu | avg_gpu_clock_mhz | 2,519.3 | 2,529.5 | +0.4% |
| gpu | peak_gpu_temp_c | 78.0 | 74.0 | -5.1% better |
| gpu | peak_soc_temp_c | 85.7 | 86.3 | +0.7% |
| gpu | peak_thermal_c | 85.7 | 86.3 | +0.7% |
| gpu | avg_cpu_util_pct | 5.6 | 5.3 | -4.3% worse |
| gpu | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| gpu | peak_ram_used_gb | 24.9 | 6.0 | -75.8% better |
| gpu | gpu_energy_wh | 1.3747 | 1.3756 | +0.1% |
| tensor | avg_gpu_power_w | 59.7 | 61.1 | +2.3% worse |
| tensor | peak_gpu_power_w | 70.4 | 72.2 | +2.5% worse |
| tensor | avg_gpu_sm_clock_mhz | 2,489.6 | 2,517.7 | +1.1% better |
| tensor | avg_gpu_clock_mhz | 2,489.6 | 2,517.7 | +1.1% better |
| tensor | peak_gpu_temp_c | 81.0 | 76.0 | -6.2% better |
| tensor | peak_soc_temp_c | 76.7 | 88.0 | +14.7% worse |
| tensor | peak_thermal_c | 76.7 | 88.0 | +14.7% worse |
| tensor | avg_cpu_util_pct | 5.6 | 5.3 | -4.7% worse |
| tensor | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensor | peak_ram_used_gb | 24.9 | 6.0 | -75.8% better |
| tensor | gpu_energy_wh | 1.7485 | 1.7681 | +1.1% worse |
| cublaslt | avg_gpu_power_w | 51.9 | 54.2 | +4.6% worse |
| cublaslt | peak_gpu_power_w | 61.9 | 65.6 | +6.1% worse |
| cublaslt | avg_gpu_sm_clock_mhz | 1,899.3 | 1,957.5 | +3.1% better |
| cublaslt | avg_gpu_clock_mhz | 1,899.3 | 1,957.5 | +3.1% better |
| cublaslt | peak_gpu_temp_c | 83.0 | 76.0 | -8.4% better |
| cublaslt | peak_soc_temp_c | 82.7 | 91.1 | +10.2% worse |
| cublaslt | peak_thermal_c | 82.7 | 91.1 | +10.2% worse |
| cublaslt | avg_cpu_util_pct | 5.6 | 5.3 | -5.2% worse |
| cublaslt | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cublaslt | peak_ram_used_gb | 26.1 | 7.3 | -72.1% better |
| cublaslt | gpu_energy_wh | 2.5860 | 2.6441 | +2.2% worse |
| tensorrt_rtx | avg_gpu_power_w | 45.0 | 43.5 | -3.2% better |
| tensorrt_rtx | peak_gpu_power_w | 51.5 | 56.5 | +9.7% worse |
| tensorrt_rtx | avg_gpu_sm_clock_mhz | 2,301.8 | 2,338.8 | +1.6% better |
| tensorrt_rtx | avg_gpu_clock_mhz | 2,301.8 | 2,338.8 | +1.6% better |
| tensorrt_rtx | peak_gpu_temp_c | 81.0 | 73.0 | -9.9% better |
| tensorrt_rtx | peak_soc_temp_c | 87.3 | 89.3 | +2.3% worse |
| tensorrt_rtx | peak_thermal_c | 87.3 | 89.3 | +2.3% worse |
| tensorrt_rtx | avg_cpu_util_pct | 6.1 | 5.5 | -9.3% worse |
| tensorrt_rtx | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensorrt_rtx | peak_ram_used_gb | 25.9 | 7.3 | -71.7% better |
| tensorrt_rtx | gpu_energy_wh | 2.4156 | 2.3487 | -2.8% better |
| tensorrt | avg_gpu_power_w | 47.8 | 50.3 | +5.1% worse |
| tensorrt | peak_gpu_power_w | 66.0 | 65.7 | -0.5% |
| tensorrt | avg_gpu_sm_clock_mhz | 2,040.4 | 2,091.8 | +2.5% better |
| tensorrt | avg_gpu_clock_mhz | 2,040.4 | 2,091.8 | +2.5% better |
| tensorrt | peak_gpu_temp_c | 82.0 | 75.0 | -8.5% better |
| tensorrt | peak_soc_temp_c | 89.1 | 91.4 | +2.6% worse |
| tensorrt | peak_thermal_c | 89.1 | 91.4 | +2.6% worse |
| tensorrt | avg_cpu_util_pct | 5.0 | 4.7 | -6.0% worse |
| tensorrt | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| tensorrt | peak_ram_used_gb | 28.9 | 10.5 | -63.6% better |
| tensorrt | gpu_energy_wh | 2.1171 | 2.1830 | +3.1% worse |
| cutlass | avg_gpu_power_w | 26.8 | 25.4 | -5.1% better |
| cutlass | peak_gpu_power_w | 50.0 | 50.7 | +1.3% worse |
| cutlass | avg_gpu_sm_clock_mhz | 2,359.0 | 2,360.0 | +0.0% |
| cutlass | avg_gpu_clock_mhz | 2,359.0 | 2,360.0 | +0.0% |
| cutlass | peak_gpu_temp_c | 78.0 | 72.0 | -7.7% better |
| cutlass | peak_soc_temp_c | 85.6 | 87.7 | +2.5% worse |
| cutlass | peak_thermal_c | 85.6 | 87.7 | +2.5% worse |
| cutlass | avg_cpu_util_pct | 6.6 | 5.4 | -18.7% worse |
| cutlass | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| cutlass | peak_ram_used_gb | 29.7 | 7.5 | -74.7% better |
| cutlass | gpu_energy_wh | 4.8568 | 4.5833 | -5.6% better |
| whole run | avg_gpu_power_w | 34.9 | 31.9 | -8.4% better |
| whole run | peak_gpu_power_w | 74.3 | 74.5 | +0.3% |
| whole run | avg_gpu_sm_clock_mhz | 2,277.5 | 2,305.7 | +1.2% better |
| whole run | avg_gpu_clock_mhz | 2,277.5 | 2,305.7 | +1.2% better |
| whole run | peak_gpu_temp_c | 83.0 | 76.0 | -8.4% better |
| whole run | peak_soc_temp_c | 89.3 | 98.4 | +10.2% worse |
| whole run | peak_thermal_c | 89.3 | 98.4 | +10.2% worse |
| whole run | avg_cpu_util_pct | 11.3 | 10.7 | -5.6% worse |
| whole run | avg_cpu_freq_mhz | 3,406.0 | 3,406.0 | +0.0% |
| whole run | peak_ram_used_gb | 29.7 | 66.6 | +124.1% worse |
| whole run | gpu_energy_wh | 15.5213 | 15.6821 | +1.0% worse |
